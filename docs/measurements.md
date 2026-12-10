# Measurements on a real HP-15C

Keystroke checks and their results, all run by the user on an original HP-15C (not the Limited Edition or Collector's Edition). They are the evidence for behavior that the Handbooks leave open. [decisions.md](decisions.md) says which rule each one settles, and the tests cite them. Results recorded in GitHub issues (#5, #11–#16) are not repeated here. [open-issues.md](open-issues.md) lists what is still unchecked, and [checks-round3.md](checks-round3.md) has the third round of checks.

## How to run a check

**Start every check with a Continuous Memory reset.** The calculator is then in the state the emulator starts in: FIX 4, degrees, registers R0 to R.9, no program.
1. Turn the calculator off.
2. Press and hold ON, then press and hold −.
3. Release ON, then release −. The display shows `Pr Error`.
4. Press ← to clear it.

The reset erases all programs and registers.

Keys are written as printed on the calculator. A shifted function is its prefix and then its name, for example `f LBL 1` (the gold LBL above SST, then 1) or `g RTN`. "In P/R mode" means: press `g P/R`, key in the lines, then press `g P/R` again.

To read the imaginary part of X, press `f Re⇄Im` and read the display, then press `f Re⇄Im` again to swap back. This is more reliable than holding `f (i)`, which led to two misreadings (checks 3 and 3b).

## ∫ (2026-12-06)

Four integrand subroutines, each counting its own evaluations in R0 before computing f:

| Label | f | Keys | Listing |
|---|---|---|---|
| 1 | 1 | `f LBL 1`, `1`, `STO + 0`, `g RTN` | `42,21, 1`, `1`, `44,40, 0`, `43 32` |
| 0 | cos(sin θ) | `f LBL 0`, `1`, `STO + 0`, `R↓`, `SIN`, `COS`, `g RTN` | `42,21, 0`, `1`, `44,40, 0`, `33`, `23`, `24`, `43 32` |
| 2 | eˣ | `f LBL 2`, `1`, `STO + 0`, `R↓`, `eˣ`, `g RTN` | `42,21, 2`, `1`, `44,40, 0`, `33`, `12`, `43 32` |
| 3 | cos(θ − sin θ) | `f LBL 3`, `1`, `STO + 0`, `R↓`, `SIN`, `−`, `COS`, `g RTN` | `42,21, 3`, `1`, `44,40, 0`, `33`, `23`, `30`, `24`, `43 32` |

Each run is in RAD mode:
1. Set the display format.
2. Key in `0 STO 0`, `0 ENTER` and the upper limit (`g π` or `1`).
3. Press `f ∫` and the label.

X and Y are read from the display, and as ten mantissa digits by holding `f CLEAR PREFIX`. The count is `RCL 0`.

| # | Label, limits | Format | X shown | X digits | Y shown | Y digits | Count |
|---|---|---|---|---|---|---|---|
| 1 | 1, [0, 1] | FIX 4 | `1.0000` | 1000000000 | `0.0001` | 5000050000 | 7 (measured again; see note) |
| 2 | 0, [0, π] | FIX 4 | `2.4040` | 2404005432 | `0.0002` | 1570801327 | 15 (measured again; see note) |
| 3 | 0, [0, π] | SCI 2 | `2.40 00` | 2404005432 | `1.57 -03` | 1570796827 | 15 |
| 4 | 0, [0, π] | SCI 6 | `2.403939 00` | 2403939431 | `1.575796 -07` | 1575796329 | 63 |
| 5 | 2, [0, 1] | SCI 2 | `1.72 00` | 1718146601 | `5.00 -03` | 5000000500 | 7 |
| 6 | 2, [0, 1] | SCI 5 | `1.71828 00` | 1718281829 | `5.00050 -06` | 5000500001 | 31 |
| 7 | 2, [0, 1] | SCI 9 | `1.718281 00` | 1718281829 | `1.000000 -09` | 1000000001 | 63 |
| 8 | 3, [0, π] | SCI 2 | `1.38 00` | 1382182017 | `1.88 -03` | 1882646098 | 15 |
| 9 | 3, [0, π] | SCI 4 | `1.3825 00` | 1382459676 | `1.7091 -05` | 1709143293 | 63 |
| 10 | 0, [0, π] | FIX 3 | `2.404` | 2404005432 | `0.002` | 1570796827 | 15 |
| 11 | 0, [0, π] | FIX 5 | `2.40394` | 2403939766 | `0.00002` | 1570846327 | 31 |
| 12 | 0, [0, π] | SCI 3 | `2.404 00` | 2404005432 | `1.571 -04` | 1570801327 | 15 |
| 13 | 0, [0, π] | SCI 4 | `2.4039 00` | 2403939766 | `1.5708 -05` | 1570846327 | 31 |
| 14 | 0, [0, π] | SCI 5 | `2.40394 00` | 2403939437 | `1.57130 -06` | 1571296329 | 63 |
| 15 | 2, [0, 1] | FIX 4 | `1.7183` | 1718281172 | `0.0001` | 5000050000 | 15 |
| 16 | 3, [0, π] | FIX 4 | `1.3825` | 1382459022 | `0.0002` | 1570801327 | 31 |

Runs 10–16 were measured on 2026-12-07. The display columns were written down with one space before the exponent; the display itself puts the exponent at the right of its 10 digit cells (check 14).

Note on runs 1 and 2: the counter was not reset before them, so they first read 29 and 22. Measured again with R0 reset, run 1 takes 7 samples. Run 2 was first read as 31 on the second try; a third measurement gives 15, which agrees with run 12 (SCI 3), whose δ for this integrand is the same as FIX 4's.

Observations, before any model is fitted:
- **The uncertainty is the integral of δ plus half a unit in the 10th digit of the result.** In every run whose δ is constant over the interval, Y exceeds ∫δ dx by 5E−10, which is half a unit in the last place of a result between 1 and 10. Each of these is + 5E−10:
  - run 1: 5E−5
  - run 2: π·5E−5
  - run 3: π·5E−4
  - run 4: π·5E−8
  - runs 5–7: 5E−3, 5E−6 and 5E−10
- **The format only matters through δ:** FIX n and SCI n − 1 give the same δ when every f(x) has exponent −1, and the pairs measured (runs 3 and 10, 2 and 12, 11 and 13) agree in every digit.
- **SCI 9 still counts:** δ = 0.5×10⁻⁹ in run 7, so the uncertainty is 1E−9, smaller than SCI 5's.
- **Stopping points:**
  - cos(sin θ) stops after 15 samples in SCI 2 (and in FIX 3 and SCI 3) with 2.404005432, which is 6.6E−5 from the true 2.403939431. SCI 6 needs 63 samples and gives the true value.
  - eˣ in SCI 2 stops at the minimum of 7 samples, with 1.718146601 (true 1.718281828).

## ∫ in Complex mode: the imaginary stack during the calls (2026-12-07)

Both runs start from Run mode with `5 ENTER 7 f I`, `ENTER ENTER ENTER` (5 + 7i in every stack register), then `0 ENTER 1` and `f ∫` with the label.

**Run 1, without halts.** Program `LBL 1`, `Re⇄Im`, `RTN`, in FIX 4. Program memory also held the label 1 of the measurements above (f = 1, which would give `1.0000`).

| Display |
|---|
| `0.5000` |

**Run 2, halting at each call.** Program `LBL 4`, `Re⇄Im`, `R/S`, `RTN`, in FIX 9. At each stop the display shows the imaginary X that the call started with.

| Stop | Display |
|---|---|
| 1 | `0.000000000` |
| 2 | `0.000000000` |
| 3 | `0.000000000` |
| 4 | `0.000000000` |

Run 2 shows the imaginary stack set to zero before each call: leaving it alone would show the previous sample from stop 2 on (0.5, 0.15625 and 0.84375 in the emulator). Run 1 did not fit this at the time. Check 1 below repeats it from a reset, gets `0.0000`, and so settles it: the zeroing holds without halts too.

## Checks (2026-12-09)

Each check below answers one open question from [open-issues.md](open-issues.md) or one *unverified* choice in [decisions.md](decisions.md). Checks with a letter (3b, 25c) were run in a second round, after the first round's readings. Each check has three parts:
- **Emulator before:** what the emulator showed before the check.
- **Measured:** the user's readings.
- **Outcome:** whether the emulator matched, or what changed in the code. The emulator changes are in PR #24.

### Complex mode

#### 1. ∫ of a function that does not halt
In P/R mode: `f LBL 1`, `f Re⇄Im`, `g RTN`.
Then: `5 ENTER 7 f I`, `ENTER ENTER ENTER`, `0 ENTER 1`, `f ∫ 1`. Write down the display.
- **Emulator before:** `0.0000`.
- **Measured:** `0.0000`.
- **Outcome:** matches. The `0.5000` of run 1 above came from the other label 1 in memory.

#### 2. SOLVE: is the imaginary stack zero before each call?
In P/R mode: `f LBL 4`, `f Re⇄Im`, `R/S`, `1`, `+`, `g RTN`.
Then: `f FIX 9`, `5 ENTER 7 f I`, `ENTER ENTER ENTER`, `1 ENTER 2`, `f SOLVE 4`. Write down the display at the first three stops, pressing `R/S` after each. Then press ON twice to end it.
- **Emulator before:** `0.000000000` at every stop.
- **Measured:** `0.000000000`, `0.000000000`, `0.000000000`.
- **Outcome:** matches.

#### 3. Imaginary LASTx after `f I` with Complex mode already on
`1 ENTER 2 f I`, `3 ENTER 4 f I`, `g LSTx`. Write down the display, then the display while you hold `f (i)`.
- **Emulator before:** `0.0000` and `0.0000`.
- **Measured:** `0.0000` and `3.0000`.
- **Outcome:** a misreading; check 3b settles it.

#### 3b. Imaginary LASTx after each `f I`
`1 ENTER 2 f I`, `g LSTx`. Write down the display and the display while you hold `f (i)`. Then `5 ENTER 6 f I`, `g LSTx`, and write down both again.
- **Emulator before:** `0.0000` and `0.0000` both times.
- **Measured:** `0.0000` and `0.0000`, then `0.0000` and `0.0000`. A first run read `5.0000` for the last value. A careful rerun from a reset gave these four zeros.
- **Outcome:** matches: `f I` leaves LASTx and imaginary LASTx unchanged.

#### 4. RCL Σ+ in Complex mode
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `g SF 8`, `7 f Re⇄Im`, `RCL Σ+`. Write down the display and the display while you hold `f (i)`, then press `x⇄y` and write down both again.
- **Emulator before:** `6.0000` with `(i)` 0, then `4.0000` with `(i)` 0.
- **Measured:** `6.0000`, `4.0000`, `0.0000`, `4.0000`.
- **Outcome:** fits no rule; check 4b repeats it register by register.

#### 4b. RCL Σ+ in Complex mode, register by register
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `g SF 8`, `7 f Re⇄Im`, `RCL Σ+`. Write down the display and the display while you hold `f (i)`. Then press `R↓` and write down both, and press `R↓` again and write down both.
- **Emulator before:** `6.0000` with `(i)` 0, then `4.0000` with `(i)` 0, then `0.0000` with `(i)` `7.0000`.
- **Measured:** `6.0000` / `0.0000`, `4.0000` / `0.0000`, `0.0000` / `7.0000`.
- **Outcome:** matches. Check 4 was a misreading.

### Display and digit entry

#### 5. The digit-separator example (Owner's Handbook p. 61)
`12345.67`, then turn off and do ON/.: hold ON, hold `.`, release ON, release `.`. Write down the display. Then do ON/. again and write down the display.
- **Emulator before:** `12.345,6700`, then `12,345.6700`. The Handbook prints the first as `12.345.6700`.
- **Measured:** `12.345,6700`, then `12,345.6700`.
- **Outcome:** matches. The Handbook line is a misprint.

#### 6. Digit separators outside numbers
With the separators swapped (ON/. once): in P/R mode key `f LBL A` and write down the line shown. Leave P/R mode, hold `g MEM` and write down the display. Then do ON/. again to swap back.
- **Emulator before:** `001-42,21,11` and `19 46 0-0`, unchanged by the swap. The `19 46 0-0` was a mistake in the check: LBL A takes a program register, and the emulator showed `19 45 1-6`.
- **Measured:** `001-42.21.11` and `19 45  1-6`.
- **Outcome:** fixed. Program lines swap the separators too, and MEM is laid out in fixed cells (check 11).

#### 6b. A decimal label with the separators swapped
Do ON/. once. In P/R mode key `f LBL . 2` and write down the line shown. Leave P/R mode and do ON/. again to swap back.
- **Emulator before:** `001-42,21,.2`.
- **Measured:** `001-42.21. ,2`.
- **Outcome:** fixed. A program line fills the display's cells: the keycodes are right-aligned in the 6 cells after `nnn-`, and a `.n` field puts its point on a blank cell of its own (`001-42,21, .2`).

#### 7. Rounding past 9.999999999E99 in SCI and ENG
`f SCI 2`, `9.99996 EEX 99 ENTER`. Write down the display. Press `g RND` and write down the display. Repeat with `f ENG 2` in place of `f SCI 2`.
- **Emulator before:** `9.999960 99` all four times; RND leaves X unchanged.
- **Measured:** `9.999960 99` all four times.
- **Outcome:** matches.

#### 8. What EEX shows during entry
Three separate entries, each after ←: `123.4567891 EEX`, `12345678 EEX` and `.00000001 EEX`. Write down the display after each EEX.
- **Emulator before:** `123.4567 00`, `12,345,678. 00`, `0.000000 00`.
- **Measured:** `123.4567 00`, `12,345,678`, `0.00000001`.
- **Outcome:** fixed. EEX does nothing after more than seven integer digits, or with a mantissa below 0.000001, as the Owner's Handbook says (section 1, "Keying in exponents").

#### 8b. Digit entry after an ignored EEX
`12345678 EEX 9`. Write down the display.
- **Emulator before:** `12,345,678. 09`.
- **Measured:** `123,456,789`.
- **Outcome:** matches the fixed emulator: the 9 joins the number.

#### 9. Does `f CLEAR PREFIX` end digit entry?
`1 2 f CLEAR PREFIX 3`. Write down the display.
- **Emulator before:** `123.` (entry continues).
- **Measured:** `3`: `f CLEAR PREFIX` ends the entry.
- **Outcome:** fixed, with check 9b.

#### 9b. Stack lift after `f CLEAR PREFIX`
`1 2 f CLEAR PREFIX 3 +`. Write down the display.
- **Emulator before:** `123.0000`.
- **Measured:** `15.0000`: the 3 lifted the 12 into Y.
- **Outcome:** fixed. CLEAR PREFIX ends digit entry with stack lift enabled.

#### 10. The HYP annunciator
Press `f HYP` and look at the annunciators at the bottom of the display. Write down which ones are lit.
- **Emulator before:** none.
- **Measured:** none.
- **Outcome:** matches. A front end can still show the pending HYP through `Calculator::pending()` (issue #26).

#### 11. The MEM display
Hold `g MEM`. Write down the display exactly, counting the spaces.
- **Emulator before:** `19 46 0-0`.
- **Measured:** `19 46  0-0`.
- **Outcome:** fixed, with check 11b.

#### 11b. MEM with a one-digit register number
`1 f DIM (i)`, then hold `g MEM`. Write down the display, and whether the `1` is in the first or the second digit position.
- **Emulator before:** `1 64 0-0`.
- **Measured:** ` 1 64  0-0`, with the 1 in the second position.
- **Outcome:** fixed. Each MEM field is right-aligned in two cells.

#### 12. The matrix descriptor display
`2 ENTER 3 f DIM D`, `RCL MATRIX D`. Write down the display exactly, counting the spaces, and whether the letter looks like `d`.
- **Emulator before:** `d     2   3`.
- **Measured:** `d     2   3`.
- **Outcome:** matches.

### Functions

#### 13. tan at the other poles
`270 TAN`, then `270 CHS TAN`, then `g GRD`, `100 TAN`, `100 CHS TAN`. Press ← between them. Write down each display, and whether it blinks.
- **Emulator before:** `9.999999 99`, blinking, all four times.
- **Measured:** the same.
- **Outcome:** matches.

#### 14. →H.MS for negative, small and large x
`1.5 CHS f →H.MS`, then `.5 f →H.MS`, then `1 EEX 15 f →H.MS`, with ← between them. Write down each display.
- **Emulator before:** `-1.3000`, `0.3000`, `1.0000 15`.
- **Measured:** `-1.3000`, `0.3000`, `1.0000   15`.
- **Outcome:** the values match. The spacing led to a fix: a number with an exponent fills the 10 digit cells, with the mantissa at the left and the exponent at the right.

#### 15. ISG on a negative counter with zero integer part
`.00501 CHS STO 0`, `f ISG 0`, `RCL 0`. Write down the display.
- **Emulator before:** `1.0050`.
- **Measured:** `1.0050`.
- **Outcome:** matches.

#### 16. Statistics with too few registers
`1 ENTER Σ+`, `5 f DIM (i)`. Then each of `g x̄`, `g s`, `f L.R.`, `f ŷ,r` and `RCL Σ+`, with ← after each. Write down each display.
- **Emulator before:** `Error 3` every time.
- **Measured:** the same.
- **Outcome:** matches.

#### 17. Registers added again by DIM (i)
`7 STO .9`, `10 f DIM (i)`, `19 f DIM (i)`, `RCL .9`. Write down the display.
- **Emulator before:** `0.0000`.
- **Measured:** `0.0000`.
- **Outcome:** matches.

### Programming

#### 18. BST from line 000
In P/R mode: `f LBL 1`, `g RTN`, `GTO CHS 000` (the 0 key three times), `g BST`. Write down the line shown after BST.
- **Emulator before:** `002-   43 32` (it wraps to the last line).
- **Measured:** `002- 43 32`.
- **Outcome:** the wrap matches. The spacing is the display's cell layout (check 6b).

#### 19. A key pressed while a program runs
In P/R mode: `f LBL 1`, `GTO 1`. Then `GSB 1`; while `running` flashes, press `5`. Write down the display, then press `ENTER` and write down the display again.
- **Emulator before:** `0.0000` both times (the 5 only stops the program).
- **Measured:** `0.0000` both times.
- **Outcome:** matches.

#### 20. The line R/S leaves
In P/R mode: `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. Then `GSB 1`; when it stops, press `g P/R`. Write down the line shown.
- **Emulator before:** `004-       2` (the line after R/S).
- **Measured:** `004-     2`.
- **Outcome:** the line matches. The spacing is the display's cell layout (check 6b).

#### 21. GSB I with a negative I
In P/R mode: `f LBL 1`, `1`, `g RTN`, `2`, `g RTN`. Then `4 CHS STO I`, `GSB I`. Write down the display.
- **Emulator before:** `2.0000` (it runs from line 004).
- **Measured:** `2.0000`.
- **Outcome:** matches.

#### 22. `f A` in P/R mode
In P/R mode, press `f A`. Write down the line shown.
- **Emulator before:** `001-   32 11` (it records GSB A).
- **Measured:** `001- 32 11`.
- **Outcome:** matches, apart from the cell layout (check 6b).

#### 23. Does GTO from the keyboard clear pending returns?
In P/R mode: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. Then `f A`; it stops showing `1.0000`. Press `GTO 1`, `R/S`; it stops again. Press `R/S` and write down the display.
- **Emulator before:** `9.0000` (the return to label A is kept).
- **Measured:** `2.0000`.
- **Outcome:** fixed. GTO label and GTO I from the keyboard clear the pending returns.

#### 23b. Does `GTO CHS nnn` from the keyboard clear pending returns?
The program of check 23 (the `2` is line 008). Then `f A`; it stops showing `1.0000`. Press `GTO CHS 008`, `R/S` and write down the display.
- **Emulator before:** `2.0000` (GTO CHS clears the returns).
- **Measured:** `2.0000`.
- **Outcome:** matches.

### Matrices

#### 24. A descriptor stored into an element
`2 ENTER 2 f DIM A`, `f MATRIX 1`, `RCL MATRIX B`, `STO A`. Write down the display.
- **Emulator before:** `Error 1`.
- **Measured:** `Error 1`.
- **Outcome:** matches.

#### 25. STO g (i) with a number in I
`2 ENTER 2 f DIM A`, `5 STO I`, `7 ENTER 1 ENTER 1 STO g (i)`. Write down the display.
- **Emulator before:** `Error 11`.
- **Measured:** `7.0000`.
- **Outcome:** fixed, with checks 25b and 25c.

#### 25b. Where STO g (i) with a number in I stores
The keys of check 25 (it shows `7.0000`). Then `1 ENTER 1 RCL g A`, then `RCL 5`, then `1 ENTER 1 RCL g (i)`. Write down the display after each of the three.
- **Emulator before:** `Error 11` at `STO g (i)`, then `0.0000`, `0.0000` and `Error 11`.
- **Measured:** `0.0000`, `7.0000`, `7.0000`: the 7 went to R5, not to matrix A.

#### 25c. Do the row and column matter?
`2 ENTER 2 f DIM A`, `5 STO I`, `8 ENTER 2 ENTER 2 STO g (i)`, then `RCL 5`, then `2 ENTER 2 RCL g (i)`. Write down the display after each of the three.
- **Measured:** `8.0000` each time.
- **Outcome of 25 to 25c:** fixed. With a number in I, `STO g (i)` and `RCL g (i)` use register (i). The row and column are consumed but ignored.

#### 26. A singular matrix: zero pivot and the LU flag
`2 ENTER 2 f DIM A`, `2 STO MATRIX A`, `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display (the determinant), holding `f CLEAR PREFIX` for all ten digits. Then `RCL MATRIX B` and write down the display. Then `1 STO 0 STO 1`, `5 STO B`, `RCL MATRIX B` and write down the display.
- **Emulator before:** `4.0000 -10` (mantissa `4000000000`), `b--   2   2`, `b--   2   2`.
- **Measured:** `2.0000  -10` (mantissa `2000000000`), `b--   2  2`, `b--   2  2`. The descriptor spacing was not counted here; check 12 counted it.
- **Outcome:** the LU flag matches (it survives storing one element). For the pivot, see check 26b.

#### 26b. The zero-pivot replacement on a larger matrix
The keys of check 26 with `50 STO MATRIX A` in place of `2 STO MATRIX A`, up to `f MATRIX 9`. Write down the display, holding `f CLEAR PREFIX` for all ten digits.
- **Emulator before:** `2.5000 -07` (mantissa `2500000000`).
- **Measured:** `5.0000  -08` (mantissa `5000000000`).
- **Outcome:** fixed. A zero pivot becomes 10⁻¹⁰ times the power of ten of the largest element in its column: 1E−10 for the matrix of 2s, and 1E−9 for the matrix of 50s.

#### 27. A number divided by a matrix
`2 ENTER 2 f DIM A`, `0 STO MATRIX A`, `2 ENTER 1 ENTER 1 STO g A`, `4 ENTER 2 ENTER 2 STO g A`, `f RESULT B`, `8 RCL MATRIX A ÷`. Write down the display. Then `1 ENTER 1 RCL g B` and `2 ENTER 2 RCL g B`, writing down each.
- **Emulator before:** `b     2   2`, `4.0000`, `2.0000`.
- **Measured:** `b     2  2`, `4.0000`, `2.0000`.
- **Outcome:** matches.

### SOLVE

#### 28. An error inside the function
In P/R mode: `f LBL 0`, `1/x`, `g RTN`. Then `0 ENTER 1 f SOLVE 0`. Write down the display. Then press `←`, `5`, `R/S` and write down the display.
- **Emulator before:** `Error 0`, then `0.2000` (the error abandoned the SOLVE).
- **Measured:** `Error 0`, then `-1.0959  -91`. It ran for several minutes and was switched off, then resumed with R/S.
- **Outcome:** R/S went on with the SOLVE, which ended at the pole of 1/x near 0. Check 28b confirms it on a function with a root.

#### 28b. Does R/S resume a SOLVE after an error?
In P/R mode: `f LBL 0`, `√x`, `2`, `−`, `g RTN`. Then `1 CHS ENTER 9 f SOLVE 0`. Write down the display. Then press `←`, `1`, `R/S` and write down the display.
- **Emulator before:** `Error 0`, then `-1.0000` (the error abandoned the SOLVE).
- **Measured:** `Error 0`, then `4.0000`.
- **Outcome:** fixed. An error inside the function keeps the SOLVE, so R/S runs the failing line again and the SOLVE goes on.

#### 29. The second of two equal estimates
In P/R mode: `f LBL 0`, `R/S`, `2`, `−`, `g RTN`. Then `f FIX 9`, `5 ENTER`, `f SOLVE 0`. Write down the display at the first two stops, pressing `R/S` after the first. Then press ON twice.
- **Emulator before:** `5.000000000`, then `5.000001000`.
- **Measured:** `5.000001000`, then `5.000000000`.
- **Outcome:** fixed, with checks 29b and 29c.

#### 29b. The order of the first two calls
The program of check 29. Then `f FIX 9`, `1 ENTER 3 f SOLVE 0`. Write down the display at the first two stops, pressing `R/S` after the first.
- **Emulator before:** `1.000000000`, then `3.000000000`.
- **Measured:** `1.000000000`, then `3.000000000`.
- **Outcome:** matches: the estimate in Y is called first.

#### 29c. Two equal negative estimates
The program of check 29, keyed in again after the reset. Then `f FIX 9`, `5 CHS ENTER f SOLVE 0`. Write down the display at the first two stops, pressing `R/S` after the first.
- **Emulator before:** `-5.000000000`, then `-5.000001000`.
- **Measured:** `-5.000001000`, then `-5.000000000`.
- **Outcome of 29 to 29c:** fixed. From two equal estimates, SOLVE calls the estimate moved one unit in the 7th digit away from zero first, then the estimate itself.

#### 30. LASTx and the current line after SOLVE
In P/R mode: `f LBL 0`, `2`, `−`, `g RTN`. Then `0 ENTER 5 f SOLVE 0`. Write down the display, then press `g LSTx` and write it down, then press `g P/R` and write down the line.
- **Emulator before:** `2.0000`, `2.0000`, `000-`.
- **Measured:** `2.0000`, `2.0000`, `000-`.
- **Outcome:** matches.

#### 31. SOLVE I and ∫ I
In P/R mode, press `f SOLVE I`, then `f ∫ I`. Write down the line shown after each.
- **Emulator before:** `000-` both times (neither is accepted).
- **Measured:** `001-    25`, `002-    25`: each records TAN, the key under I.
- **Outcome:** fixed, with check 31b.

#### 31b. A key that does not fit after a prefix
In P/R mode press `RCL . SIN`, then `GTO SIN`, then `f FIX SIN`. Write down the line shown after each.
- **Emulator before:** `000-` each time (the SIN is ignored).
- **Measured:** `001-    23`, `002-    23`, `003-    23`.
- **Outcome:** fixed. A key that does not fit after a pending instruction cancels it, and is then handled as a fresh key.

### ∫

#### 32. LASTx, equal limits and reversed limits
In P/R mode: `f LBL 4`, `g RTN`. Then:
- `0 ENTER 1 f ∫ 4`, then `g LSTx`;
- `1 ENTER 1 f ∫ 4`, then `x⇄y`;
- `1 ENTER 0 f ∫ 4`.

Write down each display.
- **Emulator before:** `0.5000` and `0.5000`; `0.0000` and `0.0000`; `-0.5000`.
- **Measured:** the same.
- **Outcome:** matches.

#### 33. The stopping rule for a large integral
In P/R mode: `f LBL 5`, `1`, `STO + 0`, `R↓`, `eˣ`, `EEX 5`, `×`, `g RTN`. Then `f SCI 9`, `0 STO 0`, `0 ENTER 1 f ∫ 5`. Write down the display, then `x⇄y` and the display, then `RCL 0` (the number of samples).
- **Emulator before:** `1.718281 05`, `1.000000 -04`, `6.300000 01` (63 samples).
- **Measured:** `1.718281 05`, `1.000000-04`, `6.300000 01`.
- **Outcome:** matches.

### Keycodes

#### 34. RCL Σ+ and five matrix instructions
In P/R mode press each of these and write down the line shown: `RCL Σ+`, `RCL RESULT`, `STO g (i)`, `RCL g (i)`, `f DIM I`, `RCL DIM I`.
- **Emulator before:** `45 49`, `45 26`, `44,43,24`, `45,43,24`, `42,23,25`, `45,23,25`.
- **Measured:** the same.
- **Outcome:** matches.

## Not covered by a check

These open questions need a long program, or an outcome the display does not show. Round 3 ([checks-round3.md](checks-round3.md)) found a way to check four of them: the pending returns after an edit (check 44), MEM and P/R ending digit entry (checks 37 and 38), the instruction sizes, read from MEM (check 45), and an ill-conditioned determinant (check 62).
- SOLVE on the sunrise polynomial (AFH pp. 14–16, a 15-line program from 1000 and 1100);
- the annuity program with i = 0 (AFH pp. 26–28, 108 lines);
- which x SOLVE leaves when several samples tie;
- SST through a SOLVE;
- ∫ after very many samples;
- whether program edits clear the pending returns;
- whether digit entry ends at MEM and P/R;
- the two-byte instruction sizes (Appendix C);
- determinants of ill-conditioned matrices, digit by digit.
