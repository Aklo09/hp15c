//! Fallbacks for conversions that the surrounding code guarantees to succeed.

use std::fmt::Debug;

/// Unwraps an `Option` or `Result` that an invariant says holds a value.
///
/// Where the code can prove a conversion succeeds (a rounded value fits its mantissa, a
/// text the code formatted itself parses), `.or_invariant(fallback)` replaces
/// `.unwrap_or(fallback)`. Release builds return the fallback, so the calculator never
/// panics. Debug builds and tests fail instead, so that a broken invariant shows up as a
/// failing test and not as a plausible wrong number.
///
/// Use plain `unwrap_or` for a default that a user action or a saved state can reach.
pub(crate) trait Invariant<T> {
    /// Returns the value, or `fallback` if there is none.
    ///
    /// # Panics
    ///
    /// In debug builds only, when there is no value: the invariant is broken. The
    /// panic location is the call site (`#[track_caller]`).
    #[track_caller]
    fn or_invariant(self, fallback: T) -> T;
}

impl<T> Invariant<T> for Option<T> {
    #[track_caller]
    fn or_invariant(self, fallback: T) -> T {
        match self {
            Some(value) => value,
            None => {
                if cfg!(debug_assertions) {
                    panic!("invariant broken: expected a value, found None");
                }
                fallback
            }
        }
    }
}

impl<T, E: Debug> Invariant<T> for Result<T, E> {
    #[track_caller]
    fn or_invariant(self, fallback: T) -> T {
        match self {
            Ok(value) => value,
            Err(error) => {
                if cfg!(debug_assertions) {
                    panic!("invariant broken: expected a value, found {error:?}");
                }
                fallback
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Invariant;

    #[test]
    fn value_is_returned() {
        assert_eq!(Some(3).or_invariant(7), 3);
        assert_eq!(Ok::<_, ()>(3).or_invariant(7), 3);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "invariant broken")]
    fn none_fails_in_debug() {
        let _ = None::<i32>.or_invariant(7);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "invariant broken")]
    fn err_fails_in_debug() {
        let _ = Err::<i32, &str>("bad").or_invariant(7);
    }

    #[test]
    #[cfg(not(debug_assertions))]
    fn fallback_is_returned_in_release() {
        assert_eq!(None::<i32>.or_invariant(7), 7);
        assert_eq!(Err::<i32, &str>("bad").or_invariant(7), 7);
    }
}
