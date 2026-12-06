//! Shared harness for `prizeline-env` integration tests (synthetic IP-free cards).
#![allow(dead_code)]

use std::sync::Arc;

use prizeline_core::{
    CardDefId, MAX_CARDS, MatchSpec, MatchState, RngDomain, Seat, StepOutcome, keyed_u64,
};
use prizeline_env::fixtures::{
    base_ext, deck_fire, deck_water, ext_ids_for, match_decks, synthetic_card_pool, synthetic_vocab,
};
use prizeline_env::{
    ActionAdapter, ObsMode, ObsPacker, OutBuffers, PoolConfig, SchemaDescriptor, VecEnvPool,
};

/// Generous family row caps (`F5, F2, F1a, F1b, F4, F3`). F1a holds the five hidden
/// buckets plus every viewer-known top-of-deck card, so it is bounded by deck size.
pub const BIG_CAPS: [u32; 6] = [16, 18, 64, 160, 256, 40];

pub fn mix(a: u64, b: u64) -> u64 {
    keyed_u64(a, b, RngDomain::DrawChoice, 0x7E57)
}

/// Deterministic test policy over the visible columns.
pub fn policy(slot: usize, dec_idx: i32, visible: i32) -> i32 {
    (mix(slot as u64, dec_idx as u64) % visible.max(1) as u64) as i32
}

pub fn slot_decks(slot: usize, game: u64) -> (Vec<u16>, Vec<i32>) {
    let (a, b) = if (slot as u64 + game).is_multiple_of(2) {
        (deck_fire(), deck_water())
    } else {
        (deck_water(), deck_fire())
    };
    let def = match_decks(&a, &b);
    let ext = ext_ids_for(&a)
        .into_iter()
        .chain(ext_ids_for(&b))
        .collect::<Vec<_>>();
    (def, ext)
}

pub fn slot_seed(slot: usize, game: u64) -> u64 {
    mix(0x5EED_0000 + slot as u64, game)
}

pub fn reset_inputs(n: usize) -> (Vec<u16>, Vec<i32>, Vec<u64>) {
    let mut defs = Vec::new();
    let mut exts = Vec::new();
    let mut seeds = Vec::new();
    for s in 0..n {
        let (d, e) = slot_decks(s, 0);
        defs.extend(d);
        exts.extend(e);
        seeds.push(slot_seed(s, 0));
    }
    (defs, exts, seeds)
}

pub fn make_pool(cfg: PoolConfig) -> VecEnvPool {
    let mut pool = VecEnvPool::new(
        synthetic_card_pool(),
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        cfg,
    )
    .expect("pool");
    let (d, e, s) = reset_inputs(cfg.n_slots);
    pool.reset_all(&d, &e, &s).expect("reset_all");
    pool
}

pub fn buffers(n: usize, caps: [u32; 6], with_priv: bool) -> OutBuffers {
    OutBuffers::new(
        SchemaDescriptor::reference_v4().array_widths,
        n,
        caps,
        with_priv,
    )
}

pub fn packer(mode: ObsMode, adapter: ActionAdapter) -> ObsPacker {
    let pool = synthetic_card_pool();
    ObsPacker::new(
        SchemaDescriptor::reference_v4(),
        synthetic_vocab(),
        pool.card_defs.len(),
        mode,
        adapter,
    )
    .expect("packer")
}

/// A single directly-driven match (no pool).
pub struct Game {
    pub spec: Arc<MatchSpec>,
    pub st: MatchState,
    pub ext: [i32; MAX_CARDS],
    pub out: StepOutcome,
    pub ctr: u64,
    pub seed: u64,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let (def, ext_v) = slot_decks(seed as usize, 0);
        let spec = Arc::new(synthetic_card_pool().match_spec(&def).expect("spec"));
        let mut ext = [0i32; MAX_CARDS];
        ext[..120].copy_from_slice(&ext_v);
        let first = if seed.is_multiple_of(2) {
            Seat::P0
        } else {
            Seat::P1
        };
        let mut st = MatchState::new_initial(&spec, seed, 0, first);
        let out = st.advance(&spec);
        let mut g = Self {
            spec,
            st,
            ext,
            out,
            ctr: 0,
            seed,
        };
        g.settle();
        g
    }

    pub fn settle(&mut self) {
        while let StepOutcome::Chance { .. } = self.out {
            self.out = self.st.sample_chance(&self.spec).expect("chance").1;
        }
    }

    pub fn running(&self) -> bool {
        matches!(self.out, StepOutcome::Decision { .. })
    }

    /// Apply one uniformly random legal action; returns false once terminal.
    pub fn random_step(&mut self) -> bool {
        if !self.running() {
            return false;
        }
        let legal = self.st.legal_actions(&self.spec);
        self.ctr += 1;
        let idx = (mix(self.seed, self.ctr) % legal.len() as u64) as usize;
        self.out = self
            .st
            .apply_action(&self.spec, legal.as_slice()[idx])
            .expect("legal action");
        self.settle();
        self.running()
    }
}

pub fn card(def: CardDefId) -> (CardDefId, i32) {
    (def, base_ext(def.0))
}
