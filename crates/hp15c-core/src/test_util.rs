//! Helpers shared by the unit tests of the crate.

use crate::Real;

/// Returns the number `±mag × 10^exp10`, negative if `neg`, as [`Real::from_scaled`] does.
pub(crate) fn r(neg: bool, mag: u64, exp10: i32) -> Real {
    Real::from_scaled(neg, mag, exp10)
}
