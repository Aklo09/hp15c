# Checks, round 3

Keystroke checks for an original HP-15C. Each one answers an *unverified* choice in [decisions.md](decisions.md) or a question that [open-issues.md](open-issues.md) lists as still to check. Rounds 1 and 2 and their results are in [measurements.md](measurements.md); the numbers here continue from its check 34.

Run each check as [measurements.md](measurements.md) describes under "How to run a check": start with a Continuous Memory reset. Keys are written as printed on the calculator: `f DIM (i)` is the gold DIM above SIN, then the gold (i) above COS.

Each check has three parts:
- **Emulator before:** what the emulator shows today, for comparison.
- **Measured:** fill in your readings.
- **Outcome:** filled in after the run.

"Hold `g MEM`" means read the display while the key is held. "The 10 digits" means hold `f CLEAR PREFIX` and read the mantissa it shows.

## Display and digit entry

#### 35. EEX after leading zeros
`.0000012345 EEX`. Write down the display.
- **Question:** how many digits show before the exponent when zeros follow the point.
- **Emulator before:** `0.000001 00`.
- **Measured:** `0.000001 00`
- **Note:** Pressing `.` it shows `0.`, then pressing a `0` it shows `0.0`. It never shows `.0`
    Since it has only a 10 digit display the last `5` is not registered
    Pressing exactly `.0000012345 EEX ENTER` it shows `1.2340  -06` and the mantissa is `1234000000`
- **Outcome:** matches, including the note: the display holds 10 digits, so the 5 is not taken, and ENTER gives `1.2340  -06` (`1234000000`).

#### 36. EEX with a zero mantissa
`0 EEX`, then `5`, then `ENTER`. Write down the display after each of the three.
- **Question:** whether EEX is accepted after a mantissa of 0.
- **Emulator before:** `0.       00`, `0.       05`, `0.0000`.
- **Measured:** `1       00`, `1       05`, `100,000.0000`
- **Outcome:** fixed. EEX turns a zero mantissa into 1 (`1       00`). Check 67 asks whether `0.0` does the same.

#### 37. Does MEM end digit entry?
`1 2`, hold `g MEM` and release it, then `3`, then `+`. Write down the MEM display, then the display after `3` and after `+`.
- **Question:** whether MEM ends the entry of 12, so that 3 starts a new number.
- **Emulator before:** `19 46  0-0`, `3.`, `15.0000`.
- **Measured:** `19 46  0-0`, `3`,  `15.0000`
- **Note:** after pressing `3` there is no dot on display
- **Outcome:** fixed. A number being keyed in shows a point only if `.` was typed, as the Owner's Handbook keystroke tables show (`45`, `3`). MEM ends the entry, as the emulator already did.

#### 38. Does P/R end digit entry?
`1 2`, `g P/R`, `g P/R`, then `3`, then `+`. Write down the display after the second `g P/R`, after `3` and after `+`.
- **Question:** whether going to P/R mode and back ends the entry of 12.
- **Emulator before:** `12.0000`, `3.`, `15.0000`.
- **Measured:** `12.0000`, `3`, `15.0000`
- **Note:** again `3` without dot
- **Outcome:** fixed, as check 37. P/R ends the entry.

#### 39. MEM with a one-digit `uu`
`5 6 f DIM (i)`, then hold `g MEM`. Write down the display exactly, counting the spaces, and whether the `9` is in the first or the second of its two positions.
- **Question:** whether a one-digit `uu` is right-aligned like `dd` (check 11b).
- **Emulator before:** `56  9  0-0`, with the 9 in the second position.
- **Measured:** `56  9  0-0`
- **Note:** "56 two spaces 9 two spaces 0-0"
- **Outcome:** matches.

#### 40. Program lines with a `.n` register
In P/R mode: `STO . 3`, then `STO + . 3`. Write down the line shown after each, counting the spaces.
Then swap the digit separators: press `g P/R` to leave P/R mode, turn the calculator off, hold ON, press `.`, release ON. Press `g P/R`, then `GTO CHS 0 0 1`, and write down the line. Press `SST` and write down the line. Swap the separators back the same way.
- **Question:** the layout of a decimal register in two and three fields, normal and swapped.
- **Emulator before:** `001- 44  .3`, `002-44,40, .3`; swapped `001- 44  ,3`, `002-44.40. ,3`.
- **Measured:** `001-  44 .3`, `002-44,40, 3`; swapped `001-  44 ,3`, `002-44.40. 3`
- **Note:** mismatches in spaces and dots
- **Outcome:** fixed. In two fields the point sits on the blank cell that joins the fields (`001-  44 .3`), as the Advanced Functions Handbook prints `44 .1`. The second run shows the point in three fields too (`002-44,40, .3`), as the emulator does; the first reading missed it (check 66 agrees).
- Second measurement: `001-  44 .3`, `002-44,40, .3`; swapped `001-  44 ,3`; `002-44.40. ,3`

## A key that does not fit an instruction

#### 41. A key after the `f` inside an instruction
In P/R mode: `GTO f SIN`. Write down the line shown.
- **Question:** whether the SIN cancels GTO and is recorded, as it is without the `f` (check 31b).
- **Emulator before:** `001-    23`.
- **Measured:** `000-`
- **Outcome:** fixed, with check 65. `GTO f SIN` cancels GTO and keeps the `f`, so `f SIN` starts DIM, which waits for its matrix and records nothing yet.
- Second measurement:  `000-`

#### 42. A second `.` after STO
`5 STO . .`, then `2`, then `ENTER`. Write down the display after each of the three.
- **Question:** whether the second `.` cancels STO and continues the entry of 5.
- **Emulator before:** `5.`, `5.2`, `5.2000`.
- **Measured:** `5.`, `5.2`, `5.2000`
- **Outcome:** matches.

#### 43. GTO followed by R/S
1. Key in this program: `g P/R`, `f LBL A`, `7`, `g RTN`, then `g P/R` again to leave P/R mode. The display shows `0.0000`.
2. `g RTN`. This only moves to line 000; the display still shows `0.0000`.
3. `GTO`, then `R/S`. Write down the display.
- **Question:** whether R/S cancels GTO and then starts the program. If it does, the program runs and shows `7.0000`; if R/S only cancels GTO, the display stays `0.0000`.
- **Emulator before:** `7.0000`.
- **Earlier run:** still in P/R mode, so `g RTN` became line 004 and `GTO R/S` recorded R/S as line `005-    31`.
- **Measured:** `7.0000`
- **Outcome:** matches. R/S cancels GTO and starts the program.

## Programming

#### 44. Does a program edit clear pending returns?
In P/R mode: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. The program stops inside subroutine 1 with one return pending; when it goes on, `2` ends the subroutine and the return to line 003 gives `9`.
1. Without an edit: `f A` (it stops at `1.0000`), `g P/R` and write down the line, `g P/R`, `R/S`. Write down the display.
2. Reset and key in the program again. With an edit: `f A`, `g P/R` and write down the line, `ENTER` (this inserts a line), `g BST` (back to the line written down), `g P/R`, `R/S`. Write down the display.
- **Question:** whether the inserted line clears the pending return, so that the program ends at `2` and never reaches `9`.
- **Emulator before:** without the edit `008-     2`, then `9.0000`; with the edit `008-     2`, then `2.0000` (the edit clears it).
- **Measured:** without the edit `008-     2`, then `9.0000`; with the edit `008-     2`, then `2.0000`
- **Outcome:** matches. Inserting a line clears the pending return.

#### 45. Instruction sizes
For each row: in P/R mode key in the instruction, hold `g MEM` and write down the display, then press `f CLEAR PRGM` to empty program memory. One line of one byte leaves `19 45  1-6`; one line of two bytes leaves `19 45  1-5`.

For the USER form, press `f USER` before `g P/R`, and `f USER` again after the row to turn USER mode off.

| Instruction | Keys in P/R mode | Emulator line | Emulator MEM | Measured MEM |
|---|---|---|---|---|
| LBL .1 | `f LBL . 1` | `001-42,21, .1` | `1-5` | `1-5` |
| GTO .1 | `GTO . 1` | `001- 22  .1` | `1-5` | `1-5` |
| GSB .1 | `GSB . 1` | `001- 32  .1` | `1-6` | `1-5` |
| SF 1 | `g SF 1` | `001-43, 4, 1` | `1-5` | `1-5` |
| FIX 4 | `f FIX 4` | `001-42, 7, 4` | `1-5` | `1-5` |
| x⇄ 2 | `f x⇄ 2` | `001-42, 4, 2` | `1-5` | `1-5` |
| x⇄ 1 | `f x⇄ 1` | `001-42, 4, 1` | `1-6` | `1-6` |
| STO + 1 | `STO + 1` | `001-44,40, 1` | `1-5` | `1-5` |
| MATRIX 1 | `f MATRIX 1` | `001-42,16, 1` | `1-5` | `1-5` |
| STO MATRIX A | `STO MATRIX A` | `001-44,16,11` | `1-5` | `1-5` |
| STO g (i) | `STO g (i)` | `001-44,43,24` | `1-5` | `1-5` |
| STO A, USER form | `STO A` in USER mode | `001u 44 11` | `1-5` | `1-5` |
| STO A | `STO A` | `001- 44 11` | `1-6` | `1-6` |

- **Question:** the two-byte instructions of Appendix C (p. 218), and whether GSB .n, which the list leaves out, is one byte.
- **Outcome:** fixed. GSB .n is two bytes; every other row matches.

## Statistics

#### 46. RCL Σ+ and LASTx
`3 ENTER 4 Σ+`, `7 √x`, `RCL Σ+`, `g LSTx`. Write down the display after `√x`, after `RCL Σ+` and after `g LSTx`.
- **Question:** whether RCL Σ+ leaves LASTx alone (7 if it does).
- **Emulator before:** `2.6458`, `4.0000`, `7.0000`.
- **Measured:**  `2.6458`, `4.0000`, `7.0000`
- **Outcome:** matches.

#### 47. RCL Σ+ with a matrix descriptor in R3 or R5
`2 ENTER 2 f DIM A`, `RCL MATRIX A`, `STO 3`, `RCL Σ+`. Write down the display. Reset, then the same with `STO 5` in place of `STO 3`.
- **Question:** which error, if any.
- **Emulator before:** `Error 1` both times.
- **Measured:** `Error 1` both times
- **Outcome:** matches.

## Complex mode

#### 48. (i) outside Complex mode
`5`, hold `f (i)`. Write down the display.
- **Emulator before:** `Error 3`.
- **Measured:** `Error 3`
- **Outcome:** matches.

#### 49. Real arguments in Complex mode
`g SF 8`, then each line below in turn, without a reset in between. After an error, press `←`. Read the imaginary part with `f Re⇄Im` as in "How to run a check".

| Keys | Emulator: X | Emulator: imaginary X | Measured |
|---|---|---|---|
| `5 CHS √x` | `0.0000` | `2.2361` | Re: `0.0000`, Im: `2.2361`|
| `1 CHS g LN` | `0.0000` | `3.1416` | Re: `0.0000`, Im: `3.1416`|
| `0 g LN` | `Error 0` | | `Error 0`|
| `0 ENTER 2 CHS yˣ` | `Error 0` | | `Error 0`|
| `0 ENTER 2 yˣ` | `0.0000` | | `0.0000`|
| `2 ENTER 3 yˣ`, and the 10 digits | `8.0000`, `8000000000` | | `8.0000`, `8000000000`|
| `2.404 g SIN⁻¹` | `1.5708` | `-1.5239` | Re: `1.5708`, Im: `-1.5239|

- **Question:** whether a real argument outside the real function's domain gives the complex value, and whether 2³ is exactly 8.
- **Outcome:** matches.

#### 50. x̄ after CLx in Complex mode
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `5 ENTER 6 f I`, `g CLx`, `g x̄`. Write down X and its imaginary part. Then `x⇄y`, and write down both again.
- **Question:** which imaginary parts x̄ leaves after CLx.
- **Emulator before:** `3.0000` with imaginary `6.0000`, then `2.0000` with imaginary `6.0000`.
- **Measured:** Re: `3.0000` Im: `6.0000`, Re: `2.0000` Im: `6.0000`
- **Outcome:** matches.

#### 51. CLEAR Σ in Complex mode
`1 ENTER 2 Σ+`, `5 ENTER 6 f I`, `f CLEAR Σ`. Write down X and its imaginary part. Then `x⇄y`, and write down both again.
- **Question:** whether CLEAR Σ zeroes the imaginary stack too.
- **Emulator before:** `0.0000` with imaginary `0.0000`, twice.
- **Measured:** Re: `0.0000` Im: `6.0000`, then Re: `0.0000` Im: `0.0000`
- **Outcome:** fixed. CLEAR Σ zeroes the real stack only and leaves the imaginary stack alone.

## Matrices

#### 52. A row or column outside the matrix
`2 ENTER 2 f DIM A`. Then each of these, pressing `←` after each to clear the display:
1. `3 STO 0`, `1 STO 1`, `RCL A`;
2. `0 STO 0`, `RCL A`;
3. `1 CHS STO 0`, `RCL A`;
4. `3 ENTER 1 RCL g A`.

Write down the display after each.
- **Emulator before:** `Error 3` each time.
- **Measured:**`Error 3` each time
- **Outcome:** matches.

#### 53. USER-mode STO (i) with a number in I
`5 STO I`, `1 STO 0`, `STO 1`, `f USER`, `7 STO (i)`, `f USER`. Then `RCL 5`, `RCL 0`, `RCL 1`, writing down each.
- **Question:** whether STO (i) in USER mode acts on R5 without moving R0 and R1 on.
- **Emulator before:** `7.0000`, `1.0000`, `1.0000`.
- **Measured:** `7.0000`, `1.0000`, `1.0000`
- **Outcome:** matches.

#### 54. STO g (i) and RCL g (i) with a descriptor
`2 ENTER 2 f DIM A`, `5 STO I`. Then each of these, pressing `←` after each:
1. `RCL MATRIX A`, `ENTER`, `1 ENTER 1 STO g (i)` (the descriptor is the value stored);
2. `7 ENTER`, `RCL MATRIX A`, `1 STO g (i)` (the descriptor is the row);
3. `1 ENTER`, `RCL MATRIX A`, `RCL g (i)` (the descriptor is the column).

Write down the display after each.
- **Emulator before:** `Error 1` each time.
- **Measured:**
  1. `A     2. 2`
  2. `7.0000`
  3. `7.0000`
- **Outcome:** fixed. With a number in I, `STO g (i)` and `RCL g (i)` accept a descriptor in Y, in X and as the value stored.

#### 55. x=y with a descriptor and a number
In P/R mode: `f LBL 1`, `g TEST 5`, `g RTN`, `9`, `g RTN`. When the test is true the program stops at once; when it is false it shows 9.
Then `0 ENTER`, `RCL MATRIX A`, `GSB 1`. Write down the display. Then `RCL MATRIX A`, `ENTER`, `GSB 1`, and write down the display.
- **Question:** whether a descriptor ever equals a number (the second run compares A with A).
- **Emulator before:** `9.0000`, then `A     0   0`.
- **Measured:**`9.0000`, then `A     0   0`
- **Outcome:** matches.

#### 56. 0×0 matrices
`2 ENTER 2 f DIM A`, `f RESULT C`. Matrix B is 0×0 after the reset. Then each of these, pressing `←` after each:
1. `RCL MATRIX B`, `ENTER`, `+`;
2. `RCL MATRIX B`, `1/x`;
3. `RCL MATRIX B`, `f MATRIX 9`.

Write down the display after each.
- **Question:** whether every 0×0 argument is Error 11.
- **Emulator before:** `Error 11` each time.
- **Measured:**
  1. `C     0. 0`
  2. `C     0. 0`
  3. `1.0000`
- **Outcome:** fixed, with check 68. A 0×0 matrix works as an empty matrix.
- Second measurement: same result as first measurement

#### 57. Zero divided by a matrix
`2 ENTER 2 f DIM A`, `0 STO MATRIX A`, `2 ENTER 1 ENTER 1 STO g A`, `4 ENTER 2 ENTER 2 STO g A`, `f RESULT B`, `0`, `RCL MATRIX A`, `÷`. Write down the display. Then `1 ENTER 1 RCL g B` and `2 ENTER 2 RCL g B`, writing down each.
- **Emulator before:** `b     2   2`, `0.0000`, `0.0000`.
- **Measured:** `b     2  2`, `0.0000`, `0.0000`
- **Outcome:** matches.

Checks 58 to 62 key in matrix A element by element, in USER mode. Each check lists every key. To read "the 10 digits" of a number, hold `f CLEAR PREFIX`, write down the 10 digits it shows, and release it.

#### 58. A matrix divided by itself
Key in matrix A with rows (1, 2) and (3, 4):
1. `2 ENTER 2 f DIM A`. A is now 2×2. The display shows `2.0000`.
2. `f MATRIX 1`. The next element stored goes to row 1, column 1.
3. `f USER`. The USER annunciator turns on: each `STO A` stores one element and moves on to the next.
4. `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`. The display shows each number as it is stored.
5. `f USER`. The USER annunciator turns off.

Divide A by itself, with the result in B:

6. `f RESULT B`.
7. `RCL MATRIX A`. The display shows `A     2   2`.
8. `ENTER`, then `÷`. Write down the display.

Read B and A:

9. `1 ENTER 1 RCL g B` (row 1, column 1). Write down the display and the 10 digits.
10. `1 ENTER 2 RCL g B`. Write down the display and the 10 digits.
11. `2 ENTER 1 RCL g B`. Write down the display and the 10 digits.
12. `2 ENTER 2 RCL g B`. Write down the display and the 10 digits.
13. `RCL MATRIX A`. Write down the display.
- **Question:** whether B is exactly the identity matrix, and whether A then holds its LU form, shown as `A--`.
- **Emulator before:** step 8 `b     2   2`; steps 9–12 `1.0000` (`9999999998`), `0.0000` (`0000000000`), `1.5000  -10` (`1500000000`), `1.0000` (`1000000000`); step 13 `A--   2   2`.
- **Measured:** 
  step 8  `b     2   2`
  step 9  `1.0000`, `9999999998`
  step 10 `0.0000`, `0000000000`
  step 11 `1.5000  -10`, `1500000000`
  step 12 `1.0000`, `1000000000`
  step 13 `A--   2  2`
- **Outcome:** matches, to the last digit: B is not exactly the identity on the real calculator either, and A holds its LU form.

#### 59. Pivoting on a tie
Part 1, matrix A with rows (1, 2) and (1, 3), whose rows both start with 1:
1. `2 ENTER 2 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `1 STO A`, `2 STO A`, `1 STO A`, `3 STO A`.
5. `f USER` (the USER annunciator turns off).
6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. MATRIX 9 computes the determinant and leaves the LU form of A in B. Write down the display.
7. `1 ENTER 1 RCL g B`, `1 ENTER 2 RCL g B`, `2 ENTER 1 RCL g B`, `2 ENTER 2 RCL g B`. Write down the display after each.
8. `RCL MATRIX B`. Write down the display.

Part 2: a Continuous Memory reset, then steps 1 to 8 again with rows (1, 2) and (3, 4): in step 4 press `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`.
- **Question:** which row becomes the pivot when both rows start with the same number. With row 1 as the pivot, B is (1, 2), (1, 1); with row 2, B is (1, 3), (1, −1). Part 2 shows how the calculator stores an LU form whose rows were swapped: the emulator swaps them there, and the real calculator may record the swap differently.
- **Emulator before:** part 1 `1.0000`; B `1.0000`, `2.0000`, `1.0000`, `1.0000`; `b--   2   2`. Part 2 `-2.0000`; B `3.0000`, `4.0000`, `0.3333`, `0.6667`; `b--   2   2`.
- **Measured:**
Part 1
  step 6 `1.0000`
  step 7 `1.0000`, `2.0000`, `1.0000`, `1.0000`
  step 8 `b--   2  2`
Part 2
  step 6.2 `-2.0000`
  step 7.2 `3.0000`, `4.0000`,  `0.3333`, `0.6667`
  step 8.2 `b--   2  2`
  
- **Outcome:** matches. On a tie the first row stays the pivot, and the LU form of swapped rows has the same elements.

#### 60. A 0 on the diagonal of an LU form
Key in matrix A with rows (1, 2) and (3, 4):
1. `2 ENTER 2 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`.
5. `f USER` (the USER annunciator turns off).

Then:

6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. B now holds the LU form of A. Write down the display.
7. `0 ENTER 2 ENTER 2 STO g B`. This stores 0 in row 2, column 2 of B, on the diagonal of the LU form.
8. `RCL MATRIX B`. Write down the display.
9. `1/x`. Write down the display. If it shows an error, press `←`.
10. `RCL MATRIX B`, `f MATRIX 9`. Write down the display.
- **Question:** whether a 0 on the diagonal of an LU form gives Error 0 for its inverse, and 0 for its determinant.
- **Emulator before:** `-2.0000`, `b--   2   2`, `Error 0`, `0.0000`.
- **Measured:** `-2.0000`, `b     2  2`, `b     2  2`, `-0.7500`
- **Outcome:** fixed. Storing an element removes the LU mark, and the matrix is then an ordinary matrix: its inverse and determinant use its elements as they are.

#### 61. Which element sets a zero pivot
Part 1, matrix A with rows (50, 2) and (50, 2):
1. `2 ENTER 2 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `50 STO A`, `2 STO A`, `50 STO A`, `2 STO A`.
5. `f USER` (the USER annunciator turns off).
6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display and the 10 digits.

Part 2: a Continuous Memory reset, then steps 1 to 6 again with rows (2, 50) and (2, 50): in step 4 press `2 STO A`, `50 STO A`, `2 STO A`, `50 STO A`.
- **Question:** the matrix is singular, so its LU form has a zero pivot, which the calculator replaces with a small number. Check 26b found 10⁻¹⁰ times the power of ten of the largest element, but all its elements were equal. In part 1 the zero pivot is in column 2, whose largest element is 2, while the largest element of the matrix is 50: the determinant is 5E−9 if the column sets the power of ten, and 5E−8 if the whole matrix does.
- **Emulator before:** part 1 `5.0000  -09` (`5000000000`); part 2 `2.0000  -09` (`2000000000`).
- **Measured:** part 1 `5.0000  -09` (`5000000000`); part 2 `2.0000  -09` (`2000000000`)
- **Outcome:** matches. The largest element of the pivot's column sets the power of ten.

#### 62. An ill-conditioned matrix, digit by digit
Key in the 3×3 Hilbert matrix, whose element in row i, column j is 1/(i + j − 1). Each fraction is keyed as a division:
1. `3 ENTER 3 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. Row 1: `1 STO A`, `1 ENTER 2 ÷ STO A`, `1 ENTER 3 ÷ STO A`.
5. Row 2: `1 ENTER 2 ÷ STO A`, `1 ENTER 3 ÷ STO A`, `1 ENTER 4 ÷ STO A`.
6. Row 3: `1 ENTER 3 ÷ STO A`, `1 ENTER 4 ÷ STO A`, `1 ENTER 5 ÷ STO A`. The display shows `0.2000`.
7. `f USER` (the USER annunciator turns off).

Then:

8. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display and the 10 digits of the determinant.
9. `RCL MATRIX A`, `1/x`. B now holds the inverse of A. The display shows `b     3   3`.
10. `1 ENTER 1 RCL g B`. Write down the display and the 10 digits.
11. `2 ENTER 2 RCL g B`. Write down the display and the 10 digits.
12. `3 ENTER 3 RCL g B`. Write down the display and the 10 digits.
- **Question:** how close the calculator comes to the exact values: the determinant is 1/2160 = 4.6296296296…E−4, and B(1, 1), B(2, 2) and B(3, 3) are 9, 192 and 180. The emulator sums exactly, which may be more precise than the calculator.
- **Emulator before:** `0.0005` (`4629629590`); `9.0000` (`9000000061`), `192.0000` (`1920000017`), `180.0000` (`1800000015`).
- **Measured:** `0.0005` (`4629629590`);  `9.0000` (`9000000062`), `192.0000` (`1920000017`), `180.0000` (`1800000015`)
- **Outcome:** fixed. The emulator gave `9000000061` for B(1, 1); the matrix arithmetic now follows the firmware's 13-digit working (found with the ROM in a simulator, 2026-12-14) and gives `9000000062`. The determinant and the other two elements still match.

## ∫

#### 63. An error inside ∫'s function
The function is √x, and it counts its calls in R4. Flag 1 is set before the ∫, so the first call changes the sign of x, takes the square root of a negative number (Error 0) and clears flag 1; every later call takes √x.
1. Key in this program: `g P/R`, `f LBL 6`, `1`, `STO + 4`, `R↓`, `g F? 1`, `CHS`, `g CF 1`, `√x`, `g RTN`, then `g P/R` again to leave P/R mode.
2. `g SF 1`.
3. `1 ENTER 4 f ∫ 6`. Write down the display.
4. `←`. Write down the display: the first sample, with its sign changed.
5. `CHS`. X is now positive, so if the `√x` line runs again it gives a correct sample.
6. `R/S`. Write down the display. If `running` still shows after one minute, press `R/S` to stop it, and write down the display.
7. `x⇄y`. Write down the display.
8. `RCL 4`. Write down the display: the number of calls.
- **Question:** whether R/S goes on with the ∫, running the failing line again, as it does with a SOLVE (check 28b). If it does, steps 6 to 8 show the integral 4.6667, its uncertainty and a count above 1, the same as a run without the error. If the ∫ was abandoned, R/S only finishes the first call: step 6 shows the square root of the first sample, and the count is 1.
- **Emulator before:** `Error 0`, `-2.5000`, then `4.6667`, `0.0002`, `15.0000`. Without step 2 the ∫ shows the same three values.
- **Earlier run:** with a function that returned x and divided by 0 on its first call, and `←`, `1`, `R/S` after the error: `Error 0`, then `running` for several minutes. In the emulator the same keys take 4,095 calls, because the keyed-in 1 becomes a wrong sample that keeps the ∫ from converging.
- **Measured:** `Error 0`, `-2.5000`, then `4.6667`, `0.0002`, `15.0000`
- **Outcome:** matches. An error inside ∫'s function keeps the ∫, and R/S runs the failing line again. The earlier run never ended because the keyed-in 1 became a wrong sample.

#### 64. The stopping rule for small and large integrals
In P/R mode: `f LBL 5`, `1`, `STO + 0`, `R↓`, `eˣ`, `EEX 3 CHS`, `×`, `g RTN` (10⁻³·eˣ). Then `f SCI 9`, `0 STO 0`, `0 ENTER 1 f ∫ 5`. Write down the display, then `x⇄y` and the display, then `RCL 0` (the number of samples).
Reset and repeat with `EEX 2 0` in place of `EEX 3 CHS` (10²⁰·eˣ).
- **Question:** check 33 found 63 samples for 10⁵·eˣ. This checks the stopping rule far from that magnitude.
- **Emulator before:** `1.718281-03`, `1.000000-12`, `6.300000 01`; then `1.718281 20`, `1.000000 11`, `6.300000 01`.
- **Measured:** `1.718281-03`, `1.000000-12`, `6.300000 01`;
    then `1.718281 20`, `1.000000 11`, `6.300000 01`
- **Outcome:** matches.

## Follow-ups

Checks 65 to 68 follow up on readings of checks 36 to 41 and 56 that the emulator cannot explain yet.

#### 65. The key after `GTO f`
Check 41 recorded nothing for `GTO f SIN`. This finds what the calculator is still waiting for.
1. `g P/R`. The display shows `000-`.
2. `GTO f SIN`. Write down the display.
3. `√x`. Write down the display.
4. `f CLEAR PRGM`. The display shows `000-` again.
5. `GTO f CHS`. Write down the display.
6. `1`. Write down the display.
7. `g P/R` to leave P/R mode.
- **Question:** in step 3, `001-42,23,11` (DIM A) would mean the `f` stays and `f SIN` starts DIM, which waits for its matrix; `001- 22 11` (GTO A) would mean SIN was ignored and GTO still waits; `001-    11` would mean everything was cancelled. Step 6 asks the same with `f CHS` (MATRIX): `001-42,16, 1` would be MATRIX 1, `001- 22  1` GTO 1.
- **Emulator before:** `001-    23`, `002-    11`; `001-    16`, `002-     1`.
- **Measured:** `000-`; `001-42,23,11`; `000-`; `001-42,16 1`; 
- **Outcome:** fixed. The key cancels GTO and acts as if pressed after `f`: `GTO f SIN √x` records DIM A (`001-42,23,11`) and `GTO f CHS 1` records MATRIX 1 (`001-42,16, 1`).

#### 66. The point of a `.n` register in three fields
Check 40 showed `002-44,40, 3` for `STO + . 3`, without the point, while check 6b in [measurements.md](measurements.md) showed `001-42.21. ,2` for `LBL . 2` with the separators swapped, with the mark. This puts the two side by side.
1. `g P/R`.
2. `f LBL . 2`. Write down the line.
3. `STO + . 3`. Write down the line.
4. `RCL + . 4`. Write down the line.
5. `g P/R` to leave P/R mode.
- **Question:** in each line, look closely at the blank cell just before the last digit: is there a point at its bottom right? Write the line with the point where you see it.
- **Emulator before:** `001-42,21, .2`, `002-44,40, .3`, `003-45,40, .4`.
- **Measured:** `001-42,21, .2`, `002-44,40, .3`, `003-45,40, .4`
- **Outcome:** matches. Three-field lines carry the point on the blank cell before the digit.

#### 67. Digit entry without a typed point
Checks 37 and 38 showed `3`, without a point, while a number is keyed in.
1. `1 2 3 4 5`. Write down the display.
2. `ENTER`.
3. `1 2 EEX`. Write down the display.
4. `ENTER`.
5. `0 . 0 EEX`. Write down the display.
6. `5`. Write down the display.
7. `ENTER`. Write down the display.
- **Question:** whether the thousands separator shows while a number is keyed in (step 1), and whether a mantissa of 0.0 turns into 1 on EEX, as 0 does (check 36).
- **Emulator before:** `12,345.`; `12.      00`; `0.0      00`, `0.0      05`, `0.0000`.
- **Measured:** `12,345`; `12      00`; `1       00`, `1       05`, `100,000.0000`
- **Outcome:** matches the rules fixed in this round (checks 36 to 38): commas group thousands while a number is keyed in, a point shows only if typed, and `0.0` turns into 1 on EEX as `0` does.

#### 68. More 0×0 matrices
Check 56 found that a 0×0 matrix is not always Error 11. After a Continuous Memory reset, matrix B is 0×0. If a step shows an error, press `←` before the next step.
1. `f RESULT C`.
2. `RCL MATRIX B`, `f MATRIX 7` (row norm). Write down the display.
3. `RCL MATRIX B`, `f MATRIX 8` (Frobenius norm). Write down the display.
4. `RCL MATRIX B`, `2`, `×`. Write down the display.
5. `RCL MATRIX B`, `ENTER`, `×`. Write down the display.
6. `RCL MATRIX B`, `ENTER`, `÷`. Write down the display.
7. `RCL MATRIX B`, `f MATRIX 4` (transpose). Write down the display.
- **Question:** whether every operation on a 0×0 matrix works as on an empty matrix, giving a 0×0 result or 0 for a norm.
- **Emulator before:** `Error 11` each time.
- **Measured:** 
  2. `0,0000`
  3. `0,0000`
  4. `C     0  0`
  5. `C     0  0`
  6. `C     0  0`
  7. `b     0  0`

- **Outcome:** fixed. A 0×0 argument is never Error 11 by itself: results are 0×0, the norms are 0 and the determinant is 1. The readings show `0,0000`: the digit separators may still have been swapped from check 40, which changes nothing here.

## Not covered

These need a long program, or an outcome the display does not show:
- SOLVE on the sunrise polynomial (AFH pp. 14–16) and the annuity program with i = 0 (AFH pp. 26–28);
- which x SOLVE leaves when several samples tie, and SST through a SOLVE;
- ∫ after very many samples;
- the USER form of STO/RCL skipping a program line when it wraps to 1,1;
- ŷ,r in Complex mode.
