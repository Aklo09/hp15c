//! The reduction of a radian angle by multiples of π/2, shared by [`sci`](super::sci) and
//! [`complex`](super::complex).
//!
//! An angle `x` is split into `k·π/2 + r` with |r| ≤ π/4 by an exact subtraction in 128-bit
//! decimal arithmetic, with π/2 held to many decimals. The sine and cosine of `r` are then
//! rotated by `k` quadrants. This keeps the digits of `x` that `f64` cannot hold when `x`
//! is near a multiple of π/2.

use crate::invariant::Invariant;

/// π/2 to 36 decimals, as an integer, truncated.
pub(super) const HALF_PI_E36: u128 = 1_570_796_326_794_896_619_231_321_691_639_751_442;

/// π/2 to 29 decimals, as an integer, rounded: 1.57079632679489661923132169164.
///
/// The truncated 29th decimal of [`HALF_PI_E36`] is 3, and the digits after it round it up
/// to 4.
pub(super) const HALF_PI_E29: u128 = (HALF_PI_E36 + 5_000_000) / 10_000_000;

/// The radian angle from which the sine and cosine are not reduced exactly, `10⁸`.
///
/// Below it `x × 10^29` fits in `u128`, so the reduction uses 128-bit arithmetic. Larger
/// arguments use the plain `f64` sine and cosine.
pub(super) const RADIAN_REDUCTION_LIMIT: u64 = 100_000_000;

/// Returns the sine and cosine of `quadrant × π/2 + a`, given those of `a`.
pub(super) fn rotate(quadrant: u128, s0: f64, c0: f64) -> (f64, f64) {
    match quadrant % 4 {
        0 => (s0, c0),
        1 => (c0, -s0),
        2 => (-s0, -c0),
        _ => (-c0, s0),
    }
}

/// Splits a scaled angle into a multiple `k` of π/2 and a signed remainder `r`.
///
/// `scaled` is the angle in units of `10^−decimals` and `half_pi` is π/2 in the same
/// units. `k` is the nearest multiple, so that the angle is `k·π/2 + r`. Returns `k` and
/// `r` in radians, converted to `f64`.
pub(super) fn reduce_by_half_pi(scaled: u128, half_pi: u128, decimals: u32) -> (u128, f64) {
    let k = (scaled + half_pi / 2) / half_pi;
    let product = k * half_pi;
    let (negative, magnitude) = if scaled >= product {
        (false, scaled - product)
    } else {
        (true, product - scaled)
    };
    let r: f64 = format!("{magnitude}e-{decimals}").parse().or_invariant(0.0);
    (k, if negative { -r } else { r })
}
