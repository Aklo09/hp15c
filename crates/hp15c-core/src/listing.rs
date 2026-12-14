//! The keycode listing of a program line, such as `42,21,11`.

use std::fmt;

/// One 2-character field of a listing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// The keycodes of one program line.
///
/// A line has one to three fields of two characters each. One field is shown alone, two
/// are separated by a space and three by commas. The `Display` text is the Handbook
/// listing format that the program files use: ` 2` for the digit 2, `43 32` for RTN,
/// `44  1` for STO 1, `44,40, 1` for STO + 1 and `42,21,.1` for LBL .1. The display
/// lays the fields out in its cells slightly differently (`Listing::display_cells`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listing {
    fields: [Field; 3],
    len: usize,
}

impl Listing {
    /// Builds a listing from one to three fields. Extra fields are dropped.
    pub(crate) fn new(fields: &[Field]) -> Listing {
        let mut out = [Field::Code(0); 3];
        let len = fields.len().min(3);
        out[..len].copy_from_slice(&fields[..len]);
        Listing { fields: out, len }
    }

    /// Builds a listing from plain keycodes.
    pub(crate) fn from_codes(codes: &[u8]) -> Listing {
        let mut fields = [Field::Code(0); 3];
        let len = codes.len().min(3);
        for (slot, &c) in fields.iter_mut().zip(codes) {
            *slot = Field::Code(c);
        }
        Listing { fields, len }
    }

    /// The listing as the display shows it, in the power-up convention.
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
    /// The two display cells of the field, with a `.` mark after the first where a dotted
    /// field has one: `42`, ` 2` or ` .2`.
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
