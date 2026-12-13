//! The application: calculator state, program stepping, persistence and the window layout.

use crate::{display, keyboard, panel};
use eframe::egui::{self, Context, Ui};
use hp15c_core::{Calculator, Key, RunState};
use std::time::Duration;

/// Key under which the calculator is stored in eframe's storage.
const STORAGE_KEY: &str = "calculator";
/// Instructions run per frame while a program is running.
const OPS_PER_FRAME: usize = 500;
/// How long X stays shown after a `PSE`, in seconds.
const PAUSE_SECS: f64 = 1.0;

/// When the app wants to be called again after [`Runner::advance`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wake {
    /// Nothing is running; wait for input.
    Idle,
    /// A program is running; call again on the next frame.
    NextFrame,
    /// A program is paused; call again at this time (egui clock, seconds).
    At(f64),
}

/// Drives a running program frame by frame and times the `PSE` pauses.
///
/// It reads time only from the `now` argument, so tests can supply a fake clock.
#[derive(Debug, Default)]
pub struct Runner {
    /// When the current pause ends.
    resume_at: Option<f64>,
}

impl Runner {
    /// Forgets any pause deadline. Call it when a key stops or restarts the program.
    pub fn reset(&mut self) {
        self.resume_at = None;
    }

    /// Runs the program for one frame at time `now` (seconds).
    ///
    /// While the program runs, this executes up to 500 instructions. On a pause it
    /// leaves the program alone until one second has passed since the pause began, then
    /// continues it. Does nothing when no program runs.
    pub fn advance(&mut self, calc: &mut Calculator, now: f64) -> Wake {
        let mut state = calc.run_state();
        if state == RunState::Paused {
            match self.resume_at {
                Some(t) if now < t => return Wake::At(t),
                Some(_) => {}
                None => {
                    let t = now + PAUSE_SECS;
                    self.resume_at = Some(t);
                    return Wake::At(t);
                }
            }
        }
        if state != RunState::Stopped {
            self.resume_at = None;
            state = calc.step(OPS_PER_FRAME);
        }
        match state {
            RunState::Stopped => {
                self.resume_at = None;
                Wake::Idle
            }
            RunState::Running => Wake::NextFrame,
            RunState::Paused => {
                let t = now + PAUSE_SECS;
                self.resume_at = Some(t);
                Wake::At(t)
            }
        }
    }
}

/// The state of the Program text window.
#[derive(Debug, Default)]
struct ProgramTextWindow {
    open: bool,
    /// The text in the load box.
    input: String,
    /// The outcome of the last load: `Ok` with a confirmation, `Err` with the error text.
    result: Option<Result<String, String>>,
}

/// The calculator and everything the window needs around it.
pub struct App {
    calc: Calculator,
    runner: Runner,
    panel: panel::PanelState,
    program_text: ProgramTextWindow,
}

/// The confirmation shown after a successful load: `Loaded 1 line` or `Loaded N lines`.
fn loaded_message(lines: usize) -> String {
    let unit = if lines == 1 { "line" } else { "lines" };
    format!("Loaded {lines} {unit}")
}

/// The calculator saved in `stored`, or a Continuous Memory reset if there is none or it
/// cannot be read.
pub fn restore(stored: Option<&str>) -> Calculator {
    stored
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default()
}

impl App {
    /// Creates the app around `calc`.
    pub fn with_calculator(calc: Calculator) -> Self {
        Self {
            calc,
            runner: Runner::default(),
            panel: panel::PanelState::default(),
            program_text: ProgramTextWindow::default(),
        }
    }

    /// Creates the app, restoring the calculator from storage and installing the fonts.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::fonts::install(&cc.egui_ctx);
        let stored = cc.storage.and_then(|s| s.get_string(STORAGE_KEY));
        Self::with_calculator(restore(stored.as_deref()))
    }

    /// The calculator.
    #[cfg(test)]
    pub fn calculator(&self) -> &Calculator {
        &self.calc
    }

    /// Presses `key`. Both clicks and the PC keyboard come through here.
    pub fn press(&mut self, key: Key) {
        self.calc.press(key);
        self.runner.reset();
    }

    /// Runs the program for one frame; see [`Runner::advance`].
    pub fn advance(&mut self, now: f64) -> Wake {
        self.runner.advance(&mut self.calc, now)
    }

    /// Resets the calculator as a Continuous Memory reset does.
    fn reset(&mut self) {
        self.calc = Calculator::new();
        self.runner.reset();
    }

    fn menu_bar(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            if ui.button("Reset").clicked() {
                self.reset();
            }
            if ui.button("Swap digit separators").clicked() {
                self.calc.swap_digit_separators();
            }
            if ui.button("Program text\u{2026}").clicked() {
                self.program_text.open = true;
            }
        });
    }

    fn program_text_window(&mut self, ctx: &Context) {
        let mut open = self.program_text.open;
        egui::Window::new("Program text")
            .open(&mut open)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.label("Current program:");
                let saved = self.calc.save_program();
                egui::ScrollArea::vertical()
                    .id_salt("saved")
                    .max_height(200.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut saved.as_str())
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY),
                        );
                    });
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(saved);
                }
                ui.separator();
                ui.label("Load a program:");
                egui::ScrollArea::vertical()
                    .id_salt("input")
                    .max_height(200.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.program_text.input)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY),
                        );
                    });
                if ui.button("Load").clicked() {
                    self.runner.reset();
                    self.program_text.result = Some(
                        self.calc
                            .load_program(&self.program_text.input)
                            .map(|()| loaded_message(self.calc.program_lines().len()))
                            .map_err(|e| e.to_string()),
                    );
                }
                match &self.program_text.result {
                    Some(Ok(message)) => {
                        ui.label(message);
                    }
                    Some(Err(error)) => {
                        ui.colored_label(egui::Color32::RED, error);
                    }
                    None => {}
                }
            });
        self.program_text.open = open;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);

        // Keys typed on the PC keyboard, unless a widget has keyboard focus (a text box, or a
        // menu button reached with Tab, which Space and Enter would also click).
        if ctx.memory(|m| m.focused().is_none()) {
            let keys = ctx.input(|i| keyboard::keys_from_events(&i.events));
            for key in keys {
                self.press(key);
            }
        }

        match self.advance(now) {
            Wake::Idle => {}
            Wake::NextFrame => ctx.request_repaint(),
            Wake::At(t) => ctx.request_repaint_after(Duration::from_secs_f64((t - now).max(0.0))),
        }

        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui));
        egui::Panel::right("state")
            .default_size(320.0)
            .show(ui, |ui| panel::show(ui, &self.calc, &mut self.panel));
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(8.0);
                display::show(ui, &self.calc.display(), now);
                ui.add_space(12.0);
                if let Some(key) = keyboard::show(ui) {
                    self.press(key);
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(keyboard::HINT).small().weak());
            });
        });
        self.program_text_window(&ctx);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Ok(json) = serde_json::to_string(&self.calc) {
            storage.set_string(STORAGE_KEY, json);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Event;

    fn press_all(app: &mut App, keys: &str) {
        for key in keys.split_whitespace() {
            app.press(Key::from_mnemonic(key).expect("known key"));
        }
    }

    #[test]
    fn pressed_keys_reach_the_calculator() {
        let mut app = App::with_calculator(Calculator::new());
        press_all(&mut app, "1 2 ENTER 3 +");
        assert_eq!(app.calculator().display().text, "15.0000");
    }

    #[test]
    fn pc_events_press_the_same_keys() {
        let mut app = App::with_calculator(Calculator::new());
        let events = [Event::Text("12".to_owned()), Event::Text("+".to_owned())];
        for key in keyboard::keys_from_events(&events) {
            app.press(key);
        }
        assert_eq!(app.calculator().x_value(), {
            let mut c = Calculator::new();
            c.press_keys("1 2 +").unwrap();
            c.x_value()
        });
    }

    /// LBL A, 1, PSE, 2, RTN, started with f A.
    fn pausing_program() -> App {
        let mut app = App::with_calculator(Calculator::new());
        press_all(&mut app, "g R/S f SST sqrt 1 f R/S 2 g GSB g R/S f sqrt");
        app
    }

    #[test]
    fn program_runs_through_a_pause_on_a_fake_clock() {
        let mut app = pausing_program();
        assert_eq!(app.calculator().run_state(), RunState::Running);
        // The first frame runs up to the PSE.
        assert_eq!(app.advance(10.0), Wake::At(11.0));
        assert_eq!(app.calculator().run_state(), RunState::Paused);
        assert_eq!(app.calculator().display().text, "1.0000");
        // Nothing happens until a second has passed.
        assert_eq!(app.advance(10.5), Wake::At(11.0));
        assert_eq!(app.calculator().run_state(), RunState::Paused);
        // Then the program finishes.
        assert_eq!(app.advance(11.0), Wake::Idle);
        assert_eq!(app.calculator().run_state(), RunState::Stopped);
        assert_eq!(app.calculator().display().text, "2.0000");
        assert_eq!(app.advance(12.0), Wake::Idle);
    }

    #[test]
    fn a_key_stops_a_paused_program() {
        let mut app = pausing_program();
        assert_eq!(app.advance(0.0), Wake::At(1.0));
        app.press(Key::Add);
        assert_eq!(app.calculator().run_state(), RunState::Stopped);
        assert_eq!(app.advance(5.0), Wake::Idle);
    }

    #[test]
    fn load_message_is_singular_for_one_line() {
        assert_eq!(loaded_message(0), "Loaded 0 lines");
        assert_eq!(loaded_message(1), "Loaded 1 line");
        assert_eq!(loaded_message(5), "Loaded 5 lines");
    }

    #[test]
    fn restore_falls_back_to_a_reset() {
        let mut calc = Calculator::new();
        calc.press_keys("4 2").unwrap();
        let json = serde_json::to_string(&calc).unwrap();
        assert_eq!(restore(Some(&json)).display().text, "42");
        assert_eq!(restore(None).display(), Calculator::new().display());
        assert_eq!(
            restore(Some("not json")).display(),
            Calculator::new().display()
        );
    }
}
