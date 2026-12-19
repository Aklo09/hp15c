//! The HP-15C error conditions.

use thiserror::Error;

/// An HP-15C error. The calculator shows it as `Error N`, where `N` is [`Error::number`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Error {
    /// Error 0: improper math operation, such as division by zero.
    #[error("Error 0: improper math operation")]
    ImproperMath,
    /// Error 1: improper matrix operation.
    #[error("Error 1: improper matrix operation")]
    ImproperMatrixOperation,
    /// Error 2: improper statistics operation.
    #[error("Error 2: improper statistics operation")]
    ImproperStatistics,
    /// Error 3: improper register number or matrix element.
    #[error("Error 3: improper register number or matrix element")]
    ImproperRegister,
    /// Error 4: improper line number or label call.
    #[error("Error 4: improper line number or label call")]
    ImproperLine,
    /// Error 5: subroutine level too deep.
    #[error("Error 5: subroutine level too deep")]
    SubroutineTooDeep,
    /// Error 6: improper flag number.
    #[error("Error 6: improper flag number")]
    ImproperFlag,
    /// Error 7: recursive SOLVE or integration.
    #[error("Error 7: recursive SOLVE or integration")]
    RecursiveSolve,
    /// Error 8: SOLVE found no root.
    #[error("Error 8: SOLVE found no root")]
    NoRoot,
    /// Error 9: service error.
    #[error("Error 9: service")]
    Service,
    /// Error 10: insufficient memory.
    #[error("Error 10: insufficient memory")]
    InsufficientMemory,
    /// Error 11: improper matrix argument.
    #[error("Error 11: improper matrix argument")]
    ImproperMatrixArgument,
}

impl Error {
    /// The number the calculator displays for this error (0 to 11).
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

/// A number outside the range of the type it was converted to, such as `12` for a
/// [`Digit`](crate::Digit). Returned by `TryFrom<u8>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("invalid {what} {value}")]
pub struct OutOfRange {
    what: &'static str,
    value: u8,
}

impl OutOfRange {
    /// An out-of-range `value` for the kind of thing called `what` (`"digit"`).
    pub(crate) const fn new(what: &'static str, value: u8) -> OutOfRange {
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
