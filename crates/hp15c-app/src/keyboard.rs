//! The 39-key keyboard: layout, drawing and the PC keyboard map.

use crate::display::to_f32;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use hp15c_core::Key;

/// Number of columns of the keyboard.
pub const COLUMNS: usize = 10;
/// Number of rows of the keyboard.
pub const ROWS: usize = 4;

/// Where a key sits on the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPos {
    /// Row of the key's top edge, 0 to 3 from the top.
    pub row: usize,
    /// Column, 0 to 9 from the left.
    pub col: usize,
    /// How many rows the key spans: 2 for ENTER, 1 for every other key.
    pub height: usize,
}

/// The position of `key` on the keyboard.
///
/// `Key::ALL` lists the keys row by row. Rows 0 to 2 hold ten keys each. ENTER is the
/// sixth key of row 2 and also covers the sixth column of row 3, so row 3 holds nine
/// keys and skips that column.
pub fn position(key: Key) -> KeyPos {
    let index = Key::ALL.iter().position(|&k| k == key).unwrap_or(0);
    let (row, col) = (index / COLUMNS, index % COLUMNS);
    let enter_col = 5;
    let col = if row == 3 && col >= enter_col {
        col + 1
    } else {
        col
    };
    KeyPos {
        row,
        col,
        height: if key == Key::Enter { 2 } else { 1 },
    }
}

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
    Some(match c {
        '0' => Key::D0,
        '1' => Key::D1,
        '2' => Key::D2,
        '3' => Key::D3,
        '4' => Key::D4,
        '5' => Key::D5,
        '6' => Key::D6,
        '7' => Key::D7,
        '8' => Key::D8,
        '9' => Key::D9,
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

/// The calculator keys pressed by `events`, in order.
///
/// Characters come from [`egui::Event::Text`] (so that `+` and `*` work on any layout)
/// and Enter and Backspace from [`egui::Event::Key`]. Each PC key is handled in one of
/// the two ways only, so nothing is pressed twice. Key events with Ctrl, Alt or Cmd
/// held are ignored.
pub fn keys_from_events(events: &[egui::Event]) -> Vec<Key> {
    let mut keys = Vec::new();
    for event in events {
        match event {
            egui::Event::Text(text) => keys.extend(text.chars().filter_map(text_key)),
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if !modifiers.command && !modifiers.alt => keys.extend(named_key(*key)),
            _ => {}
        }
    }
    keys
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

/// A one-line summary of the PC keyboard map, shown under the keyboard.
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

/// Total size of the keyboard in points.
pub fn size() -> Vec2 {
    let pitch_y = GOLD_BAND + KEY_SIZE.y + GAP;
    Vec2::new(
        to_f32(COLUMNS) * (KEY_SIZE.x + GAP) - GAP,
        to_f32(ROWS) * pitch_y - GAP + BRACKET_BAND,
    )
}

/// The rectangle of a key's body, relative to the keyboard's top left corner.
fn key_rect(origin: Pos2, pos: KeyPos) -> Rect {
    let pitch_y = GOLD_BAND + KEY_SIZE.y + GAP;
    let bracket = if pos.row >= 2 { BRACKET_BAND } else { 0.0 };
    let x = origin.x + to_f32(pos.col) * (KEY_SIZE.x + GAP);
    let y = origin.y + to_f32(pos.row) * pitch_y + GOLD_BAND + bracket;
    let height = to_f32(pos.height) * KEY_SIZE.y + to_f32(pos.height - 1) * (GAP + GOLD_BAND);
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(KEY_SIZE.x, height))
}

/// Draws the keyboard and returns the key clicked this frame, if any. Every label comes
/// from [`Key::labels`].
pub fn show(ui: &mut Ui) -> Option<Key> {
    let (area, _) = ui.allocate_exact_size(size(), Sense::hover());
    let painter = ui.painter_at(area.expand(2.0));
    let mut clicked = None;
    let label_font = FontId::proportional(PRIMARY_SIZE);
    let small_font = FontId::proportional(SHIFTED_SIZE);

    for key in Key::ALL {
        let labels = key.labels();
        let rect = key_rect(area.min, position(key));
        let response = ui.interact(
            rect,
            egui::Id::unique(("key", key.mnemonic())),
            Sense::CLICK,
        );
        if response.clicked() {
            clicked = Some(key);
        }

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

        let face_top = rect.bottom() - FACE_HEIGHT;
        let top_center = Pos2::new(rect.center().x, (rect.top() + face_top) / 2.0);
        if position(key).height > 1 {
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
            let center = Pos2::new(rect.center().x, rect.top() - GOLD_BAND / 2.0);
            paint_label(&painter, center, gold, &small_font, GOLD);
        }
        if labels.bracket.is_some() {
            draw_bracket(&painter, area.min, key);
        }
    }
    clicked
}

/// Draws the bracket label (CLEAR) over the group of keys that carry it. The first key
/// of the group draws the whole bracket, spanning the group; the others draw nothing.
fn draw_bracket(painter: &egui::Painter, origin: Pos2, key: Key) {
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
        key_rect(origin, position(first)),
        key_rect(origin, position(last)),
    );
    let y = left.top() - GOLD_BAND - 5.0;
    let (x0, x1) = (left.left() + 4.0, right.right() - 4.0);
    let mid = (x0 + x1) / 2.0;
    let stroke = Stroke::new(1.0, GOLD);
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(SHIFTED_SIZE), GOLD);
    let half = galley.size().x / 2.0 + 4.0;
    painter.line_segment([Pos2::new(x0, y), Pos2::new(mid - half, y)], stroke);
    painter.line_segment([Pos2::new(mid + half, y), Pos2::new(x1, y)], stroke);
    painter.line_segment([Pos2::new(x0, y), Pos2::new(x0, y + 5.0)], stroke);
    painter.line_segment([Pos2::new(x1, y), Pos2::new(x1, y + 5.0)], stroke);
    let top_left = Pos2::new(mid - galley.size().x / 2.0, y - galley.size().y / 2.0);
    painter.galley(top_left, galley, GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers};
    use std::collections::HashSet;

    #[test]
    fn every_key_has_exactly_one_position() {
        let mut cells = HashSet::new();
        for key in Key::ALL {
            let p = position(key);
            for row in p.row..p.row + p.height {
                assert!(row < ROWS && p.col < COLUMNS);
                assert!(cells.insert((row, p.col)), "{key:?} overlaps another key");
            }
        }
        assert_eq!(Key::ALL.len(), 39);
        // 4 rows of 10 cells, all covered.
        assert_eq!(cells.len(), ROWS * COLUMNS);
    }

    #[test]
    fn enter_alone_is_two_rows_tall() {
        for key in Key::ALL {
            let expected = if key == Key::Enter { 2 } else { 1 };
            assert_eq!(position(key).height, expected, "{key:?}");
        }
        let enter = position(Key::Enter);
        assert_eq!((enter.row, enter.col), (2, 5));
    }

    #[test]
    fn rows_have_ten_ten_ten_and_nine_keys() {
        let mut counts = [0; ROWS];
        for key in Key::ALL {
            counts[position(key).row] += 1;
        }
        assert_eq!(counts, [10, 10, 10, 9]);
        assert_eq!(
            position(Key::On),
            KeyPos {
                row: 3,
                col: 0,
                height: 1
            }
        );
        assert_eq!(position(Key::D0).col, 6);
    }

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
            [Key::Subtract, Key::Enter, Key::Backspace, Key::D1, Key::D2]
        );
    }
}
