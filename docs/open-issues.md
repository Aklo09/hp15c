# Open issues and findings

## Emulator

Check these against a real HP-15C or the Owner's Handbook:
- RAN# generator constants and the STO RAN# seed rule.
- SCI 7–9 display: hidden digits cut or rounded.
- Overflow shown in FIX 4 (`9.9999 99`).
- tan at 90°: overflow, or something else.
- →H.MS showing 60 seconds.
- Digit entry: whether EEX after more than 7 typed digits shows them all.
- Digit entry: whether f CLEAR PREFIX ends it.
- Whether the HYP prefix lights an annunciator.

Known limits:
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- The comment on the `factorial_next_to_a_pole` test in `math/prob.rs` explains the value through z = x + 1. The maths is right, but the code now works from x. Reword it when you next touch that test.

## Subagent workflow

Both are filed on `Aklo09/claude-subagent-crew`:
- **[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1):** the agents' `git commit` / `git push` hooks block Bash commands containing shell variables, brace expansion or `( … )` subshells, with a misleading "must not push" message. Until it is fixed, every brief tells the agent to avoid those constructs.
- **[#2](https://github.com/Aklo09/claude-subagent-crew/issues/2):** `code-reviewer` cannot build and run probe programs, so it reviews behavior only by reading code. The lead runs probes itself:
  - **Probe location:** a scratch crate in the session scratchpad with `hp15c-core` as a `path` dependency.
  - **Read-only gap:** the reviewer once wrote into the lead's probe folder. Its read-only rule covers only the repository.
