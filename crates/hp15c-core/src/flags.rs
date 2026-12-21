//! Status flags 0 to 9.

use crate::Digit;

/// Number of flags (0 to 9).
const FLAG_COUNT: usize = 10;

// One flag per digit, so indexing `bits` by a `Digit` cannot go out of range.
const _: () = assert!(FLAG_COUNT == Digit::ALL.len());

/// Index of the complex-mode flag.
pub const COMPLEX: Digit = Digit::D8;

/// Index of the overflow flag.
pub const OVERFLOW: Digit = Digit::D9;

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
    pub fn get(&self, n: Digit) -> bool {
        self.bits[usize::from(n.get())]
    }

    /// Sets or clears flag `n`.
    pub fn put(&mut self, n: Digit, value: bool) {
        self.bits[usize::from(n.get())] = value;
    }

    /// Returns `true` if the complex-mode flag (flag 8) is set.
    pub fn complex(&self) -> bool {
        self.get(COMPLEX)
    }

    /// Returns `true` if the overflow flag (flag 9) is set.
    pub fn overflow(&self) -> bool {
        self.get(OVERFLOW)
    }

    /// Sets or clears the overflow flag (flag 9).
    pub fn set_overflow(&mut self, value: bool) {
        self.put(OVERFLOW, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_store() {
        let mut f = Flags::default();
        assert!(!f.get(Digit::D3));
        f.put(Digit::D3, true);
        assert!(f.get(Digit::D3));
        f.set_overflow(true);
        assert!(f.overflow());
        assert!(f.get(Digit::D9));
        f.set_overflow(false);
        assert!(!f.overflow());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn saved_as_ten_booleans() {
        let mut f = Flags::default();
        f.put(Digit::D1, true);
        f.put(Digit::D8, true);
        let json = serde_json::to_string(&f).unwrap();
        assert_eq!(
            json,
            r#"{"bits":[false,true,false,false,false,false,false,false,true,false]}"#
        );
        assert_eq!(serde_json::from_str::<Flags>(&json).unwrap(), f);
    }
}
