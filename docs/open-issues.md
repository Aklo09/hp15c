# Open issues and findings

## Emulator

The first two rounds of checks in [measurements.md](measurements.md) (2026-12-09) and the third round in [checks-round3.md](checks-round3.md) (checks 35–64, 2026-12-12), all run on an original HP-15C, are reflected in the code and in [decisions.md](decisions.md), except for these differences, each with a follow-up check in [checks-round3.md](checks-round3.md):
- Program lines with a `.n` register (check 40): in two fields the point sits on the blank cell after the first field (`001-  44 .3`), not as `001- 44  .3`; in three fields `STO + .3` showed no point (`002-44,40, 3`) while `LBL .2` showed one. Check 66.
- A key after the `f` inside a pending instruction (check 41): `GTO f SIN` records nothing, where the emulator records SIN. Perhaps the `f` stays and `f SIN` starts DIM. Check 65.
- 0×0 matrices (check 56): `+` and `1/x` give a 0×0 result and MATRIX 9 gives 1, where the emulator gives Error 11. Check 68 tries the other operations.

Inferred from the measured rules, not measured themselves (the rule and its check are in [decisions.md](decisions.md)):
- EEX with a zero mantissa other than `0`, such as `0.0` (check 67), and the thousands separator while a number is keyed in (check 67).
- Which writes to a matrix element clear its LU form: `STO g` was measured; STO, STO arithmetic, x⇄, ISG and DSE on an element are assumed to do the same.

Still to check against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- SOLVE: SST through a SOLVE; which x is left after Error 8 when several samples tie.
- ∫: what happens after very many samples.
- SOLVE on the sunrise polynomial (AFH pp. 15–16) from 1000 and 1100: the Handbook shows Error 8 at x = 278.4497 with Z = 7.8948. Here a secant step crosses the hill and the search ends at the root 7.5137 instead.
- The annuity program (AFH pp. 26–27) with i = 0: p. 27 says Error 0 (Error 4 for PMT), but by the listing, lines 095–096 jump to the missing label 0 first, which is Error 4 for every variable. Here it is Error 4.

Known limits:
- Ill-conditioned matrices can differ in the last digit: for the inverse of the 3×3 Hilbert matrix an original HP-15C gives B(1, 1) = `9000000062` and the emulator `9000000061`, while the determinant and B(2, 2) and B(3, 3) agree (check 62). The emulator sums products exactly; how the calculator rounds them is not known.
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- SOLVE is slow on two kinds of minimum, though it ends correctly: a cusp at 0 such as |x|^0.1 + 1E−9 takes about 345 evaluations before Error 8, and x² from 1, 2 takes about 100 before x² underflows to a root, because the square-root parabola that speeds up x⁴ suits x² badly.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
