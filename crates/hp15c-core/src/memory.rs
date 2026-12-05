//! Data storage registers.

use crate::error::Error;
use crate::number::Real;
use std::fmt;

/// Number of directly addressable registers: R0 to R9 and R.0 to R.9.
const DIRECT_REGISTERS: usize = 20;

/// Number of statistics registers (R2 to R7).
pub const STAT_COUNT: usize = 6;

/// A register address: `R0` to `R9`, `R.0` to `R.9`, or the index register I.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u8"))]
pub struct Reg(u8);

/// Internal number of the index register I.
const INDEX_ID: u8 = 20;

#[cfg(feature = "serde")]
impl TryFrom<u8> for Reg {
    type Error = String;

    fn try_from(v: u8) -> Result<Self, String> {
        if v <= INDEX_ID {
            Ok(Reg(v))
        } else {
            Err(format!("invalid register number {v}"))
        }
    }
}

impl Reg {
    /// `Rn`, for `n` from 0 to 9. Returns `None` for any other `n`.
    pub fn numbered(n: u8) -> Option<Reg> {
        (n <= 9).then_some(Reg(n))
    }

    /// `R.n`, for `n` from 0 to 9. Returns `None` for any other `n`.
    pub fn dotted(n: u8) -> Option<Reg> {
        (n <= 9).then_some(Reg(n + 10))
    }

    /// The index register I.
    pub const I: Reg = Reg(INDEX_ID);

    /// Position in the register array: `n` for `Rn`, `10 + n` for `R.n`. For I this is
    /// 20, one past the array; use [`Memory::get`] rather than indexing.
    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}

impl fmt::Display for Reg {
    /// Formats as `R3` or `R.3`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == INDEX_ID {
            write!(f, "I")
        } else if self.0 >= 10 {
            write!(f, "R.{}", self.0 - 10)
        } else {
            write!(f, "R{}", self.0)
        }
    }
}

/// The storage registers R0 to R9 and R.0 to R.9, and the index register I.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Memory {
    registers: [Real; DIRECT_REGISTERS],
    index: Real,
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            registers: [Real::ZERO; DIRECT_REGISTERS],
            index: Real::ZERO,
        }
    }
}

impl Memory {
    /// Reads a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register does not exist.
    pub fn get(&self, reg: Reg) -> Result<Real, Error> {
        if reg == Reg::I {
            return Ok(self.index);
        }
        self.registers
            .get(reg.index())
            .copied()
            .ok_or(Error::ImproperRegister)
    }

    /// Writes a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register does not exist.
    pub fn set(&mut self, reg: Reg, value: Real) -> Result<(), Error> {
        if reg == Reg::I {
            self.index = value;
            return Ok(());
        }
        let slot = self
            .registers
            .get_mut(reg.index())
            .ok_or(Error::ImproperRegister)?;
        *slot = value;
        Ok(())
    }

    /// The statistics registers R2 to R7 (n, Σx, Σx², Σy, Σy², Σxy), in that order.
    pub fn statistics(&self) -> [Real; STAT_COUNT] {
        let [_, _, r2, r3, r4, r5, r6, r7, ..] = self.registers;
        [r2, r3, r4, r5, r6, r7]
    }

    /// Overwrites the statistics registers R2 to R7.
    pub fn set_statistics(&mut self, values: [Real; STAT_COUNT]) {
        let [_, _, r2, r3, r4, r5, r6, r7, ..] = &mut self.registers;
        let [n, sx, sx2, sy, sy2, sxy] = values;
        (*r2, *r3, *r4, *r5, *r6, *r7) = (n, sx, sx2, sy, sy2, sxy);
    }

    /// The index register I.
    pub fn index_register(&self) -> Real {
        self.index
    }

    /// Sets all registers, including I, to zero.
    pub fn clear(&mut self) {
        *self = Memory::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addressing() {
        assert_eq!(Reg::numbered(9).map(Reg::index), Some(9));
        assert_eq!(Reg::dotted(0).map(Reg::index), Some(10));
        assert_eq!(Reg::dotted(9).map(Reg::index), Some(19));
        assert_eq!(Reg::numbered(10), None);
        assert_eq!(Reg::dotted(3).unwrap().to_string(), "R.3");
        assert_eq!(Reg::I.to_string(), "I");
    }

    #[test]
    fn set_get_clear() {
        let mut m = Memory::default();
        let reg = Reg::dotted(2).unwrap();
        let v = Real::from_scaled(false, 7, 0);
        m.set(reg, v).unwrap();
        assert_eq!(m.get(reg).unwrap(), v);
        m.set(Reg::I, v).unwrap();
        assert_eq!(m.index_register(), v);
        let mut stats = [Real::ZERO; STAT_COUNT];
        stats[0] = v;
        stats[5] = v;
        m.set_statistics(stats);
        assert_eq!(m.get(Reg::numbered(2).unwrap()).unwrap(), v);
        assert_eq!(m.get(Reg::numbered(7).unwrap()).unwrap(), v);
        assert_eq!(m.statistics(), stats);
        m.clear();
        assert_eq!(m.index_register(), Real::ZERO);
        assert_eq!(m.get(reg).unwrap(), Real::ZERO);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_invalid_register() {
        assert_eq!(serde_json::from_str::<Reg>("20").unwrap(), Reg::I);
        assert_eq!(
            serde_json::from_str::<Reg>("19").unwrap(),
            Reg::dotted(9).unwrap()
        );
        assert!(serde_json::from_str::<Reg>("21").is_err());
        assert!(serde_json::from_str::<Reg>("255").is_err());
        let json = serde_json::to_string(&Reg::numbered(4).unwrap()).unwrap();
        assert_eq!(
            serde_json::from_str::<Reg>(&json).unwrap(),
            Reg::numbered(4).unwrap()
        );
    }
}
