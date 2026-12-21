//! The four-level operational stack, LASTx, the stack-lift flag and, in complex mode,
//! the imaginary stack.

use crate::error::Error;
use crate::matrix::Value;
use crate::number::Real;
use std::fmt;

/// One of the five real stack registers: X, Y, Z, T and LASTx.
///
/// [`Calculator::stack`](crate::Calculator::stack) reads one. Its `Display` text is the
/// name the calculator uses: `X`, `Y`, `Z`, `T` or `LASTx`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Calculator, StackRegister, Value};
///
/// let mut calc = Calculator::new();
/// calc.press_keys("1 ENTER 2 ENTER 3")?;
/// assert_eq!(calc.stack(StackRegister::X), Value::Number(3_u8.into()));
/// assert_eq!(calc.stack(StackRegister::Y), Value::Number(2_u8.into()));
/// assert_eq!(StackRegister::LastX.to_string(), "LASTx");
/// # Ok::<(), hp15c_core::ParseKeyError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StackRegister {
    /// Register X, the displayed one.
    X,
    /// Register Y.
    Y,
    /// Register Z.
    Z,
    /// Register T, the top of the stack.
    T,
    /// The LASTx register, which holds X from before the last function that saves it,
    /// such as `+` or `√x`.
    ///
    /// ENTER, STO, RCL and the stack keys leave it alone.
    LastX,
}

impl StackRegister {
    /// All 5 variants, in declaration order.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::StackRegister;
    ///
    /// assert_eq!(StackRegister::ALL.len(), 5);
    /// assert_eq!(StackRegister::ALL[0], StackRegister::X);
    /// assert_eq!(StackRegister::ALL.last(), Some(&StackRegister::LastX));
    /// ```
    pub const ALL: [StackRegister; 5] = [
        StackRegister::X,
        StackRegister::Y,
        StackRegister::Z,
        StackRegister::T,
        StackRegister::LastX,
    ];
}

impl fmt::Display for StackRegister {
    /// Formats as `X`, `Y`, `Z`, `T` or `LASTx`, as the calculator names them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            StackRegister::X => "X",
            StackRegister::Y => "Y",
            StackRegister::Z => "Z",
            StackRegister::T => "T",
            StackRegister::LastX => "LASTx",
        })
    }
}

/// The five registers X, Y, Z, T and LASTx of one stack, with the movements both the real
/// and the imaginary stack make. The real stack holds [`Value`]s and the imaginary one
/// [`Real`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Registers<T> {
    x: T,
    y: T,
    z: T,
    t: T,
    last_x: T,
}

impl<T: Copy> Registers<T> {
    /// Creates registers that all hold `value`.
    fn filled(value: T) -> Self {
        Registers {
            x: value,
            y: value,
            z: value,
            t: value,
            last_x: value,
        }
    }

    /// Returns the register `register`.
    fn get(&self, register: StackRegister) -> T {
        match register {
            StackRegister::X => self.x,
            StackRegister::Y => self.y,
            StackRegister::Z => self.z,
            StackRegister::T => self.t,
            StackRegister::LastX => self.last_x,
        }
    }

    /// Sets X, Y, Z and T to `value`. LASTx keeps its value.
    fn fill_xyzt(&mut self, value: T) {
        (self.x, self.y, self.z, self.t) = (value, value, value, value);
    }

    /// LASTx takes X.
    fn save_last_x(&mut self) {
        self.last_x = self.x;
    }

    /// Lifts the stack: T←Z, Z←Y, Y←X. X keeps its value.
    fn lift(&mut self) {
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
    }

    /// Drops the stack after a two-number function: X←Y, Y←Z, Z←T. T keeps its value.
    fn drop_down(&mut self) {
        self.x = self.y;
        self.y = self.z;
        self.z = self.t;
    }

    /// Drops the stack twice: X←Z, Y←T, Z←T. T keeps its value.
    fn drop_two(&mut self) {
        self.drop_down();
        self.drop_down();
    }

    /// `R↓`: X←Y, Y←Z, Z←T, T←X.
    fn roll_down(&mut self) {
        let x = self.x;
        self.drop_down();
        self.t = x;
    }

    /// `R↑`: T←Z, Z←Y, Y←X, X←T.
    fn roll_up(&mut self) {
        let t = self.t;
        self.lift();
        self.x = t;
    }

    /// `x⇄y`.
    fn swap_xy(&mut self) {
        std::mem::swap(&mut self.x, &mut self.y);
    }
}

impl<T: Default + Copy> Default for Registers<T> {
    /// Creates registers that all hold the default value of `T`, which is the number
    /// zero for [`Real`] and [`Value`].
    fn default() -> Self {
        Registers::filled(T::default())
    }
}

/// The imaginary parts of the stack in complex mode: imaginary X, Y, Z and T and
/// imaginary LASTx.
///
/// [`Calculator::imaginary_stack`](crate::Calculator::imaginary_stack) returns it. It
/// exists exactly while complex mode is on, and it moves together with the real stack:
/// every operation that lifts, drops, rolls or exchanges the real registers does the same
/// here. Its registers hold numbers only, never matrix descriptors.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let mut calc = Calculator::new();
/// // f I turns complex mode on and makes 2 + 3i from Y = 2 and X = 3.
/// calc.press_keys("2 ENTER 3 f TAN")?;
/// let imaginary = calc.imaginary_stack().ok_or("complex mode is off")?;
/// assert_eq!(imaginary.x(), 3_u8.into());
/// assert_eq!(imaginary.y(), 0_u8.into());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImaginaryStack {
    regs: Registers<Real>,
    /// Set by an operation that makes the next new number zero imaginary X; cleared by
    /// that new number and by `←` and CLx (Owner's Handbook p. 124).
    clear_on_entry: bool,
}

impl ImaginaryStack {
    /// Returns the imaginary part held in `register`.
    ///
    /// `get(StackRegister::T)` is imaginary T, and so on. It is the same as the
    /// per-register methods such as [`ImaginaryStack::x`].
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::{Calculator, StackRegister};
    ///
    /// let mut calc = Calculator::new();
    /// calc.press_keys("2 ENTER 3 f TAN")?; // 2 + 3i
    /// let imaginary = calc.imaginary_stack().ok_or("complex mode is off")?;
    /// assert_eq!(imaginary.get(StackRegister::X), 3_u8.into());
    /// assert_eq!(imaginary.get(StackRegister::LastX), imaginary.last_x());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn get(&self, register: StackRegister) -> Real {
        self.regs.get(register)
    }

    /// Returns imaginary X.
    pub fn x(&self) -> Real {
        self.regs.x
    }

    /// Returns imaginary Y.
    pub fn y(&self) -> Real {
        self.regs.y
    }

    /// Returns imaginary Z.
    pub fn z(&self) -> Real {
        self.regs.z
    }

    /// Returns imaginary T.
    pub fn t(&self) -> Real {
        self.regs.t
    }

    /// Returns imaginary LASTx.
    pub fn last_x(&self) -> Real {
        self.regs.last_x
    }
}

/// Registers X, Y, Z and T, LASTx, and whether stack lift is enabled.
///
/// Each register holds a [`Value`]: a number or a matrix descriptor. The stack
/// operations move either. The methods that give a `Real` (such as [`Stack::x`]) give
/// zero for a descriptor, and [`Stack::number_x`] and [`Stack::number_y`] fail with
/// Error 1 instead; the `_value` methods give the [`Value`]. The imaginary stack holds
/// numbers only.
///
/// When lift is enabled, keying in or recalling a number pushes the stack up (T is lost).
/// When it is disabled, the new number overwrites X. Only [`Stack::push`],
/// [`Stack::push_value`] (and so [`Stack::recall_last_x`]) and [`Stack::set_lift`] change
/// the flag; the other methods leave it as it is.
///
/// In complex mode the stack also holds an [`ImaginaryStack`], which every method here
/// moves along with the real registers, as the method docs say. Outside complex mode
/// there is none and the methods act on the real registers alone.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Stack {
    regs: Registers<Value>,
    lift: bool,
    imag: Option<ImaginaryStack>,
}

impl Default for Stack {
    /// Creates a stack with every register the number zero, stack lift enabled and no
    /// imaginary stack.
    fn default() -> Self {
        Stack {
            regs: Registers::default(),
            lift: true,
            imag: None,
        }
    }
}

impl Stack {
    /// Returns register X as a number, or zero if it holds a matrix descriptor.
    pub fn x(&self) -> Real {
        self.regs.x.number_or_zero()
    }

    /// Returns register Y as a number, or zero if it holds a matrix descriptor.
    pub fn y(&self) -> Real {
        self.regs.y.number_or_zero()
    }

    /// Returns register Z as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn z(&self) -> Real {
        self.regs.z.number_or_zero()
    }

    /// Returns register T as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn t(&self) -> Real {
        self.regs.t.number_or_zero()
    }

    /// Returns the LASTx register as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn last_x(&self) -> Real {
        self.regs.last_x.number_or_zero()
    }

    /// Returns a register, which holds a number or a matrix descriptor.
    pub fn value(&self, register: StackRegister) -> Value {
        self.regs.get(register)
    }

    /// Returns register X, which holds a number or a matrix descriptor.
    pub fn x_value(&self) -> Value {
        self.regs.x
    }

    /// Returns register Y, which holds a number or a matrix descriptor.
    pub fn y_value(&self) -> Value {
        self.regs.y
    }

    /// Returns register Z, which holds a number or a matrix descriptor.
    pub fn z_value(&self) -> Value {
        self.regs.z
    }

    /// Returns register X for a function that needs a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMatrixOperation`] if X holds a matrix descriptor.
    pub fn number_x(&self) -> Result<Real, Error> {
        Real::try_from(self.regs.x)
    }

    /// Returns register Y for a function that needs a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMatrixOperation`] if Y holds a matrix descriptor.
    pub fn number_y(&self) -> Result<Real, Error> {
        Real::try_from(self.regs.y)
    }

    /// Returns `true` if stack lift is enabled.
    pub fn lift_enabled(&self) -> bool {
        self.lift
    }

    /// Returns the imaginary stack, or `None` outside complex mode.
    pub fn imaginary(&self) -> Option<&ImaginaryStack> {
        self.imag.as_ref()
    }

    /// Puts a new number in X: lifts the stack first if lift is enabled, otherwise
    /// overwrites X.
    ///
    /// Enables lift afterwards. Used for keying in and for RCL.
    ///
    /// The imaginary stack lifts with the real one when lift is enabled. Whether it lifts
    /// or not, imaginary X then becomes zero if the last operation that was not neutral
    /// was neither `←` nor CLx (see [`Stack::set_clear_imaginary`]).
    pub fn push(&mut self, value: Real) {
        self.push_value(Value::Number(value));
    }

    /// Does what [`Stack::push`] does, for a number or a matrix descriptor.
    pub fn push_value(&mut self, value: Value) {
        if self.lift {
            self.regs.lift();
            if let Some(i) = &mut self.imag {
                i.regs.lift();
            }
        }
        self.regs.x = value;
        self.lift = true;
        if let Some(i) = &mut self.imag
            && std::mem::take(&mut i.clear_on_entry)
        {
            i.regs.x = Real::ZERO;
        }
    }

    /// Creates the imaginary stack with every register zero, unless it exists already.
    pub(crate) fn create_imaginary(&mut self) {
        self.imag.get_or_insert_with(ImaginaryStack::default);
    }

    /// Discards the imaginary stack and its values.
    pub(crate) fn discard_imaginary(&mut self) {
        self.imag = None;
    }

    /// Records whether the next new number must zero imaginary X: true after an operation
    /// other than `←`, CLx or a neutral one, false after `←` and CLx.
    ///
    /// Does nothing outside complex mode.
    pub(crate) fn set_clear_imaginary(&mut self, clear: bool) {
        if let Some(i) = &mut self.imag {
            i.clear_on_entry = clear;
        }
    }

    /// `I` (`f I`): the new X is (real Y, real X).
    ///
    /// Imaginary X takes the old real X and real X takes the old real Y. Both stacks drop
    /// (Z→Y, T→Z, T kept). LASTx and imaginary LASTx are unchanged (measured on an
    /// original HP-15C, issue 12). Does nothing outside complex mode. The caller has
    /// checked that X is a number.
    pub(crate) fn combine_xy(&mut self) {
        let Some(i) = &mut self.imag else { return };
        let re = self.regs.x.number_or_zero();
        self.regs.drop_down();
        i.regs.drop_down();
        i.regs.x = re;
    }

    /// `Re⇄Im`: exchanges real X and imaginary X.
    ///
    /// Does nothing outside complex mode. The caller has checked that X is a number.
    pub(crate) fn swap_real_imaginary(&mut self) {
        if let Some(i) = &mut self.imag {
            let re = self.regs.x.number_or_zero();
            self.regs.x = Value::Number(i.regs.x);
            i.regs.x = re;
        }
    }

    /// Replaces X with a number without touching the other registers or the lift state.
    pub fn set_x(&mut self, value: Real) {
        self.regs.x = Value::Number(value);
    }

    /// Replaces X with a number or a matrix descriptor without touching the other
    /// registers or the lift state.
    pub fn set_x_value(&mut self, value: Value) {
        self.regs.x = value;
    }

    /// Sets the real X, Y, Z and T to `x` and, in complex mode, the imaginary X, Y, Z and
    /// T to zero, as SOLVE and ∫ do before each run of the user's function: x is a real
    /// sample (Owner's Handbook p. 181; Advanced Functions Handbook p. 63).
    ///
    /// Both LASTx registers and the lift flag are unchanged.
    pub(crate) fn fill_real(&mut self, x: Real) {
        self.regs.fill_xyzt(Value::Number(x));
        if let Some(i) = &mut self.imag {
            i.regs.fill_xyzt(Real::ZERO);
        }
    }

    /// Sets the real LASTx, as ∫ does with its current approximation (Owner's
    /// Handbook p. 257).
    ///
    /// The imaginary LASTx is unchanged.
    pub(crate) fn set_real_last_x(&mut self, x: Real) {
        self.regs.last_x = Value::Number(x);
    }

    /// Sets the real X, Y, Z and T, as SOLVE and ∫ do when they finish.
    ///
    /// LASTx, the imaginary stack and the lift flag are unchanged.
    pub(crate) fn set_real_stack(&mut self, x: Real, y: Real, z: Real, t: Value) {
        self.regs.x = Value::Number(x);
        self.regs.y = Value::Number(y);
        self.regs.z = Value::Number(z);
        self.regs.t = t;
    }

    /// ENTER: copies X into Y, lifting the stack (both stacks in complex mode).
    pub fn enter(&mut self) {
        self.regs.lift();
        if let Some(i) = &mut self.imag {
            i.regs.lift();
        }
    }

    /// Finishes a two-number real function: LASTx takes the old X, X takes `result`, Y
    /// takes Z, Z takes T (T keeps its value).
    ///
    /// In complex mode imaginary LASTx takes the old imaginary X and the imaginary stack
    /// drops too, so imaginary X becomes the old imaginary Y (a complex function uses
    /// [`Stack::complex_binary_result`]).
    pub fn binary_result(&mut self, result: Real) {
        self.binary_result_value(Value::Number(result));
    }

    /// Does what [`Stack::binary_result`] does, for a number or a matrix descriptor.
    ///
    /// A matrix operation that stores its result in the result matrix puts the descriptor
    /// here (Owner's Handbook p. 174).
    pub fn binary_result_value(&mut self, result: Value) {
        self.regs.save_last_x();
        self.regs.drop_down();
        self.regs.x = result;
        if let Some(i) = &mut self.imag {
            i.regs.save_last_x();
            i.regs.drop_down();
        }
    }

    /// Finishes a real function that only changes X: LASTx takes the old X, X takes
    /// `result`. In complex mode imaginary LASTx takes the old imaginary X, which stays
    /// in imaginary X (a complex function uses [`Stack::complex_unary_result`]).
    pub fn unary_result(&mut self, result: Real) {
        self.unary_result_value(Value::Number(result));
    }

    /// Does what [`Stack::unary_result`] does, for a number or a matrix descriptor.
    ///
    /// LASTx takes the old X even when that is a descriptor, as after the determinant or
    /// the inverse of a matrix (Owner's Handbook p. 175).
    pub fn unary_result_value(&mut self, result: Value) {
        self.regs.save_last_x();
        self.regs.x = result;
        if let Some(i) = &mut self.imag {
            i.regs.save_last_x();
        }
    }

    /// Finishes a two-number complex function: LASTx and imaginary LASTx take the old X,
    /// X and imaginary X take `re` and `im`, and both stacks drop (Y←Z, Z←T, T kept).
    /// Outside complex mode `im` is ignored and this is [`Stack::binary_result`].
    pub fn complex_binary_result(&mut self, re: Real, im: Real) {
        self.binary_result(re);
        if let Some(i) = &mut self.imag {
            i.regs.x = im;
        }
    }

    /// Finishes a one-number complex function: LASTx and imaginary LASTx take the old X,
    /// X and imaginary X take `re` and `im`.
    ///
    /// Outside complex mode `im` is ignored and this is [`Stack::unary_result`]. Used by
    /// →P and →R in complex mode too.
    pub fn complex_unary_result(&mut self, re: Real, im: Real) {
        self.unary_result(re);
        if let Some(i) = &mut self.imag {
            i.regs.x = im;
        }
    }

    /// Finishes an operation with two results: LASTx takes the old X, X takes `x` and Y
    /// takes `y`.
    ///
    /// Z and T are unchanged. Used by →P and →R outside complex mode, where they use X
    /// and Y; in complex mode they use [`Stack::complex_unary_result`]. The imaginary
    /// registers are left as they are, apart from imaginary LASTx taking the old
    /// imaginary X.
    pub fn pair_result(&mut self, x: Real, y: Real) {
        self.regs.save_last_x();
        self.regs.x = Value::Number(x);
        self.regs.y = Value::Number(y);
        if let Some(i) = &mut self.imag {
            i.regs.save_last_x();
        }
    }

    /// Finishes ŷ,r: LASTx takes the old X, the stack lifts once, X takes `yhat` and Y
    /// takes `r`.
    ///
    /// In complex mode the imaginary stack lifts once too and imaginary X and Y become
    /// zero, because both results are new real numbers.
    pub fn estimate_result(&mut self, yhat: Real, r: Real) {
        self.regs.save_last_x();
        self.regs.lift();
        self.regs.y = Value::Number(r);
        self.regs.x = Value::Number(yhat);
        if let Some(i) = &mut self.imag {
            i.regs.save_last_x();
            i.regs.lift();
            i.regs.y = Real::ZERO;
            i.regs.x = Real::ZERO;
        }
    }

    /// Finishes Σ+ and Σ−: LASTx takes the old X, X takes `n`, Y is unchanged.
    ///
    /// In complex mode imaginary LASTx takes the old imaginary X and the imaginary
    /// registers are left as they are.
    pub fn sigma_result(&mut self, n: Real) {
        self.regs.save_last_x();
        self.regs.x = Value::Number(n);
        if let Some(i) = &mut self.imag {
            i.regs.save_last_x();
        }
    }

    /// Sets X, Y, Z and T to zero.
    ///
    /// LASTx and, in complex mode, the imaginary stack are unchanged (CLEAR Σ; check 51
    /// in `docs/checks-round3.md`, measured on an original HP-15C, 2026-12-12).
    pub fn clear_stack(&mut self) {
        self.regs.fill_xyzt(Value::Number(Real::ZERO));
    }

    /// Finishes `STO g A` to `E`, which used Z, Y and X as value, row and column: the
    /// stack drops twice, so X takes Z and Y and Z take T. LASTx is unchanged.
    ///
    /// In complex mode the imaginary stack drops with it.
    pub(crate) fn drop_two(&mut self) {
        self.regs.drop_two();
        if let Some(i) = &mut self.imag {
            i.regs.drop_two();
        }
    }

    /// Finishes `RCL g A` to `E`, which used Y and X as row and column: X takes `value`,
    /// Y takes Z, Z takes T and T keeps its value, the way a two-number function drops
    /// the stack, but LASTx is unchanged.
    ///
    /// In complex mode the imaginary stack drops too and imaginary X becomes zero. Stack
    /// lift is not consulted.
    pub(crate) fn replace_pair(&mut self, value: Value) {
        self.regs.drop_down();
        self.regs.x = value;
        if let Some(i) = &mut self.imag {
            i.regs.drop_down();
            i.regs.x = Real::ZERO;
        }
    }

    /// `x⇄y`.
    ///
    /// In complex mode both stacks exchange.
    pub fn swap_xy(&mut self) {
        self.regs.swap_xy();
        if let Some(i) = &mut self.imag {
            i.regs.swap_xy();
        }
    }

    /// `R↓`: X←Y, Y←Z, Z←T, T←X.
    ///
    /// In complex mode both stacks roll.
    pub fn roll_down(&mut self) {
        self.regs.roll_down();
        if let Some(i) = &mut self.imag {
            i.regs.roll_down();
        }
    }

    /// `R↑`: T←Z, Z←Y, Y←X, X←T.
    ///
    /// In complex mode both stacks roll.
    pub fn roll_up(&mut self) {
        self.regs.roll_up();
        if let Some(i) = &mut self.imag {
            i.regs.roll_up();
        }
    }

    /// CLx: sets real X to the number zero.
    ///
    /// LASTx and imaginary X are unchanged.
    pub fn clear_x(&mut self) {
        self.regs.x = Value::Number(Real::ZERO);
    }

    /// LSTx: recalls LASTx into X as a new number (see [`Stack::push`]).
    ///
    /// In complex mode the imaginary stack lifts with the real one and imaginary X takes
    /// imaginary LASTx.
    pub fn recall_last_x(&mut self) {
        let v = self.regs.last_x;
        self.push_value(v);
        if let Some(i) = &mut self.imag {
            i.regs.x = i.regs.last_x;
        }
    }

    /// Sets the stack-lift flag.
    ///
    /// The other methods, except [`Stack::push`], [`Stack::push_value`] and
    /// [`Stack::recall_last_x`] (which calls it), leave the flag alone; the caller sets it
    /// after each instruction.
    pub fn set_lift(&mut self, enabled: bool) {
        self.lift = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::assert_all_is_every_variant;

    fn n(v: u32) -> Real {
        Real::from(v)
    }

    #[test]
    fn imaginary_get_reads_each_register() {
        let s = distinct();
        let im = s.imaginary().unwrap();
        assert_eq!(im.get(StackRegister::X), n(11));
        assert_eq!(im.get(StackRegister::Y), n(12));
        assert_eq!(im.get(StackRegister::Z), n(13));
        assert_eq!(im.get(StackRegister::T), n(14));
        assert_eq!(im.get(StackRegister::LastX), n(15));
    }

    #[test]
    fn stack_register_all_lists_every_variant_once() {
        assert_all_is_every_variant!(StackRegister: X, Y, Z, T, LastX);
    }

    #[test]
    fn registers_default_to_zero() {
        let values = Registers::<Value>::default();
        assert_eq!(values.x, Value::Number(Real::ZERO));
        assert_eq!(values.last_x, Value::Number(Real::ZERO));
        let reals = Registers::<Real>::default();
        assert_eq!(reals.t, Real::ZERO);
    }

    fn filled() -> Stack {
        let mut s = Stack::default();
        for v in 1..=4 {
            s.push(n(v));
        }
        s
    }

    /// A stack whose real registers X, Y, Z, T and LASTx hold 1 to 5 and whose imaginary
    /// ones hold 11 to 15, so that each register says where its value came from.
    fn distinct() -> Stack {
        let mut s = Stack::default();
        s.create_imaginary();
        let reals = [n(1), n(2), n(3), n(4), n(5)];
        s.regs = Registers {
            x: Value::Number(reals[0]),
            y: Value::Number(reals[1]),
            z: Value::Number(reals[2]),
            t: Value::Number(reals[3]),
            last_x: Value::Number(reals[4]),
        };
        if let Some(i) = &mut s.imag {
            i.regs = Registers {
                x: n(11),
                y: n(12),
                z: n(13),
                t: n(14),
                last_x: n(15),
            };
        }
        s
    }

    #[test]
    fn every_shared_movement_acts_the_same_on_both_stacks() {
        use StackRegister::*;
        type Operation = fn(&mut Stack);
        let operations: [(&str, Operation); 12] = [
            ("enter", Stack::enter),
            ("push", |s| s.push(n(100))),
            ("swap_xy", Stack::swap_xy),
            ("roll_down", Stack::roll_down),
            ("roll_up", Stack::roll_up),
            ("drop_two", Stack::drop_two),
            ("binary_result", |s| s.binary_result(n(100))),
            ("unary_result", |s| s.unary_result(n(100))),
            ("replace_pair", |s| s.replace_pair(Value::Number(n(100)))),
            ("estimate_result", |s| s.estimate_result(n(100), n(101))),
            ("sigma_result", |s| s.sigma_result(n(100))),
            ("pair_result", |s| s.pair_result(n(100), n(101))),
        ];
        for (name, operation) in operations {
            let mut s = distinct();
            operation(&mut s);
            let imaginary = s.imaginary().unwrap();
            let registers = [X, Y, Z, T, LastX];
            for register in registers {
                // A register that took a new value has no counterpart to compare. For
                // the rest, the imaginary register holds the value that is 10 above the
                // real one: the same source register.
                let Value::Number(real) = s.value(register) else {
                    panic!("{name}: {register} is not a number")
                };
                if real.to_f64() < 10.0 {
                    let from = imaginary.regs.get(register).to_f64();
                    assert_eq!(from, real.to_f64() + 10.0, "{name}: {register}");
                }
            }
        }
    }

    #[test]
    fn new_real_results_zero_their_imaginary_parts() {
        use StackRegister::*;
        let all = |s: &Stack| {
            let imaginary = s.imaginary().unwrap();
            [X, Y, Z, T, LastX].map(|r| {
                let real = Real::try_from(s.value(r)).unwrap();
                (real.to_f64(), imaginary.regs.get(r).to_f64())
            })
        };
        // The real registers start as 1 to 5 from X to LASTx, the imaginary ones 10 above.
        let mut s = distinct();
        s.replace_pair(Value::Number(n(100)));
        let dropped = [
            (100.0, 0.0),
            (3.0, 13.0),
            (4.0, 14.0),
            (4.0, 14.0),
            (5.0, 15.0),
        ];
        assert_eq!(all(&s), dropped);
        let mut s = distinct();
        s.estimate_result(n(100), n(101));
        let lifted = [
            (100.0, 0.0),
            (101.0, 0.0),
            (2.0, 12.0),
            (3.0, 13.0),
            (1.0, 11.0),
        ];
        assert_eq!(all(&s), lifted);
    }

    #[test]
    fn fill_real_zeroes_the_imaginary_stack_but_not_last_x() {
        let mut s = Stack::default();
        s.create_imaginary();
        s.push(n(5));
        // Give both LASTx registers nonzero values: real 1, imaginary 7.
        s.complex_unary_result(n(1), n(7));
        s.complex_unary_result(n(2), n(8));
        s.fill_real(n(2));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(2), n(2), n(2), n(2)));
        assert_eq!(s.last_x(), n(1));
        let i = s.imaginary().unwrap();
        assert_eq!(i.last_x(), n(7));
        assert_eq!(
            (i.x(), i.y(), i.z(), i.t()),
            (Real::ZERO, Real::ZERO, Real::ZERO, Real::ZERO)
        );
        // Outside Complex mode there is no imaginary stack to touch.
        let mut s = Stack::default();
        s.fill_real(n(2));
        assert!(s.imaginary().is_none());
    }

    #[test]
    fn push_lifts_only_when_enabled() {
        let mut s = Stack::default();
        s.push(n(1));
        s.push(n(2));
        assert_eq!((s.x(), s.y()), (n(2), n(1)));
        s.enter();
        s.set_lift(false);
        s.push(n(3));
        assert_eq!((s.x(), s.y(), s.z()), (n(3), n(2), n(1)));
    }

    #[test]
    fn rolls_and_binary() {
        let mut s = filled();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(4), n(3), n(2), n(1)));
        s.roll_down();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(3), n(2), n(1), n(4)));
        s.roll_up();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(4), n(3), n(2), n(1)));
        s.binary_result(n(7));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(7), n(2), n(1), n(1)));
        assert_eq!(s.last_x(), n(4));
    }

    #[test]
    fn multi_register_results() {
        let mut s = filled();
        s.pair_result(n(8), n(9));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(8), n(9), n(2), n(1)));
        assert_eq!(s.last_x(), n(4));
        let mut s = filled();
        s.estimate_result(n(8), n(9));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(8), n(9), n(3), n(2)));
        assert_eq!(s.last_x(), n(4));
        let mut s = filled();
        s.set_lift(false);
        s.sigma_result(n(5));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(5), n(3), n(2), n(1)));
        assert!(!s.lift_enabled());
        s.clear_stack();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(0), n(0), n(0), n(0)));
        assert_eq!(s.last_x(), n(4));
    }

    #[test]
    fn descriptors_move_like_numbers() {
        use crate::matrix::MatrixName;
        let (a, b) = (Value::Matrix(MatrixName::A), Value::Matrix(MatrixName::B));
        let mut s = filled();
        s.push_value(a);
        s.push_value(b);
        assert_eq!(
            [
                s.x_value(),
                s.y_value(),
                s.z_value(),
                s.value(StackRegister::T)
            ],
            [b, a, Value::Number(n(4)), Value::Number(n(3))]
        );
        // Number accessors give zero, and the checked ones fail with Error 1.
        assert_eq!((s.x(), s.y()), (Real::ZERO, Real::ZERO));
        assert_eq!(s.number_x(), Err(Error::ImproperMatrixOperation));
        assert_eq!(s.number_y(), Err(Error::ImproperMatrixOperation));
        s.swap_xy();
        s.roll_down();
        assert_eq!((s.x_value(), s.value(StackRegister::T)), (b, a));
        s.enter();
        s.roll_up();
        assert_eq!((s.x_value(), s.y_value()), (Value::Number(n(3)), b));
        // LASTx can hold one: it comes back with a lift.
        s.set_lift(true);
        s.clear_x();
        assert_eq!(s.x_value(), Value::Number(Real::ZERO));
        s.push_value(b);
        s.set_x_value(a);
        assert_eq!(s.x_value(), a);
        s.unary_result(n(9));
        assert_eq!(s.value(StackRegister::LastX), a);
        s.recall_last_x();
        assert_eq!(s.x_value(), a);
        assert_eq!(s.number_x(), Err(Error::ImproperMatrixOperation));
        s.clear_stack();
        assert_eq!(s.y_value(), Value::Number(Real::ZERO));
    }

    #[test]
    fn imaginary_stack_moves_with_the_real_one() {
        let mut s = filled();
        assert!(s.imaginary().is_none());
        s.create_imaginary();
        s.set_clear_imaginary(true);
        // A new number lifts both stacks and zeroes imaginary X once.
        s.push(n(5));
        let i = s.imaginary().unwrap();
        assert_eq!((i.x(), i.y()), (n(0), n(0)));
        let before_last_x = s.last_x();
        let before_imag_last_x = s.imaginary().unwrap().last_x();
        // `I` builds (Y, X) and drops both stacks: real Y=3 is the new real X.
        s.combine_xy();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(4), n(3), n(2), n(2)));
        let i = s.imaginary().unwrap();
        assert_eq!((i.x(), i.last_x()), (n(5), n(0)));
        // LASTx is unchanged (measured on an original HP-15C, issue 12).
        assert_eq!(s.last_x(), before_last_x);
        assert_eq!(i.last_x(), before_imag_last_x);
        // Re-Im exchanges only the two X registers.
        s.swap_real_imaginary();
        assert_eq!((s.x(), s.imaginary().unwrap().x()), (n(5), n(4)));
        assert_eq!(s.y(), n(3));
        // Rolling down and up restores both stacks.
        let before = s.clone();
        s.roll_down();
        s.roll_up();
        assert_eq!(s, before);
        s.discard_imaginary();
        assert!(s.imaginary().is_none());
    }
}
