# Open issues and findings

## Emulator

The first two rounds of checks in [measurements.md](measurements.md) (2026-12-09), the third round in [checks-round3.md](checks-round3.md) (checks 35–68, 2026-12-12) and the fourth in [checks-round4.md](checks-round4.md) (checks 69–99, 2026-12-13), all run on an original HP-15C, are reflected in the code and in [decisions.md](decisions.md), except where listed below.

Measured, and still different here:
- SOLVE follows its own search (Appendix D and Kahan's article), not HP's, so results that depend on the search path differ. From 1 and 2 on the constant function 1, an original HP-15C leaves Y = −124,999.0004 after Error 8, and the emulator 1,118,482.000 (check 73). On the sunrise polynomial (AFH pp. 15–16) from 1000 and 1100, the calculator gives Error 8 with X = 278.4497, Y = 276.7942 and Z = 7.8948, as the Handbook shows; the emulator finds the root 7.5137 (check 74).

Inferred from the measured rules, not measured themselves (the rule is in [decisions.md](decisions.md)):
- ← that leaves a negative mantissa of zeros drops the minus sign.
- Leading zeros count towards the seven digits that may precede the point for EEX, and take display cells after EEX.
- SST on an ∫ line runs the function's LBL line too, as measured for SOLVE.
- A 0 written to a diagonal element of an LU form, other than (2, 2), keeps the LU mark and leaves a zero pivot, so ÷ and 1/x give Error 0. Checks 76 and 90 measured only the descriptor.

Still to check against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- ∫: what happens after very many samples. The emulator stops after 65,535 samples (part 2 of check 75, not run: it takes hours).
- The annuity program (AFH pp. 26–27) with i = 0: p. 27 says Error 0 (Error 4 for PMT), but by the listing, lines 095–096 jump to the missing label 0 first, which is Error 4 for every variable. Here it is Error 4.

Known limits:
- A write to a diagonal element of an LU form: the calculator keeps its row exchanges in the sign nibbles of the diagonal elements (SwissMicros Voyager Series User Manual, Appendix B), in a coding not known here. The emulator drops that column's exchange, which matches checks 93, 95 and 98, but storing −0.5 back into B(3, 3) of an LU form flips the determinant on the calculator and not here (check 97).
- Ill-conditioned matrices can differ in the last digit: for the inverse of the 3×3 Hilbert matrix an original HP-15C gives B(1, 1) = `9000000062` and the emulator `9000000061`, while the determinant and B(2, 2) and B(3, 3) agree (check 62). The emulator sums products exactly; how the calculator rounds them is not known.
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- SOLVE is slow on two kinds of minimum, though it ends correctly: a cusp at 0 such as |x|^0.1 + 1E−9 takes about 345 evaluations before Error 8, and x² from 1, 2 takes about 100 before x² underflows to a root, because the square-root parabola that speeds up x⁴ suits x² badly.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
