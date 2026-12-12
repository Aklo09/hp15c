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
- **Outcome:**

#### 36. EEX with a zero mantissa
`0 EEX`, then `5`, then `ENTER`. Write down the display after each of the three.
- **Question:** whether EEX is accepted after a mantissa of 0.
- **Emulator before:** `0.       00`, `0.       05`, `0.0000`.
- **Measured:** `1       00`, `1       05`, `100,000.0000`
- **Outcome:**

#### 37. Does MEM end digit entry?
`1 2`, hold `g MEM` and release it, then `3`, then `+`. Write down the MEM display, then the display after `3` and after `+`.
- **Question:** whether MEM ends the entry of 12, so that 3 starts a new number.
- **Emulator before:** `19 46  0-0`, `3.`, `15.0000`.
- **Measured:** `19 46  0-0`, `3`,  `15.0000`
- **Note:** after pressing `3` there is no dot on display
- **Outcome:**

#### 38. Does P/R end digit entry?
`1 2`, `g P/R`, `g P/R`, then `3`, then `+`. Write down the display after the second `g P/R`, after `3` and after `+`.
- **Question:** whether going to P/R mode and back ends the entry of 12.
- **Emulator before:** `12.0000`, `3.`, `15.0000`.
- **Measured:** `12.0000`, `3`, `15.0000`
- **Note:** again `3` without dot
- **Outcome:**

#### 39. MEM with a one-digit `uu`
`5 6 f DIM (i)`, then hold `g MEM`. Write down the display exactly, counting the spaces, and whether the `9` is in the first or the second of its two positions.
- **Question:** whether a one-digit `uu` is right-aligned like `dd` (check 11b).
- **Emulator before:** `56  9  0-0`, with the 9 in the second position.
- **Measured:** `56  9  0-0`
- **Note:** "56 two spaces 9 two spaces 0-0"
- **Outcome:**

#### 40. Program lines with a `.n` register
In P/R mode: `STO . 3`, then `STO + . 3`. Write down the line shown after each, counting the spaces.
Then swap the digit separators: press `g P/R` to leave P/R mode, turn the calculator off, hold ON, press `.`, release ON. Press `g P/R`, then `GTO CHS 0 0 1`, and write down the line. Press `SST` and write down the line. Swap the separators back the same way.
- **Question:** the layout of a decimal register in two and three fields, normal and swapped.
- **Emulator before:** `001- 44  .3`, `002-44,40, .3`; swapped `001- 44  ,3`, `002-44.40. ,3`.
- **Measured:** `001-  44 .3`, `002-44,40, 3`; swapped `001-  44 ,3`, `002-44.40. 3`
- **Note:** mismatches in spaces and dots
- **Outcome:**

## A key that does not fit an instruction

#### 41. A key after the `f` inside an instruction
In P/R mode: `GTO f SIN`. Write down the line shown.
- **Question:** whether the SIN cancels GTO and is recorded, as it is without the `f` (check 31b).
- **Emulator before:** `001-    23`.
- **Measured:** `000-`
- **Outcome:**

#### 42. A second `.` after STO
`5 STO . .`, then `2`, then `ENTER`. Write down the display after each of the three.
- **Question:** whether the second `.` cancels STO and continues the entry of 5.
- **Emulator before:** `5.`, `5.2`, `5.2000`.
- **Measured:** `5.`, `5.2`, `5.2000`
- **Outcome:**

#### 43. GTO followed by R/S
In P/R mode: `f LBL A`, `7`, `g RTN`. Then `g RTN` (back to line 000), `GTO R/S`. Write down the display.
- **Question:** whether R/S cancels GTO and then starts the program.
- **Emulator before:** `7.0000`.
- **Measured:** `005-    31`
- **Outcome:**

## Programming

#### 44. Does a program edit clear pending returns?
In P/R mode: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. The program stops inside subroutine 1 with one return pending; when it goes on, `2` ends the subroutine and the return to line 003 gives `9`.
1. Without an edit: `f A` (it stops at `1.0000`), `g P/R` and write down the line, `g P/R`, `R/S`. Write down the display.
2. Reset and key in the program again. With an edit: `f A`, `g P/R` and write down the line, `ENTER` (this inserts a line), `g BST` (back to the line written down), `g P/R`, `R/S`. Write down the display.
- **Question:** whether the inserted line clears the pending return, so that the program ends at `2` and never reaches `9`.
- **Emulator before:** without the edit `008-     2`, then `9.0000`; with the edit `008-     2`, then `2.0000` (the edit clears it).
- **Measured:** without the edit `008-     2`, then `9.0000`; with the edit `008-     2`, then `2.0000`
- **Outcome:**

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
- **Outcome:**

## Statistics

#### 46. RCL Σ+ and LASTx
`3 ENTER 4 Σ+`, `7 √x`, `RCL Σ+`, `g LSTx`. Write down the display after `√x`, after `RCL Σ+` and after `g LSTx`.
- **Question:** whether RCL Σ+ leaves LASTx alone (7 if it does).
- **Emulator before:** `2.6458`, `4.0000`, `7.0000`.
- **Measured:**  `2.6458`, `4.0000`, `7.0000`
- **Outcome:**

#### 47. RCL Σ+ with a matrix descriptor in R3 or R5
`2 ENTER 2 f DIM A`, `RCL MATRIX A`, `STO 3`, `RCL Σ+`. Write down the display. Reset, then the same with `STO 5` in place of `STO 3`.
- **Question:** which error, if any.
- **Emulator before:** `Error 1` both times.
- **Measured:** `Error 1` both times
- **Outcome:**

## Complex mode

#### 48. (i) outside Complex mode
`5`, hold `f (i)`. Write down the display.
- **Emulator before:** `Error 3`.
- **Measured:** `Error 3`
- **Outcome:**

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
- **Outcome:**

#### 50. x̄ after CLx in Complex mode
`1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `5 ENTER 6 f I`, `g CLx`, `g x̄`. Write down X and its imaginary part. Then `x⇄y`, and write down both again.
- **Question:** which imaginary parts x̄ leaves after CLx.
- **Emulator before:** `3.0000` with imaginary `6.0000`, then `2.0000` with imaginary `6.0000`.
- **Measured:** Re: `3.0000` Im: `6.0000`, Re: `2.0000` Im: `6.0000`
- **Outcome:**

#### 51. CLEAR Σ in Complex mode
`1 ENTER 2 Σ+`, `5 ENTER 6 f I`, `f CLEAR Σ`. Write down X and its imaginary part. Then `x⇄y`, and write down both again.
- **Question:** whether CLEAR Σ zeroes the imaginary stack too.
- **Emulator before:** `0.0000` with imaginary `0.0000`, twice.
- **Measured:** Re: `0.0000` Im: `6.0000`, then Re: `0.0000` Im: `0.0000`
- **Outcome:**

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
- **Outcome:**

#### 53. USER-mode STO (i) with a number in I
`5 STO I`, `1 STO 0`, `STO 1`, `f USER`, `7 STO (i)`, `f USER`. Then `RCL 5`, `RCL 0`, `RCL 1`, writing down each.
- **Question:** whether STO (i) in USER mode acts on R5 without moving R0 and R1 on.
- **Emulator before:** `7.0000`, `1.0000`, `1.0000`.
- **Measured:** `7.0000`, `1.0000`, `1.0000`
- **Outcome:**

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
- **Outcome:**

#### 55. x=y with a descriptor and a number
In P/R mode: `f LBL 1`, `g TEST 5`, `g RTN`, `9`, `g RTN`. When the test is true the program stops at once; when it is false it shows 9.
Then `0 ENTER`, `RCL MATRIX A`, `GSB 1`. Write down the display. Then `RCL MATRIX A`, `ENTER`, `GSB 1`, and write down the display.
- **Question:** whether a descriptor ever equals a number (the second run compares A with A).
- **Emulator before:** `9.0000`, then `A     0   0`.
- **Measured:**`9.0000`, then `A     0   0`
- **Outcome:**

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
- **Outcome:**

#### 57. Zero divided by a matrix
`2 ENTER 2 f DIM A`, `0 STO MATRIX A`, `2 ENTER 1 ENTER 1 STO g A`, `4 ENTER 2 ENTER 2 STO g A`, `f RESULT B`, `0`, `RCL MATRIX A`, `÷`. Write down the display. Then `1 ENTER 1 RCL g B` and `2 ENTER 2 RCL g B`, writing down each.
- **Emulator before:** `b     2   2`, `0.0000`, `0.0000`.
- **Measured:** `b     2  2`, `0.0000`, `0.0000`
- **Outcome:**

#### 58. A matrix divided by itself
Matrix A as rows (1, 2) and (3, 4): `2 ENTER 2 f DIM A`, `f MATRIX 1`, `f USER`, `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`, `f USER`.
Then `f RESULT B`, `RCL MATRIX A`, `ENTER`, `÷`. Write down the display. Then the four elements of B: `1 ENTER 1 RCL g B`, `1 ENTER 2 RCL g B`, `2 ENTER 1 RCL g B`, `2 ENTER 2 RCL g B`, holding `f CLEAR PREFIX` for the 10 digits of any that is not exactly 0 or 1. Then `RCL MATRIX A`, and write down the display.
- **Question:** whether B is the identity and A then holds its LU form (`A--`).
- **Emulator before:** `b     2   2`; `1.0000`, `0.0000`, `1.5000  -10`, `1.0000`; `A--   2   2`.
- **Measured:** (not measured, istructions not clear)
- **Outcome:**

#### 59. Pivoting on a tie
Matrix A as rows (1, 2) and (1, 3): the first line of check 58, storing `1`, `2`, `1`, `3`. Then `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display (the determinant), then the four elements of B as in check 58.
Reset and repeat with rows (1, 2) and (3, 4).
- **Question:** which row becomes the pivot when both rows have the same first element. B holds the LU form, so its elements show which row was taken: with rows (1, 2) and (3, 4) the emulator takes row 2. The real calculator may code the row interchanges into the elements differently.
- **Emulator before:** rows (1, 2), (1, 3): `1.0000`; B `1.0000`, `2.0000`, `1.0000`, `1.0000`. Rows (1, 2), (3, 4): `-2.0000`; B `3.0000`, `4.0000`, `0.3333`, `0.6667`.
- **Measured:** (not measured, istructions not clear)
- **Outcome:**

#### 60. A 0 on the diagonal of an LU form
Matrix A as rows (1, 2) and (3, 4): the first line of check 58. Then `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9` (B now holds the LU form). `0 ENTER 2 ENTER 2 STO g B`. Then `RCL MATRIX B`, `1/x`, and write down the display. Press `←`, then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.
- **Emulator before:** `Error 0`, then `0.0000`.
- **Measured:** (not measured, istructions not clear)
- **Outcome:**

#### 61. Which element sets a zero pivot
Matrix A as rows (50, 2) and (50, 2): the first line of check 58, storing `50`, `2`, `50`, `2`. Then `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display and the 10 digits.
Reset and repeat with rows (2, 50) and (2, 50).
- **Question:** check 26b found that a zero pivot becomes 10⁻¹⁰ times the power of ten of the largest element, but all elements were equal there. In the first matrix the zero pivot is in column 2, whose largest element is 2, while the matrix's largest is 50: the determinant is 5E−9 if the column sets the power of ten, and 5E−8 if the whole matrix does.
- **Emulator before:** `5.0000  -09` (`5000000000`), then `2.0000  -09` (`2000000000`).
- **Measured:** (not measured, istructions not clear)
- **Outcome:**

#### 62. An ill-conditioned matrix, digit by digit
The 3×3 Hilbert matrix, whose element in row i, column j is 1/(i + j − 1): `3 ENTER 3 f DIM A`, `f MATRIX 1`, `f USER`, then store the nine elements with `STO A`: `1`, `2 f 1/x`, `3 f 1/x`, `2 f 1/x`, `3 f 1/x`, `4 f 1/x`, `3 f 1/x`, `4 f 1/x`, `5 f 1/x`, then `f USER`. In USER mode the plain `1/x` key calls label E, so the reciprocal is `f 1/x`.
Then `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`, and write down the 10 digits of the determinant (exactly 1/2160 = 4.6296296296…E−4). Then `RCL MATRIX A`, `1/x` (B is the inverse), and write down the 10 digits of B(1, 1), B(2, 2) and B(3, 3) with `RCL g B` (exactly 9, 192 and 180).
- **Question:** the emulator sums exactly, which may be more precise than the calculator.
- **Emulator before:** determinant `4629629590`; B(1, 1) `9000000061`, B(2, 2) `1920000017`, B(3, 3) `1800000015`.
- **Measured:** (not measured, istructions not clear)
- **Outcome:**

## ∫

#### 63. An error inside ∫'s function
In P/R mode: `f LBL 0`, `g F? 1`, `g RTN`, `g SF 1`, `0`, `1/x`, `g RTN`. The function returns x, except at the first call, which divides by 0 and sets flag 1.
Then `0 ENTER 1 f ∫ 0`. Write down the display. Then `←`, `1`, `R/S`, and write down the display. Then `x⇄y`, and write down the display.
- **Question:** whether R/S goes on with the ∫, as it does with a SOLVE (check 28b). If the ∫ was abandoned, R/S shows `1.0000` (1/1) and stops.
- **Emulator before:** `Error 0`, then `0.5001`, then `0.0001` (the ∫ goes on).
- **Measured:** `Error 0`,  the fuction does not terminate after several minutes
- **Outcome:**

#### 64. The stopping rule for small and large integrals
In P/R mode: `f LBL 5`, `1`, `STO + 0`, `R↓`, `eˣ`, `EEX 3 CHS`, `×`, `g RTN` (10⁻³·eˣ). Then `f SCI 9`, `0 STO 0`, `0 ENTER 1 f ∫ 5`. Write down the display, then `x⇄y` and the display, then `RCL 0` (the number of samples).
Reset and repeat with `EEX 2 0` in place of `EEX 3 CHS` (10²⁰·eˣ).
- **Question:** check 33 found 63 samples for 10⁵·eˣ. This checks the stopping rule far from that magnitude.
- **Emulator before:** `1.718281-03`, `1.000000-12`, `6.300000 01`; then `1.718281 20`, `1.000000 11`, `6.300000 01`.
- **Measured:** `1.718281-03`, `1.000000-12`, `6.300000 01`;
    then `1.718281 20`, `1.000000 11`, `6.300000 01`
- **Outcome:**

## Not covered

These need a long program, or an outcome the display does not show:
- SOLVE on the sunrise polynomial (AFH pp. 14–16) and the annuity program with i = 0 (AFH pp. 26–28);
- which x SOLVE leaves when several samples tie, and SST through a SOLVE;
- ∫ after very many samples;
- the USER form of STO/RCL skipping a program line when it wraps to 1,1;
- ŷ,r in Complex mode.
