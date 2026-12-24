# Behavior and design decisions

Read this before changing how the emulator computes, displays or runs something. It records the choices that the code alone does not explain: what the calculator does where the Handbooks are silent, and why the code is built the way it is.

The emulator reimplements the calculator's behavior and contains no HP code. Its rules come from three sources:

- **The Handbooks.** Page numbers refer to the *HP-15C Owner's Handbook*, or with "AFH" to the *Advanced Functions Handbook*; [reference.md](reference.md) says where to find them.
- **An original HP-15C.** "Check 35" is a keystroke check in [hardware-checks.md](hardware-checks.md).
- **The original firmware, run in a simulator.** It showed the internal arithmetic, SOLVE's search and ∫'s sampling, which a real calculator does not display. Only the rules learned from it are in this repository. "The firmware" below means this source.

*Unverified* marks a best guess that none of the three confirms. [known-differences.md](known-differences.md) lists where the emulator and the calculator are known to differ.

## Numbers

- **`Real` is a 10-digit decimal,** not an `f64`. + − × ÷ and √ are exact in `u128` and rounded half away from zero, so 2 ÷ 3 × 3 is exactly 2. Overflow clamps to ±9.999999999E99 and sets flag 9. Results below 1E−99 become 0.
- **No decimal crate:** `rust_decimal` cannot reach 1E99, and `bigdecimal` is more than this needs.
- **Transcendental functions** are computed in `f64` and rounded once to 10 digits. Converting the input to `f64` adds a relative error of about 1E−16, which a function magnifies near its sensitive points, so those take an exact decimal offset first:
  - LN and LOG near 1 use `ln_1p(x − 1)`.
  - DEG and GRAD trigonometry reduces the angle exactly to its quadrant, so sin 180° and cos 90° are exactly 0.
  - RAD trigonometry reduces by π/2 held to 29 decimals, for |x| from 1 up to 10⁸.
  - SIN⁻¹ and COS⁻¹ near ±1, COSH⁻¹ near 1 and TANH⁻¹ near ±1 use the exact distance from 1.
  - x! takes Γ(x + 1) from x itself, because x + 1 can need 11 digits.
- **13-digit arithmetic:** matrices, SOLVE, ∫, the radius of →P and the absolute value of a complex number compute as the firmware does, with 13 digits cut toward zero inside a routine and 10 rounded digits in a register. The type is `Wide` in `math/wide.rs`.
- **Exact ties,** results that lie exactly between two 10-digit numbers, round away from zero, as in the firmware's + − × ÷ and complex ÷. Some functions differ:
  - The radius of →P and the complex absolute value round down, because the 13-digit arithmetic cuts the digits that make the tie. →R rounds down too, such as half of an odd radius at 30° or 60°.
  - yˣ rounds to an even last digit. The firmware goes either way, as its own logarithm happens to err. This rule agrees with it in 60% of 364 ties tried, and rounding away from zero in 41%.

## Digit entry

- **At most 10 digits.** The leading 0 of a number keyed in from `.` counts as one, so `.` followed by ten 9s keeps nine.
- **Leading zeros** are kept, shown with thousands separators, and count towards the 10 digits (checks 82 and 88).
- **The decimal point** shows only if `.` was pressed: `3`, not `3.` (checks 37 and 67).
- **CHS on a zero** being keyed in is ignored, and no sign comes back when a digit follows (check 89). If ← leaves only zeros after a minus sign, the sign is dropped. CHS on a finished zero does nothing either, so after `CLx CHS` the next number still overwrites X.
- **EEX:**
  - The display shows at most seven mantissa digits beside the exponent, cut. The number keeps every digit typed (checks 8, 35 and 112).
  - A mantissa of zeros only, however many, becomes 1 (checks 36, 67, 69 and 82).
  - With a nonzero mantissa, EEX is ignored when more than seven digits precede the point, leading zeros included, or when the first seven digits are all zeros. Entry goes on as if it had not been pressed (check 8).
  - ← removes the digits of the exponent, then its minus sign, then the exponent: `1 EEX CHS 2` goes through `-00` and ` 00`.
- **What ends entry:** every instruction except the digit-entry keys (digits, `.`, EEX, CHS, ←), including MEM, P/R, USER and CLEAR PREFIX (Appendix B, p. 209; checks 9, 37 and 38). SST on a digit line leaves the entry open, and the next digit line continues the number, as in a running program (checks 72 and 99).

## Stack

- **Stack lift** follows Appendix B (pp. 209–211), through `Op::lift_effect()`:

  | Effect | Instructions |
  |---|---|
  | Disable | ENTER, CLx, ← (clearing X), Σ+, Σ− |
  | Neutral | FIX, SCI, ENG, DEG, RAD, GRAD, GTO CHS nnn, SST, BST, MEM, USER, CLEAR PREFIX, CLEAR REG, CLEAR Σ, PSE, R/S, P/R |
  | Enable | everything else, including STO, RCL, and CHS on a finished number other than zero |

  The lift happens when digit entry starts, so `2 ENTER 7` overwrites X and `2 ENTER STO 1 7` lifts.
- **LASTx** is left alone by STO and RCL arithmetic (p. 212, check 107), `f I` (checks 3 and 108), x̄, s, L.R. and RCL Σ+ (check 46).
- **CLEAR Σ** zeroes R2–R7 and X, Y, Z and T, but not LASTx or the imaginary stack (check 51).

## Errors and overflow

- **An operation that fails** shows its error and changes nothing. The next key only clears the error. The text has the number right-aligned in two cells, ` Error  3` or ` Error 10`, as in the firmware.
- **Overflow** sets flag 9, and the display blinks until ← (which then clears only the flag), ON or CF 9. Other keys run normally.
- **Cancelling an instruction:** a key that does not fit an instruction waiting for its argument cancels it, and then acts as a fresh key: `GTO SIN` is SIN (check 31b), and `GTO R/S` runs the program (check 43). After the `f` inside an instruction, the key acts as if pressed right after that `f`: `GTO f SIN` starts DIM (checks 41, 65 and 71). After `STO g` and `RCL g` it acts as if pressed after `g`: `STO g TAN` is TAN⁻¹. ON resets the parser.
- **← that cancels an instruction** also acts as a key. In Run mode it clears X, even with a number being keyed in or the display blinking: `5 6 STO ←` leaves 0. In P/R mode it deletes the line. After the `f` of an instruction it is CLEAR PREFIX.

## Display

The LCD has a sign cell and 10 digit cells. A `.` or `,` shares the cell before it, and blank cells fill the gaps.

- **An exponent** takes the last three cells, with the mantissa at the left: `1.0000   15`, `1.000000-04`. SCI and ENG therefore show at most seven mantissa digits. The number is rounded to n + 1 digits first, and digits past the seventh are cut: 1.23456789 in SCI 9 shows `1.234567 00`.
- **FIX** shows at most 10 digits, so a long integer part takes places from the decimals. It switches to SCI above 10 integer digits, and when a nonzero number would round to all zeros.
- **Rounding past E99:** a number that would round past 9.999999999E99 is not rounded. The display shows its first seven digits, and RND leaves it unchanged (checks 7 and 111).
- **MEM** shows `dd uu pp-b` with the first three fields right-aligned in two cells: `19 46  0-0`, ` 1 64  0-0` (checks 11, 11b and 39).
- **A matrix descriptor** has the letter in the first cell, the rows right-aligned in the next six and the columns in the last three: `A     2  3`. An LU form has two dashes after the letter: `A--   2  2`. B and D show as `b` and `d`.
- **A program line** has four cells for the number and its dash, and the keycodes right-aligned in the other six. A field is two cells, or a blank cell with the point and a digit for `.n`. Three fields are joined by commas and two by a blank cell. A single digit in the second of two fields is not padded: `001-  44 1`, `001-  44 .3`, `001-42,21, .2` (checks 40, 66 and 70).
- **`running`** starts in the second digit cell, as ` Error  0` does. The firmware puts it there.
- **Segments:** the app draws the seven-segment characters itself, with the segments the firmware lights and the proportions of a photo of an HP-15C. The `r`, `u` and `n` of `running` are in the upper half of the cell, and those of `Error` and `null` in the lower half.
- *Unverified:* the shape of the comma's tail, and the `u` of a program line (`001u 44 11`). The app draws that `u` in the lower half, from memory of the calculator, but the firmware lights the upper half.
- **Annunciators:** HYP and an instruction that waits for its argument light nothing (check 10), except that `STO g` and `RCL g` keep the `g` lit. A front end can read `Calculator::pending()` instead.
- **Digit separators:** the calculator swaps `.` and `,` when ON/. is pressed (p. 61). Switching off is not modeled, so the swap is a method, `Calculator::swap_digit_separators`. It changes numbers and the keycodes of program lines, but not MEM, descriptors or program files (checks 5, 6, 6b and 40).

## Held keys

Most keys act when they go down (check 85). `Calculator::hold(key)` puts a key down and `Calculator::release()` lets it go; `press` is a whole keystroke.

- **Shown while held:** MEM; `f (i)`, the imaginary part of X (p. 124); `f CLEAR PREFIX`, the 10 mantissa digits without a sign (p. 60, check 84); and BST in Run mode, the line it moved to (check 87). After `press`, the first three stay until the next key, so that a typed key can be read.
- **Acting on release,** in Run mode only: SST shows its line and then runs it (p. 83). The key that ends an instruction on a matrix element shows the element, `A  1,1` (p. 144, check 86). The instructions are STO and RCL in all their forms, x⇄, DSE and ISG, with a matrix letter or with (i) when I holds a descriptor. A matrix operation shows the descriptor of its result as it is before the operation (p. 149).
- **`null`:** after about 3 seconds an element or a matrix operation shows `null`, with no annunciator lit, and does nothing on release (check 86), except that a number being keyed in has ended. The core has no clock, so the front end calls `Calculator::hold_timeout()`, or lets `Driver` do it.
- **Errors while held:** an element that does not exist shows its error when the key goes down, and so does a matrix operation that fails, except that Error 10, and Error 0 for a 0 on the diagonal of an LU form, wait for the release. An error that depends on the value of the element, such as `STO ÷ A` by 0, also waits.

A held SST or BST does not scroll through the program in P/R mode, as it does on the calculator.

## Functions

- **Poles that overflow:** TANH⁻¹ of ±1 is ±9.999999999E99 with flag 9 set, and Error 0 only beyond that, as the Handbook lists it. x! of a negative integer is −9.999999999E99 with flag 9 set.
- **tan at an exact pole** overflows to +9.999999999E99 whatever the sign of the angle (checks 13 and 110).
- **→H.MS** works in two passes, with every operation rounded to 10 digits: step(v) = int(v) + 0.6 × frac(v), and the result is step(step(|x|) × 100) ÷ 100 with the sign of x. This model is fitted to checks 14 and 109; it is not taken from HP's routine. →H is exact and rounded once.
- **RAN#** uses seed′ = (1574352261 × seed + 1017980433) mod 10¹⁰, with an initial seed of 0. STO RAN# drops the sign. Below 1 the seed is the first ten decimals, cut; from 1 up it is the mantissa as a fraction, so 12.5 gives 0.125 (pp. 48–49, check 106).
- **Py,x and Cy,x** give Error 0 unless both arguments are integers from 0 to 10¹⁰ with x ≤ y.
- **Correlation r** in ŷ,r is computed in `f64`, because exact decimal arithmetic rounds the square root early and is off by one in the last digit. **s** of identical values is 0.
- **% and Δ%** avoid overflow in intermediate results.
- **RCL Σ+** puts Σx from R3 in X and Σy from R5 in Y. The sentence on p. 50 names the registers in a garbled order; AFH p. 46 uses this one. It lifts the stack as two recalls do.

## Registers and memory

- **The pool** is the 64 registers R2–R65 (Appendix C, pp. 213–218), shared by data registers, program lines (7 bytes each register), matrix elements (one register each), the imaginary stack (5), SOLVE (5) and ∫ (23, also when it runs together with SOLVE). `memory::PoolUsage` is the one place that adds it up.
- **`dd`** is the highest data register, from 1 to 65, at first 19 (R.9). A register above it is Error 3, by name or through (i). DIM (i) takes `dd` from the integer part of X. A value below 1 gives 1, a value above 65 is Error 10, and registers added again hold zero (check 17).
- **R20–R65** can be reached only through (i), so `Reg`, the argument of an instruction, does not name them. `StorageRegister` names any register.
- **Indirect numbers** use the absolute value of the integer part of I (pp. 106 and 109). FIX, SCI and ENG I clamp the digit count to 0–9 (p. 116).
- **ISG and DSE** read `nnnnn.xxxyy` as counter, limit and step (0 means 1), and keep any decimals after the fifth. A negative number with a zero integer part, such as −0.00501, counts as counter 0 (check 15). The result is rounded to 10 digits, so a large counter can lose its fraction.
- **Statistics with `dd` below 7** are Error 3 (p. 49, check 16).
- **Instruction sizes** follow Appendix C (p. 218), except that GSB .n also takes two bytes (check 45).

## Programs

- **Position:** the current line runs next; at line 000 that is line 001. Running past the last line acts as RTN and, like RTN, enables stack lift. A skip on the last line goes on at line 001.
- **Stopping past the last line,** with SST or with R/S as the last line, leaves the position at line 000 and the returns pending. The next SST or R/S takes them first: it goes on after the GSB, or gives f(x) to a SOLVE or ∫. A number that SST keyed in from the last line stays open.
- **`Calculator::step(max_ops)`** runs at most `max_ops` lines and returns `Running`, `Paused` (after PSE) or `Stopped`, so an endless program cannot hang the caller. Each line runs through the same code as a key press, so digit entry, stack lift and flag 9 follow the same rules.
- **A key pressed while a program runs** stops it and does nothing else (check 19).
- **Branches** search forward from the line after the branch and wrap around (p. 77). GTO I and GSB I take a label from a positive I and a line number from a negative one (p. 109, check 21). Between −1 and 0 it is label 0. `Label` holds the number of the indirect-branching table (p. 107): 0–9, then .0–.9 as 10–19, then A–E as 20–24.
- **An error** stops the program at the failing line. R/S in a program stops at the line after it (check 20).
- **Pending returns** are cleared from the keyboard by RTN, GSB, GTO, GTO CHS nnn and CLEAR PRGM, and by any edit (checks 23, 23b and 44), so a return never points into a changed program. The limit is seven (p. 105).
- **P/R mode** records every programmable key. ←, SST, BST, GTO CHS nnn, CLEAR PRGM and MEM edit or show the program instead. SST and BST wrap at the ends (check 18). Nothing changes the stack, the registers or the flags, except that ON still clears flag 9.
- **Abbreviated sequences** (p. 78): the `f` before TAN (I), COS ((i)) and the letters may be left out after an instruction that takes them. The listing never shows it.

## Complex numbers

- **Complex mode** is on exactly when flag 8 is set. SF 8, `f I` and Re⇄Im turn it on and create the imaginary stack; Error 10 if 5 registers are not free (pp. 121 and 218).
- **Both stacks move together** (p. 131). CHS, CLx, ←, STO and RCL act on the real part only (pp. 124–130).
- **A new number zeroes imaginary X,** after the lift, unless the last operation that was not neutral was ← or CLx. ← and CLx clear a pending zeroing, which is the only rule that fits the diagrams on both p. 126 and p. 127.
- **Angles:** the trigonometric functions use radians in complex mode, and →P and →R the angle mode.
- **Principal branches** follow AFH pp. 60–62. A point on a cut takes the value of the side drawn solid: √, LN and LOG the upper side of the negative real axis, SIN⁻¹ the lower side for x > 1.
- **Real arguments** give the real-mode result when every imaginary part is 0, so 2³ is exactly 8. Where the real function would be Error 0, the complex value is given instead: √−5, LN −1. An undefined point is Error 0 (p. 130, checks 49 and 80). The poles of TAN⁻¹ (±i) and TANH⁻¹ (±1) overflow instead: the infinite part is ±9.999999999E99 and the other part 0.
- **Accuracy:** + − × and x² round once for each part. The other functions are computed in `f64`, with a relative error of about 5×10⁻¹⁰. A yˣ whose angle is above about 10⁶ radians can lose a digit or two.
- **Tests:** x=0, TEST 0, TEST 5 and TEST 6 compare complex numbers (p. 132), and the others the real parts.
- **Statistics:** x̄ and RCL Σ+ push twice. So do s and L.R. After ← or CLx, both pushed values keep the old imaginary X (check 50). ŷ,r lifts the imaginary stack once and zeroes imaginary X and Y (check 81).

## Matrices

### Values and elements

- **A register holds a `Value`,** a number or the descriptor of a matrix. `Real::try_from(value)` fails for a descriptor, so it cannot be taken for the number 0. The imaginary stack holds only numbers. A descriptor used as a number is Error 1, and a number where a matrix is needed Error 11.
- **Row and column** are the absolute values of the integer parts of R0 and R1, or of Y and X in the `g` forms. Outside the matrix is Error 3. A descriptor as the row or column is Error 1, unless the other one is 0 or the column is 100 or more, which is Error 3.
- **USER mode** moves R1, then R0, to the next element after each STO or RCL, and after the last one sets both to 1 (pp. 144–146). In a program, that last step skips the next line (p. 176). The register that moves keeps its sign and fraction: −1.5 becomes −2.5. STO and RCL of an element keyed in in USER mode are instructions of their own, shown with `u` in the listing.
- **With a number in I,** `STO g (i)` and `RCL g (i)` use register (i). They consume the row and the column but ignore them, even if they are descriptors (checks 25, 25b, 25c and 54). The USER forms of STO (i) and RCL (i) then leave R0 and R1 alone (checks 53 and 78).
- **DIM** keeps the elements in row order, drops extra ones and adds zeros (pp. 142–143). A row or column count of 0 gives a 0×0 matrix.
- **Tests:** a descriptor is not 0 and never equals a number. TEST 5 and TEST 6 compare two descriptors by name (p. 174, check 55). Other tests that compare X with Y are Error 1.

### Operations

- **Where results go:** + − × ÷, 1/x, MATRIX 5 and MATRIX 6 store in the result matrix. CHS, MATRIX 4 and the complex transforms change the matrix in X. MATRIX 7, 8 and 9 put a number in X.
- **Errors** come in a fixed order: Error 11 (Appendix A), Error 10 (no room), Error 0. An operation that fails changes nothing, including the LU form of X.
- **A 0×0 matrix** is not an error by itself. Its norms are 0, its determinant is 1, and every other result is 0×0 (checks 56, 68 and 77).
- **Number ÷ matrix** is the inverse with each element multiplied by the number (checks 27 and 57). A matrix divided by itself is not exactly the identity (check 58).
- **Precision** is the firmware's, digit for digit. The rules are in the documentation of `math/linalg.rs`, with the order of the terms on each function. Check 62 confirms them on a real calculator.
- **Complex matrices** are held as ZC (m × 2n, the parts in adjacent columns), ZP (2m × n, real above imaginary) or Z̃ (2m × 2n). Py,x turns ZC into ZP, Cy,x turns it back, and MATRIX 2 and 3 convert between ZP and Z̃ (pp. 160–172).

### LU form

- **What makes one:** matrix ÷ matrix replaces X by its LU decomposition, and MATRIX 9 leaves one in the result matrix (AFH pp. 82–84). ÷, 1/x and MATRIX 9 use a matrix in LU form as it is; everything else sees plain elements. It is Doolittle's method with partial pivoting; on a tie the upper row is the pivot (check 59).
- **The row exchanges** are kept in a record on `Matrix`: for each column, the row chosen as its pivot, counted from 0. The calculator hides that entry in the sign of the diagonal element (AFH p. 83).
- **Writing an element** follows from this, in `Matrix::set`. A number written to a diagonal element sets its entry to 0. The matrix is an LU form while the entry of the second column is not 0, so only a write to element (2, 2) clears the form, and a 1×1 matrix never has one (checks 76 and 90 to 98).
- **The sign of the determinant** flips for every column whose entry is not its own row. 1/x and ÷ ignore the entry of the last column.
- **A zero pivot** is replaced during the decomposition by 10⁻¹⁰ times the power of ten of the largest element in its column (checks 26, 26b and 61), so a singular matrix has a small determinant instead of 0. A 0 written into the diagonal afterwards is not replaced, and gives Error 0 for 1/x and ÷.

## SOLVE and ∫

Both run the function through the program executor. `math/solve.rs` and `math/integrate.rs` only choose the next x, and their module documentation explains the methods and formulas.

- **Before each call** x fills X, Y, Z and T. In complex mode the imaginary stack is zeroed too, and only the real part of the result is used (AFH p. 63, checks 1, 2 and 114).
- **SOLVE's first calls** are at the estimate in Y, then at the one in X (check 29b). If both are the same, the first call is at that value moved by one unit in its seventh digit, away from zero (checks 29 and 29c).
- **Results of SOLVE:** the root in X, the previous estimate in Y and the function value in Z (p. 192). Without a root it is Error 8, or, in a program, it skips the next line.
- **Results of ∫:** the integral in X, its uncertainty in Y and the limits in Z and T (pp. 201–202). LASTx holds the current approximation while it runs (p. 257). Equal limits give 0 with the uncertainty 0.
- **The uncertainty** comes from the display format: each sample adds half a unit in the last digit that the display would show of it (pp. 245–248).
- **From the keyboard,** starting either one clears the pending returns. In a program it needs a return of its own and one for each call (p. 192), or it is Error 5. SOLVE inside SOLVE and ∫ inside ∫ are Error 7, but each works inside the other.
- **An error in the function** stops at the failing line, and R/S runs that line again and goes on (checks 28b and 63). A descriptor returned by the function is Error 1 and ends the SOLVE or ∫, which differs from the firmware (see [known-differences.md](known-differences.md)).
- **SST** on a SOLVE or ∫ line also runs the function's LBL line. SST on the function's RTN stops at that line for the next call (check 72).
- **Limits that are the emulator's own:** a search ends after 100,000 calls (`solve::MAX_EVALUATIONS`) and an integration after 65,535 samples (`integrate::MAX_ITERATIONS`). They stop a function that would otherwise run for ever.

## Program files

`Calculator::save_program` writes a program as text and `Calculator::load_program` reads it. The crate's documentation describes the format under "Program text".

```text
001-42,21,11  # LBL A
002-   43 11  # x²
003-   43 32  # RTN
```

- **The format is the Owner's Handbook listing,** so a printed program can be typed in from its line numbers and keycodes. The names are only comments.
- **Loading presses the keycodes into a fresh parser,** so there is one decoder. A line must give exactly one instruction whose own listing equals the line, which rejects a line such as `42 11`.
- **A load that fails** changes nothing. One that succeeds replaces the whole program, moves to line 000 and stops a running program.

## Saved state

- **The `serde` feature** saves the whole `Calculator`, including a SOLVE or ∫ in progress. Loading checks every invariant and rejects a state that the calculator cannot be in, so bad data cannot cause a panic later.
- **The format is not stable.** Another version may not load it. The app therefore also saves the program as text, and falls back to it.
- **13-digit values** are saved as text such as `-123E-5`, so any parser reads them back exactly.

## Core and front end

- **Every calculator rule is in `hp15c-core`,** and so is what any front end needs: the LCD cells, the labels and positions of the keys, the register names and the timing. The app only draws and forwards keys.
- **The core has no clock.** `Driver` takes the time as an argument. It does not own the `Calculator`, so a front end can read, save or replace it; after replacing it, call `Driver::reset`.
- **eframe/egui** lets one Rust code base run on the desktop and in a browser. The app code therefore uses egui's clock and never `std::time::Instant`, threads or files.
- **`⇄`** stands for the exchange sign everywhere, although the calculator prints `≷`, because it is clearer.
- **Typed keys** are whole keystrokes, except Enter and Backspace, which can be held. Each finger on a touch screen is followed on its own, because with two thumbs one key goes down before the last comes up.

## Code conventions

- **`math::linalg` is private to the crate.** Its functions take slices with separate dimensions, which nothing checks. Front ends do matrix arithmetic through `Calculator`.
- **A conversion that cannot fail** uses `.or_invariant(fallback)` from `invariant.rs`. If it fails after all, debug builds panic and release builds use the fallback. A default that input or saved state can reach is a plain `unwrap_or`.
- **Release builds count these fallbacks,** because the result may look plausible and be wrong. `Calculator::internal_errors` returns the count, so a front end can warn. The count goes through a thread-local counter, since passing a flag up would change most signatures in `math/`. It is not saved, and it does not affect equality.
