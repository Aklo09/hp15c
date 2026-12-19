//! The side panel: stack, machine state, registers, flags and the program listing.

use eframe::egui::{self, Align, Color32, RichText, ScrollArea, Ui};
use hp15c_core::{Calculator, Digit, Op, Pending, Real, Reg, RunState, StackRegister, Value};

/// State the panel keeps between frames.
#[derive(Debug, Default)]
pub struct PanelState {
    /// The program line last scrolled into view, so the listing scrolls only when the
    /// current line changes.
    scrolled_to: Option<usize>,
}

/// `value` formatted as the display shows X.
fn format_real(calc: &Calculator, value: Real) -> String {
    calc.format(Value::Number(value))
}

/// The stack as `(name, text)` rows, T first, then Z, Y, X and LASTx. In Complex mode
/// each text ends with the imaginary part, as `value  i value`.
pub fn stack_rows(calc: &Calculator) -> Vec<(String, String)> {
    let reals = [
        StackRegister::T,
        StackRegister::Z,
        StackRegister::Y,
        StackRegister::X,
        StackRegister::LastX,
    ];
    let imaginary = calc
        .imaginary_stack()
        .map(|im| [im.t(), im.z(), im.y(), im.x(), im.last_x()]);
    reals
        .into_iter()
        .enumerate()
        .map(|(i, register)| {
            let mut text = calc.format(calc.stack(register));
            if let Some(im) = imaginary {
                text.push_str("   i ");
                text.push_str(&format_real(calc, im[i]));
            }
            (register.to_string(), text)
        })
        .collect()
}

/// The data registers up to the highest allocated one, then I, as `(name, text)` rows.
/// A register that cannot be read is shown as `?`.
pub fn register_rows(calc: &Calculator) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = (0..=calc.highest_register())
        .map(|n| {
            let text = calc
                .register_by_number(n)
                .map_or_else(|_| "?".to_owned(), |v| calc.format(v));
            (Reg::indirect_name(n), text)
        })
        .collect();
    let index = calc
        .register(Reg::I)
        .map_or_else(|_| "?".to_owned(), |v| calc.format(v));
    rows.push((Reg::I.to_string(), index));
    rows
}

/// Flags 0 to 9 in order, each with whether it is set.
pub fn flag_states(calc: &Calculator) -> Vec<(u8, bool)> {
    (0..=9)
        .filter_map(Digit::new)
        .map(|d| (d.get(), calc.flag(d)))
        .collect()
}

/// What a flag is for, shown when the pointer is over it: 8 and 9 have fixed meanings,
/// 0 to 7 are free for programs.
pub fn flag_hint(n: u8) -> &'static str {
    match n {
        8 => "flag 8: complex mode",
        9 => "flag 9: overflow (the display blinks)",
        _ => "free for programs (SF, CF, F?)",
    }
}

/// One listing row: the line number, the keycodes as the calculator shows them and the
/// instruction name, for example `003 42,21,11  LBL A`. Line 0 is `000`.
pub fn program_row(line: usize, op: Op) -> String {
    let codes = op.listing().map(|l| l.to_string()).unwrap_or_default();
    format!("{line:03} {codes:>8}  {op}")
}

/// The run state as a word.
pub fn run_state_text(state: RunState) -> &'static str {
    match state {
        RunState::Stopped => "stopped",
        RunState::Running => "running",
        RunState::Paused => "paused (PSE)",
    }
}

/// The instruction waiting for its argument, or `none`.
pub fn pending_text(pending: Option<Pending>) -> String {
    pending.map_or_else(|| "none".to_owned(), |p| p.to_string())
}

/// The least height, in points, given to the register list when it is open.
const REGISTERS_MIN_HEIGHT: f32 = 100.0;

fn mono(text: impl Into<String>) -> RichText {
    RichText::new(text).monospace()
}

/// Draws the panel contents for `calc`.
pub fn show(ui: &mut Ui, calc: &Calculator, state: &mut PanelState) {
    // Solid scroll bars, shown whenever a list is longer than its space; egui's default
    // floating ones stay hidden until the pointer is over the list.
    ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
    ui.heading("Stack");
    egui::Grid::new("stack").num_columns(2).show(ui, |ui| {
        for (name, text) in stack_rows(calc) {
            ui.label(name);
            ui.label(mono(text));
            ui.end_row();
        }
    });

    ui.separator();
    ui.label(mono(format!(
        "run:     {}",
        run_state_text(calc.run_state())
    )));
    ui.label(mono(format!("pending: {}", pending_text(calc.pending()))));
    if calc.internal_errors() > 0 {
        ui.colored_label(
            Color32::RED,
            format!(
                "Internal errors: {}. The emulator hit a state it should not reach.",
                calc.internal_errors()
            ),
        );
    }

    ui.separator();
    egui::CollapsingHeader::new("Registers").show(ui, |ui| {
        // At most 40% of the space left, so the program listing below keeps the rest.
        let max_height = (ui.available_height() * 0.4).max(REGISTERS_MIN_HEIGHT);
        ScrollArea::vertical()
            .id_salt("registers")
            .max_height(max_height)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                egui::Grid::new("registers").num_columns(2).show(ui, |ui| {
                    for (name, text) in register_rows(calc) {
                        ui.label(name);
                        ui.label(mono(text));
                        ui.end_row();
                    }
                });
            });
    });

    ui.separator();
    egui::CollapsingHeader::new("Flags").show(ui, |ui| {
        // One row of the ten flag numbers: a set flag is bright, a clear one dim.
        ui.horizontal(|ui| {
            for (n, set) in flag_states(calc) {
                let text = mono(n.to_string());
                let text = if set { text.strong() } else { text.weak() };
                ui.label(text).on_hover_text(flag_hint(n));
            }
        });
        ui.label(RichText::new("8 complex · 9 overflow").small().weak());
    });

    ui.separator();
    let mode = if calc.is_program_mode() {
        " (PRGM mode)"
    } else {
        ""
    };
    ui.heading(format!("Program{mode}"));
    let current = calc.current_line();
    ScrollArea::vertical()
        .id_salt("program")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let lines = calc.program_lines();
            let rows = std::iter::once("000".to_owned()).chain(
                lines
                    .iter()
                    .enumerate()
                    .map(|(i, &op)| program_row(i + 1, op)),
            );
            for (line, text) in rows.enumerate() {
                let response = ui.selectable_label(line == current, mono(text));
                if line == current && state.scrolled_to != Some(current) {
                    response.scroll_to_me(Some(Align::Center));
                }
            }
            state.scrolled_to = Some(current);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_rows_list_t_to_lastx() {
        let mut calc = Calculator::new();
        calc.press_keys("1 ENTER 2 ENTER 3 ENTER 4").unwrap();
        let rows = stack_rows(&calc);
        let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(names, ["T", "Z", "Y", "X", "LASTx"]);
        assert_eq!(rows[0].1, "1.0000");
        assert_eq!(rows[3].1, "4.0000");
    }

    #[test]
    fn complex_mode_adds_imaginary_parts() {
        let mut calc = Calculator::new();
        calc.press_keys("g 4 8").unwrap(); // SF 8
        assert!(calc.is_complex_mode());
        let rows = stack_rows(&calc);
        assert!(rows.iter().all(|r| r.1.contains(" i ")), "{rows:?}");
    }

    #[test]
    fn register_labels_follow_the_calculator() {
        let rows = register_rows(&Calculator::new());
        let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(&names[..3], ["R0", "R1", "R2"]);
        assert_eq!(&names[9..12], ["R9", "R.0", "R.1"]);
        assert_eq!(names[19], "R.9");
        assert_eq!(rows.len(), 21);
        assert_eq!(rows[20].0, "I");
    }

    #[test]
    fn flag_states_list_all_ten_flags() {
        let mut calc = Calculator::new();
        calc.press_keys("g 4 2 g 4 8").unwrap(); // SF 2, SF 8
        let states = flag_states(&calc);
        let numbers: Vec<u8> = states.iter().map(|s| s.0).collect();
        assert_eq!(numbers, (0..=9).collect::<Vec<u8>>());
        let set: Vec<u8> = states.iter().filter(|s| s.1).map(|s| s.0).collect();
        assert_eq!(set, [2, 8]);
        assert_eq!(flag_hint(8), "flag 8: complex mode");
        assert_eq!(flag_hint(3), "free for programs (SF, CF, F?)");
    }

    #[test]
    fn program_rows_show_line_codes_and_name() {
        let mut calc = Calculator::new();
        calc.press_keys("g R/S f SST sqrt").unwrap(); // LBL A
        let line = program_row(1, calc.program_lines()[0]);
        assert!(line.starts_with("001 42,21,11  "), "{line}");
        assert!(line.contains("LBL"), "{line}");
    }

    #[test]
    fn keycodes_are_right_aligned() {
        let mut calc = Calculator::new();
        calc.press_keys("g R/S 2 g GSB").unwrap(); // 2, RTN
        let rows: Vec<String> = calc
            .program_lines()
            .iter()
            .enumerate()
            .map(|(i, &op)| program_row(i + 1, op))
            .collect();
        assert!(rows[0].starts_with("001        2  "), "{rows:?}");
        assert!(rows[1].starts_with("002    43 32  "), "{rows:?}");
    }

    #[test]
    fn state_texts() {
        assert_eq!(run_state_text(RunState::Paused), "paused (PSE)");
        assert_eq!(pending_text(None), "none");
        assert_eq!(pending_text(Some(Pending::Hyp)), "HYP");
    }
}
