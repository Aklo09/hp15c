//! Data storage registers (R0 to R9, R.0 to R.9, R20 to R65 and I), the accounting of
//! the register pool they share with program memory, the complex stack, the matrix
//! elements and the state of a SOLVE or ∫ in progress, and the MEM status.

use crate::error::Error;
use crate::matrix::Value;
use crate::number::Real;
use std::fmt;

/// Number of statistics registers (R2 to R7).
pub const STAT_COUNT: usize = 6;

/// A register address: `R0` to `R9`, `R.0` to `R.9`, or the index register I.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RegRepr"))]
pub struct Reg(u8);

/// Internal number of the index register I.
const INDEX_ID: u8 = 20;

/// The saved form of a [`Reg`], a plain number from 0 to 20 (20 is I), checked by
/// `TryFrom`. `Reg` has no public conversion from a number because 20 means I here but
/// R20 everywhere else.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct RegRepr(u8);

#[cfg(feature = "serde")]
impl TryFrom<RegRepr> for Reg {
    type Error = String;

    fn try_from(RegRepr(v): RegRepr) -> Result<Self, String> {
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

    /// The name of data register `n` in indirect numbering, as the calculator writes it:
    /// `R0` to `R9`, `R.0` to `R.9` for 10 to 19, and `R20` and up for the registers a
    /// `DIM` adds. Use it to label what
    /// [`Calculator::register_value_by_number`](crate::Calculator::register_value_by_number)
    /// reads.
    ///
    /// It is an associated function because a `Reg` cannot hold R20 and up. A `Reg`'s
    /// own text comes from its [`Display`](std::fmt::Display) implementation.
    ///
    /// ```
    /// use hp15c_core::Reg;
    ///
    /// assert_eq!(Reg::indirect_name(3), "R3");
    /// assert_eq!(Reg::indirect_name(13), "R.3");
    /// assert_eq!(Reg::indirect_name(20), "R20");
    /// ```
    pub fn indirect_name(n: u8) -> String {
        Slot::Number(n).to_string()
    }

    /// Internal number: `n` for `Rn`, `10 + n` for `R.n`, which is also the register's
    /// number in indirect numbering. I is 20, which is the indirect number of R20, not
    /// of I, so use [`Calculator::register`](crate::Calculator::register) to read a register rather
    /// than treating this as a register number.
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
    /// Formats as `R3`, `R.3` or `I`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&Slot::from(*self), f)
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

impl fmt::Display for Slot {
    /// Formats as the calculator names the register: `I`, `R0` to `R9`, `R.0` to `R.9`
    /// for 10 to 19, and `R20` upwards.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Slot::Index => write!(f, "I"),
            Slot::Number(n @ 10..=19) => write!(f, "R.{}", n - 10),
            Slot::Number(n) => write!(f, "R{n}"),
        }
    }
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

/// Pool registers that a SOLVE in progress keeps for its state (Owner's Handbook p. 193).
pub const SOLVE_REGISTERS: usize = 5;

/// Pool registers that the ∫ in progress and any SOLVE running with it keep for their
/// state (Owner's Handbook p. 204 and Appendix C p. 218). A SOLVE alone takes
/// [`SOLVE_REGISTERS`]; the two together take this many, not the sum.
pub const INTEGRATE_REGISTERS: usize = 23;

/// The pool registers held while a SOLVE and a ∫ are in progress: none, a SOLVE alone
/// [`SOLVE_REGISTERS`], and a ∫ with or without a SOLVE [`INTEGRATE_REGISTERS`].
pub(crate) fn iteration_registers(solve_active: bool, integrate_active: bool) -> usize {
    match (solve_active, integrate_active) {
        (_, true) => INTEGRATE_REGISTERS,
        (true, false) => SOLVE_REGISTERS,
        (false, false) => 0,
    }
}

/// The registers of the shared pool that nothing uses, or `None` if the data registers
/// R2 to R`dd`, `program_registers` registers of program memory, when `complex` is true
/// the 5 registers of the complex stack, `matrix_elements` matrix elements (one register
/// each) and `iteration_registers` registers held by a SOLVE or ∫ in progress (see
/// [`iteration_registers`]) need more than the pool holds.
///
/// This is the one place that adds up what draws on the pool.
pub(crate) fn uncommitted_registers(
    dd: u8,
    program_registers: usize,
    complex: bool,
    matrix_elements: usize,
    iteration_registers: usize,
) -> Option<usize> {
    let data = usize::from(dd).saturating_sub(1);
    let complex = if complex { COMPLEX_REGISTERS } else { 0 };
    POOL_REGISTERS.checked_sub(
        data.checked_add(program_registers)?
            .checked_add(complex)?
            .checked_add(matrix_elements)?
            .checked_add(iteration_registers)?,
    )
}

/// The memory allocation that MEM shows: `dd uu pp-b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryStatus {
    /// `dd`: the highest allocated data register (1 to 65).
    pub highest_data_register: u8,
    /// `uu`: the pool registers that neither data, program memory, the complex stack, matrix
    /// elements nor a SOLVE or ∫ in progress use.
    pub uncommitted_registers: u8,
    /// `pp`: the pool registers that program memory takes.
    pub program_registers: u8,
    /// `b`: the bytes left in the last program register before another one is taken (0
    /// to 6, and 0 when the program is empty).
    pub spare_bytes: u8,
}

impl fmt::Display for MemoryStatus {
    /// Formats as the display shows it, with `dd`, `uu` and `pp` each right-aligned in two
    /// cells: `19 46  0-0`, `19 45  1-6`, ` 1 64  0-0`. Measured on an original HP-15C
    /// (2026-12-09), and `uu` below 10 is placed like the others (`56  9  0-0`, check 39
    /// in `docs/checks-round3.md`, 2026-12-12).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:>2} {:>2} {:>2}-{}",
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
/// Each holds a [`Value`]: a number or a matrix descriptor. [`Memory::get`] reads a number
/// and [`Memory::get_value`] either kind.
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
pub(crate) struct Memory {
    /// Registers 0 to `highest`, so its length is `highest + 1`.
    registers: Vec<Value>,
    index: Value,
    highest: u8,
}

/// The shape of [`Memory`] before its sizes are checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct MemoryRepr {
    registers: Vec<Value>,
    index: Value,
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
            registers: vec![Value::Number(Real::ZERO); usize::from(DEFAULT_HIGHEST) + 1],
            index: Value::Number(Real::ZERO),
            highest: DEFAULT_HIGHEST,
        }
    }
}

impl Memory {
    /// Reads a register as a number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one, and [`Error::ImproperMatrixOperation`] if it holds a matrix
    /// descriptor.
    pub fn get(&self, reg: Reg) -> Result<Real, Error> {
        self.read_number(reg.into())
    }

    /// Reads a register, which holds a number or a matrix descriptor.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    pub fn get_value(&self, reg: Reg) -> Result<Value, Error> {
        self.read(reg.into())
    }

    /// Writes a number to a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    #[cfg(test)]
    pub fn set(&mut self, reg: Reg, value: Real) -> Result<(), Error> {
        self.write(reg.into(), value.into())
    }

    /// Writes a number or a matrix descriptor to a register.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    #[cfg(test)]
    pub fn set_value(&mut self, reg: Reg, value: Value) -> Result<(), Error> {
        self.write(reg.into(), value)
    }

    /// Reads a register by slot. Fails with [`Error::ImproperRegister`] above `dd`.
    pub(crate) fn read(&self, slot: Slot) -> Result<Value, Error> {
        match slot {
            Slot::Index => Ok(self.index),
            Slot::Number(n) => self
                .registers
                .get(usize::from(n))
                .copied()
                .ok_or(Error::ImproperRegister),
        }
    }

    /// Reads a register by slot as a number. Fails with [`Error::ImproperRegister`] above
    /// `dd` and with [`Error::ImproperMatrixOperation`] for a descriptor.
    pub(crate) fn read_number(&self, slot: Slot) -> Result<Real, Error> {
        self.read(slot)?.number()
    }

    /// Writes a register by slot. Fails with [`Error::ImproperRegister`] above `dd`.
    pub(crate) fn write(&mut self, slot: Slot, value: Value) -> Result<(), Error> {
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
        self.registers
            .resize(usize::from(dd) + 1, Value::Number(Real::ZERO));
        self.highest = dd;
        Ok(())
    }

    /// The statistics registers R2 to R7 (n, Σx, Σx², Σy, Σy², Σxy), in that order.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if R7 is not allocated, and
    /// [`Error::ImproperMatrixOperation`] if one of the registers holds a matrix
    /// descriptor.
    pub fn statistics(&self) -> Result<[Real; STAT_COUNT], Error> {
        match self.registers.get(2..8) {
            Some(&[r2, r3, r4, r5, r6, r7]) => Ok([
                r2.number()?,
                r3.number()?,
                r4.number()?,
                r5.number()?,
                r6.number()?,
                r7.number()?,
            ]),
            _ => Err(Error::ImproperRegister),
        }
    }

    /// Overwrites the statistics registers R2 to R7 with numbers.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if R7 is not allocated.
    pub fn set_statistics(&mut self, values: [Real; STAT_COUNT]) -> Result<(), Error> {
        let registers = self
            .registers
            .get_mut(2..8)
            .ok_or(Error::ImproperRegister)?;
        for (register, value) in registers.iter_mut().zip(values) {
            *register = Value::Number(value);
        }
        Ok(())
    }

    /// The index register I as a number, or zero if it holds a matrix descriptor (see
    /// [`Memory::index_value`]).
    pub fn index_register(&self) -> Real {
        self.index.number_or_zero()
    }

    /// The index register I, which holds a number or a matrix descriptor.
    pub fn index_value(&self) -> Value {
        self.index
    }

    /// Sets all registers R0 to R`dd`, and I, to the number zero. `dd` is unchanged.
    pub fn clear(&mut self) {
        self.registers.fill(Value::Number(Real::ZERO));
        self.index = Value::Number(Real::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_names_follow_the_calculator() {
        assert_eq!(Reg::indirect_name(0), "R0");
        assert_eq!(Reg::indirect_name(9), "R9");
        assert_eq!(Reg::indirect_name(10), "R.0");
        assert_eq!(Reg::indirect_name(19), "R.9");
        assert_eq!(Reg::indirect_name(20), "R20");
        assert_eq!(Reg::indirect_name(65), "R65");
        assert_eq!(Reg::numbered(3).unwrap().to_string(), "R3");
        assert_eq!(Reg::dotted(3).unwrap().to_string(), "R.3");
        assert_eq!(Reg::I.to_string(), "I");
        assert_eq!(Slot::Index.to_string(), "I");
    }

    #[test]
    fn mem_text_right_aligns_the_program_registers() {
        let status = |dd, uu, pp, b| {
            MemoryStatus {
                highest_data_register: dd,
                uncommitted_registers: uu,
                program_registers: pp,
                spare_bytes: b,
            }
            .to_string()
        };
        // Measured on an original HP-15C (2026-12-09).
        assert_eq!(status(19, 46, 0, 0), "19 46  0-0");
        assert_eq!(status(19, 45, 1, 6), "19 45  1-6");
        assert_eq!(status(19, 0, 46, 0), "19  0 46-0");
        assert_eq!(status(63, 0, 2, 6), "63  0  2-6");
        // Measured, check 11b: a one-digit dd is right-aligned too.
        assert_eq!(status(1, 64, 0, 0), " 1 64  0-0");
    }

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
        let v = Real::from(7_u8);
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
    fn registers_hold_descriptors() {
        use crate::matrix::MatrixName;
        let mut m = Memory::default();
        let reg = Reg::numbered(4).unwrap();
        let a = Value::Matrix(MatrixName::A);
        m.set_value(reg, a).unwrap();
        assert_eq!(m.get_value(reg), Ok(a));
        assert_eq!(m.get(reg), Err(Error::ImproperMatrixOperation));
        // A register that does not exist is reported before the descriptor is.
        assert_eq!(
            m.read_number(Slot::Number(66)),
            Err(Error::ImproperRegister)
        );
        // A descriptor in R2 to R7 stops the statistics; I reads as zero as a number.
        m.set_value(Reg::numbered(7).unwrap(), a).unwrap();
        assert_eq!(m.statistics(), Err(Error::ImproperMatrixOperation));
        m.set_value(Reg::I, a).unwrap();
        assert_eq!(m.index_value(), a);
        assert_eq!(m.index_register(), Real::ZERO);
        // A number replaces the descriptor; CLEAR REG sets descriptors to zero.
        m.set(reg, Real::ONE).unwrap();
        assert_eq!(m.get(reg), Ok(Real::ONE));
        m.clear();
        assert_eq!(
            m.get_value(Reg::numbered(7).unwrap()),
            Ok(Value::Number(Real::ZERO))
        );
        assert_eq!(m.index_value(), Value::Number(Real::ZERO));
        // Overwriting the statistics registers replaces descriptors too.
        m.set_value(Reg::numbered(3).unwrap(), a).unwrap();
        m.set_statistics([Real::ONE; STAT_COUNT]).unwrap();
        assert_eq!(m.statistics(), Ok([Real::ONE; STAT_COUNT]));
    }

    #[test]
    fn the_pool_counts_every_user() {
        // 18 data registers (R2 to R19), 3 program registers, 5 for the complex stack and
        // 10 matrix elements leave 28 of the 64.
        assert_eq!(uncommitted_registers(19, 3, true, 10, 0), Some(28));
        assert_eq!(uncommitted_registers(19, 3, false, 10, 0), Some(33));
        assert_eq!(uncommitted_registers(1, 0, false, 64, 0), Some(0));
        assert_eq!(uncommitted_registers(1, 0, false, 65, 0), None);
        assert_eq!(uncommitted_registers(19, 0, false, usize::MAX, 0), None);
        // A SOLVE in progress holds 5 registers, a ∫ 23, and both together 23.
        assert_eq!(iteration_registers(true, false), SOLVE_REGISTERS);
        assert_eq!(iteration_registers(false, true), INTEGRATE_REGISTERS);
        assert_eq!(iteration_registers(true, true), INTEGRATE_REGISTERS);
        assert_eq!(iteration_registers(false, false), 0);
        assert_eq!(uncommitted_registers(1, 0, false, 41, 23), Some(0));
        assert_eq!(uncommitted_registers(1, 0, false, 42, 23), None);
        assert_eq!(
            uncommitted_registers(19, 3, true, 10, SOLVE_REGISTERS),
            Some(23)
        );
        assert_eq!(uncommitted_registers(1, 0, false, 59, 5), Some(0));
        assert_eq!(uncommitted_registers(1, 0, false, 59, 6), None);
    }

    #[test]
    fn resize_keeps_and_zeroes() {
        let mut m = Memory::default();
        assert_eq!(m.highest(), 19);
        m.write(Slot::Number(19), Real::ONE.into()).unwrap();
        m.resize(10).unwrap();
        assert_eq!(m.read(Slot::Number(19)), Err(Error::ImproperRegister));
        assert_eq!(m.statistics().map(|s| s[0]), Ok(Real::ZERO));
        m.resize(30).unwrap();
        assert_eq!(m.read_number(Slot::Number(19)), Ok(Real::ZERO));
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
