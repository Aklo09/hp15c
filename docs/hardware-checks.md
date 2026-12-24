# Checks on a real HP-15C

The Handbooks leave some behavior open. These keystroke checks, run by hand on an original HP-15C (not the Limited Edition or the Collector's Edition), show what the calculator does there. Each lists the keys and what the calculator showed, so anyone with an HP-15C can repeat it. The code and the tests cite them by number, as "hardware check 35".

The emulator gives the same result in every check, except in the [readings it does not follow](#readings-the-emulator-does-not-follow).

## How to run a check

**Start each check with a Continuous Memory reset.** It erases all programs and registers, and leaves the state in which the emulator starts: FIX 4, degrees, registers R0 to R.9, no program.

1. Turn the calculator off.
2. Press and hold ON, then press and hold −.
3. Release ON, then release −. The display shows `Pr Error`.
4. Press ← to clear it.

**Keys** are written as printed on the calculator. A shifted function is its prefix and then its name: `f LBL 1` is the gold LBL above SST, then 1. After an error, press ← before going on.

**Programs** are given after the word "Program". Press `g P/R`, key in the lines, and press `g P/R` again.

**To read more than the display shows:**
- *10 digits:* hold `f CLEAR PREFIX` to see the mantissa of X.
- *Imaginary part:* press `f Re⇄Im`, read the display, and press `f Re⇄Im` again to swap back.
- *Stack:* read X, then press `R↓` for Y, again for Z and again for T.
- *Digit separators:* to swap them, turn the calculator off, hold ON, press `.`, and release ON.

**Blank cells** are hard to count on the LCD. The spacing of matrix descriptors below is that of the original firmware run in a simulator, and one-digit errors are written `Error 3`, although the display has two blanks before the digit.

## Display and digit entry

### The number being keyed in

| Check | Keys | Display |
|---|---|---|
| 8 | `123.4567891 EEX` | `123.4567 00` |
| 8 | `12345678 EEX` | `12,345,678`: EEX is ignored |
| 8 | `.00000001 EEX` | `0.00000001`: EEX is ignored |
| 8b | `12345678 EEX 9` | `123,456,789` |
| 35 | `.0000012345 EEX` | `0.000001 00`; the 5 is not taken, and `ENTER` gives `1.2340  -06` |
| 36 | `0 EEX`, `5`, `ENTER` | `1       00`, `1       05`, `100,000.0000` |
| 67 | `1 2 3 4 5` | `12,345` |
| 67 | `1 2 EEX` | `12      00` |
| 67 | `0 . 0 EEX`, `5`, `ENTER` | `1       00`, `1       05`, `100,000.0000` |
| 69 | `. EEX`, `5`, `ENTER` | `1       00`, `1       05`, `100,000.0000` |
| 112 | `1.234567891 EEX CHS 2` | `1.234567-02`; all ten digits stay in the number |

**82. Zeros before EEX.** `0`, `0`, `EEX`, `5`, `ENTER` show `0`, `00`, `1       00`, `1       05`, `100,000.0000`. Then `0`, `CHS`, `EEX`, `5`, `ENTER` show `0`, `0`, `1       00`, `1       05`, `100,000.0000`.

**88. Leading zeros.** They are kept and count towards the 10 digits:

| Key | Display | Key | Display |
|---|---|---|---|
| `0` | `0` | `4` | `00,001,234` |
| `0` | `00` | `5` | `000,012,345` |
| `0` | `000` | `6` | `0,000,123,456` |
| `0` | `0,000` | `7` | `0,000,123,456` |
| `1` | `00,001` | `8` | `0,000,123,456` |
| `2` | `000,012` | `ENTER` | `123,456.0000` |
| `3` | `0,000,123` | | |

**89. CHS on a zero.** `0`, `CHS`, `5`, `ENTER` show `0`, `0`, `05`, `5.0000`. Then `0`, `ENTER`, `CHS` show `0`, `0.0000`, `0.0000`.

### What ends digit entry

| Check | Keys | Display |
|---|---|---|
| 9 | `1 2 f CLEAR PREFIX 3` | `3` |
| 9b | `1 2 f CLEAR PREFIX 3 +` | `15.0000` |
| 37 | `1 2`, hold and release `g MEM`, `3`, `+` | `19 46  0-0`, `3`, `15.0000` |
| 38 | `1 2 g P/R g P/R`, `3`, `+` | `12.0000`, `3`, `15.0000` |
| 42 | `5 STO . .`, `2`, `ENTER` | `5.`, `5.2`, `5.2000`: the second `.` cancels STO and continues the 5 |

### Digit separators

| Check | Keys | Display |
|---|---|---|
| 5 | `12345.67`, swap, swap again | `12.345,6700`, `12,345.6700` |
| 6 | Swapped, in P/R mode: `f LBL A` | `001-42.21.11` |
| 6 | Swapped, with that line in memory: `g MEM` | `19 45  1-6` |
| 6b | Swapped, in P/R mode: `f LBL . 2` | `001-42.21. ,2` |

The Owner's Handbook prints the first result as `12.345.6700` (p. 61), which is a misprint.

### Rounding and overflow

| Check | Keys | Display |
|---|---|---|
| 7 | `f SCI 2`, `9.99996 EEX 99 ENTER`, `g RND` | `9.999960 99` both times; the same in `f ENG 2` |
| 111 | `EEX 99 ENTER 10 ×` | `9.999999 99`, blinking |
| 111 | `9.99996 EEX 99 ENTER`, `g RND` | `9.999960 99` both times, 10 digits `9999960000` |

### Other displays

| Check | Keys | Display |
|---|---|---|
| 10 | `f HYP` | no annunciator is lit |
| 11 | `g MEM` | `19 46  0-0` |
| 11b | `1 f DIM (i)`, `g MEM` | ` 1 64  0-0` |
| 39 | `5 6 f DIM (i)`, `g MEM` | `56  9  0-0` |
| 12 | `2 ENTER 3 f DIM D`, `RCL MATRIX D` | the descriptor of a 2×3 matrix, with the letter drawn as `d` |

### Held keys

| Check | Keys | Display while held |
|---|---|---|
| 84 | a negative number, `f CLEAR PREFIX` | the 10 digits without a sign |
| 85 | `5 ENTER 4 +` | `9.0000`: the key acts when it goes down |
| 86 | `2 ENTER 3 f DIM A`, `f MATRIX 1`, `f USER`, `7 STO A` | `A  1,1`, then `null` after about 3 seconds |
| 87 | `g BST` in Run mode, with a program in memory | the previous program line |

## Functions

| Check | Keys | Display |
|---|---|---|
| 13 | `270 TAN`; `270 CHS TAN`; in GRAD `100 TAN`; `100 CHS TAN` | `9.999999 99`, blinking, each time |
| 110 | `90 TAN`; `90 CHS TAN` | `9.999999 99`, blinking, both times |
| 14 | `1.5 CHS f →H.MS`; `.5 f →H.MS`; `1 EEX 15 f →H.MS` | `-1.3000`; `0.3000`; `1.0000   15` |
| 100 | `f FIX 9`, `3.908422867 eˣ` | `49.82031671` |
| 107 | `9 ENTER 1 +`, `6 STO 4`, `2 RCL × 4`, `g LSTx` | `12.0000` after RCL ×, then `1.0000`: RCL × leaves LASTx alone |

**109. →H.MS and →H in FIX 9.**

| X | →H.MS | X | →H |
|---|---|---|---|
| 1.999999999 | `1.595999999` | 1.000000004 | `1.000000011` |
| 1.000000001 | `1.000000001` | 1.000000002 | `1.000000006` |
| 1.000000002 | `1.000000001` | | |
| 1.000000007 | `1.000000002` | | |
| 7.250000018 | `7.150000007` | | |

**106. The random number generator in FIX 9.** The seed is stored with `STO RAN#` and read back with `RCL RAN#`:

| X | Seed | X | Seed |
|---|---|---|---|
| 0.05 | `0.050000000` | 50, 500, 5000 and 5E20 | `0.500000000` |
| 12.5 | `0.125000000` | −0.25 | `0.250000000` |
| 7 | `0.700000000` | 1.234567891E−2 | `0.012345679`, 10 digits `1234567890` |
| 3.5 | `0.350000000` | 1.234567896E−2 | `0.012345679`, 10 digits `1234567890` |

After `.5764 STO RAN#`, the first three numbers have the 10 digits `3421980433`, `2809289446` and `2131517839`.

### Statistics

| Check | Keys | Display |
|---|---|---|
| 16 | `1 ENTER Σ+`, `5 f DIM (i)`, then each of `g x̄`, `g s`, `f L.R.`, `f ŷ,r`, `RCL Σ+` | `Error 3` each time |
| 46 | `3 ENTER 4 Σ+`, `7 √x`, `RCL Σ+`, `g LSTx` | `2.6458`, `4.0000`, `7.0000` for the last three |
| 47 | `2 ENTER 2 f DIM A`, `RCL MATRIX A`, `STO 3`, `RCL Σ+`; the same with `STO 5` | `Error 1` both times |

## Registers

| Check | Keys | Display |
|---|---|---|
| 15 | `.00501 CHS STO 0`, `f ISG 0`, `RCL 0` | `1.0050` |
| 17 | `7 STO .9`, `10 f DIM (i)`, `19 f DIM (i)`, `RCL .9` | `0.0000` |

## Programming

### Program lines

| Check | Keys in P/R mode | Line |
|---|---|---|
| 22 | `f A` | `001- 32 11` |
| 34 | `RCL Σ+` | `45 49` |
| 34 | `RCL RESULT` | `45 26` |
| 34 | `STO g (i)`, `RCL g (i)` | `44,43,24`, `45,43,24` |
| 34 | `f DIM I`, `RCL DIM I` | `42,23,25`, `45,23,25` |
| 40 | `STO . 3`, `STO + . 3` | `001-  44 .3`, `002-44,40, .3` |
| 40 | the same, separators swapped | `001-  44 ,3`, `002-44.40. ,3` |
| 66 | `f LBL . 2`, `STO + . 3`, `RCL + . 4` | `001-42,21, .2`, `002-44,40, .3`, `003-45,40, .4` |
| 70 | `RCL . 1`, `GTO . 2`, `GSB . 4` | `001-  45 .1`, `002-  22 .2`, `003-  32 .4` |

### A key that does not fit an instruction

| Check | Keys | Display |
|---|---|---|
| 31 | In P/R mode: `f SOLVE I`, `f ∫ I` | `001-    25`, `002-    25`: each records TAN, the key under I |
| 31b | In P/R mode: `RCL . SIN`, `GTO SIN`, `f FIX SIN` | `001-    23`, `002-    23`, `003-    23` |
| 41, 65 | In P/R mode: `GTO f SIN`, `√x` | `000-`, `001-42,23,11`: the `f` stays, so this is DIM A |
| 65 | In P/R mode: `GTO f CHS`, `1` | `000-`, `001-42,16, 1`: MATRIX 1 |
| 71 | In P/R mode: `STO f 1` | the line of `f 1` (→R) |
| 71 | In P/R mode, next: `RCL f Σ+`, `GSB f 4`, `5` | `002- 42 49`, `002- 42 49`, `003-42, 4, 5` |
| 43 | Program `f LBL A`, `7`, `g RTN`. Then `g RTN`, `GTO R/S` | `7.0000`: R/S cancels GTO and runs the program |

### Moving, stopping and returning

| Check | Keys | Display |
|---|---|---|
| 18 | In P/R mode: `f LBL 1`, `g RTN`, `GTO CHS 000`, `g BST` | `002- 43 32`: BST wraps to the last line |
| 19 | Program `f LBL 1`, `GTO 1`. Then `GSB 1`, `5` while it runs, `ENTER` | `0.0000`, `0.0000`: the 5 only stops the program |
| 20 | Program `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. Then `GSB 1`, `g P/R` | `004-     2` |
| 21 | Program `f LBL 1`, `1`, `g RTN`, `2`, `g RTN`. Then `4 CHS STO I`, `GSB I` | `2.0000`: it runs from line 004 |
| 99 | Program `f LBL 4`, `1`, `2`, `+`, `g RTN`. Then `5 ENTER`, `GTO 4`, `SST` four times | `5.0000`, `1`, `12`, `17.0000` |

**23, 23b and 44. What clears a pending return.** Program: `f LBL A`, `GSB 1`, `9`, `g RTN`, `f LBL 1`, `1`, `R/S`, `2`, `g RTN`. After `f A` it stops at `1.0000` with one return pending. The program ends at 9 if the return is kept and at 2 if it was cleared.

| Check | Keys after `f A` | Display |
|---|---|---|
| 23 | `GTO 1`, `R/S`, `R/S` | `2.0000` |
| 23b | `GTO CHS 008`, `R/S` | `2.0000` |
| 44 | `g P/R`, `g P/R`, `R/S` | `9.0000` |
| 44 | `g P/R`, `ENTER` (inserts a line), `g BST`, `g P/R`, `R/S` | `2.0000` |

### Instruction sizes

**45.** Key in one instruction in P/R mode and hold `g MEM`. The display ends in `1-6` after a one-byte line and in `1-5` after a two-byte line.

- **Two bytes:** `f LBL . 1`, `GTO . 1`, `GSB . 1`, `g SF 1`, `f FIX 4`, `f x⇄ 2`, `STO + 1`, `f MATRIX 1`, `STO MATRIX A`, `STO g (i)`, and `STO A` keyed in with USER mode on.
- **One byte:** `f x⇄ 1`, and `STO A` with USER mode off.

Appendix C of the Owner's Handbook (p. 218) lists the two-byte instructions but leaves out GSB .n.

## Complex mode

| Check | Keys | X | Imaginary X |
|---|---|---|---|
| 3 | `1 ENTER 2 f I`, `g LSTx` | `0.0000` | `0.0000` |
| 3 | then `5 ENTER 6 f I`, `g LSTx` | `0.0000` | `0.0000` |
| 108 | `9 ENTER 1 +`, `2 ENTER 3 f I`, `g LSTx` | `1.0000` | |
| 48 | `5`, hold `f (i)`, outside Complex mode | `Error 3` | |
| 49 | `g SF 8`, `5 CHS √x` | `0.0000` | `2.2361` |
| 49 | `1 CHS g LN` | `0.0000` | `3.1416` |
| 49 | `0 g LN` | `Error 0` | |
| 49 | `0 ENTER 2 CHS yˣ` | `Error 0` | |
| 49 | `0 ENTER 2 yˣ` | `0.0000` | |
| 49 | `2 ENTER 3 yˣ` | `8.0000`, 10 digits `8000000000` | |
| 49 | `2.404 g SIN⁻¹` | `1.5708` | `-1.5239` |
| 80 | `g SF 8`, `0 1/x`; `1 ENTER 0 ÷` | `Error 0` both times | |

Check 3 is also cited as 3b.

**Statistics.** The columns are X, Y and Z after the last key, each with its imaginary part:

| Check | Keys | X | Y | Z |
|---|---|---|---|---|
| 4 | `1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `g SF 8`, `7 f Re⇄Im`, `RCL Σ+` | `6.0000`, `0.0000` | `4.0000`, `0.0000` | `0.0000`, `7.0000` |
| 50 | `1 ENTER 2 Σ+`, `3 ENTER 4 Σ+`, `5 ENTER 6 f I`, `g CLx`, `g x̄` | `3.0000`, `6.0000` | `2.0000`, `6.0000` | |
| 51 | `1 ENTER 2 Σ+`, `5 ENTER 6 f I`, `f CLEAR Σ` | `0.0000`, `6.0000` | `0.0000`, `0.0000` | |
| 81 | `1 ENTER 2 Σ+`, `3 ENTER 5 Σ+`, `9 f Re⇄Im`, `ENTER`, `7 f ŷ,r` | `4.3333`, `0.0000` | `1.0000`, `0.0000` | `0.0000`, `9.0000` |

Check 4 is also cited as 4b.

## Matrices

To key in a matrix, press the rows and the columns with `f DIM A`, then `f MATRIX 1` and `f USER`, then each element row by row with `STO A`, then `f USER`.

### Elements

| Check | Keys | Display |
|---|---|---|
| 24 | `2 ENTER 2 f DIM A`, `f MATRIX 1`, `RCL MATRIX B`, `STO A` | `Error 1` |
| 52 | `2 ENTER 2 f DIM A`, then `3 STO 0`, `1 STO 1`, `RCL A` | `Error 3` |
| 52 | then `0 STO 0`, `RCL A` | `Error 3` |
| 52 | then `3 ENTER 1 RCL g A` | `Error 3` |

**With a register number in I.** `2 ENTER 2 f DIM A`, `5 STO I`, and then:

| Check | Keys | Display |
|---|---|---|
| 25 | `7 ENTER 1 ENTER 1 STO g (i)` | `7.0000` |
| 25b | then `1 ENTER 1 RCL g A`, `RCL 5`, `1 ENTER 1 RCL g (i)` | `0.0000`, `7.0000`, `7.0000` |
| 25c | `8 ENTER 2 ENTER 2 STO g (i)`, `RCL 5`, `2 ENTER 2 RCL g (i)` | `8.0000` each time |
| 54 | `RCL MATRIX A`, `ENTER`, `1 ENTER 1 STO g (i)` | the descriptor of A |
| 54 | `7 ENTER`, `RCL MATRIX A`, `1 STO g (i)` | `7.0000` |
| 54 | `1 ENTER`, `RCL MATRIX A`, `RCL g (i)` | `7.0000` |

**79. With a descriptor in I.** `2 ENTER 2 f DIM A`, `RCL MATRIX A`, `STO I`, and then the three rows of check 54: `Error 1` each time.

**53 and 78. USER mode with a register number in I.** R0 and R1 stay as they are:
- `5 STO I`, `1 STO 0`, `STO 1`, `f USER`, `7 STO (i)`, `f USER`. `RCL 5`, `RCL 0`, `RCL 1` show `7.0000`, `1.0000`, `1.0000`.
- `5 STO I`, `7 STO 5`, `1 STO 0`, `STO 1`, `f USER`, `RCL (i)`, `f USER`. RCL (i) shows `7.0000`, and `RCL 0`, `RCL 1` show `1.0000`, `1.0000`.

### Descriptors and numbers

**55.** Program: `f LBL 1`, `g TEST 5`, `g RTN`, `9`, `g RTN`. `0 ENTER`, `RCL MATRIX A`, `GSB 1` shows `9.0000`: a number does not equal a descriptor. `RCL MATRIX A`, `ENTER`, `GSB 1` shows the descriptor of A: the test is true.

**27 and 57. A number divided by a matrix.** A is diagonal, with 2 and 4, and `f RESULT B`. `8 RCL MATRIX A ÷` gives B(1, 1) = `4.0000` and B(2, 2) = `2.0000`. `0 RCL MATRIX A ÷` gives zeros.

### Empty matrices

After the reset every matrix is 0×0. With `f RESULT C`:

| Check | Keys after `RCL MATRIX B` | Display |
|---|---|---|
| 56, 68 | `ENTER +`; `1/x`; `2 ×`; `ENTER ×`; `ENTER ÷` | `C     0  0` |
| 56 | `f MATRIX 9` | `1.0000` |
| 68 | `f MATRIX 7`; `f MATRIX 8` | `0.0000` |
| 68 | `f MATRIX 4` | `b     0  0` |
| 77 | `ENTER f MATRIX 5`; `ENTER ENTER f MATRIX 6`; `5 ÷`; `3 −` | `C     0  0` |
| 77 | `f Py,x`; `g Cy,x`; `f MATRIX 2`; `f MATRIX 3`; `CHS` | `b     0  0` |
| 77 | with the number first: `5 RCL MATRIX B ÷`; `5 RCL MATRIX B ×`; `3 RCL MATRIX B −` | `C     0  0` |

### Pivots and precision

**26, 26b and 61. Singular matrices.** `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9` gives the determinant, which shows what replaces a zero pivot:

| Check | Rows of A | Determinant | 10 digits |
|---|---|---|---|
| 26 | (2, 2), (2, 2) | `2.0000  -10` | `2000000000` |
| 26b | (50, 50), (50, 50) | `5.0000  -08` | `5000000000` |
| 61 | (50, 2), (50, 2) | `5.0000  -09` | `5000000000` |
| 61 | (2, 50), (2, 50) | `2.0000  -09` | `2000000000` |

In check 26, B then shows `b--   2  2`, and still does after `1 STO 0`, `STO 1`, `5 STO B`.

**58. A matrix divided by itself.** A has rows (1, 2), (3, 4). `f RESULT B`, `RCL MATRIX A`, `ENTER`, `÷` leaves `A--   2  2`, and B is not exactly the identity:

| Element | Display | 10 digits |
|---|---|---|
| B(1, 1) | `1.0000` | `9999999998` |
| B(1, 2) | `0.0000` | `0000000000` |
| B(2, 1) | `1.5000  -10` | `1500000000` |
| B(2, 2) | `1.0000` | `1000000000` |

**59. Pivoting on a tie.** `f RESULT B`, `RCL MATRIX A`, `f MATRIX 9` leaves the LU form of A in B, shown as `b--   2  2`:

| Rows of A | Determinant | B(1, 1) | B(1, 2) | B(2, 1) | B(2, 2) |
|---|---|---|---|---|---|
| (1, 2), (1, 3) | `1.0000` | `1.0000` | `2.0000` | `1.0000` | `1.0000` |
| (1, 2), (3, 4) | `-2.0000` | `3.0000` | `4.0000` | `0.3333` | `0.6667` |

**62. The 3×3 Hilbert matrix,** with each element keyed as a division, such as `1 ENTER 3 ÷ STO A`. The determinant is `0.0005`, 10 digits `4629629590`. The inverse has:

| Element | Display | 10 digits |
|---|---|---|
| B(1, 1) | `9.0000` | `9000000062` |
| B(2, 2) | `192.0000` | `1920000017` |
| B(3, 3) | `180.0000` | `1800000015` |

### Writing to an LU form

`f RESULT B`, `RCL MATRIX A`, `f MATRIX 9` leaves the LU form of A in B, shown with two dashes: `b--   2  2`. These checks write to an element of B and look at the descriptor with `RCL MATRIX B`. B is computed again before each write.

**Which writes clear the LU form:**

| Check | A | Write | Dashes after it |
|---|---|---|---|
| 76 | (1, 2), (3, 4) | to B(1, 1): `3 STO B`; `0 STO + B`; `3 f x⇄ B`; `f ISG B`; `3 STO B` in USER mode | yes |
| 90 | the same | to B(1, 1): `STO g B` of 3 and of 5; `0 STO B` | yes |
| 60, 91 | the same | to B(2, 2): `STO g B` of 0 and of 5; its own value | no |
| 91 | the same | to B(1, 2) and B(2, 1): `STO g B` of 5 | yes |
| 92 | (1, 2, 3), (4, 5, 6), (7, 8, 10) | to B(2, 2): `STO g B` of 5 | no |
| 92, 94 | the same | to each other element: `STO g B` of 5 | yes |

After the USER-mode STO of check 76, R0 is 1 and R1 is 2. In check 60 B is an ordinary matrix after the write: `1/x` works, and its determinant is `-0.7500`.

**96. A 1×1 matrix.** With 5 in A(1, 1), MATRIX 9 shows `5.0000`, and the result has no dashes: `b     1  1`.

**The determinant after a write that keeps the form:**

| Check | Rows of A | Determinant of A | Write | Determinant of B |
|---|---|---|---|---|
| 93 | (1, 2), (3, 4) | −2 | B(1, 1) stored back | `2.0000` |
| 93 | the same | −2 | B(2, 1) or B(1, 2) stored back | `-2.0000` |
| 95 | (1, 2, 3), (4, 5, 6), (7, 8, 10) | −3 | B(1, 1) stored back | `3.0000` |
| 95, 97 | the same | −3 | B(3, 3), which is −0.5, stored back | `3.0000` |
| 98 | (3, 4), (1, 2) | 2 | 3 stored in B(1, 1), its own value | `2.0000` |
| 98 | the same | 2 | −3 stored in B(1, 1) | `-2.0000` |

## SOLVE

### Order of the calls and errors

| Check | Keys | Display |
|---|---|---|
| 2 | Program `f LBL 4`, `f Re⇄Im`, `R/S`, `1`, `+`, `g RTN`. Then `f FIX 9`, `5 ENTER 7 f I`, `ENTER ENTER ENTER`, `1 ENTER 2 f SOLVE 4` | `0.000000000` at the first three stops: the imaginary stack is cleared before each call |
| 29 | Program `f LBL 0`, `R/S`, `2`, `−`, `g RTN`. Then `f FIX 9`, `5 ENTER f SOLVE 0` | `5.000001000`, `5.000000000` at the first two stops |
| 29b | the same program; `1 ENTER 3 f SOLVE 0` | `1.000000000`, `3.000000000` |
| 29c | the same program; `5 CHS ENTER f SOLVE 0` | `-5.000001000`, `-5.000000000` |
| 30 | Program `f LBL 0`, `2`, `−`, `g RTN`. Then `0 ENTER 5 f SOLVE 0`, `g LSTx`, `g P/R` | `2.0000`, `2.0000`, `000-` |
| 28b | Program `f LBL 0`, `√x`, `2`, `−`, `g RTN`. Then `1 CHS ENTER 9 f SOLVE 0`, `←`, `1`, `R/S` | `Error 0`, then `4.0000`: R/S goes on with the SOLVE |

### SST through a SOLVE

**72 and 83.** Program: `f LBL 5`, `f SOLVE 6`, `g RTN`, `f LBL 6`, `g x²`, `4`, `−`, `g RTN`. Then `1 ENTER 3`, `GTO 5`, and `SST` eight times:

| SST | Line shown while held | Display after release |
|---|---|---|
| 1 | `001-42,21, 5` | `3.0000` |
| 2 | `002-42,10, 6` | `1.0000` |
| 3 | `005- 43 11` | `1.0000` |
| 4 | `006-     4` | `4` |
| 5 | `007-    30` | `-3.0000` |
| 6 | `008- 43 32` | `3.0000` |
| 7 | `004-42,21, 6` | `3.0000` |
| 8 | `005- 43 11` | `9.0000` |

`R/S` then finds the root, `2.0000`.

### The search

**73. A constant function.** Program: `f LBL 7`, `1`, `g RTN`. `1 ENTER 2 f SOLVE 7` shows `Error 8`. X, Y and Z are then `1.0000`, `-124,999.0004` and `1.0000`.

**74. The sunrise polynomial** (Advanced Functions Handbook, pp. 14–16). Program: `f LBL A`, `RCL 4`, `×`, `RCL 3`, `+`, `×`, `RCL 2`, `+`, `×`, `RCL 1`, `+`, `×`, `RCL 0`, `+`, `g RTN`. The coefficients are 4.2725E−8 in R4, −1.9931E−5 in R3, 1.0229E−3 in R2, 3.768E−1 in R1 and −2.8806 in R0.

| Keys | Display | X | Y | Z |
|---|---|---|---|---|
| `1 ENTER 32 f SOLVE A` | `7.5137` | `7.5137` | `7.5137` | `0.0000` |
| `1000 ENTER 1100 f SOLVE A` | `Error 8` | `278.4497` | `276.7942` | `7.8948` |

**101. An overflowing function.** Program: `f LBL 4`, `R/S`, `.2`, `×`, `eˣ`, `.057`, `+`, `g x²`, `g RTN`. `f FIX 9`, `700 ENTER 296 f SOLVE 4` stops at `700.0000000`, `296.0000000`, `-108.0000000` and `-108.0000001`, then shows `Error 8`. The display blinks from the second stop on. X, Y, Z and T are `-108.0000000`, `-108.0000001`, `0.003249000` and `-108.0000001`.

**102 to 105. Where a search ends.** The first line of each function, `f ISG 5`, counts the calls: with .999 in R5, the integer part of R5 at the end is their number. Each runs in FIX 9 after `.999 STO 5`.

| Check | Program after `f LBL 4`, `f ISG 5` | Estimates |
|---|---|---|
| 102 | `1`, `0`, `g x≤y`, `GTO 9`, `g CLx`, `3`, `×`, `4`, `5`, `−`, `×`, `×`, `3`, `5`, `0`, `+`, `g RTN`, `f LBL 9`, `EEX`, `3`, `g RTN` | 7 and 14 |
| 103 | `ENTER`, `ENTER`, `×`, `×`, `3`, `8`, `0`, `−`, `g RTN` | −0.0175 and 2870.85 |
| 104 | `g x²`, `g x²`, `.6`, `×`, `9`, `2`, `.1`, `−`, `g RTN` | 0.0089 and −1660 |
| 105 | `.0908`, `−`, `1/x`, `g RTN` | 5300 and 0.0096 |

| Check | X | Y | Z | T | Calls |
|---|---|---|---|---|---|
| 102 | `10.00000000` | `9.999999999` | `1,000.000000` | `10.00000000` | 37 |
| 103 | `7.243156443` | `7.243156444` | `-0.000000100` | `7.243156443` | 55 |
| 104 | `-3.519873818` | `-3.519873819` | `-0.000000060` | `-3.519873818` | 58 |
| 105 | `0.000000000` | `0.090800000` | `0.090800000` | `0.090800000` | 60 |

Check 102 is the discontinuity of the Owner's Handbook, pp. 227–229. Check 105 ends in `Error 0`, because the search evaluates the pole itself; the count includes that call.

## ∫

**113. Sixteen integrals.** Four functions, each counting its calls in R0:

| Label | f | Program |
|---|---|---|
| 1 | 1 | `f LBL 1`, `1`, `STO + 0`, `g RTN` |
| 0 | cos(sin θ) | `f LBL 0`, `1`, `STO + 0`, `R↓`, `SIN`, `COS`, `g RTN` |
| 2 | eˣ | `f LBL 2`, `1`, `STO + 0`, `R↓`, `eˣ`, `g RTN` |
| 3 | cos(θ − sin θ) | `f LBL 3`, `1`, `STO + 0`, `R↓`, `SIN`, `−`, `COS`, `g RTN` |

For each run, in RAD: set the display format, press `0 STO 0`, `0 ENTER`, the upper limit, and `f ∫` with the label. X is the integral and Y its uncertainty, both read as 10 digits, with the exponent taken from the display. The number of samples is in R0.

| Run | Label, limits | Format | X | Y | Samples |
|---|---|---|---|---|---|
| 1 | 1, [0, 1] | FIX 4 | 1.000000000 | 5.000050000E−5 | 7 |
| 2 | 0, [0, π] | FIX 4 | 2.404005432 | 1.570801327E−4 | 15 |
| 3 | 0, [0, π] | SCI 2 | 2.404005432 | 1.570796827E−3 | 15 |
| 4 | 0, [0, π] | SCI 6 | 2.403939431 | 1.575796329E−7 | 63 |
| 5 | 2, [0, 1] | SCI 2 | 1.718146601 | 5.000000500E−3 | 7 |
| 6 | 2, [0, 1] | SCI 5 | 1.718281829 | 5.000500001E−6 | 31 |
| 7 | 2, [0, 1] | SCI 9 | 1.718281829 | 1.000000001E−9 | 63 |
| 8 | 3, [0, π] | SCI 2 | 1.382182017 | 1.882646098E−3 | 15 |
| 9 | 3, [0, π] | SCI 4 | 1.382459676 | 1.709143293E−5 | 63 |
| 10 | 0, [0, π] | FIX 3 | 2.404005432 | 1.570796827E−3 | 15 |
| 11 | 0, [0, π] | FIX 5 | 2.403939766 | 1.570846327E−5 | 31 |
| 12 | 0, [0, π] | SCI 3 | 2.404005432 | 1.570801327E−4 | 15 |
| 13 | 0, [0, π] | SCI 4 | 2.403939766 | 1.570846327E−5 | 31 |
| 14 | 0, [0, π] | SCI 5 | 2.403939437 | 1.571296329E−6 | 63 |
| 15 | 2, [0, 1] | FIX 4 | 1.718281172 | 5.000050000E−5 | 15 |
| 16 | 3, [0, π] | FIX 4 | 1.382459022 | 1.570801327E−4 | 31 |

**33 and 64. Large and small integrals.** Program: `f LBL 5`, `1`, `STO + 0`, `R↓`, `eˣ`, the factor, `×`, `g RTN`. Then `f SCI 9`, `0 STO 0`, `0 ENTER 1 f ∫ 5`:

| Check | Factor | X | Y | Samples |
|---|---|---|---|---|
| 33 | `EEX 5` | `1.718281 05` | `1.000000-04` | 63 |
| 64 | `EEX 3 CHS` | `1.718281-03` | `1.000000-12` | 63 |
| 64 | `EEX 2 0` | `1.718281 20` | `1.000000 11` | 63 |

**75. An integral that converges slowly.** Program: `f LBL 8`, `1`, `STO + 4`, `R↓`, `2`, `×`, `g INT`, `g RTN`. `0 ENTER 1 f ∫ 8` takes about 1 hour 20 minutes and gives X `0.5001`, Y `0.0001` and 4,095 samples in R4.

**32. LASTx and the limits.** Program: `f LBL 4`, `g RTN`.
- `0 ENTER 1 f ∫ 4`, `g LSTx`: `0.5000`, `0.5000`.
- `1 ENTER 1 f ∫ 4`, `x⇄y`: `0.0000`, `0.0000`.
- `1 ENTER 0 f ∫ 4`: `-0.5000`.

**63. An error inside the function.** Program: `f LBL 6`, `1`, `STO + 4`, `R↓`, `g F? 1`, `CHS`, `g CF 1`, `√x`, `g RTN`. `g SF 1`, `1 ENTER 4 f ∫ 6` shows `Error 0`. `←` shows `-2.5000`, the first sample with its sign changed. `CHS`, `R/S` goes on with the integral: X is `4.6667`, Y `0.0002`, and R4 holds 15 calls.

**1 and 114. Complex mode.** Both start with `5 ENTER 7 f I`, `ENTER ENTER ENTER`, so the whole stack holds 5 + 7i. The imaginary stack is cleared before each call:
- Check 1: program `f LBL 1`, `f Re⇄Im`, `g RTN`. `0 ENTER 1 f ∫ 1` shows `0.0000`.
- Check 114: program `f LBL 4`, `f Re⇄Im`, `R/S`, `g RTN`. `f FIX 9`, `0 ENTER 1 f ∫ 4` shows `0.000000000` at each of the first four stops.

## Readings the emulator does not follow

| Check | Keys | HP-15C | Emulator |
|---|---|---|---|
| 100 | `f FIX 9`, `3.908422867 eˣ` | `49.82031671` | `49.82031672`, the correctly rounded value |
| 28 | Program `f LBL 0`, `1/x`, `g RTN`. Then `0 ENTER 1 f SOLVE 0`, which shows `Error 0`, and `←`, `5`, `R/S` | `-1.0959  -91` | `Error 0` again |
| 52 | `2 ENTER 2 f DIM A`, `1 STO 1`, `1 CHS STO 0`, `RCL A` | `Error 3` | `0.0000`, the element A(1, 1) |
| 71 | In P/R mode: `STO f 1` | `001- 42  1` | `001-  42 1` |
| 12 | `2 ENTER 3 f DIM D`, `RCL MATRIX D` | `d     2   3` | `d     2  3` |

Except for check 100, the emulator agrees with the original firmware, run in a simulator, and the reading does not. Checks 12 and 71 differ by one blank, which is easy to miscount. In check 28 the calculator ran for several minutes, and was switched off and resumed on the way, which may explain the result. Check 52 has no explanation. None of these has been repeated on the calculator.
