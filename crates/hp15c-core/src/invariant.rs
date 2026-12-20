//! Fallbacks for conversions that the surrounding code guarantees to succeed.
//!
//! Each fallback taken is counted in a thread-local counter. [`Calculator`](crate::Calculator)
//! reads the counter around its public methods and keeps its own total, which
//! [`Calculator::internal_errors`](crate::Calculator::internal_errors) returns.

use std::cell::Cell;
use std::fmt::{self, Debug};

thread_local! {
    /// Fallbacks taken on this thread so far; saturates at `u32::MAX`.
    static FALLBACKS: Cell<u32> = const { Cell::new(0) };

    /// Test-only switch: when set, a broken invariant does not panic in debug builds.
    #[cfg(test)]
    static PANIC_OFF: Cell<bool> = const { Cell::new(false) };
}

/// Returns the number of fallbacks taken on the current thread so far.
///
/// The value only grows (it saturates at `u32::MAX`). Compare two readings with
/// `wrapping_sub` to count the fallbacks between them.
pub(crate) fn fallback_count() -> u32 {
    FALLBACKS.get()
}

/// Records a broken invariant, then panics in debug builds.
#[track_caller]
fn broken(found: fmt::Arguments<'_>) {
    FALLBACKS.set(FALLBACKS.get().saturating_add(1));
    #[cfg(test)]
    if PANIC_OFF.get() {
        return;
    }
    if cfg!(debug_assertions) {
        panic!("invariant broken: expected a value, found {found}");
    }
}

/// Turns off the debug-build panic of [`Invariant::or_invariant`] on the current thread
/// until dropped, so a test can check the release behaviour in a debug build.
#[cfg(test)]
pub(crate) struct NoPanic(bool);

#[cfg(test)]
impl NoPanic {
    /// Switches the panic off and remembers the previous setting.
    pub(crate) fn new() -> NoPanic {
        NoPanic(PANIC_OFF.replace(true))
    }
}

#[cfg(test)]
impl Drop for NoPanic {
    fn drop(&mut self) {
        PANIC_OFF.set(self.0);
    }
}

/// The unwrap for an `Option` or `Result` that an invariant says holds a value.
///
/// Where the code can prove a conversion succeeds (a rounded value fits its mantissa, a
/// text the code formatted itself parses), `.or_invariant(fallback)` replaces
/// `.unwrap_or(fallback)`. Release builds count the fallback (see [`fallback_count`]) and
/// return it, so the calculator never panics. Debug builds and tests fail instead, so
/// that a broken invariant shows up as a failing test and not as a plausible wrong number.
///
/// Use plain `unwrap_or` for a default that a user action or a saved state can reach.
pub(crate) trait Invariant<T> {
    /// Returns the value, or `fallback` if there is none.
    ///
    /// A fallback is counted before it is returned.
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
                broken(format_args!("None"));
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
                broken(format_args!("{error:?}"));
                fallback
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Invariant, NoPanic, fallback_count};

    #[test]
    fn value_is_returned() {
        let before = fallback_count();
        assert_eq!(Some(3).or_invariant(7), 3);
        assert_eq!(Ok::<_, ()>(3).or_invariant(7), 3);
        assert_eq!(fallback_count(), before);
    }

    #[test]
    fn fallback_is_returned_and_counted_when_the_panic_is_off() {
        let _guard = NoPanic::new();
        let before = fallback_count();
        assert_eq!(None::<i32>.or_invariant(7), 7);
        assert_eq!(fallback_count(), before + 1);
        assert_eq!(Err::<i32, &str>("bad").or_invariant(8), 8);
        assert_eq!(fallback_count(), before + 2);
    }

    #[test]
    fn the_panic_switch_is_restored() {
        {
            let _outer = NoPanic::new();
            drop(NoPanic::new());
            assert_eq!(None::<i32>.or_invariant(1), 1);
        }
        if cfg!(debug_assertions) {
            assert!(std::panic::catch_unwind(|| None::<i32>.or_invariant(1)).is_err());
        }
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
