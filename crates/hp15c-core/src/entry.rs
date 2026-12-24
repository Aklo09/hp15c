//! Digit entry: the number being keyed in.

use crate::digit::Digit;
use crate::display::{EXPONENT_MANTISSA_DIGITS, group_thousands};
use crate::invariant::Invariant;
use crate::number::{Arith, Real};

/// Most mantissa digits that can be keyed in; further digits are ignored.
pub const MAX_MANTISSA_DIGITS: usize = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct ExponentEntry {
    negative: bool,
    /// The two exponent digits as a number from 0 to 99.
    value: u8,
}

/// A number being keyed in, kept as typed so that it can be shown and edited.
///
/// The mantissa holds up to [`MAX_MANTISSA_DIGITS`] digits and at most one decimal
/// point. After EEX a two-digit exponent is typed; a third digit shifts the first one
/// out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "EntryRepr"))]
pub(crate) struct Entry {
    negative: bool,
    digits: Vec<Digit>,
    /// Number of digits before the decimal point, once a point has been typed.
    point: Option<usize>,
    exponent: Option<ExponentEntry>,
    /// Whether a program line run with `SST` started the number, so that the next `SST`
    /// continues it if its line is another digit-entry line.
    from_program: bool,
}

/// Unvalidated form of [`Entry`] read by serde, checked by `TryFrom`.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct EntryRepr {
    negative: bool,
    digits: Vec<Digit>,
    point: Option<usize>,
    exponent: Option<ExponentEntry>,
    from_program: bool,
}

#[cfg(feature = "serde")]
impl TryFrom<EntryRepr> for Entry {
    type Error = String;

    fn try_from(r: EntryRepr) -> Result<Self, String> {
        let valid = r.digits.len() <= MAX_MANTISSA_DIGITS
            && r.point.is_none_or(|p| p <= r.digits.len())
            && r.exponent.is_none_or(|e| e.value <= 99);
        if valid {
            Ok(Entry {
                negative: r.negative,
                digits: r.digits,
                point: r.point,
                exponent: r.exponent,
                from_program: r.from_program,
            })
        } else {
            Err("invalid Entry: at most 10 digits and a 2-digit exponent".to_owned())
        }
    }
}

impl Entry {
    /// Returns `true` if a program line run with `SST` started the number.
    pub fn started_by_program(&self) -> bool {
        self.from_program
    }

    /// Sets whether a program line run with `SST` started the number.
    pub fn set_from_program(&mut self, from_program: bool) {
        self.from_program = from_program;
    }

    /// Adds a digit to the mantissa, or to the exponent after EEX, where the last two
    /// digits typed are kept.
    ///
    /// Leading zeros are kept and count towards the 10 digits, so `0 5` reads `05` and
    /// `0 0 0 0 1 2 3 4 5 6 7` shows `0,000,123,456`; digits past the tenth are ignored.
    /// Hardware checks 69, 82, 88 and 89.
    pub fn digit(&mut self, d: Digit) {
        if let Some(exp) = &mut self.exponent {
            exp.value = (exp.value % 10) * 10 + d.get();
        } else if self.digits.len() < MAX_MANTISSA_DIGITS {
            self.digits.push(d);
        }
    }

    /// Types the decimal point.
    ///
    /// Ignored if there is one already or after EEX.
    pub fn point(&mut self) {
        if self.point.is_some() || self.exponent.is_some() {
            return;
        }
        if self.digits.is_empty() {
            self.digits.push(Digit::D0);
        }
        self.point = Some(self.digits.len());
    }

    /// Types EEX, which starts the exponent.
    ///
    /// With no digits typed, or a zero mantissa of any length, the mantissa becomes 1 (a
    /// typed decimal point is dropped). Ignored if the exponent has been started already.
    /// Also ignored, for a nonzero mantissa, if more than seven digits precede the decimal
    /// point or if the first seven digits are all zeros, as in 0.0000001 (Owner's
    /// Handbook, section 1, "Keying in exponents"; hardware check 8). Leading zeros count
    /// as digits. Entry then goes on as if EEX had not been pressed.
    ///
    /// `0` EEX shows `1       00` and `0.0` EEX does too, then `5` shows `1       05`
    /// (hardware checks 36 and 67); `0 0 EEX` and `. EEX` show it too (checks 82 and 88).
    /// A zero mantissa never has a minus sign, see [`Entry::change_sign`].
    pub fn eex(&mut self) {
        if self.exponent.is_some() {
            return;
        }
        match self.digits.iter().position(|&d| d != Digit::D0) {
            None => {
                self.digits = vec![Digit::D1];
                self.point = None;
            }
            // The exponent leaves room for seven digits, which must hold every digit
            // before the point and at least one that is not 0.
            Some(first_nonzero) => {
                let int_len = self.point.unwrap_or(self.digits.len());
                if int_len > EXPONENT_MANTISSA_DIGITS || first_nonzero >= EXPONENT_MANTISSA_DIGITS {
                    return;
                }
            }
        }
        self.exponent = Some(ExponentEntry::default());
    }

    /// Negates the exponent if EEX was typed, otherwise the mantissa (CHS).
    ///
    /// A mantissa of zero is not negated and no sign comes back later: `0 CHS 5` shows
    /// `05`, and `0 CHS EEX 5` shows a positive `1       05` (hardware checks 69 and 89).
    pub fn change_sign(&mut self) {
        if let Some(exp) = &mut self.exponent {
            exp.negative = !exp.negative;
        } else if !self.mantissa_is_zero() {
            self.negative = !self.negative;
        }
    }

    fn mantissa_is_zero(&self) -> bool {
        self.digits.iter().all(|&d| d == Digit::D0)
    }

    /// Deletes the last character typed (`←`).
    ///
    /// The characters, last first, are: the exponent digits (one per press), the minus
    /// sign of the exponent, the exponent itself, the decimal point if it ends the number,
    /// then mantissa digits.
    ///
    /// A mantissa left at zero loses its minus sign, as the calculator has no negative
    /// zero during entry: `0 1 CHS ←` shows `0`.
    ///
    /// Returns `false` when nothing is left to show.
    pub fn backspace(&mut self) -> bool {
        if let Some(exp) = &mut self.exponent {
            if exp.value != 0 {
                exp.value /= 10;
            } else if exp.negative {
                exp.negative = false;
            } else {
                self.exponent = None;
            }
        } else if self.point == Some(self.digits.len()) {
            self.point = None;
        } else {
            self.digits.pop();
        }
        if self.exponent.is_none() && self.mantissa_is_zero() {
            self.negative = false;
        }
        !self.digits.is_empty()
    }

    /// Returns the number as typed so far.
    ///
    /// At most 10 digits can be typed, so the mantissa is exact. A magnitude above
    /// `9.999999999E99` is clamped to it, and one below `1E-99` becomes 0.
    pub fn value(&self) -> Real {
        self.value_checked().value
    }

    /// Returns the number as [`Entry::value`] does, and reports whether the typed value
    /// overflowed and was clamped to `9.999999999E99`.
    pub fn value_checked(&self) -> Arith {
        let magnitude = self
            .digits
            .iter()
            .fold(0u64, |acc, &d| acc * 10 + u64::from(d.get()));
        let fraction = self
            .digits
            .len()
            .saturating_sub(self.point.unwrap_or(self.digits.len()));
        let mut exp10 = -i32::try_from(fraction).or_invariant(0);
        if let Some(exp) = self.exponent {
            let e = i32::from(exp.value);
            exp10 += if exp.negative { -e } else { e };
        }
        let Arith { value, overflow } = Real::overflowing_from_scaled(magnitude, exp10);
        Arith {
            value: if self.negative { -value } else { value },
            overflow,
        }
    }

    /// Returns the display text: sign, mantissa with comma grouping and the decimal point
    /// if one was typed, then the exponent at the right.
    ///
    /// The exponent has spaces before it, so that the mantissa digits, the spaces and the
    /// exponent characters fill the 10 digit cells (see
    /// [`crate::display::with_exponent`]). Examples: `12,345`, `12.`, `0,005`,
    /// `1.23     05`, `-1.23    -05`, `12      00`. Leading zeros are shown. The point
    /// shares a digit's cell and the minus sign of the mantissa takes none, so neither
    /// moves the exponent. The point shows only if `.` was pressed, also after EEX, and
    /// commas group thousands during entry (hardware checks 37, 38 and 67).
    ///
    /// Once EEX has been pressed the display has room for seven mantissa digits beside
    /// the exponent, so the digits after the seventh are left out, cut and not rounded:
    /// `1.234567891` then EEX, CHS, 2 shows `1.234567-02`. [`Entry::value`] keeps every
    /// digit. The same holds with two to seven digits before the decimal point
    /// (`123.4567891` EEX shows `123.4567 00`) and with leading zeros: `.0000012345` EEX
    /// shows `0.000001 00` (hardware checks 8, 35 and 112).
    pub fn text(&self) -> String {
        let int_len = self.point.unwrap_or(self.digits.len());
        let as_text = |digits: &[Digit]| -> String {
            digits.iter().map(|d| char::from(b'0' + d.get())).collect()
        };
        let (int_digits, frac_digits) = self.digits.split_at(int_len.min(self.digits.len()));
        let mut int_text = as_text(int_digits);
        if int_text.is_empty() {
            int_text.push('0');
        }
        let mut out = String::new();
        if self.negative {
            out.push('-');
        }
        out.push_str(&group_thousands(&int_text));
        if self.point.is_some() {
            out.push('.');
        }
        let shown_frac = if self.exponent.is_some() {
            &frac_digits[..frac_digits
                .len()
                .min(EXPONENT_MANTISSA_DIGITS.saturating_sub(int_len))]
        } else {
            frac_digits
        };
        out.push_str(&as_text(shown_frac));
        if let Some(exp) = self.exponent {
            let sign = if exp.negative { "-" } else { "" };
            return crate::display::with_exponent(&out, &format!("{sign}{:02}", exp.value));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(script: &str) -> Entry {
        let mut e = Entry::default();
        for c in script.chars() {
            match c {
                '0'..='9' => {
                    e.digit(Digit::new(u8::try_from(c.to_digit(10).unwrap()).unwrap()).unwrap())
                }
                '.' => e.point(),
                'e' => e.eex(),
                '~' => e.change_sign(),
                '<' => {
                    e.backspace();
                }
                _ => unreachable!(),
            }
        }
        e
    }

    #[test]
    fn text_forms() {
        assert_eq!(typed("12345").text(), "12,345");
        assert_eq!(typed("123.").text(), "123.");
        assert_eq!(typed(".5").text(), "0.5");
        assert_eq!(typed("1.23e5").text(), "1.23     05");
        assert_eq!(typed("1.23e5~").text(), "1.23    -05");
        assert_eq!(typed("1.23e").text(), "1.23     00");
        assert_eq!(typed("e").text(), "1       00");
        assert_eq!(typed("0005").text(), "0,005");
        assert_eq!(typed("1~2").text(), "-12");
    }

    #[test]
    fn exponent_entry_shows_seven_mantissa_digits() {
        // Hardware check 112: the eighth and later digits are cut, not rounded, and stay
        // in the number.
        let e = typed("1.234567891e~2");
        assert_eq!(e.text(), "1.234567-02");
        assert_eq!(e.value(), Real::from_scaled(1_234_567_891, -11));
        // Before EEX every digit is shown.
        assert_eq!(typed("1.234567891").text(), "1.234567891");
        assert_eq!(typed("1.234567891e").text(), "1.234567 00");
        assert_eq!(typed("1.234567e5").text(), "1.234567 05");
        assert_eq!(typed(".1234567891e5").text(), "0.123456 05");
        // More than seven digits before the point: EEX is ignored.
        assert_eq!(typed("12345678.9e").text(), "12,345,678.9");
    }

    #[test]
    fn exponent_layout_fills_ten_cells() {
        // Hardware checks 8, 36 and 112.
        assert_eq!(typed("1.23e5").text(), "1.23     05");
        assert_eq!(typed("1.234567e~2").text(), "1.234567-02");
        assert_eq!(typed("e").text(), "1       00");
        assert_eq!(typed("123.4567e").text(), "123.4567 00");
        assert_eq!(typed("1~.5e~3").text(), "-1.5     -03");
        assert_eq!(typed("1234567e").text(), "1,234,567 00");
    }

    #[test]
    fn eex_is_ignored_for_long_or_tiny_mantissas() {
        // Owner's Handbook, section 1, "Keying in exponents".
        assert_eq!(typed("12345678e").text(), "12,345,678");
        assert_eq!(typed("12345678.9e").text(), "12,345,678.9");
        assert_eq!(typed("12345678e9").text(), "123,456,789");
        assert_eq!(typed(".00000001e").text(), "0.00000001");
        assert_eq!(typed(".0000009e5").text(), "0.00000095");
        // Boundaries: seven digits before the point, and 0.000001, are accepted.
        assert_eq!(typed("1234567e").text(), "1,234,567 00");
        assert_eq!(typed(".000001e").text(), "0.000001 00");
        assert_eq!(typed(".000001e").value(), Real::from_scaled(1, -6));
        // Leading zeros count towards the seven digits; a zero mantissa is replaced by 1,
        // whatever its length. The original firmware gives all of these.
        assert_eq!(typed("00000001e").text(), "00,000,001");
        assert_eq!(typed("0000001e").text(), "0,000,001 00");
        assert_eq!(typed("001e").text(), "001     00");
        assert_eq!(typed("0e").text(), "1       00");
        assert_eq!(typed("0.0000000e").text(), "1       00");
        assert_eq!(typed("00000000e").text(), "1       00");
        assert_eq!(typed("00000000.e").text(), "1       00");
        assert_eq!(typed("0000000000.5e3").text(), "1       03");
        // Seven zeros first, then something else: ignored.
        assert_eq!(typed("0000000.5e3").text(), "0,000,000.53");
        assert_eq!(typed("00000.00001e").text(), "00,000.00001");
        assert_eq!(typed("00000.001e").text(), "00,000.001");
        assert_eq!(typed("00000.01e").text(), "00,000.01 00");
    }

    #[test]
    fn point_is_shown_only_if_typed() {
        // Hardware checks 37, 38 and 67.
        assert_eq!(typed("3").text(), "3");
        assert_eq!(typed("12345").text(), "12,345");
        assert_eq!(typed("12e").text(), "12      00");
        assert_eq!(typed("12.").text(), "12.");
        assert_eq!(typed(".").text(), "0.");
        assert_eq!(typed(".0").text(), "0.0");
        assert_eq!(typed("1234567e").text(), "1,234,567 00");
    }

    #[test]
    fn eex_with_zero_mantissa_makes_it_one() {
        // Hardware checks 36, 67, 69 and 82.
        assert_eq!(typed("0e5").text(), "1       05");
        assert_eq!(typed("0.0e5").text(), "1       05");
        assert_eq!(typed("0.0e5").value(), Real::from(100_000_u32));
        assert_eq!(typed("0e5").value(), Real::from(100_000_u32));
        for script in ["00e", ".e", "0.0e"] {
            assert_eq!(typed(script).text(), "1       00", "{script}");
        }
        // Hardware checks 82 and 88.
        assert_eq!(typed("0~e").text(), "1       00");
        assert_eq!(typed("1~0<<").text(), "0");
    }

    #[test]
    fn chs_on_zero_is_ignored() {
        // Hardware checks 69 and 89: `0 CHS 5` shows `05`; `0 CHS EEX 5` shows
        // `1       05`.
        assert_eq!(typed("0~").text(), "0");
        assert_eq!(typed("0~5").text(), "05");
        assert_eq!(typed("0~5").value(), Real::from(5_u8));
        assert_eq!(typed("0~e5").text(), "1       05");
        assert_eq!(typed("0~e5").value(), Real::from(100_000_u32));
        assert_eq!(typed("0.0~").text(), "0.0");
        // After EEX the exponent takes the sign; a nonzero mantissa still toggles.
        assert_eq!(typed("0e~5").text(), "1      -05");
        assert_eq!(typed("1~").text(), "-1");
        assert_eq!(typed("1~~").text(), "1");
        // Backspacing down to zero drops the sign, as in the original firmware.
        let e = typed("01~<");
        assert_eq!(e.text(), "0");
        assert_eq!(e.value(), Real::ZERO);
        assert_eq!(typed("01~<5").text(), "05");
    }

    #[test]
    fn backspace_drops_the_sign_of_the_exponent_before_the_exponent() {
        // From the original firmware.
        let mut e = typed("2.5e12~");
        let shown: Vec<_> = (0..6)
            .map(|_| {
                e.backspace();
                e.text()
            })
            .collect();
        let expected = [
            "2.5     -01",
            "2.5     -00",
            "2.5      00",
            "2.5",
            "2.",
            "2",
        ];
        assert_eq!(shown, expected);
        assert_eq!(typed("1e~<3").text(), "1       03");
    }

    #[test]
    fn digit_limits() {
        assert_eq!(typed("123456789012").text(), "1,234,567,890");
        assert_eq!(typed("1e123").text(), "1       23");
        assert_eq!(typed("1..2").text(), "1.2");
        // Leading zeros are kept and count towards the 10 digits (hardware checks 69, 82,
        // 88 and 89).
        let shown: Vec<_> = (1..=10)
            .map(|n| typed(&"0000123456789"[..n]).text())
            .collect();
        assert_eq!(
            shown,
            [
                "0",
                "00",
                "000",
                "0,000",
                "00,001",
                "000,012",
                "0,000,123",
                "00,001,234",
                "000,012,345",
                "0,000,123,456"
            ]
        );
        assert_eq!(typed("00001234567").text(), "0,000,123,456");
        assert_eq!(typed("05").text(), "05");
        assert_eq!(typed("00001234567").value(), Real::from(123_456_u32));
        assert_eq!(typed("1e.2").text(), "1       02");
    }

    #[test]
    fn backspace_order() {
        assert_eq!(typed("1.23e45<").text(), "1.23     04");
        assert_eq!(typed("1.23e5<<").text(), "1.23");
        assert_eq!(typed("1.23<").text(), "1.2");
        assert_eq!(typed("12.<").text(), "12");
        let mut e = typed("5");
        assert!(!e.backspace());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_validates() {
        let e = typed("1.5e3");
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), e);
        let bad =
            r#"{"negative":false,"digits":[1,2,3,4,5,6,7,8,9,1,2],"point":null,"exponent":null}"#;
        assert!(serde_json::from_str::<Entry>(bad).is_err());
        let bad = r#"{"negative":false,"digits":[10],"point":null,"exponent":null}"#;
        assert!(serde_json::from_str::<Entry>(bad).is_err());
        let bad = r#"{"negative":false,"digits":[1],"point":null,"exponent":{"negative":false,"value":100}}"#;
        assert!(serde_json::from_str::<Entry>(bad).is_err());
    }

    #[test]
    fn values() {
        assert_eq!(typed("1.5e3").value(), Real::from(1500_u16));
        assert_eq!(typed("25e2~").value(), Real::from_scaled(25, -2));
        assert_eq!(typed("5~").value(), -Real::from_scaled(5, 0));
        assert_eq!(typed("0~").value(), Real::ZERO);
    }
}
