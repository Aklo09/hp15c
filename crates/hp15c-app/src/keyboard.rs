//! The 39-key keyboard: layout, drawing and the PC keyboard map.

use crate::display::to_f32;
use crate::layout::Scale;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use hp15c_core::{Digit, Key, KeyPosition};

/// The calculator key for a character typed on the PC keyboard, if there is one.
///
/// | PC | Key |
/// |----|-----|
/// | `0`-`9`, `.` | the digit and decimal point keys |
/// | `+` `-` `*` `/` | add, subtract, multiply, divide |
/// | `f` `g` | the `f` and `g` prefixes |
/// | `s` `r` `e` `c` | STO, RCL, EEX, CHS |
/// | `x` `d` | x⇄y, R↓ |
/// | space | R/S |
///
/// Enter and Backspace are named keys, not characters; see [`named_key`].
pub fn text_key(c: char) -> Option<Key> {
    let digit = c
        .to_digit(10)
        .and_then(|d| u8::try_from(d).ok())
        .and_then(Digit::new);
    if let Some(d) = digit {
        return Some(Key::from_digit(d));
    }
    Some(match c {
        '.' => Key::Dot,
        '+' => Key::Add,
        '-' => Key::Subtract,
        '*' => Key::Multiply,
        '/' => Key::Divide,
        'f' => Key::F,
        'g' => Key::G,
        's' => Key::Sto,
        'r' => Key::Rcl,
        'e' => Key::Eex,
        'c' => Key::Chs,
        'x' => Key::SwapXY,
        'd' => Key::RollDown,
        ' ' => Key::RunStop,
        _ => return None,
    })
}

/// The calculator key for a named PC key: Enter gives ENTER and Backspace gives ←.
pub fn named_key(key: egui::Key) -> Option<Key> {
    match key {
        egui::Key::Enter => Some(Key::Enter),
        egui::Key::Backspace => Some(Key::Backspace),
        _ => None,
    }
}

/// What the user did to a key, from the pointer or the PC keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAction {
    /// A whole keystroke, as for a typed character: it has no time down.
    Press(Key),
    /// The pointer went down on a key.
    PointerDown(Key),
    /// The primary pointer button came up, wherever the pointer is.
    PointerUp,
    /// A named PC key (Enter or Backspace) went down, giving this calculator key.
    KeyDown(Key),
    /// A named PC key came up, giving this calculator key.
    KeyUp(Key),
}

/// The actions the PC keyboard events in `events` make, in order.
///
/// Characters come from [`egui::Event::Text`] (so that `+` and `*` work on any layout)
/// and are whole keystrokes ([`KeyAction::Press`]), since a character has no release.
/// Enter and Backspace come from [`egui::Event::Key`]: going down and coming up are
/// [`KeyAction::KeyDown`] and [`KeyAction::KeyUp`]. Each PC key is handled in one of the
/// two ways only, so nothing is pressed twice. Key repeats of Enter and Backspace, and
/// their key-down events with Ctrl, Alt or Cmd held, are ignored. Text events are not
/// filtered, so a held character key presses again for each repeat that the platform
/// reports as text.
pub fn keys_from_events(events: &[egui::Event]) -> Vec<KeyAction> {
    let mut actions = Vec::new();
    for event in events {
        match event {
            egui::Event::Text(text) => {
                actions.extend(text.chars().filter_map(text_key).map(KeyAction::Press));
            }
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if !modifiers.command && !modifiers.ctrl && !modifiers.alt => {
                actions.extend(named_key(*key).map(KeyAction::KeyDown));
            }
            egui::Event::Key {
                key,
                pressed: false,
                ..
            } => actions.extend(named_key(*key).map(KeyAction::KeyUp)),
            _ => {}
        }
    }
    actions
}

/// The combining macron (U+0304), which egui draws as nothing instead of composing.
const OVERBAR: char = '\u{304}';

/// Splits a label into its visible characters, each with whether it carries an overbar
/// (a following U+0304). `x\u{304}` gives `[('x', true)]`.
pub fn split_overbars(label: &str) -> Vec<(char, bool)> {
    let mut out: Vec<(char, bool)> = Vec::new();
    for c in label.chars() {
        match out.last_mut() {
            Some(last) if c == OVERBAR => last.1 = true,
            _ => out.push((c, false)),
        }
    }
    out
}

/// Paints `label` centred on `center`, drawing U+0304 as a line over the character
/// before it, in the label's colour.
fn paint_label(painter: &egui::Painter, center: Pos2, label: &str, font: &FontId, color: Color32) {
    let parts = split_overbars(label);
    let plain: String = parts.iter().map(|p| p.0).collect();
    if parts.iter().all(|p| !p.1) {
        painter.text(center, Align2::CENTER_CENTER, plain, font.clone(), color);
        return;
    }
    let galley = painter.layout_no_wrap(plain, font.clone(), color);
    let top_left = center - galley.size() / 2.0;
    painter.galley(top_left, galley.clone(), color);
    let mut prefix = String::new();
    for (c, bar) in parts {
        if bar {
            let before = painter.layout_no_wrap(prefix.clone(), font.clone(), color);
            let glyph = painter.layout_no_wrap(c.to_string(), font.clone(), color);
            let x0 = top_left.x + before.size().x;
            // One pixel above the x-height, taken as 0.52 of the font size above the baseline.
            let baseline = galley
                .rows
                .first()
                .and_then(|r| r.row.glyphs.first().map(|g| r.pos.y + g.pos.y))
                .unwrap_or(galley.size().y);
            let y = top_left.y + baseline - font.size * 0.52 - 1.0;
            painter.line_segment(
                [Pos2::new(x0, y), Pos2::new(x0 + glyph.size().x, y)],
                Stroke::new(1.0, color),
            );
        }
        prefix.push(c);
    }
}

/// Paints `label` with its characters stacked top to bottom, centred on `center`, as
/// ENTER is printed on its tall key.
fn paint_vertical(
    painter: &egui::Painter,
    center: Pos2,
    label: &str,
    font: &FontId,
    color: Color32,
) {
    let chars: Vec<char> = label.chars().collect();
    let step = font.size * 0.95;
    let top = center.y - step * (to_f32(chars.len()) - 1.0) / 2.0;
    for (i, c) in chars.into_iter().enumerate() {
        painter.text(
            Pos2::new(center.x, top + step * to_f32(i)),
            Align2::CENTER_CENTER,
            c,
            font.clone(),
            color,
        );
    }
}

/// A one-line summary of the PC keyboard map, shown under the keyboard when the window
/// puts the panel beside the calculator, open or closed, and there is room for the line.
pub const HINT: &str = "PC keys: 0-9 . + - * /   Enter = ENTER   Backspace = \u{2190}   f g   \
    s = STO   r = RCL   e = EEX   c = CHS   x = x\u{21C4}y   d = R\u{2193}   space = R/S";

const KEY_SIZE: Vec2 = Vec2::new(58.0, 50.0);
const GAP: f32 = 8.0;
/// Height of the band above a key that holds its gold label.
const GOLD_BAND: f32 = 19.0;
/// Extra band above row 2 that holds the CLEAR bracket.
const BRACKET_BAND: f32 = 17.0;
/// Height of the key's lower face, which holds the blue label.
const FACE_HEIGHT: f32 = 18.0;
/// Font size of the label on the key top.
const PRIMARY_SIZE: f32 = 17.0;
/// Font size of the gold and blue labels and of the CLEAR bracket.
const SHIFTED_SIZE: f32 = 13.5;

const GOLD: Color32 = Color32::from_rgb(240, 188, 70);
const BLUE: Color32 = Color32::from_rgb(140, 196, 255);

/// Total size of the keyboard in points, at scale 1.
pub fn size() -> Vec2 {
    let pitch_y = GOLD_BAND + KEY_SIZE.y + GAP;
    Vec2::new(
        to_f32(Key::COLUMNS) * (KEY_SIZE.x + GAP) - GAP,
        to_f32(Key::ROWS) * pitch_y - GAP + BRACKET_BAND,
    )
}

/// The rectangle of a key's body on a keyboard whose top left corner is `origin`, drawn at
/// `scale`.
fn key_rect(origin: Pos2, pos: KeyPosition, scale: Scale) -> Rect {
    let pitch_y = GOLD_BAND + KEY_SIZE.y + GAP;
    let bracket = if pos.row >= 2 { BRACKET_BAND } else { 0.0 };
    let x = to_f32(pos.col) * (KEY_SIZE.x + GAP);
    let y = to_f32(pos.row) * pitch_y + GOLD_BAND + bracket;
    let height = to_f32(pos.height) * KEY_SIZE.y + to_f32(pos.height - 1) * (GAP + GOLD_BAND);
    Rect::from_min_size(
        origin + scale.apply(Vec2::new(x, y)),
        scale.apply(Vec2::new(KEY_SIZE.x, height)),
    )
}

/// Draws the keyboard at `scale` and returns what the mouse and the fingers did to its
/// keys this frame, as followed by `pointers`. Every label comes from [`Key::labels`].
pub fn show(ui: &mut Ui, scale: Scale, pointers: &mut Pointers) -> Vec<KeyAction> {
    let (area, _) = ui.allocate_exact_size(scale.apply(size()), Sense::hover());
    let painter = ui.painter_at(area.expand(2.0));
    let label_font = FontId::proportional(PRIMARY_SIZE * scale.text());
    let small_font = FontId::proportional(SHIFTED_SIZE * scale.text());

    for key in Key::ALL {
        let labels = key.labels();
        let rect = key_rect(area.min, key.position(), scale);
        let response = ui.interact(
            rect,
            egui::Id::unique(("key", key.mnemonic())),
            Sense::CLICK,
        );
        let (body, ink) = match key {
            Key::F => (GOLD, Color32::BLACK),
            Key::G => (Color32::from_rgb(80, 140, 200), Color32::BLACK),
            _ => (Color32::from_gray(52), Color32::WHITE),
        };
        let body = if response.is_pointer_button_down_on() {
            body.gamma_multiply(0.6)
        } else if response.hovered() {
            body.gamma_multiply(1.25)
        } else {
            body
        };
        let radius = CornerRadius::same(4);
        painter.rect_filled(rect, radius, body);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, Color32::BLACK),
            StrokeKind::Inside,
        );

        let face_top = rect.bottom() - FACE_HEIGHT * scale.y;
        let top_center = Pos2::new(rect.center().x, (rect.top() + face_top) / 2.0);
        if key.position().height > 1 {
            paint_vertical(&painter, top_center, labels.primary, &label_font, ink);
        } else {
            paint_label(&painter, top_center, labels.primary, &label_font, ink);
        }
        if let Some(blue) = labels.blue {
            let face = Rect::from_min_max(Pos2::new(rect.left(), face_top), rect.right_bottom());
            painter.rect_filled(face, CornerRadius::same(3), Color32::from_gray(30));
            paint_label(&painter, face.center(), blue, &small_font, BLUE);
        }
        if let Some(gold) = labels.gold {
            let center = Pos2::new(rect.center().x, rect.top() - GOLD_BAND / 2.0 * scale.y);
            paint_label(&painter, center, gold, &small_font, GOLD);
        }
        if labels.bracket.is_some() {
            draw_bracket(&painter, area.min, key, scale);
        }
    }
    // The key at a place, unless a window or the panel covers it there.
    let key_at = |pos: Pos2| {
        let covered = ui
            .ctx()
            .layer_id_at(pos)
            .is_some_and(|top| top != ui.layer_id());
        Key::ALL
            .into_iter()
            .filter(|_| !covered)
            .find(|key| touch_rect(area.min, key.position(), scale).contains(pos))
    };
    let events = ui.input(|i| i.events.clone());
    pointers.actions(&events, key_at)
}

/// The place where a press counts for a key: its body and half of the gap around it.
fn touch_rect(origin: Pos2, pos: KeyPosition, scale: Scale) -> Rect {
    key_rect(origin, pos, scale).expand2(scale.apply(Vec2::splat(GAP / 2.0)))
}

/// Follows the mouse and every finger, to tell which keys go down and come up.
///
/// For one tap on a touch screen a browser sends two kinds of events, and egui passes both
/// on: a press and a release as if from a mouse, the press usually twice, and a
/// [`egui::Event::Touch`] when the finger goes down and when it comes up. Only the first
/// press of a tap counts here. While fingers are on the screen, the touch events alone
/// decide, so that with two thumbs a key goes down although the key before it has not
/// come up yet.
#[derive(Debug, Default)]
pub struct Pointers {
    /// Whether the mouse button or a finger is down.
    down: bool,
    /// The fingers on the screen.
    fingers: Vec<egui::TouchId>,
    /// The finger on the key that went down last.
    holding: Option<egui::TouchId>,
}

impl Pointers {
    /// What `events` do to the keys, in order, with `key_at` giving the key at a place:
    /// [`KeyAction::PointerDown`] for a press on a key and [`KeyAction::PointerUp`] when the
    /// button comes up, or the finger that pressed the last key, wherever that is.
    pub fn actions(
        &mut self,
        events: &[egui::Event],
        key_at: impl Fn(Pos2) -> Option<Key>,
    ) -> Vec<KeyAction> {
        let mut actions = Vec::new();
        for event in events {
            match *event {
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    ..
                } if self.fingers.is_empty() && pressed != self.down => {
                    self.down = pressed;
                    if pressed {
                        actions.extend(key_at(pos).map(KeyAction::PointerDown));
                    } else {
                        actions.push(KeyAction::PointerUp);
                    }
                }
                egui::Event::Touch { id, phase, pos, .. } => match phase {
                    egui::TouchPhase::Start => {
                        // The first finger's press has been seen already, as a mouse press.
                        let seen = self.down && self.fingers.is_empty();
                        self.down = true;
                        self.fingers.push(id);
                        let key = if seen { None } else { key_at(pos) };
                        if seen || key.is_some() {
                            self.holding = Some(id);
                        }
                        actions.extend(key.map(KeyAction::PointerDown));
                    }
                    egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                        self.fingers.retain(|finger| *finger != id);
                        if self.holding == Some(id) {
                            self.holding = None;
                            actions.push(KeyAction::PointerUp);
                        }
                        self.down = !self.fingers.is_empty();
                    }
                    egui::TouchPhase::Move => {}
                },
                _ => {}
            }
        }
        actions
    }
}

/// Draws the bracket label (CLEAR) over the group of keys that carry it. The first key
/// of the group draws the whole bracket, spanning the group; the others draw nothing.
fn draw_bracket(painter: &egui::Painter, origin: Pos2, key: Key, scale: Scale) {
    let group: Vec<Key> = Key::ALL
        .into_iter()
        .filter(|k| k.labels().bracket.is_some())
        .collect();
    let (Some(&first), Some(&last)) = (group.first(), group.last()) else {
        return;
    };
    if key != first {
        return;
    }
    let text = first.labels().bracket.unwrap_or_default();
    let (left, right) = (
        key_rect(origin, first.position(), scale),
        key_rect(origin, last.position(), scale),
    );
    let y = left.top() - (GOLD_BAND + 5.0) * scale.y;
    let (x0, x1) = (left.left() + 4.0 * scale.x, right.right() - 4.0 * scale.x);
    let mid = (x0 + x1) / 2.0;
    let stroke = Stroke::new(1.0, GOLD);
    let galley = painter.layout_no_wrap(
        text.to_owned(),
        FontId::proportional(SHIFTED_SIZE * scale.text()),
        GOLD,
    );
    let half = galley.size().x / 2.0 + 4.0 * scale.x;
    painter.line_segment([Pos2::new(x0, y), Pos2::new(mid - half, y)], stroke);
    painter.line_segment([Pos2::new(mid + half, y), Pos2::new(x1, y)], stroke);
    painter.line_segment([Pos2::new(x0, y), Pos2::new(x0, y + 5.0 * scale.y)], stroke);
    painter.line_segment([Pos2::new(x1, y), Pos2::new(x1, y + 5.0 * scale.y)], stroke);
    let top_left = Pos2::new(mid - galley.size().x / 2.0, y - galley.size().y / 2.0);
    painter.galley(top_left, galley, GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers};

    #[test]
    fn text_map_matches_the_table() {
        let table = [
            ('0', Key::D0),
            ('5', Key::D5),
            ('9', Key::D9),
            ('.', Key::Dot),
            ('+', Key::Add),
            ('-', Key::Subtract),
            ('*', Key::Multiply),
            ('/', Key::Divide),
            ('f', Key::F),
            ('g', Key::G),
            ('s', Key::Sto),
            ('r', Key::Rcl),
            ('e', Key::Eex),
            ('c', Key::Chs),
            ('x', Key::SwapXY),
            ('d', Key::RollDown),
            (' ', Key::RunStop),
        ];
        for (c, key) in table {
            assert_eq!(text_key(c), Some(key), "{c:?}");
        }
        assert_eq!(text_key('q'), None);
        assert_eq!(text_key('F'), None);
        assert_eq!(named_key(egui::Key::Enter), Some(Key::Enter));
        assert_eq!(named_key(egui::Key::Backspace), Some(Key::Backspace));
        assert_eq!(named_key(egui::Key::A), None);
    }

    fn key_event(key: egui::Key, pressed: bool, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn overbars_attach_to_the_previous_character() {
        assert_eq!(split_overbars("x\u{304}"), [('x', true)]);
        assert_eq!(
            split_overbars("ab\u{304}c"),
            [('a', false), ('b', true), ('c', false)]
        );
        assert_eq!(
            split_overbars("SIN"),
            [('S', false), ('I', false), ('N', false)]
        );
        assert!(split_overbars("").is_empty());
    }

    #[test]
    fn events_press_each_key_once() {
        let events = [
            Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: true,
                modifiers: Modifiers::NONE,
            },
            // `-` arrives as both a key event and text; only the text counts.
            key_event(egui::Key::Minus, true, Modifiers::NONE),
            Event::Text("-".to_owned()),
            key_event(egui::Key::Enter, true, Modifiers::NONE),
            key_event(egui::Key::Enter, false, Modifiers::NONE),
            key_event(egui::Key::Backspace, true, Modifiers::NONE),
            Event::Text("12".to_owned()),
            key_event(egui::Key::Backspace, true, Modifiers::COMMAND),
        ];
        assert_eq!(
            keys_from_events(&events),
            [
                KeyAction::Press(Key::Subtract),
                KeyAction::KeyDown(Key::Enter),
                KeyAction::KeyUp(Key::Enter),
                KeyAction::KeyDown(Key::Backspace),
                KeyAction::Press(Key::D1),
                KeyAction::Press(Key::D2),
            ]
        );
    }

    /// The key at a place for the tests of [`Pointers`]: 7 at the left of x = 100, 8 from
    /// there to 200, and no key beyond.
    fn key_at(pos: Pos2) -> Option<Key> {
        match pos.x {
            x if x < 100.0 => Some(Key::D7),
            x if x < 200.0 => Some(Key::D8),
            _ => None,
        }
    }

    fn button(x: f32, pressed: bool) -> Event {
        Event::PointerButton {
            pos: Pos2::new(x, 0.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn touch(finger: u64, phase: egui::TouchPhase, x: f32) -> Event {
        Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(finger),
            phase,
            pos: Pos2::new(x, 0.0),
            force: None,
        }
    }

    /// What the event handlers of a browser send for a finger going down at `x`, one list
    /// per handler: `pointerdown`, then `touchstart`. The press that comes with
    /// `touchstart` is at `first`, the place of the finger that has been down longest.
    fn finger_down(finger: u64, x: f32, first: f32) -> [Vec<Event>; 2] {
        [
            vec![button(x, true)],
            vec![
                button(first, true),
                touch(finger, egui::TouchPhase::Start, x),
            ],
        ]
    }

    /// The same for a finger coming up: `pointerup`, then `touchend`.
    fn finger_up(finger: u64, x: f32, first: f32) -> [Vec<Event>; 2] {
        [
            vec![button(x, false)],
            vec![
                button(first, false),
                Event::PointerGone,
                touch(finger, egui::TouchPhase::End, x),
            ],
        ]
    }

    fn followed(steps: &[[Vec<Event>; 2]]) -> Vec<KeyAction> {
        let mut pointers = Pointers::default();
        steps
            .iter()
            .flatten()
            .flat_map(|events| pointers.actions(events, key_at))
            .collect()
    }

    const DOWN_7: KeyAction = KeyAction::PointerDown(Key::D7);
    const DOWN_8: KeyAction = KeyAction::PointerDown(Key::D8);
    const UP: KeyAction = KeyAction::PointerUp;

    #[test]
    fn mouse_clicks_keep_their_order() {
        let mut pointers = Pointers::default();
        assert_eq!(pointers.actions(&[button(50.0, true)], key_at), [DOWN_7]);
        // The release of one click and the press of the next in the same frame.
        let events = [button(50.0, false), button(150.0, true)];
        assert_eq!(pointers.actions(&events, key_at), [UP, DOWN_8]);
        // The release counts away from the keys, and a press there does nothing.
        let events = [button(250.0, false), button(250.0, true)];
        assert_eq!(pointers.actions(&events, key_at), [UP]);
    }

    #[test]
    fn one_tap_on_a_touch_screen_presses_once() {
        let tap = [finger_down(1, 50.0, 50.0), finger_up(1, 50.0, 50.0)];
        assert_eq!(followed(&tap), [DOWN_7, UP]);
        let two = [tap.clone(), tap].concat();
        assert_eq!(followed(&two), [DOWN_7, UP, DOWN_7, UP]);
    }

    #[test]
    fn touch_events_alone_press_once() {
        let mut pointers = Pointers::default();
        let [_, start] = finger_down(1, 50.0, 50.0);
        let [_, end] = finger_up(1, 50.0, 50.0);
        assert_eq!(pointers.actions(&start, key_at), [DOWN_7]);
        assert_eq!(pointers.actions(&end, key_at), [UP]);
    }

    #[test]
    fn overlapping_taps_of_two_thumbs_press_both_keys() {
        // 8 goes down before 7 comes up; the calculator lets go of 7 by itself then.
        let steps = [
            finger_down(1, 50.0, 50.0),
            finger_down(2, 150.0, 50.0),
            finger_up(1, 50.0, 50.0),
            finger_up(2, 150.0, 150.0),
        ];
        assert_eq!(followed(&steps), [DOWN_7, DOWN_8, UP]);
        // The second finger comes up first.
        let steps = [
            finger_down(1, 50.0, 50.0),
            finger_down(2, 150.0, 50.0),
            finger_up(2, 150.0, 50.0),
            finger_up(1, 50.0, 50.0),
        ];
        assert_eq!(followed(&steps), [DOWN_7, DOWN_8, UP]);
    }

    #[test]
    fn a_finger_beside_the_keys_does_not_release_a_held_key() {
        let steps = [
            finger_down(1, 50.0, 50.0),
            finger_down(2, 250.0, 50.0),
            finger_up(2, 250.0, 50.0),
        ];
        assert_eq!(followed(&steps), [DOWN_7]);
    }

    #[test]
    fn a_cancelled_touch_releases_the_key() {
        let mut pointers = Pointers::default();
        for events in finger_down(1, 50.0, 50.0) {
            pointers.actions(&events, key_at);
        }
        let cancel = [touch(1, egui::TouchPhase::Cancel, 50.0)];
        assert_eq!(pointers.actions(&cancel, key_at), [UP]);
        assert_eq!(pointers.actions(&[button(50.0, true)], key_at), [DOWN_7]);
    }

    #[test]
    fn ctrl_enter_does_not_press_enter() {
        assert!(keys_from_events(&[key_event(egui::Key::Enter, true, Modifiers::CTRL)]).is_empty());
    }

    #[test]
    fn a_key_release_counts_even_with_a_modifier_and_other_keys_are_ignored() {
        let events = [
            key_event(egui::Key::Backspace, false, Modifiers::COMMAND),
            key_event(egui::Key::A, true, Modifiers::NONE),
            key_event(egui::Key::A, false, Modifiers::NONE),
        ];
        assert_eq!(
            keys_from_events(&events),
            [KeyAction::KeyUp(Key::Backspace)]
        );
    }
}
