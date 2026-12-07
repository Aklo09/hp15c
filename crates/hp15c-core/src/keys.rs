//! The 39 physical keys of the HP-15C and their text mnemonics.

use crate::digit::Digit;
use thiserror::Error;

macro_rules! define_keys {
    ($( $(#[$doc:meta])* $name:ident, $mnemonic:literal, $code:literal; )*) => {
        /// A physical key of the HP-15C.
        ///
        /// Variants are named after the key's primary label. The shifted functions
        /// (gold `f` and blue `g` labels) are reached by pressing [`Key::F`] or
        /// [`Key::G`] first.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum Key {
            $( $(#[$doc])* $name, )*
        }

        impl Key {
            /// All 39 keys in keyboard order (row by row, left to right).
            pub const ALL: [Key; 39] = [ $( Key::$name, )* ];

            /// The HP keycode: row × 10 + column, with column 10 written as 0. Digit
            /// keys use the digit itself (so `0` is 0 and `7` is 7).
            pub fn keycode(self) -> u8 {
                match self { $( Key::$name => $code, )* }
            }

            /// The text mnemonic of the key, for example `"R/S"` or `"x<>y"`.
            pub fn mnemonic(self) -> &'static str {
                match self { $( Key::$name => $mnemonic, )* }
            }
        }
    };
}

define_keys! {
    /// `√x` (f A, g x²).
    Sqrt, "sqrt", 11;
    /// `eˣ` (f B, g LN).
    Ex, "ex", 12;
    /// `10ˣ` (f C, g LOG).
    TenX, "10x", 13;
    /// `yˣ` (f D, g %).
    Yx, "yx", 14;
    /// `1/x` (f E, g Δ%).
    Reciprocal, "1/x", 15;
    /// `CHS` (f MATRIX, g ABS).
    Chs, "CHS", 16;
    /// Digit 7 (f FIX, g DEG).
    D7, "7", 7;
    /// Digit 8 (f SCI, g RAD).
    D8, "8", 8;
    /// Digit 9 (f ENG, g GRD).
    D9, "9", 9;
    /// `÷` (f SOLVE, g x≤y).
    Divide, "/", 10;
    /// `SST` (f LBL, g BST).
    Sst, "SST", 21;
    /// `GTO` (f HYP, g HYP⁻¹).
    Gto, "GTO", 22;
    /// `SIN` (f DIM, g SIN⁻¹).
    Sin, "SIN", 23;
    /// `COS` (f (i), g COS⁻¹).
    Cos, "COS", 24;
    /// `TAN` (f I, g TAN⁻¹).
    Tan, "TAN", 25;
    /// `EEX` (f RESULT, g π).
    Eex, "EEX", 26;
    /// Digit 4 (f x⇄, g SF).
    D4, "4", 4;
    /// Digit 5 (f DSE, g CF).
    D5, "5", 5;
    /// Digit 6 (f ISG, g F?).
    D6, "6", 6;
    /// `×` (f ∫ˣᵧ, g x=0).
    Multiply, "*", 20;
    /// `R/S` (f PSE, g P/R).
    RunStop, "R/S", 31;
    /// `GSB` (f CLEAR Σ, g RTN).
    Gsb, "GSB", 32;
    /// `R↓` (f CLEAR PRGM, g R↑).
    RollDown, "RDN", 33;
    /// `x⇄y` (f CLEAR REG, g RND).
    SwapXY, "x<>y", 34;
    /// `←` (f CLEAR PREFIX, g CLx).
    Backspace, "BSP", 35;
    /// `ENTER` (f RAN#, g LSTx).
    Enter, "ENTER", 36;
    /// Digit 1 (f →R, g →P).
    D1, "1", 1;
    /// Digit 2 (f →H.MS, g →H).
    D2, "2", 2;
    /// Digit 3 (f →RAD, g →DEG).
    D3, "3", 3;
    /// `−` (f Re⇄Im, g TEST).
    Subtract, "-", 30;
    /// `ON`.
    On, "ON", 41;
    /// The gold `f` prefix.
    F, "f", 42;
    /// The blue `g` prefix.
    G, "g", 43;
    /// `STO` (f FRAC, g INT).
    Sto, "STO", 44;
    /// `RCL` (f USER, g MEM).
    Rcl, "RCL", 45;
    /// Digit 0 (f x!, g x̄).
    D0, "0", 0;
    /// Decimal point (f ŷ,r, g s).
    Dot, ".", 48;
    /// `Σ+` (f L.R., g Σ−).
    SigmaPlus, "S+", 49;
    /// `+` (f Py,x, g Cy,x).
    Add, "+", 40;
}

impl Key {
    /// Looks a key up by its mnemonic. Matching is exact and case-sensitive.
    ///
    /// ```
    /// use hp15c_core::Key;
    /// assert_eq!(Key::from_mnemonic("x<>y"), Some(Key::SwapXY));
    /// assert_eq!(Key::from_mnemonic("nope"), None);
    /// ```
    pub fn from_mnemonic(s: &str) -> Option<Key> {
        Key::ALL.into_iter().find(|k| k.mnemonic() == s)
    }

    /// The digit on a digit key (`D0` to `D9`), or `None` for any other key.
    pub fn digit(self) -> Option<Digit> {
        match self {
            Key::D0 => Some(Digit::D0),
            Key::D1 => Some(Digit::D1),
            Key::D2 => Some(Digit::D2),
            Key::D3 => Some(Digit::D3),
            Key::D4 => Some(Digit::D4),
            Key::D5 => Some(Digit::D5),
            Key::D6 => Some(Digit::D6),
            Key::D7 => Some(Digit::D7),
            Key::D8 => Some(Digit::D8),
            Key::D9 => Some(Digit::D9),
            _ => None,
        }
    }
}

/// A mnemonic in a key sequence that names no key.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("unknown key mnemonic `{0}`")]
pub struct ParseKeyError(pub String);

/// Splits `s` on whitespace and converts each word with [`Key::from_mnemonic`].
///
/// # Errors
///
/// Returns [`ParseKeyError`] naming the first unknown mnemonic.
pub(crate) fn parse_sequence(s: &str) -> Result<Vec<Key>, ParseKeyError> {
    s.split_whitespace()
        .map(|w| Key::from_mnemonic(w).ok_or_else(|| ParseKeyError(w.to_owned())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sequence_reads_mnemonics_and_names_the_first_bad_one() {
        assert_eq!(
            parse_sequence("f 7 2").unwrap(),
            vec![Key::F, Key::D7, Key::D2]
        );
        assert!(parse_sequence("2 ENTRE").is_err());
    }

    #[test]
    fn mnemonics_round_trip_and_codes_are_unique() {
        let mut codes = Vec::new();
        for k in Key::ALL {
            assert_eq!(Key::from_mnemonic(k.mnemonic()), Some(k));
            assert!(!codes.contains(&k.keycode()), "duplicate code {k:?}");
            codes.push(k.keycode());
        }
        assert_eq!(codes.len(), 39);
    }

    #[test]
    fn selected_keycodes() {
        assert_eq!(Key::Divide.keycode(), 10);
        assert_eq!(Key::Multiply.keycode(), 20);
        assert_eq!(Key::Enter.keycode(), 36);
        assert_eq!(Key::Add.keycode(), 40);
        assert_eq!(Key::D0.keycode(), 0);
        assert_eq!(Key::Sto.keycode(), 44);
    }
}
