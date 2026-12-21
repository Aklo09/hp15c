//! Helpers shared by the unit tests of the crate.

use crate::Real;

/// Returns the number `±mag × 10^exp10`, negative if `neg`.
pub(crate) fn r(neg: bool, mag: u64, exp10: i32) -> Real {
    let magnitude = Real::from_scaled(mag, exp10);
    if neg { -magnitude } else { magnitude }
}

/// Asserts that `$ty::ALL` is exactly the listed variants, in that order.
///
/// The list must name every variant: the `match` inside stops compiling when a variant of
/// `$ty` is missing from it, and the comparison fails when `ALL` has a different length,
/// order or set of variants.
macro_rules! assert_all_is_every_variant {
    ($ty:ident: $($v:ident),+ $(,)?) => {{
        let _exhaustive = |x: $ty| match x {
            $($ty::$v)|+ => {}
        };
        assert_eq!($ty::ALL.to_vec(), vec![$($ty::$v),+]);
    }};
}
pub(crate) use assert_all_is_every_variant;
