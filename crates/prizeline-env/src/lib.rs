//! Pure safe-Rust vectorized (`VecEnvPool`) and search (`SearchPool`) runtime
//! over `prizeline-core`.
//!
//! IP-free: no card names, no external card tables, no foreign-language
//! bindings. External vocabulary (`VocabRemap`) and observation layout
//! (`SchemaDescriptor`) are opaque caller-supplied data.
//!
//! # Layout
//!
//! - [`pool`]: `VecEnvPool`, `N` match slots stepped by `W` persistent worker threads with
//!   bit-identical output for any `W`.
//! - [`search`]: `SearchPool`, an opaque node arena for CRN-PIMC and multi-step rollouts whose
//!   `step_many` runs on `T` persistent threads with bit-identical output for any `T`.
//! - [`obs`]: fused, redacted observation packing (token rows, served mask, batch assembly).
//! - [`schema`]: the caller-supplied observation layout (`SchemaDescriptor`).
//! - [`vocab`]: opaque `CardDefId` -> external-id vocabulary and per-definition metadata.
//! - [`adapter`]: action-index resolution between policy columns and native `Action`s.
//! - [`fixtures`]: synthetic 60-card fixtures for tests, benches, and ABI smoke tests.
//!
//! Cards are not defined here. A new card or set goes in `prizeline-cards-standard`
//! (`src/sets/<code>.rs`); this crate consumes any compiled `MatchSpec` unchanged.

#![forbid(unsafe_code)]

pub mod adapter;
pub mod fixtures;
pub mod obs;
pub mod pool;
pub mod schema;
pub mod search;
pub mod vocab;

mod catalog;
pub use catalog::{CardCatalog, CardPool, PreparedCards};
use prizeline_core::{InvariantError, MatchSpec};

pub use adapter::{ActionAdapter, ActionMap, AdapterChoice, AdapterState};
pub use obs::{
    ArrayBuf, Cells, EncodedObs, LiveMaskConfig, MaskKey, ObsMode, ObsPacker, OutBuffers, OutMeta,
    OutView, SelectionFields, SelectionInputs, SlotRecord, live_mask_draws, served_selection_mask,
    served_unknown_pick,
};
pub use pool::{
    FinishedGame, GroupState, InferenceBatch, PolicySpan, PoolConfig, ScheduledBatch, SlotSnapshot, StepInputs,
    TerminalReason, VecEnvPool,
};
pub use schema::{
    AreaCodes, ArrayId, DType, F4Types, F5Tokens, Family, FieldSlotSpec, OverrideExtIds,
    PromptCode, SchemaDescriptor, SelectionContexts, SemanticField, StaticZeroGroup, ZoneCodes,
};
pub use search::{MAX_SEARCH_THREADS, SearchPool, SearchRecord, SearchVersion, crn_subnonce};
pub use vocab::{CardObsMeta, VocabRemap};

/// Persist this alongside the schema and vocabulary in learner checkpoints.
/// Existing constructors keep producing the original trajectory contract.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum SimulationVersion {
    #[default]
    Legacy = 1,
    /// Deferred Trainer discard, printed Abilities, physical critic identities
    /// and decision indices that survive search forks.
    V2 = 2,
}

impl SimulationVersion {
    fn configure(self, spec: MatchSpec) -> MatchSpec {
        match self {
            Self::Legacy => spec,
            Self::V2 => spec.with_deferred_trainer_discard(),
        }
    }
}

/// Runtime error. `code()` gives the stable C-ABI status code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvError {
    InvalidArg(&'static str),
    /// Output family capacities too small; `req_cap` indexed by `Family`.
    BufferTooSmall { req_cap: [u32; 6] },
    /// The addressed lane group (or any group, for whole-pool calls) is in flight.
    Busy,
    /// Out-of-range action index (no state was mutated).
    InvalidAction { slot: usize, action: i32 },
    UnsupportedCard { def_id: u16 },
    Invariant(InvariantError),
    /// Worker failure. Reset every slot of the affected group before reuse.
    Panic,
}

impl EnvError {
    pub const fn code(&self) -> i32 {
        match self {
            EnvError::InvalidArg(_) => -1,
            EnvError::BufferTooSmall { .. } => -2,
            EnvError::Busy => -3,
            EnvError::InvalidAction { .. } => -4,
            EnvError::UnsupportedCard { .. } => -5,
            EnvError::Invariant(_) => -6,
            EnvError::Panic => -7,
        }
    }
}

impl core::fmt::Display for EnvError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for EnvError {}
