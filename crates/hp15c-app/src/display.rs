//! The LCD: ten digit cells, the radix marks and the annunciator row.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use hp15c_core::{Annunciators, Display};

/// Number of character cells the LCD has: a sign position and ten digits.
const CELLS: usize = 11;

/// One cell of the LCD: a character and the radix mark (`.` or `,`) drawn at its
/// lower right, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// The character in the cell; a space for a blank cell.
    pub ch: char,
    /// The `.` or `,` that belongs to this cell.
    pub mark: Option<char>,
}

/// Splits the display text into LCD cells.
///
/// Every character other than `.` and `,` is one cell. A `.` or `,` belongs to the cell
/// before it, which may be a blank, as in `001-  44 .3`. A mark with no free cell before
/// it (at the start, or after another mark) gets a blank cell of its own.
pub fn cells(text: &str) -> Vec<Cell> {
    let mut out: Vec<Cell> = Vec::new();
    for c in text.chars() {
        if c == '.' || c == ',' {
            match out.last_mut() {
                Some(cell) if cell.mark.is_none() => cell.mark = Some(c),
                _ => out.push(Cell {
                    ch: ' ',
                    mark: Some(c),
                }),
            }
        } else {
            out.push(Cell { ch: c, mark: None });
        }
    }
    out
}

/// The cells to draw for the display text: [`cells`] with the sign cell in front.
///
/// The core's text has no leading blank for a positive number, but the LCD always has a
/// sign position before its ten digits. When the text does not start with `-`, a blank
/// cell is put in front, so a positive and a negative number line up.
pub fn lcd_cells(text: &str) -> Vec<Cell> {
    let mut out = cells(text);
    if out.first().is_none_or(|c| c.ch != '-') {
        out.insert(
            0,
            Cell {
                ch: ' ',
                mark: None,
            },
        );
    }
    out
}

/// Whether blinking digits are lit at `time` (seconds): they toggle every 0.25 s, so
/// they blink at 2 Hz. Steady digits are always lit.
pub fn digits_lit(blinking: bool, time: f64) -> bool {
    !blinking || (time * 4.0).rem_euclid(2.0) < 1.0
}

/// The six annunciator slots in display order, each with its label and whether it is on.
/// The angle slot reads `GRAD` when grads are selected and `RAD` otherwise, and is on
/// for either.
pub fn annunciator_slots(a: &Annunciators) -> [(&'static str, bool); 6] {
    [
        ("USER", a.user),
        ("f", a.f),
        ("g", a.g),
        (if a.grad { "GRAD" } else { "RAD" }, a.rad || a.grad),
        ("C", a.complex),
        ("PRGM", a.prgm),
    ]
}

const LCD_BACKGROUND: Color32 = Color32::from_rgb(160, 176, 150);
const LCD_INK: Color32 = Color32::from_rgb(28, 34, 26);
const CELL_SIZE: Vec2 = Vec2::new(28.0, 40.0);
/// Space between the LCD's top edge and the digit cells.
const TOP_MARGIN: f32 = 6.0;
/// Height of the annunciator row, which sits right under the digit cells.
const ANNUNCIATOR_ROW: f32 = 14.0;
/// Space between the annunciator row and the LCD's bottom edge.
const BOTTOM_MARGIN: f32 = 4.0;

/// A small count as `f32`; counts above 65535 give 0, which no caller reaches.
pub fn to_f32(n: usize) -> f32 {
    u16::try_from(n).map_or(0.0, f32::from)
}

/// Draws the LCD for `display`, using `time` (egui's clock, in seconds) for blinking.
/// While the display blinks it asks `ui` for repaints.
pub fn show(ui: &mut Ui, display: &Display, time: f64) {
    let width = CELL_SIZE.x * to_f32(CELLS) + 24.0;
    let height = TOP_MARGIN + CELL_SIZE.y + ANNUNCIATOR_ROW + BOTTOM_MARGIN;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(6), LCD_BACKGROUND);
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(2.0, Color32::from_gray(50)),
        StrokeKind::Inside,
    );

    if display.blinking {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(125));
    }
    if digits_lit(display.blinking, time) {
        let digit_font = FontId::monospace(36.0);
        let mark_font = FontId::monospace(24.0);
        let origin = rect.min + Vec2::new(12.0, TOP_MARGIN);
        for (i, cell) in lcd_cells(&display.text).iter().enumerate() {
            let cell_rect =
                Rect::from_min_size(origin + Vec2::new(CELL_SIZE.x * to_f32(i), 0.0), CELL_SIZE);
            painter.text(
                cell_rect.center(),
                Align2::CENTER_CENTER,
                cell.ch,
                digit_font.clone(),
                LCD_INK,
            );
            if let Some(mark) = cell.mark {
                painter.text(
                    cell_rect.right_bottom() + Vec2::new(0.0, -2.0),
                    Align2::CENTER_BOTTOM,
                    mark,
                    mark_font.clone(),
                    LCD_INK,
                );
            }
        }
    }

    let slots = annunciator_slots(&display.annunciators);
    let slot_width = (rect.width() - 24.0) / to_f32(slots.len());
    let y = rect.top() + TOP_MARGIN + CELL_SIZE.y + ANNUNCIATOR_ROW / 2.0;
    for (i, (label, on)) in slots.into_iter().enumerate() {
        if on {
            painter.text(
                egui::pos2(rect.left() + 12.0 + slot_width * (to_f32(i) + 0.5), y),
                Align2::CENTER_CENTER,
                label,
                FontId::monospace(12.0),
                LCD_INK,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The characters of `cells` as a string, with each mark shown after its cell.
    fn render(text: &str) -> String {
        cells(text)
            .iter()
            .map(|c| match c.mark {
                Some(m) => format!("{}{m}", c.ch),
                None => c.ch.to_string(),
            })
            .collect::<Vec<_>>()
            .join("|")
    }

    #[test]
    fn marks_join_the_cell_before_them() {
        assert_eq!(render("1,234.5678"), "1,|2|3|4.|5|6|7|8");
        assert_eq!(cells("1,234.5678").len(), 8);
    }

    #[test]
    fn mark_can_follow_a_blank_cell() {
        let c = cells("001-  44 .3");
        assert_eq!(c.len(), 10);
        assert_eq!(
            c[8],
            Cell {
                ch: ' ',
                mark: Some('.')
            }
        );
        assert_eq!(
            c[9],
            Cell {
                ch: '3',
                mark: None
            }
        );
    }

    #[test]
    fn exponent_gap_is_blank_cells() {
        let c = cells("1       00");
        assert_eq!(c.len(), 10);
        assert!(c[1..8].iter().all(|c| c.ch == ' ' && c.mark.is_none()));
        assert_eq!(render("-1.2345  -06"), "-|1.|2|3|4|5| | |-|0|6");
        assert_eq!(cells("-1.2345  -06").len(), 11);
    }

    #[test]
    fn plain_text_is_one_cell_per_character() {
        assert_eq!(cells(" Error  4").len(), 9);
        assert!(cells(" Error  4").iter().all(|c| c.mark.is_none()));
        assert_eq!(cells(" Error  4")[6].ch, ' ');
    }

    #[test]
    fn sign_cell_is_reserved() {
        let positive = lcd_cells("1.2345  -06");
        let negative = lcd_cells("-1.2345   06");
        assert_eq!(positive.len(), 11);
        assert_eq!(negative.len(), 11);
        assert_eq!(positive[0].ch, ' ');
        assert_eq!(negative[0].ch, '-');
        // The exponent digits (the last two cells) coincide.
        assert_eq!(positive[9..], negative[9..]);
        assert_eq!(lcd_cells("001-42,21,11").len(), 11);
        assert_eq!(lcd_cells("-1,234,567,890").len(), 11);
        assert_eq!(lcd_cells("A--   2  2").len(), 11);
        assert_eq!(lcd_cells("C    23  2").len(), 11);
    }

    #[test]
    fn stray_marks_get_a_blank_cell() {
        assert_eq!(cells(".5").len(), 2);
        assert_eq!(
            cells(".5")[0],
            Cell {
                ch: ' ',
                mark: Some('.')
            }
        );
        assert_eq!(cells("1..").len(), 2);
        assert!(cells("").is_empty());
    }

    #[test]
    fn blinking_toggles_at_two_hertz() {
        assert!(digits_lit(false, 0.3));
        assert!(digits_lit(true, 0.0));
        assert!(!digits_lit(true, 0.3));
        assert!(digits_lit(true, 0.5));
        assert!(!digits_lit(true, 0.8));
    }

    #[test]
    fn annunciators_follow_the_flags() {
        let a = Annunciators {
            grad: true,
            prgm: true,
            ..Annunciators::default()
        };
        let slots = annunciator_slots(&a);
        assert_eq!(slots[3], ("GRAD", true));
        assert_eq!(slots[5], ("PRGM", true));
        assert_eq!(slots[0], ("USER", false));
        assert_eq!(
            annunciator_slots(&Annunciators::default())[3],
            ("RAD", false)
        );
    }
}
