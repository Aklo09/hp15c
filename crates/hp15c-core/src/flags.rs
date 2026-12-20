//! Status flags 0 to 9.

use crate::error::Error;

/// Number of flags (0 to 9).
const FLAG_COUNT: usize = 10;

/// Index of the complex-mode flag.
pub const COMPLEX: u8 = 8;

/// Index of the overflow flag.
pub const OVERFLOW: u8 = 9;

/// Position of the complex-mode flag in `Flags::bits`.
const COMPLEX_BIT: usize = COMPLEX as usize;

/// Position of the overflow flag in `Flags::bits`.
const OVERFLOW_BIT: usize = OVERFLOW as usize;

/// Flags 0 to 9.
///
/// Flag 8 is complex mode and flag 9 is overflow; the others are plain storage. The flag
/// is only the stored bit: [`Calculator`](crate::Calculator) sets and clears flag 8 together
/// with the creation and discarding of the imaginary stack.
/// Flag 9 is set when an operation overflows, which makes the display blink until `←`
/// or ON is pressed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Flags {
    bits: [bool; FLAG_COUNT],
}

impl Flags {
    /// Returns `true` if flag `n` is set.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperFlag`] if `n` is above 9.
    pub fn get(&self, n: u8) -> Result<bool, Error> {
        self.bits
            .get(usize::from(n))
            .copied()
            .ok_or(Error::ImproperFlag)
    }

    /// Sets or clears flag `n`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperFlag`] if `n` is above 9.
    pub fn put(&mut self, n: u8, value: bool) -> Result<(), Error> {
        let bit = self
            .bits
            .get_mut(usize::from(n))
            .ok_or(Error::ImproperFlag)?;
        *bit = value;
        Ok(())
    }

    /// Returns `true` if the complex-mode flag (flag 8) is set.
    pub fn complex(&self) -> bool {
        self.bits[COMPLEX_BIT]
    }

    /// Returns `true` if the overflow flag (flag 9) is set.
    pub fn overflow(&self) -> bool {
        self.bits[OVERFLOW_BIT]
    }

    /// Sets or clears the overflow flag (flag 9).
    pub fn set_overflow(&mut self, value: bool) {
        self.bits[OVERFLOW_BIT] = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_store_and_range_check() {
        let mut f = Flags::default();
        assert_eq!(f.get(3), Ok(false));
        f.put(3, true).unwrap();
        assert_eq!(f.get(3), Ok(true));
        assert_eq!(f.get(10), Err(Error::ImproperFlag));
        assert_eq!(f.put(10, true), Err(Error::ImproperFlag));
        f.set_overflow(true);
        assert!(f.overflow());
        f.set_overflow(false);
        assert!(!f.overflow());
    }
}
