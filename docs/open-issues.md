# Open issues and findings

## Emulator

The first two rounds of checks in [measurements.md](measurements.md) (2026-12-09) and the third round in [checks-round3.md](checks-round3.md) (checks 35–68, 2026-12-12), all run on an original HP-15C, are reflected in the code and in [decisions.md](decisions.md).

[checks-round4.md](checks-round4.md) (checks 69–81) has a keystroke check for each item below except the annuity program.

Inferred from the measured rules, not measured themselves (the rule and its check are in [decisions.md](decisions.md)):
- EEX with a zero mantissa other than `0` and `0.0`, such as `.` or `00`, and with a typed minus sign.
- Which writes to a matrix element clear its LU form: `STO g` was measured; STO, STO arithmetic, x⇄, ISG and DSE on an element are assumed to do the same.
- Program lines with RCL, GTO or GSB and a `.n` register: laid out like the measured `STO .3` (`001-  44 .3`).
- A key that does not fit after the `f` inside an instruction other than GTO: handled as if pressed after `f`, as measured for GTO.
- 0×0 matrices in the operations checks 56 and 68 did not try (MATRIX 2, 3, 5, 6, Py,x, Cy,x and the others): treated as empty matrices.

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
