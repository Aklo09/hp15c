# Open issues and findings

## Emulator

Check these against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- Rounding past E99 in SCI and ENG: whether the display and RND behave as in FIX 4.
- tan at the poles other than ±90°: ±270° and ±100 grad.
- →H.MS for negative x, x below 1 and very large x.
- Imaginary LASTx after `f I` when complex mode was already on.
- Digit entry: what EEX shows with two or more digits before the decimal point (`123.4567891 EEX`, `12345678 EEX`) and with leading zeros after it (`.00000001 EEX`).
- Digit entry: whether f CLEAR PREFIX ends it.
- Whether the HYP prefix lights an annunciator.
- ISG and DSE on a negative control number with a zero integer part, such as −0.00501.
- Whether x̄, s, L.R. and ŷ,r give Error 3 when R7 is not allocated (`dd` below 7).
- Whether registers added by DIM (i) hold zero.
- Whether BST wraps from line 000 to the last line.
- The spacing of the MEM display (`19 46 0-0`).
- What a key pressed during a running program does besides stopping it.
- Where R/S in a program leaves the current line, and whether GSB I with a negative I goes to a line.
- Whether `f A` in P/R mode records GSB A, and whether the return stack survives GTO CHS nnn and program edits.
- Whether GTO from the keyboard clears pending returns. Here it keeps them, so R/S after a keyboard GTO can still return to an earlier caller.
- Matrices: Error 1 when a descriptor is stored into an element; Error 11 for `STO g (i)` and `RCL g (i)` with a number in I; the USER form of STO/RCL (i) with a number in I (no increment, no skip); whether storing one element keeps the LU flag; the spacing of the descriptor display and the `d` for matrix D.
- Matrix operations: the zero-pivot replacement (10⁻¹⁰ × the column's largest |element|), pivot ties, Error 11 for 0×0 arguments, number ÷ matrix (X unchanged, 0 ÷ matrix a zero matrix), A ÷ A, and Error 0 for a 0 stored on the diagonal of an LU form. Compare a few determinants and inverses of ill-conditioned matrices digit by digit: the emulator sums exactly, which may be more precise than the calculator.
- SOLVE: whether `SOLVE I` exists; whether an error inside the function abandons the SOLVE; the direction of the second single estimate (away from zero here); LASTx after SOLVE; SST through a SOLVE; the line a keyboard SOLVE ends at (000 here); which x is left after Error 8 when several samples tie.
- ∫: whether `∫ I` exists; LASTx during and after ∫; equal limits and b < a; the uncertainty and stopping rule for integrals outside 1 to 10; what happens after very many samples.
- SOLVE and ∫ in Complex mode: whether each call of the function sets the imaginary stack to zero. Here it is left alone, so the contour integral program of the Advanced Functions Handbook (pp. 73–76) gives Re I = −0.0540 instead of −0.324; it works only with `0 I` added at the start of its function. AFH p. 63 says both "sample the function on the real axis".
- SOLVE on the sunrise polynomial (AFH pp. 15–16) from 1000 and 1100: the Handbook shows Error 8 at x = 278.4497 with Z = 7.8948. Here a secant step crosses the hill and the search ends at the root 7.5137 instead.
- The annuity program (AFH pp. 26–27) with i = 0: p. 27 says Error 0 (Error 4 for PMT), but by the listing, lines 095–096 jump to the missing label 0 first, which is Error 4 for every variable. Here it is Error 4.
- Matrix keycodes not shown in any Handbook listing: RCL RESULT (`45 26`), `STO g (i)` (`44,43,24`), `RCL g (i)` (`45,43,24`), DIM I (`42,23,25`) and RCL DIM I (`45,23,25`).

Known defects, each with an ignored test:
- ∫ can stop with an error larger than the uncertainty it reports when the display shows few digits. With n = 11, the integrand of label C of the nonlinear-equations program (AFH pp. 102–107) from 3.25 to 20.5 gives 45.60054 ± 7.1E−4 in SCI 4, against an exact 45.60243, so the program's Newton steps miss the Handbook's table (`newton_system_matches_the_handbook_table_p107`). The second piece of AFH p. 46 gives 3.398E−4 ± 2.4E−5 in SCI 0 against a true 4.994E−4 (`subdividing_second_piece_pp46`). The contour integral, with `0 I` added so that the imaginary-stack question below does not interfere, stops at Im I = 0.375 ± 1.3E−3 in SCI 2 against an exact 0.38205; its ignored test (`contour_integral_along_a_line_pp73_76`) fails first on the imaginary stack. All 16 runs measured on the real calculator (`docs/measurements.md`) lie between 1 and 10 and ended accurately, so these integrals are the ones to measure next.
- `RCL Σ+` (Owner's Handbook p. 50: Σx into X and Σy into Y) is not implemented; `RCL` then `Σ+` cancels the prefix (`rcl_sigma_plus_p46`).

Known limits:
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- SOLVE is slow on two kinds of minimum, though it ends correctly: a cusp at 0 such as |x|^0.1 + 1E−9 takes about 345 evaluations before Error 8, and x² from 1, 2 takes about 100 before x² underflows to a root, because the square-root parabola that speeds up x⁴ suits x² badly.
- The comment on the `factorial_next_to_a_pole` test in `math/prob.rs` explains the value through z = x + 1. The maths is right, but the code now works from x. Reword it when you next touch that test.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
