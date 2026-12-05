# Open issues and findings

## Emulator

Check these against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- RAN# generator constants and the STO RAN# seed rule.
- SCI 7–9 display: hidden digits cut or rounded.
- Overflow shown in FIX 4 (`9.9999 99`).
- tan at 90°: overflow, or something else.
- →H.MS showing 60 seconds.
- Digit entry: whether EEX after more than 7 typed digits shows them all.
- Digit entry: whether f CLEAR PREFIX ends it.
- Whether the HYP prefix lights an annunciator.
- Stack lift after CLEAR REG and CLEAR Σ: Appendix B (p. 211) lists both as neutral, but the code makes both enable lift (see decisions.md).
- Stack lift after STO: decisions.md makes it neutral, but the Owner's Handbook says STO enables lift (p. 43) and leaves it out of the neutral list (p. 211).

Known limits:
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- The comment on the `factorial_next_to_a_pole` test in `math/prob.rs` explains the value through z = x + 1. The maths is right, but the code now works from x. Reword it when you next touch that test.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
