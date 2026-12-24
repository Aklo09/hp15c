//! The LCD: a sign cell and ten digit cells, the marks and the annunciator row.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use hp15c_core::{Annunciators, Lcd};

use crate::segments;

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

/// The display while a program runs, whose letters have segments of their own.
const RUNNING: &str = " running";

const LCD_BACKGROUND: Color32 = Color32::from_rgb(200, 197, 173);
const LCD_INK: Color32 = Color32::from_rgb(28, 34, 26);
const CELL_SIZE: Vec2 = Vec2::new(28.0, 40.0);
/// Space between the LCD's sides and the cells.
const SIDE_MARGIN: f32 = 12.0;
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

/// Size of the LCD in points, at scale 1.
pub fn size() -> Vec2 {
    Vec2::new(
        CELL_SIZE.x * to_f32(Lcd::CELLS) + 2.0 * SIDE_MARGIN,
        TOP_MARGIN + CELL_SIZE.y + ANNUNCIATOR_ROW + BOTTOM_MARGIN,
    )
}

/// Draws the LCD for `display`, `scale` times its normal size, using `time` (egui's clock,
/// in seconds) for blinking. While the display blinks it asks `ui` for repaints.
pub fn show(ui: &mut Ui, display: &Lcd, time: f64, scale: f32) {
    let (rect, _) = ui.allocate_exact_size(size() * scale, Sense::hover());
    let painter = ui.painter_at(rect);
    let cell_size = CELL_SIZE * scale;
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
        let raised = display.text == RUNNING;
        let origin = rect.min + Vec2::new(SIDE_MARGIN, TOP_MARGIN) * scale;
        for (i, cell) in display.cells().into_iter().enumerate() {
            let cell_rect =
                Rect::from_min_size(origin + Vec2::new(cell_size.x * to_f32(i), 0.0), cell_size);
            painter.extend(segments::shapes(cell, raised, cell_rect, LCD_INK));
        }
    }

    let slots = annunciator_slots(&display.annunciators);
    let margin = SIDE_MARGIN * scale;
    let slot_width = (rect.width() - 2.0 * margin) / to_f32(slots.len());
    let y = rect.top() + (TOP_MARGIN + CELL_SIZE.y + ANNUNCIATOR_ROW / 2.0) * scale;
    for (i, (label, on)) in slots.into_iter().enumerate() {
        if on {
            painter.text(
                egui::pos2(rect.left() + margin + slot_width * (to_f32(i) + 0.5), y),
                Align2::CENTER_CENTER,
                label,
                FontId::monospace(12.0 * scale),
                LCD_INK,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blinking_toggles_at_two_hertz() {
        assert!(digits_lit(false, 0.3));
        assert!(digits_lit(true, 0.0));
        assert!(!digits_lit(true, 0.3));
        assert!(digits_lit(true, 0.5));
        assert!(!digits_lit(true, 0.8));
    }

    #[test]
    fn the_text_of_a_running_program_is_recognised() {
        let mut calc = hp15c_core::Calculator::new();
        calc.press_keys("g R/S f SST sqrt GTO sqrt g R/S GSB sqrt")
            .unwrap();
        assert_eq!(calc.display().text, RUNNING);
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
