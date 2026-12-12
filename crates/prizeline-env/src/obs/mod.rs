//! Fused observation packing: redacted card identities -> family token rows ->
//! optional served live mask -> non-truncating batch assembly into caller views.
//!
//! Every row is derived from `MatchState::visible_card_refs` (redacted), public
//! header accessors, and the chooser's own legal actions, so permuting cards
//! hidden from the chooser cannot change a single output cell. `F1a` carries
//! anonymous hidden-zone counts (`card_id = 0`), plus under the served snapshot
//! belief the viewer's own looked-at cards a top-deck look returns to the deck.

mod buffers;
mod encode;
mod mask;
#[cfg(test)]
mod tests;

use prizeline_core::{MAX_CARDS, MatchSpec, MatchState, Seat};

use crate::EnvError;
use crate::adapter::ActionMap;
use crate::schema::{ArrayId, ResolvedSchema};
use crate::vocab::VocabRemap;

pub use self::buffers::{
    ArrayBuf, OutBuffers, OutMeta, OutView, PRIV_HAND_WIDTH, PRIV_PRIZE_WIDTH, SlotRecord,
    f16_bits_to_f32, f32_to_f16_bits,
};
pub(crate) use self::buffers::{ActiveEntry, ObsSrc, PackedObs, PackedSlab, assemble};
pub use self::encode::LegalOption;
pub(crate) use self::encode::{DecisionView, EncodeScratch, encode_packed, encode_wide, legal_options};
pub use self::mask::{
    LIVE_MASK_PRIMES, LIVE_MASK_SALTS, LiveMaskConfig, MaskKey, ObsMode, SelectionFields,
    SelectionInputs, live_mask_draws, served_selection_mask, served_unknown_pick,
};

/// Fixed `records[N, 14]` column order.
pub mod rec {
    pub const LIVE: usize = 0;
    pub const TERMINAL: usize = 1;
    pub const WINNER: usize = 2;
    pub const SELECT_PLAYER: usize = 3;
    pub const OPTION_COUNT: usize = 4;
    pub const SELECT_MIN: usize = 5;
    pub const SELECT_MAX: usize = 6;
    pub const BATCH_ROW: usize = 7;
    pub const TURN: usize = 8;
    pub const DECISION_INDEX: usize = 9;
    pub const PREFIX_LEN: usize = 10;
    pub const CAN_SUBMIT: usize = 11;
    pub const VISIBLE_COUNT: usize = 12;
    pub const ORDERED: usize = 13;
    pub const WIDTH: usize = 14;
}

/// Typed cell storage for one encoded array (rows x width, row-major).
#[derive(Debug, Clone, PartialEq)]
pub enum Cells {
    Int(Vec<i32>),
    Float(Vec<f32>),
}

/// One decision's encoded family rows in final schema column layout.
#[derive(Debug, Clone, PartialEq)]
pub struct EncodedObs {
    /// Rows per family (`F5, F2, F1a, F1b, F4, F3`).
    pub counts: [u32; 6],
    /// Sequence rows of the native layout this decision was derived from. The
    /// served mask can only shrink it (dropped hidden buckets).
    pub native_seq_rows: u32,
    /// Indexed by `ArrayId`.
    pub cells: Vec<Cells>,
}

impl EncodedObs {
    /// Sequence length contribution: the emitted `F5 + F2 + F1a + F1b + F4`
    /// rows, never below the native layout's. The reference mask runs on a
    /// batch already padded for the native rows and does not shrink it.
    pub fn seq_rows(&self) -> u32 {
        seq_rows(&self.counts, self.native_seq_rows)
    }
}

fn seq_rows(counts: &[u32; 6], native_seq_rows: u32) -> u32 {
    counts[..5].iter().sum::<u32>().max(native_seq_rows)
}

/// Standalone observation packer (the same encoder the pools run on workers).
#[derive(Debug, Clone)]
pub struct ObsPacker {
    schema: ResolvedSchema,
    vocab: VocabRemap,
    mode: ObsMode,
    adapter: crate::adapter::ActionAdapter,
}

impl ObsPacker {
    pub fn new(
        schema: crate::schema::SchemaDescriptor,
        vocab: VocabRemap,
        n_defs: usize,
        mode: ObsMode,
        adapter: crate::adapter::ActionAdapter,
    ) -> Result<Self, EnvError> {
        Self::new_versioned(schema, vocab, n_defs, mode, adapter, crate::SimulationVersion::Legacy)
    }

    pub fn new_versioned(
        schema: crate::schema::SchemaDescriptor,
        vocab: VocabRemap,
        n_defs: usize,
        mode: ObsMode,
        adapter: crate::adapter::ActionAdapter,
        version: crate::SimulationVersion,
    ) -> Result<Self, EnvError> {
        Ok(Self {
            schema: ResolvedSchema::new(schema, version)?,
            vocab: vocab.validated(n_defs)?,
            mode,
            adapter,
        })
    }

    /// Encode the pending decision for `viewer` (normally `st.chooser()`). A
    /// non-chooser viewer gets an empty option map (it has no legal actions).
    #[allow(clippy::too_many_arguments)]
    pub fn encode_as(
        &self,
        st: &MatchState,
        spec: &MatchSpec,
        deck_ext_ids: &[i32; MAX_CARDS],
        viewer: Seat,
        adapter_state: crate::adapter::AdapterState,
        key: MaskKey,
        dec_idx: u32,
    ) -> (EncodedObs, ActionMap) {
        let map = if viewer == st.chooser() {
            self.adapter
                .build_map_for_state(adapter_state, st, spec, &st.legal_actions(spec))
        } else {
            ActionMap::default()
        };
        let obs = encode_wide(
            &self.schema,
            &self.vocab,
            &self.mode,
            &DecisionView {
                st,
                spec,
                ext: deck_ext_ids,
                viewer,
                map: &map,
                key,
                dec_idx: Some(dec_idx),
            },
        );
        (obs, map)
    }

    /// Assemble already-encoded decisions (`(local_slot, seat, obs)`) plus every
    /// slot record into `out` without truncation.
    pub fn assemble(
        &self,
        records: &[SlotRecord],
        active: &[(usize, Seat, &EncodedObs)],
        out: &mut OutView<'_>,
    ) -> Result<OutMeta, EnvError> {
        let entries: Vec<ActiveEntry<'_>> = active
            .iter()
            .map(|&(local, seat, obs)| ActiveEntry {
                local,
                global: local,
                seat,
                obs: ObsSrc::Wide(obs),
                priv_bags: None,
            })
            .collect();
        assemble(&self.schema, records, &entries, out)
    }

    /// Array widths of the resolved schema.
    pub fn widths(&self) -> [u16; ArrayId::COUNT] {
        self.schema.desc.array_widths
    }

    /// Placement `(array, col)` of a semantic field, if mapped.
    pub fn field(&self, f: crate::schema::SemanticField) -> Option<(ArrayId, usize)> {
        self.schema.lookup[f as usize].map(|(a, c, _, _)| (a, c as usize))
    }
}
