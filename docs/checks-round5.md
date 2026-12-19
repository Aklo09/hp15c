# Checks, round 5: SOLVE

Keystroke checks for an original HP-15C, for Milestone 9 step 5: they confirm on the calculator a few SOLVE runs that the original firmware gave in a simulator and that the emulator now reproduces. Checks 101 to 105 each exercise a rule found in step 4b ([plan.md](plan.md)). Check 100 is a single eˣ, where the emulator and the simulator differ in the last digit. Round 4 is in [checks-round4.md](checks-round4.md); the numbers here continue from check 99.

Start every check with a Continuous Memory reset, as [measurements.md](measurements.md) describes under "How to run a check": turn the calculator off, hold ON, hold −, release ON, release −, then press ← to clear `Pr Error`. The reset also clears the programs of earlier checks, so the labels used here are free.

Keys are written as printed on the calculator. A gold or blue function is its prefix and then its name: `f LBL` is the gold LBL above SST, `g RTN` the blue RTN below GSB, `f SOLVE` the gold SOLVE above ÷. "In P/R mode" means: press `g P/R` (the display shows `000-`), key in the lines, then press `g P/R` again to leave P/R mode.

Every check sets `f FIX 9`, so the display shows all 10 digits of the numbers it asks for. The digit separators (`1,000.000000`) are part of the display.

Checks 102 to 105 count the calls of the function: its first line is `f ISG 5`, and R5 starts at 0.999, so the integer part of R5 at the end is the number of calls. The ISG never skips and does not touch the stack, so the search is the same as without it. A long SOLVE takes a while: check 103 runs the function 55 times.

To read the stack at the end: write down the display (X), press `R↓` and write down the display (Y), press `R↓` again (Z) and again (T).

Each check has three parts:
- **Emulator:** what the emulator shows. For checks 101 to 105 this is also what the firmware gave in the simulator.
- **Measured:** fill in your readings.
- **Outcome:** filled in after the run.

#### 100. eˣ next to a rounding tie
1. `f FIX 9`.
2. `3.908422867`, then `eˣ`. Write down the display.
- **Question:** the exact value is 49.82031671501…, so correct rounding gives 49.82031672. The firmware in the simulator gives 49.82031671. One random SOLVE run of the step-4b comparison took another path because of this digit.
- **Emulator:** `49.82031672`. Simulator: `49.82031671`.
- **Measured:** `49.82031671`
- **Outcome:** differs, as expected: the calculator agrees with the simulator. The emulator keeps the correctly rounded digit; this is a known limit in [open-issues.md](open-issues.md).

#### 101. A halt at every call, with f overflowing
1. In P/R mode: `f LBL 4`, `R/S`, `.2`, `×`, `eˣ`, `.057`, `+`, `g x²`, `g RTN`. The function is (e^(0.2x) + 0.057)², and `R/S` halts it at each call with x in the display.
2. `f FIX 9`.
3. `700`, `ENTER`, `296`, `f SOLVE 4`. The program halts. Write down the display, then press `R/S`. Repeat until the display shows an error, and write that down.
4. Press `←` to clear the error, then read the stack (X, Y, Z, T).
- **Question:** f overflows at 700 and at 296, so the display may blink (flag 9); that does not matter. The search gives up after 4 calls because the vertex of the parabola through its three points rounds to the newest point. The earlier search went on for 10 calls.
- **Emulator:** halts at `700.0000000`, `296.0000000`, `-108.0000000`, `-108.0000001`; then `Error  8`. Stack: X `-108.0000000`, Y `-108.0000001`, Z `0.003249000`, T `-108.0000001`.
- **Measured:** `700.0000000`, `296.0000000` (blinking), `-108.0000000` (blinking), `-108.0000001` (blinking); then `Error  8`. Stack: X `-108.0000000` (blinking), Y `-108.0000001` (blinking), Z `0.003249000` (blinking), T `-108.0000001` (blinking).
- **Outcome:** matches. The display blinks from the second halt on, because f overflowed at 700.

#### 102. The Owner's Handbook discontinuity (pp. 227–229)
1. In P/R mode: `f LBL 4`, `f ISG 5`, `1`, `0`, `g x≤y`, `GTO 9`, `g CLx`, `3`, `×`, `4`, `5`, `−`, `×`, `×`, `3`, `5`, `0`, `+`, `g RTN`, `f LBL 9`, `EEX`, `3`, `g RTN`. The function is 3x³ − 45x² + 350, except for x ≥ 10, where it is 1000. `g x≤y` is the blue function of the ÷ key.
2. `f FIX 9`, then `.999`, `STO 5`.
3. `7`, `ENTER`, `14`, `f SOLVE 4`. Write down the display when it stops.
4. Read the stack (X, Y, Z, T).
5. `RCL 5`. Write down the display.
- **Question:** the search ends at the jump, between 10 and 9.999999999. Its last step moves one unit below 10, which is 9.999999999 and not 9.99999999. The Handbook gives the root as `10.0000`, with 1000 in Z.
- **Emulator:** `10.00000000`. Stack: X `10.00000000`, Y `9.999999999`, Z `1,000.000000`, T `10.00000000`. R5: `37.99900000` (37 calls).
- **Measured:** `10.00000000`, Stack: X `10.00000000`, Y `9.999999999`, Z `1,000.000000`, T `10.00000000`. R5: `37.99900000`
- **Outcome:** matches.

#### 103. x³ − 380: a tie next to the root
1. In P/R mode: `f LBL 4`, `f ISG 5`, `ENTER`, `ENTER`, `×`, `×`, `3`, `8`, `0`, `−`, `g RTN`.
2. `f FIX 9`, then `.999`, `STO 5`.
3. `.0175`, `CHS`, `ENTER`, `2870.85`, `f SOLVE 4`. Write down the display when it stops (it takes a while).
4. Read the stack (X, Y, Z, T).
5. `RCL 5`. Write down the display.
- **Question:** at call 54 the search reaches 7.243156444, one unit from 7.243156443, where f has the other sign and the same |f|. It does not stop there: it evaluates 7.243156443 again and stops after that call. The earlier search stopped after call 54, with X `7.243156444`, Y `7.243156443` and T `7.243156444`.
- **Emulator:** `7.243156443`. Stack: X `7.243156443`, Y `7.243156444`, Z `-0.000000100`, T `7.243156443`. R5: `55.99900000` (55 calls).
- **Measured:** `7.243156443`. Stack: X `7.243156443`, Y `7.243156444`, Z `-0.000000100`, T `7.243156443`. R5: `55.99900000`
- **Outcome:** matches.

#### 104. 0.6x⁴ − 92.1: the step lands on the neighbour
1. In P/R mode: `f LBL 4`, `f ISG 5`, `g x²`, `g x²`, `.6`, `×`, `9`, `2`, `.1`, `−`, `g RTN`.
2. `f FIX 9`, then `.999`, `STO 5`.
3. `.0089`, `ENTER`, `1660`, `CHS`, `f SOLVE 4`. Write down the display when it stops.
4. Read the stack (X, Y, Z, T).
5. `RCL 5`. Write down the display.
- **Question:** as in check 103, but |f| at the new point is twice |f| at its neighbour, not equal. The earlier search stopped one call early, with X `-3.519873818`, Y `-3.519873819` and T `-3.519873819`, after 57 calls.
- **Emulator:** `-3.519873818`. Stack: X `-3.519873818`, Y `-3.519873819`, Z `-0.000000060`, T `-3.519873818`. R5: `58.99900000` (58 calls).
- **Measured:** `-3.519873818`. Stack: X `-3.519873818`, Y `-3.519873819`, Z `-0.000000060`, T `-3.519873818`. R5: `58.99900000`
- **Outcome:** matches.

#### 105. 1/(x − 0.0908): next to a pole
1. In P/R mode: `f LBL 4`, `f ISG 5`, `.0908`, `−`, `1/x`, `g RTN`.
2. `f FIX 9`, then `.999`, `STO 5`.
3. `5300`, `ENTER`, `.0096`, `f SOLVE 4`. Write down the display when it stops.
4. Press `←` to clear the error, then read the stack (X, Y, Z, T).
5. `RCL 5`. Write down the display.
- **Question:** SOLVE takes the pole for a root and ends by evaluating the function at x = 0.0908 itself, where 1/x fails. At call 58 f changes sign one unit from a point the search keeps. The earlier search then swapped its two points and failed at 0.0908 on call 59. The firmware keeps them as they are, evaluates 0.09080000001 first, and fails on call 60. The count includes the call that fails.
- **Emulator:** `Error  0`. Stack: X `0.000000000`, Y `0.090800000`, Z `0.090800000`, T `0.090800000`. R5: `60.99900000` (60 calls, the last one failing). The earlier search: R5 `59.99900000`.
- **Measured:** `Error  0`. Stack: X `0.000000000`, Y `0.090800000`, Z `0.090800000`, T `0.090800000`. R5: `60.99900000`
- **Outcome:** matches.
