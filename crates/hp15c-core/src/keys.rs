//! The 39 physical keys of the HP-15C and their text mnemonics.

use crate::digit::Digit;
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

macro_rules! define_keys {
    ($( $(#[$doc:meta])* $name:ident, $mnemonic:literal, $code:literal; )*) => {
        /// A physical key of the HP-15C.
        ///
        /// Variants are named after the key's primary label. The shifted functions (gold
        /// `f` and blue `g` labels) are reached by pressing [`Key::F`] or [`Key::G`]
        /// first. [`Calculator::press`](crate::Calculator::press) takes one key, and
        /// [`Calculator::press_keys`](crate::Calculator::press_keys) takes a string of
        /// key mnemonics separated by white space.
        ///
        /// Each key has a text mnemonic, which [`Key::mnemonic`] returns and
        /// [`str::parse`] reads back, and a keycode, the number the HP-15C shows for the
        /// key in a program line. The mnemonic is the primary label in ASCII, with a few
        /// exceptions such as `sqrt`, `RDN`, `x<>y` and `BSP`.
        ///
        /// # Examples
        ///
        /// ```
        /// use hp15c_core::Key;
        ///
        /// assert_eq!("sqrt".parse::<Key>()?, Key::Sqrt);
        /// assert_eq!(Key::Sqrt.mnemonic(), "sqrt");
        /// // The √x key is in row 1, column 1 of the keycodes.
        /// assert_eq!(Key::Sqrt.keycode(), 11);
        /// assert_eq!(Key::ALL.len(), 39);
        /// # Ok::<(), hp15c_core::ParseKeyError>(())
        /// ```
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum Key {
            $( $(#[$doc])* $name, )*
        }

        impl Key {
            /// All 39 keys in keyboard order, row by row and left to right.
            pub const ALL: [Key; 39] = [ $( Key::$name, )* ];

            /// Returns the HP keycode: row × 10 + column, with column 10 written as 0.
            ///
            /// Digit keys use the digit itself, so `0` is 0 and `7` is 7.
            ///
            /// # Examples
            ///
            /// ```
            /// use hp15c_core::Key;
            ///
            /// assert_eq!(Key::Enter.keycode(), 36);
            /// // Column 10 is written as 0: `÷` is row 1, column 10.
            /// assert_eq!(Key::Divide.keycode(), 10);
            /// assert_eq!(Key::D7.keycode(), 7);
            /// ```
            pub fn keycode(self) -> u8 {
                match self { $( Key::$name => $code, )* }
            }

            /// Returns the key with HP keycode `code`, or `None` if no key has that code.
            ///
            /// This is the inverse of [`Key::keycode`]. The keycodes are not contiguous:
            /// there is no key with code 17, for example.
            ///
            /// # Examples
            ///
            /// ```
            /// use hp15c_core::Key;
            ///
            /// assert_eq!(Key::from_keycode(36), Some(Key::Enter));
            /// assert_eq!(Key::from_keycode(10), Some(Key::Divide));
            /// assert_eq!(Key::from_keycode(17), None);
            /// for key in Key::ALL {
            ///     assert_eq!(Key::from_keycode(key.keycode()), Some(key));
            /// }
            /// ```
            pub fn from_keycode(code: u8) -> Option<Key> {
                match code {
                    $( $code => Some(Key::$name), )*
                    _ => None,
                }
            }

            /// Returns the text mnemonic of the key, for example `"R/S"` or `"x<>y"`.
            ///
            /// The mnemonics are the words that
            /// [`Calculator::press_keys`](crate::Calculator::press_keys) reads.
            /// [`str::parse`] reads one back.
            ///
            /// # Examples
            ///
            /// ```
            /// use hp15c_core::Key;
            ///
            /// assert_eq!(Key::RunStop.mnemonic(), "R/S");
            /// assert_eq!(Key::SwapXY.mnemonic(), "x<>y");
            /// for key in Key::ALL {
            ///     assert_eq!(key.mnemonic().parse(), Ok(key));
            /// }
            /// ```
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

/// The labels printed on and around one key, as [`Key::labels`] returns them.
///
/// These are the printed labels. USER mode swaps the primary and gold functions of the A
/// to E keys (the top row) but not what is printed, so the labels do not change with it.
/// The symbols are the calculator's own (`√x`, `÷`, `−` U+2212, `Σ+`, `SIN⁻¹`). The
/// exchange keys read `⇄`, where the faceplate prints `≷`.
///
/// The struct may grow, so build it only with [`Key::labels`].
///
/// # Examples
///
/// ```
/// use hp15c_core::Key;
///
/// let labels = Key::Sqrt.labels();
/// assert_eq!(labels.primary, "√x");
/// assert_eq!(labels.gold, Some("A"));
/// assert_eq!(labels.blue, Some("x²"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct KeyLabels {
    /// The label on the key top, such as `"√x"`, `"ENTER"` or `"f"`.
    pub primary: &'static str,
    /// The gold label above the key, such as `"A"` on the √x key.
    ///
    /// It is `None` for ON, `f` and `g`.
    pub gold: Option<&'static str>,
    /// The blue label on the slanted front face of the key, such as `"x²"` on the √x key.
    ///
    /// It is `None` for ON, `f` and `g`.
    pub blue: Option<&'static str>,
    /// The gold label printed once over a bracket that spans several keys.
    ///
    /// It is `Some("CLEAR")` on GSB, R↓, x⇄y and ←, whose own gold labels (`Σ`, `PRGM`,
    /// `REG`, `PREFIX`) sit under that bracket. It is `None` on every other key.
    pub bracket: Option<&'static str>,
}

impl KeyLabels {
    const fn new(
        primary: &'static str,
        gold: Option<&'static str>,
        blue: Option<&'static str>,
    ) -> KeyLabels {
        KeyLabels {
            primary,
            gold,
            blue,
            bracket: None,
        }
    }

    const fn bracketed(
        primary: &'static str,
        bracket: &'static str,
        gold: &'static str,
        blue: &'static str,
    ) -> KeyLabels {
        KeyLabels {
            primary,
            gold: Some(gold),
            blue: Some(blue),
            bracket: Some(bracket),
        }
    }
}

/// Where a key sits on the keyboard, as [`Key::position`] returns it.
///
/// Positions count from the top left of a keyboard of [`Key::ROWS`] rows and
/// [`Key::COLUMNS`] columns.
///
/// # Examples
///
/// ```
/// use hp15c_core::Key;
///
/// let position = Key::Sqrt.position();
/// assert_eq!((position.row, position.col, position.height), (0, 0, 1));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyPosition {
    /// The row of the key's top edge, from 0 at the top to 3.
    pub row: usize,
    /// The column, from 0 at the left to 9.
    pub col: usize,
    /// The number of rows the key spans: 2 for ENTER and 1 for every other key.
    pub height: usize,
}

impl Key {
    /// The number of rows of the keyboard.
    pub const ROWS: usize = 4;
    /// The number of columns of the keyboard.
    pub const COLUMNS: usize = 10;

    /// Returns the place of this key on the keyboard, for drawing it.
    ///
    /// [`Key::ALL`] lists the keys row by row. Rows 0 to 2 hold ten keys each. ENTER is
    /// the sixth key of row 2 and also covers the sixth column of row 3, so row 3 holds
    /// nine keys and skips that column.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Key;
    ///
    /// let enter = Key::Enter.position();
    /// assert_eq!((enter.row, enter.col, enter.height), (2, 5, 2));
    /// // Row 3 skips ENTER's column: ON is the first key, `0` the seventh.
    /// assert_eq!(Key::On.position().col, 0);
    /// assert_eq!(Key::D0.position().col, 6);
    /// ```
    pub fn position(self) -> KeyPosition {
        // The variants are declared in the order of `Key::ALL`.
        let index = self as usize;
        let (row, col) = (index / Key::COLUMNS, index % Key::COLUMNS);
        let enter_col = 5;
        let col = if row == 3 && col >= enter_col {
            col + 1
        } else {
            col
        };
        KeyPosition {
            row,
            col,
            height: if self == Key::Enter { 2 } else { 1 },
        }
    }

    /// Returns the labels printed on and around this key, for drawing the keyboard.
    ///
    /// See [`KeyLabels`] for what each field holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Key;
    ///
    /// let sqrt = Key::Sqrt.labels();
    /// assert_eq!(sqrt.primary, "√x");
    /// assert_eq!(sqrt.gold, Some("A"));
    /// assert_eq!(sqrt.blue, Some("x²"));
    /// assert_eq!(sqrt.bracket, None);
    ///
    /// let gsb = Key::Gsb.labels();
    /// assert_eq!(gsb.bracket, Some("CLEAR"));
    /// assert_eq!(gsb.gold, Some("Σ"));
    /// ```
    pub const fn labels(self) -> KeyLabels {
        match self {
            Key::Sqrt => KeyLabels::new("√x", Some("A"), Some("x²")),
            Key::Ex => KeyLabels::new("eˣ", Some("B"), Some("LN")),
            Key::TenX => KeyLabels::new("10ˣ", Some("C"), Some("LOG")),
            Key::Yx => KeyLabels::new("yˣ", Some("D"), Some("%")),
            Key::Reciprocal => KeyLabels::new("1/x", Some("E"), Some("Δ%")),
            Key::Chs => KeyLabels::new("CHS", Some("MATRIX"), Some("ABS")),
            Key::D7 => KeyLabels::new("7", Some("FIX"), Some("DEG")),
            Key::D8 => KeyLabels::new("8", Some("SCI"), Some("RAD")),
            Key::D9 => KeyLabels::new("9", Some("ENG"), Some("GRD")),
            Key::Divide => KeyLabels::new("÷", Some("SOLVE"), Some("x≤y")),
            Key::Sst => KeyLabels::new("SST", Some("LBL"), Some("BST")),
            Key::Gto => KeyLabels::new("GTO", Some("HYP"), Some("HYP⁻¹")),
            Key::Sin => KeyLabels::new("SIN", Some("DIM"), Some("SIN⁻¹")),
            Key::Cos => KeyLabels::new("COS", Some("(i)"), Some("COS⁻¹")),
            Key::Tan => KeyLabels::new("TAN", Some("I"), Some("TAN⁻¹")),
            Key::Eex => KeyLabels::new("EEX", Some("RESULT"), Some("π")),
            Key::D4 => KeyLabels::new("4", Some("x⇄"), Some("SF")),
            Key::D5 => KeyLabels::new("5", Some("DSE"), Some("CF")),
            Key::D6 => KeyLabels::new("6", Some("ISG"), Some("F?")),
            Key::Multiply => KeyLabels::new("×", Some("∫ˣᵧ"), Some("x=0")),
            Key::RunStop => KeyLabels::new("R/S", Some("PSE"), Some("P/R")),
            Key::Gsb => KeyLabels::bracketed("GSB", "CLEAR", "Σ", "RTN"),
            Key::RollDown => KeyLabels::bracketed("R↓", "CLEAR", "PRGM", "R↑"),
            Key::SwapXY => KeyLabels::bracketed("x⇄y", "CLEAR", "REG", "RND"),
            Key::Backspace => KeyLabels::bracketed("←", "CLEAR", "PREFIX", "CLx"),
            Key::Enter => KeyLabels::new("ENTER", Some("RAN#"), Some("LSTx")),
            Key::D1 => KeyLabels::new("1", Some("→R"), Some("→P")),
            Key::D2 => KeyLabels::new("2", Some("→H.MS"), Some("→H")),
            Key::D3 => KeyLabels::new("3", Some("→RAD"), Some("→DEG")),
            Key::Subtract => KeyLabels::new("−", Some("Re⇄Im"), Some("TEST")),
            Key::On => KeyLabels::new("ON", None, None),
            Key::F => KeyLabels::new("f", None, None),
            Key::G => KeyLabels::new("g", None, None),
            Key::Sto => KeyLabels::new("STO", Some("FRAC"), Some("INT")),
            Key::Rcl => KeyLabels::new("RCL", Some("USER"), Some("MEM")),
            Key::D0 => KeyLabels::new("0", Some("x!"), Some("x̄")),
            Key::Dot => KeyLabels::new(".", Some("ŷ,r"), Some("s")),
            Key::SigmaPlus => KeyLabels::new("Σ+", Some("L.R."), Some("Σ−")),
            Key::Add => KeyLabels::new("+", Some("Py,x"), Some("Cy,x")),
        }
    }

    /// Returns the key that types the digit `d`; the inverse of [`Key::digit`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Key};
    ///
    /// assert_eq!(Key::from_digit(Digit::D7), Key::D7);
    /// assert_eq!(Key::D7.digit(), Some(Digit::D7));
    /// ```
    pub const fn from_digit(d: Digit) -> Key {
        match d.get() {
            0 => Key::D0,
            1 => Key::D1,
            2 => Key::D2,
            3 => Key::D3,
            4 => Key::D4,
            5 => Key::D5,
            6 => Key::D6,
            7 => Key::D7,
            8 => Key::D8,
            // A `Digit` is at most 9.
            _ => Key::D9,
        }
    }

    /// Returns the digit on a digit key (`D0` to `D9`), or `None` for any other key.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Digit, Key};
    ///
    /// assert_eq!(Key::D7.digit(), Some(Digit::D7));
    /// assert_eq!(Key::Enter.digit(), None);
    /// ```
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

impl fmt::Display for Key {
    /// Writes the mnemonic of the key, as [`Key::mnemonic`] returns it.
    ///
    /// The text is what [`Key::from_str`] and
    /// [`Calculator::press_keys`](crate::Calculator::press_keys) read, so
    /// `key.to_string().parse()` gives back `key`.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Key;
    ///
    /// assert_eq!(Key::SwapXY.to_string(), "x<>y");
    /// for key in Key::ALL {
    ///     assert_eq!(key.to_string().parse(), Ok(key));
    /// }
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.mnemonic())
    }
}

impl FromStr for Key {
    type Err = ParseKeyError;

    /// Looks a key up by its mnemonic. Matching is exact and case-sensitive.
    ///
    /// # Errors
    ///
    /// Returns [`ParseKeyError`] naming `s` if no key has that mnemonic.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::Key;
    ///
    /// assert_eq!("x<>y".parse::<Key>(), Ok(Key::SwapXY));
    /// assert!("nope".parse::<Key>().is_err());
    /// ```
    fn from_str(s: &str) -> Result<Key, ParseKeyError> {
        Key::ALL
            .into_iter()
            .find(|k| k.mnemonic() == s)
            .ok_or_else(|| ParseKeyError(s.to_owned()))
    }
}

/// The error of reading a key mnemonic that names no key.
///
/// The field holds the text that was not a mnemonic. Parsing a [`Key`] returns this
/// error, and so does [`Calculator::press_keys`](crate::Calculator::press_keys) for the
/// first word that is not a mnemonic.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Key, ParseKeyError};
///
/// let err = "ENTRE".parse::<Key>().unwrap_err();
/// assert_eq!(err, ParseKeyError("ENTRE".to_string()));
/// assert_eq!(err.to_string(), "unknown key mnemonic `ENTRE`");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("unknown key mnemonic `{0}`")]
pub struct ParseKeyError(pub String);

/// Splits `s` on whitespace and converts each word with [`Key::from_str`].
///
/// # Errors
///
/// Returns [`ParseKeyError`] naming the first unknown mnemonic.
pub(crate) fn parse_sequence(s: &str) -> Result<Vec<Key>, ParseKeyError> {
    s.split_whitespace().map(str::parse).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn parse_sequence_reads_mnemonics_and_names_the_first_bad_one() {
        assert_eq!(
            parse_sequence("f 7 2").unwrap(),
            vec![Key::F, Key::D7, Key::D2]
        );
        assert!(parse_sequence("2 ENTRE").is_err());
    }

    #[test]
    fn from_digit_inverts_digit() {
        for d in Digit::ALL {
            assert_eq!(Key::from_digit(d).digit(), Some(d));
        }
        for k in Key::ALL {
            if let Some(d) = k.digit() {
                assert_eq!(Key::from_digit(d), k);
            }
        }
    }

    #[test]
    fn from_str_is_exact_and_names_the_bad_text() {
        assert_eq!("ENTER".parse(), Ok(Key::Enter));
        assert_eq!(
            "enter".parse::<Key>(),
            Err(ParseKeyError("enter".to_owned()))
        );
        assert!("".parse::<Key>().is_err());
        assert!(" f".parse::<Key>().is_err());
    }

    #[test]
    fn display_is_the_mnemonic_and_parses_back() {
        for k in Key::ALL {
            assert_eq!(k.to_string(), k.mnemonic());
            assert_eq!(k.to_string().parse::<Key>(), Ok(k));
        }
        assert_eq!(format!("{:>5}", Key::Enter), "ENTER");
        assert_eq!(format!("{:>6}", Key::F), "     f");
    }

    #[test]
    fn from_keycode_inverts_keycode() {
        for k in Key::ALL {
            assert_eq!(Key::from_keycode(k.keycode()), Some(k));
        }
        let matching = (0..=u8::MAX)
            .filter(|&c| Key::from_keycode(c).is_some())
            .count();
        assert_eq!(matching, Key::ALL.len());
        assert_eq!(Key::from_keycode(17), None);
        assert_eq!(Key::from_keycode(255), None);
    }

    #[test]
    fn mnemonics_round_trip_and_codes_are_unique() {
        let mut codes = Vec::new();
        for k in Key::ALL {
            assert_eq!(k.mnemonic().parse(), Ok(k));
            assert!(!codes.contains(&k.keycode()), "duplicate code {k:?}");
            codes.push(k.keycode());
        }
        assert_eq!(codes.len(), 39);
    }

    #[test]
    fn only_on_f_g_lack_gold_and_blue_labels() {
        for k in Key::ALL {
            let l = k.labels();
            let bare = matches!(k, Key::On | Key::F | Key::G);
            assert_eq!(l.gold.is_none(), bare, "{k:?}");
            assert_eq!(l.blue.is_none(), bare, "{k:?}");
        }
    }

    #[test]
    fn top_row_gold_labels_are_the_letters() {
        let gold: Vec<_> = Key::ALL[..5].iter().map(|k| k.labels().gold).collect();
        assert_eq!(gold, ["A", "B", "C", "D", "E"].map(Some));
    }

    #[test]
    fn clear_bracket_spans_four_consecutive_keys() {
        let bracketed: Vec<Key> = Key::ALL
            .into_iter()
            .filter(|k| k.labels().bracket == Some("CLEAR"))
            .collect();
        assert_eq!(
            bracketed,
            [Key::Gsb, Key::RollDown, Key::SwapXY, Key::Backspace]
        );
        let start = Key::ALL.iter().position(|k| *k == Key::Gsb).unwrap();
        assert_eq!(Key::ALL[start..start + 4], bracketed[..]);
        assert!(Key::ALL.iter().all(|k| {
            let l = k.labels();
            l.bracket.is_none() || l.bracket == Some("CLEAR")
        }));
    }

    #[test]
    fn every_key_has_exactly_one_position() {
        let mut cells = HashSet::new();
        for key in Key::ALL {
            let p = key.position();
            for row in p.row..p.row + p.height {
                assert!(row < Key::ROWS && p.col < Key::COLUMNS);
                assert!(cells.insert((row, p.col)), "{key:?} overlaps another key");
            }
        }
        assert_eq!(Key::ALL.len(), 39);
        // 4 rows of 10 cells, all covered.
        assert_eq!(cells.len(), Key::ROWS * Key::COLUMNS);
    }

    #[test]
    fn enter_alone_is_two_rows_tall() {
        for key in Key::ALL {
            let expected = if key == Key::Enter { 2 } else { 1 };
            assert_eq!(key.position().height, expected, "{key:?}");
        }
        let enter = Key::Enter.position();
        assert_eq!((enter.row, enter.col), (2, 5));
    }

    #[test]
    fn rows_have_ten_ten_ten_and_nine_keys() {
        let mut counts = [0; Key::ROWS];
        for key in Key::ALL {
            counts[key.position().row] += 1;
        }
        assert_eq!(counts, [10, 10, 10, 9]);
        assert_eq!(
            Key::On.position(),
            KeyPosition {
                row: 3,
                col: 0,
                height: 1
            }
        );
        assert_eq!(Key::D0.position().col, 6);
    }

    #[test]
    fn positions_agree_with_the_keycodes_and_the_digit_block() {
        // The keycode is row x 10 + column, counted from 1, with column 10 as 0.
        for key in Key::ALL {
            if key.keycode() < 10 {
                continue; // digit keys use the digit as their code
            }
            let p = key.position();
            let expected = (p.row + 1) * 10 + (p.col + 1) % 10;
            assert_eq!(usize::from(key.keycode()), expected, "{key:?}");
        }
        // The digit keys, as (row, column).
        let digits = [
            (Key::D7, (0, 6)),
            (Key::D8, (0, 7)),
            (Key::D9, (0, 8)),
            (Key::D4, (1, 6)),
            (Key::D5, (1, 7)),
            (Key::D6, (1, 8)),
            (Key::D1, (2, 6)),
            (Key::D2, (2, 7)),
            (Key::D3, (2, 8)),
            (Key::D0, (3, 6)),
        ];
        for (key, place) in digits {
            let p = key.position();
            assert_eq!((p.row, p.col), place, "{key:?}");
        }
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
