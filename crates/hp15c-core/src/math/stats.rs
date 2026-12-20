//! Statistics on the sums held in registers R2 to R7.
//!
//! Sums, means, deviations and the regression line use [`Real`]'s arithmetic, which
//! rounds every step to 10 digits. The correlation coefficient is the one
//! exception; see [`Sums::estimate`].

use crate::error::Error;
use crate::memory::STAT_COUNT;
use crate::number::{Arith, Real};

/// The six statistics sums: n, Σx, Σx², Σy, Σy² and Σxy (registers R2 to R7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sums {
    /// The number of data pairs.
    pub n: Real,
    /// Σx.
    pub sx: Real,
    /// Σx².
    pub sx2: Real,
    /// Σy.
    pub sy: Real,
    /// Σy².
    pub sy2: Real,
    /// Σxy.
    pub sxy: Real,
}

/// Arithmetic that remembers whether any step overflowed.
#[derive(Default)]
struct Ops {
    overflow: bool,
}

impl Ops {
    fn note(&mut self, a: Arith) -> Real {
        self.overflow |= a.overflow;
        a.value
    }

    fn add(&mut self, a: Real, b: Real) -> Real {
        self.note(a.plus(b))
    }

    fn sub(&mut self, a: Real, b: Real) -> Real {
        self.note(a.minus(b))
    }

    fn mul(&mut self, a: Real, b: Real) -> Real {
        self.note(a.times(b))
    }

    fn div(&mut self, a: Real, b: Real) -> Result<Real, Error> {
        a.divided_by(b)
            .map(|q| self.note(q))
            .map_err(|_| Error::ImproperStatistics)
    }

    fn finish<T>(self, value: T) -> Arith<T> {
        Arith {
            value,
            overflow: self.overflow,
        }
    }
}

impl Sums {
    /// Builds the sums from register contents in R2 to R7 order.
    pub fn from_array([n, sx, sx2, sy, sy2, sxy]: [Real; STAT_COUNT]) -> Sums {
        Sums {
            n,
            sx,
            sx2,
            sy,
            sy2,
            sxy,
        }
    }

    /// Returns the sums in R2 to R7 order.
    pub fn to_array(self) -> [Real; STAT_COUNT] {
        [self.n, self.sx, self.sx2, self.sy, self.sy2, self.sxy]
    }

    /// Adds the pair (`x`, `y`): Σ+.
    pub fn add(self, x: Real, y: Real) -> Arith<Sums> {
        self.accumulate(x, y, false)
    }

    /// Removes the pair (`x`, `y`): Σ−.
    pub fn remove(self, x: Real, y: Real) -> Arith<Sums> {
        self.accumulate(x, y, true)
    }

    fn accumulate(self, x: Real, y: Real, remove: bool) -> Arith<Sums> {
        let mut ops = Ops::default();
        let step = |ops: &mut Ops, sum: Real, term: Real| {
            if remove {
                ops.sub(sum, term)
            } else {
                ops.add(sum, term)
            }
        };
        let (x2, y2, xy) = (ops.mul(x, x), ops.mul(y, y), ops.mul(x, y));
        let sums = Sums {
            n: step(&mut ops, self.n, Real::ONE),
            sx: step(&mut ops, self.sx, x),
            sx2: step(&mut ops, self.sx2, x2),
            sy: step(&mut ops, self.sy, y),
            sy2: step(&mut ops, self.sy2, y2),
            sxy: step(&mut ops, self.sxy, xy),
        };
        ops.finish(sums)
    }

    /// Returns the means `(x̄, ȳ)`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperStatistics`] if `n` is zero.
    pub fn mean(self) -> Result<Arith<(Real, Real)>, Error> {
        let mut ops = Ops::default();
        let mx = ops.div(self.sx, self.n)?;
        let my = ops.div(self.sy, self.n)?;
        Ok(ops.finish((mx, my)))
    }

    /// Returns `n Σ² − (Σ)²` for the x terms (`y` false) or the y terms.
    fn spread(self, ops: &mut Ops, y: bool) -> Real {
        let (sum, sum2) = if y {
            (self.sy, self.sy2)
        } else {
            (self.sx, self.sx2)
        };
        let a = ops.mul(self.n, sum2);
        let b = ops.mul(sum, sum);
        ops.sub(a, b)
    }

    /// Returns `n Σxy − Σx Σy`.
    fn cross(self, ops: &mut Ops) -> Real {
        let a = ops.mul(self.n, self.sxy);
        let b = ops.mul(self.sx, self.sy);
        ops.sub(a, b)
    }

    /// Returns the sample standard deviations `(sx, sy)`, with divisor `n − 1`.
    ///
    /// Equal values give 0.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperStatistics`] if `n ≤ 1`, or if `n Σx² − (Σx)²` or the
    /// y counterpart is negative (rounding can cause this for nearly equal values).
    pub fn std_dev(self) -> Result<Arith<(Real, Real)>, Error> {
        if self.n <= Real::ONE {
            return Err(Error::ImproperStatistics);
        }
        let mut ops = Ops::default();
        let n1 = ops.sub(self.n, Real::ONE);
        let denominator = ops.mul(self.n, n1);
        let (vx, vy) = (self.spread(&mut ops, false), self.spread(&mut ops, true));
        if vx.is_negative() || vy.is_negative() {
            return Err(Error::ImproperStatistics);
        }
        let sx = ops.div(vx, denominator)?.sqrt()?;
        let sy = ops.div(vy, denominator)?.sqrt()?;
        Ok(ops.finish((sx, sy)))
    }

    /// Returns the least-squares line `y = intercept + slope · x`, as
    /// `(intercept, slope)`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperStatistics`] if `n ≤ 1`, or if `n Σx² − (Σx)²` is not
    /// positive (all x equal; rounding can also cause this for distinct, nearly equal x).
    pub fn regression(self) -> Result<Arith<(Real, Real)>, Error> {
        let mut ops = Ops::default();
        let (intercept, slope) = self.line(&mut ops)?;
        Ok(ops.finish((intercept, slope)))
    }

    fn line(self, ops: &mut Ops) -> Result<(Real, Real), Error> {
        if self.n <= Real::ONE {
            return Err(Error::ImproperStatistics);
        }
        let dx = self.spread(ops, false);
        if dx <= Real::ZERO {
            return Err(Error::ImproperStatistics);
        }
        let cross = self.cross(ops);
        let slope = ops.div(cross, dx)?;
        let t = ops.mul(slope, self.sx);
        let rest = ops.sub(self.sy, t);
        let intercept = ops.div(rest, self.n)?;
        Ok((intercept, slope))
    }

    /// Returns the estimate `ŷ` at `x` and the correlation coefficient `r`, as `(ŷ, r)`.
    ///
    /// `r` is computed as `(n Σxy − Σx Σy) / √(dx · dy)` with the square root and the
    /// division done in `f64` and rounded once, because rounding the root to 10 digits
    /// first changes the last digit of `r`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperStatistics`] under the conditions of
    /// [`Sums::regression`], or if all y are equal (`r` is undefined).
    pub fn estimate(self, x: Real) -> Result<Arith<(Real, Real)>, Error> {
        let mut ops = Ops::default();
        let (intercept, slope) = self.line(&mut ops)?;
        let dx = self.spread(&mut ops, false);
        let dy = self.spread(&mut ops, true);
        if dy <= Real::ZERO {
            return Err(Error::ImproperStatistics);
        }
        let cross = self.cross(&mut ops);
        // r = cross / √(dx·dy). The square root and quotient are taken in f64 and
        // rounded once: rounding √(dx·dy) to 10 digits first would often change the
        // last digit of r.
        let r = Real::from_f64(cross.to_f64() / (dx.to_f64() * dy.to_f64()).sqrt())?;
        ops.note(r);
        let r = r.value;
        let t = ops.mul(slope, x);
        let yhat = ops.add(intercept, t);
        Ok(ops.finish((yhat, r)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(v: u32) -> Real {
        Real::from(v)
    }

    fn data() -> Sums {
        let mut sums = Sums::from_array([Real::ZERO; STAT_COUNT]);
        for (x, y) in [(1, 2), (2, 4), (3, 5), (4, 4), (5, 5)] {
            sums = sums.add(n(x), n(y)).value;
        }
        sums
    }

    #[test]
    fn accumulates_and_removes() {
        let s = data();
        assert_eq!(
            s.to_array(),
            [n(5), n(15), n(55), n(20), n(86), n(66)],
            "n, Σx, Σx², Σy, Σy², Σxy"
        );
        let back = s.remove(n(5), n(5)).value;
        assert_eq!(back.to_array(), [n(4), n(10), n(30), n(15), n(61), n(41)]);
    }

    #[test]
    fn statistics_of_data_set() {
        let s = data();
        assert_eq!(s.mean().unwrap().value, (n(3), n(4)));
        let (sx, sy) = s.std_dev().unwrap().value;
        assert_eq!(sx.to_string(), "1.581138830E0");
        assert_eq!(sy.to_string(), "1.224744871E0");
        let (a, b) = s.regression().unwrap().value;
        assert_eq!(
            (a, b),
            (
                Real::from_scaled(false, 22, -1),
                Real::from_scaled(false, 6, -1)
            )
        );
        let (yhat, r) = s.estimate(n(6)).unwrap().value;
        assert_eq!(yhat, Real::from_scaled(false, 58, -1));
        assert_eq!(r.to_string(), "7.745966692E-1");
    }

    #[test]
    fn error_conditions() {
        let empty = Sums::from_array([Real::ZERO; STAT_COUNT]);
        assert_eq!(empty.mean(), Err(Error::ImproperStatistics));
        let one = empty.add(n(2), n(3)).value;
        assert!(one.mean().is_ok());
        assert_eq!(one.std_dev(), Err(Error::ImproperStatistics));
        assert_eq!(one.regression(), Err(Error::ImproperStatistics));
        // Equal x: s is 0 but the line is undefined.
        let same = one.add(n(2), n(5)).value;
        assert_eq!(same.std_dev().unwrap().value.0, Real::ZERO);
        assert_eq!(same.regression(), Err(Error::ImproperStatistics));
        // Equal y: the line exists but r does not.
        let flat = empty.add(n(1), n(3)).value.add(n(2), n(3)).value;
        assert!(flat.regression().is_ok());
        assert_eq!(flat.estimate(n(1)), Err(Error::ImproperStatistics));
    }
}
