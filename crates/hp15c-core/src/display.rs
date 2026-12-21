//! What the calculator's display shows: text, blinking and annunciators.

use crate::digit::Digit;
use crate::invariant::Invariant;
use crate::math::integrate::{MAX_DIGITS, MIN_DIGITS};
use crate::matrix::MatrixName;
use crate::number::Real;
use crate::op::{FormatKind, Op};

/// The number format that FIX, SCI or ENG selects, with its digit count.
///
/// The calculator applies one `Notation`, which
/// [`Calculator::display`](crate::Calculator::display) and
/// [`Calculator::format`](crate::Calculator::format) apply to numbers. The default is
/// `FIX 4`. Read it with [`Calculator::notation`](crate::Calculator::notation).
///
/// The display has 10 digit cells, so a format shows fewer digits than `digits` asks for
/// when they do not fit: FIX gives up decimals to make room for the integer part, and the
/// exponent of SCI and ENG leaves room for at most 7 mantissa digits. A FIX number that
/// does not fit, or that would round to zero, is shown in scientific form instead.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, Digit, Notation};
///
/// let mut calc = Calculator::new();
/// assert_eq!(calc.notation(), Notation::fix(Digit::D4));
///
/// // ENG 2 shows 3 significant digits and an exponent that is a multiple of 3.
/// calc.press_keys("1 2 3 4 5 6 ENTER f 9 2")?;
/// assert_eq!(calc.notation(), Notation::eng(Digit::D2));
/// assert_eq!(calc.display().text, "123.     03");
///
/// // SCI 9 asks for 9 decimals, but only 6 fit beside the exponent.
/// calc.press_keys("f 8 9")?;
/// assert_eq!(calc.display().text, "1.234560 05");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Notation {
    /// The kind of format: FIX, SCI or ENG.
    pub kind: FormatKind,
    /// The digit count `n`.
    ///
    /// FIX shows `n` decimals, SCI shows one integer digit and `n` decimals, and ENG
    /// shows `n + 1` significant digits with one to three integer digits.
    pub digits: Digit,
}

impl Notation {
    /// Returns `FIX n`: fixed point with `digits` decimals.
    pub const fn fix(digits: Digit) -> Notation {
        Notation {
            kind: FormatKind::Fix,
            digits,
        }
    }

    /// Returns `SCI n`: scientific form with one integer digit and `digits` decimals.
    pub const fn sci(digits: Digit) -> Notation {
        Notation {
            kind: FormatKind::Sci,
            digits,
        }
    }

    /// Returns `ENG n`: engineering form with `digits + 1` significant digits.
    pub const fn eng(digits: Digit) -> Notation {
        Notation {
            kind: FormatKind::Eng,
            digits,
        }
    }
}

impl Default for Notation {
    /// Returns `FIX 4`.
    fn default() -> Self {
        Notation::fix(Digit::D4)
    }
}

// The swap of the keycodes of `LBL A` and `LBL .2` in program mode was measured on an
// original HP-15C, 2026-12-09.
/// The character that marks the radix, the boundary between the integer and fractional
/// digits.
///
/// The group separator is the other one of `.` and `,`. Switching on the calculator with
/// `.` held swaps them (Owner's Handbook p. 61);
/// [`Calculator::swap_digit_separators`](crate::Calculator::swap_digit_separators) does
/// the same.
///
/// The mark applies to displayed numbers and to the keycodes of a program line in program
/// mode, where every `.` and `,` swaps: `LBL A` shows `001-42.21.11` instead of
/// `001-42,21,11`, and `LBL .2` shows `001-42.21. ,2` instead of `001-42,21, .2`. The
/// same holds for the program line that a held `SST` shows in Run mode (`001-42.21.11`),
/// and for a held matrix element (`A  1.1`). The MEM display, matrix descriptors and
/// error messages are the same in both conventions, and so are the files of the
/// [program text](crate#program-text).
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, RadixMark};
///
/// let mut calc = Calculator::new();
/// assert_eq!(calc.radix_mark(), RadixMark::Point);
/// calc.press_keys("1 2 3 4 5 . 6 7 ENTER")?;
/// assert_eq!(calc.display().text, "12,345.6700");
///
/// calc.swap_digit_separators();
/// assert_eq!(calc.radix_mark(), RadixMark::Comma);
/// assert_eq!(calc.display().text, "12.345,6700");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RadixMark {
    /// The power-up convention: a point before the fractional digits and a comma between
    /// groups of three integer digits, as in `12,345.67`.
    #[default]
    Point,
    /// The reversed convention: a comma before the fractional digits and a point between
    /// groups of three integer digits, as in `12.345,67`.
    Comma,
}

impl RadixMark {
    /// Returns the other convention.
    pub(crate) fn swapped(self) -> RadixMark {
        match self {
            RadixMark::Point => RadixMark::Comma,
            RadixMark::Comma => RadixMark::Point,
        }
    }

    /// Converts `number`, formatted with the power-up convention, to this convention.
    ///
    /// `.` and `,` trade places for [`RadixMark::Comma`].
    pub(crate) fn apply(self, number: String) -> String {
        match self {
            RadixMark::Point => number,
            RadixMark::Comma => number
                .chars()
                .map(|c| match c {
                    '.' => ',',
                    ',' => '.',
                    other => other,
                })
                .collect(),
        }
    }
}

/// The signed digit count `n` that the uncertainty of ∫ uses, from
/// [`MIN_DIGITS`] (−6) to [`MAX_DIGITS`] (9).
///
/// FIX, SCI and ENG with a digit n set it to n. With `I` they set it to the integer part
/// of I limited to that range, while [`Notation`] keeps only 0 to 9 of it for the
/// display, so `FIX I` with I = −3 shows like FIX 0 but counts as −3 (Owner's Handbook p.
/// 247).
///
/// With the `serde` feature, deserializing fails for a count outside the range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "i8"))]
pub(crate) struct DigitCount(i8);

#[cfg(feature = "serde")]
impl TryFrom<i8> for DigitCount {
    type Error = String;

    fn try_from(n: i8) -> Result<Self, String> {
        if (MIN_DIGITS..=MAX_DIGITS).contains(&n) {
            Ok(DigitCount(n))
        } else {
            Err(format!("digit count {n}, not {MIN_DIGITS} to {MAX_DIGITS}"))
        }
    }
}

impl Default for DigitCount {
    /// 4, as in the default `FIX 4`.
    fn default() -> Self {
        DigitCount(4)
    }
}

impl DigitCount {
    /// Returns the count `n`, limited to the supported range.
    pub(crate) fn new(n: i8) -> DigitCount {
        DigitCount(n.clamp(MIN_DIGITS, MAX_DIGITS))
    }

    /// Returns the count `n`.
    pub(crate) fn get(self) -> i8 {
        self.0
    }
}

/// The display format the calculator holds: a kind and the signed digit count `n` that
/// goes with it.
///
/// The count is the digit count of the format, or below 0 for `FIX I` and the like with a
/// negative I, where the display shows 0 digits but ∫ counts down to −6 (Owner's Handbook
/// p. 247). So the display digits and the count of ∫ cannot disagree: the display digits
/// are the count limited to 0 to 9. The default is `FIX 4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct DisplayFormat {
    /// FIX, SCI or ENG.
    pub(crate) kind: FormatKind,
    /// The signed digit count `n`.
    pub(crate) count: DigitCount,
}

impl DisplayFormat {
    /// Returns `kind n` for a digit key `digits`.
    pub(crate) fn new(kind: FormatKind, digits: Digit) -> DisplayFormat {
        DisplayFormat {
            kind,
            count: DigitCount::new(i8::from(digits)),
        }
    }

    /// Returns `kind` with the signed count `n`, limited to [`MIN_DIGITS`] to
    /// [`MAX_DIGITS`], as `FIX I` and the like set it.
    pub(crate) fn indirect(kind: FormatKind, n: i8) -> DisplayFormat {
        DisplayFormat {
            kind,
            count: DigitCount::new(n),
        }
    }

    /// Returns the [`Notation`] the display shows, with the count limited to 0 to 9.
    pub(crate) fn notation(self) -> Notation {
        Notation {
            kind: self.kind,
            digits: Digit::saturating(u8::try_from(self.count.get()).unwrap_or(0)),
        }
    }
}

impl Default for DisplayFormat {
    /// Returns `FIX 4`.
    fn default() -> Self {
        DisplayFormat {
            kind: FormatKind::Fix,
            count: DigitCount::default(),
        }
    }
}

/// The annunciators below the display digits, each lit or not.
///
/// None is lit while the display shows `null`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// assert!(!calc.display().annunciators.f);
/// calc.press_keys("f")?;
/// assert!(calc.display().annunciators.f);
///
/// // `g R/S` turns program mode on.
/// calc.press_keys("g R/S")?;
/// assert!(calc.display().annunciators.prgm);
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Annunciators {
    /// `true` while USER mode is on.
    pub user: bool,
    /// `true` while the `f` prefix is active, or an instruction waiting for its argument
    /// was followed by `f`.
    pub f: bool,
    /// `true` while the `g` prefix is active.
    pub g: bool,
    /// `true` while the angle mode is radians.
    pub rad: bool,
    /// `true` while the angle mode is grads.
    pub grad: bool,
    /// `true` while complex mode is on, which is flag 8.
    pub complex: bool,
    /// `true` while program mode is on.
    pub prgm: bool,
    /// The low-battery star.
    ///
    /// The LCD of the real HP-15C has this annunciator, and the field mirrors it, as
    /// [`Error::Service`](crate::Error::Service) mirrors Error 9. The emulator has no
    /// battery, so it is always `false`.
    pub star: bool,
}

/// A snapshot of the display: the text, whether it blinks, and the annunciators.
///
/// [`Calculator::display`](crate::Calculator::display) returns it. The text is not always
/// a number: it can be an error, a program line, a temporary display such as that of MEM,
/// or `running`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// calc.press_keys("1 EEX 9 9 ENTER 1 0 *")?;
/// let display = calc.display();
/// // 1E99 × 10 overflows to 9.999999999E99 and sets flag 9.
/// assert_eq!(display.text, "9.999999 99");
/// assert!(display.blinking);
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lcd {
    /// The characters as shown, for example `-1,234.5678`, `1.2346   05` or ` Error  0`.
    ///
    /// [`Lcd::cells`] splits it into the cells of the LCD.
    pub text: String,
    /// `true` while the overflow flag (flag 9) is set, which makes the display flash.
    pub blinking: bool,
    /// The annunciators.
    pub annunciators: Annunciators,
}

/// The mark drawn at the lower right of an LCD cell, as a glyph.
///
/// It is the glyph on the screen, not the radix convention: under
/// [`RadixMark::Comma`] the mark that groups thousands is drawn as a
/// [`CellMark::Point`].
///
/// # Examples
///
/// ```
/// use hp15c_core::CellMark;
///
/// assert_eq!(CellMark::Point.char(), '.');
/// assert_eq!(CellMark::Comma.char(), ',');
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellMark {
    /// A point, `.`.
    Point,
    /// A comma, `,`.
    Comma,
}

impl CellMark {
    /// Returns the mark for `c`, or `None` if `c` is neither `.` nor `,`.
    fn from_char(c: char) -> Option<CellMark> {
        match c {
            '.' => Some(CellMark::Point),
            ',' => Some(CellMark::Comma),
            _ => None,
        }
    }

    /// Returns the character that draws the mark, `.` or `,`.
    pub fn char(self) -> char {
        match self {
            CellMark::Point => '.',
            CellMark::Comma => ',',
        }
    }
}

/// One character cell of the LCD: a character and the mark drawn at its lower right, if
/// any.
///
/// [`Lcd::cells`] returns the cells of a display.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, CellMark, LcdCell};
///
/// let mut calc = Calculator::new();
/// calc.press_keys("1 . 5")?;
/// let cells = calc.display().cells();
/// // The point is drawn in the cell of the `1`, not in a cell of its own.
/// assert_eq!(cells[1], LcdCell { ch: '1', mark: Some(CellMark::Point) });
/// assert_eq!(cells[2], LcdCell { ch: '5', mark: None });
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LcdCell {
    /// The character in the cell, or a space for a blank cell.
    pub ch: char,
    /// The mark drawn at the lower right of this cell, or `None` if there is none.
    pub mark: Option<CellMark>,
}

impl LcdCell {
    /// A cell with no character and no mark.
    const BLANK: LcdCell = LcdCell {
        ch: ' ',
        mark: None,
    };
}

impl Lcd {
    /// The number of character cells the LCD has: a sign cell and ten digit cells.
    pub const CELLS: usize = 11;

    /// Returns the LCD cells to draw for [`Lcd::text`].
    ///
    /// The result is the sign cell, then the ten digit cells, with blank cells on the
    /// right to make [`Lcd::CELLS`].
    ///
    /// Every character of the text other than `.` and `,` is one cell. A `.` or `,`
    /// belongs to the cell before it, which may be a blank, as in `001-  44 .3`. A mark
    /// with no free cell before it (at the start, or after another mark) gets a blank
    /// cell of its own. The text has no leading blank for a positive number, but the LCD
    /// always has a sign position: when the first cell is not `-`, a blank sign cell is
    /// put in front, so a positive and a negative number line up.
    ///
    /// The text of every display the calculator produces fits. A hand-built `text` that
    /// needs more cells is cut: the cells past the eleventh are dropped.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, LcdCell};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("1 2 CHS")?;
    /// let cells = calc.display().cells();
    /// assert_eq!(cells[0], LcdCell { ch: '-', mark: None });
    /// assert_eq!(cells[1], LcdCell { ch: '1', mark: None });
    /// assert_eq!(cells[2], LcdCell { ch: '2', mark: None });
    /// assert_eq!(cells[10], LcdCell { ch: ' ', mark: None });
    /// # Ok::<(), hp15c_core::ParseKeyError>(())
    /// ```
    pub fn cells(&self) -> [LcdCell; Lcd::CELLS] {
        let all = self.all_cells();
        std::array::from_fn(|i| all.get(i).copied().unwrap_or(LcdCell::BLANK))
    }

    /// Returns all the cells of the text, with the sign cell in front, even past
    /// [`Lcd::CELLS`].
    fn all_cells(&self) -> Vec<LcdCell> {
        let mut out = Vec::new();
        if !self.text.starts_with('-') {
            out.push(LcdCell::BLANK);
        }
        // Whether the last cell came from a character and can still take a mark.
        let mut open = false;
        for c in self.text.chars() {
            if let Some(mark) = CellMark::from_char(c) {
                match out.last_mut() {
                    Some(cell) if open => cell.mark = Some(mark),
                    _ => out.push(LcdCell {
                        ch: ' ',
                        mark: Some(mark),
                    }),
                }
                open = false;
            } else {
                out.push(LcdCell { ch: c, mark: None });
                open = true;
            }
        }
        out
    }
}

/// Inserts a comma, the power-up group separator, every three digits of an unsigned
/// integer string.
pub(crate) fn group_thousands(int_digits: &str) -> String {
    let len = int_digits.chars().count();
    let mut out = String::with_capacity(len + len / 3);
    for (i, c) in int_digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Formats `x` for the display in the given notation, with a point as the radix mark and
/// commas between groups.
///
/// It rounds for display only. [`Calculator::display`](crate::Calculator::display)
/// applies the [`RadixMark`] setting.
///
/// When rounding would carry past 9.999999999E99 the display does not round: it shows
/// the first seven mantissa digits, cut, such as `9.999960 99` for 9.99996E99 in FIX 4.
pub(crate) fn format_real(x: Real, notation: Notation) -> String {
    let n = notation.digits;
    match notation.kind {
        FormatKind::Fix => fix(x, n).unwrap_or_else(|| sci(x, n)),
        FormatKind::Sci => sci(x, n),
        FormatKind::Eng => eng(x, n),
    }
}

/// The mantissa digits that fit beside an exponent: 10 digit cells less three for the
/// exponent's sign and two digits.
pub(crate) const EXPONENT_MANTISSA_DIGITS: usize = 7;

fn sign(x: Real) -> &'static str {
    if x.is_negative() { "-" } else { "" }
}

fn exponent_text(e: i32) -> String {
    format!("{}{:02}", if e < 0 { "-" } else { "" }, e.unsigned_abs())
}

// The layout of the exponent was measured on an original HP-15C (2026-12-09).
/// Joins the mantissa at the left and the exponent at the right, with spaces between
/// them.
///
/// The display has 10 digit cells, and the mantissa's minus sign has a cell of its own at
/// the left. `.` and `,` share the cell of the digit they follow. The spaces fill the gap
/// so that the mantissa digits, the spaces and the exponent characters (two digits, and a
/// `-` for a negative exponent) take 10 cells: `1.0000   15`, `2.0000  -10`, `1.000000-04`.
pub(crate) fn with_exponent(mantissa: &str, exponent: &str) -> String {
    let digits = mantissa.chars().filter(char::is_ascii_digit).count();
    let spaces = 10usize.saturating_sub(digits + exponent.chars().count());
    format!("{mantissa}{}{exponent}", " ".repeat(spaces))
}

/// Returns, for FIX `n`, the number of decimals shown and `|x|` rounded to them as an
/// integer, or `None` when the number must be shown in SCI instead.
fn fix_scaled(x: Real, n: Digit) -> Option<(u32, u128)> {
    let e = i32::from(x.exponent());
    if e >= 10 {
        return None;
    }
    // Digits left of the point (a lone leading zero counts as one); the display holds 10.
    let int_digits = u32::try_from(e + 1).unwrap_or(1).max(1);
    let decimals = u32::from(n.get()).min(10 - int_digits);
    let scaled = x.round_to_decimals(decimals)?;
    if scaled == 0 {
        return None;
    }
    Some((decimals, scaled))
}

/// Formats `x` in FIX `n`, or returns `None` when the number must be shown in SCI
/// instead.
fn fix(x: Real, n: Digit) -> Option<String> {
    if x.is_zero() {
        return Some(format!("0.{}", "0".repeat(usize::from(n.get()))));
    }
    let (decimals, scaled) = fix_scaled(x, n)?;
    let decimals = usize::try_from(decimals).ok()?;
    let text = format!("{scaled:0>width$}", width = decimals + 1);
    if text.len() > decimals + 10 {
        return None;
    }
    let (int_part, frac_part) = text.split_at(text.len() - decimals);
    Some(format!(
        "{}{}.{}",
        sign(x),
        group_thousands(int_part),
        frac_part
    ))
}

/// Returns the text of a matrix descriptor in X, filling the ten digit cells.
///
/// The matrix name is at the left and the numbers of rows and columns at the right
/// (Owner's Handbook pp. 140 and 142). The name takes the first cell and the row count is
/// right-aligned in the next six; the column count is right-aligned in the last three.
/// The HP-15C ROM shows `A     2  3` and `C    23  2`.
///
/// The name is `A`, `b`, `C`, `d` or `E`, as the seven-segment display draws it. A matrix
/// in LU form has two dashes after the name (p. 148), as in `A--   2  2`.
pub(crate) fn descriptor_text(name: MatrixName, rows: usize, cols: usize, lu: bool) -> String {
    let dashes = if lu { "--" } else { "" };
    format!("{}{dashes:<2}{rows:>4}{cols:>3}", name.display_letter())
}

/// Rounds `x` to the value the display shows for `notation`, as RND does.
///
/// FIX `n` rounds to `n` decimals (fewer when the integer part leaves no room, as the
/// display does). SCI `n` and ENG `n` round to `n + 1` significant digits. A FIX
/// number that the display shows in scientific form is rounded like SCI `n`.
///
/// A number that would round past 9.999999999E99 is returned unchanged, as the display
/// shows it unrounded.
pub(crate) fn round_to_notation(x: Real, notation: Notation) -> Real {
    if x.is_zero() {
        return x;
    }
    let n = notation.digits;
    let rounded = match notation.kind {
        FormatKind::Fix => match fix_scaled(x, n) {
            Some((decimals, scaled)) => u64::try_from(scaled).ok().map(|m| {
                let magnitude = Real::from_scaled(m, -i32::try_from(decimals).or_invariant(0));
                signed_like(x, magnitude)
            }),
            None => round_significant(x, n),
        },
        FormatKind::Sci | FormatKind::Eng => round_significant(x, n),
    };
    rounded.unwrap_or(x)
}

/// Rounds to `n + 1` significant digits, or `None` when the carry would pass `E99`.
fn round_significant(x: Real, n: Digit) -> Option<Real> {
    let sig = u32::from(n.get()) + 1;
    let (q, e) = x.round_sig(sig)?;
    let scale = e - i32::try_from(sig).ok()? + 1;
    Some(signed_like(x, Real::from_scaled(q, scale)))
}

/// Returns `magnitude` with the sign of `x`.
fn signed_like(x: Real, magnitude: Real) -> Real {
    if x.is_negative() {
        -magnitude
    } else {
        magnitude
    }
}

/// Returns the digits of the mantissa as text, padded with zeros on the right to `width`.
fn mantissa_text(q: u64, width: usize) -> String {
    let mut s = q.to_string();
    while s.len() < width {
        s.push('0');
    }
    s
}

// Measured on an original HP-15C in FIX 4 (issue 15); *unverified* in SCI and ENG, which
// use the same rule.
/// Returns the text shown for `x` when rounding it would carry past `E99`.
///
/// The number is not rounded, and the first seven mantissa digits are cut from it,
/// because the display has room for no more beside the exponent.
fn unrounded_text(x: Real) -> String {
    let digits = x.digits();
    let head: String = digits.chars().take(1).collect();
    let tail: String = digits
        .chars()
        .take(EXPONENT_MANTISSA_DIGITS)
        .skip(1)
        .collect();
    with_exponent(
        &format!("{}{}.{}", sign(x), head, tail),
        &exponent_text(i32::from(x.exponent())),
    )
}

fn sci(x: Real, digit: Digit) -> String {
    let n = usize::from(digit.get());
    let Some((q, e)) = x.round_sig(u32::from(digit.get()) + 1) else {
        return unrounded_text(x);
    };
    let digits = mantissa_text(if x.is_zero() { 0 } else { q }, n + 1);
    let shown: String = digits.chars().take(EXPONENT_MANTISSA_DIGITS).collect();
    let (head, tail) = shown.split_at(1);
    with_exponent(&format!("{}{}.{}", sign(x), head, tail), &exponent_text(e))
}

/// Formats `x` in ENG `n`: rounded to `n + 1` significant digits, with one to three
/// integer digits.
///
/// Only [`EXPONENT_MANTISSA_DIGITS`] mantissa digits fit beside the exponent, integer
/// digits included. The rest are cut after the rounding, not rounded again: 12.3456789 in
/// ENG 7 rounds to 12.345679 and shows `12.34567 00`, as the HP-15C ROM does.
fn eng(x: Real, digit: Digit) -> String {
    let n = usize::from(digit.get());
    let Some((q, e)) = x.round_sig(u32::from(digit.get()) + 1) else {
        return unrounded_text(x);
    };
    let eng_exp = 3 * e.div_euclid(3);
    let int_len = usize::try_from(e - eng_exp + 1).or_invariant(1);
    let digits = mantissa_text(if x.is_zero() { 0 } else { q }, (n + 1).max(int_len));
    let int_part: String = digits.chars().take(int_len).collect();
    let frac_part: String = digits
        .chars()
        .take(EXPONENT_MANTISSA_DIGITS)
        .skip(int_len)
        .collect();
    with_exponent(
        &format!("{}{}.{}", sign(x), int_part, frac_part),
        &exponent_text(eng_exp),
    )
}

/// Returns the display text in program mode, cell by cell.
///
/// It is the line number and a dash (`u` for the "User" form of STO and RCL, Owner's
/// Handbook p. 176), then the keycodes right-aligned in the other 6 of the 10 digit
/// cells, such as `001-42,21,11`, `002- 43 32`, `004-     2`, `001-42,21, .2` and
/// `001-  44 .3`. A decimal point or a comma shares the cell before it and takes none, so
/// a field `.n` is a blank cell with the point, then `n` (see
/// [`Listing::display_cells`](crate::listing::Listing::display_cells)). Line 000, or a
/// line without a listing, shows only its number and the dash, such as `000-` or `005-`.
///
/// The text uses the power-up convention;
/// [`Calculator::display`](crate::Calculator::display) applies the [`RadixMark`].
pub(crate) fn program_line_text(line: usize, op: Option<Op>) -> String {
    let codes = op
        .and_then(Op::listing)
        .map(|listing| listing.display_cells())
        .unwrap_or_default();
    let mark = if op.is_some_and(Op::is_user_form) {
        'u'
    } else {
        '-'
    };
    let cells = codes.chars().filter(|c| !matches!(c, '.' | ',')).count();
    let padding = if codes.is_empty() {
        String::new()
    } else {
        " ".repeat(6usize.saturating_sub(cells))
    };
    format!("{line:03}{mark}{padding}{codes}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Digit;
    use crate::test_util::r;
    use std::collections::BTreeSet;

    #[test]
    fn group_thousands_puts_commas_between_groups() {
        assert_eq!(group_thousands("1234567"), "1,234,567");
    }

    #[test]
    fn format_real_in_each_notation() {
        let x = Real::from(123456_u32);
        assert_eq!(format_real(x, Notation::fix(Digit::D4)), "123,456.0000");
        assert_eq!(format_real(x, Notation::sci(Digit::D4)), "1.2346   05");
        assert_eq!(format_real(x, Notation::eng(Digit::D2)), "123.     03");
    }

    #[test]
    fn exponent_layout_fills_ten_cells() {
        // Measured on an original HP-15C (2026-12-09).
        let f4 = Notation::fix(Digit::D4);
        assert_eq!(format_real(r(false, 1, 15), f4), "1.0000   15");
        assert_eq!(format_real(r(false, 2, -10), f4), "2.0000  -10");
        assert_eq!(format_real(r(true, 2, -10), f4), "-2.0000  -10");
        let s9 = Notation::sci(Digit::D9);
        assert_eq!(format_real(r(false, 1_718_281_828, -9), s9), "1.718281 00");
        assert_eq!(format_real(r(false, 1_718_281_828, -4), s9), "1.718281 05");
        assert_eq!(format_real(r(false, 1, -4), s9), "1.000000-04");
        assert_eq!(format_real(r(true, 1, -4), s9), "-1.000000-04");
        assert_eq!(format_real(r(false, 999_996, 94), f4), "9.999960 99");
        let e2 = Notation::eng(Digit::D2);
        assert_eq!(format_real(r(false, 12345, 0), e2), "12.3     03");
        assert_eq!(format_real(r(false, 12345, -8), e2), "123.    -06");
    }

    /// Issue 51. The texts are what the HP-15C ROM shows.
    #[test]
    fn eng_shows_at_most_seven_mantissa_digits() {
        let eng = |x, n| format_real(x, Notation::eng(n));
        assert_eq!(eng(r(false, 123_456_789, -9), Digit::D9), "123.4567-03");
        assert_eq!(eng(r(true, 123_456_789, -9), Digit::D9), "-123.4567-03");
        assert_eq!(eng(r(false, 123_456_789, -8), Digit::D9), "1.234567 00");
        // Cut after rounding to n + 1 digits, not rounded to seven.
        assert_eq!(eng(r(false, 123_456_789, -7), Digit::D7), "12.34567 00");
        assert_eq!(eng(r(false, 123_456_789, -7), Digit::D6), "12.34568 00");
        // A rounding carry that adds an integer digit.
        assert_eq!(eng(r(false, 9_999_999_999, -9), Digit::D8), "10.00000 00");
    }

    /// Issue 51: the mantissa digits, the spaces and the whole exponent fill the 10 cells
    /// beside the sign, for every digit count, integer width and sign.
    #[test]
    fn eng_always_fills_ten_cells_and_keeps_the_exponent() {
        let digits = (0..=9).map(|n| Digit::try_from(n).unwrap());
        for n in digits {
            for mantissa in [1_000_000_000, 1_234_567_891, 9_999_999_999] {
                for e in -99..=98 {
                    for negative in [false, true] {
                        let magnitude = Real::from_scaled(mantissa, e - 9);
                        let x = if negative { -magnitude } else { magnitude };
                        let (_, shown_e) = x.round_sig(u32::from(n.get()) + 1).unwrap();
                        let exponent = exponent_text(3 * shown_e.div_euclid(3));
                        for radix in [RadixMark::Point, RadixMark::Comma] {
                            let text = radix.apply(format_real(x, Notation::eng(n)));
                            let unsigned = text.strip_prefix('-').unwrap_or(&text);
                            let cells = unsigned.chars().filter(|c| !matches!(c, '.' | ','));
                            assert_eq!(cells.count(), 10, "ENG {n:?} of {x:?}: {text}");
                            assert_eq!(text.starts_with('-'), negative, "{text}");
                            assert!(text.ends_with(&exponent), "ENG {n:?} of {x:?}: {text}");
                        }
                    }
                }
            }
        }
    }

    /// Issue 51: RND keeps the digits that ENG has no room to show.
    #[test]
    fn rnd_in_eng_keeps_the_digits_the_display_cuts() {
        let x = Real::from_scaled(123_456_789, -9);
        assert_eq!(round_to_notation(x, Notation::eng(Digit::D9)), x);
        assert_eq!(
            round_to_notation(x, Notation::eng(Digit::D7)),
            Real::from_scaled(12_345_679, -8)
        );
    }

    #[test]
    fn descriptor_text_shows_name_size_and_lu_dashes() {
        assert_eq!(descriptor_text(MatrixName::A, 2, 3, false), "A     2  3");
        assert_eq!(descriptor_text(MatrixName::B, 0, 0, false), "b     0  0");
        assert_eq!(descriptor_text(MatrixName::C, 8, 8, true), "C--   8  8");
    }

    #[test]
    fn round_to_notation_rounds_as_rnd_does() {
        let x = Real::from_scaled(123456789, -4); // 12345.6789
        assert_eq!(
            round_to_notation(x, Notation::fix(Digit::D2)).to_string(),
            "1.234568000E4"
        );
        assert_eq!(
            round_to_notation(x, Notation::sci(Digit::D2)).to_string(),
            "1.230000000E4"
        );
    }

    #[test]
    fn radix_mark_swaps_points_and_commas() {
        let x = format_real(r(true, 123456789, -2), Notation::fix(Digit::D4));
        assert_eq!(x, "-1,234,567.890");
        assert_eq!(RadixMark::Point.apply(x.clone()), "-1,234,567.890");
        assert_eq!(RadixMark::Comma.apply(x), "-1.234.567,890");
        assert_eq!(RadixMark::Comma.apply("1.23 -05".to_string()), "1,23 -05");
        assert_eq!(RadixMark::Point.swapped(), RadixMark::Comma);
        assert_eq!(RadixMark::Comma.swapped(), RadixMark::Point);
        assert_eq!(RadixMark::default(), RadixMark::Point);
    }

    #[test]
    fn grouping() {
        assert_eq!(group_thousands("1"), "1");
        assert_eq!(group_thousands("123"), "123");
        assert_eq!(group_thousands("1234"), "1,234");
        assert_eq!(group_thousands("123456"), "123,456");
    }

    #[test]
    fn fix_format() {
        let f4 = Notation::fix(Digit::D4);
        assert_eq!(format_real(Real::ZERO, f4), "0.0000");
        assert_eq!(format_real(r(true, 5, 0), f4), "-5.0000");
        assert_eq!(format_real(r(false, 12345678, -4), f4), "1,234.5678");
        assert_eq!(format_real(r(false, 123456789, 0), f4), "123,456,789.0");
        assert_eq!(format_real(r(false, 1, 10), f4), "1.0000   10");
        assert_eq!(format_real(r(false, 1, -5), f4), "1.0000  -05");
        assert_eq!(format_real(r(false, 5, -5), f4), "0.0001");
        assert_eq!(
            format_real(r(false, 25, -1), Notation::fix(Digit::D0)),
            "3."
        );
        assert_eq!(
            format_real(r(true, 25, -1), Notation::fix(Digit::D0)),
            "-3."
        );
        assert_eq!(
            format_real(r(false, 9_999_999_999, 0), Notation::fix(Digit::D0)),
            "9,999,999,999."
        );
        assert_eq!(
            format_real(r(false, 99_999_999_995, -1), Notation::fix(Digit::D0)),
            "1.       10"
        );
    }

    #[test]
    fn rounding_matches_display() {
        let x = r(false, 123456789, -4); // 12345.6789
        assert_eq!(
            round_to_notation(x, Notation::fix(Digit::D2)),
            r(false, 1234568, -2)
        );
        assert_eq!(
            round_to_notation(x, Notation::fix(Digit::D0)),
            r(false, 12346, 0)
        );
        assert_eq!(
            round_to_notation(x, Notation::sci(Digit::D2)),
            r(false, 123, 2)
        );
        assert_eq!(
            round_to_notation(x, Notation::eng(Digit::D1)),
            r(false, 12, 3)
        );
        assert_eq!(
            round_to_notation(r(true, 25, -1), Notation::fix(Digit::D0)),
            r(true, 3, 0)
        );
        // Too small for FIX: shown, and so rounded, as SCI.
        assert_eq!(
            round_to_notation(r(false, 123456, -10), Notation::fix(Digit::D4)),
            r(false, 12346, -9)
        );
        // A carry moves the exponent.
        assert_eq!(
            round_to_notation(r(false, 99996, -4), Notation::sci(Digit::D3)),
            r(false, 1, 1)
        );
        assert_eq!(
            round_to_notation(Real::ZERO, Notation::sci(Digit::D3)),
            Real::ZERO
        );
        // A carry past E99 leaves the number unchanged (measured on an original HP-15C
        // in FIX 4, issue 15; SCI and ENG *unverified*).
        let big = r(false, 999_996, 94); // 9.99996E99
        assert_eq!(round_to_notation(big, Notation::fix(Digit::D4)), big);
        assert_eq!(round_to_notation(big, Notation::sci(Digit::D3)), big);
        assert_eq!(round_to_notation(big, Notation::eng(Digit::D3)), big);
    }

    #[test]
    fn sci_format() {
        let s4 = Notation::sci(Digit::D4);
        assert_eq!(format_real(r(false, 123456, 0), s4), "1.2346   05");
        assert_eq!(format_real(r(true, 123456, -10), s4), "-1.2346  -05");
        assert_eq!(format_real(Real::ZERO, s4), "0.0000   00");
        assert_eq!(
            format_real(r(false, 1234567891, -9), Notation::sci(Digit::D9)),
            "1.234567 00"
        );
        assert_eq!(format_real(r(false, 9_999_999_999, 90), s4), "9.999999 99");
        // Rounding 9.99996E99 to five digits would carry past E99, so the display shows
        // seven digits, cut (measured on an original HP-15C in FIX 4, issue 15; SCI
        // *unverified*).
        assert_eq!(format_real(r(false, 999_996, 94), s4), "9.999960 99");
        assert_eq!(
            format_real(r(true, 999_996, 94), Notation::sci(Digit::D2)),
            "-9.999960 99"
        );
    }

    #[test]
    fn eng_format() {
        let e2 = Notation::eng(Digit::D2);
        assert_eq!(format_real(r(false, 12345, 0), e2), "12.3     03");
        assert_eq!(format_real(r(false, 12345, -7), e2), "1.23    -03");
        assert_eq!(format_real(r(false, 12345, -9), e2), "12.3    -06");
        assert_eq!(format_real(Real::ZERO, e2), "0.00     00");
        assert_eq!(
            format_real(r(false, 5, 0), Notation::eng(Digit::D0)),
            "5.       00"
        );
        assert_eq!(
            format_real(r(false, 12345, 0), Notation::eng(Digit::D0)),
            "10.      03"
        );
        // A carry past E99 is not rounded (*unverified* in ENG, issue 15).
        assert_eq!(format_real(r(false, 999_996, 94), e2), "9.999960 99");
    }

    #[test]
    fn program_line_text_aligns_listing() {
        use crate::Reg;
        use crate::op::{ArithOp, Label, Op, RegArg, Target};
        assert_eq!(program_line_text(0, None), "000-");
        assert_eq!(
            program_line_text(2, Some(Op::Digit(Digit::D2))),
            "002-     2"
        );
        assert_eq!(
            program_line_text(9, Some(Op::Arith(ArithOp::Add))),
            "009-    40"
        );
        // Measured on an original HP-15C (2026-12-09): checks 18, 20, 22 and 6b.
        let label = |l: Label| Some(Op::Label(l));
        assert_eq!(program_line_text(1, label(Label::A)), "001-42,21,11");
        assert_eq!(program_line_text(2, Some(Op::Rtn)), "002- 43 32");
        assert_eq!(
            program_line_text(1, label(Label::dotted(Digit::D2))),
            "001-42,21, .2"
        );
        // Check 40 in docs/checks-round3.md, measured on an original HP-15C (2026-12-12):
        // in a two-field line the point sits on the blank cell joining the fields.
        assert_eq!(
            program_line_text(1, Some(Op::Sto(RegArg::Direct(Reg::dotted(Digit::D3))))),
            "001-  44 .3"
        );
        // A one-digit last field is not padded: one blank joins the fields and the line is
        // right-aligned. Measured on the HP-15C ROM in a simulator (2026-12-14); the real
        // calculator reading `001- 42  1` (check 71, step 2, in `docs/checks-round4.md`)
        // was a miscount.
        let sto = |n: Digit| Some(Op::Sto(RegArg::Direct(Reg::numbered(n))));
        assert_eq!(program_line_text(1, sto(Digit::D1)), "001-  44 1");
        assert_eq!(program_line_text(1, sto(Digit::D0)), "001-  44 0");
        assert_eq!(
            program_line_text(1, Some(Op::Gto(Target::Label(Label::numbered(Digit::D3))))),
            "001-  22 3"
        );
        // Not measured: the same rule for the other two-field `.n` lines.
        assert_eq!(
            program_line_text(1, Some(Op::Rcl(RegArg::Direct(Reg::dotted(Digit::D1))))),
            "001-  45 .1"
        );
    }

    /// The characters of `cells` as a string, with each mark shown after its cell.
    fn render(cells: &[LcdCell]) -> String {
        cells
            .iter()
            .map(|c| match c.mark {
                Some(m) => format!("{}{}", c.ch, m.char()),
                None => c.ch.to_string(),
            })
            .collect::<Vec<_>>()
            .join("|")
    }

    /// The untruncated cells for `text`.
    fn all_cells(text: &str) -> Vec<LcdCell> {
        Lcd {
            text: text.to_owned(),
            ..Lcd::default()
        }
        .all_cells()
    }

    #[test]
    fn marks_join_the_cell_before_them() {
        assert_eq!(render(&all_cells("1,234.5678")), " |1,|2|3|4.|5|6|7|8");
        assert_eq!(all_cells("1,234.5678").len(), 9);
    }

    #[test]
    fn mark_can_follow_a_blank_cell() {
        let c = all_cells("001-  44 .3");
        assert_eq!(c.len(), 11);
        assert_eq!(
            c[9],
            LcdCell {
                ch: ' ',
                mark: Some(CellMark::Point)
            }
        );
        assert_eq!(
            c[10],
            LcdCell {
                ch: '3',
                mark: None
            }
        );
    }

    #[test]
    fn exponent_gap_is_blank_cells() {
        let c = all_cells("1       00");
        assert_eq!(c.len(), 11);
        assert!(c[2..9].iter().all(|c| c.ch == ' ' && c.mark.is_none()));
        assert_eq!(render(&all_cells("-1.2345  -06")), "-|1.|2|3|4|5| | |-|0|6");
        assert_eq!(all_cells("-1.2345  -06").len(), 11);
    }

    #[test]
    fn plain_text_is_one_cell_per_character() {
        let c = all_cells(" Error  4");
        // The sign cell and the nine characters.
        assert_eq!(c.len(), 10);
        assert!(c.iter().all(|c| c.mark.is_none()));
        assert_eq!(c[7].ch, ' ');
    }

    #[test]
    fn sign_cell_is_reserved() {
        let cells_of = |text: &str| {
            Lcd {
                text: text.to_owned(),
                ..Lcd::default()
            }
            .cells()
        };
        let positive = cells_of("1.2345  -06");
        let negative = cells_of("-1.2345   06");
        assert_eq!(positive[0].ch, ' ');
        assert_eq!(negative[0].ch, '-');
        // The exponent digits (the last two cells) coincide.
        assert_eq!(positive[9..], negative[9..]);
        assert_eq!(all_cells("001-42,21,11").len(), 11);
        assert_eq!(all_cells("-1,234,567,890").len(), 11);
        assert_eq!(all_cells("A--   2  2").len(), 11);
        assert_eq!(all_cells("C    23  2").len(), 11);
    }

    #[test]
    fn stray_marks_get_a_blank_cell() {
        // The sign cell, then a blank cell for the mark, then the 5.
        assert_eq!(all_cells(".5").len(), 3);
        assert_eq!(
            all_cells(".5")[1],
            LcdCell {
                ch: ' ',
                mark: Some(CellMark::Point)
            }
        );
        assert_eq!(all_cells("1..").len(), 3);
        assert_eq!(all_cells("").len(), 1);
    }

    #[test]
    fn cells_are_padded_and_cut_to_eleven() {
        let short = Lcd {
            text: "-1".to_owned(),
            ..Lcd::default()
        }
        .cells();
        assert_eq!(short[0].ch, '-');
        assert_eq!(short[1].ch, '1');
        assert!(short[2..].iter().all(|c| *c == LcdCell::BLANK));
        let long = Lcd {
            text: "0123456789ABCDEF".to_owned(),
            ..Lcd::default()
        }
        .cells();
        assert_eq!(long.len(), Lcd::CELLS);
        assert_eq!(long[0], LcdCell::BLANK);
        assert_eq!(long[10].ch, '9');
        assert_eq!(Lcd::default().cells(), [LcdCell::BLANK; 11]);
    }

    /// Checks that the display fits in the cells and records its text in `seen`.
    fn check_fits(calc: &crate::Calculator, context: &str, seen: &mut BTreeSet<String>) {
        let display = calc.display();
        let n = display.all_cells().len();
        assert!(
            n <= Lcd::CELLS,
            "{context}: {:?} needs {n} cells",
            display.text
        );
        seen.insert(display.text);
    }

    #[test]
    fn every_display_the_calculator_produces_fits() {
        use crate::{Calculator, Key};

        // Starting states: digit entry, FIX, SCI and ENG numbers, negative values, Program
        // mode, matrices (A is 2 x 2, with its row and column in R0 and R1 for USER mode)
        // and a program that runs for ever.
        let setups = [
            "",
            "1 2 3 4 5 6 7 8 9 0 CHS",
            "1 . 5 CHS EEX CHS 9 9",
            "1 2 3 4 5 6 . 7 8 9 1 CHS ENTER",
            "f 7 9 1 2 3 . 4 5 CHS ENTER",
            "f 8 9 1 . 5 CHS EEX CHS 5 ENTER",
            "f 9 9 1 . 5 CHS EEX CHS 5 ENTER",
            "f 9 9 1 2 3 4 CHS EEX CHS 9 ENTER",
            "0 1/x",
            "g EEX CHS",
            "g R/S",
            "g R/S f SST sqrt 1 STO . 3 STO + 1 RCL - . 4 GTO . 5 f CHS 1",
            "2 ENTER 2 f SIN sqrt",
            "2 ENTER 2 f SIN sqrt 1 STO 0 1 STO 1 f RCL 7",
            "2 ENTER 2 f SIN sqrt RCL CHS sqrt",
            "2 ENTER 2 f SIN sqrt f CHS 1 1 STO sqrt 2 STO 1 1 STO sqrt 2 STO 0 1 STO sqrt 1 STO 1 \
             1 STO sqrt RCL CHS sqrt f CHS 9",
            "2 ENTER 2 f SIN sqrt f RCL g R/S",
            "f RCL g R/S",
            "g R/S f SST sqrt GTO sqrt g R/S f sqrt",
        ];
        let suffixes = [
            "", "1", ". 2", "sqrt", "+ 1", "+ . 3", "TAN", "COS", "CHS sqrt", "sqrt 1",
        ];
        let mut seen = BTreeSet::new();
        for setup in setups {
            for swapped in [false, true] {
                for prefix in ["", "f ", "g ", "STO ", "RCL "] {
                    for key in Key::ALL {
                        for suffix in suffixes {
                            let mut calc = Calculator::new();
                            calc.press_keys(setup).unwrap();
                            if swapped {
                                calc.swap_digit_separators();
                            }
                            let keys = format!("{prefix}{} {suffix}", key.mnemonic());
                            let keys = crate::keys::parse_sequence(&keys).unwrap();
                            let context = format!("{setup:?}, swapped {swapped}, then {keys:?}");
                            let Some((last, first)) = keys.split_last() else {
                                continue;
                            };
                            for &k in first {
                                calc.press(k);
                                check_fits(&calc, &context, &mut seen);
                            }
                            // The last key is held, then times out, then comes up.
                            calc.hold(*last);
                            check_fits(&calc, &context, &mut seen);
                            calc.hold_timeout();
                            check_fits(&calc, &context, &mut seen);
                            calc.release();
                            check_fits(&calc, &context, &mut seen);
                        }
                    }
                }
            }
        }
        // The sweep reached each kind of display.
        for expected in [
            "running",
            "null",
            "A  1,1",
            "A--   2  2",
            "A     2  2",
            " Error  0",
            "001-42,21,11",
            "-1.5     -99",
            "-1,234,567,890",
        ] {
            assert!(seen.contains(expected), "no display {expected:?}");
        }
        assert!(
            seen.iter().any(|t| t.ends_with("  44 .1")),
            "no two-field line with a point"
        );
        assert!(
            seen.iter().any(|t| t.starts_with("001u")),
            "no `u` program line"
        );
        assert!(seen.iter().any(|t| t == "19 46  0-0"), "no MEM display");
    }
}
