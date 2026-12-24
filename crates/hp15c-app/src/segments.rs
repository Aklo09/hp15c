//! The characters of the LCD, drawn as seven-segment shapes.
//!
//! The segments have the usual names: `a` is the top bar, `b` and `c` the right side from
//! top to bottom, `d` the bottom bar, `e` and `f` the left side from bottom to top, and
//! `g` the middle bar.

use eframe::egui::{Color32, Pos2, Rect, Shape, Stroke, pos2};
use hp15c_core::{CellMark, LcdCell};

const A: u8 = 1;
const B: u8 = 1 << 1;
const C: u8 = 1 << 2;
const D: u8 = 1 << 3;
const E: u8 = 1 << 4;
const F: u8 = 1 << 5;
const G: u8 = 1 << 6;

/// Returns the segments that draw `ch`, or 0 for a blank and for a character the display
/// never shows.
///
/// `raised` selects the letters of `running`, where `r`, `u` and `n` are in the upper half
/// of the cell. Everywhere else they are in the lower half.
// The original firmware, run in a simulator, gives these segments, except for the `u` of a
// program line (`001u`): the firmware lights B | F | G, the raised `u`. It is drawn low
// here until a real calculator settles it.
fn lit(ch: char, raised: bool) -> u8 {
    match ch {
        '0' => A | B | C | D | E | F,
        '1' | 'l' => B | C,
        '2' => A | B | D | E | G,
        '3' => A | B | C | D | G,
        '4' => B | C | F | G,
        '5' => A | C | D | F | G,
        '6' => A | C | D | E | F | G,
        '7' => A | B | C,
        '8' => A | B | C | D | E | F | G,
        '9' | 'g' => A | B | C | D | F | G,
        '-' => G,
        'A' => A | B | C | E | F | G,
        'b' => C | D | E | F | G,
        'C' => A | D | E | F,
        'd' => B | C | D | E | G,
        'E' => A | D | E | F | G,
        'i' => B,
        'o' => C | D | E | G,
        'r' if raised => A | F,
        'r' => E | G,
        'u' if raised => B | F | G,
        'u' => C | D | E,
        'n' if raised => A | B | F,
        'n' => C | E | G,
        _ => 0,
    }
}

// The shapes below are in units of 1/156 of the cell width. They are upright, with the
// origin at the top left of the digit; `place` slants them. The proportions are those of a
// photo of an HP-15C.

/// The cell width, which is the distance between two digits.
const CELL_WIDTH: f32 = 156.0;
/// The height of a digit.
const HEIGHT: f32 = 145.0;
/// How far the top of a digit leans to the right of its bottom.
const LEAN: f32 = 8.0;
/// The place of the digit's bottom left corner in the cell, from the left, and of its top
/// edge, from the top.
const ORIGIN: [f32; 2] = [13.0, 33.0];

/// The outline of each segment, all convex, with the bit that lights it.
const SEGMENTS: [(u8, &[[f32; 2]]); 7] = [
    (A, &[[3.0, 0.0], [83.0, 0.0], [62.0, 21.0], [24.0, 21.0]]),
    (B, &[[86.0, 3.0], [86.0, 70.5], [65.0, 60.0], [65.0, 24.0]]),
    (
        C,
        &[[86.0, 74.5], [86.0, 142.0], [65.0, 121.0], [65.0, 85.0]],
    ),
    (
        D,
        &[[24.0, 124.0], [62.0, 124.0], [83.0, 145.0], [3.0, 145.0]],
    ),
    (E, &[[0.0, 74.5], [21.0, 85.0], [21.0, 121.0], [0.0, 142.0]]),
    (F, &[[0.0, 3.0], [21.0, 24.0], [21.0, 60.0], [0.0, 70.5]]),
    (
        G,
        &[
            [3.0, 72.5],
            [24.0, 62.0],
            [62.0, 62.0],
            [83.0, 72.5],
            [62.0, 83.0],
            [24.0, 83.0],
        ],
    ),
];

/// The point: a square with its corners cut, on the baseline after the digit.
const POINT: &[[f32; 2]] = &[
    [107.0, 117.0],
    [125.0, 117.0],
    [130.0, 122.0],
    [130.0, 140.0],
    [125.0, 145.0],
    [107.0, 145.0],
    [102.0, 140.0],
    [102.0, 122.0],
];
/// The tail that makes a comma of the point.
const TAIL: &[[f32; 2]] = &[
    [108.0, 149.0],
    [129.0, 149.0],
    [114.0, 176.0],
    [99.0, 176.0],
];

/// Returns the point of the screen for `[x, y]` of a shape in the cell `rect`.
fn place([x, y]: [f32; 2], rect: Rect) -> Pos2 {
    let unit = rect.width() / CELL_WIDTH;
    let lean = LEAN * (1.0 - y / HEIGHT);
    pos2(
        rect.left() + (ORIGIN[0] + x + lean) * unit,
        rect.top() + (ORIGIN[1] + y) * unit,
    )
}

/// Returns the shapes that draw `cell` in `rect`, in the colour `ink`.
///
/// The width of `rect` sets the size. `raised` is `true` for the cells of `running`, whose
/// letters differ from those of other displays.
pub fn shapes(cell: LcdCell, raised: bool, rect: Rect, ink: Color32) -> Vec<Shape> {
    let on = lit(cell.ch, raised);
    let marks: &[&[[f32; 2]]] = match cell.mark {
        None => &[],
        Some(CellMark::Point) => &[POINT],
        Some(CellMark::Comma) => &[POINT, TAIL],
    };
    SEGMENTS
        .iter()
        .filter(|(bit, _)| on & bit != 0)
        .map(|(_, outline)| *outline)
        .chain(marks.iter().copied())
        .map(|outline| {
            let points = outline.iter().map(|&p| place(p, rect)).collect();
            Shape::convex_polygon(points, ink, Stroke::NONE)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;
    use hp15c_core::{Calculator, Key};

    fn cell(ch: char, mark: Option<CellMark>) -> LcdCell {
        LcdCell { ch, mark }
    }

    /// Pseudo-random keys, held until their timeout, reach no character without segments.
    #[test]
    fn every_character_of_the_display_has_segments() {
        let mut calc = Calculator::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut state: u32 = 15;
        for _ in 0..50_000 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let i = usize::try_from(state >> 16).unwrap() % Key::ALL.len();
            calc.hold(Key::ALL[i]);
            seen.extend(calc.display().text.chars());
            calc.hold_timeout();
            seen.extend(calc.display().text.chars());
            calc.release();
            seen.extend(calc.display().text.chars());
        }
        // The rarer displays, so that the test does not depend on the walk.
        seen.extend("0123456789 -., running null Error AbCdE 001u".chars());
        for ch in seen {
            if !matches!(ch, ' ' | '.' | ',') {
                assert_ne!(lit(ch, false), 0, "{ch:?}");
                assert_ne!(lit(ch, true), 0, "{ch:?}");
            }
        }
    }

    #[test]
    fn characters_that_differ_have_different_segments() {
        let digits: std::collections::BTreeSet<u8> = ('0'..='9').map(|c| lit(c, false)).collect();
        assert_eq!(digits.len(), 10);
        // Only the upper half: none of the segments c, d and e.
        for ch in "runi".chars() {
            assert_eq!(lit(ch, true) & (C | D | E), 0, "{ch:?}");
        }
        // Only the lower half: none of a, b and f.
        for ch in "run".chars() {
            assert_eq!(lit(ch, false) & (A | B | F), 0, "{ch:?}");
        }
    }

    #[test]
    fn a_cell_draws_its_segments_and_its_mark() {
        let rect = Rect::from_min_size(pos2(5.0, 7.0), vec2(28.0, 40.0));
        let count = |ch, mark| shapes(cell(ch, mark), false, rect, Color32::BLACK).len();
        assert_eq!(count(' ', None), 0);
        assert_eq!(count('8', None), 7);
        assert_eq!(count('1', Some(CellMark::Point)), 3);
        assert_eq!(count(' ', Some(CellMark::Comma)), 2);
    }

    #[test]
    fn shapes_stay_inside_the_cell() {
        let rect = Rect::from_min_size(pos2(5.0, 7.0), vec2(28.0, 40.0));
        for shape in shapes(
            cell('8', Some(CellMark::Comma)),
            false,
            rect,
            Color32::BLACK,
        ) {
            let bounds = shape.visual_bounding_rect();
            assert!(rect.contains_rect(bounds), "{bounds:?}");
        }
    }
}
