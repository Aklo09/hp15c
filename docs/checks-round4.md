# Checks, round 4

Keystroke checks for an original HP-15C, for the rules that [open-issues.md](open-issues.md) still lists as inferred or unchecked. Rounds 1 and 2 are in [measurements.md](measurements.md) and round 3 in [checks-round3.md](checks-round3.md); the numbers here continue from check 68.

Start every check with a Continuous Memory reset, as [measurements.md](measurements.md) describes under "How to run a check": turn the calculator off, hold ON, hold −, release ON, release −, then press ← to clear `Pr Error`.

Keys are written as printed on the calculator. A gold or blue function is its prefix and then its name: `f LBL` is the gold LBL above SST, `g RTN` the blue RTN below GSB. Where a step leaves out an `f` that the calculator does not need, it says which key to press, for example "`STO I` (STO, then the TAN key)".

"In P/R mode" means: press `g P/R` (the display shows `000-`), key in the lines, then press `g P/R` again to leave P/R mode.

To read the imaginary part of X, press `f Re⇄Im`, read the display, then press `f Re⇄Im` again to swap back. To read "the 10 digits" of a number, hold `f CLEAR PREFIX`, write down the 10 digits it shows, and release it.

Each check has three parts:
- **Emulator before:** what the emulator shows today, for comparison.
- **Measured:** fill in your readings.
- **Outcome:** filled in after the run.

## Digit entry

#### 69. EEX with other zero mantissas
1. `.`, then `EEX`. Write down the display.
2. `5`, then `ENTER`. Write down the display after each.
3. `0 0`, then `EEX`. Write down the display.
4. `5`, then `ENTER`. Write down the display after each.
5. `0`, `CHS`, then `EEX`. Write down the display.
6. `5`, then `ENTER`. Write down the display after each.
- **Question:** checks 36 and 67 found that `0 EEX` and `0.0 EEX` turn the mantissa into 1. This checks a lone `.`, two zeros, and a zero with a minus sign.
- **Emulator before:** `1       00`; `1       05`, `100,000.0000`; `1       00`; `1       05`, `100,000.0000`; `-1       00`; `-1       05`, `-100,000.0000`.
- **Measured:** 
  1. `1       00`; 
  2. `1       05`; `100,000.0000`; 
  3. `1       00`;  
  4. `1       05`; `1       00`; 
  5. `1       00`; 
  6. `1       00`; 
- **Outcome:**

## Program lines

#### 70. RCL, GTO and GSB with a `.n` register or label
1. `g P/R`. The display shows `000-`.
2. `RCL . 1`. Write down the line.
3. `GTO . 2`. Write down the line.
4. `GSB . 4`. Write down the line.
5. `g P/R` to leave P/R mode.
- **Question:** check 40 found `001-  44 .3` for `STO . 3`: the point sits on the blank cell between the two fields. This checks the other two-field lines with a `.n`.
- **Emulator before:** `001-  45 .1`, `002-  22 .2`, `003-  32 .4`.
- **Measured:**
  2. `001-  45 .1`
  3. `002-  22 .2`
  4. `003-  32 .4`
- **Outcome:**

## A key after the `f` inside an instruction

#### 71. STO, RCL and GSB followed by `f` and a key that does not fit
1. `g P/R`. The display shows `000-`.
2. `STO f 1`. Write down the line.
3. `RCL f Σ+`. Write down the line.
4. `GSB f 4`. Write down the display.
5. `5`. Write down the line.
6. `g P/R` to leave P/R mode.
- **Question:** check 65 found that after `GTO f`, a key that does not fit acts as if pressed right after the `f`: `GTO f SIN` starts DIM. If STO, RCL and GSB do the same, step 2 records →R (`f 1`), step 3 records L.R. (`f Σ+`), and step 4 records nothing yet, because `f 4` is x⇄, which waits for its register; step 5 then records x⇄ 5.
- **Emulator before:** `001- 42  1`, `002- 42 49`, `002- 42 49` (nothing new), `003-42, 4, 5`.
- **Measured:**
  2. `001- 42  1`
  3. `002- 42 49`
  4. `002- 42 49`
  5. `003-42, 4, 5`
- **Outcome:**

## SOLVE

#### 72. SST through a SOLVE
1. Key in this program: `g P/R`, `f LBL 5`, `f SOLVE 6`, `g RTN`, `f LBL 6`, `g x²`, `4`, `−`, `g RTN`, then `g P/R` again to leave P/R mode. The function is x² − 4, with roots at 2 and −2.
2. `1 ENTER 3`. These are the two estimates.
3. `GTO 5`. The display shows `3.0000`.
4. Press `SST` eight times. Each time, write down the line shown while you hold SST, and the display after you release it.
5. `R/S`. Write down the display.
- **Question:** what SST does on a SOLVE line, and on the RTN that hands a value back to the search.
- **Emulator before:** the emulator does not model the display while a key is held, so the lines below are the ones it runs. On a SOLVE line, SST starts the search and stops before the first line of the first call, with the first estimate in X. On the function's RTN, it lets the search take its step and stops before the first line of the next call.

  | SST | Line it runs | Display after release |
  |---|---|---|
  | 1 | `001-42,21, 5` | `3.0000` |
  | 2 | `002-42,10, 6` | `1.0000` |
  | 3 | `004-42,21, 6` | `1.0000` |
  | 4 | `005- 43 11` | `1.0000` |
  | 5 | `006-     4` | `4.0000` |
  | 6 | `007-    30` | `-3.0000` |
  | 7 | `008- 43 32` | `3.0000` |
  | 8 | `004-42,21, 6` | `3.0000` |

  `R/S` then shows `2.0000`.
- **Measured:**
  | SST | Line it runs | Display after release |
  |---|---|---|
  | 1 | `001-42,21, 5` | `3.0000`  |
  | 2 | `002-42,10, 6` | `1.0000`  |
  | 3 | `005- 43 11`   | `1.0000`  |
  | 4 | `006-     4`   | `4`       |
  | 5 | `007-    30`   | `-3.0000` |
  | 6 | `008- 43 32`   | `3.0000`  |
  | 7 | `004-42,21, 6` | `3.0000`  |
  | 8 | `005- 43 11`   | `9.0000`  |

- **Outcome:**

#### 73. Error 8 when every sample has the same value
1. Key in this program: `g P/R`, `f LBL 7`, `1`, `g RTN`, then `g P/R` again. The function is the constant 1, so SOLVE finds no root.
2. `1 ENTER 2 f SOLVE 7`. Write down the display. It takes a few seconds.
3. `←`. Write down the display (X).
4. `R↓`. Write down the display (Y).
5. `R↓`. Write down the display (Z).
- **Question:** which x SOLVE leaves after Error 8 when no sample is better than another.
- **Emulator before:** `Error 8`, `1.0000`, `1,118,482.000`, `1.0000`.
- **Measured:** `Error 8`, `1.0000`, `-124,999.0004`, `1.0000`
- **Outcome:**

#### 74. The sunrise polynomial
The Advanced Functions Handbook, pp. 14–16. The emulator's search differs from the calculator's here.
1. Key in this program: `g P/R`, `f LBL A`, `RCL 4`, `×`, `RCL 3`, `+`, `×`, `RCL 2`, `+`, `×`, `RCL 1`, `+`, `×`, `RCL 0`, `+`, `g RTN`, then `g P/R` again.
2. Store the five coefficients:
   - `4.2725 EEX CHS 8`, `STO 4`;
   - `1.9931 CHS EEX CHS 5`, `STO 3`;
   - `1.0229 EEX CHS 3`, `STO 2`;
   - `3.768 EEX CHS 1`, `STO 1`;
   - `2.8806 CHS`, `STO 0`.
3. `1 ENTER 32 f SOLVE A`. Write down the display. Then `R↓` and `R↓`, writing down the display after each.
4. `1000 ENTER 1100 f SOLVE A`. Write down the display. If it shows `Error 8`, press `←`. Write down the display, then `R↓` and `R↓`, writing down the display after each.
- **Question:** the Handbook shows the root `7.5137` in step 3, and in step 4 `Error 8`, then `278.4497`, `276.7942` and `7.8948`. The emulator finds 7.5137 in step 4 too.
- **Emulator before:** step 3 `7.5137`, `7.5137`, `0.0000`; step 4 `7.5137`, `7.5137`, `0.0000`.
- **Measured:** `7.5137`, `7.5137`, `0.0000`; step 4 (`Error 8`) `278.44.97`, `276.7942`, `7.8948`
- **Outcome:**

## ∫

#### 75. An integral that needs many samples
The function steps from 0 to 1 at x = 0.5, which the ∫ method converges on slowly. It counts its calls in R4.
1. Key in this program: `g P/R`, `f LBL 8`, `1`, `STO + 4`, `R↓`, `2`, `×`, `g INT`, `g RTN`, then `g P/R` again.
2. `0 ENTER 1 f ∫ 8`. This may run for 10 to 20 minutes. Write down how long it took, and the display.
3. `x⇄y`. Write down the display.
4. `RCL 4`. Write down the display: the number of calls.

Part 2 is optional and runs for hours; skip it unless the calculator can be left alone. A Continuous Memory reset, then steps 1 to 4 with `f SCI 9` pressed before step 2. If you stop it with `R/S`, write down the time, the display and `RCL 4`.
- **Question:** how many samples the calculator takes when the integral converges slowly, and whether it stops on its own after very many. The emulator stops after 16 iterations, 65,535 samples, whatever the result.
- **Emulator before:** part 1 `0.5001`, `0.0001`, `4,095.0000`; part 2 `5.000070-01`, `1.130780-07`, `6.553500 04` (the 65,535-sample limit).
- **Measured:** part 1: about 1h 20min, `0.5001`, `0.0001`, `4,095.0000`; part 2 not run
- **Outcome:**

## Matrices

#### 76. Writes that clear the LU form
Check 60 found that `STO g` into an element clears the LU form of its matrix. This checks the other ways to write an element, and a write of the value already there.

Key in matrix A with rows (1, 2) and (3, 4), and its LU form in B:
1. `2 ENTER 2 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`.
5. `f USER` (the USER annunciator turns off).
6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. The display shows `-2.0000`, and B holds the LU form.
7. `RCL MATRIX B`. The display shows `b--   2   2`.
8. `1 ENTER 1 RCL g B`. The display shows `3.0000`: B(1, 1) is 3. R0 and R1 are both 1, so `STO B` writes B(1, 1).

Each part below writes B(1, 1) and then looks at the descriptor. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

9. `3 STO B` (the same value). Then `RCL MATRIX B`, and write down the display.
10. `0 STO + B` (adds 0). Then `RCL MATRIX B`, and write down the display.
11. `3 f x⇄ B` (exchanges X with B(1, 1), both 3). Then `RCL MATRIX B`, and write down the display.
12. `f ISG B` (B(1, 1) becomes 4). Then `RCL MATRIX B`, and write down the display.
13. `f USER`, `3 STO B`, `f USER` (a USER-mode STO, which also moves R1 on). Then `RCL MATRIX B`, `RCL 0`, `RCL 1`, writing down the display after each.
- **Question:** whether each write clears the LU form, shown as `b` without the two dashes.
- **Emulator before:** `b     2   2` in each of steps 9 to 13; then `1.0000`, `2.0000`.
- **Measured:** 
  9:  `b--   2  2`
  10: `b--   2  2`
  11: `b--   2  2`
  12: `b--   2  2`
  13: `b--   2  2`, `1.0000`, `2.0000`
- **Outcome:**

#### 77. More 0×0 operations
Checks 56 and 68 found that a 0×0 matrix works as an empty matrix. After the reset every matrix is 0×0. First press `f RESULT C`. Then key each row, write down the display, and press `←` before the next row if the display shows an error.

| Keys | Emulator before | Measured |
|---|---|---|
| `RCL MATRIX B`, `ENTER`, `f MATRIX 5`          | `C     0   0` | `C     0   0` |
| `RCL MATRIX B`, `ENTER`, `ENTER`, `f MATRIX 6` | `C     0   0` | `C     0   0` |
| `RCL MATRIX B`, `f Py,x`                       | `b     0   0` | `b     0   0` |
| `RCL MATRIX B`, `g Cy,x`                       | `b     0   0` | `b     0   0` |
| `RCL MATRIX B`, `f MATRIX 2`                   | `b     0   0` | `b     0   0` |
| `RCL MATRIX B`, `f MATRIX 3`                   | `b     0   0` | `b     0   0` |
| `RCL MATRIX B`, `CHS`                          | `b     0   0` | `b     0   0` |
| `RCL MATRIX B`, `5`, `÷`                       | `C     0   0` | `C     0   0` |
| `5`, `RCL MATRIX B`, `÷`                       | `C     0   0` | `C     0   0` |
| `5`, `RCL MATRIX B`, `×`                       | `C     0   0` | `C     0   0` |
| `RCL MATRIX B`, `3`, `−`                       | `C     0   0` | `C     0   0` |
| `3`, `RCL MATRIX B`, `−`                       | `C     0   0` | `C     0   0` |

- **Question:** whether the operations checks 56 and 68 did not try also treat a 0×0 matrix as empty.
- **Outcome:**

#### 78. A USER-mode RCL (i) with a number in I
1. `5 STO I` (STO, then the TAN key).
2. `7 STO 5`.
3. `1 STO 0`, then `STO 1`.
4. `f USER` (the USER annunciator turns on).
5. `RCL (i)` (RCL, then the COS key). Write down the display.
6. `f USER` (the USER annunciator turns off).
7. `RCL 0`, then `RCL 1`. Write down the display after each.
- **Question:** check 53 found that a USER-mode `STO (i)` with a number in I stores into R5 and leaves R0 and R1 alone. This checks RCL.
- **Emulator before:** `7.0000`, `1.0000`, `1.0000`.
- **Measured:** `7.0000`, `1.0000`, `1.0000`
- **Outcome:**

#### 79. `STO g (i)` and `RCL g (i)` with a descriptor in I
1. `2 ENTER 2 f DIM A`.
2. `RCL MATRIX A`, then `STO I` (STO, then the TAN key). I now holds the descriptor of A.

Then each of these, pressing `←` after each:

3. `RCL MATRIX A`, `ENTER`, `1 ENTER 1 STO g (i)` (the descriptor is the value stored). Write down the display.
4. `7 ENTER`, `RCL MATRIX A`, `1 STO g (i)` (the descriptor is the row). Write down the display.
5. `1 ENTER`, `RCL MATRIX A`, `RCL g (i)` (the descriptor is the column). Write down the display.
- **Question:** check 54 found that with a number in I these accept descriptors. With a descriptor in I they act on matrix A, where a descriptor cannot be an element, a row or a column.
- **Emulator before:** `Error 1` each time.
- **Measured:** `Error 1` each time
- **Outcome:**

## Complex mode

#### 80. Division by zero in Complex mode
1. `g SF 8`. The C annunciator turns on.
2. `0`, then `1/x`. Write down the display. Press `←`.
3. `1 ENTER 0 ÷`. Write down the display.
- **Emulator before:** `Error 0`, `Error 0`.
- **Measured:**`Error 0`, `Error 0`
- **Outcome:**

#### 81. ŷ,r in Complex mode
1. `1 ENTER 2 Σ+`, then `3 ENTER 5 Σ+`. Two points: y = 1 at x = 2, and y = 3 at x = 5.
2. `9 f Re⇄Im`. X is now 0 + 9i, and Complex mode is on.
3. `ENTER`, then `7`. Y is 0 + 9i and X is 7.
4. `f ŷ,r`. Write down X and its imaginary part.
5. `R↓`. Write down X and its imaginary part (this was Y).
6. `R↓`. Write down X and its imaginary part (this was Z).
- **Question:** ŷ,r puts two results on the stack. The emulator lifts the imaginary stack once and zeroes the imaginary parts of X and Y, so the 9i of Y moves up to Z.
- **Emulator before:** `4.3333` with imaginary `0.0000`; `1.0000` with imaginary `0.0000`; `0.0000` with imaginary `9.0000`.
- **Measured:** `4.3333`, `0.0000`; `1.0000`, `0.0000`; `0.0000`, `9.0000`
- **Outcome:**

## Follow-ups

#### 82. EEX after `0 0` and after `0 CHS`
Steps 3 to 6 of check 69 again, from a Continuous Memory reset. Press each key in the table in order, and write down the display after each one.

| Key | Emulator before | Measured |
|---|---|---|
| `0`     | `0`             | `0` |
| `0`     | `0`             | `00` |
| `EEX`   | `1       00`    | `1       00` |
| `5`     | `1       05`    | `1       05` |
| `ENTER` | `100,000.0000`  | `100,000.0000` |
| `0`     | `0`             | `0` |
| `CHS`   | `-0`            | `0` |
| `EEX`   | `-1       00`   | `1       00` |
| `5`     | `-1       05`   | `1       05` |
| `ENTER` | `-100,000.0000` | `100,000.0000` |

- **Question:** check 69 found that `0 CHS EEX` shows `1       00`, without the minus sign. Its readings after the two ENTERs were `1       00`, which ENTER cannot show, because it ends the entry and shows the number as `100,000.0000` does.
- **Outcome:**

#### 83. R/S after SST through a SOLVE
Check 72 again, to read the display after `R/S`.
1. Key in this program: `g P/R`, `f LBL 5`, `f SOLVE 6`, `g RTN`, `f LBL 6`, `g x²`, `4`, `−`, `g RTN`, then `g P/R` again to leave P/R mode.
2. `1 ENTER 3`.
3. `GTO 5`. The display shows `3.0000`.
4. Press `SST` eight times. After the eighth, the display shows `9.0000`, as in check 72.
5. `R/S`. Write down the display.
- **Question:** which root SOLVE finds when R/S takes over from SST partway through the search.
- **Emulator before:** `2.0000`.
- **Measured:** `2.0000`
- **Outcome:**

#### 84. The 10 digits of a negative number
Reported by the user on 2026-12-13, outside the planned checks.
1. Key in a negative number, so X is negative.
2. Hold `f CLEAR PREFIX` and read the display.
- **Question:** whether the 10 digits shown while CLEAR PREFIX is held include the minus sign.
- **Emulator before:** the 10 digits are not shown while the key is held (`Calculator::mantissa_digits` gives them without a sign, but neither the core's display nor the app shows them).
- **Measured:** the digits only, without a sign.
- **Outcome:** recorded for the held-key change. `mantissa_digits` already gives the digits without a sign.

#### 85. Does an ordinary key act when pressed or when released?
Reported by the user on 2026-12-13, outside the planned checks.
1. `5 ENTER 4`.
2. Press and hold `+`, and read the display before releasing it.
- **Question:** whether an ordinary key acts on key-down or on release (issue #41).
- **Emulator before:** no notion of a held key; `press` is a whole keystroke.
- **Measured:** `9.0000` while `+` is still held, so `+` acts on key-down.
- **Outcome:** recorded for issue #41.

#### 86. The display while a matrix letter is held after a USER-mode STO
Asked on 2026-12-13 for issue #41.
1. `2 ENTER 3`, then `f DIM` and the `√x` key (A), to dimension A to 2×3.
2. `f MATRIX 1` (f, CHS, 1).
3. `f USER`.
4. `7`, then `STO`, then press and hold the `√x` key (A).
- **Question:** the exact text shown while the letter is held (Owner's Handbook p. 144).
- **Emulator before:** no notion of a held key; `STO A` stores at once.
- **Measured:** `A  1,1` (as typed by the user: A, two blanks, `1,1`). After about 3 seconds, still holding, the display shows `null`.
- **Outcome:** recorded for issue #41.

#### 87. BST held in Run mode
Asked on 2026-12-13 for issue #41.
1. With a program in memory and stopped, in Run mode, press and hold `g BST`.
- **Question:** whether a held BST shows a program line, as a held SST does (Owner's Handbook p. 83 says only that BST works in Run mode and does not execute).
- **Emulator before:** BST moves back one line and the display keeps showing X.
- **Measured:** holding BST shows the previous program line, like SST does.
- **Outcome:** recorded for issue #41.

## Not covered

- The annuity program of the Advanced Functions Handbook (pp. 26–28) with i = 0: about 100 lines to key in.
- A USER-mode STO or RCL of a matrix element that wraps to row 1, column 1 inside a program, which skips the next line.
- What the display shows while a key is held, beyond the lines of check 72.
