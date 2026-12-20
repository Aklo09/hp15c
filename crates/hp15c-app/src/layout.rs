//! Where the parts of the app go: how large the calculator is drawn and where the side
//! panel fits, from the size of the window alone.

use eframe::egui::{Vec2, vec2};

/// Width of the side panel beside the calculator, in points.
pub const PANEL_WIDTH: f32 = 300.0;
/// Space kept free around the calculator.
pub const MARGIN: f32 = 8.0;
/// The calculator is never drawn larger than this, however large the window.
const MAX_SCALE: f32 = 1.5;
/// The most the keys are stretched sideways, beyond their own shape.
const MAX_WIDER: f32 = 1.25;
/// The most the keys are stretched upwards, beyond their own shape.
const MAX_TALLER: f32 = 1.5;
/// The scale changes in steps of this size, so that resizing a window does not prepare
/// the letters in every size on the way.
const SCALE_STEP: f32 = 0.02;
/// The height below the calculator that the panel always gets when it goes there.
const MIN_HEIGHT_BELOW: f32 = 160.0;

/// Where the side panel (stack, registers, program) goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelPlace {
    /// To the right of the calculator, on a wide window.
    Beside,
    /// Under the calculator, on a tall window such as a phone held upright.
    Below,
    /// Over the calculator, opened on demand: there is no room next to it, as on a phone
    /// held sideways.
    Over,
}

/// How much the calculator is enlarged in each direction, so that its keys use the space
/// of a screen with another shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    /// Horizontal scale of the keyboard.
    pub x: f32,
    /// Vertical scale of the keyboard, and the scale of the display.
    pub y: f32,
}

impl Scale {
    /// The scale of the text on the keys, which is not stretched.
    pub fn text(self) -> f32 {
        self.x.min(self.y)
    }

    /// The size of something that is `size` at scale 1.
    pub fn apply(self, size: Vec2) -> Vec2 {
        vec2(size.x * self.x, size.y * self.y)
    }
}

/// Where the panel goes in a `window` for a calculator that is `calculator` in size at
/// scale 1.
pub fn panel_place(window: Vec2, calculator: Vec2) -> PanelPlace {
    let height = calculator.y * even_scale(window, calculator) + 2.0 * MARGIN;
    if window.x >= calculator.x + PANEL_WIDTH + 2.0 * MARGIN {
        PanelPlace::Beside
    } else if window.y - height >= MIN_HEIGHT_BELOW {
        PanelPlace::Below
    } else {
        PanelPlace::Over
    }
}

/// How large to draw the calculator, `calculator` in size at scale 1, so that it fits in
/// `space` with its margin.
///
/// It is as large as fits, up to scale 1.5. Where that leaves space at the sides, the keys
/// get up to 1.25 times wider. With the panel below there is height to spare, and they get
/// up to 1.5 times higher, as long as the panel keeps its 160 points.
pub fn scale(space: Vec2, calculator: Vec2, place: PanelPlace) -> Scale {
    let even = even_scale(space, calculator);
    let widest = fit(space, calculator).x;
    let y = if place == PanelPlace::Below {
        let with_panel = fit(space - vec2(0.0, MIN_HEIGHT_BELOW), calculator).y;
        with_panel.min(even * MAX_TALLER).min(MAX_SCALE)
    } else {
        even
    };
    Scale {
        x: step(widest.min(even * MAX_WIDER).min(MAX_SCALE)),
        y: step(y),
    }
}

/// The largest scale in each direction that keeps the margin in `space`.
fn fit(space: Vec2, calculator: Vec2) -> Vec2 {
    let free = space - vec2(2.0 * MARGIN, 2.0 * MARGIN);
    vec2(free.x / calculator.x, free.y / calculator.y)
}

/// The largest scale, the same in both directions, that fits and is not above the limit.
fn even_scale(space: Vec2, calculator: Vec2) -> f32 {
    step(fit(space, calculator).min_elem().min(MAX_SCALE))
}

/// `scale` rounded down to a whole number of steps, at least one.
fn step(scale: f32) -> f32 {
    ((scale / SCALE_STEP + 0.001).floor() * SCALE_STEP).max(SCALE_STEP)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// About the size of the display and keyboard.
    const CALCULATOR: Vec2 = vec2(652.0, 393.0);

    /// The place of the panel and the scale in a window of `x` by `y`, without a panel
    /// beside the calculator.
    fn layout(x: f32, y: f32) -> (PanelPlace, Scale) {
        let place = panel_place(vec2(x, y), CALCULATOR);
        (place, scale(vec2(x, y), CALCULATOR, place))
    }

    #[test]
    fn the_panel_goes_where_there_is_room() {
        let place = |x, y| layout(x, y).0;
        assert_eq!(place(1040.0, 640.0), PanelPlace::Beside, "desktop window");
        assert_eq!(place(1440.0, 800.0), PanelPlace::Beside, "laptop browser");
        assert_eq!(place(844.0, 340.0), PanelPlace::Over, "phone sideways");
        assert_eq!(
            place(667.0, 331.0),
            PanelPlace::Over,
            "small phone sideways"
        );
        assert_eq!(place(390.0, 664.0), PanelPlace::Below, "phone upright");
        assert_eq!(place(820.0, 1106.0), PanelPlace::Below, "tablet upright");
    }

    #[test]
    fn the_calculator_fits_with_its_margin_and_the_panel_below() {
        for x in (200_u16..1600).step_by(37) {
            for y in (200_u16..1200).step_by(41) {
                let (x, y) = (f32::from(x), f32::from(y));
                let (place, scale) = layout(x, y);
                let size = scale.apply(CALCULATOR);
                let panel = if place == PanelPlace::Below {
                    MIN_HEIGHT_BELOW
                } else {
                    0.0
                };
                assert!(size.x <= x - 2.0 * MARGIN + 0.01, "{x} x {y}: {size}");
                assert!(
                    size.y <= y - 2.0 * MARGIN - panel + 0.01,
                    "{x} x {y}: {size}"
                );
            }
        }
    }

    #[test]
    fn keys_stretch_to_the_shape_of_a_phone() {
        // Held sideways they get wider, held upright taller, and the text does not stretch.
        let sideways = layout(844.0, 340.0).1;
        assert!(
            (sideways.x / sideways.y - 1.25).abs() < 0.04,
            "{sideways:?}"
        );
        assert_eq!(sideways.text(), sideways.y);
        let upright = layout(390.0, 664.0).1;
        assert!((upright.y / upright.x - 1.5).abs() < 0.05, "{upright:?}");
        assert_eq!(upright.text(), upright.x);
    }

    #[test]
    fn the_scale_stays_in_range() {
        let large = scale(vec2(5000.0, 5000.0), CALCULATOR, PanelPlace::Beside);
        assert!((large.x - MAX_SCALE).abs() < 1e-4 && (large.y - MAX_SCALE).abs() < 1e-4);
        let none = scale(Vec2::ZERO, CALCULATOR, PanelPlace::Over);
        assert!(none.x > 0.0 && none.y > 0.0);
    }
}
