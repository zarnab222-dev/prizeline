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

use prizeline_core::{CardDef, CardDefId, CompiledProgram, FormatConfig, InvariantError, MatchSpec};

pub use adapter::{ActionAdapter, ActionMap, AdapterChoice, AdapterState};
pub use obs::{
    ArrayBuf, Cells, EncodedObs, LiveMaskConfig, MaskKey, ObsMode, ObsPacker, OutBuffers, OutMeta,
    OutView, SelectionFields, SelectionInputs, SlotRecord, live_mask_draws, served_selection_mask,
    served_unknown_pick,
};
pub use pool::{FinishedGame, GroupState, PoolConfig, SlotSnapshot, StepInputs, VecEnvPool};
pub use schema::{
    AreaCodes, ArrayId, DType, F4Types, F5Tokens, Family, FieldSlotSpec, OverrideExtIds,
    PromptCode, SchemaDescriptor, SelectionContexts, SemanticField, StaticZeroGroup, ZoneCodes,
};
pub use search::{MAX_SEARCH_THREADS, SearchPool, SearchRecord, crn_subnonce};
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

/// Admitted card definitions + programs + format shared by every match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPool {
    pub predicates: prizeline_core::predicates::Predicates,
    pub format: FormatConfig,
    pub card_defs: Vec<CardDef>,
    pub programs: Vec<CompiledProgram>,
    /// Optional display labels for the dense definition order. This is consumed
    /// only by presentation exports; it is deliberately not part of game state.
    pub display_names: Vec<String>,
}

impl CardPool {
    /// Physical cards per match (`2 * deck_size_per_seat`).
    pub fn match_cards(&self) -> usize {
        2 * self.format.deck_size_per_seat as usize
    }

    pub fn display_name(&self, def: prizeline_core::CardDefId) -> &str {
        self.display_names
            .get(usize::from(def.0))
            .map(String::as_str)
            .unwrap_or("Card")
    }

    /// Build a `MatchSpec` from `[seat0 deck, seat1 deck]` definition ids.
    pub fn match_spec(&self, decks_def: &[u16]) -> Result<MatchSpec, EnvError> {
        let per_seat = self.format.deck_size_per_seat as usize;
        if decks_def.len() != 2 * per_seat {
            return Err(EnvError::InvalidArg("deck must hold 2 * deck_size_per_seat ids"));
        }
        if let Some(&bad) = decks_def
            .iter()
            .find(|&&d| d as usize >= self.card_defs.len())
        {
            return Err(EnvError::UnsupportedCard { def_id: bad });
        }
        let ids: Vec<CardDefId> = decks_def.iter().map(|&d| CardDefId(d)).collect();
        MatchSpec::with_predicates(
            self.format,
            self.card_defs.clone(),
            self.programs.clone(),
            self.predicates.clone(),
            &ids[..per_seat],
            &ids[per_seat..],
        )
        .map_err(EnvError::InvalidArg)
    }
}
