//! The four-level operational stack, LASTx and the stack-lift flag.

use crate::number::Real;

/// Registers X, Y, Z and T, LASTx, and whether stack lift is enabled.
///
/// When lift is enabled, keying in or recalling a number pushes the stack up (T is lost).
/// When it is disabled, the new number overwrites X. See each method for how it changes
/// the lift state.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Stack {
    x: Real,
    y: Real,
    z: Real,
    t: Real,
    last_x: Real,
    lift: bool,
}

impl Default for Stack {
    fn default() -> Self {
        Stack {
            x: Real::ZERO,
            y: Real::ZERO,
            z: Real::ZERO,
            t: Real::ZERO,
            last_x: Real::ZERO,
            lift: true,
        }
    }
}

impl Stack {
    /// Register X.
    pub fn x(&self) -> Real {
        self.x
    }

    /// Register Y.
    pub fn y(&self) -> Real {
        self.y
    }

    /// Register Z.
    pub fn z(&self) -> Real {
        self.z
    }

    /// Register T.
    pub fn t(&self) -> Real {
        self.t
    }

    /// The LASTx register.
    pub fn last_x(&self) -> Real {
        self.last_x
    }

    /// Whether stack lift is enabled.
    pub fn lift_enabled(&self) -> bool {
        self.lift
    }

    /// Puts a new number in X: lifts the stack first if lift is enabled, otherwise
    /// overwrites X. Enables lift afterwards. Used for keying in and for RCL.
    pub fn push(&mut self, value: Real) {
        if self.lift {
            self.t = self.z;
            self.z = self.y;
            self.y = self.x;
        }
        self.x = value;
        self.lift = true;
    }

    /// Replaces X without touching the other registers or the lift state.
    pub fn set_x(&mut self, value: Real) {
        self.x = value;
    }

    /// ENTER: copies X into Y, lifting the stack, then disables lift.
    pub fn enter(&mut self) {
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
        self.lift = false;
    }

    /// Finishes a two-number operation: LASTx takes the old X, X takes `result`, Y takes
    /// Z, Z takes T (T keeps its value). Enables lift.
    pub fn binary_result(&mut self, result: Real) {
        self.last_x = self.x;
        self.x = result;
        self.y = self.z;
        self.z = self.t;
        self.lift = true;
    }

    /// Finishes an operation that only changes X: LASTx takes the old X, X takes
    /// `result`. Enables lift.
    pub fn unary_result(&mut self, result: Real) {
        self.last_x = self.x;
        self.x = result;
        self.lift = true;
    }

    /// Finishes an operation with two results: LASTx takes the old X, X takes `x` and Y
    /// takes `y`. Z and T are unchanged. Enables lift. Used by →P and →R.
    pub fn pair_result(&mut self, x: Real, y: Real) {
        self.last_x = self.x;
        self.x = x;
        self.y = y;
        self.lift = true;
    }

    /// Finishes ŷ,r: LASTx takes the old X, the stack lifts once, X takes `yhat` and Y
    /// takes `r`. Enables lift.
    pub fn estimate_result(&mut self, yhat: Real, r: Real) {
        self.last_x = self.x;
        self.t = self.z;
        self.z = self.y;
        self.y = r;
        self.x = yhat;
        self.lift = true;
    }

    /// Finishes Σ+ and Σ−: LASTx takes the old X, X takes `n`, Y is unchanged. Disables
    /// lift.
    pub fn sigma_result(&mut self, n: Real) {
        self.last_x = self.x;
        self.x = n;
        self.lift = false;
    }

    /// Sets X, Y, Z and T to zero and enables lift. LASTx is unchanged.
    pub fn clear_stack(&mut self) {
        self.x = Real::ZERO;
        self.y = Real::ZERO;
        self.z = Real::ZERO;
        self.t = Real::ZERO;
        self.lift = true;
    }

    /// `x⇄y`. Enables lift.
    pub fn swap_xy(&mut self) {
        std::mem::swap(&mut self.x, &mut self.y);
        self.lift = true;
    }

    /// `R↓`: X←Y, Y←Z, Z←T, T←X. Enables lift.
    pub fn roll_down(&mut self) {
        let x = self.x;
        self.x = self.y;
        self.y = self.z;
        self.z = self.t;
        self.t = x;
        self.lift = true;
    }

    /// `R↑`: T←Z, Z←Y, Y←X, X←T. Enables lift.
    pub fn roll_up(&mut self) {
        let t = self.t;
        self.t = self.z;
        self.z = self.y;
        self.y = self.x;
        self.x = t;
        self.lift = true;
    }

    /// CLx: sets X to zero and disables lift. LASTx is unchanged.
    pub fn clear_x(&mut self) {
        self.x = Real::ZERO;
        self.lift = false;
    }

    /// LSTx: recalls LASTx into X as a new number (see [`Stack::push`]).
    pub fn recall_last_x(&mut self) {
        let v = self.last_x;
        self.push(v);
    }

    /// Enables stack lift.
    pub fn enable_lift(&mut self) {
        self.lift = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u64) -> Real {
        Real::from_scaled(false, v, 0)
    }

    fn filled() -> Stack {
        let mut s = Stack::default();
        for v in 1..=4 {
            s.push(n(v));
        }
        s
    }

    #[test]
    fn push_lifts_only_when_enabled() {
        let mut s = Stack::default();
        s.push(n(1));
        s.push(n(2));
        assert_eq!((s.x(), s.y()), (n(2), n(1)));
        s.enter();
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
        s.sigma_result(n(5));
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(5), n(3), n(2), n(1)));
        assert!(!s.lift_enabled());
        s.clear_stack();
        assert_eq!((s.x(), s.y(), s.z(), s.t()), (n(0), n(0), n(0), n(0)));
        assert_eq!(s.last_x(), n(4));
    }
}
