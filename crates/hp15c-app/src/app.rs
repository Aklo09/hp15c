//! The application: calculator state, program stepping, persistence and the window layout.

use crate::keyboard::KeyAction;
use crate::layout::{self, PanelPlace, Scale};
use crate::{display, keyboard, panel};
use eframe::egui::{self, Align2, Context, Rect, RichText, Ui, UiBuilder, Vec2, pos2, vec2};
use hp15c_core::{Calculator, Driver, Key, Wake};
use std::time::Duration;

/// Key under which the calculator is stored in eframe's storage.
const STORAGE_KEY: &str = "calculator";
/// Space between the display and the keyboard, at scale 1.
const DISPLAY_GAP: f32 = 12.0;
/// Width and height of the button that opens and closes the panel, large enough for a
/// finger at any scale.
const PANEL_BUTTON: f32 = 40.0;
/// The height the line about typed keys needs under the keyboard.
const HINT_HEIGHT: f32 = 12.0;

/// The state of the Program text window.
#[derive(Debug, Default)]
struct ProgramTextWindow {
    open: bool,
    /// The text in the load box.
    input: String,
    /// The outcome of the last load: `Ok` with a confirmation, `Err` with the error text.
    result: Option<Result<String, String>>,
}

/// What holds a key down: the mouse or touch pointer, or a PC key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Pointer,
    Keyboard,
}

/// The calculator and everything the window needs around it.
pub struct App {
    calc: Calculator,
    driver: Driver,
    /// The key the calculator is holding and what put it down, so that a key coming up
    /// ends only the hold it belongs to.
    held: Option<(Key, Source)>,
    pointers: keyboard::Pointers,
    panel: panel::PanelState,
    /// Whether the panel shows when it has a place of its own, beside or below the
    /// calculator.
    docked_open: bool,
    /// Whether the panel shows when it covers the calculator. Separate from `docked_open`,
    /// so turning a phone sideways does not cover the keys.
    over_open: bool,
    program_text: ProgramTextWindow,
}

/// Size of the calculator, the display above the keyboard, at scale 1.
fn calculator_size() -> Vec2 {
    let (display, keyboard) = (display::size(), keyboard::size());
    vec2(
        display.x.max(keyboard.x),
        display.y + DISPLAY_GAP + keyboard.y,
    )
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
            driver: Driver::default(),
            held: None,
            pointers: keyboard::Pointers::default(),
            panel: panel::PanelState::default(),
            docked_open: true,
            over_open: false,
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

    /// Presses `key` as a whole keystroke, such as a typed character. It ends any key
    /// that is held.
    pub fn press(&mut self, key: Key) {
        self.driver.press(&mut self.calc, key);
        self.held = None;
    }

    /// Puts `key` down at time `now` (seconds), held by `source`, until it comes up.
    fn hold(&mut self, key: Key, source: Source, now: f64) {
        self.driver.hold(&mut self.calc, key, now);
        self.held = Some((key, source));
    }

    /// Lets go of the held key.
    fn release(&mut self) {
        self.driver.release(&mut self.calc);
        self.held = None;
    }

    /// Carries out what the user did to a key, at time `now` (seconds).
    ///
    /// A key coming up only ends the hold of the same source: the pointer button ends a
    /// key put down by the pointer, and a PC key ends the same PC key.
    pub fn apply(&mut self, action: KeyAction, now: f64) {
        match action {
            KeyAction::Press(key) => self.press(key),
            KeyAction::PointerDown(key) => self.hold(key, Source::Pointer, now),
            KeyAction::KeyDown(key) => self.hold(key, Source::Keyboard, now),
            KeyAction::PointerUp => {
                if self
                    .held
                    .is_some_and(|(_, source)| source == Source::Pointer)
                {
                    self.release();
                }
            }
            KeyAction::KeyUp(key) => {
                if self.held == Some((key, Source::Keyboard)) {
                    self.release();
                }
            }
        }
    }

    /// Lets go of a held key and forgets the fingers on the screen when the window loses
    /// focus, since the key-up may never arrive then.
    pub fn focus_lost(&mut self) {
        self.pointers = keyboard::Pointers::default();
        if self.held.is_some() {
            self.release();
        }
    }

    /// Resets the calculator as a Continuous Memory reset does.
    fn reset(&mut self) {
        self.calc = Calculator::new();
        self.driver.reset();
        self.held = None;
    }

    /// Draws the panel: its buttons, then the machine state and the program. The row of
    /// buttons leaves `free` points at its right end.
    fn show_panel(&mut self, ui: &mut Ui, free: f32) {
        let mut row = ui.available_rect_before_wrap();
        row.max.x -= free;
        ui.scope_builder(UiBuilder::new().max_rect(row), |ui| self.show_buttons(ui));
        ui.separator();
        panel::show(ui, &self.calc, &mut self.panel);
    }

    fn show_buttons(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Reset").clicked() {
                self.reset();
            }
            if ui.button("Swap digit separators").clicked() {
                self.calc.swap_digit_separators();
            }
            if ui.button("Program text\u{2026}").clicked() {
                self.program_text.open = true;
                self.over_open = false;
            }
        });
    }

    /// Draws the panel over the right side of the window. A tap beside it or on its close
    /// button closes it.
    fn show_panel_over(&mut self, ctx: &Context, window: Vec2) {
        let id = egui::Id::unique("panel over the calculator");
        let area = egui::Modal::default_area(id).anchor(Align2::RIGHT_TOP, Vec2::ZERO);
        let frame = egui::Frame::side_top_panel(&ctx.global_style());
        let size = vec2((window.x * 0.85).min(680.0), window.y) - frame.total_margin().sum();
        let modal = egui::Modal::new(id)
            .area(area)
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_min_size(size);
                ui.set_max_size(size);
                let corner = ui.max_rect().right_top();
                let close = Rect::from_min_size(
                    corner - vec2(PANEL_BUTTON, 0.0),
                    Vec2::splat(PANEL_BUTTON),
                );
                self.show_panel(ui, PANEL_BUTTON);
                ui.put(
                    close,
                    egui::Button::new(RichText::new("\u{2715}").size(18.0)),
                )
                .clicked()
            });
        if modal.inner || modal.should_close() {
            self.over_open = false;
        }
    }

    /// Draws the display, the keyboard and the panel button in `rect`, which has the
    /// calculator's shape, at time `now` (seconds). `open` says whether the panel shows,
    /// and the button changes it.
    fn show_calculator(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        scale: Scale,
        now: f64,
        open: &mut bool,
    ) {
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.vertical_centered(|ui| {
                display::show(ui, &self.calc.display(), now, scale.y);
                ui.add_space(DISPLAY_GAP * scale.y);
                let actions = keyboard::show(ui, scale, &mut self.pointers);
                // The next frame ticks the driver, which schedules the 3-second hold deadline.
                if !actions.is_empty() {
                    ui.ctx().request_repaint();
                }
                for action in actions {
                    self.apply(action, now);
                }
            });
        });
        // In the corner, smaller where the display leaves less room beside it.
        let room = (rect.width() - display::size().x * scale.y) / 2.0;
        let side = PANEL_BUTTON.min(room);
        let button = Rect::from_min_size(rect.right_top() - vec2(side, 0.0), Vec2::splat(side));
        let label = RichText::new("\u{2630}").size(20.0);
        if ui
            .put(button, egui::Button::new(label).selected(*open))
            .clicked()
        {
            *open = !*open;
        }
    }

    fn program_text_window(&mut self, ctx: &Context) {
        let mut open = self.program_text.open;
        egui::Window::new("Program text")
            .open(&mut open)
            .default_width(360.0)
            .default_pos(ctx.content_rect().center())
            .pivot(Align2::CENTER_CENTER)
            .collapsible(false)
            .vscroll(true)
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
                    self.driver.reset();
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
        // button reached with Tab, which Space and Enter would also click).
        if ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::WindowFocused(false)))
        }) {
            self.focus_lost();
        }
        if ctx.memory(|m| m.focused().is_none()) {
            let actions = ctx.input(|i| keyboard::keys_from_events(&i.events));
            for action in actions {
                self.apply(action, now);
            }
        }

        match self.driver.tick(&mut self.calc, now) {
            Wake::Idle => {}
            Wake::NextFrame => ctx.request_repaint(),
            Wake::At(t) => ctx.request_repaint_after(Duration::from_secs_f64((t - now).max(0.0))),
        }

        let window = ui.available_size();
        let calculator = calculator_size();
        let place = layout::panel_place(window, calculator);
        if place == PanelPlace::Beside && self.docked_open {
            egui::Panel::right("panel")
                .exact_size(layout::PANEL_WIDTH)
                .show(ui, |ui| self.show_panel(ui, 0.0));
        }
        let background = egui::Frame::central_panel(ui.style()).inner_margin(0.0);
        egui::CentralPanel::default()
            .frame(background)
            .show(ui, |ui| {
                let space = ui.max_rect();
                let scale = layout::scale(space.size(), calculator, place);
                let size = scale.apply(calculator);
                let top = if place == PanelPlace::Over {
                    space.center().y - size.y / 2.0
                } else {
                    space.top() + layout::MARGIN
                };
                let rect = Rect::from_min_size(pos2(space.center().x - size.x / 2.0, top), size);
                let mut open = match place {
                    PanelPlace::Over => self.over_open,
                    PanelPlace::Beside | PanelPlace::Below => self.docked_open,
                };
                self.show_calculator(ui, rect, scale, now, &mut open);
                match place {
                    PanelPlace::Over => self.over_open = open,
                    PanelPlace::Beside | PanelPlace::Below => self.docked_open = open,
                }
                let below = Rect::from_min_max(pos2(space.left(), rect.bottom()), space.max)
                    .shrink(layout::MARGIN);
                match place {
                    PanelPlace::Below if self.docked_open => {
                        ui.scope_builder(UiBuilder::new().max_rect(below), |ui| {
                            self.show_panel(ui, 0.0);
                        });
                    }
                    PanelPlace::Beside if below.height() >= HINT_HEIGHT => {
                        ui.scope_builder(UiBuilder::new().max_rect(below), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(keyboard::HINT).small().weak());
                            });
                        });
                    }
                    PanelPlace::Beside | PanelPlace::Below | PanelPlace::Over => {}
                }
            });
        if place == PanelPlace::Over && self.over_open {
            self.show_panel_over(&ctx, window);
        }
        self.program_text_window(&ctx);
    }

    /// How often the state is saved while the app runs. It is also saved when the app
    /// closes, but a browser on a phone can drop a page without saying so, so there it is
    /// saved every few seconds.
    fn auto_save_interval(&self) -> Duration {
        Duration::from_secs(if cfg!(target_arch = "wasm32") { 3 } else { 30 })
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
    use hp15c_core::StackRegister;

    fn press_all(app: &mut App, keys: &str) {
        for key in keys.split_whitespace() {
            app.press(key.parse().expect("known key"));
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
        for action in keyboard::keys_from_events(&events) {
            app.apply(action, 0.0);
        }
        assert_eq!(app.calculator().stack(StackRegister::X), {
            let mut c = Calculator::new();
            c.press_keys("1 2 +").unwrap();
            c.stack(StackRegister::X)
        });
    }

    /// A 2 x 3 matrix A with R0 = R1 = 1, USER mode on and 7 keyed in after STO.
    fn waiting_to_store() -> App {
        let mut calc = Calculator::new();
        calc.press_keys("2 ENTER 3 f SIN sqrt 1 STO 0 1 STO 1 f RCL 7 STO")
            .unwrap();
        App::with_calculator(calc)
    }

    #[test]
    fn losing_focus_releases_the_held_key() {
        let mut app = waiting_to_store();
        app.apply(KeyAction::KeyDown(Key::Enter), 0.0);
        assert!(app.calculator().is_held());
        app.focus_lost();
        assert!(!app.calculator().is_held());
        assert_eq!(app.held, None);
    }

    #[test]
    fn a_held_matrix_letter_shows_the_element_and_stores_on_release() {
        let mut app = waiting_to_store();
        app.apply(KeyAction::PointerDown(Key::Sqrt), 1.0);
        assert_eq!(app.calculator().display().text, "A  1,1");
        app.apply(KeyAction::PointerUp, 2.5);
        assert!(!app.calculator().is_held());
        assert_eq!(app.calculator().display().text, "7.0000");
    }

    #[test]
    fn a_pc_key_holds_and_releases_by_itself() {
        let mut app = App::with_calculator(Calculator::new());
        press_all(&mut app, "g EEX f");
        app.apply(KeyAction::KeyDown(Key::Backspace), 0.0);
        assert_eq!(app.calculator().display().text, "3141592654");
        // Another key coming up, or the pointer button, does not end it.
        app.apply(KeyAction::KeyUp(Key::Enter), 0.1);
        app.apply(KeyAction::PointerUp, 0.2);
        assert_eq!(app.calculator().display().text, "3141592654");
        app.apply(KeyAction::KeyUp(Key::Backspace), 0.3);
        assert_eq!(app.calculator().display().text, "3.1416");
    }

    #[test]
    fn a_typed_character_ends_a_held_key() {
        let mut app = waiting_to_store();
        app.apply(KeyAction::KeyDown(Key::Backspace), 0.0);
        app.apply(KeyAction::Press(Key::D5), 0.1);
        assert!(!app.calculator().is_held());
        assert_eq!(app.held, None);
        // The pointer button coming up later does nothing.
        app.apply(KeyAction::PointerUp, 0.2);
    }

    #[test]
    fn a_pointer_key_ends_a_held_pc_key() {
        let mut app = waiting_to_store();
        app.apply(KeyAction::KeyDown(Key::Backspace), 0.0);
        app.apply(KeyAction::PointerDown(Key::D5), 0.1);
        // The PC key coming up no longer matters; the pointer's key is the held one.
        app.apply(KeyAction::KeyUp(Key::Backspace), 0.2);
        assert!(app.calculator().is_held());
        app.apply(KeyAction::PointerUp, 0.3);
        assert!(!app.calculator().is_held());
    }

    #[test]
    fn reset_clears_the_held_key() {
        let mut app = waiting_to_store();
        app.apply(KeyAction::PointerDown(Key::Sqrt), 0.0);
        assert!(app.calculator().is_held());
        app.reset();
        assert_eq!(app.held, None);
        assert!(!app.calculator().is_held());
        // The pointer button coming up later does nothing.
        app.apply(KeyAction::PointerUp, 1.0);
        assert_eq!(app.calculator().display(), Calculator::new().display());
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
