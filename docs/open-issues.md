# Open issues and findings

## Emulator

The first two rounds of checks in [measurements.md](measurements.md) (2026-12-09), the third round in [checks-round3.md](checks-round3.md) (checks 35–68, 2026-12-12), the fourth in [checks-round4.md](checks-round4.md) (checks 69–99, 2026-12-13) and the fifth in [checks-round5.md](checks-round5.md) (checks 100–105, 2026-12-19), all run on an original HP-15C, are reflected in the code and in [decisions.md](decisions.md), except where listed below.

Measured, and still different here: the last digit of e^3.908422867 (check 100; see SOLVE under "Known limits").

Inferred from the measured rules, not measured themselves (the rule is in [decisions.md](decisions.md)):
- ← that leaves a negative mantissa of zeros drops the minus sign.
- Leading zeros count towards the seven digits that may precede the point for EEX, and take display cells after EEX.
- SST on an ∫ line runs the function's LBL line too, as measured for SOLVE.

Still to check against a real HP-15C or the Owner's Handbook (see [reference.md](reference.md)):
- ∫: the iteration limit. The emulator stops after 65,535 samples (16 iterations, `MAX_ITERATIONS`); the firmware in a simulator ran on to 131,071 and 262,143 samples, so its limit is above that, and was not found (part 2 of check 75 is not run on a real HP-15C: it takes hours).
- The annuity program (AFH pp. 26–27) with i = 0: p. 27 says Error 0 (Error 4 for PMT), but by the listing, lines 095–096 jump to the missing label 0 first, which is Error 4 for every variable. Here it is Error 4.

Known limits:
- ∫ follows the firmware's arithmetic (found with the ROM in a simulator, 2026-12-14; see "∫" in [decisions.md](decisions.md)) and matches it digit for digit in all 16 measured runs and about 98.5% of random integrals. The rest differ for three reasons, none with a rule yet: a node within 13 digits of a rounding tie (about 0.07% of nodes), a stop one iteration early or late when the convergence test is within a few percent of its limit, and the offsets of columns 2 and 3 for large function values. The fitted ½ unit of the test is only bracketed (¼ to ¾ fit alike). The trig functions of this emulator also differ from the firmware's in the last digits for some arguments (in RAD, cos 1000.5 is 9.710690144E−1 here and 9.710690151E−1 there, cos 1.570796327 is −2.051033808E−10 here and −2.05E−10 there, tan 1.570796326 is 1.258025227E9 here and 1.257861635E9 there, and cos 1.01E−5 in RAD is 9.999999999E−1 here and 1 there), and an integrand that uses them then gives a different integral.
- 1/x of an LU form with a 0 on its diagonal gives Error 0. When the result matrix is the operand itself, the original firmware (run in a microcode simulator, 2026-12-13) leaves it partly changed; here it is unchanged.
- The inverse (1/x, number ÷ matrix or matrix ÷ matrix) of a 1×1 matrix holding 0 gives Error 0 in the original firmware (run in a simulator, 2026-12-14); here the zero pivot becomes 1E−99 and the result clamps to 9.999999999E99. MATRIX 9 of that matrix gives `0.0000` there and `1.0000 -99` here. Larger singular matrices agree.
- RAD trig for |x| ≥ 10⁸ uses plain `f64`, so the last digits can be wrong there. Documented in `math/sci.rs` (`sin_cos`).
- SOLVE is the firmware's search (see "SOLVE" in [decisions.md](decisions.md)) and reproduces 179 logged runs digit for digit when it is given the firmware's f values (its model in the simulator also matches 1,440 runs of random functions), but two limits rest on little data (*unverified*): the flat-jump limit 0.01 (logged 0.0086 flat, 0.0101 not) and the treatment of a ratio between −0.001 and 0 (one logged call). The firmware has no call limit that was found, and the emulator stops a search after 100,000 calls with no root as a guard of its own. A SOLVE of a function with TAN near π/2, COS or SIN can still differ through the emulator's own trig functions (see above), not through the search. So can one with eˣ whose exact result lies just past a rounding tie: e^3.908422867 = 49.82031671501… is 49.82031672 here (correctly rounded) and 49.82031671 in the firmware and on an original HP-15C (check 100), and in one of 1,440 random SOLVE runs compared with the firmware (e^x − 49.83 from −52.81 and 400) that sends the search on another path from call 30, to the same root and stack.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
