# Checks on a real HP-15C

Each check answers one open question from [open-issues.md](open-issues.md) or one *unverified* choice in [decisions.md](decisions.md). Run them one at a time, in any order, and report what you write down. Each answer goes into [measurements.md](measurements.md) as you report it, then into the code and the docs.

**Start every check with a Continuous Memory reset**, so the calculator is in the state the emulator starts in (FIX 4, degrees, registers R0 to R.9, no program): turn the calculator off, press and hold ON, press and hold −, release ON, then release −. The display shows `Pr Error`; press ← to clear it. The reset erases all programs and registers.

Keys are written as printed on the calculator. A shifted function is its prefix and then its name, for example `f LBL 1` (the gold LBL above SST, then 1) or `g RTN`. "In P/R mode" means: press `g P/R`, key in the lines, press `g P/R` again.

The "Emulator" line is what the emulator shows today. A different reading is what the check is for.

## Complex mode

### 1. ∫ of a function that does not halt
In P/R mode: `f LBL 1`, `f Re⇄Im`, `g RTN`.
Then: `5 ENTER 7 f I`, `ENTER ENTER ENTER`, `0 ENTER 1`, `f ∫ 1`.
Write down: the display.
Emulator: `0.0000`. A run on 2026-12-07 showed `0.5000`, with another label 1 in memory.

### 2. SOLVE: is the imaginary stack zero before each call?
In P/R mode: `f LBL 4`, `f Re⇄Im`, `R/S`, `1`, `+`, `g RTN`.
Then: `f FIX 9`, `5 ENTER 7 f I`, `ENTER ENTER ENTER`, `1 ENTER 2`, `f SOLVE 4`.
The program stops at each call. Write down the display at the first three stops, pressing `R/S` after each. Then press ON twice to end it.
Emulator: `0.000000000` at every stop.

### 3. Imaginary LASTx after `f I` with Complex mode already on
`1 ENTER 2 f I`, `3 ENTER 4 f I`, `g LSTx`.
Write down: the display, then the display while you hold `f (i)`.
Emulator: `0.0000` and `0.0000`.

### 4. RCL Σ+ in Complex mode
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `g SF 8`, `7 f Re⇄Im`, `RCL Σ+`.
Write down: the display, the display while you hold `f (i)`, then press `x⇄y` and write down both again.
Emulator: `6.0000` with `(i)` 0, then `4.0000` with `(i)` 0.

## Display and digit entry

### 5. The digit-separator example (Owner's Handbook p. 61)
`12345.67`, then turn off and do ON/.: hold ON, hold `.`, release ON, release `.`.
Write down: the display. Then do ON/. again and write down the display.
Emulator: `12.345,6700`, then `12,345.6700`. The Handbook prints the first as `12.345.6700`.

### 6. Digit separators outside numbers
With the separators swapped (ON/. once): in P/R mode key `f LBL A` and write down the line shown. Leave P/R mode, hold `g MEM` and write down the display. Then do ON/. again to swap back.
Emulator: `001-42,21,11` and `19 46 0-0`, unchanged by the swap.

### 7. Rounding past 9.999999999E99 in SCI and ENG
`f SCI 2`, `9.99996 EEX 99 ENTER`. Write down the display. Press `g RND` and write down the display.
Repeat with `f ENG 2` in place of `f SCI 2`.
Emulator: `9.999960 99` all four times; RND leaves X unchanged.

### 8. What EEX shows during entry
Three separate entries, each after ←:
- `123.4567891 EEX`
- `12345678 EEX`
- `.00000001 EEX`

Write down: the display after each EEX.
Emulator: `123.4567 00`, `12,345,678. 00`, `0.000000 00`.

### 9. Does `f CLEAR PREFIX` end digit entry?
`1 2 f CLEAR PREFIX 3`.
Write down: the display.
Emulator: `123.` (entry continues).

### 10. The HYP annunciator
Press `f HYP` and look at the annunciators at the bottom of the display.
Write down: which ones are lit.
Emulator: none.

### 11. The MEM display
Hold `g MEM`.
Write down: the display exactly, counting the spaces.
Emulator: `19 46 0-0`.

### 12. The matrix descriptor display
`2 ENTER 3 f DIM D`, `RCL MATRIX D`.
Write down: the display exactly, counting the spaces, and whether the letter looks like `d`.
Emulator: `d     2   3` (five spaces, then three).

## Functions

### 13. tan at the other poles
`270 TAN`, then `270 CHS TAN`, then `g GRD`, `100 TAN`, `100 CHS TAN`. Press ← between them.
Write down: each display, and whether it blinks.
Emulator: `9.999999 99`, blinking, all four times.

### 14. →H.MS for negative, small and large x
`1.5 CHS f →H.MS`, then `.5 f →H.MS`, then `1 EEX 15 f →H.MS`, with ← between them.
Write down: each display.
Emulator: `-1.3000`, `0.3000`, `1.0000 15`.

### 15. ISG on a negative counter with zero integer part
`.00501 CHS STO 0`, `f ISG 0`, `RCL 0`.
Write down: the display.
Emulator: `1.0050`.

### 16. Statistics with too few registers
`1 ENTER Σ+`, `5 f DIM (i)`. Then each of `g x̄`, `g s`, `f L.R.`, `f ŷ,r` and `RCL Σ+`, with ← after each.
Write down: each display.
Emulator: `Error 3` every time.

### 17. Registers added again by DIM (i)
`7 STO .9`, `10 f DIM (i)`, `19 f DIM (i)`, `RCL .9`.
Write down: the display.
Emulator: `0.0000`.

## Programming

### 18. BST from line 000
In P/R mode: `f LBL 1`, `g RTN`, `GTO CHS 000`, `g BST`.
Write down: the line shown after BST.
Emulator: `002-   43 32` (it wraps to the last line).

### 19. A key pressed while a program runs
In P/R mode: `f LBL 1`, `GTO 1`. Then `GSB 1`; while `running` flashes, press `5`.
Write down: the display, then press `ENTER` and write down the display again.
Emulator: `0.0000` both times (the 5 only stops the program).

### 20. The line R/S leaves
In P/R mode: `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. Then `GSB 1`; when it stops, press `g P/R`.
Write down: the line shown.
Emulator: `004-       2` (the line after R/S).

### 21. GSB I with a negative I
In P/R mode: `f LBL 1`, `1`, `g RTN`, `2`, `g RTN`. Then `4 CHS STO I`, `GSB I`.
Write down: the display.
Emulator: `2.0000` (it runs from line 004).

### 22. `f A` in P/R mode
In P/R mode, press `f A`.
Write down: the line shown.
Emulator: `001-   32 11` (it records GSB A).

### 23. Does GTO from the keyboard clear pending returns?
In P/R mode: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN`.
Then `f A`; it stops showing `1.0000`. Press `GTO 1`, `R/S`; it stops again. Press `R/S`.
Write down: the display at the end.
Emulator: `9.0000` (the return to label A is kept). `2.0000` would mean GTO cleared it.

## Matrices

### 24. A descriptor stored into an element
`2 ENTER 2 f DIM A`, `f MATRIX 1`, `RCL MATRIX B`, `STO A`.
Write down: the display.
Emulator: `Error 1`.

### 25. STO g (i) with a number in I
`2 ENTER 2 f DIM A`, `5 STO I`, `7 ENTER 1 ENTER 1 STO g (i)`.
Write down: the display.
Emulator: `Error 11`.

### 26. A singular matrix: zero pivot and the LU flag
`2 ENTER 2 f DIM A`, `2 STO MATRIX A`, `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`.
Write down: the display (the determinant), holding `f CLEAR PREFIX` for all ten digits.
Then `RCL MATRIX B` and write down the display. Then `1 STO 0 STO 1`, `5 STO B`, `RCL MATRIX B` and write down the display.
Emulator: `4.0000 -10` (mantissa `4000000000`), `b--   2   2`, `b--   2   2`.

### 27. A number divided by a matrix
`2 ENTER 2 f DIM A`, `0 STO MATRIX A`, `2 ENTER 1 ENTER 1 STO g A`, `4 ENTER 2 ENTER 2 STO g A`, `f RESULT B`, `8 RCL MATRIX A ÷`.
Write down: the display. Then `1 ENTER 1 RCL g B` and `2 ENTER 2 RCL g B`, writing down each.
Emulator: `b     2   2`, `4.0000`, `2.0000`.

## SOLVE

### 28. An error inside the function
In P/R mode: `f LBL 0`, `1/x`, `g RTN`. Then `0 ENTER 1 f SOLVE 0`.
Write down: the display. Then press `←`, `5`, `R/S` and write down the display.
Emulator: `Error 0`, then `0.2000` (the error abandoned the SOLVE).

### 29. The second of two equal estimates
In P/R mode: `f LBL 0`, `R/S`, `2`, `−`, `g RTN`. Then `f FIX 9`, `5 ENTER`, `f SOLVE 0`.
Write down: the display at the first two stops, pressing `R/S` after the first. Then press ON twice.
Emulator: `5.000000000`, then `5.000001000` (one unit in the 7th digit away from zero).

### 30. LASTx and the current line after SOLVE
In P/R mode: `f LBL 0`, `2`, `−`, `g RTN`. Then `0 ENTER 5 f SOLVE 0`.
Write down: the display, then press `g LSTx` and write it down, then press `g P/R` and write down the line.
Emulator: `2.0000`, `2.0000`, `000-`.

### 31. SOLVE I and ∫ I
In P/R mode, press `f SOLVE I`, then `f ∫ I`.
Write down: the line shown after each.
Emulator: `000-` both times (neither is accepted).

## ∫

### 32. LASTx, equal limits and reversed limits
In P/R mode: `f LBL 4`, `g RTN`. Then:
- `0 ENTER 1 f ∫ 4`, then `g LSTx`;
- `1 ENTER 1 f ∫ 4`, then `x⇄y`;
- `1 ENTER 0 f ∫ 4`.

Write down: each display.
Emulator: `0.5000` and `0.5000`; `0.0000` and `0.0000`; `-0.5000`.

### 33. The stopping rule for a large integral
In P/R mode: `f LBL 5`, `1`, `STO + 0`, `R↓`, `eˣ`, `EEX 5`, `×`, `g RTN`. Then `f SCI 9`, `0 STO 0`, `0 ENTER 1 f ∫ 5`.
Write down: the display, then `x⇄y` and the display, then `RCL 0` (the number of samples).
Emulator: `1.718281 05`, `1.000000 -04`, `6.300000 01` (63 samples).

## Keycodes

### 34. RCL Σ+ and five matrix instructions
In P/R mode press each of these and write down the line shown: `RCL Σ+`, `RCL RESULT`, `STO g (i)`, `RCL g (i)`, `f DIM I`, `RCL DIM I`.
Emulator: `45 49`, `45 26`, `44,43,24`, `45,43,24`, `42,23,25`, `45,23,25`.

## Second round

These follow up readings from the first round (results in [measurements.md](measurements.md)) that differed from the emulator or left the rule unclear. Start each from a Continuous Memory reset too.

### 3b. Imaginary LASTx after each `f I`
`1 ENTER 2 f I`, `g LSTx`. Write down the display and the display while you hold `f (i)`.
Then `5 ENTER 6 f I`, `g LSTx`, and write down both again.
Emulator: `0.0000` and `0.0000` both times. Check 3 showed `3.0000` in the imaginary part, the real part of the result of `f I`; `5.0000` the second time would confirm that.

### 4b. RCL Σ+ in Complex mode, register by register
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `g SF 8`, `7 f Re⇄Im`, `RCL Σ+`.
Write down the display and the display while you hold `f (i)`. Then press `R↓` and write down both, and press `R↓` again and write down both.
Emulator: `6.0000` with `(i)` 0, then `4.0000` with `(i)` 0, then `0.0000` with `(i)` `7.0000`.

### 6b. A decimal label with the separators swapped
Do ON/. once (hold ON, hold `.`, release ON, release `.`). In P/R mode key `f LBL . 2` and write down the line shown. Leave P/R mode and do ON/. again to swap back.
Emulator: `001-42,21,.2`. Check 6 showed the commas turn into points (`001-42.21.11`); this asks what happens to the point before the 2.

### 8b. Digit entry after an ignored EEX
`12345678 EEX 9`.
Write down: the display.
Emulator: `12,345,678. 09`. Check 8 showed that EEX does nothing here; `123,456,789` would mean the 9 joins the number.

### 9b. Stack lift after `f CLEAR PREFIX`
`1 2 f CLEAR PREFIX 3 +`.
Write down: the display.
Emulator: `123.0000`. `15.0000` means `f CLEAR PREFIX` ended the entry and the 3 lifted the 12 into Y; `3.0000` means the 3 replaced the 12.

### 11b. MEM with a one-digit register number
`1 f DIM (i)`, then hold `g MEM`.
Write down: the display, and whether the `1` is in the first or the second digit position.
Emulator: `1 64 0-0`.

### 23b. Does `GTO CHS nnn` from the keyboard clear pending returns?
In P/R mode: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN` (the `2` is line 008).
Then `f A`; it stops showing `1.0000`. Press `GTO CHS 008`, `R/S`.
Write down: the display.
Emulator: `2.0000` (GTO CHS cleared the return to label A). `9.0000` would mean the return was kept.

### 25b. Where `STO g (i)` with a number in I stores
`2 ENTER 2 f DIM A`, `5 STO I`, `7 ENTER 1 ENTER 1 STO g (i)` (check 25 showed `7.0000`).
Then `1 ENTER 1 RCL g A`, then `RCL 5`, then `1 ENTER 1 RCL g (i)`.
Write down: the display after each of the three.
Emulator: `Error 11` at `STO g (i)`, then `0.0000`, `0.0000` and `Error 11`.

### 25c. Do the row and column matter for `STO g (i)` with a number in I?
`2 ENTER 2 f DIM A`, `5 STO I`, `8 ENTER 2 ENTER 2 STO g (i)`, then `RCL 5`, then `2 ENTER 2 RCL g (i)`.
Write down: the display after each of the three.
Check 25b showed the 7 going to R5 with row 1, column 1. `8.0000` from `RCL 5` means the row and column are ignored.

### 26b. The zero-pivot replacement on a larger matrix
`2 ENTER 2 f DIM A`, `50 STO MATRIX A`, `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`.
Write down: the display, holding `f CLEAR PREFIX` for all ten digits.
Emulator: `2.5000  -07` (mantissa `2500000000`). Check 26 suggests a pivot of 10⁻¹⁰ for the matrix of 2s. `5.0000  -09` would mean 10⁻¹⁰ always, and `5.0000  -08` would mean 10⁻¹⁰ scaled by the power of ten of the elements.

### 28b. Does R/S resume a SOLVE after an error?
In P/R mode: `f LBL 0`, `√x`, `2`, `−`, `g RTN`. Then `1 CHS ENTER 9 f SOLVE 0`.
Write down the display. Then press `←`, `1`, `R/S` and write down the display.
Emulator: `Error 0`, then `-1.0000` (the error abandoned the SOLVE). `4.0000` would mean R/S resumed it and it found the root.

### 29b. The order of the first two calls
In P/R mode: `f LBL 0`, `R/S`, `2`, `−`, `g RTN`. Then `f FIX 9`, `1 ENTER 3 f SOLVE 0`.
Write down: the display at the first two stops, pressing `R/S` after the first.
Emulator: `1.000000000`, then `3.000000000`. Check 29 showed `5.000001000` before `5.000000000`.

### 29c. Two equal negative estimates
The program of 29b, from a reset. Then `f FIX 9`, `5 CHS ENTER f SOLVE 0`.
Write down: the display at the first two stops, pressing `R/S` after the first.
Emulator: `-5.000000000`, then `-5.000001000`.

### 31b. A key that does not fit after a prefix
In P/R mode press `RCL . SIN`, then `GTO SIN`, then `f FIX SIN`.
Write down: the line shown after each.
Emulator: `000-` each time (the SIN is ignored). Check 31 showed `f SOLVE` followed by TAN recording TAN; `001-    23`, `002-    23`, `003-    23` would mean every such key runs as if no prefix were pending.

## Not covered

These open questions need a long program or an outcome the display does not show, so they have no check here: SOLVE on the sunrise polynomial (AFH pp. 14–16, a 15-line program from 1000 and 1100) and the annuity program with i = 0 (AFH pp. 26–28, 108 lines); which x SOLVE leaves when several samples tie; SST through a SOLVE; ∫ after very many samples; whether the return stack survives GTO CHS nnn and program edits; whether digit entry ends at MEM and P/R; the two-byte instruction sizes (Appendix C); and determinants of ill-conditioned matrices digit by digit.
