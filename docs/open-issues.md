# Open issues and findings

## Emulator

The first two rounds of checks in [measurements.md](measurements.md) (2026-12-09), the third round in [checks-round3.md](checks-round3.md) (checks 35–68, 2026-12-12) and the fourth in [checks-round4.md](checks-round4.md) (checks 69–99, 2026-12-13), all run on an original HP-15C, are reflected in the code and in [decisions.md](decisions.md), except where listed below.

Measured, and still different here: nothing.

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
- SOLVE is the firmware's search (see "SOLVE" in [decisions.md](decisions.md)) and reproduces 166 logged runs digit for digit when it is given the firmware's f values, but two limits rest on little data (*unverified*): the flat-jump limit 0.01 (logged 0.0086 flat, 0.0101 not) and the treatment of a ratio between −0.001 and 0 (one logged call). The firmware has no call limit that was found, and the emulator stops a search after 100,000 calls with no root as a guard of its own. A SOLVE of a function with TAN near π/2, COS or SIN can still differ through the emulator's own trig functions (see above), not through the search.
- SOLVE still differs from the firmware in rare cases the logged runs do not cover. A review on 2026-12-17 ran 480 random functions on both, and 8 took another path; the model of the search gets them wrong too, so the rules are not found yet:
  - near a root, the search stops one call early or reports the pair the other way round when |f| of the new point equals |f| of the older one (x³ − 380 from −0.0175 and 2870.85: the firmware calls 7.243156443 again and stops with X 7.243156443, Y 7.243156444; also −7.812x⁴ − 0.7903 from −8730 and 0.006, and two more);
  - next to a pole: 1/(x − 0.0908) from 5300 and 0.0096 steps to 0.09080000001 on the firmware, to the pole 0.0908 here;
  - when f overflows before a sign change: (e^(0.2x) − 0.057)² from 700 and 296 ends after 4 calls on the firmware (X −108, Y −108.0000001), after 10 here;
  - one case not traced: 1/(x² + 1) − 0.92 from 35.5501 and −0.85, from call 17.

## Subagent workflow

[#1](https://github.com/Aklo09/claude-subagent-crew/issues/1) (hooks blocking harmless Bash commands) and [#2](https://github.com/Aklo09/claude-subagent-crew/issues/2) (`code-reviewer` could not run probes) are fixed in this repository's `.claude/` files.

Known limits of the commit/push hook, `.claude/hooks/block-commit-push.sh`:
- It blocks any command whose text contains a `git commit` or `git push` call, even inside a string, such as `grep -rn "git push" docs`.
- It misses a call it cannot see in the text, such as `g=git; $g push`.
- If the script cannot run, for example because it was moved, the command is allowed.
