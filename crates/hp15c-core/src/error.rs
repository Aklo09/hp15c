//! The HP-15C error conditions.

use thiserror::Error;

/// An HP-15C error condition, shown on the display as `Error N`.
///
/// `N` is [`Error::number`], from 0 to 11. Each variant lists the usual conditions that
/// cause it, not every one. The display shows the error until the next key, which only
/// clears it. Methods such as [`Calculator::register`](crate::Calculator::register) and
/// the functions of [`math`](crate::math) also return it.
///
/// # Examples
///
/// ```
/// use hp15c_core::Error;
///
/// assert_eq!(Error::ImproperMath.number(), 0);
/// assert_eq!(Error::NoRoot.to_string(), "Error 8: SOLVE found no root");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Error {
    /// Error 0: an operation received an argument outside its domain, such as a division
    /// by zero.
    #[error("Error 0: improper math operation")]
    ImproperMath,
    /// Error 1: a matrix operation was applied to something that does not allow it, such
    /// as a descriptor in X or Y for a number operation.
    #[error("Error 1: improper matrix operation")]
    ImproperMatrixOperation,
    /// Error 2: a statistics operation cannot be done with the sums collected, such as a
    /// mean with no data points, a regression with all x equal, or ŷ,r with all y equal.
    #[error("Error 2: improper statistics operation")]
    ImproperStatistics,
    /// Error 3: a register number or a matrix element is outside what exists, or `f (i)`
    /// is used outside complex mode.
    #[error("Error 3: improper register number or matrix element")]
    ImproperRegister,
    /// Error 4: a line number or a label called does not exist in the program, or a
    /// program line is keyed in and there is no memory left for it.
    #[error("Error 4: improper line number or label call")]
    ImproperLine,
    /// Error 5: the return stack is full when a subroutine is called, or when a program
    /// line starts a SOLVE or ∫, which needs two free levels.
    #[error("Error 5: subroutine level too deep")]
    SubroutineTooDeep,
    /// Error 6: a flag number is above 9.
    #[error("Error 6: improper flag number")]
    ImproperFlag,
    /// Error 7: a program line started a SOLVE inside a SOLVE, or an integration inside
    /// an integration.
    #[error("Error 7: recursive SOLVE or integration")]
    RecursiveSolve,
    /// Error 8: SOLVE, started from the keyboard, found no root.
    #[error("Error 8: SOLVE found no root")]
    NoRoot,
    // Nothing in this crate returns this error; it exists to cover the numbers 0 to 11.
    /// Error 9: the service error of the HP-15C. This emulator never reports it.
    #[error("Error 9: service")]
    Service,
    /// Error 10: there is not enough free memory for a request, such as the registers of
    /// a matrix.
    #[error("Error 10: insufficient memory")]
    InsufficientMemory,
    /// Error 11: a matrix operation has a wrong argument: a number where a descriptor is
    /// needed (in X or in I), sizes that do not conform, a matrix that is not square, an
    /// odd row or column count in a complex transform, or a result matrix that is also an
    /// operand of `×`, `÷`, MATRIX 5 or MATRIX 6.
    #[error("Error 11: improper matrix argument")]
    ImproperMatrixArgument,
}

impl Error {
    /// Returns the number the calculator displays for this error, from 0 to 11.
    pub fn number(self) -> u8 {
        match self {
            Error::ImproperMath => 0,
            Error::ImproperMatrixOperation => 1,
            Error::ImproperStatistics => 2,
            Error::ImproperRegister => 3,
            Error::ImproperLine => 4,
            Error::SubroutineTooDeep => 5,
            Error::ImproperFlag => 6,
            Error::RecursiveSolve => 7,
            Error::NoRoot => 8,
            Error::Service => 9,
            Error::InsufficientMemory => 10,
            Error::ImproperMatrixArgument => 11,
        }
    }
}

/// The error of converting an integer to a type with a smaller range.
///
/// For example, `12` is not a [`Digit`](crate::Digit), and 1000 is not a
/// [`LineNumber`](crate::LineNumber). The message names the type and the
/// number: `invalid digit 12`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Digit;
///
/// let err = Digit::try_from(12).unwrap_err();
/// assert_eq!(err.to_string(), "invalid digit 12");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("invalid {what} {value}")]
pub struct OutOfRange {
    what: &'static str,
    value: u16,
}

impl OutOfRange {
    /// Creates an error for an out-of-range `value` of the kind called `what`
    /// (`"digit"`).
    pub(crate) const fn new(what: &'static str, value: u16) -> OutOfRange {
        OutOfRange { what, value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_of_range_names_the_kind_and_the_number() {
        assert_eq!(OutOfRange::new("digit", 12).to_string(), "invalid digit 12");
    }

    #[test]
    fn numbers_match_messages() {
        let all = [
            Error::ImproperMath,
            Error::ImproperMatrixOperation,
            Error::ImproperStatistics,
            Error::ImproperRegister,
            Error::ImproperLine,
            Error::SubroutineTooDeep,
            Error::ImproperFlag,
            Error::RecursiveSolve,
            Error::NoRoot,
            Error::Service,
            Error::InsufficientMemory,
            Error::ImproperMatrixArgument,
        ];
        for (i, e) in all.iter().enumerate() {
            assert_eq!(usize::from(e.number()), i);
            assert!(e.to_string().starts_with(&format!("Error {i}:")));
        }
    }
}
