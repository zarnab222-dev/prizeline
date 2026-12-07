//! `VecEnvPool`: `N` match slots owned by `W` persistent worker threads, split
//! into 1 (sync, `group_id = -1`) or 2 (async double-buffered, `group_id = 0 | 1`)
//! disjoint lane groups.
//!
//! Slot `s` is owned by worker `s % W` for the pool's lifetime; every slot evolves
//! only from its own state and inputs, so outputs are bit-identical for any `W`.
//! Each group runs an `Idle <-> SteppingInFlight` state machine: submit copies all
//! inputs into pool-owned memory before returning, `wait_group` commits finished
//! games and returns the group to `Idle` even when the caller's view is too small,
//! and `Drop` drains every queued job before joining the workers.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use prizeline_core::{
    CardDefId, MAX_CARDS, MatchOutcome, MatchSpec, MatchState, RngDomain, Seat, StepOutcome,
    VisibleCardRef, keyed_u64,
};

use crate::adapter::{ActionAdapter, ActionMap, AdapterState};
use crate::obs::{
    ActiveEntry, DecisionView, EncodedObs, MaskKey, ObsMode, OutView, PRIV_HAND_WIDTH,
    PRIV_PRIZE_WIDTH, SlotRecord, assemble, encode_decision,
};
use crate::schema::{ResolvedSchema, SchemaDescriptor};
use crate::vocab::VocabRemap;
use crate::{CardPool, EnvError};

/// Pool construction parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoolConfig {
    pub n_slots: usize,
    pub n_workers: usize,
    /// `1` (sync, `group_id = -1`) or `2` (async, `group_id = 0 | 1`).
    pub n_groups: u8,
    pub adapter: ActionAdapter,
    pub obs_mode: ObsMode,
    /// Pack sorted CTDE `priv_bags` during encode.
    pub ctde_priv: bool,
    /// Censor (winner `-1`) once a slot reaches this many decisions (`0` = never).
    pub decision_limit: u32,
    /// Censor once the turn counter exceeds this (`0` = never).
    pub max_turns: u16,
}

impl PoolConfig {
    pub fn new(n_slots: usize, n_workers: usize) -> Self {
        Self {
            n_slots,
            n_workers,
            n_groups: 1,
            adapter: ActionAdapter::DittoCompat,
            obs_mode: ObsMode::NativePlayerView,
            ctde_priv: false,
            decision_limit: 2000,
            max_turns: 200,
        }
    }
}

/// A game that ended during a step (terminal or censored).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FinishedGame {
    pub slot: u32,
    /// `0` / `1`, or `-1` for draws and censored games.
    pub winner: i32,
    pub censored: bool,
    pub decisions: u32,
    pub seed: u64,
}

/// Lane-group state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupState {
    Idle,
    SteppingInFlight,
}

/// Borrowed step inputs; copied into pool-owned memory before submit returns.
#[derive(Debug, Clone, Copy)]
pub struct StepInputs<'a> {
    /// One entry per group slot (`-1` = no-op).
    pub actions: &'a [i32],
    /// Global slot ids to refill; each must have been terminal in the preceding encode.
    pub refill_slots: &'a [u32],
    /// `refill_slots.len() * match_cards` definition ids.
    pub refill_decks_def: &'a [u16],
    /// `refill_slots.len() * match_cards` external printing ids.
    pub refill_decks_ext: &'a [i32],
    pub refill_seeds: &'a [u64],
}

impl<'a> StepInputs<'a> {
    pub fn actions_only(actions: &'a [i32]) -> Self {
        Self {
            actions,
            refill_slots: &[],
            refill_decks_def: &[],
            refill_decks_ext: &[],
            refill_seeds: &[],
        }
    }
}

/// Full copy of one slot (for search forks and inspection).
#[derive(Debug, Clone)]
pub struct SlotSnapshot {
    pub state: MatchState,
    pub spec: Arc<MatchSpec>,
    pub deck_ext_ids: Box<[i32; MAX_CARDS]>,
    pub adapter_state: AdapterState,
    pub seed: u64,
    pub decisions: u32,
}

struct Shared {
    cards: CardPool,
    schema: ResolvedSchema,
    vocab: VocabRemap,
    cfg: PoolConfig,
}

struct MatchSlot {
    st: MatchState,
    spec: Arc<MatchSpec>,
    ext: Box<[i32; MAX_CARDS]>,
    adapter_state: AdapterState,
    map: Option<ActionMap>,
    seed: u64,
    decisions: u32,
    finished: Option<(i32, bool)>,
}

#[derive(Clone)]
struct Refill {
    slot: usize,
    spec: Arc<MatchSpec>,
    ext: Box<[i32; MAX_CARDS]>,
    seed: u64,
}

struct OwnedStep {
    lo: usize,
    actions: Vec<i32>,
    refills: Vec<Refill>,
}

struct SlotReport {
    slot: usize,
    record: SlotRecord,
    seat: Seat,
    obs: Option<EncodedObs>,
    priv_bags: Option<Box<([i32; PRIV_HAND_WIDTH], [i32; PRIV_PRIZE_WIDTH])>>,
    finished_now: Option<FinishedGame>,
}

type RunReply = Result<Vec<SlotReport>, EnvError>;

enum Job {
    Reset {
        items: Vec<Refill>,
        reply: Sender<Result<(), EnvError>>,
    },
    Run {
        lo: usize,
        hi: usize,
        step: Option<Arc<OwnedStep>>,
        encode: bool,
        reply: Sender<RunReply>,
    },
    Snapshot {
        slot: usize,
        reply: Sender<Option<SlotSnapshot>>,
    },
    Shutdown,
}

struct GroupCtl {
    lo: usize,
    hi: usize,
    state: GroupState,
    rx: Option<Receiver<RunReply>>,
    encode: bool,
}

#[derive(Debug, Clone, Copy)]
struct SlotCache {
    /// `visibleCount` of the last encode, `-1` when stale or never encoded.
    visible: i32,
    /// Terminal as of the last encode (refill eligibility).
    terminal_seen: bool,
}

/// Worker-owned vectorized match pool.
pub struct VecEnvPool {
    shared: Arc<Shared>,
    workers: Vec<(Sender<Job>, Option<JoinHandle<()>>)>,
    groups: Vec<GroupCtl>,
    cache: Vec<SlotCache>,
}

/// Seat moving first, derived purely from the slot seed.
fn first_seat_of(seed: u64) -> Seat {
    Seat::from_u8((keyed_u64(seed, 0, RngDomain::OpeningSeat, 0) & 1) as u8)
}

/// Resolve chance nodes with the episode RNG until a decision or terminal.
fn settle(st: &mut MatchState, spec: &MatchSpec, mut out: StepOutcome) -> StepOutcome {
    while let StepOutcome::Chance { .. } = out {
        out = st
            .sample_chance(spec)
            .expect("chance resolution exhausted a kernel resource")
            .1;
    }
    out
}

fn winner_code(outcome: MatchOutcome) -> i32 {
    match outcome {
        MatchOutcome::Winner(seat) => seat as i32,
        MatchOutcome::Draw | MatchOutcome::SuddenDeathTiebreak => -1,
    }
}

fn new_slot(r: Refill) -> MatchSlot {
    let mut st = MatchState::new_initial(&r.spec, r.seed, 0, first_seat_of(r.seed));
    let out = st.advance(&r.spec);
    let out = settle(&mut st, &r.spec, out);
    let finished = match out {
        StepOutcome::Terminal { outcome } => Some((winner_code(outcome), false)),
        _ => None,
    };
    MatchSlot {
        st,
        spec: r.spec,
        ext: r.ext,
        adapter_state: AdapterState::Idle,
        map: None,
        seed: r.seed,
        decisions: 0,
        finished,
    }
}

fn empty_record() -> SlotRecord {
    SlotRecord {
        winner: -1,
        select_player: -1,
        ..SlotRecord::default()
    }
}

fn encode_slot(shared: &Shared, slot: usize, ms: Option<&mut MatchSlot>) -> SlotReport {
    let mut report = SlotReport {
        slot,
        record: empty_record(),
        seat: Seat::P0,
        obs: None,
        priv_bags: None,
        finished_now: None,
    };
    let Some(ms) = ms else { return report };
    report.record.turn = i32::from(ms.st.turn());
    report.record.decision_index = ms.decisions as i32;
    if let Some((winner, _)) = ms.finished {
        report.record.terminal = 1;
        report.record.winner = winner;
        return report;
    }
    let viewer = ms.st.chooser();
    let legal = ms.st.legal_actions(&ms.spec);
    let map = shared
        .cfg
        .adapter
        .build_map_for_state(ms.adapter_state, &ms.st, &ms.spec, &legal);
    let obs = encode_decision(
        &shared.schema,
        &shared.vocab,
        &shared.cfg.obs_mode,
        &DecisionView {
            st: &ms.st,
            spec: &ms.spec,
            ext: &ms.ext,
            viewer,
            map: &map,
            key: MaskKey {
                seed: ms.seed,
                seat: viewer as u32,
                dec_idx: u64::from(ms.decisions),
            },
            dec_idx: ms.decisions,
        },
    );
    if shared.cfg.ctde_priv {
        report.priv_bags = Some(Box::new(priv_bags(&shared.vocab, ms, viewer)));
    }
    report.record.live = 1;
    report.record.select_player = viewer as i32;
    report.record.option_count = map.option_count() as i32;
    report.record.select_min = i32::from(!map.can_submit());
    report.record.select_max = 1;
    report.record.can_submit = i32::from(map.can_submit());
    report.record.visible_count = map.visible_count() as i32;
    report.seat = viewer;
    report.obs = Some(obs);
    ms.map = Some(map);
    report
}

/// Pre-action sorted CTDE bags of printing-specific external ids (the
/// definition's fallback id only when a physical copy has none).
fn priv_bags(
    vocab: &VocabRemap,
    ms: &MatchSlot,
    viewer: Seat,
) -> ([i32; PRIV_HAND_WIDTH], [i32; PRIV_PRIZE_WIDTH]) {
    let blank = VisibleCardRef {
        def_id: CardDefId(0),
        ext_id: 0,
    };
    let mut hand = [blank; PRIV_HAND_WIDTH];
    let mut prizes = [blank; PRIV_PRIZE_WIDTH];
    let (nh, np) = ms
        .st
        .ctde_privileged_bags_with_ext(&ms.spec, viewer, &ms.ext, &mut hand, &mut prizes);
    let ext = |r: &VisibleCardRef| if r.ext_id != 0 { r.ext_id } else { vocab.ext_of_def(r.def_id) };
    let mut out_h = [0i32; PRIV_HAND_WIDTH];
    let mut out_p = [0i32; PRIV_PRIZE_WIDTH];
    for (o, r) in out_h.iter_mut().zip(&hand[..nh]) {
        *o = ext(r);
    }
    for (o, r) in out_p.iter_mut().zip(&prizes[..np]) {
        *o = ext(r);
    }
    out_h[..nh].sort_unstable();
    out_p[..np].sort_unstable();
    (out_h, out_p)
}

fn step_slot(shared: &Shared, slot: usize, cell: &mut Option<MatchSlot>, step: &OwnedStep) -> Option<FinishedGame> {
    if let Some(r) = step.refills.iter().find(|r| r.slot == slot) {
        *cell = Some(new_slot(r.clone()));
        return None;
    }
    let ms = cell.as_mut()?;
    let action = step.actions[slot - step.lo];
    let map = ms.map.take();
    if action < 0 {
        return None;
    }
    let choice = map
        .and_then(|m| m.resolve(action))
        .expect("action validated against the cached map at submit");
    if let Some(out) = shared
        .cfg
        .adapter
        .apply(&mut ms.adapter_state, &mut ms.st, &ms.spec, choice)
    {
        settle(&mut ms.st, &ms.spec, out);
    }
    ms.decisions += 1;
    let cfg = &shared.cfg;
    let finished = if let Some(outcome) = ms.st.outcome() {
        Some((winner_code(outcome), false))
    } else if (cfg.decision_limit > 0 && ms.decisions >= cfg.decision_limit)
        || (cfg.max_turns > 0 && ms.st.turn() > cfg.max_turns)
    {
        Some((-1, true))
    } else {
        None
    };
    let (winner, censored) = finished?;
    ms.finished = Some((winner, censored));
    Some(FinishedGame {
        slot: slot as u32,
        winner,
        censored,
        decisions: ms.decisions,
        seed: ms.seed,
    })
}

fn run_shard(
    shared: &Shared,
    w: usize,
    n_workers: usize,
    slots: &mut [Option<MatchSlot>],
    (lo, hi): (usize, usize),
    step: Option<&OwnedStep>,
    encode: bool,
) -> Vec<SlotReport> {
    let first = lo + (w + n_workers - lo % n_workers) % n_workers;
    let mut out = Vec::new();
    for slot in (first..hi).step_by(n_workers) {
        let cell = &mut slots[slot / n_workers];
        let finished_now = step.and_then(|s| step_slot(shared, slot, cell, s));
        let mut report = if encode {
            encode_slot(shared, slot, cell.as_mut())
        } else {
            let mut r = encode_slot_record_only(cell.as_ref());
            r.slot = slot;
            r
        };
        report.finished_now = finished_now;
        out.push(report);
    }
    out
}

fn encode_slot_record_only(cell: Option<&MatchSlot>) -> SlotReport {
    let mut record = empty_record();
    if let Some(ms) = cell {
        record.turn = i32::from(ms.st.turn());
        record.decision_index = ms.decisions as i32;
        match ms.finished {
            Some((winner, _)) => {
                record.terminal = 1;
                record.winner = winner;
            }
            None => {
                record.live = 1;
                record.select_player = ms.st.chooser() as i32;
            }
        }
    }
    SlotReport {
        slot: 0,
        record,
        seat: Seat::P0,
        obs: None,
        priv_bags: None,
        finished_now: None,
    }
}

fn worker_main(shared: Arc<Shared>, w: usize, n_workers: usize, rx: Receiver<Job>) {
    let n_slots = shared.cfg.n_slots;
    // Index `s / n_workers` for owned slot `s` (`s % n_workers == w`).
    let mut slots: Vec<Option<MatchSlot>> =
        (0..n_slots.div_ceil(n_workers)).map(|_| None).collect();
    while let Ok(job) = rx.recv() {
        match job {
            Job::Shutdown => break,
            Job::Reset { items, reply } => {
                let r = catch_unwind(AssertUnwindSafe(|| {
                    for it in items {
                        let idx = it.slot / n_workers;
                        slots[idx] = Some(new_slot(it));
                    }
                }));
                let _ = reply.send(r.map_err(|_| EnvError::Panic));
            }
            Job::Run {
                lo,
                hi,
                step,
                encode,
                reply,
            } => {
                let r = catch_unwind(AssertUnwindSafe(|| {
                    run_shard(&shared, w, n_workers, &mut slots, (lo, hi), step.as_deref(), encode)
                }));
                let _ = reply.send(r.map_err(|_| EnvError::Panic));
            }
            Job::Snapshot { slot, reply } => {
                let snap = slots[slot / n_workers].as_ref().map(|ms| SlotSnapshot {
                    state: ms.st.snapshot(),
                    spec: Arc::clone(&ms.spec),
                    deck_ext_ids: ms.ext.clone(),
                    adapter_state: ms.adapter_state,
                    seed: ms.seed,
                    decisions: ms.decisions,
                });
                let _ = reply.send(snap);
            }
        }
    }
}

impl VecEnvPool {
    pub fn new(
        cards: CardPool,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        cfg: PoolConfig,
    ) -> Result<Self, EnvError> {
        if cfg.n_slots == 0 || cfg.n_workers == 0 {
            return Err(EnvError::InvalidArg("n_slots and n_workers must be >= 1"));
        }
        if !matches!(cfg.n_groups, 1 | 2) || (cfg.n_groups == 2 && cfg.n_slots < 2) {
            return Err(EnvError::InvalidArg("n_groups must be 1, or 2 with n_slots >= 2"));
        }
        let vocab = vocab.validated(cards.card_defs.len())?;
        let schema = ResolvedSchema::new(schema)?;
        let shared = Arc::new(Shared {
            cards,
            schema,
            vocab,
            cfg,
        });
        let mut workers = Vec::with_capacity(cfg.n_workers);
        for w in 0..cfg.n_workers {
            let (tx, rx) = channel();
            let sh = Arc::clone(&shared);
            let handle = std::thread::Builder::new()
                .name(format!("prizeline-env-{w}"))
                .spawn(move || worker_main(sh, w, cfg.n_workers, rx))
                .map_err(|_| EnvError::InvalidArg("failed to spawn worker thread"))?;
            workers.push((tx, Some(handle)));
        }
        let n = cfg.n_slots;
        let ranges: Vec<(usize, usize)> = if cfg.n_groups == 1 {
            vec![(0, n)]
        } else {
            vec![(0, n / 2), (n / 2, n)]
        };
        let groups = ranges
            .into_iter()
            .map(|(lo, hi)| GroupCtl {
                lo,
                hi,
                state: GroupState::Idle,
                rx: None,
                encode: false,
            })
            .collect();
        Ok(Self {
            shared,
            workers,
            groups,
            cache: vec![
                SlotCache {
                    visible: -1,
                    terminal_seen: false,
                };
                n
            ],
        })
    }

    pub fn config(&self) -> &PoolConfig {
        &self.shared.cfg
    }

    pub fn schema(&self) -> &SchemaDescriptor {
        &self.shared.schema.desc
    }

    pub fn n_slots(&self) -> usize {
        self.shared.cfg.n_slots
    }

    /// Slot range `[lo, hi)` of `group_id`.
    pub fn group_range(&self, group_id: i32) -> Result<(usize, usize), EnvError> {
        let g = &self.groups[self.group_index(group_id)?];
        Ok((g.lo, g.hi))
    }

    pub fn group_state(&self, group_id: i32) -> Result<GroupState, EnvError> {
        Ok(self.groups[self.group_index(group_id)?].state)
    }

    fn group_index(&self, group_id: i32) -> Result<usize, EnvError> {
        match (self.groups.len(), group_id) {
            (1, -1) => Ok(0),
            (2, 0) => Ok(0),
            (2, 1) => Ok(1),
            _ => Err(EnvError::InvalidArg("group_id incompatible with pool group mode")),
        }
    }

    fn group_of_slot(&self, slot: usize) -> usize {
        self.groups
            .iter()
            .position(|g| (g.lo..g.hi).contains(&slot))
            .expect("slot in range")
    }

    fn worker_of(&self, slot: usize) -> usize {
        slot % self.workers.len()
    }

    fn build_refill(
        &self,
        slot: usize,
        deck_def: &[u16],
        deck_ext: &[i32],
        seed: u64,
    ) -> Result<Refill, EnvError> {
        let m = self.shared.cards.match_cards();
        if deck_def.len() != m || deck_ext.len() != m {
            return Err(EnvError::InvalidArg("deck arrays must hold match_cards entries"));
        }
        let spec = self.shared.cards.match_spec(deck_def)?;
        let mut ext = Box::new([0i32; MAX_CARDS]);
        ext[..m].copy_from_slice(deck_ext);
        Ok(Refill {
            slot,
            spec: Arc::new(spec),
            ext,
            seed,
        })
    }

    fn dispatch_resets(&mut self, items: Vec<Refill>) -> Result<(), EnvError> {
        let w = self.workers.len();
        let mut per: Vec<Vec<Refill>> = (0..w).map(|_| Vec::new()).collect();
        for it in items {
            self.cache[it.slot] = SlotCache {
                visible: -1,
                terminal_seen: false,
            };
            per[self.worker_of(it.slot)].push(it);
        }
        let (tx, rx) = channel();
        let mut sent = 0;
        for (i, batch) in per.into_iter().enumerate() {
            if batch.is_empty() {
                continue;
            }
            self.workers[i]
                .0
                .send(Job::Reset {
                    items: batch,
                    reply: tx.clone(),
                })
                .map_err(|_| EnvError::Panic)?;
            sent += 1;
        }
        drop(tx);
        let mut result = Ok(());
        for _ in 0..sent {
            match rx.recv() {
                Ok(Ok(())) => {}
                Ok(Err(e)) => result = Err(e),
                Err(_) => result = Err(EnvError::Panic),
            }
        }
        result
    }

    /// Reset every slot (`decks_*`: `n_slots * match_cards`, `seeds`: `n_slots`).
    /// Requires every group `Idle`.
    pub fn reset_all(
        &mut self,
        decks_def: &[u16],
        decks_ext: &[i32],
        seeds: &[u64],
    ) -> Result<(), EnvError> {
        if self.groups.iter().any(|g| g.state != GroupState::Idle) {
            return Err(EnvError::Busy);
        }
        let n = self.n_slots();
        let m = self.shared.cards.match_cards();
        if decks_def.len() != n * m || decks_ext.len() != n * m || seeds.len() != n {
            return Err(EnvError::InvalidArg("reset_all input lengths"));
        }
        let items = (0..n)
            .map(|s| {
                self.build_refill(
                    s,
                    &decks_def[s * m..(s + 1) * m],
                    &decks_ext[s * m..(s + 1) * m],
                    seeds[s],
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.dispatch_resets(items)
    }

    /// Unconditionally reset one slot (live, terminal, censored, or empty) while
    /// its group is `Idle`.
    pub fn reset_slot(
        &mut self,
        slot: usize,
        deck_def: &[u16],
        deck_ext: &[i32],
        seed: u64,
    ) -> Result<(), EnvError> {
        if slot >= self.n_slots() {
            return Err(EnvError::InvalidArg("slot out of range"));
        }
        if self.groups[self.group_of_slot(slot)].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        let item = self.build_refill(slot, deck_def, deck_ext, seed)?;
        self.dispatch_resets(vec![item])
    }

    fn dispatch_run(&mut self, gi: usize, step: Option<Arc<OwnedStep>>, encode: bool) {
        let (lo, hi) = (self.groups[gi].lo, self.groups[gi].hi);
        let (tx, rx) = channel();
        for (wtx, _) in &self.workers {
            // A dead worker drops `reply`; `collect` then reports `Panic`.
            let _ = wtx.send(Job::Run {
                lo,
                hi,
                step: step.clone(),
                encode,
                reply: tx.clone(),
            });
        }
        let g = &mut self.groups[gi];
        g.rx = Some(rx);
        g.encode = encode;
        g.state = GroupState::SteppingInFlight;
    }

    fn collect(&mut self, gi: usize) -> Result<Vec<SlotReport>, EnvError> {
        let rx = self.groups[gi].rx.take().expect("in-flight group has a receiver");
        let mut reports = Vec::with_capacity(self.groups[gi].hi - self.groups[gi].lo);
        let mut result = Ok(());
        for _ in 0..self.workers.len() {
            match rx.recv() {
                Ok(Ok(r)) => reports.extend(r),
                Ok(Err(e)) => result = Err(e),
                Err(_) => {
                    result = Err(EnvError::Panic);
                    break;
                }
            }
        }
        self.groups[gi].state = GroupState::Idle;
        result?;
        reports.sort_unstable_by_key(|r| r.slot);
        let encoded = self.groups[gi].encode;
        for r in &reports {
            let c = &mut self.cache[r.slot];
            if encoded {
                c.visible = r.record.visible_count;
                c.terminal_seen = r.record.terminal == 1;
            }
        }
        Ok(reports)
    }

    fn validate_and_copy(
        &self,
        gi: usize,
        inputs: &StepInputs<'_>,
        finished_cap: usize,
    ) -> Result<OwnedStep, EnvError> {
        let g = &self.groups[gi];
        let n_group = g.hi - g.lo;
        if finished_cap < n_group {
            return Err(EnvError::InvalidArg("finished_cap < n_group_slots"));
        }
        if inputs.actions.len() != n_group {
            return Err(EnvError::InvalidArg("actions length must equal n_group_slots"));
        }
        let n_refill = inputs.refill_slots.len();
        let m = self.shared.cards.match_cards();
        if inputs.refill_seeds.len() != n_refill
            || inputs.refill_decks_def.len() != n_refill * m
            || inputs.refill_decks_ext.len() != n_refill * m
        {
            return Err(EnvError::InvalidArg("refill input lengths"));
        }
        let mut refills = Vec::with_capacity(n_refill);
        for (k, &s) in inputs.refill_slots.iter().enumerate() {
            let s = s as usize;
            if !(g.lo..g.hi).contains(&s) {
                return Err(EnvError::InvalidArg("refill slot outside group"));
            }
            if !self.cache[s].terminal_seen {
                return Err(EnvError::InvalidArg(
                    "refill slot was not terminal in the preceding encode",
                ));
            }
            if refills.iter().any(|r: &Refill| r.slot == s) {
                return Err(EnvError::InvalidArg("duplicate refill slot"));
            }
            refills.push(self.build_refill(
                s,
                &inputs.refill_decks_def[k * m..(k + 1) * m],
                &inputs.refill_decks_ext[k * m..(k + 1) * m],
                inputs.refill_seeds[k],
            )?);
        }
        for (i, &a) in inputs.actions.iter().enumerate() {
            let slot = g.lo + i;
            let refilled = refills.iter().any(|r| r.slot == slot);
            let visible = self.cache[slot].visible;
            if a < -1 || (a >= 0 && (refilled || visible < 0 || a >= visible)) {
                return Err(EnvError::InvalidAction { slot, action: a });
            }
        }
        Ok(OwnedStep {
            lo: g.lo,
            actions: inputs.actions.to_vec(),
            refills,
        })
    }

    fn after_step_invalidate(&mut self, gi: usize, step: &OwnedStep) {
        let (lo, hi) = (self.groups[gi].lo, self.groups[gi].hi);
        for c in &mut self.cache[lo..hi] {
            c.visible = -1;
        }
        for r in &step.refills {
            self.cache[r.slot].terminal_seen = false;
        }
    }

    /// Validate, copy inputs, and dispatch step + encode for `group_id`. Returns
    /// as soon as workers are queued; the caller's input slices may be reused
    /// immediately.
    pub fn submit_step_and_encode(
        &mut self,
        group_id: i32,
        inputs: &StepInputs<'_>,
        finished_cap: usize,
    ) -> Result<(), EnvError> {
        self.submit(group_id, inputs, finished_cap, true)
    }

    fn submit(
        &mut self,
        group_id: i32,
        inputs: &StepInputs<'_>,
        finished_cap: usize,
        encode: bool,
    ) -> Result<(), EnvError> {
        let gi = self.group_index(group_id)?;
        if self.groups[gi].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        let step = self.validate_and_copy(gi, inputs, finished_cap)?;
        self.after_step_invalidate(gi, &step);
        self.dispatch_run(gi, Some(Arc::new(step)), encode);
        Ok(())
    }

    /// Block until `group_id`'s in-flight work finishes, commit newly finished
    /// games into `out_finished` (cleared first), return the group to `Idle`,
    /// then assemble the encoded batch into `out_view`. On `BufferTooSmall` the
    /// finished games are still committed and the group is `Idle`; grow the view
    /// and call `encode_sync` (never resubmit the step).
    pub fn wait_group(
        &mut self,
        group_id: i32,
        out_finished: &mut Vec<FinishedGame>,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        let gi = self.group_index(group_id)?;
        if self.groups[gi].state != GroupState::SteppingInFlight || !self.groups[gi].encode {
            return Err(EnvError::InvalidArg("group has no in-flight step_and_encode"));
        }
        let reports = self.collect(gi)?;
        commit_finished(&reports, out_finished);
        self.assemble_reports(gi, &reports, out_view)
    }

    /// Synchronous step without encode (`finished_cap` checked before stepping).
    pub fn step_sync(
        &mut self,
        group_id: i32,
        inputs: &StepInputs<'_>,
        finished_cap: usize,
        out_finished: &mut Vec<FinishedGame>,
    ) -> Result<(), EnvError> {
        self.submit(group_id, inputs, finished_cap, false)?;
        let gi = self.group_index(group_id)?;
        let reports = self.collect(gi)?;
        commit_finished(&reports, out_finished);
        Ok(())
    }

    /// Encode `group_id` into `out_view`; requires only that group `Idle` (the
    /// other group may be in flight).
    pub fn encode_sync(
        &mut self,
        group_id: i32,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        let gi = self.group_index(group_id)?;
        if self.groups[gi].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        self.dispatch_run(gi, None, true);
        let reports = self.collect(gi)?;
        self.assemble_reports(gi, &reports, out_view)
    }

    fn assemble_reports(
        &self,
        gi: usize,
        reports: &[SlotReport],
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        let lo = self.groups[gi].lo;
        let records: Vec<SlotRecord> = reports.iter().map(|r| r.record).collect();
        let active: Vec<ActiveEntry<'_>> = reports
            .iter()
            .filter_map(|r| {
                r.obs.as_ref().map(|obs| ActiveEntry {
                    local: r.slot - lo,
                    global: r.slot,
                    seat: r.seat,
                    obs,
                    priv_bags: r.priv_bags.as_deref(),
                })
            })
            .collect();
        assemble(&self.shared.schema, &records, &active, out_view)
    }

    /// Full copy of a slot (its group must be `Idle`).
    pub fn snapshot_slot(&self, slot: usize) -> Result<SlotSnapshot, EnvError> {
        if slot >= self.n_slots() {
            return Err(EnvError::InvalidArg("slot out of range"));
        }
        if self.groups[self.group_of_slot(slot)].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        let (tx, rx) = channel();
        self.workers[self.worker_of(slot)]
            .0
            .send(Job::Snapshot { slot, reply: tx })
            .map_err(|_| EnvError::Panic)?;
        rx.recv()
            .map_err(|_| EnvError::Panic)?
            .ok_or(EnvError::InvalidArg("slot was never reset"))
    }
}

fn commit_finished(reports: &[SlotReport], out: &mut Vec<FinishedGame>) {
    out.clear();
    out.extend(reports.iter().filter_map(|r| r.finished_now));
}

impl Drop for VecEnvPool {
    /// Drain: workers finish every queued job (including in-flight groups) in
    /// FIFO order before seeing `Shutdown`, then are joined.
    fn drop(&mut self) {
        for (tx, _) in &self.workers {
            let _ = tx.send(Job::Shutdown);
        }
        for (_, handle) in &mut self.workers {
            if let Some(h) = handle.take() {
                let _ = h.join();
            }
        }
    }
}
