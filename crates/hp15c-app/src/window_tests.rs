//! Tests that run the whole [`App`] without a window: they tap where a text is drawn and
//! look at what the next frames draw.

use crate::app::{App, restore};
use crate::fonts;
use eframe::App as _;
use eframe::egui::{
    Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, TouchDeviceId, TouchId,
    TouchPhase, Vec2, vec2,
};
use hp15c_core::Calculator;

/// Opens and closes the panel.
const MENU: &str = "\u{2630}";
/// Closes the panel over the calculator.
const CLOSE: &str = "\u{2715}";
/// A phone held sideways, the same phone held upright, and a desktop window.
const SIDEWAYS: Vec2 = vec2(844.0, 340.0);
const UPRIGHT: Vec2 = vec2(390.0, 664.0);
const DESKTOP: Vec2 = vec2(1040.0, 640.0);

/// The app in a window of some size, with the texts its last frame drew.
struct Window {
    ctx: Context,
    app: App,
    frame: eframe::Frame,
    size: Vec2,
    time: f64,
    /// Each text with the part of its place that is visible.
    texts: Vec<(String, Rect)>,
}

impl Window {
    fn new(size: Vec2, calc: Calculator) -> Window {
        Window::with_app(size, App::with_calculator(calc))
    }

    fn with_app(size: Vec2, app: App) -> Window {
        let ctx = Context::default();
        fonts::install(&ctx);
        let mut window = Window {
            ctx,
            app,
            frame: eframe::Frame::_new_kittest(),
            size,
            time: 0.0,
            texts: Vec::new(),
        };
        window.settle();
        window
    }

    fn step(&mut self, events: Vec<Event>) {
        self.time += 0.05;
        let screen = Rect::from_min_size(Pos2::ZERO, self.size);
        let input = RawInput {
            screen_rect: Some(screen),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let (app, frame) = (&mut self.app, &mut self.frame);
        let mut output = self.ctx.run_ui(input, |ui| app.ui(ui, frame));
        output.textures_delta.clear();
        self.texts.clear();
        for shape in &output.shapes {
            collect_texts(
                &shape.shape,
                shape.clip_rect.intersect(screen),
                &mut self.texts,
            );
        }
    }

    /// Runs frames until animations such as a fading panel are over.
    fn settle(&mut self) {
        for _ in 0..20 {
            self.step(Vec::new());
        }
    }

    fn resize(&mut self, size: Vec2) {
        self.size = size;
        self.settle();
    }

    /// The visible place of the topmost text that is `text`, or else contains it; `None`
    /// if there is none or it is scrolled or pushed out of view.
    fn find(&self, text: &str) -> Option<Rect> {
        let topmost =
            |matches: &dyn Fn(&str) -> bool| self.texts.iter().rev().find(|(t, _)| matches(t));
        topmost(&|t| t == text)
            .or_else(|| topmost(&|t| t.contains(text)))
            .map(|(_, place)| *place)
            .filter(|place| place.width() > 0.0 && place.height() > 5.0)
    }

    fn tap_at(&mut self, pos: Pos2) {
        self.step(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.step(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.settle();
    }

    #[track_caller]
    fn tap(&mut self, text: &str) {
        let place = self
            .find(text)
            .unwrap_or_else(|| panic!("no {text:?} to tap"));
        self.tap_at(place.center());
    }

    /// Taps with a finger, with the events that a browser on a phone sends.
    fn finger_tap(&mut self, text: &str) {
        let pos = self
            .find(text)
            .unwrap_or_else(|| panic!("no {text:?} to tap"))
            .center();
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let touch = |phase| Event::Touch {
            device_id: TouchDeviceId(0),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        };
        self.step(vec![button(true)]);
        self.step(vec![button(true), touch(TouchPhase::Start)]);
        self.step(vec![button(false)]);
        self.step(vec![
            button(false),
            Event::PointerGone,
            touch(TouchPhase::End),
        ]);
        self.settle();
    }

    fn display(&self) -> String {
        self.app.calculator().display().text
    }

    fn panel_shows(&self) -> bool {
        self.find("LASTx").is_some()
    }
}

fn collect_texts(shape: &Shape, clip: Rect, texts: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(text) => texts.push((
            text.galley.text().to_owned(),
            text.visual_bounding_rect().intersect(clip),
        )),
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect_texts(s, clip, texts)),
        _ => {}
    }
}

/// A calculator in P/R mode at the last of `lines` program lines.
fn with_program(lines: usize) -> Calculator {
    let mut calc = Calculator::new();
    calc.press_keys("g R/S").unwrap();
    for _ in 0..lines {
        calc.press_keys("sqrt").unwrap();
    }
    calc
}

#[test]
fn keys_respond_to_taps_at_every_size() {
    for size in [SIDEWAYS, UPRIGHT, DESKTOP, vec2(400.0, 260.0)] {
        let mut window = Window::new(size, Calculator::new());
        window.tap("EEX");
        assert_eq!(window.display(), "1       00", "{size}");
    }
}

#[test]
fn a_finger_tap_acts_once() {
    let mut window = Window::new(SIDEWAYS, Calculator::new());
    window.finger_tap("4");
    assert_eq!(window.display(), "4");
    window.finger_tap("1/x");
    assert_eq!(window.display(), "0.2500");
    window.finger_tap(MENU);
    assert!(window.panel_shows());
    window.finger_tap(CLOSE);
    assert!(!window.panel_shows());
    assert_eq!(window.display(), "0.2500");
}

#[test]
fn the_panel_is_open_at_first_where_it_has_its_own_place() {
    for (size, open) in [(DESKTOP, true), (UPRIGHT, true), (SIDEWAYS, false)] {
        let mut window = Window::new(size, Calculator::new());
        assert_eq!(window.panel_shows(), open, "{size}");
        window.tap(MENU);
        assert_eq!(window.panel_shows(), !open, "{size}");
    }
}

#[test]
fn the_panel_below_stays_in_the_window_at_medium_sizes() {
    for size in [vec2(700.0, 600.0), vec2(600.0, 540.0), vec2(390.0, 420.0)] {
        let window = Window::new(size, Calculator::new());
        for text in ["Reset", "Program text", "Stack"] {
            assert!(window.find(text).is_some(), "{text} at {size}");
        }
    }
}

#[test]
fn closing_the_covering_panel_presses_no_key() {
    let mut window = Window::new(SIDEWAYS, Calculator::new());
    // This key is to the left of the panel, so a tap there is beside the panel.
    let key = window.find("√x").unwrap().center();
    window.tap(MENU);
    window.tap_at(key);
    assert!(!window.panel_shows());
    window.tap(MENU);
    window.tap(CLOSE);
    assert!(!window.panel_shows());
    assert_eq!(window.app.calculator(), &Calculator::new());
}

#[test]
fn turning_a_phone_does_not_cover_the_keys() {
    let mut window = Window::new(UPRIGHT, Calculator::new());
    window.tap("EEX");
    window.resize(SIDEWAYS);
    assert!(!window.panel_shows());
    window.resize(UPRIGHT);
    assert!(window.panel_shows());
    assert_eq!(window.display(), "1       00");
}

#[test]
fn program_text_opens_from_the_covering_panel_at_the_smallest_size() {
    let mut window = Window::new(vec2(400.0, 260.0), Calculator::new());
    window.tap(MENU);
    // The right end of the button, next to the button that closes the panel.
    let button = window.find("Program text").unwrap();
    window.tap_at(button.right_center());
    assert!(window.find("Current program").is_some());
    assert!(!window.panel_shows());
}

#[test]
fn the_listing_shows_the_current_line_wherever_the_panel_goes() {
    let mut window = Window::new(DESKTOP, with_program(150));
    assert!(window.find("150 ").is_some(), "beside");
    window.resize(SIDEWAYS);
    window.tap(MENU);
    assert!(window.find("150 ").is_some(), "over");
    window.resize(vec2(820.0, 1106.0));
    assert!(window.find("150 ").is_some(), "below");
    window.resize(DESKTOP);
    assert!(window.find("150 ").is_some(), "beside again");
}

#[test]
fn there_is_no_dead_gap_between_two_keys() {
    let window = Window::new(SIDEWAYS, Calculator::new());
    let (four, five) = (window.find("4").unwrap(), window.find("5").unwrap());
    let middle = four.center().lerp(five.center(), 0.5);
    for (x, key) in [(-1.0, "4"), (1.0, "5")] {
        let mut window = Window::new(SIDEWAYS, Calculator::new());
        window.tap_at(middle + vec2(x, 0.0));
        assert_eq!(window.display(), key);
    }
}

#[test]
fn taps_on_the_program_text_window_press_no_key_under_it() {
    let mut window = Window::new(SIDEWAYS, Calculator::new());
    window.tap(MENU);
    window.tap("Program text");
    let title = window.find("Current program").unwrap();
    for down in [0.0, 40.0, 80.0, 120.0, 160.0] {
        window.tap_at(title.center() + vec2(0.0, down));
    }
    assert!(window.find("Current program").is_some());
    assert_eq!(window.app.calculator(), &Calculator::new());
}

#[test]
fn a_lost_state_is_explained_until_the_message_is_closed() {
    for size in [SIDEWAYS, UPRIGHT, vec2(400.0, 260.0)] {
        let restored = restore(Some("an old state"), Some("001- 36"));
        let mut window = Window::with_app(size, App::restored(restored));
        assert!(
            window.find("Your program is still there").is_some(),
            "{size}"
        );
        window.tap("OK");
        assert!(
            window.find("Your program is still there").is_none(),
            "{size}"
        );
        window.tap("EEX");
        assert_eq!(window.display(), "1       00", "{size}");
    }
}
