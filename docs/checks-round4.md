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
- **Outcome:** fixed. Steps 1 to 3 match. Step 5 differed: `0 CHS EEX` shows `1       00`, without the minus sign. Check 82 repeats steps 3 to 6 with a reading after each key.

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
- **Outcome:** matches.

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
- **Outcome:** matches.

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

- **Outcome:** fixed; it differed in two ways.
  - SST on the SOLVE line stops after the function's LBL line, so the next SST shows line 005. SST on the function's RTN stops before the LBL line, so the next SST shows line 004.
  - SST on a digit line leaves digit entry open: the display shows `4`, not `4.0000`.

#### 73. Error 8 when every sample has the same value
1. Key in this program: `g P/R`, `f LBL 7`, `1`, `g RTN`, then `g P/R` again. The function is the constant 1, so SOLVE finds no root.
2. `1 ENTER 2 f SOLVE 7`. Write down the display. It takes a few seconds.
3. `←`. Write down the display (X).
4. `R↓`. Write down the display (Y).
5. `R↓`. Write down the display (Z).
- **Question:** which x SOLVE leaves after Error 8 when no sample is better than another.
- **Emulator before:** `Error 8`, `1.0000`, `1,118,482.000`, `1.0000`.
- **Measured:** `Error 8`, `1.0000`, `-124,999.0004`, `1.0000`
- **Outcome:** differs; not fixed. The emulator's SOLVE search is its own design, not HP's ([open-issues.md](open-issues.md)). X and Z match, but Y is `-124,999.0004`, where the emulator has `1,118,482.000`: after samples that all have the same value, the calculator's search steps differently.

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
- **Measured:** `7.5137`, `7.5137`, `0.0000`; step 4 (`Error 8`) `278.4497`, `276.7942`, `7.8948`
- **Outcome:** differs; not fixed. The emulator's SOLVE search is its own design, not HP's ([open-issues.md](open-issues.md)). Step 3 matches. Step 4 gives `Error 8`, `278.4497`, `276.7942` and `7.8948`, as the Handbook shows; the emulator finds the root 7.5137.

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
- **Outcome:** part 1 matches; it took about 1 h 20 min. Part 2 was not run, so the 65,535-sample limit stays unverified.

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
8. `1 ENTER 1 RCL g B`. The display shows `3.0000`: B(1, 1) is 3. Step 8 ends here, with nothing stored. (R0 and R1 are now both 1, so the `STO B` in the parts below writes B(1, 1).)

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
- **Outcome:** fixed. None of these writes clears the LU form, although `STO g` in check 60 did. Check 90 asks what sets them apart. R0 and R1 in step 13 match.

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
- **Outcome:** matches.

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
- **Outcome:** matches.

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
- **Outcome:** matches.

## Complex mode

#### 80. Division by zero in Complex mode
1. `g SF 8`. The C annunciator turns on.
2. `0`, then `1/x`. Write down the display. Press `←`.
3. `1 ENTER 0 ÷`. Write down the display.
- **Emulator before:** `Error 0`, `Error 0`.
- **Measured:**`Error 0`, `Error 0`
- **Outcome:** matches.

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
- **Outcome:** matches.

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
- **Outcome:** fixed.
  - `0 0` shows `00`: the calculator keeps leading zeros during entry. Check 88 asks how many it shows and whether they count towards the 10 digits.
  - `0 CHS` shows `0`, and the number stays positive through EEX, 5 and ENTER. Check 89 asks whether the sign comes back when a nonzero digit follows.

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
- **Outcome:** matches.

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

#### 88. Leading zeros during entry
Check 82 found that `0 0` shows `00`. From a Continuous Memory reset, press each key in the table in order, and write down the display after each one.

| Key | Emulator before | Measured |
|---|---|---|
| `0`     | `0`             | `0` |
| `0`     | `0`             | `00` |
| `0`     | `0`             | `000` |
| `0`     | `0`             | `0,000` |
| `1`     | `1`             | `00,001` |
| `2`     | `12`            | `000,012` |
| `3`     | `123`           | `0,000,123` |
| `4`     | `1,234`         | `00,001,234` |
| `5`     | `12,345`        | `000,012,345` |
| `6`     | `123,456`       | `0,000,123,456` |
| `7`     | `1,234,567`     | `0,000,123,456` |
| `8`     | `12,345,678`    | `0,000,123,456` |
| `ENTER` | `12,345,678.00` | `123,456.0000` |

- **Question:** how many leading zeros the display shows, whether they get thousands separators, and whether they count towards the 10 digits that can be keyed in. Four zeros and eight digits make 12, so if the zeros count, the last two digits are ignored.
- **Outcome:** fixed. Leading zeros are kept and shown, with thousands separators, and they count towards the 10 digits: after four zeros, only six more digits are taken, and the next ones are ignored.

#### 89. CHS on a zero, then a digit
Check 82 found that `0 CHS` shows `0` and that the number stays positive. From a Continuous Memory reset, press each key in the table in order, and write down the display after each one.

| Key | Emulator before | Measured |
|---|---|---|
| `0`     | `0`       | `0` |
| `CHS`   | `-0`      | `0` |
| `5`     | `-5`      | `05` |
| `ENTER` | `-5.0000` | `5.0000` |
| `0`     | `0`       | `0` |
| `ENTER` | `0.0000`  | `0.0000` |
| `CHS`   | `0.0000`  | `0.0000` |

- **Question:** whether CHS on a zero is ignored, or remembered and shown once a nonzero digit follows (`-05` or `-5`). The last row is CHS on a zero that is not being keyed in.
- **Outcome:** fixed. CHS while the typed number is zero is ignored, and no sign comes back when a digit follows: `05`, then `5.0000`. CHS on a zero that is not being keyed in (the last row) matches.

#### 90. Which writes clear the LU form
Check 60 found that `STO g` clears the LU form; check 76 found that STO, STO +, x⇄, ISG and a USER-mode STO do not. Check 60 stored 0 in B(2, 2) with `STO g`; check 76 wrote other values into B(1, 1) in other ways. This check separates the three differences.

Steps 1 to 8 of check 76 again, from a Continuous Memory reset: B holds the LU form, and B(1, 1) is 3. Then each part below. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

9. `3 ENTER 1 ENTER 1 STO g B` (`STO g` of the value already in B(1, 1)). Then `RCL MATRIX B`, and write down the display.
10. `5 ENTER 1 ENTER 1 STO g B` (`STO g` of a new value). Then `RCL MATRIX B`, and write down the display.
11. `1 STO 0`, `1 STO 1`, `0 STO B` (plain STO of 0 into B(1, 1)). Then `RCL MATRIX B`, and write down the display.

- **Question:** whether `STO g` always clears the LU form, or only a stored 0 does.
- **Emulator before:** `b     2   2` in each of steps 9 to 11.
- **Measured:** `b--   2  2`, `b--   2  2`, `b--   2  2`
- **Outcome:** fixed. None of the three clears the LU form, so neither `STO g` nor a stored 0 is what cleared it in check 60. The other difference left is the element: check 60 wrote B(2, 2), and checks 76 and 90 wrote B(1, 1). Check 91 asks about the other elements.

#### 91. Writes to the other elements of an LU form
Steps 1 to 8 of check 76 again, from a Continuous Memory reset: B holds the LU form. Then each part below. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

9. `0 ENTER 2 ENTER 2 STO g B` (check 60's write: 0 into B(2, 2)). Then `RCL MATRIX B`, and write down the display.
10. `5 ENTER 2 ENTER 2 STO g B` (5 into B(2, 2)). Then `RCL MATRIX B`, and write down the display.
11. `2 STO 0`, `2 STO 1`, `RCL B`, then `STO B` (B(2, 2) is stored back unchanged). Write down the display after `RCL B`. Then `RCL MATRIX B`, and write down the display.
12. `5 ENTER 1 ENTER 2 STO g B` (5 into B(1, 2)). Then `RCL MATRIX B`, and write down the display.
13. `5 ENTER 2 ENTER 1 STO g B` (5 into B(2, 1)). Then `RCL MATRIX B`, and write down the display.

- **Question:** step 9 repeats check 60. If it clears the LU form, the other steps show which elements do the same.
- **Emulator before:** `b     2   2` in steps 9 and 10; `0.6667`, then `b     2   2` in step 11; `b     2   2` in steps 12 and 13.
- **Measured:** 
  9:  `b     2   2`
  10: `b     2   2`
  11: `0.6667`, `b     2   2`
  12: `b--   2   2`
  13: `b--   2   2`
  
- **Outcome:** fixed. Step 9 repeats check 60's result. Writes to B(2, 2), the last element, clear the LU form, even when the value is unchanged; writes to B(1, 1), B(1, 2) and B(2, 1) keep it. Check 92 asks the same of a 3×3 matrix, and check 93 whether the kept LU form still knows its row exchanges.

#### 92. Which elements of a 3×3 LU form clear it
Check 91 found that in a 2×2 LU form, only writes to B(2, 2) clear it. In a 3×3 matrix the last element, the diagonal, the last row and the last column are different sets of elements, so this check tells them apart.

Key in matrix A with rows (1, 2, 3), (4, 5, 6) and (7, 8, 10), and its LU form in B:
1. `3 ENTER 3 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `1 STO A`, `2 STO A`, `3 STO A`, `4 STO A`, `5 STO A`, `6 STO A`, `7 STO A`, `8 STO A`, `10 STO A`.
5. `f USER` (the USER annunciator turns off).
6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. The display shows `-3.0000`.
7. `RCL MATRIX B`. The display shows `b--   3   3`.

Each part below writes 5 into one element of B and then looks at the descriptor. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

8. `5 ENTER 2 ENTER 2 STO g B` (B(2, 2), on the diagonal). Then `RCL MATRIX B`, and write down the display.
9. `5 ENTER 3 ENTER 3 STO g B` (B(3, 3), the last element). Then `RCL MATRIX B`, and write down the display.
10. `5 ENTER 1 ENTER 3 STO g B` (B(1, 3), in the last column). Then `RCL MATRIX B`, and write down the display.
11. `5 ENTER 3 ENTER 1 STO g B` (B(3, 1), in the last row). Then `RCL MATRIX B`, and write down the display.

- **Question:** whether only the last element clears the LU form, or every element of the diagonal after the first, of the last row or of the last column.
- **Emulator before:** `b     3   3` in each of steps 8 to 11.
- **Measured:**
  8:  `b     3   3`
  9:  `b--   3   3`
  10: `b--   3   3`
  11: `b--   3   3`
- **Outcome:** fixed. Only the write to B(2, 2) clears the LU form. The last element B(3, 3) does not, so the rule is not "the last element", nor the whole last row or column. Check 94 tries the other elements of the 3×3 matrix.

#### 93. The determinant of an LU form after a write
Check 91 found that writes to B(1, 1), B(1, 2) and B(2, 1) of a 2×2 LU form keep it. The LU form of A in check 76 exchanged rows 1 and 2, so its determinant is −2, not the 2 its diagonal gives. This check stores each of those elements back unchanged and then takes the determinant, to see whether the row exchange is still known.

Steps 1 to 8 of check 76 again, from a Continuous Memory reset: B holds the LU form. Then each part below. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

9. `1 STO 0`, `1 STO 1`, `RCL B`, `STO B` (B(1, 1) stored back). Then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.
10. `2 STO 0`, `1 STO 1`, `RCL B`, `STO B` (B(2, 1) stored back). Then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.
11. `1 STO 0`, `2 STO 1`, `RCL B`, `STO B` (B(1, 2) stored back). Then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.

- **Question:** `-2.0000` means the row exchange is still known. Any other value means the write lost it, or the determinant was taken from B as an ordinary matrix.
- **Emulator before:** `0.6667` in each of steps 9 to 11: the emulator clears the LU form on every write and takes the determinant of B's elements as they are.
- **Measured:** `2.0000`; `-2.0000`; `-2.0000`
- **Outcome:** fixed. Storing B(1, 1) back loses the row exchange: the determinant is `2.0000`, the bare product of the diagonal. Storing B(2, 1) or B(1, 2) back keeps it. This fits the Advanced Functions Handbook (p. 83), which says the row exchanges are "recorded in the same matrix in a coded form not visible to you": the record of the exchange made while column 1 was reduced is kept with B(1, 1), and a write replaces it. A post by Eric Smith (brouhaha) on the HP Museum forum, [thread 19406](https://www.hpmuseum.org/forum/thread-19406.html) (2023-01-11), citing the SwissMicros Voyager User Manual, Appendix B, says the same: the firmware "records the row interchanges in three extra bits in the diagonal elements of the matrix", as the offset of the exchanged row, which limits the LU form to order 8. It says nothing about where the LU mark itself is kept. Check 95 asks the same of a 3×3 matrix.

#### 94. The other elements of a 3×3 LU form
Check 92 found that of B(2, 2), B(3, 3), B(1, 3) and B(3, 1), only B(2, 2) clears the LU form. This check tries the other five elements.

Steps 1 to 7 of check 92 again, from a Continuous Memory reset: B holds the LU form. Then each part below. Before each part after the first, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

8. `5 ENTER 1 ENTER 1 STO g B` (B(1, 1)). Then `RCL MATRIX B`, and write down the display.
9. `5 ENTER 1 ENTER 2 STO g B` (B(1, 2)). Then `RCL MATRIX B`, and write down the display.
10. `5 ENTER 2 ENTER 1 STO g B` (B(2, 1)). Then `RCL MATRIX B`, and write down the display.
11. `5 ENTER 2 ENTER 3 STO g B` (B(2, 3)). Then `RCL MATRIX B`, and write down the display.
12. `5 ENTER 3 ENTER 2 STO g B` (B(3, 2)). Then `RCL MATRIX B`, and write down the display.

- **Question:** which elements of a 3×3 LU form clear it when written.
- **Emulator before:** `b     3   3` in each of steps 8 to 12.
- **Measured:** `b--   3   3`; `b--   3   3`; `b--   3   3`; `b--   3   3`; `b--   3   3`
- **Outcome:** fixed. None of the five clears the LU form. In a 3×3 matrix, as in a 2×2 one, only a write to B(2, 2) clears it. Check 96 asks whether a 1×1 matrix, which has no B(2, 2), is ever shown as an LU form.

#### 95. The determinant of a 3×3 LU form after a write
Check 93 found that storing B(1, 1) of a 2×2 LU form back loses its row exchange. The LU form of the 3×3 matrix of check 92 exchanged rows twice: rows 1 and 3 while column 1 was reduced, then rows 2 and 3 while column 2 was. Its determinant is −3; with one of the two exchanges lost it would be 3.

Steps 1 to 7 of check 92 again, from a Continuous Memory reset: B holds the LU form. Then each part below. Before the second part, press `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.

8. `1 STO 0`, `1 STO 1`, `RCL B`, `STO B` (B(1, 1) stored back). Then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.
9. `3 STO 0`, `3 STO 1`, `RCL B`, `STO B` (B(3, 3) stored back). Then `RCL MATRIX B`, `f MATRIX 9`, and write down the display.

- **Question:** whether each diagonal element keeps the exchange of its own column. If so, step 8 shows `3.0000` (the exchange of column 1 is lost) and step 9 shows `-3.0000` (the last column has no exchange to lose).
- **Emulator before:** `-4.9286` in both steps: the emulator clears the LU form on every write and takes the determinant of B's elements as they are.
- **Measured:** `3.0000`; `3.0000`
- **Outcome:** fixed (see check 97). Step 8 fits the model of check 93: storing B(1, 1) back loses the exchange of column 1, and the determinant becomes `3.0000`. Step 9 does not: under that model the last column made no exchange, so storing B(3, 3) back should leave `-3.0000`. The same `3.0000` would also come from step 9 run without rebuilding the LU form after step 8, so check 97 repeats step 9 on its own.

#### 96. A 1×1 LU form
Checks 91 to 94 found that only a write to B(2, 2) clears the LU form. A 1×1 matrix has no B(2, 2).
1. `1 ENTER 1 f DIM A`.
2. `5 ENTER 1 ENTER 1 STO g A`.
3. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. Write down the display.
4. `RCL MATRIX B`. Write down the display.
- **Question:** whether the determinant of a 1×1 matrix leaves its result marked as an LU form, with two dashes.
- **Emulator before:** `5.0000`, `b--   1   1`.
- **Measured:** `5.0000`; `b     1  1`
- **Outcome:** fixed. A 1×1 result is not marked as an LU form, as fits a mark kept with B(2, 2), which a 1×1 matrix does not have.

#### 97. Storing B(3, 3) of a 3×3 LU form back
Step 9 of check 95, on its own.
1. Steps 1 to 7 of check 92, from a Continuous Memory reset: B holds the LU form.
2. `3 STO 0`, `3 STO 1`, `RCL B`. Write down the display.
3. `STO B` (B(3, 3) stored back).
4. `RCL MATRIX B`. Write down the display.
5. `f MATRIX 9`. Write down the display.
- **Question:** whether storing back the last diagonal element, whose column made no row exchange, changes the determinant.
- **Emulator before:** `-0.5000`, `b     3   3`, `-4.9286`.
- **Measured:** `-0.5000`; `b--   3  3`; `3.0000` 
- **Outcome:** fixed, from the original firmware (below). Storing B(3, 3) back keeps the LU form but changes the determinant to `3.0000`, so step 9 of check 95 was right. A record kept as the offset of the exchanged row in each diagonal element (check 93) does not explain this, since column 3 made no exchange. One reading explains checks 93, 95 and 97 together:
  - The record is kept in the 4 bits that hold an element's sign: 1 bit for the sign and 3 bits for the offset.
  - An ordinary number has 0 there when positive and 9 (binary 1001) when negative. Read as a record, 9 is a negative number with offset 1.
  - So storing a positive number into a diagonal element sets its offset to 0, and storing a negative one sets it to 1. B(1, 1) in checks 93 and 95 is positive and lost its exchange. B(3, 3) in check 97 is −0.5 and gained one, so the number of exchanges went from 2 to 3 and the sign of the determinant flipped.

  Check 98 tests this reading.

  Check 98 ruled that reading out. The original HP-15C firmware, run in a microcode simulator (2026-12-13), reproduces checks 91 and 93–98 and shows the actual coding:
  - Diagonal element (k, k) records p_k, the row (counted from 0) chosen as pivot in column k, in the sign nibble of its exponent, not of its mantissa.
  - A number written into (k, k) sets p_k to 0. The LU mark is p_1 ≥ 1, so a write to B(2, 2) clears it.
  - MATRIX 9 counts every column with p_k ≠ k as an exchange. 1/x and ÷ use every column's record but the last.

  Here p_2 goes from 2 to 0, a third exchange, so the determinant changes sign.

#### 98. A negative number stored on the diagonal of an LU form
Check 97 suggests that a negative number stored into a diagonal element of an LU form counts as a row exchange, and a positive one does not. This uses a matrix whose LU form has no exchange: A with rows (3, 4) and (1, 2), whose LU form has 3 in B(1, 1) and determinant 2.
1. `2 ENTER 2 f DIM A`.
2. `f MATRIX 1`.
3. `f USER` (the USER annunciator turns on).
4. `3 STO A`, `4 STO A`, `1 STO A`, `2 STO A`.
5. `f USER` (the USER annunciator turns off).
6. `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9`. The display shows `2.0000`.
7. `3 ENTER 1 ENTER 1 STO g B` (3 stored into B(1, 1), the value already there). Then `RCL MATRIX B`, and write down the display. Then `f MATRIX 9`, and write down the display.
8. `RCL MATRIX A`, `f MATRIX 9`, so that B holds the LU form again.
9. `3 CHS ENTER 1 ENTER 1 STO g B` (−3 stored into B(1, 1)). Then `RCL MATRIX B`, and write down the display. Then `f MATRIX 9`, and write down the display.
- **Question:** step 7 is a control and should give `b--   2   2` and `2.0000`. In step 9 the diagonal product is −3 × 2/3 = −2. If −3 counts as an exchange, the determinant is `2.0000`; if it does not, `-2.0000`.
- **Emulator before:** `b     2   2`, `0.6667`; `b     2   2`, `-3.3333`. The emulator clears the LU form on every write.
- **Measured:** `b--   2  2`, `2.0000`, `b--   2  2`, `-2.0000`
- **Outcome:** fixed. It does not fit the reading in check 97's outcome. Step 8 matches the control. In step 10, −3 does not count as an exchange: the determinant is `-2.0000`, the bare product of the diagonal.

  The SwissMicros Voyager Series User Manual, Appendix B ("Matrices in Extended DM15", by J. Fossy Weinzinger, p. 32), confirms where the record is kept: "How the rows are reordered is stored in the signs of the diagonal elements of the matrix. In a register (7 bytes - 14 nibbles) the sign is stored in a nibble as 0 for + or 9 for -. A nibble hold 4 bits - so in the sign is place for additional 3 bits. These remaining 3 bits are used to store the original row offset." It does not give the coding of sign and offset in the nibble.

  No coding found so far fits checks 93, 95, 97 and 98 together. A negative number stored into B(1, 1) of a form with no exchange (check 98) behaves as an ordinary negative number, but −0.5 stored back into B(3, 3) (check 97) changes the determinant's sign, although column 3 made no exchange.

#### 99. SST through two digit lines
Check 72 found that SST on a digit line leaves digit entry open (the display shows `4`). This checks whether the next SST, on another digit line, goes on with the same number, as a running program does.
1. Key in this program: `g P/R`, `f LBL 4`, `1`, `2`, `+`, `g RTN`, then `g P/R` again to leave P/R mode. Run, it adds 12 to Y.
2. `5 ENTER`.
3. `GTO 4`.
4. Press `SST` four times. Write down the display after each.
- **Question:** if the second SST goes on with the number, the displays are `5.0000`, `1`, `12`, `17.0000`, as when the program runs. If each SST ends the number, they are `5.0000`, `1`, `2`, `3.0000`.
- **Emulator before:** `5.0000`, `1.0000`, `2.0000`, `3.0000`.
- **Measured:** `5.0000`, `1`, `12`, `17.0000`
- **Outcome:** fixed. The second SST goes on with the number, as a running program does.

## Not covered

- The annuity program of the Advanced Functions Handbook (pp. 26–28) with i = 0: about 100 lines to key in.
- A USER-mode STO or RCL of a matrix element that wraps to row 1, column 1 inside a program, which skips the next line.
- What the display shows while a key is held, beyond the lines of check 72.
