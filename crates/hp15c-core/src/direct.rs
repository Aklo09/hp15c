//! The instructions that one key completes, and the key that types each.

use crate::keys::Key;
use crate::op::{AngleMode, DyadicFn, MonadicFn, Op, StatFn, Test};
use crate::parser::Prefix;

/// Writes the table of one-key instructions once and generates both lookups from it.
///
/// Each row is a prefix (`None`, `F` or `G`), a key and the [`Op`] that the key completes
/// after that prefix. The macro generates [`direct_op`], from prefix and key to the
/// instruction, and [`direct_keys`], from the instruction back to prefix and key.
///
/// A row belongs in the table when one key, after an optional `f` or `g`, completes the
/// instruction and nothing else decides which instruction it is. These do not belong:
/// - a key that starts an instruction and waits for more keys (`STO`, `GTO`, `f FIX`,
///   `g SF`);
/// - the unshifted digit keys, and the arithmetic keys, which
///   [`ArithOp`](crate::op::ArithOp) keeps in a table of its own because `STO +` also
///   uses them;
/// - the keys that read as a letter or as a function by USER mode (`f A` to `f E`, and
///   the unshifted `√x`, `eˣ`, `10ˣ`, `yˣ`, `1/x`);
/// - an instruction that several key sequences type, or that more than one key types.
///
/// The invocation has two groups. `ops` holds rows with any [`Op`] written in
/// parentheses. `monadic` holds the rows of [`Op::Monadic`] by the bare [`MonadicFn`] name,
/// so that the macro can also list those names. It generates the table, and the pattern
/// macros `direct_op_pattern!` and `direct_monadic_pattern!` for exhaustive `match`es.
///
/// A prefix and key pair, and an op, may each appear in one row at most.
macro_rules! direct_ops {
    (
        ops { $( $prefix:ident $key:ident => ( $($op:tt)+ ), )* }
        monadic { $( $mprefix:ident $mkey:ident => $f:ident, )* }
    ) => {
        /// Every one-key instruction with the prefix and key that type it.
        const DIRECT: &[(Prefix, Key, Op)] = &[
            $( (Prefix::$prefix, Key::$key, $($op)+), )*
            $( (Prefix::$mprefix, Key::$mkey, Op::Monadic(MonadicFn::$f)), )*
        ];

        /// Expands to a pattern that matches every [`Op`] in the table.
        ///
        /// A `match` on an `Op` that uses it as an arm stays exhaustive: the compiler
        /// reports any variant that is in neither the table nor another arm.
        macro_rules! direct_op_pattern {
            () => { $( $($op)+ )|* | $( Op::Monadic(MonadicFn::$f) )|* };
        }
        pub(crate) use direct_op_pattern;

        /// Expands to a pattern that matches every [`MonadicFn`] in the table.
        ///
        /// It does for a `match` on a `MonadicFn` what `direct_op_pattern!` does for an
        /// `Op`.
        macro_rules! direct_monadic_pattern {
            () => { $( MonadicFn::$f )|* };
        }
        pub(crate) use direct_monadic_pattern;
    };
}

direct_ops! {
    ops {
    None Dot => (Op::DecimalPoint),
    None Eex => (Op::Eex),
    None Chs => (Op::Chs),
    None Enter => (Op::Enter),
    None SigmaPlus => (Op::Stat(StatFn::Add)),
    None SwapXY => (Op::SwapXY),
    None RollDown => (Op::RollDown),
    None Backspace => (Op::Backspace),
    None RunStop => (Op::RunStop),
    None Sst => (Op::SingleStep),
    F Tan => (Op::MakeComplex),
    F Cos => (Op::ShowImaginary),
    F Subtract => (Op::SwapReIm),
    F Backspace => (Op::ClearPrefix),
    F SwapXY => (Op::ClearReg),
    F D1 => (Op::ToRect),
    F Add => (Op::Dyadic(DyadicFn::Permutations)),
    F Enter => (Op::Random),
    F Gsb => (Op::Stat(StatFn::Clear)),
    F SigmaPlus => (Op::Stat(StatFn::LinearRegression)),
    F Dot => (Op::Stat(StatFn::Estimate)),
    F RunStop => (Op::Pause),
    F RollDown => (Op::ClearProgram),
    F Rcl => (Op::UserMode),
    G Yx => (Op::Percent),
    G Reciprocal => (Op::DeltaPercent),
    G Eex => (Op::Pi),
    G D0 => (Op::Stat(StatFn::Mean)),
    G Dot => (Op::Stat(StatFn::StdDev)),
    G SigmaPlus => (Op::Stat(StatFn::Remove)),
    G D1 => (Op::ToPolar),
    G Add => (Op::Dyadic(DyadicFn::Combinations)),
    G D7 => (Op::SetAngle(AngleMode::Deg)),
    G D8 => (Op::SetAngle(AngleMode::Rad)),
    G D9 => (Op::SetAngle(AngleMode::Grad)),
    G RollDown => (Op::RollUp),
    G Backspace => (Op::ClearX),
    G Enter => (Op::LastX),
    G Gsb => (Op::Rtn),
    G Divide => (Op::Test(Test::XLeY)),
    G Multiply => (Op::Test(Test::XEqZero)),
    G RunStop => (Op::ProgramMode),
    G Sst => (Op::BackStep),
    G Rcl => (Op::MemoryStatus),
    }
    monadic {
    None Sin => Sin,
    None Cos => Cos,
    None Tan => Tan,
    F D0 => Factorial,
    F D2 => ToHms,
    F D3 => ToRad,
    F Sto => Frac,
    G Sqrt => Square,
    G Ex => Ln,
    G TenX => Log10,
    G Chs => Abs,
    G Sto => Int,
    G SwapXY => Round,
    G Sin => Asin,
    G Cos => Acos,
    G Tan => Atan,
    G D2 => ToHours,
    G D3 => ToDeg,
    }
}

/// Returns the instruction that `key` completes after `prefix`, or `None` if the table
/// has no such row.
///
/// The `F` and `G` prefixes and the unshifted `None` are separate: `Sin` gives
/// [`MonadicFn::Sin`] unshifted and [`MonadicFn::Asin`] after `g`.
pub(crate) fn direct_op(prefix: Prefix, key: Key) -> Option<Op> {
    DIRECT
        .iter()
        .find_map(|&(p, k, op)| (p == prefix && k == key).then_some(op))
}

/// Returns the prefix and key that type `op`, or `None` if `op` is not a one-key
/// instruction of the table.
///
/// This is the inverse of [`direct_op`].
pub(crate) fn direct_keys(op: Op) -> Option<(Prefix, Key)> {
    DIRECT
        .iter()
        .find_map(|&(p, k, o)| (o == op).then_some((p, k)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name of a row's op differs from the label of its key here, on purpose.
    ///
    /// Empty: every name equals its label. A row goes here only with the reason it differs.
    const NAME_EXCEPTIONS: &[(Prefix, Key)] = &[];

    #[test]
    fn both_lookups_agree_and_no_row_repeats() {
        for (i, &(prefix, key, op)) in DIRECT.iter().enumerate() {
            assert_eq!(direct_op(prefix, key), Some(op), "{prefix:?} {key:?}");
            assert_eq!(direct_keys(op), Some((prefix, key)), "{op:?}");
            for &(p, k, o) in &DIRECT[i + 1..] {
                assert!((p, k) != (prefix, key), "{prefix:?} {key:?} twice");
                assert!(o != op, "{op:?} twice");
            }
        }
    }

    #[test]
    fn each_name_is_the_label_of_its_key() {
        for &(prefix, key, op) in DIRECT {
            if NAME_EXCEPTIONS.contains(&(prefix, key)) {
                continue;
            }
            let labels = key.labels();
            let label = match prefix {
                Prefix::None => labels.primary.to_string(),
                Prefix::F => match (labels.bracket, labels.gold) {
                    (Some(bracket), Some(gold)) => format!("{bracket} {gold}"),
                    (None, Some(gold)) => gold.to_string(),
                    _ => String::new(),
                },
                Prefix::G => labels.blue.unwrap_or_default().to_string(),
            };
            assert_eq!(op.to_string(), label, "{prefix:?} {key:?}");
        }
    }
}
