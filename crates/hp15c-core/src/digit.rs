//! The [`Digit`] type: a number from 0 to 9.

use crate::error::OutOfRange;
use std::fmt;

/// A decimal digit, 0 to 9.
///
/// Digit keys, FIX/SCI/ENG digit counts, flag numbers and the `n` of a register, a label
/// or `MATRIX n` are all digits. The range is checked when a `Digit` is made, so code
/// that receives one never checks it again, and a saved state that holds a larger number
/// is rejected on load. The saved form is the plain number.
///
/// # Examples
///
/// ```
/// use hp15c_core::Digit;
///
/// assert_eq!(Digit::new(7).map(Digit::get), Some(7));
/// assert_eq!(Digit::new(10), None);
/// assert_eq!(Digit::D3.get(), 3);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8", into = "u8"))]
pub struct Digit(u8);

impl Digit {
    /// The digit 0.
    pub const D0: Digit = Digit(0);
    /// The digit 1.
    pub const D1: Digit = Digit(1);
    /// The digit 2.
    pub const D2: Digit = Digit(2);
    /// The digit 3.
    pub const D3: Digit = Digit(3);
    /// The digit 4.
    pub const D4: Digit = Digit(4);
    /// The digit 5.
    pub const D5: Digit = Digit(5);
    /// The digit 6.
    pub const D6: Digit = Digit(6);
    /// The digit 7.
    pub const D7: Digit = Digit(7);
    /// The digit 8.
    pub const D8: Digit = Digit(8);
    /// The digit 9.
    pub const D9: Digit = Digit(9);

    /// The ten digits, 0 to 9 in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Digit;
    ///
    /// assert_eq!(Digit::ALL.len(), 10);
    /// assert_eq!(Digit::ALL.map(Digit::get), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    /// ```
    pub const ALL: [Digit; 10] = [
        Digit::D0,
        Digit::D1,
        Digit::D2,
        Digit::D3,
        Digit::D4,
        Digit::D5,
        Digit::D6,
        Digit::D7,
        Digit::D8,
        Digit::D9,
    ];

    /// Returns the digit `n`, or `None` if `n` is above 9.
    ///
    /// [`Digit::try_from`] gives a `Result` instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Digit;
    ///
    /// assert_eq!(Digit::new(9), Some(Digit::D9));
    /// assert_eq!(Digit::new(10), None);
    /// ```
    pub const fn new(n: u8) -> Option<Digit> {
        if n <= 9 { Some(Digit(n)) } else { None }
    }

    /// Returns the digit `n`, or 9 if `n` is above 9.
    pub(crate) const fn saturating(n: u8) -> Digit {
        if n <= 9 { Digit(n) } else { Digit(9) }
    }

    /// Returns the value, 0 to 9.
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl From<Digit> for u8 {
    fn from(d: Digit) -> u8 {
        d.0
    }
}

impl From<Digit> for i8 {
    fn from(d: Digit) -> i8 {
        // 0 to 9 fits in an `i8`.
        d.0.cast_signed()
    }
}

impl TryFrom<u8> for Digit {
    type Error = OutOfRange;

    /// Converts `v` to a digit.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] if `v` is above 9. [`Digit::new`] gives an `Option`
    /// instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, OutOfRange};
    ///
    /// assert_eq!(Digit::try_from(7)?, Digit::D7);
    /// assert!(Digit::try_from(12).is_err());
    /// # Ok::<(), OutOfRange>(())
    /// ```
    fn try_from(v: u8) -> Result<Digit, OutOfRange> {
        Digit::new(v).ok_or(OutOfRange::new("digit", u16::from(v)))
    }
}

impl fmt::Display for Digit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_accepts_0_to_9_only() {
        for n in 0..=9 {
            assert_eq!(Digit::new(n).map(Digit::get), Some(n));
        }
        for n in 10..=255 {
            assert_eq!(Digit::new(n), None);
        }
    }

    #[test]
    fn all_lists_the_digits_in_order() {
        for (i, d) in Digit::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(d.get()), i);
        }
    }

    #[test]
    fn converts_to_i8() {
        assert_eq!(i8::from(Digit::D0), 0);
        assert_eq!(i8::from(Digit::D9), 9);
    }

    #[test]
    fn saturating_caps_at_9() {
        assert_eq!(Digit::saturating(9), Digit::D9);
        assert_eq!(Digit::saturating(10), Digit::D9);
        assert_eq!(Digit::saturating(255), Digit::D9);
        assert_eq!(Digit::saturating(4), Digit::D4);
    }

    #[test]
    fn try_from_u8_accepts_0_to_9_only() {
        assert_eq!(Digit::try_from(7), Ok(Digit::D7));
        assert_eq!(
            Digit::try_from(12).unwrap_err().to_string(),
            "invalid digit 12"
        );
        assert!(Digit::try_from(10).is_err());
        assert!(Digit::try_from(255).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn saved_as_a_plain_number() {
        assert_eq!(serde_json::to_string(&Digit::D7).unwrap(), "7");
        assert_eq!(serde_json::from_str::<Digit>("9").unwrap(), Digit::D9);
        assert!(serde_json::from_str::<Digit>("10").is_err());
        assert!(serde_json::from_str::<Digit>("200").is_err());
    }
}
