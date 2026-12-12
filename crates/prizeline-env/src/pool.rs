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
//!
//! Worker failure fails closed: a panic during a group's step/encode, or during
//! a reset touching it, poisons the group. Until every slot of a poisoned group
//! has been successfully reset (`reset_all`, or `reset_slot` on each), its
//! encode, step, refill, and snapshot calls return `EnvError::Panic`; the other
//! group, pending waits, and `Drop` are unaffected. Input-validation errors
//! never poison and never clear poison.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use prizeline_core::{
    CardDefId, MAX_CARDS, MatchOutcome, MatchSpec, MatchState, RngDomain, Seat, StepOutcome,
    VisibleCardRef, keyed_u64,
};

use crate::adapter::{ActionAdapter, ActionMap, AdapterState};
use crate::obs::{
    ActiveEntry, DecisionView, EncodeScratch, MaskKey, ObsMode, ObsSrc, OutView, PRIV_HAND_WIDTH,
    PRIV_PRIZE_WIDTH, PackedObs, PackedSlab, SlotRecord, assemble, encode_packed,
};
use crate::schema::{ResolvedSchema, SchemaDescriptor};
use crate::vocab::VocabRemap;
use crate::{CardCatalog, CardPool, EnvError, SimulationVersion};

mod batches;
pub use batches::{InferenceBatch, PolicySpan, ScheduledBatch};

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

/// Why a position stopped. This is independent of the legacy numeric reward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum TerminalReason {
    Ongoing = 0,
    Win = 1,
    Draw = 2,
    SuddenDeathTiebreak = 3,
    DecisionLimit = 4,
    TurnLimit = 5,
}

impl From<MatchOutcome> for TerminalReason {
    fn from(outcome: MatchOutcome) -> Self {
        match outcome {
            MatchOutcome::Winner(_) => Self::Win,
            MatchOutcome::Draw => Self::Draw,
            MatchOutcome::SuddenDeathTiebreak => Self::SuddenDeathTiebreak,
        }
    }
}

impl PoolConfig {
    fn reason(&self, st: &MatchState, decisions: u32) -> TerminalReason {
        if let Some(outcome) = st.outcome() {
            outcome.into()
        } else if self.decision_limit > 0 && decisions >= self.decision_limit {
            TerminalReason::DecisionLimit
        } else if self.max_turns > 0 && st.turn() > self.max_turns {
            TerminalReason::TurnLimit
        } else {
            TerminalReason::Ongoing
        }
    }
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

pub(crate) struct Shared {
    cards: CardCatalog,
    schema: ResolvedSchema,
    vocab: VocabRemap,
    cfg: PoolConfig,
    /// Per-worker free list of shard outputs the main thread hands back after
    /// assembly, so steady-state encoding reuses every buffer.
    recycle: Vec<Mutex<Vec<ShardOut>>>,
    /// Test-only per-pool fault injection (`(site, slot)` pairs that panic).
    #[cfg(test)]
    faults: Mutex<Vec<(Fault, usize)>>,
}

/// Test-only fault-injection site.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// Top of `step_slot` (before any refill or action).
    Step,
    /// Before a slot's `encode_slot`.
    Encode,
    /// Before a `Job::Reset` item is built.
    Reset,
}

#[cfg(test)]
fn fault_point(shared: &Shared, site: Fault, slot: usize) {
    let armed = shared
        .faults
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(&(site, slot));
    assert!(!armed, "injected {site:?} fault at slot {slot}");
}

struct MatchSlot {
    st: MatchState,
    spec: Arc<MatchSpec>,
    ext: Box<[i32; MAX_CARDS]>,
    adapter_state: AdapterState,
    /// Column map of the last encode (capacity reused across decisions).
    map: ActionMap,
    /// `map` describes the current decision.
    map_live: bool,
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
    /// Encoded rows in the shard's `slab`.
    obs: Option<PackedObs>,
    /// Index into the shard's `privs`.
    priv_bags: Option<usize>,
    finished_now: Option<FinishedGame>,
}

type PrivBags = ([i32; PRIV_HAND_WIDTH], [i32; PRIV_PRIZE_WIDTH]);

/// One worker's reports for one group run, in ascending slot order, plus the
/// native-dtype cells and CTDE bags they reference.
#[derive(Default)]
struct ShardOut {
    w: usize,
    reports: Vec<SlotReport>,
    slab: PackedSlab,
    privs: Vec<PrivBags>,
}

type RunReply = Result<ShardOut, EnvError>;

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
    // Filled only when a scheduled consumer asks for nonblocking readiness.
    arrived: Vec<RunReply>,
    encode: bool,
    /// Slots awaiting a successful reset after a worker failure (`0` = healthy).
    poisoned: usize,
}

#[derive(Debug, Clone, Copy)]
struct SlotCache {
    /// `visibleCount` of the last encode, `-1` when stale or never encoded.
    visible: i32,
    /// Terminal as of the last encode (refill eligibility).
    terminal_seen: bool,
    /// Counted in the owning group's `poisoned`.
    poisoned: bool,
}

const FRESH_CACHE: SlotCache = SlotCache {
    visible: -1,
    terminal_seen: false,
    poisoned: false,
};

/// Worker-owned vectorized match pool.
pub struct VecEnvPool {
    pub(crate) shared: Arc<Shared>,
    workers: Vec<(Sender<Job>, Option<JoinHandle<()>>)>,
    groups: Vec<GroupCtl>,
    cache: Vec<SlotCache>,
    schedule: Option<Box<batches::Schedule>>,
}

/// Seat moving first, derived purely from the slot seed.
fn first_seat_of(seed: u64) -> Seat {
    Seat::from_u8((keyed_u64(seed, 0, RngDomain::OpeningSeat, 0) & 1) as u8)
}

/// Resolve chance nodes with the episode RNG until a decision or terminal.
fn settle(st: &mut MatchState, spec: &MatchSpec, mut out: StepOutcome) -> StepOutcome {
    while let StepOutcome::Chance { .. } = out {
        out = st.sample_verified_chance(spec).1;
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
        map: ActionMap::default(),
        map_live: false,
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

fn encode_slot(
    shared: &Shared,
    slot: usize,
    ms: Option<&mut MatchSlot>,
    sc: &mut EncodeScratch,
    out: &mut ShardOut,
) -> SlotReport {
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
    ms.st.fill_legal_actions(&ms.spec, &mut sc.action_list);
    shared.cfg.adapter.fill_map_for_state(
        ms.adapter_state,
        &ms.st,
        &ms.spec,
        &sc.action_list,
        &mut ms.map,
    );
    ms.map_live = true;
    let map = &ms.map;
    let obs = encode_packed(
        &shared.schema,
        &shared.vocab,
        &shared.cfg.obs_mode,
        &DecisionView {
            st: &ms.st,
            spec: &ms.spec,
            ext: &ms.ext,
            viewer,
            map,
            key: MaskKey {
                seed: ms.seed,
                seat: viewer as u32,
                dec_idx: u64::from(ms.decisions),
            },
            dec_idx: Some(ms.decisions),
        },
        sc,
        &mut out.slab,
    );
    if shared.cfg.ctde_priv {
        report.priv_bags = Some(out.privs.len());
        out.privs.push(priv_bags(&shared.vocab, &ms.st, &ms.spec, &ms.ext).0);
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
    report
}

/// Pre-action sorted CTDE bags of printing-specific external ids (the
/// definition's fallback id only when a physical copy has none).
fn priv_bags(
    vocab: &VocabRemap,
    state: &MatchState,
    spec: &MatchSpec,
    ids: &[i32; MAX_CARDS],
) -> (PrivBags, usize, usize) {
    let blank = VisibleCardRef {
        def_id: CardDefId(0),
        ext_id: 0,
    };
    let mut hand = [blank; PRIV_HAND_WIDTH];
    let mut prizes = [blank; PRIV_PRIZE_WIDTH];
    let (nh, np) = state.ctde_privileged_bags_with_ext(
        spec, state.chooser(), ids, &mut hand, &mut prizes,
    );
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
    ((out_h, out_p), nh, np)
}

fn step_slot(shared: &Shared, slot: usize, cell: &mut Option<MatchSlot>, step: &OwnedStep) -> Option<FinishedGame> {
    #[cfg(test)]
    fault_point(shared, Fault::Step, slot);
    if let Some(r) = step.refills.iter().find(|r| r.slot == slot) {
        *cell = Some(new_slot(r.clone()));
        return None;
    }
    let ms = cell.as_mut()?;
    let action = step.actions[slot - step.lo];
    let map_live = std::mem::replace(&mut ms.map_live, false);
    if action < 0 {
        return None;
    }
    let choice = map_live
        .then(|| ms.map.resolve(action))
        .flatten()
        .expect("action validated against the cached map at submit");
    if let Some(out) = shared
        .cfg
        .adapter
        .apply(&mut ms.adapter_state, &mut ms.st, &ms.spec, choice)
    {
        settle(&mut ms.st, &ms.spec, out);
    }
    ms.decisions += 1;
    let (winner, censored) = match shared.cfg.reason(&ms.st, ms.decisions) {
        TerminalReason::Ongoing => return None,
        TerminalReason::DecisionLimit | TerminalReason::TurnLimit => (-1, true),
        _ => (winner_code(ms.st.outcome().expect("terminal outcome")), false),
    };
    ms.finished = Some((winner, censored));
    Some(FinishedGame {
        slot: slot as u32,
        winner,
        censored,
        decisions: ms.decisions,
        seed: ms.seed,
    })
}

/// First slot `>= lo` owned by worker `w`.
fn first_owned(lo: usize, w: usize, n_workers: usize) -> usize {
    lo + (w + n_workers - lo % n_workers) % n_workers
}

#[allow(clippy::too_many_arguments)]
fn run_shard(
    shared: &Shared,
    w: usize,
    n_workers: usize,
    slots: &mut [Option<MatchSlot>],
    (lo, hi): (usize, usize),
    step: Option<&OwnedStep>,
    encode: bool,
    sc: &mut EncodeScratch,
) -> ShardOut {
    let mut out = shared.recycle[w]
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .pop()
        .unwrap_or_default();
    out.w = w;
    out.reports.clear();
    out.slab.clear();
    out.privs.clear();
    for slot in (first_owned(lo, w, n_workers)..hi).step_by(n_workers) {
        let cell = &mut slots[slot / n_workers];
        let finished_now = step.and_then(|s| step_slot(shared, slot, cell, s));
        let mut report = if encode {
            #[cfg(test)]
            fault_point(shared, Fault::Encode, slot);
            encode_slot(shared, slot, cell.as_mut(), sc, &mut out)
        } else {
            let mut r = encode_slot_record_only(cell.as_ref());
            r.slot = slot;
            r
        };
        report.finished_now = finished_now;
        out.reports.push(report);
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
    let mut scratch = EncodeScratch::default();
    while let Ok(job) = rx.recv() {
        match job {
            Job::Shutdown => break,
            Job::Reset { items, reply } => {
                let r = catch_unwind(AssertUnwindSafe(|| {
                    for it in items {
                        #[cfg(test)]
                        fault_point(&shared, Fault::Reset, it.slot);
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
                    run_shard(
                        &shared,
                        w,
                        n_workers,
                        &mut slots,
                        (lo, hi),
                        step.as_deref(),
                        encode,
                        &mut scratch,
                    )
                }));
                if r.is_err() {
                    // Never carry half-written scratch into the other group's runs.
                    scratch = EncodeScratch::default();
                }
                let _ = reply.send(r.map_err(|_| EnvError::Panic));
            }
            Job::Snapshot { slot, reply } => {
                // Read-only; a caught panic drops `reply` (reported as `Panic`).
                if let Ok(snap) = catch_unwind(AssertUnwindSafe(|| {
                    slots[slot / n_workers].as_ref().map(|ms| SlotSnapshot {
                        state: ms.st.snapshot(),
                        spec: Arc::clone(&ms.spec),
                        deck_ext_ids: ms.ext.clone(),
                        adapter_state: ms.adapter_state,
                        seed: ms.seed,
                        decisions: ms.decisions,
                    })
                })) {
                    let _ = reply.send(snap);
                }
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
        Self::new_versioned(cards, schema, vocab, cfg, SimulationVersion::Legacy)
    }

    pub fn new_versioned(
        cards: impl Into<CardCatalog>,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        cfg: PoolConfig,
        version: SimulationVersion,
    ) -> Result<Self, EnvError> {
        if cfg.n_slots == 0 || cfg.n_slots > i32::MAX as usize
            || cfg.n_workers == 0 || cfg.n_workers > crate::MAX_SEARCH_THREADS {
            return Err(EnvError::InvalidArg("invalid slot count or worker count"));
        }
        if !matches!(cfg.n_groups, 1 | 2) || (cfg.n_groups == 2 && cfg.n_slots < 2) {
            return Err(EnvError::InvalidArg("n_groups must be 1, or 2 with n_slots >= 2"));
        }
        let cards = cards.into();
        let vocab = vocab.validated(cards.card_defs().len())?;
        let schema = ResolvedSchema::new(schema, version)?;
        let shared = Arc::new(Shared {
            cards,
            schema,
            vocab,
            cfg,
            recycle: (0..cfg.n_workers).map(|_| Mutex::new(Vec::new())).collect(),
            #[cfg(test)]
            faults: Mutex::new(Vec::new()),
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
                arrived: Vec::new(),
                encode: false,
                poisoned: 0,
            })
            .collect();
        Ok(Self {
            shared,
            workers,
            groups,
            cache: vec![FRESH_CACHE; n],
            schedule: None,
        })
    }

    pub fn config(&self) -> &PoolConfig {
        &self.shared.cfg
    }

    /// Materialize the original owned layout on first use. Prefer `catalog` for reads.
    pub fn cards(&self) -> &CardPool {
        self.shared.cards.raw()
    }

    pub fn catalog(&self) -> &CardCatalog {
        &self.shared.cards
    }

    pub fn schema(&self) -> &SchemaDescriptor {
        &self.shared.schema.desc
    }

    pub fn version(&self) -> SimulationVersion {
        self.shared.schema.version
    }

    pub(crate) fn vocab(&self) -> &VocabRemap {
        &self.shared.vocab
    }

    /// Critic-only, padded and sorted just like the rows of an encoded batch.
    /// The legacy standalone API historically used only definition IDs.
    pub fn privileged_bags(
        &self,
        slot: usize,
        hand: &mut [i32],
        prizes: &mut [i32],
    ) -> Result<(), EnvError> {
        if !self.config().ctde_priv {
            return Err(EnvError::InvalidArg("privileged bags disabled"));
        }
        let s = self.snapshot_slot(slot)?;
        let ids = match self.version() {
            SimulationVersion::Legacy => &[0; MAX_CARDS],
            SimulationVersion::V2 => &*s.deck_ext_ids,
        };
        let ((h, p), nh, np) = priv_bags(self.vocab(), &s.state, &s.spec, ids);
        if hand.len() < nh || prizes.len() < np {
            return Err(EnvError::BufferTooSmall { req_cap: [0; 6] });
        }
        hand[..nh].copy_from_slice(&h[..nh]);
        hand[nh..].fill(0);
        prizes[..np].copy_from_slice(&p[..np]);
        prizes[np..].fill(0);
        Ok(())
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

    /// `Err(Panic)` while group `gi` awaits a full reset after a worker failure.
    fn check_healthy(&self, gi: usize) -> Result<(), EnvError> {
        if self.groups[gi].poisoned == 0 {
            Ok(())
        } else {
            Err(EnvError::Panic)
        }
    }

    /// Mark every slot of group `gi` as needing a reset and drop its cached maps.
    fn poison_group(&mut self, gi: usize) {
        if let Some(s) = &mut self.schedule {
            s.invalidate(gi);
        }
        let g = &mut self.groups[gi];
        for c in &mut self.cache[g.lo..g.hi] {
            *c = SlotCache {
                poisoned: true,
                ..FRESH_CACHE
            };
        }
        g.poisoned = g.hi - g.lo;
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
            spec: Arc::new(self.version().configure(spec)),
            ext,
            seed,
        })
    }

    /// Reset validated `items` (all in `Idle` groups). Any worker failure poisons
    /// every group the batch touches; success clears those slots' poison.
    fn dispatch_resets(&mut self, items: Vec<Refill>) -> Result<(), EnvError> {
        let w = self.workers.len();
        let mut per: Vec<Vec<Refill>> = (0..w).map(|_| Vec::new()).collect();
        let slots: Vec<usize> = items.iter().map(|it| it.slot).collect();
        for it in items {
            per[self.worker_of(it.slot)].push(it);
        }
        let (tx, rx) = channel();
        let mut sent = 0;
        let mut result = Ok(());
        for (i, batch) in per.into_iter().enumerate() {
            if batch.is_empty() {
                continue;
            }
            let job = Job::Reset {
                items: batch,
                reply: tx.clone(),
            };
            if self.workers[i].0.send(job).is_ok() {
                sent += 1;
            } else {
                result = Err(EnvError::Panic);
            }
        }
        drop(tx);
        for _ in 0..sent {
            match rx.recv() {
                Ok(Ok(())) => {}
                Ok(Err(e)) => result = Err(e),
                Err(_) => result = Err(EnvError::Panic),
            }
        }
        if result.is_err() {
            for gi in 0..self.groups.len() {
                let (lo, hi) = (self.groups[gi].lo, self.groups[gi].hi);
                if slots.iter().any(|s| (lo..hi).contains(s)) {
                    self.poison_group(gi);
                }
            }
            return result;
        }
        for s in slots {
            if std::mem::replace(&mut self.cache[s], FRESH_CACHE).poisoned {
                let gi = self.group_of_slot(s);
                self.groups[gi].poisoned -= 1;
            }
        }
        Ok(())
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
        self.dispatch_resets(items)?;
        if let Some(s) = &mut self.schedule {
            s.reset_all();
        }
        Ok(())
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
        self.dispatch_resets(vec![item])?;
        let gi = self.group_of_slot(slot);
        if let Some(s) = &mut self.schedule {
            s.invalidate(gi);
            s.new_episode(slot);
        }
        Ok(())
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

    /// Every worker's shard for group `gi`, indexed by worker. Any worker
    /// failure discards the run's shards and poisons the group.
    fn collect(&mut self, gi: usize) -> Result<Shards, EnvError> {
        let rx = self.groups[gi].rx.take().expect("in-flight group has a receiver");
        let mut shards = Vec::with_capacity(self.workers.len());
        let group = &mut self.groups[gi];
        for shard in group.arrived.drain(..).chain(rx).take(self.workers.len()).flatten() {
            shards.push(shard);
        }
        let failed = shards.len() != self.workers.len();
        group.state = GroupState::Idle;
        let shards = Shards {
            lo: self.groups[gi].lo,
            hi: self.groups[gi].hi,
            shards,
        };
        if failed {
            self.recycle(shards);
            self.poison_group(gi);
            return Err(EnvError::Panic);
        }
        let mut shards = shards;
        shards.shards.sort_unstable_by_key(|s| s.w);
        if self.groups[gi].encode {
            for r in shards.shards.iter().flat_map(|s| &s.reports) {
                let c = &mut self.cache[r.slot];
                c.visible = r.record.visible_count;
                c.terminal_seen = r.record.terminal == 1;
            }
        }
        Ok(shards)
    }

    /// Hand every shard's buffers back to its worker.
    fn recycle(&self, shards: Shards) {
        for s in shards.shards {
            let w = s.w;
            self.shared.recycle[w]
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(s);
        }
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
        let actions = match &self.schedule {
            Some(s) => s.scatter(gi, g.lo, n_group, inputs.actions)?,
            None if inputs.actions.len() == n_group => inputs.actions.to_vec(),
            None => return Err(EnvError::InvalidArg("actions length must equal n_group_slots")),
        };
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
        for (i, &a) in actions.iter().enumerate() {
            let slot = g.lo + i;
            let refilled = refills.iter().any(|r| r.slot == slot);
            let visible = self.cache[slot].visible;
            if a < -1 || (a >= 0 && (refilled || visible < 0 || a >= visible)) {
                return Err(EnvError::InvalidAction { slot, action: a });
            }
        }
        Ok(OwnedStep {
            lo: g.lo,
            actions,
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
            if let Some(s) = &mut self.schedule {
                s.new_episode(r.slot);
            }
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
        self.require_unscheduled()?;
        let gi = self.group_index(group_id)?;
        if self.groups[gi].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        self.check_healthy(gi)?;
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
        self.require_unscheduled()?;
        let gi = self.group_index(group_id)?;
        self.wait_inner(gi, out_finished, out_view)
    }

    fn wait_inner(
        &mut self,
        gi: usize,
        out_finished: &mut Vec<FinishedGame>,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        if self.groups[gi].state != GroupState::SteppingInFlight || !self.groups[gi].encode {
            return Err(EnvError::InvalidArg("group has no in-flight step_and_encode"));
        }
        let shards = self.collect(gi).inspect_err(|_| out_finished.clear())?;
        shards.commit_finished(out_finished);
        let meta = self.assemble_reports(gi, &shards, out_view);
        self.recycle(shards);
        meta
    }

    /// One dispatch and barrier. On a capacity error the step is committed,
    /// so resize and retry only `encode_sync`.
    pub fn step_and_encode_sync(
        &mut self,
        group_id: i32,
        inputs: &StepInputs<'_>,
        finished_cap: usize,
        out_finished: &mut Vec<FinishedGame>,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        self.submit_step_and_encode(group_id, inputs, finished_cap)?;
        self.wait_group(group_id, out_finished, out_view)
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
        let shards = self.collect(gi).inspect_err(|_| out_finished.clear())?;
        shards.commit_finished(out_finished);
        self.recycle(shards);
        Ok(())
    }

    /// Encode `group_id` into `out_view`; requires only that group `Idle` (the
    /// other group may be in flight).
    pub fn encode_sync(
        &mut self,
        group_id: i32,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        self.require_unscheduled()?;
        let gi = self.group_index(group_id)?;
        self.encode_inner(gi, out_view)
    }

    fn encode_inner(
        &mut self,
        gi: usize,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        if self.groups[gi].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        self.check_healthy(gi)?;
        self.dispatch_run(gi, None, true);
        let shards = self.collect(gi)?;
        let meta = self.assemble_reports(gi, &shards, out_view);
        self.recycle(shards);
        meta
    }

    fn assemble_reports(
        &mut self,
        gi: usize,
        shards: &Shards,
        out_view: &mut OutView<'_>,
    ) -> Result<crate::OutMeta, EnvError> {
        let n = shards.hi - shards.lo;
        let mut records = Vec::with_capacity(n);
        let mut active = Vec::with_capacity(n);
        for slot in shards.lo..shards.hi {
            let (sh, r) = shards.report(slot);
            records.push(r.record);
            if let Some(obs) = &r.obs {
                active.push(ActiveEntry {
                    local: slot - shards.lo,
                    global: slot,
                    seat: r.seat,
                    obs: ObsSrc::Packed(obs, &sh.slab),
                    priv_bags: r.priv_bags.map(|i| &sh.privs[i]),
                });
            }
        }
        if let Some(s) = &mut self.schedule {
            s.route(gi, &mut active);
        }
        assemble(&self.shared.schema, &records, &active, out_view)
    }

    /// Query after collecting the completion and before resetting or refilling the slot.
    pub fn terminal_reason(&self, slot: usize) -> Result<TerminalReason, EnvError> {
        let snap = self.snapshot_slot(slot)?;
        Ok(self.config().reason(&snap.state, snap.decisions))
    }

    /// Full copy of a slot (its group must be `Idle`).
    pub fn snapshot_slot(&self, slot: usize) -> Result<SlotSnapshot, EnvError> {
        if slot >= self.n_slots() {
            return Err(EnvError::InvalidArg("slot out of range"));
        }
        let gi = self.group_of_slot(slot);
        if self.groups[gi].state != GroupState::Idle {
            return Err(EnvError::Busy);
        }
        self.check_healthy(gi)?;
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

/// One group run's shards (indexed by worker) over slots `[lo, hi)`.
struct Shards {
    lo: usize,
    hi: usize,
    shards: Vec<ShardOut>,
}

impl Shards {
    /// Slot `slot`'s shard and report: worker `slot % W` reports its owned
    /// slots in ascending order starting at `first_owned`.
    fn report(&self, slot: usize) -> (&ShardOut, &SlotReport) {
        let n_workers = self.shards.len();
        let w = slot % n_workers;
        let sh = &self.shards[w];
        let r = &sh.reports[(slot - first_owned(self.lo, w, n_workers)) / n_workers];
        debug_assert_eq!(r.slot, slot);
        (sh, r)
    }

    /// Newly finished games in slot order into `out` (cleared first).
    fn commit_finished(&self, out: &mut Vec<FinishedGame>) {
        out.clear();
        out.extend((self.lo..self.hi).filter_map(|s| self.report(s).1.finished_now));
    }
}

#[cfg(test)]
impl VecEnvPool {
    /// Arm a panic at `site` for `slot` on this pool only.
    fn inject_fault(&self, site: Fault, slot: usize) {
        self.shared.faults.lock().unwrap_or_else(PoisonError::into_inner).push((site, slot));
    }

    fn clear_faults(&self) {
        self.shared.faults.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}

#[cfg(test)]
mod fault_tests;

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
