//! The resource boundary of a verification worker.

pub const CPU_NANOS: i64 = 2_000_000_000;
pub const MEMORY_BYTES: i64 = 4_294_967_296;
pub const PROCESS_LIMIT: i64 = 256;
const CPU_COUNT: i64 = 2;
const FIRST_RESERVED_EXIT: i32 = 124;

/// One verifier of the obligation portfolio.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verifier {
    Kani,
    Verus,
    Quint,
    Miri,
    Fuzz,
    Mutants,
}

impl Verifier {
    pub const ALL: [Self; 6] = [
        Self::Kani,
        Self::Verus,
        Self::Quint,
        Self::Miri,
        Self::Fuzz,
        Self::Mutants,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Kani => "kani",
            Self::Verus => "verus",
            Self::Quint => "quint",
            Self::Miri => "miri",
            Self::Fuzz => "fuzz",
            Self::Mutants => "mutants",
        }
    }

    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.name() == word)
    }
}

/// Whether an observed worker termination supplies a complete result.
#[must_use]
pub const fn completed(exit_code: i32, interrupted: bool) -> bool {
    !interrupted && exit_code >= 0 && exit_code < FIRST_RESERVED_EXIT
}

/// The hard limits Docker reports for a container.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Limits {
    pub cpu_nanos: i64,
    pub cpu_quota: i64,
    pub cpu_period: i64,
    pub memory: i64,
    pub memory_swap: i64,
    pub processes: i64,
}

impl Limits {
    pub const STANDARD: Self = Self {
        cpu_nanos: CPU_NANOS,
        cpu_quota: 0,
        cpu_period: 0,
        memory: MEMORY_BYTES,
        memory_swap: MEMORY_BYTES,
        processes: PROCESS_LIMIT,
    };

    /// Whether every resource has a hard ceiling within the campaign budget.
    #[must_use]
    pub const fn bounded(self) -> bool {
        let cpu = if self.cpu_nanos > 0 {
            self.cpu_nanos <= CPU_NANOS && self.cpu_quota == 0 && self.cpu_period == 0
        } else if self.cpu_nanos == 0 && self.cpu_quota > 0 && self.cpu_period > 0 {
            match self.cpu_period.checked_mul(CPU_COUNT) {
                Some(ceiling) => self.cpu_quota <= ceiling,
                None => false,
            }
        } else {
            false
        };
        cpu && self.memory > 0
            && self.memory <= MEMORY_BYTES
            && self.memory_swap == self.memory
            && self.processes > 0
            && self.processes <= PROCESS_LIMIT
    }
}
