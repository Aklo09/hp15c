# Open issues and findings

## Emulator

The first round of [hardware-checklist.md](hardware-checklist.md), run on an original HP-15C on 2026-12-09, found these differences. Each waits for its second-round check, which shows the rule to implement:
- Imaginary LASTx after `f I` with Complex mode already on: the calculator showed 3 after `1 ENTER 2 f I`, `3 ENTER 4 f I`; the emulator leaves 0 (check 3b).
- RCL Σ+ in Complex mode: the readings fit neither the emulator nor an obvious rule (check 4b).
- CLEAR PREFIX ends digit entry on the calculator; whether the number is then lifted by the next digit is open (check 9b).
- `STO g (i)` with a number in I stores without an error; where it stores, and what `RCL g (i)` does, are open (check 25b).
- The zero-pivot replacement: the matrix of 2s gives the determinant 2E−10 on the calculator and 4E−10 here (check 26b).
- An error inside SOLVE's function does not abandon the SOLVE: R/S goes on with it (check 28b).
- The order of SOLVE's first two calls: from equal estimates the calculator calls 5.000001 before 5 (checks 29b and 29c).
- A key that does not fit after a prefix: `f SOLVE` then TAN, and `f ∫` then TAN, record TAN on the calculator and nothing here. The rule may hold for every prefix (check 31b).

Still to check against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- Program lines with a decimal digit while the separators are swapped: `LBL .2` shows `001-42.21.,2` here (check 6b).
- Digit entry: whether digits typed after an ignored EEX join the number (check 8b), and what EEX shows with leading zeros after the point (`.0000012345 EEX` shows `0.000001 00` here).
- MEM with a one-digit `dd`: whether it takes the first or the second digit cell (check 11b).
- Whether GTO CHS nnn from the keyboard clears pending returns, as it does here (check 23b), and whether program edits do.
- RCL Σ+ with a matrix descriptor in R3 or R5 (Error 11 here), and whether it leaves LASTx alone.
- Matrices: the USER form of STO/RCL (i) with a number in I (no increment, no skip); pivot ties; Error 11 for 0×0 arguments; 0 ÷ matrix (a zero matrix here); A ÷ A; Error 0 for a 0 stored on the diagonal of an LU form. Compare a few determinants and inverses of ill-conditioned matrices digit by digit: the emulator sums exactly, which may be more precise than the calculator.
- SOLVE: SST through a SOLVE; which x is left after Error 8 when several samples tie.
- ∫: the stopping floor for integrals far from 1 to 10 (checked at 1.7E5); what happens after very many samples.
- SOLVE on the sunrise polynomial (AFH pp. 15–16) from 1000 and 1100: the Handbook shows Error 8 at x = 278.4497 with Z = 7.8948. Here a secant step crosses the hill and the search ends at the root 7.5137 instead.
- The annuity program (AFH pp. 26–27) with i = 0: p. 27 says Error 0 (Error 4 for PMT), but by the listing, lines 095–096 jump to the missing label 0 first, which is Error 4 for every variable. Here it is Error 4.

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
