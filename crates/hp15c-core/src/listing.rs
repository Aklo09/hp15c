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

/// The keycodes of one program line, as the HP-15C shows them after the line number.
///
/// A line has one to three fields of two characters each. One field is shown alone, two
/// are separated by a space and three by commas. The `Display` text is exactly what the
/// calculator shows: ` 2` for the digit 2, `43 32` for RTN, `44,40, 1` for STO + 1 and
/// `42,21,.1` for LBL .1.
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
