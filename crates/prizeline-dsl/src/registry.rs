//! Verified program registry and opcode-saturation telemetry.
//!
//! `ProgramRegistry` enforces `verify_program` (and optionally `verify_ruling_ref`)
//! at admission time, allocates dense `ProgramId` handles, and tracks marginal
//! new opcodes introduced per 10 admitted cards (`OpSaturationReport`).

use std::fmt;

use prizeline_core::{CompiledProgram, ProgramId};

use crate::RulingRef;
use crate::verify::{VerifyError, verify_program, verify_ruling_ref};

/// Per-10-card slice of marginal opcode introduction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpSaturationBucket {
    /// 1-based inclusive start card index in admission order (1, 11, 21, ...).
    pub card_start: usize,
    /// 1-based inclusive end card index in admission order (e.g., 10, 20, 25).
    pub card_end: usize,
    /// Count of distinct opcodes appearing for the first time in this 10-card window.
    pub new_ops: u32,
    /// Cumulative count of distinct opcodes across cards `1..=card_end`.
    pub cumulative_ops: u32,
}

/// Summary of opcode reuse and saturation across an admitted card pool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpSaturationReport {
    pub total_cards: usize,
    pub total_programs: usize,
    pub total_distinct_ops: u32,
    pub op_mask: u128,
    pub marginal_new_ops_per_10_cards: Vec<OpSaturationBucket>,
}

impl OpSaturationReport {
    /// Convenience vector of newly introduced opcodes for each sequential 10-card bucket.
    pub fn marginal_counts(&self) -> Vec<u32> {
        self.marginal_new_ops_per_10_cards
            .iter()
            .map(|b| b.new_ops)
            .collect()
    }

    /// Newly introduced opcodes in the final bucket (0 if no cards registered).
    pub fn last_bucket_new_ops(&self) -> u32 {
        self.marginal_new_ops_per_10_cards
            .last()
            .map_or(0, |b| b.new_ops)
    }
}

impl fmt::Display for OpSaturationReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cards={} programs={} distinct_ops={} marginal_per_10={:?}",
            self.total_cards,
            self.total_programs,
            self.total_distinct_ops,
            self.marginal_counts()
        )
    }
}

/// Verified accumulator for `MatchSpec::programs` with dense `ProgramId` assignment
/// and card-level opcode saturation tracking.
#[derive(Debug, Default, Clone)]
pub struct ProgramRegistry {
    programs: Vec<CompiledProgram>,
    card_op_masks: Vec<u128>,
}

impl ProgramRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Verify and register a single card's compiled program, returning its dense `ProgramId`.
    pub fn register(&mut self, prog: CompiledProgram) -> Result<ProgramId, VerifyError> {
        verify_program(&prog)?;
        if self.programs.len() >= u16::MAX as usize {
            return Err(VerifyError::ProgramTooLarge {
                len: self.programs.len() + 1,
            });
        }
        let id = ProgramId(self.programs.len() as u16);
        let mask = prog.op_mask;
        self.programs.push(prog);
        self.card_op_masks.push(mask);
        Ok(id)
    }

    /// Verify both `ruling` and `prog`, then register the program as one card entry.
    pub fn register_with_ruling(
        &mut self,
        prog: CompiledProgram,
        ruling: &RulingRef,
    ) -> Result<ProgramId, VerifyError> {
        verify_ruling_ref(ruling)?;
        self.register(prog)
    }

    /// Atomically verify and register all programs belonging to a single card
    /// (e.g., an Ability plus 1-2 Attacks), counting them as one card for saturation metrics.
    pub fn register_card_programs(
        &mut self,
        progs: Vec<CompiledProgram>,
        ruling: Option<&RulingRef>,
    ) -> Result<Vec<ProgramId>, VerifyError> {
        if let Some(r) = ruling {
            verify_ruling_ref(r)?;
        }
        if self.programs.len() + progs.len() > u16::MAX as usize {
            return Err(VerifyError::ProgramTooLarge {
                len: self.programs.len() + progs.len(),
            });
        }
        let mut union_mask = 0u128;
        for prog in &progs {
            verify_program(prog)?;
            union_mask |= prog.op_mask;
        }

        let mut ids = Vec::with_capacity(progs.len());
        for prog in progs {
            let id = ProgramId(self.programs.len() as u16);
            self.programs.push(prog);
            ids.push(id);
        }
        self.card_op_masks.push(union_mask);
        Ok(ids)
    }

    /// Register a vanilla/passive card with zero bytecode programs so card counts
    /// stay accurate in `OpSaturationReport`.
    pub fn register_empty_card(&mut self, ruling: Option<&RulingRef>) -> Result<(), VerifyError> {
        if let Some(r) = ruling {
            verify_ruling_ref(r)?;
        }
        self.card_op_masks.push(0);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.programs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.programs.is_empty()
    }

    pub fn card_count(&self) -> usize {
        self.card_op_masks.len()
    }

    pub fn get(&self, id: ProgramId) -> Option<&CompiledProgram> {
        self.programs.get(id.0 as usize)
    }

    pub fn programs(&self) -> &[CompiledProgram] {
        &self.programs
    }

    /// Consume the registry and return the verified `Vec<CompiledProgram>` for `MatchSpec::with_programs`.
    pub fn into_programs(self) -> Vec<CompiledProgram> {
        self.programs
    }

    /// Compute total distinct opcodes and marginal new opcodes introduced per 10 admitted cards.
    pub fn op_saturation_report(&self) -> OpSaturationReport {
        const BUCKET_SIZE: usize = 10;

        let mut seen_mask = 0u128;
        let mut buckets = Vec::new();

        for (bucket_idx, chunk) in self.card_op_masks.chunks(BUCKET_SIZE).enumerate() {
            let mut bucket_mask = 0u128;
            for &mask in chunk {
                bucket_mask |= mask;
            }
            let newly_added = bucket_mask & !seen_mask;
            seen_mask |= bucket_mask;

            let card_start = bucket_idx * BUCKET_SIZE + 1;
            let card_end = card_start + chunk.len() - 1;
            buckets.push(OpSaturationBucket {
                card_start,
                card_end,
                new_ops: newly_added.count_ones(),
                cumulative_ops: seen_mask.count_ones(),
            });
        }

        OpSaturationReport {
            total_cards: self.card_op_masks.len(),
            total_programs: self.programs.len(),
            total_distinct_ops: seen_mask.count_ones(),
            op_mask: seen_mask,
            marginal_new_ops_per_10_cards: buckets,
        }
    }
}
