//! The four-level operational stack, LASTx, the stack-lift flag and, in complex mode,
//! the imaginary stack.

use crate::error::Error;
use crate::matrix::Value;
use crate::number::Real;
use std::fmt;

/// One of the five real stack registers, for [`Calculator::stack`].
///
/// [`Calculator::stack`]: crate::Calculator::stack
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
    /// The LASTx register, which holds X from before the last operation.
    LastX,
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

/// The imaginary parts of the stack in complex mode: imaginary X, Y, Z and T and
/// imaginary LASTx.
///
/// It exists exactly while complex mode is on and moves together with the real stack:
/// every operation of the real stack that lifts, drops, rolls or exchanges the real registers does
/// the same here. The registers are read through [`Calculator::imaginary_stack`].
///
/// [`Calculator::imaginary_stack`]: crate::Calculator::imaginary_stack
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImaginaryStack {
    x: Real,
    y: Real,
    z: Real,
    t: Real,
    last_x: Real,
    /// Set by an operation that makes the next new number zero imaginary X; cleared by
    /// that new number and by `←` and CLx (Owner's Handbook p. 124).
    clear_on_entry: bool,
}

impl Default for ImaginaryStack {
    /// Every register zero.
    fn default() -> Self {
        ImaginaryStack {
            x: Real::ZERO,
            y: Real::ZERO,
            z: Real::ZERO,
            t: Real::ZERO,
            last_x: Real::ZERO,
            clear_on_entry: false,
        }
    }
}

impl ImaginaryStack {
    /// Imaginary X.
    pub fn x(&self) -> Real {
        self.x
    }

    /// Imaginary Y.
    pub fn y(&self) -> Real {
        self.y
    }

    /// Imaginary Z.
    pub fn z(&self) -> Real {
        self.z
    }

    /// Imaginary T.
    pub fn t(&self) -> Real {
        self.t
    }

    /// Imaginary LASTx.
    pub fn last_x(&self) -> Real {
        self.last_x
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
/// [`Stack::push_value`] and [`Stack::set_lift`] change the flag; the other methods leave
/// it as it is.
///
/// In complex mode the stack also holds an [`ImaginaryStack`], which every method here
/// moves along with the real registers, as the method docs say. Outside complex mode
/// there is none and the methods act on the real registers alone.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub(crate) struct Stack {
    x: Value,
    y: Value,
    z: Value,
    t: Value,
    last_x: Value,
    lift: bool,
    imag: Option<ImaginaryStack>,
}

impl Default for Stack {
    fn default() -> Self {
        let zero = Value::Number(Real::ZERO);
        Stack {
            x: zero,
            y: zero,
            z: zero,
            t: zero,
            last_x: zero,
            lift: true,
            imag: None,
        }
    }
}

impl Stack {
    /// Register X as a number, or zero if it holds a matrix descriptor.
    pub fn x(&self) -> Real {
        self.x.number_or_zero()
    }

    /// Register Y as a number, or zero if it holds a matrix descriptor.
    pub fn y(&self) -> Real {
        self.y.number_or_zero()
    }

    /// Register Z as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn z(&self) -> Real {
        self.z.number_or_zero()
    }

    /// Register T as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn t(&self) -> Real {
        self.t.number_or_zero()
    }

    /// The LASTx register as a number, or zero if it holds a matrix descriptor.
    #[cfg(test)]
    pub fn last_x(&self) -> Real {
        self.last_x.number_or_zero()
    }

    /// Register X, a number or a matrix descriptor.
    pub fn x_value(&self) -> Value {
        self.x
    }

    /// Register Y, a number or a matrix descriptor.
    pub fn y_value(&self) -> Value {
        self.y
    }

    /// Register Z, a number or a matrix descriptor.
    pub fn z_value(&self) -> Value {
        self.z
    }

    /// Register T, a number or a matrix descriptor.
    pub fn t_value(&self) -> Value {
        self.t
    }

    /// The LASTx register, a number or a matrix descriptor.
    pub fn last_x_value(&self) -> Value {
        self.last_x
    }

    /// Register X for a function that needs a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMatrixOperation`] if X holds a matrix descriptor.
    pub fn number_x(&self) -> Result<Real, Error> {
        self.x.number()
    }

    /// Register Y for a function that needs a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperMatrixOperation`] if Y holds a matrix descriptor.
    pub fn number_y(&self) -> Result<Real, Error> {
        self.y.number()
    }

    /// Whether stack lift is enabled.
    pub fn lift_enabled(&self) -> bool {
        self.lift
    }

    /// The imaginary stack, or `None` outside complex mode.
    pub fn imaginary(&self) -> Option<&ImaginaryStack> {
        self.imag.as_ref()
    }

    /// Puts a new number in X: lifts the stack first if lift is enabled, otherwise
    /// overwrites X. Enables lift afterwards. Used for keying in and for RCL.
    ///
    /// The imaginary stack lifts with the real one. After the lift, imaginary X becomes
    /// zero unless the previous operation was `←` or CLx (see [`Stack::set_clear_imaginary`]).
    pub fn push(&mut self, value: Real) {
        self.push_value(Value::Number(value));
    }

    /// Like [`Stack::push`], for a number or a matrix descriptor.
    pub fn push_value(&mut self, value: Value) {
        if self.lift {
            self.t = self.z;
            self.z = self.y;
            self.y = self.x;
            if let Some(i) = &mut self.imag {
                i.lift();
            }
        }
        self.x = value;
        self.lift = true;
        if let Some(i) = &mut self.imag
            && std::mem::take(&mut i.clear_on_entry)
        {
            i.x = Real::ZERO;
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
    /// other than `←`, CLx or a neutral one, false after `←` and CLx. Does nothing outside
    /// complex mode.
    pub(crate) fn set_clear_imaginary(&mut self, clear: bool) {
        if let Some(i) = &mut self.imag {
            i.clear_on_entry = clear;
        }
    }

    /// `I` (`f I`): the new X is (real Y, real X). Imaginary X takes the old real X and
    /// real X takes the old real Y. Both stacks drop (Z→Y, T→Z, T kept). LASTx and imaginary
    /// LASTx are unchanged (measured on an original HP-15C, issue 12). Does nothing
    /// outside complex mode. The caller has checked that
    /// X is a number.
    pub(crate) fn combine_xy(&mut self) {
        let Some(i) = &mut self.imag else { return };
        i.x = self.x.number_or_zero();
        self.x = self.y;
        self.y = self.z;
        self.z = self.t;
        i.y = i.z;
        i.z = i.t;
    }

    /// `Re⇄Im`: exchanges real X and imaginary X. Does nothing outside complex mode. The
    /// caller has checked that X is a number.
    pub(crate) fn swap_real_imaginary(&mut self) {
        if let Some(i) = &mut self.imag {
            let re = self.x.number_or_zero();
            self.x = Value::Number(i.x);
            i.x = re;
        }
    }

    /// Replaces X with a number without touching the other registers or the lift state.
    pub fn set_x(&mut self, value: Real) {
        self.x = Value::Number(value);
    }

    /// Replaces X with a number or a matrix descriptor without touching the other
    /// registers or the lift state.
    pub fn set_x_value(&mut self, value: Value) {
        self.x = value;
    }

    /// Sets the real X, Y, Z and T to `x` and, in complex mode, the imaginary X, Y, Z and
    /// T to zero, as SOLVE and ∫ do before each run of the user's function: x is a real
    /// sample (Owner's Handbook p. 181; Advanced Functions Handbook p. 63). Both LASTx
    /// registers and the lift flag are unchanged.
    pub(crate) fn fill_real(&mut self, x: Real) {
        let v = Value::Number(x);
        (self.x, self.y, self.z, self.t) = (v, v, v, v);
        if let Some(i) = &mut self.imag {
            (i.x, i.y, i.z, i.t) = (Real::ZERO, Real::ZERO, Real::ZERO, Real::ZERO);
        }
    }

    /// Sets the real LASTx, as ∫ does with its current approximation (Owner's Handbook
    /// p. 257). The imaginary LASTx is unchanged.
    pub(crate) fn set_real_last_x(&mut self, x: Real) {
        self.last_x = Value::Number(x);
    }

    /// Sets the real X, Y, Z and T, as SOLVE and ∫ do when they finish. LASTx, the
    /// imaginary stack and the lift flag are unchanged.
    pub(crate) fn set_real_stack(&mut self, x: Real, y: Real, z: Real, t: Value) {
        self.x = Value::Number(x);
        self.y = Value::Number(y);
        self.z = Value::Number(z);
        self.t = t;
    }

    /// ENTER: copies X into Y, lifting the stack (both stacks in complex mode).
    pub fn enter(&mut self) {
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
        if let Some(i) = &mut self.imag {
            i.lift();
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

    /// Like [`Stack::binary_result`], for a number or a matrix descriptor. A matrix
    /// operation that stores its result in the result matrix puts the descriptor here
    /// (Owner's Handbook p. 174).
    pub fn binary_result_value(&mut self, result: Value) {
        self.last_x = self.x;
        self.x = result;
        self.y = self.z;
        self.z = self.t;
        if let Some(i) = &mut self.imag {
            i.last_x = i.x;
            i.drop_down();
        }
    }

    /// Finishes a real function that only changes X: LASTx takes the old X, X takes
    /// `result`. In complex mode imaginary LASTx takes the old imaginary X, which stays
    /// in imaginary X (a complex function uses [`Stack::complex_unary_result`]).
    pub fn unary_result(&mut self, result: Real) {
        self.unary_result_value(Value::Number(result));
    }

    /// Like [`Stack::unary_result`], for a number or a matrix descriptor. LASTx takes the
    /// old X even when that is a descriptor, as after the determinant or the inverse of a
    /// matrix (Owner's Handbook p. 175).
    pub fn unary_result_value(&mut self, result: Value) {
        self.last_x = self.x;
        self.x = result;
        if let Some(i) = &mut self.imag {
            i.last_x = i.x;
        }
    }

    /// Finishes a two-number complex function: LASTx and imaginary LASTx take the old X,
    /// X and imaginary X take `re` and `im`, and both stacks drop (Y←Z, Z←T, T kept).
    /// Outside complex mode `im` is ignored and this is [`Stack::binary_result`].
    pub fn complex_binary_result(&mut self, re: Real, im: Real) {
        self.binary_result(re);
        if let Some(i) = &mut self.imag {
            i.x = im;
        }
    }

    /// Finishes a one-number complex function: LASTx and imaginary LASTx take the old X,
    /// X and imaginary X take `re` and `im`. Outside complex mode `im` is ignored and this
    /// is [`Stack::unary_result`]. Used by →P and →R in complex mode too.
    pub fn complex_unary_result(&mut self, re: Real, im: Real) {
        self.unary_result(re);
        if let Some(i) = &mut self.imag {
            i.x = im;
        }
    }

    /// Finishes an operation with two results: LASTx takes the old X, X takes `x` and Y
    /// takes `y`. Z and T are unchanged. Used by →P and →R outside complex mode, where they
    /// use X and Y; in complex mode they use [`Stack::complex_unary_result`]. The imaginary
    /// registers are left as they are, apart from imaginary LASTx taking the old imaginary X.
    pub fn pair_result(&mut self, x: Real, y: Real) {
        self.last_x = self.x;
        self.x = Value::Number(x);
        self.y = Value::Number(y);
        if let Some(i) = &mut self.imag {
            i.last_x = i.x;
        }
    }

    /// Finishes ŷ,r: LASTx takes the old X, the stack lifts once, X takes `yhat` and Y
    /// takes `r`. In complex mode the imaginary stack lifts once too and imaginary X and Y
    /// become zero, because both results are new real numbers.
    pub fn estimate_result(&mut self, yhat: Real, r: Real) {
        self.last_x = self.x;
        self.t = self.z;
        self.z = self.y;
        self.y = Value::Number(r);
        self.x = Value::Number(yhat);
        if let Some(i) = &mut self.imag {
            i.last_x = i.x;
            i.t = i.z;
            i.z = i.y;
            i.y = Real::ZERO;
            i.x = Real::ZERO;
        }
    }

    /// Finishes Σ+ and Σ−: LASTx takes the old X, X takes `n`, Y is unchanged. In complex
    /// mode imaginary LASTx takes the old imaginary X and the imaginary registers are left
    /// as they are.
    pub fn sigma_result(&mut self, n: Real) {
        self.last_x = self.x;
        self.x = Value::Number(n);
        if let Some(i) = &mut self.imag {
            i.last_x = i.x;
        }
    }

    /// Sets X, Y, Z and T to zero. LASTx and, in complex mode, the imaginary stack are
    /// unchanged (CLEAR Σ; check 51 in `docs/checks-round3.md`, measured on an original
    /// HP-15C, 2026-12-12).
    pub fn clear_stack(&mut self) {
        let zero = Value::Number(Real::ZERO);
        self.x = zero;
        self.y = zero;
        self.z = zero;
        self.t = zero;
    }

    /// Finishes `STO g A` to `E`, which used Z, Y and X as value, row and column: the
    /// stack drops twice, so X takes Z and Y and Z take T. LASTx is unchanged. In complex
    /// mode the imaginary stack drops with it.
    pub(crate) fn drop_two(&mut self) {
        self.x = self.z;
        self.y = self.t;
        self.z = self.t;
        if let Some(i) = &mut self.imag {
            i.drop_down();
            i.drop_down();
        }
    }

    /// Finishes `RCL g A` to `E`, which used Y and X as row and column: X takes `value`,
    /// Y takes Z, Z takes T and T keeps its value, the way a two-number function drops
    /// the stack, but LASTx is unchanged. In complex mode the imaginary stack drops too
    /// and imaginary X becomes zero. Stack lift is not consulted.
    pub(crate) fn replace_pair(&mut self, value: Value) {
        self.x = value;
        self.y = self.z;
        self.z = self.t;
        if let Some(i) = &mut self.imag {
            i.drop_down();
            i.x = Real::ZERO;
        }
    }

    /// `x⇄y`. In complex mode both stacks exchange.
    pub fn swap_xy(&mut self) {
        std::mem::swap(&mut self.x, &mut self.y);
        if let Some(i) = &mut self.imag {
            std::mem::swap(&mut i.x, &mut i.y);
        }
    }

    /// `R↓`: X←Y, Y←Z, Z←T, T←X. In complex mode both stacks roll.
    pub fn roll_down(&mut self) {
        let x = self.x;
        self.x = self.y;
        self.y = self.z;
        self.z = self.t;
        self.t = x;
        if let Some(i) = &mut self.imag {
            let x = i.x;
            i.drop_down();
            i.t = x;
        }
    }

    /// `R↑`: T←Z, Z←Y, Y←X, X←T. In complex mode both stacks roll.
    pub fn roll_up(&mut self) {
        let t = self.t;
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
        self.x = t;
        if let Some(i) = &mut self.imag {
            let t = i.t;
            i.lift();
            i.x = t;
        }
    }

    /// CLx: sets real X to the number zero. LASTx and imaginary X are unchanged.
    pub fn clear_x(&mut self) {
        self.x = Value::Number(Real::ZERO);
    }

    /// LSTx: recalls LASTx into X as a new number (see [`Stack::push`]). In complex mode
    /// the imaginary stack lifts with the real one and imaginary X takes imaginary LASTx.
    pub fn recall_last_x(&mut self) {
        let v = self.last_x;
        self.push_value(v);
        if let Some(i) = &mut self.imag {
            i.x = i.last_x;
        }
    }

    /// Sets the stack-lift flag. The other methods, except [`Stack::push`], leave the flag
    /// alone; the caller sets it after each instruction.
    pub fn set_lift(&mut self, enabled: bool) {
        self.lift = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u32) -> Real {
        Real::from(v)
    }

    fn filled() -> Stack {
        let mut s = Stack::default();
        for v in 1..=4 {
            s.push(n(v));
        }
        s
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
            [s.x_value(), s.y_value(), s.z_value(), s.t_value()],
            [b, a, Value::Number(n(4)), Value::Number(n(3))]
        );
        // Number accessors give zero, and the checked ones fail with Error 1.
        assert_eq!((s.x(), s.y()), (Real::ZERO, Real::ZERO));
        assert_eq!(s.number_x(), Err(Error::ImproperMatrixOperation));
        assert_eq!(s.number_y(), Err(Error::ImproperMatrixOperation));
        s.swap_xy();
        s.roll_down();
        assert_eq!((s.x_value(), s.t_value()), (b, a));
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
        assert_eq!(s.last_x_value(), a);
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
