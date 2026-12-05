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

- **Stack lift:** ENTER, CLx, ← (clearing X), Σ+ and Σ− disable lift. FIX/SCI/ENG, STO, DEG/RAD/GRAD, CLEAR PREFIX and CHS during entry are neutral. CHS on a finished number, and every other operation, enable it.
- **Lift timing:** the lift happens when digit entry starts, so `2 ENTER STO 1 7` overwrites X, and `2 STO 1 7` lifts.
- **Errors:** an operation that fails shows `Error N` and leaves the stack and registers unchanged. The next key only clears the error.
- **Flag 9 (overflow blink):** it stays set until ← (which clears only the flag), ON, or CF 9. Other keys run normally and the display keeps blinking. A typed number that clamps sets flag 9 when entry ends.
- **Register I** is STO/RCL followed by TAN, with or without `f`.
- **A cancelled argument:** an invalid key after STO, RCL, FIX, SCI, ENG, HYP or HYP⁻¹ cancels the instruction and is ignored. After `STO f` the only valid key is TAN (I) or ENTER (RAN#).
- **`press_keys`** parses the whole sequence first, so an unknown mnemonic presses nothing.

## Display

- **Text format:** the text has no leading blank for positive numbers. Commas group thousands. During entry the decimal point is always shown (`123.`). SCI and ENG are written as mantissa, one space, then the exponent: `1.2346 05`, `-1.2346 -05`.
- **FIX** shows at most 10 digits, so a long integer part reduces the decimals. It switches to SCI for more than 10 integer digits, or when a non-zero value would round to all zeros.
- **SCI 7–9** round to n+1 digits but show at most 6 decimals; the hidden digits are cut, not rounded again. *Unverified.*
- **Overflow in FIX 4** shows `9.9999 99`: the rounding carry is clamped. *Unverified.*
- **RND** rounds to exactly what the display shows.

## Functions

- **x̄, s and L.R.** leave LASTx alone. ŷ,r, Σ+, Σ−, →P and →R set it.
- **CLEAR Σ** zeroes R2–R7 and X, Y, Z, T, but not LASTx, and enables lift.
- **s** of identical values is 0, not an error.
- **tan at an exact pole** (90°, 270°, 100 grad) overflows: positive for a positive angle, negative for a negative one. *Unverified.*
- **Py,x and Cy,x** give Error 0 unless both arguments are integers in 0..10¹⁰ with x ≤ y.
- **→H.MS** can show 60 seconds when rounding to 10 digits produces it (1.999999999 → 1.596000000). *Unverified.*
- **RAN#** uses seed′ = (1574352261·seed + 1017980433) mod 10¹⁰, initial seed 0. STO RAN# takes the 10 mantissa digits of |X|. *Unverified constants.*

## State

- **The `serde` feature** serializes the whole `Calculator`. Deserializing checks the `Real`, `Entry` and `Reg` invariants, so bad saved state is rejected instead of causing a panic.
- **Format stability:** the format is not stable yet. State saved before Milestone 2 does not load, because the random seed field is new.
