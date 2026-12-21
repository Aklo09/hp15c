//! Data storage registers (R0 to R9, R.0 to R.9, R20 to R65 and I), the accounting of
//! the register pool they share with program memory, the complex stack, the matrix
//! elements and the state of a SOLVE or ∫ in progress, and the MEM status.

use crate::digit::Digit;
use crate::error::{Error, OutOfRange};
use crate::invariant::Invariant;
use crate::matrix::Value;
use crate::number::Real;
use std::fmt;

/// Number of statistics registers (R2 to R7).
pub const STAT_COUNT: usize = 6;

/// A register address: `R0` to `R9`, `R.0` to `R.9`, or the index register I.
///
/// A `Reg` cannot name `R20` and above, which only an indirect address reaches. Build one
/// with [`Reg::numbered`], [`Reg::dotted`] or [`Reg::I`]. Its `Display` text is `R3`,
/// `R.3` or `I`. To name any storage register, up to R65, use [`StorageRegister`].
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, Reg};
///
/// assert_eq!(Reg::numbered(Digit::D3).to_string(), "R3");
/// assert_eq!(Reg::dotted(Digit::D3).to_string(), "R.3");
/// assert_eq!(Reg::I.to_string(), "I");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// Returns the register `Rn`, for the digit `n`.
    pub const fn numbered(n: Digit) -> Reg {
        Reg(n.get())
    }

    /// Returns the register `R.n`, for the digit `n`.
    pub const fn dotted(n: Digit) -> Reg {
        Reg(n.get() + 10)
    }

    /// The index register I.
    pub const I: Reg = Reg(INDEX_ID);

    /// Returns the internal number: `n` for `Rn` and `10 + n` for `R.n`, the same as in
    /// indirect numbering, and 20 for I. In indirect numbering 20 is R20, so convert to a
    /// [`Slot`] to address a register.
    pub(crate) fn index(self) -> usize {
        usize::from(self.0)
    }

    /// Returns which kind of register this is, with its digit.
    pub(crate) fn kind(self) -> RegKind {
        match self.0 {
            INDEX_ID => RegKind::Index,
            n if n >= 10 => RegKind::Dotted(Digit::new(n - 10).or_invariant(Digit::D0)),
            n => RegKind::Numbered(Digit::new(n).or_invariant(Digit::D0)),
        }
    }
}

/// The kind of a [`Reg`], with the digit `n` of `Rn` or `R.n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RegKind {
    Numbered(Digit),
    Dotted(Digit),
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
            RegKind::Numbered(n) => Slot::Number(n.get()),
            RegKind::Dotted(n) => Slot::Number(n.get() + 10),
        }
    }
}

/// Any storage register of the calculator: R0 to R65 or the index register I.
///
/// A [`Reg`] is what an instruction names directly, so it stops at R.9 and I. A
/// `StorageRegister` is a register as `(i)` reaches it, so it also covers R20 to R65. It
/// only says that the register exists on the calculator: whether it is allocated depends
/// on `DIM` (see [`Calculator::register`](crate::Calculator::register)).
///
/// Numbers are the indirect numbers: 0 to 9 are R0 to R9, 10 to 19 are R.0 to R.9 and 20
/// to 65 are R20 to R65. Its `Display` text is the name the calculator writes: `R3`,
/// `R.3`, `R20` or `I`.
///
/// # Examples
///
/// ```
/// use hp15c_core::{Digit, Reg, StorageRegister};
///
/// assert_eq!(StorageRegister::new(13).map(|r| r.to_string()), Some("R.3".to_owned()));
/// assert_eq!(StorageRegister::new(20).map(|r| r.to_string()), Some("R20".to_owned()));
/// assert_eq!(StorageRegister::I.to_string(), "I");
/// // There is no R66.
/// assert_eq!(StorageRegister::new(66), None);
/// // Every `Reg` is a storage register.
/// assert_eq!(Some(StorageRegister::from(Reg::dotted(Digit::D3))), StorageRegister::new(13));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StorageRegister(Slot);

impl StorageRegister {
    /// The index register I.
    pub const I: StorageRegister = StorageRegister(Slot::Index);

    /// Returns the register with indirect number `n`, or `None` if `n` is above 65.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::StorageRegister;
    ///
    /// assert!(StorageRegister::new(65).is_some());
    /// assert!(StorageRegister::new(66).is_none());
    /// ```
    pub const fn new(n: u8) -> Option<StorageRegister> {
        if n <= MAX_HIGHEST {
            Some(StorageRegister(Slot::Number(n)))
        } else {
            None
        }
    }

    /// Returns the indirect number, from 0 to 65, or `None` for the index register I.
    ///
    /// # Examples
    ///
    /// ```
    /// use hp15c_core::StorageRegister;
    ///
    /// assert_eq!(StorageRegister::new(20).and_then(StorageRegister::number), Some(20));
    /// assert_eq!(StorageRegister::I.number(), None);
    /// ```
    pub fn number(self) -> Option<u8> {
        match self.0 {
            Slot::Index => None,
            Slot::Number(n) => Some(n),
        }
    }
}

impl TryFrom<u8> for StorageRegister {
    type Error = OutOfRange;

    /// Converts an indirect number, which must be at most 65.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] if `n` is above 65.
    fn try_from(n: u8) -> Result<Self, OutOfRange> {
        StorageRegister::new(n).ok_or(OutOfRange::new("register number", n.into()))
    }
}

impl From<Reg> for StorageRegister {
    fn from(reg: Reg) -> Self {
        StorageRegister(reg.into())
    }
}

impl From<StorageRegister> for Slot {
    fn from(register: StorageRegister) -> Slot {
        register.0
    }
}

impl fmt::Display for StorageRegister {
    /// Formats as `R3`, `R.3`, `R20` or `I`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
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

/// Returns the pool registers held while a SOLVE and a ∫ are in progress: none, a SOLVE
/// alone [`SOLVE_REGISTERS`], and a ∫ with or without a SOLVE [`INTEGRATE_REGISTERS`].
pub(crate) fn iteration_registers(solve_active: bool, integrate_active: bool) -> usize {
    match (solve_active, integrate_active) {
        (_, true) => INTEGRATE_REGISTERS,
        (true, false) => SOLVE_REGISTERS,
        (false, false) => 0,
    }
}

/// Everything that draws on the shared register pool. [`PoolUsage::free`] is the one place
/// that adds it up.
///
/// [`Calculator::pool`](crate::Calculator::pool) gives what the calculator uses now. To ask
/// whether a change fits, change the field it affects:
/// `PoolUsage { complex: true, ..self.pool() }.check()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PoolUsage {
    /// `dd`: the highest data register. R0 and R1 are not in the pool, so R2 to R`dd` take
    /// one register each.
    pub highest_data_register: u8,
    /// `pp`: the registers of program memory.
    pub program_registers: usize,
    /// Whether the complex stack exists, which takes [`COMPLEX_REGISTERS`].
    pub complex: bool,
    /// The elements of all matrices, one register each.
    pub matrix_elements: usize,
    /// The registers held by a SOLVE or ∫ in progress; see [`iteration_registers`].
    pub iteration_registers: usize,
}

impl PoolUsage {
    /// Returns the registers of the pool that nothing uses, or `None` if more are needed
    /// than the pool has.
    pub fn free(self) -> Option<usize> {
        let data = usize::from(self.highest_data_register).saturating_sub(1);
        let complex = if self.complex { COMPLEX_REGISTERS } else { 0 };
        POOL_REGISTERS.checked_sub(
            data.checked_add(self.program_registers)?
                .checked_add(complex)?
                .checked_add(self.matrix_elements)?
                .checked_add(self.iteration_registers)?,
        )
    }

    /// Fails unless everything fits in the pool.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InsufficientMemory`] if more registers are needed than it has.
    pub fn check(self) -> Result<(), Error> {
        self.free().map(drop).ok_or(Error::InsufficientMemory)
    }
}

/// The memory allocation that MEM shows, in the form `dd uu pp-b`.
///
/// [`Calculator::memory_status`](crate::Calculator::memory_status) returns it. Its
/// `Display` text is the display of MEM, with `dd`, `uu` and `pp` each right-aligned in
/// two cells, such as `19 46  0-0`.
///
/// # Examples
///
/// ```
/// use hp15c_core::Calculator;
///
/// let calc = Calculator::new();
/// let status = calc.memory_status();
/// assert_eq!(status.highest_data_register, 19);
/// assert_eq!(status.to_string(), "19 46  0-0");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryStatus {
    /// `dd`: the highest allocated data register, from 1 to 65.
    pub highest_data_register: u8,
    /// `uu`: the pool registers that neither data, program memory, the complex stack,
    /// matrix elements nor a SOLVE or ∫ in progress use.
    pub uncommitted_registers: u8,
    /// `pp`: the pool registers that program memory takes.
    pub program_registers: u8,
    /// `b`: the bytes left in the last program register before another one is taken, from
    /// 0 to 6.
    ///
    /// It is 0 when the program is empty.
    pub spare_bytes: u8,
}

impl fmt::Display for MemoryStatus {
    /// Formats as the display of MEM shows it, with `dd`, `uu` and `pp` each
    /// right-aligned in two cells: `19 46  0-0`, `19 45  1-6`, ` 1 64  0-0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The layout was measured on an original HP-15C (2026-12-09), and `uu` below 10
        // is placed like the others (`56  9  0-0`, check 39 in `docs/checks-round3.md`,
        // 2026-12-12).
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
/// Each holds a [`Value`]: a number or a matrix descriptor, read with
/// [`Memory::read`].
///
/// Data registers are numbered 0 to `dd` in indirect numbering: 0 to 9 are R0 to R9, 10
/// to 19 are R.0 to R.9, and 20 to 65 are R20 to R65. `dd` is the highest allocated
/// register, 1 to 65, and starts at 19. Reading or writing a register above `dd` is
/// [`Error::ImproperRegister`]. I always exists.
///
/// With the `serde` feature, deserializing fails if the number of stored registers is
/// outside 2 to 66, that is, `dd` outside 1 to 65.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "MemoryRepr"))]
pub(crate) struct Memory {
    /// Registers 0 to `dd`, so its length is `dd + 1`.
    registers: Vec<Value>,
    index: Value,
}

/// The shape of [`Memory`] before its sizes are checked.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
struct MemoryRepr {
    registers: Vec<Value>,
    index: Value,
}

#[cfg(feature = "serde")]
impl TryFrom<MemoryRepr> for Memory {
    type Error = String;

    fn try_from(v: MemoryRepr) -> Result<Self, String> {
        if !(2..=usize::from(MAX_HIGHEST) + 1).contains(&v.registers.len()) {
            return Err(format!(
                "{} registers stored, but there are 2 to {}",
                v.registers.len(),
                usize::from(MAX_HIGHEST) + 1
            ));
        }
        Ok(Memory {
            registers: v.registers,
            index: v.index,
        })
    }
}

impl Default for Memory {
    fn default() -> Self {
        Memory {
            registers: vec![Value::Number(Real::ZERO); usize::from(DEFAULT_HIGHEST) + 1],
            index: Value::Number(Real::ZERO),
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
    #[cfg(test)]
    pub fn get(&self, reg: Reg) -> Result<Real, Error> {
        self.read_number(reg.into())
    }

    /// Reads a register, which holds a number or a matrix descriptor.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if the register is above the highest
    /// allocated one.
    #[cfg(test)]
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
    #[cfg(test)]
    pub(crate) fn read_number(&self, slot: Slot) -> Result<Real, Error> {
        Real::try_from(self.read(slot)?)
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

    /// Returns the highest allocated data register, `dd` (1 to 65).
    pub fn highest(&self) -> u8 {
        u8::try_from(self.registers.len().saturating_sub(1)).or_invariant(MAX_HIGHEST)
    }

    /// Sets the highest allocated data register to `dd`. Registers above `dd` are
    /// discarded and new ones start at zero. A `dd` of 0 is treated as 1.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InsufficientMemory`] if `dd` is above 65.
    pub fn resize(&mut self, dd: u8) -> Result<(), Error> {
        if dd > MAX_HIGHEST {
            return Err(Error::InsufficientMemory);
        }
        let dd = dd.max(1);
        self.registers
            .resize(usize::from(dd) + 1, Value::Number(Real::ZERO));
        Ok(())
    }

    /// Returns the statistics registers R2 to R7 (n, Σx, Σx², Σy, Σy², Σxy), in that
    /// order.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ImproperRegister`] if R7 is not allocated, and
    /// [`Error::ImproperMatrixOperation`] if one of the registers holds a matrix
    /// descriptor.
    pub fn statistics(&self) -> Result<[Real; STAT_COUNT], Error> {
        match self.registers.get(2..8) {
            Some(&[r2, r3, r4, r5, r6, r7]) => Ok([
                Real::try_from(r2)?,
                Real::try_from(r3)?,
                Real::try_from(r4)?,
                Real::try_from(r5)?,
                Real::try_from(r6)?,
                Real::try_from(r7)?,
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

    /// Returns the index register I as a number, or zero if it holds a matrix descriptor
    /// (see [`Memory::index_value`]).
    pub fn index_register(&self) -> Real {
        self.index.number_or_zero()
    }

    /// Returns the index register I, which holds a number or a matrix descriptor.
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
        let name = |n| StorageRegister::new(n).map(|r| r.to_string());
        assert_eq!(name(0).as_deref(), Some("R0"));
        assert_eq!(name(9).as_deref(), Some("R9"));
        assert_eq!(name(10).as_deref(), Some("R.0"));
        assert_eq!(name(19).as_deref(), Some("R.9"));
        assert_eq!(name(20).as_deref(), Some("R20"));
        assert_eq!(name(65).as_deref(), Some("R65"));
        assert_eq!(name(66), None);
        assert_eq!(StorageRegister::I.to_string(), "I");
        assert_eq!(StorageRegister::I.number(), None);
        assert_eq!(
            StorageRegister::try_from(66).unwrap_err().to_string(),
            "invalid register number 66"
        );
        assert_eq!(Reg::numbered(Digit::D3).to_string(), "R3");
        assert_eq!(Reg::dotted(Digit::D3).to_string(), "R.3");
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
        assert_eq!(Reg::numbered(Digit::D9).index(), 9);
        assert_eq!(Reg::dotted(Digit::D0).index(), 10);
        assert_eq!(Reg::dotted(Digit::D9).index(), 19);
        assert_eq!(Reg::dotted(Digit::D3).to_string(), "R.3");
        assert_eq!(Reg::I.to_string(), "I");
    }

    #[test]
    fn set_get_clear() {
        let mut m = Memory::default();
        let reg = Reg::dotted(Digit::D2);
        let v = Real::from(7_u8);
        m.set(reg, v).unwrap();
        assert_eq!(m.get(reg).unwrap(), v);
        m.set(Reg::I, v).unwrap();
        assert_eq!(m.index_register(), v);
        let mut stats = [Real::ZERO; STAT_COUNT];
        stats[0] = v;
        stats[5] = v;
        m.set_statistics(stats).unwrap();
        assert_eq!(m.get(Reg::numbered(Digit::D2)).unwrap(), v);
        assert_eq!(m.get(Reg::numbered(Digit::D7)).unwrap(), v);
        assert_eq!(m.statistics(), Ok(stats));
        m.clear();
        assert_eq!(m.index_register(), Real::ZERO);
        assert_eq!(m.get(reg).unwrap(), Real::ZERO);
    }

    #[test]
    fn registers_hold_descriptors() {
        use crate::matrix::MatrixName;
        let mut m = Memory::default();
        let reg = Reg::numbered(Digit::D4);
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
        m.set_value(Reg::numbered(Digit::D7), a).unwrap();
        assert_eq!(m.statistics(), Err(Error::ImproperMatrixOperation));
        m.set_value(Reg::I, a).unwrap();
        assert_eq!(m.index_value(), a);
        assert_eq!(m.index_register(), Real::ZERO);
        // A number replaces the descriptor; CLEAR REG sets descriptors to zero.
        m.set(reg, Real::ONE).unwrap();
        assert_eq!(m.get(reg), Ok(Real::ONE));
        m.clear();
        assert_eq!(
            m.get_value(Reg::numbered(Digit::D7)),
            Ok(Value::Number(Real::ZERO))
        );
        assert_eq!(m.index_value(), Value::Number(Real::ZERO));
        // Overwriting the statistics registers replaces descriptors too.
        m.set_value(Reg::numbered(Digit::D3), a).unwrap();
        m.set_statistics([Real::ONE; STAT_COUNT]).unwrap();
        assert_eq!(m.statistics(), Ok([Real::ONE; STAT_COUNT]));
    }

    #[test]
    fn the_pool_counts_every_user() {
        // Only R0 and R1, which the pool does not hold.
        let empty = PoolUsage {
            highest_data_register: 1,
            program_registers: 0,
            complex: false,
            matrix_elements: 0,
            iteration_registers: 0,
        };
        assert_eq!(empty.free(), Some(POOL_REGISTERS));
        // 18 data registers (R2 to R19), 3 program registers, 5 for the complex stack and
        // 10 matrix elements leave 28 of the 64.
        let used = PoolUsage {
            highest_data_register: 19,
            program_registers: 3,
            complex: true,
            matrix_elements: 10,
            iteration_registers: 0,
        };
        assert_eq!(used.free(), Some(28));
        let real = PoolUsage {
            complex: false,
            ..used
        };
        assert_eq!(real.free(), Some(33));
        let solving = PoolUsage {
            iteration_registers: SOLVE_REGISTERS,
            ..used
        };
        assert_eq!(solving.free(), Some(23));
    }

    #[test]
    fn the_pool_can_be_filled_but_not_exceeded() {
        let with = |matrix_elements, iteration_registers| PoolUsage {
            highest_data_register: 1,
            program_registers: 0,
            complex: false,
            matrix_elements,
            iteration_registers,
        };
        for (elements, held) in [(64, 0), (41, 23), (59, 5)] {
            assert_eq!(with(elements, held).free(), Some(0));
            assert_eq!(with(elements, held).check(), Ok(()));
            for over in [with(elements + 1, held), with(elements, held + 1)] {
                assert_eq!(over.free(), None);
                assert_eq!(over.check(), Err(Error::InsufficientMemory));
            }
        }
        // A count that overflows does not fit either.
        assert_eq!(with(usize::MAX, 1).free(), None);
    }

    #[test]
    fn solve_holds_5_registers_and_an_integral_23() {
        assert_eq!(iteration_registers(true, false), SOLVE_REGISTERS);
        assert_eq!(iteration_registers(false, true), INTEGRATE_REGISTERS);
        assert_eq!(iteration_registers(true, true), INTEGRATE_REGISTERS);
        assert_eq!(iteration_registers(false, false), 0);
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
        let mut value = serde_json::to_value(&m).unwrap();
        // Registers 0 to dd for dd from 1 to 65 load, and the counts around them do not.
        for (count, loads) in [(0, false), (1, false), (2, true), (66, true), (67, false)] {
            value["registers"] =
                serde_json::Value::Array(vec![
                    serde_json::to_value(Value::Number(Real::ZERO))
                        .unwrap();
                    count
                ]);
            let loaded = serde_json::from_value::<Memory>(value.clone());
            assert_eq!(loaded.is_ok(), loads, "{count} registers");
            if let Ok(loaded) = loaded {
                assert_eq!(usize::from(loaded.highest()) + 1, count);
            }
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_rejects_invalid_register() {
        assert_eq!(serde_json::from_str::<Reg>("20").unwrap(), Reg::I);
        assert_eq!(
            serde_json::from_str::<Reg>("19").unwrap(),
            Reg::dotted(Digit::D9)
        );
        assert!(serde_json::from_str::<Reg>("21").is_err());
        assert!(serde_json::from_str::<Reg>("255").is_err());
        let json = serde_json::to_string(&Reg::numbered(Digit::D4)).unwrap();
        assert_eq!(
            serde_json::from_str::<Reg>(&json).unwrap(),
            Reg::numbered(Digit::D4)
        );
    }
}
