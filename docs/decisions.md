# Design decisions and HP-15C behavior choices

Read this before changing number handling, stack behavior or display formatting. Entries marked *unverified* are best guesses that should be checked against a real HP-15C or the Owner's Handbook.

## Numbers

- **`Real` is a 10-digit decimal**, not `f64`. + − × ÷ and √ are exact with `u128` and rounded half away from zero, so 2 ÷ 3 × 3 is exactly 2. Overflow clamps to ±9.999999999E99 and sets flag 9; results below 1E−99 become 0.
- **No decimal crate:** `rust_decimal` cannot reach 1E99, and `bigdecimal` is more than this needs.
- **Transcendental functions** are computed in `f64` and rounded once to 10 digits. Converting the input to `f64` adds about 1E−16 of error, which a function magnifies near its sensitive points. Those points take an exact decimal offset first:
  - LN and LOG near 1 use `ln_1p(x − 1)`.
  - DEG and GRAD trig reduce the angle exactly modulo the quadrant and keep the `f64` argument at 45° or less, so sin 180° and cos 90° are exactly 0.
  - RAD trig reduces by π/2 held to 29 decimals, for |x| from 1 up to 10⁸. At 10⁸ and above it falls back to plain `f64`.
  - asin and acos near ±1, acosh near 1, and atanh near ±1 use identities on the exact distance from 1.
  - x! takes Γ(x + 1) from x itself, because x + 1 can need 11 digits. Near negative integers it uses the exact distance to the nearest integer.
- **Correlation r** in ŷ,r is computed in `f64`: exact decimal arithmetic rounds the square root early and is one digit off in the last place.
- **% and Δ%** avoid intermediate overflow: % multiplies mantissas into `u128`, and Δ% falls back to (x/y − 1)·100 when x − y overflows.

## Stack and entry

- **Stack lift** follows Appendix B (pp. 209–211), through `Op::lift_effect()`:
  - **Disable:** ENTER, CLx, ← (clearing X), Σ+ and Σ−.
  - **Neutral:** FIX/SCI/ENG, DEG/RAD/GRAD, GTO CHS nnn, SST, BST, MEM, USER, CLEAR PREFIX, CLEAR REG, CLEAR Σ, PSE, R/S and P/R.
  - **Enable:** every other operation, including STO, RCL and CHS on a finished number.
  - While a number is being keyed in, the digit-entry keys (digits, `.`, EEX, CHS, ←) leave the flag as it is.
- **Lift timing:** the lift happens when digit entry starts, so `2 ENTER 7` overwrites X, and `2 ENTER STO 1 7` lifts.
- **Errors:** an operation that fails shows `Error N` and leaves the stack and registers unchanged. The next key only clears the error.
- **Flag 9 (overflow blink):** it stays set until ← (which clears only the flag), ON, or CF 9. Other keys run normally and the display keeps blinking. A typed number that clamps sets flag 9 when entry ends.
- **Register I** is STO/RCL followed by TAN, with or without `f`.
- **A cancelled argument:** a key that is not valid after an instruction waiting for its argument (STO, RCL, GTO, LBL, FIX, HYP, SF and the others) cancels the instruction and is itself ignored: `RCL . SIN` does nothing, and the next key starts afresh. After `STO f` the only valid keys are TAN (I), COS ((i)), ENTER (RAN#), CHS (MATRIX), EEX (RESULT) and the A–E keys (`STO f √x` is STO A); after `RCL f`, SIN (DIM) as well. `STO g` and `RCL g` wait for a matrix letter or (i). After the `f` of any other pending instruction, CHS and EEX cancel it, so `GTO f CHS` is not GTO CHS.
- **`press_keys`** parses the whole sequence first, so an unknown mnemonic presses nothing.

## Display

- **Text format:** the text has no leading blank for positive numbers. Commas group thousands. During entry the decimal point is always shown (`123.`). SCI and ENG are written as mantissa, one space, then the exponent: `1.2346 05`, `-1.2346 -05`.
- **FIX** shows at most 10 digits, so a long integer part reduces the decimals. It switches to SCI for more than 10 integer digits, or when a non-zero value would round to all zeros.
- **SCI 7–9** round to n+1 digits but show at most 6 decimals; the hidden digits are cut, not rounded again. *Unverified.*
- **Overflow in FIX 4** shows `9.9999 99`: the rounding carry is clamped. *Unverified.*
- **RND** rounds to exactly what the display shows.

## Functions

- **x̄, s and L.R.** leave LASTx alone. ŷ,r, Σ+, Σ−, →P and →R set it.
- **CLEAR Σ** zeroes R2–R7 and X, Y, Z, T, but not LASTx. It is neutral for stack lift.
- **s** of identical values is 0, not an error.
- **tan at an exact pole** (90°, 270°, 100 grad) overflows: positive for a positive angle, negative for a negative one. *Unverified.*
- **Py,x and Cy,x** give Error 0 unless both arguments are integers in 0..10¹⁰ with x ≤ y.
- **→H.MS** can show 60 seconds when rounding to 10 digits produces it (1.999999999 → 1.596000000). *Unverified.*
- **RAN#** uses seed′ = (1574352261·seed + 1017980433) mod 10¹⁰, initial seed 0. STO RAN# takes the 10 mantissa digits of |X|. *Unverified constants.*

## Programming

- **Listing format:** an instruction lists as one to three 2-character fields: a keycode right-aligned (` 2`, `43`) or `.n` for a dotted register or label. Two fields are joined by a space (`43 32`, `44  0`), three by commas (`42,21,11`, `44,40,.3`). The `f` of an abbreviated sequence such as `STO f TAN` is never listed. Source: the listings in the Owner's Handbook, sections 6–10.
- **Abbreviated key sequences:** after a prefix that waits for its argument (STO, RCL, GTO, GSB, LBL, SF, CF, F?, TEST, x⇄, DSE, ISG, DIM, FIX/SCI/ENG, RESULT, STO MATRIX and RCL MATRIX), an `f` is accepted and ignored before TAN (I), COS ((i)), SIN (DIM), ENTER (RAN#) and the A–E keys, and, after a plain STO or RCL only, before CHS (MATRIX) and EEX (RESULT). Any other key after that `f` cancels the instruction. Source: Owner's Handbook p. 78.
- **Label numbers** follow the indirect-branching table (Owner's Handbook p. 107): 0–9 are labels 0–9, 10–19 are .0–.9, 20–24 are A–E. `Label` stores this number, so `GTO I` can use it directly.
- **Digit entry** ends with every instruction except the digit-entry keys and CLEAR PREFIX, including SST, R/S, P/R, MEM and USER pressed from the keyboard. Source: Appendix B (p. 209). Whether MEM and P/R end it is *unverified*.
- **Two-byte instructions** follow Appendix C (p. 218): LBL .n, GTO .n, SF/CF/F?, FIX/SCI/ENG, x⇄/DSE/ISG with R2–R.9, STO/RCL arithmetic, MATRIX n, STO MATRIX, the USER forms of STO/RCL {A–E, (i)}, and `STO g (i)` and `RCL g (i)`. GSB .n is one byte because the list omits it. *Unverified.*
- **Program memory** holds lines 001 to n as `Op`s; line 000 is the top and holds nothing. A recorded line goes after the current line and becomes current; ← deletes the current line and moves to the one before it, and does nothing at 000. SST wraps from the last line to 000, and BST from 000 to the last line. *That BST wraps is unverified.* Source: Owner's Handbook pp. 66–67 and 82–87.
- **P/R mode** records every programmable op, one line per key, digit-entry keys included. The nonprogrammable keys edit instead: ←, SST, BST, GTO CHS nnn, CLEAR PRGM and MEM. CLEAR PREFIX does nothing there, and USER toggles USER mode as in Run mode. Nothing in P/R mode changes the stack, LASTx, stack lift, registers or flags, except that ON still clears flag 9 as it does in any mode. A key that cancels a pending argument is ignored, so the key after it is recorded: `STO . SIN 7` records only the 7. The same happens after an error, where the first key only clears it. In Run mode, CLEAR PRGM moves to line 000 and keeps the program (p. 67), and BST and GTO CHS nnn move the current line while the display keeps showing X.
- **GTO CHS nnn** to a line above the last one is Error 4, in both modes.
- **The program display** is the line number, a dash (`u` for a USER-form matrix STO or RCL, as in the Advanced Functions Handbook listings), and the listing right-aligned in 8 characters: `001-42,21,11`, `009-   43 32`, `002-       2`, and `000-` for line 000. Source: pp. 68 and 80.
- **The memory pool** is the 64 registers R2–R65 (Appendix C, pp. 213–218). Data takes dd − 1 of them, and program memory takes pp = ⌈bytes ÷ 7⌉. A line that does not fit is Error 4 (p. 87). A DIM (i) that would take registers the program uses is Error 10. `memory::uncommitted_registers` is the one place that adds up what uses the pool. It counts the 5 registers of the complex stack and one register per matrix element; SOLVE and ∫ will be added there.
- **MEM** shows `dd uu pp-b`, for example `19 46 0-0`. The real calculator shows it only while the key is held; here it stays until the next key, and that key then runs normally. *The spacing of the text is unverified.*
- **ON** does not leave P/R mode or move the current line. The Handbook's "wakes up in Run mode" is about switching the calculator off, which the emulator does not model.

## Registers and flags

- **Allocation:** `dd` is the highest allocated data register, from 1 to 65, and starts at 19 (R.9). Any register above `dd` is Error 3, whether it is named directly (`STO .5` after `10 f DIM (i)`) or reached through (i). I always exists. Source: Owner's Handbook pp. 76–77 and 215–217.
- **DIM (i)** takes `dd` from the integer part of X, not from I. A value below 1 gives 1, and a value above 65 is Error 10. Shrinking discards the registers above `dd`; growing adds registers that hold zero. *Whether re-added registers hold zero is unverified.*
- **R20–R65** are reached only through (i), so `Reg` holds only R0–R9, R.0–R.9 and I, and every `Op` can be keyed in and listed. `Calculator::register_by_number` reads any data register by its indirect number.
- **Indirect numbers:** (i) and the indirect flag use the absolute value of the integer part of I (p. 106 and p. 109). Above 65, or above `dd`, (i) is Error 3; above 9 a flag is Error 6. FIX, SCI and ENG I clamp the digit count to 0–9 (p. 116).
- **Statistics with `dd` below 7:** Σ+, Σ− and CLEAR Σ are Error 3 (p. 49). x̄, s, L.R. and ŷ,r give Error 3 too. *That they do is unverified.*
- **ISG and DSE** read `±nnnnn.xxxyy` as the counter (the signed integer part), the limit `xxx` (decimals 1–3) and the step `yy` (decimals 4–5, with 0 meaning 1). Any decimals after the fifth are kept but ignored. The new counter is written back with the original fraction and its own sign: ISG on −1.00501 gives 0.00501. A negative value with a zero integer part, such as −0.00501, counts as counter 0, so ISG gives 1.00501. *Unverified.* The result is rounded to 10 digits like any other, so a large counter can lose fraction digits (ISG on 99999.00001 gives 100000), and the carry can even reach the counter (ISG on 0.9999999999 gives 100).
- **Flag 9:** SF 9 starts the overflow blink and CF 9 stops it. Flag 8 is complex mode: see "Complex numbers".

## Running programs

- **Position:** the current line is the line that runs next; at line 000 that is line 001. Source: p. 86, where SST after `GTO A` runs line 001, and pp. 113–114, where `GTO I` to line 015 runs that line. Moving past the last line, by running it or skipping it, acts as RTN (the automatic RTN).
- **Non-blocking execution:** `Calculator::step(max_ops)` runs at most `max_ops` lines and returns `Running`, `Paused` (after PSE; the front end waits about a second and calls `step` again) or `Stopped`. A PSE on the last line still reports `Paused`, with the position left on the PSE line; the next `step` runs the automatic RTN. A key pressed during that pause stops the program on the PSE line, so a later R/S pauses once more before the RTN. `step(0)` changes nothing. The display shows `running` while a program runs.
- **Each line runs like a key press,** through the same path, so digit entry, stack lift and flag 9 follow the keyboard rules. When a program stops, including at the automatic RTN, a number being keyed in is ended.
- **A key pressed while a program runs or pauses** stops it and is otherwise ignored. *Unverified.*
- **GTO and GSB** search forward from the line after the branch and wrap through line 000 (p. 77); a missing label is Error 4. GTO I and GSB I take a label index from a non-negative I (above 24 is Error 4), and a line number from a negative I (p. 109). *That GSB I goes to a line is unverified.* Seven pending returns are the limit, and the eighth GSB is Error 5 (p. 105). A GSB on the last line returns past the end, which acts as the automatic RTN.
- **R/S in a program** stops at the line after it, or at 000 if it is the last line. *Unverified.* An error stops the program at the failing line, so P/R mode shows it (p. 78).
- **From the keyboard:** GTO moves without running (p. 97). GSB clears the return stack and starts the program. R/S starts at the current line. RTN goes to line 000 and clears the return stack. SST runs one line with all the program rules, then stops; R/S and PSE just advance it. The line shown while SST is held down is not modelled.
- **The return stack is cleared** by RTN, GSB and CLEAR PRGM from the keyboard, by GTO CHS nnn, and by any edit in P/R mode, so a return line can never point into a changed program. *The real calculator may keep it after an edit or GTO CHS.*
- **`f A`–`f E`** run programs A–E (p. 69), and in P/R mode record `GSB A`–`GSB E` (`32 11`). *Recording GSB is unverified.* In USER mode (p. 79) the unshifted keys call the labels and `f` gives the printed functions. USER mode applies in P/R mode too, and ON keeps it.

## Complex numbers

- **Complex mode** is on exactly when flag 8 is set. SF 8, `f I` and Re⇄Im turn it on and create the imaginary stack (X, Y, Z, T and LASTx, all zero), which takes 5 registers from the pool; when 5 are not free the instruction is Error 10 and nothing changes (Owner's Handbook pp. 121 and 218). CF 8 discards the imaginary stack. The C annunciator shows complex mode.
- **`I`** makes X = (real Y, real X), drops both stacks and duplicates T (pp. 122–123). LASTx takes both parts of the old X. *Unverified.* **Re⇄Im** swaps real and imaginary X only (p. 124). **`(i)`** shows imaginary X until the next key, which then runs normally, as MEM does; outside complex mode it is Error 3. *Unverified.*
- **Both stacks move together:** lift, ENTER, x⇄y, R↓, R↑ and LASTx act on both (p. 131), functions that set LASTx save both parts, and a two-number function drops both. CHS, CLx, ←, STO and RCL act on the real part only (pp. 124–130).
- **A new number zeroes imaginary X,** after the lift, unless the last nonneutral operation was ← or CLx (pp. 124 and 128). ← and CLx clear the pending zeroing rather than merely not setting it: that is the only rule that fits both the diagram on p. 126 (`← 4 ENTER 7` gives 7 + 0i) and the one on p. 127 (`Re⇄Im ← 9` keeps the imaginary part).
- **Complex functions** (Owner's Handbook pp. 131–135; Advanced Functions Handbook pp. 59–62): + − × ÷ yˣ, √x, x², LN, LOG, eˣ, 10ˣ, 1/x, ABS, the trigonometric and hyperbolic functions and their inverses, →P and →R. Trigonometric functions use radians in complex mode; →P and →R convert X in place and use the angle mode, reducing the angle exactly so that 180° gives −r + 0i. Every other function uses the real parts and leaves the imaginary stack; one that drops the stack drops both stacks.
- **Principal branches** follow the figures on Advanced Functions Handbook pp. 60–62. On a cut the value is that of the solid side: √, LN and LOG take the upper side of the negative real axis (√−5 = 2.236i, LN −1 = iπ); SIN⁻¹ takes the lower side for x > 1 (arcsin 2.404 = 1.5708 − 1.5239i, Owner's Handbook p. 133) and, by odd symmetry, the upper side for x < −1; COS⁻¹ = π/2 − SIN⁻¹; TAN⁻¹ takes real part +π/2 above i and −π/2 below −i; COSH⁻¹ takes the upper side for x < 1; SINH⁻¹ and TANH⁻¹ follow from SIN⁻¹ and TAN⁻¹. The poles of TAN⁻¹ (±i) and TANH⁻¹ (±1) are Error 0.
- **Real arguments in complex mode** give exactly the real-mode result when every imaginary part is 0 and the real function is defined (Owner's Handbook p. 130), so 2³ is exactly 8. Where the real function would give Error 0, the complex value is returned instead: √−5, LN −1, arcsin 2.404. An undefined point (1/0, LN 0, 0ˣ with Re x ≤ 0, a pole) is Error 0. 0ˣ with Re x > 0 is 0. *Unverified.*
- **Accuracy:** + − × and x² are exact per component with one rounding (`Real::sum_of_products`); the other functions are computed in `f64` and rounded once per component. Integer powers up to 1024 use repeated multiplication, so (1+i)⁸ is exactly 16. The measured complex relative error stays below about 5×10⁻¹⁰, the final 10-digit rounding (target about 6×10⁻¹⁰, Advanced Functions Handbook p. 63). Angles are reduced exactly for eˣ, the trigonometric functions up to 10⁸ radians, for 10ˣ up to |Im z| = 10⁸, and in yˣ the part Re(x)·arg y is reduced exactly when y is a negative real or pure imaginary number. The rest of a yˣ angle (Im(x)·ln|y|, or any angle when y is a general complex number) is formed in plain `f64`, so above about 10⁶ radians it can lose a digit or two: 2^(i·10⁸) has a relative error of about 2×10⁻⁹.
- **Complex tests:** x=0 and TEST 0 compare X with 0 + 0i, TEST 5 and TEST 6 compare X and Y as complex numbers (p. 132); the other tests use the real parts.
- **Statistics in complex mode:** CLEAR Σ zeroes both stacks. *Unverified.* ŷ,r lifts the imaginary stack once and zeroes imaginary X and Y. After ← or CLx, x̄, s and L.R. keep the old imaginary X in both pushed values, because only the first push follows the no-zeroing rule. *Unverified.*

## Matrices

- **Values:** a stack register, LASTx, a storage register or I holds a number or the descriptor of matrix A–E; the imaginary stack holds numbers only. Descriptors move like numbers (ENTER, x⇄y, R↓, R↑, LASTx, CLx, STO, RCL, x⇄). Any operation that uses a descriptor as a number is Error 1 and changes nothing (Owner's Handbook, Appendix A), except that a descriptor in I selects a matrix for (i), DIM I, RCL DIM I, GTO I and GSB I; a matrix operation given a number where it needs a descriptor, such as STO RESULT, is Error 11 (p. 208). Until the matrix operations exist (Milestone 5 step 2), + − × ÷, CHS, 1/x, Py,x and Cy,x with a descriptor and MATRIX 2–9 are Error 1 too. `Calculator::x()` and the other number accessors return 0 for a descriptor; `x_value()` and the other `*_value()` accessors return the value itself.
- **Matrix memory:** matrices A–E start 0×0; each element takes one register from the shared pool, so with nothing else in use at most 64 elements fit (Owner's Handbook p. 141 and Appendix C). A DIM or copy that does not fit is Error 10, and so will a result matrix that does not fit (Milestone 5 step 2).
- **Keys** (Owner's Handbook pp. 138–150 and the Advanced Functions Handbook listings): DIM is `f SIN`, MATRIX is `f CHS`, RESULT is `f EEX`, and A–E are the √x, eˣ, 10ˣ, yˣ and 1/x keys (keycodes 11–15). MATRIX n and STO MATRIX are two bytes (Appendix C p. 218); DIM, RCL DIM, RCL MATRIX, RESULT, STO RESULT and RCL RESULT are one. *RCL RESULT's listing `45 26` is inferred; no Handbook listing shows it.*
- **DIM A–E** uses the integer parts of |Y| rows and |X| columns, and either one being 0 gives 0×0. Redimensioning keeps the elements in row order, drops extras and adds zeros (pp. 142–143). DIM and a fill clear the LU flag; a copy carries it over.
- **Elements** (Owner's Handbook pp. 144–147 and 173): STO and RCL A–E or (i) use the element at row int(R0), column int(R1); `STO g` stores Z at row Y, column X, and `RCL g` recalls the element at row Y, column X, as the stack diagrams on p. 176 show, without touching LASTx. STO and RCL arithmetic, x⇄, ISG and DSE also work on the element at R0, R1. A row or column outside the matrix (including 0 or a negative number) is Error 3, a descriptor in R0, R1, or the Y and X of a g form is Error 1, and storing a descriptor into an element is Error 1. *Unverified.* Storing one element keeps the LU flag.
- **USER mode:** after each STO or RCL of an element, R1 moves to the next column, then to column 1 of the next row, and after the last element R0 and R1 return to 1 (pp. 144–146). A STO or RCL {A–E, (i)} keyed in in USER mode is a separate two-byte instruction (even with a number in I, so such a line lists with `u` and is one byte longer than the plain form) that always auto-increments and skips the next program line when it wraps to 1,1 (p. 176). With a number in I, the USER form of STO/RCL (i) acts on the register and neither increments nor skips. *Unverified.*
- **Descriptors in I** (pp. 173–174): `DIM I` and `RCL DIM I` use the matrix in I and are Error 11 with a number in I (Appendix A); GTO I and GSB I go to the label with the matrix's letter. `STO g (i)` and `RCL g (i)` with a number in I are Error 11. *Unverified.* The keycodes of `STO g (i)` (`44,43,24`), `RCL g (i)` (`45,43,24`), `DIM I` (`42,23,25`) and `RCL DIM I` (`45,23,25`) are inferred from the listed ones.
- **The descriptor display** is the name at the left and the row and column counts right-aligned in four characters each: `A     2   3`. B and D show as `b` and `d`, as the seven-segment display draws them (pp. 140 and 149 show `b`; `d` is inferred). A matrix in LU form shows two dashes after the name: `C--   8   8`. *The exact spacing is unverified.*
- **Tests on descriptors** (p. 174): x=0 is false and TEST 0 true for a descriptor in X; TEST 5 and TEST 6 compare names, and a descriptor never equals a number (*unverified*: p. 174 does not say). A test against 0 looks only at X; a test comparing X and Y with a descriptor in either is Error 1.

## Program files

- **Saving and loading programs as text** is an addition: the real HP-15C cannot do it. `Calculator::save_program` and `Calculator::load_program` work on text; reading and writing files is left to front ends.
- **The format** is the Owner's Handbook listing, one line per instruction, with the mnemonic as a comment: `001-42,21,11  # LBL A`. A USER-form line keeps its `u`: `004u   45 11  # USER RCL A`; without the `u` the same keycodes load as the plain form, and a `u` on any other instruction is an error. A `#` header comment gives the line and byte counts. `#` starts a comment anywhere, and blank lines are ignored.
- **Loading is lenient where it is safe.** Line numbers are optional; when present they must count up from 001, so a missing or repeated line is caught. A `000-` (or `000u`) line before the first instruction is skipped. Fields are separated by commas or spaces. A line number is digits followed by `-` or `u`, or three or more digits followed by whitespace or the end of the line; so `43 32` is never read as a line number, and `100,2` is an unknown keycode.
- **Decoding goes through the parser:** each line's keycodes are pressed into a fresh parser, with USER mode on for a `u` line and off otherwise. The line must give exactly one programmable instruction whose own listing equals the line, so `44 25` loads as STO I and `42 11` is rejected.
- **A load replaces all of program memory,** moves to line 000, clears the return stack and stops a running program. Registers, stack, flags, P/R mode and USER mode are unchanged. A program that does not fit the pool with the current `dd` is rejected, naming the first line that does not fit. On any error the old program stays.

## State

- **The `serde` feature** serializes the whole `Calculator`. Deserializing checks the invariants of `Real`, `Entry`, `Reg`, `Label`, `FlagArg`, the digits of a pending GTO CHS and `Memory` (`dd` from 1 to 65, with exactly `dd + 1` data registers), so bad saved state is rejected instead of causing a panic.
- **Saved programs:** deserializing also rejects a current line past the end, a line that is not programmable or has a field out of range, more than 448 program bytes, data registers, program memory, the complex stack and matrix elements that together need more than the 64-register pool, the `(i)` display outside complex mode, in P/R mode or together with MEM, a matrix whose element count is not rows × columns or with only one of rows and columns 0, more than 64 matrix elements, an LU flag on a non-square matrix, more than 7 pending returns or a return line outside the program, flag 8 and the imaginary stack disagreeing, a running program in P/R mode or with an error showing, and a pending automatic RTN after a last-line PSE when the program is not paused.
- **Format stability:** the format is not stable yet. State saved before Milestone 5 does not load, because `Calculator` gained the program memory, P/R mode, the run state, the return stack, USER mode, the imaginary stack and the matrices.
