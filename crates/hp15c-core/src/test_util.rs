//! Helpers shared by the unit tests of the crate.

use crate::Real;

/// Returns the number `±mag × 10^exp10`, negative if `neg`.
pub(crate) fn r(neg: bool, mag: u64, exp10: i32) -> Real {
    let magnitude = Real::from_scaled(mag, exp10);
    if neg { -magnitude } else { magnitude }
}
