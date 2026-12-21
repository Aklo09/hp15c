//! The keycode listing of a program line, such as `42,21,11`.

use std::fmt;

/// One 2-character field of a listing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Field {
    /// A keycode or digit, right-aligned in two characters.
    Code(u8),
    /// A dotted register or label, written `.n`.
    Dotted(u8),
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Field::Code(c) => write!(f, "{c:>2}"),
            Field::Dotted(n) => write!(f, ".{n}"),
        }
    }
}

// The display lays the fields out in its cells slightly differently from this text; see
// `Listing::display_cells`.
/// The keycodes of one program line, such as `42,21,11` for `LBL A`.
///
/// [`Op::listing`](crate::Op::listing) returns it. A line has one to three fields of two
/// characters each. The `Display` text is the Handbook listing format that the program
/// files use: one field is shown alone, two are separated by a space and three by commas.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, Label, Op};
///
/// let listing = |op: Op| op.listing().map(|l| l.to_string());
/// assert_eq!(listing(Op::Digit(Digit::D2)), Some(" 2".to_string()));
/// assert_eq!(listing(Op::Rtn), Some("43 32".to_string()));
/// assert_eq!(listing(Op::Label(Label::A)), Some("42,21,11".to_string()));
/// // A `.` and the digit after it make one field: LBL .1.
/// let dotted = Label::from_index(11).ok_or("no label .1")?;
/// assert_eq!(listing(Op::Label(dotted)), Some("42,21,.1".to_string()));
/// // An instruction that cannot be stored in a program has no listing.
/// assert_eq!(listing(Op::ProgramMode), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Listing {
    fields: [Field; 3],
    len: usize,
}

impl Listing {
    /// Creates a listing from one to three fields. Extra fields are dropped.
    pub(crate) fn new(fields: &[Field]) -> Listing {
        let mut out = [Field::Code(0); 3];
        let len = fields.len().min(3);
        out[..len].copy_from_slice(&fields[..len]);
        Listing { fields: out, len }
    }

    /// Returns the listing as the display shows it, in the power-up convention.
    ///
    /// Unlike the `Display` text, which is the format of program files, this follows the
    /// 10 digit cells of the display. A field is two cells: a one-digit code is a blank and
    /// the digit, and a dotted field is a blank cell carrying the point, then the digit.
    /// Two fields are joined by one blank cell; three are joined by commas, which attach
    /// to the cell before them, so the three fields take 6 cells. When the second of two
    /// fields is dotted, the one blank cell that joins them carries its point: `44 .3`
    /// is `44`, a blank cell with the point, and `3` (measured on an original HP-15C,
    /// 2026-12-12, check 40 in `docs/checks-round3.md`, for `STO .3`; the other
    /// two-field `.n` lines are *unverified*). When the second of two fields is a single
    /// digit it is not padded: `44 1` is `44`, a blank and `1`, so the line ends in the
    /// digit and the whole listing is right-aligned (measured on the HP-15C ROM in a
    /// simulator, 2026-12-14; the real-calculator reading `001- 42  1` of check 71 was a
    /// miscount).
    /// For example `42,21,11`, `43 32`, ` 2`, `44 .3`, `44 1` and `42,21, .2`.
    pub(crate) fn display_cells(&self) -> String {
        let fields = &self.fields[..self.len];
        if let [first, second @ Field::Dotted(_)] = fields {
            return format!("{}{}", first.cells(), second.cells());
        }
        if let [first, Field::Code(digit @ 0..=9)] = fields {
            return format!("{} {digit}", first.cells());
        }
        let separator = if self.len == 2 { " " } else { "," };
        fields
            .iter()
            .map(|f| f.cells())
            .collect::<Vec<_>>()
            .join(separator)
    }
}

impl Field {
    /// Returns the two display cells of the field, with a `.` mark after the first where
    /// a dotted field has one: `42`, ` 2` or ` .2`.
    fn cells(self) -> String {
        match self {
            Field::Code(c) => format!("{c:>2}"),
            Field::Dotted(n) => format!(" .{n}"),
        }
    }
}

impl fmt::Display for Listing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let separator = if self.len == 2 { " " } else { "," };
        for (i, field) in self.fields[..self.len].iter().enumerate() {
            if i > 0 {
                f.write_str(separator)?;
            }
            write!(f, "{field}")?;
        }
        Ok(())
    }
}
