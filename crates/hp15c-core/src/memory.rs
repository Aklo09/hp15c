//! Data storage registers (R0 to R9, R.0 to R.9, R20 to R65 and I), the accounting of
//! the register pool they share with program memory and the complex stack, and the MEM
//! status.

use crate::error::Error;
use crate::number::Real;
use std::fmt;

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

    /// Internal number: `n` for `Rn`, `10 + n` for `R.n`, which is also the register's
    /// number in indirect numbering. I is 20, which is the indirect number of R20, not
    /// of I, so use [`Memory::get`] rather than treating this as a register number.
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    /// Which kind of register this is, with its digit.
    pub(crate) fn kind(self) -> RegKind {
        match self.0 {
            INDEX_ID => RegKind::Index,
            n if n >= 10 => RegKind::Dotted(n - 10),
            n => RegKind::Numbered(n),
        }
    }
}

/// The kind of a [`Reg`], with the digit `n` of `Rn` or `R.n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RegKind {
    Numbered(u8),
    Dotted(u8),
    Index,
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

/// Where a register operand points: the index register I, or a data register by its
/// number in indirect numbering (0 to 9 are R0 to R9, 10 to 19 are R.0 to R.9, 20 to 65
/// are R20 to R65).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// The index register I.
    Index,
    /// A data register by its indirect number. It may be above the highest allocated one.
    Number(u8),
}

impl From<Reg> for Slot {
    fn from(reg: Reg) -> Slot {
        match reg.kind() {
            RegKind::Index => Slot::Index,
            RegKind::Numbered(n) => Slot::Number(n),
            RegKind::Dotted(n) => Slot::Number(n + 10),
        }
    }
}

/// The highest data register number the calculator can allocate (R65).
pub const MAX_HIGHEST: u8 = 65;

/// The registers R2 to R65 that data storage and program memory share.
pub const POOL_REGISTERS: usize = 64;

/// Pool registers that the complex stack (imaginary X, Y, Z, T and LASTx) takes while
/// complex mode is on.
pub const COMPLEX_REGISTERS: usize = 5;

/// The registers of the shared pool that nothing uses, or `None` if the data registers
/// R2 to R`dd`, `program_registers` registers of program memory and, when `complex` is
/// true, the 5 registers of the complex stack need more than the pool holds.
///
/// This is the one place that adds up what draws on the pool. Features that take
/// registers from it later (matrices, SOLVE, integration) subtract their share here.
pub(crate) fn uncommitted_registers(
    dd: u8,
    program_registers: usize,
    complex: bool,
) -> Option<usize> {
    let data = usize::from(dd).saturating_sub(1);
    let complex = if complex { COMPLEX_REGISTERS } else { 0 };
    POOL_REGISTERS.checked_sub(data.checked_add(program_registers)?.checked_add(complex)?)
}

/// The memory allocation that MEM shows: `dd uu pp-b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryStatus {
    /// `dd`: the highest allocated data register (1 to 65).
    pub highest_data_register: u8,
    /// `uu`: the pool registers that neither data, program memory nor the complex stack
    /// uses.
    pub uncommitted_registers: u8,
    /// `pp`: the pool registers that program memory takes.
    pub program_registers: u8,
    /// `b`: the bytes left in the last program register before another one is taken (0
    /// to 6, and 0 when the program is empty).
    pub spare_bytes: u8,
}

impl fmt::Display for MemoryStatus {
    /// Formats as the display shows it, for example `19 46 0-0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}-{}",
            self.highest_data_register,
            self.uncommitted_registers,
            self.program_registers,
            self.spare_bytes
        )
    }
}

/// The highest data register after reset: R.9.
const DEFAULT_HIGHEST: u8 = 19;

/// The data registers and the index register I.
///
/// Data registers are numbered 0 to `dd` in indirect numbering: 0 to 9 are R0 to R9, 10
/// to 19 are R.0 to R.9, and 20 to 65 are R20 to R65. `dd` is the highest allocated
/// register, 1 to 65, and starts at 19. Reading or writing a register above `dd` is
/// [`Error::ImproperRegister`]. I always exists.
///
/// With the `serde` feature, deserializing fails if `dd` is outside 1 to 65 or the
/// number of stored registers is not `dd + 1`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "MemoryRepr"))]
pub struct Memory {
    /// Registers 0 to `highest`, so its length is `highest + 1`.
    registers: Vec<Real>,
    index: Real,
    highest: u8,
}

/// The shape of [`Memory`] before its sizes are checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct MemoryRepr {
    registers: Vec<Real>,
    index: Real,
    highest: u8,
}

#[cfg(feature = "serde")]
impl TryFrom<MemoryRepr> for Memory {
    type Error = String;

    fn try_from(v: MemoryRepr) -> Result<Self, String> {
        if !(1..=MAX_HIGHEST).contains(&v.highest) {
            return Err(format!("invalid highest register {}", v.highest));
        }
        if v.registers.len() != usize::from(v.highest) + 1 {
            return Err(format!(
                "{} registers stored, but the highest register is {}",
                v.registers.len(),
                v.highest
            ));
        }
        Ok(Memory {
            registers: v.registers,
            index: v.index,
            highest: v.highest,
        })
    }
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            registers: vec![Real::ZERO; usize::from(DEFAULT_HIGHEST) + 1],
            index: Real::ZERO,
            highest: DEFAULT_HIGHEST,
        }
    }
}

impl Memory {
    /// Reads a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    pub fn get(&self, reg: Reg) -> Result<Real, Error> {
        self.read(reg.into())
    }

    /// Writes a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    pub fn set(&mut self, reg: Reg, value: Real) -> Result<(), Error> {
        self.write(reg.into(), value)
    }

    /// Reads a register by slot. Fails with [`Error::ImproperRegister`] above `dd`.
    pub(crate) fn read(&self, slot: Slot) -> Result<Real, Error> {
        match slot {
            Slot::Index => Ok(self.index),
            Slot::Number(n) => self
                .registers
                .get(usize::from(n))
                .copied()
                .ok_or(Error::ImproperRegister),
        }
    }

    /// Writes a register by slot. Fails with [`Error::ImproperRegister`] above `dd`.
    pub(crate) fn write(&mut self, slot: Slot, value: Real) -> Result<(), Error> {
        let target = match slot {
            Slot::Index => &mut self.index,
            Slot::Number(n) => self
                .registers
                .get_mut(usize::from(n))
                .ok_or(Error::ImproperRegister)?,
        };
        *target = value;
        Ok(())
    }

    /// The highest allocated data register, `dd` (1 to 65).
    pub fn highest(&self) -> u8 {
        self.highest
    }

    /// Sets the highest allocated data register to `dd`. Registers above `dd` are
    /// discarded and new ones start at zero.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InsufficientMemory`] if `dd` is above 65. A `dd` of 0 is treated
    /// as 1.
    pub fn resize(&mut self, dd: u8) -> Result<(), Error> {
        if dd > MAX_HIGHEST {
            return Err(Error::InsufficientMemory);
        }
        let dd = dd.max(1);
        self.registers.resize(usize::from(dd) + 1, Real::ZERO);
        self.highest = dd;
        Ok(())
    }

    /// The statistics registers R2 to R7 (n, Σx, Σx², Σy, Σy², Σxy), in that order.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if R7 is not allocated.
    pub fn statistics(&self) -> Result<[Real; STAT_COUNT], Error> {
        match self.registers.get(2..8) {
            Some(&[r2, r3, r4, r5, r6, r7]) => Ok([r2, r3, r4, r5, r6, r7]),
            _ => Err(Error::ImproperRegister),
        }
    }

    /// Overwrites the statistics registers R2 to R7.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if R7 is not allocated.
    pub fn set_statistics(&mut self, values: [Real; STAT_COUNT]) -> Result<(), Error> {
        self.registers
            .get_mut(2..8)
            .ok_or(Error::ImproperRegister)?
            .copy_from_slice(&values);
        Ok(())
    }

    /// The index register I.
    pub fn index_register(&self) -> Real {
        self.index
    }

    /// Sets all registers R0 to R`dd`, and I, to zero. `dd` is unchanged.
    pub fn clear(&mut self) {
        self.registers.fill(Real::ZERO);
        self.index = Real::ZERO;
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
        m.set_statistics(stats).unwrap();
        assert_eq!(m.get(Reg::numbered(2).unwrap()).unwrap(), v);
        assert_eq!(m.get(Reg::numbered(7).unwrap()).unwrap(), v);
        assert_eq!(m.statistics(), Ok(stats));
        m.clear();
        assert_eq!(m.index_register(), Real::ZERO);
        assert_eq!(m.get(reg).unwrap(), Real::ZERO);
    }

    #[test]
    fn resize_keeps_and_zeroes() {
        let mut m = Memory::default();
        assert_eq!(m.highest(), 19);
        m.write(Slot::Number(19), Real::ONE).unwrap();
        m.resize(10).unwrap();
        assert_eq!(m.read(Slot::Number(19)), Err(Error::ImproperRegister));
        assert_eq!(m.statistics().map(|s| s[0]), Ok(Real::ZERO));
        m.resize(30).unwrap();
        assert_eq!(m.read(Slot::Number(19)), Ok(Real::ZERO));
        m.resize(0).unwrap();
        assert_eq!(m.highest(), 1);
        assert_eq!(m.statistics(), Err(Error::ImproperRegister));
        assert_eq!(m.resize(66), Err(Error::InsufficientMemory));
        assert_eq!(m.highest(), 1);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_inconsistent_memory() {
        let m = Memory::default();
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Memory>(&json).unwrap(), m);
        let bad_dd = json.replace("\"highest\":19", "\"highest\":20");
        assert_ne!(bad_dd, json);
        assert!(serde_json::from_str::<Memory>(&bad_dd).is_err());
        for dd in ["0", "66", "255"] {
            let bad = json.replace("\"highest\":19", &format!("\"highest\":{dd}"));
            assert!(serde_json::from_str::<Memory>(&bad).is_err(), "dd {dd}");
        }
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
