//! `SearchPool`: opaque `node_id: i64` arena grouped by `ctx: u32` for CRN-PIMC
//! and multi-step rollouts.
//!
//! `step_many` never mutates its input nodes: each entry clones its node,
//! optionally resamples the chooser's hidden information (`honest = true`),
//! applies one adapter column, resolves chance nodes with per-node CRN nonces,
//! and stores the result as a new child node. Sibling candidates sharing a nonce
//! experience identical chance draws.
//!
//! With `threads > 1` the pool owns `threads - 1` persistent workers; the calling
//! thread is the remaining participant. Every entry is a pure function of its
//! parent node and inputs, and ids, batch rows, and the encoded batch are
//! assigned in input order afterwards, so results are bit-identical for any
//! thread count (including which error or panic a bad batch reports).

use std::collections::{BTreeMap, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use std::thread::JoinHandle;

use prizeline_core::{
    ActionList, MAX_CARDS, MatchSpec, MatchState, Phase, RngDomain, Seat, SettledMainHistory,
    SettledMainSnapshot, StepOutcome, keyed_u64,
};

use crate::adapter::{ActionAdapter, ActionMap, AdapterChoice, AdapterState};
use crate::obs::{
    ActiveEntry, DecisionView, EncodeScratch, MaskKey, ObsMode, ObsSrc, OutView, PackedObs,
    PackedSlab, SlotRecord, assemble, encode_packed,
};
use crate::pool::VecEnvPool;
use crate::schema::{ResolvedSchema, SchemaDescriptor};
use crate::vocab::VocabRemap;
use crate::{CardCatalog, CardPool, EnvError, SimulationVersion};

/// Parallel rounds smaller than this run inline on the calling thread.
const PAR_MIN: usize = 8;

/// Upper bound on `SearchPool` threads so a malformed FFI `n_workers` cannot
/// trigger an infallible capacity allocation abort before thread spawn.
pub const MAX_SEARCH_THREADS: usize = 256;

/// Per-call result for one `step_many` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SearchRecord {
    pub status: i32,
    pub terminal: i32,
    pub winner: i32,
    pub select_player: i32,
    pub option_count: i32,
    pub can_submit: i32,
    /// Row in the encoded batch, `-1` for terminal children.
    pub batch_row: i32,
    pub turn: i32,
    /// SELECTION context code of the child's pending prompt.
    pub context: i32,
    pub child_id: i64,
}

/// Search can isolate the decision-clock correction on a legacy actor.
/// That experiment must leave legacy mask draws keyed by search depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum SearchVersion {
    Legacy = 1,
    V2 = 2,
    LegacyEpisodeClock = 0x1_0001,
}

impl SearchVersion {
    pub const fn simulation(self) -> SimulationVersion {
        match self {
            Self::Legacy | Self::LegacyEpisodeClock => SimulationVersion::Legacy,
            Self::V2 => SimulationVersion::V2,
        }
    }
}

impl From<SimulationVersion> for SearchVersion {
    fn from(v: SimulationVersion) -> Self {
        match v {
            SimulationVersion::Legacy => Self::Legacy,
            SimulationVersion::V2 => Self::V2,
        }
    }
}

#[derive(Clone)]
struct Node {
    ctx: u32,
    st: MatchState,
    spec: Arc<MatchSpec>,
    ext: Arc<[i32; MAX_CARDS]>,
    adapter_state: AdapterState,
    /// Readout only. Unknown when live history has no episode clock.
    decision_index: Option<u32>,
    mask_step: u32,
    /// Adapter column map, a pure function of the immutable fields above.
    map: OnceLock<ActionMap>,
}

/// Derive the nonce of the `k`-th chance node resolved within one rollout step.
pub fn crn_subnonce(nonce: u64, k: u32) -> u64 {
    keyed_u64(nonce, u64::from(k), RngDomain::CoinFlip, 0xC12A)
}

fn is_decision(st: &MatchState) -> bool {
    matches!(
        st.phase(),
        Phase::SetupChooseActive | Phase::SetupChooseBench | Phase::Main | Phase::AwaitPrompt
    )
}

/// Read-only configuration shared with the workers.
struct Shared {
    version: SearchVersion,
    schema: ResolvedSchema,
    vocab: VocabRemap,
    adapter: ActionAdapter,
    obs_mode: ObsMode,
}

/// One validated `step_many` entry.
struct StepItem {
    parent: Arc<Node>,
    choice: Option<AdapterChoice>,
    honest: bool,
    nonce: u64,
}

/// A computed child before its id and batch row are assigned.
struct ChildOut {
    node: Arc<Node>,
    rec: SearchRecord,
    srec: SlotRecord,
    decision: bool,
    /// `(seat, encode context id, rows in that context's slab)`.
    obs: Option<(Seat, usize, PackedObs)>,
}

/// Per-participant reusable encode state: scratch rows plus the native-dtype
/// slab every child this participant encodes in one round is appended to.
#[derive(Default)]
struct EncodeCtx {
    scratch: EncodeScratch,
    slab: PackedSlab,
}

impl Shared {
    fn legal_map(&self, n: &Node, legal: &mut ActionList) -> ActionMap {
        if !is_decision(&n.st) {
            return ActionMap::default();
        }
        n.st.fill_legal_actions(&n.spec, legal);
        self.adapter
            .build_map_for_state(n.adapter_state, &n.st, &n.spec, legal)
    }

    fn map_of<'a>(&self, n: &'a Node) -> &'a ActionMap {
        n.map.get_or_init(|| self.legal_map(n, &mut ActionList::new()))
    }

    fn step_child(&self, it: &StepItem, encode: bool, ctx: &mut EncodeCtx, ctx_id: usize) -> ChildOut {
        let parent = &*it.parent;
        let spec = Arc::clone(&parent.spec);
        let mut st = if it.honest && is_decision(&parent.st) {
            parent
                .st
                .clone_with_permuted_hidden(&spec, parent.st.chooser(), it.nonce)
        } else {
            parent.st.snapshot()
        };
        let mut adapter_state = parent.adapter_state;
        if let Some(choice) = it.choice
            && let Some(mut out) = self.adapter.apply(&mut adapter_state, &mut st, &spec, choice)
        {
            let mut k = 0u32;
            while let StepOutcome::Chance { .. } = out {
                out = st.sample_verified_chance_with_nonce(&spec, crn_subnonce(it.nonce, k)).1;
                k += 1;
            }
        }
        let mut child = Node {
            ctx: parent.ctx,
            st,
            spec,
            ext: Arc::clone(&parent.ext),
            adapter_state,
            decision_index: parent.decision_index.map(|d| {
                d.saturating_add(u32::from(self.version == SearchVersion::Legacy || it.choice.is_some()))
            }),
            mask_step: parent.mask_step.saturating_add(u32::from(
                self.version != SearchVersion::V2 || it.choice.is_some(),
            )),
            map: OnceLock::new(),
        };

        let mut rec = SearchRecord {
            status: 0,
            terminal: 0,
            winner: -1,
            select_player: -1,
            option_count: 0,
            can_submit: 0,
            batch_row: -1,
            turn: i32::from(child.st.turn()),
            context: 0,
            child_id: 0,
        };
        let mut srec = SlotRecord {
            winner: -1,
            select_player: -1,
            turn: rec.turn,
            decision_index: child.decision_index.map_or(-1, |v| v as i32),
            ..SlotRecord::default()
        };
        let mut decision = false;
        let mut obs = None;
        if let Some(outcome) = child.st.outcome() {
            rec.terminal = 1;
            rec.winner = match outcome {
                prizeline_core::MatchOutcome::Winner(s) => s as i32,
                _ => -1,
            };
            srec.terminal = 1;
            srec.winner = rec.winner;
        } else if is_decision(&child.st) {
            decision = true;
            let viewer = child.st.chooser();
            let map = self.legal_map(&child, &mut ctx.scratch.action_list);
            rec.select_player = viewer as i32;
            rec.option_count = map.option_count() as i32;
            rec.can_submit = i32::from(map.can_submit());
            let d = &self.schema.desc;
            rec.context = if map.retreat_sub_prompt {
                d.retreat_bench_prompt.context
            } else if map.opp_energy_flat_prompt {
                30
            } else {
                d.prompt_codes[child.st.prompt_kind() as usize].context
            };
            srec.live = 1;
            srec.select_player = rec.select_player;
            srec.option_count = rec.option_count;
            srec.select_min = i32::from(!map.can_submit());
            srec.select_max = 1;
            srec.can_submit = rec.can_submit;
            srec.visible_count = map.visible_count() as i32;
            if encode {
                let key = match self.obs_mode {
                    // Public-only key: indistinguishable worlds share mask draws.
                    ObsMode::ServedLiveMasked(_) => MaskKey {
                        seed: child.st.infoset_hash(&child.spec, viewer),
                        seat: viewer as u32,
                        dec_idx: u64::from(child.mask_step),
                    },
                    ObsMode::NativePlayerView => MaskKey::default(),
                };
                let enc = encode_packed(
                    &self.schema,
                    &self.vocab,
                    &self.obs_mode,
                    &DecisionView {
                        st: &child.st,
                        spec: &child.spec,
                        ext: &child.ext,
                        viewer,
                        map: &map,
                        key,
                        dec_idx: child.decision_index,
                    },
                    &mut ctx.scratch,
                    &mut ctx.slab,
                );
                obs = Some((viewer, ctx_id, enc));
            }
            child.map = OnceLock::from(map);
        }
        ChildOut {
            node: Arc::new(child),
            rec,
            srec,
            decision,
            obs,
        }
    }
}

type Caught<T> = std::thread::Result<T>;

/// A batch of indexed work that any number of participants drain together.
trait Task: Send + Sync {
    fn work(&self);
}

/// Indexed work plus a pool of per-participant contexts `C`: each participant
/// takes one context (`id` = take order) for the whole round and returns it.
struct Indexed<T, C, F> {
    n: usize,
    chunk: usize,
    next: AtomicUsize,
    f: F,
    out: Mutex<Vec<(usize, Caught<T>)>>,
    free: Mutex<Vec<C>>,
    next_ctx: AtomicUsize,
    used: Mutex<Vec<(usize, C)>>,
}

impl<T, C: Default, F: Fn(usize, &mut C, usize) -> T> Indexed<T, C, F> {
    fn take_ctx(&self) -> (usize, C) {
        let ctx = self
            .free
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop()
            .unwrap_or_default();
        (self.next_ctx.fetch_add(1, Ordering::Relaxed), ctx)
    }

    /// Contexts in id order.
    fn take_ctxs(&self) -> Vec<C> {
        let mut used = std::mem::take(&mut *self.used.lock().unwrap_or_else(PoisonError::into_inner));
        used.sort_unstable_by_key(|&(id, _)| id);
        used.into_iter().map(|(_, c)| c).collect()
    }
}

impl<T: Send, C: Default + Send, F: Fn(usize, &mut C, usize) -> T + Send + Sync> Task
    for Indexed<T, C, F>
{
    fn work(&self) {
        let (id, mut ctx) = self.take_ctx();
        let mut local = Vec::new();
        loop {
            let lo = self.next.fetch_add(self.chunk, Ordering::Relaxed);
            if lo >= self.n {
                break;
            }
            for i in lo..(lo + self.chunk).min(self.n) {
                local.push((i, catch_unwind(AssertUnwindSafe(|| (self.f)(i, &mut ctx, id)))));
            }
        }
        self.out
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(local);
        self.used
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((id, ctx));
    }
}

struct Job {
    task: Arc<dyn Task>,
    done: Sender<()>,
}

fn worker_main(rx: Receiver<Job>) {
    while let Ok(Job { task, done }) = rx.recv() {
        task.work();
        drop(task);
        let _ = done.send(());
    }
}

/// Persistent helper threads; dropping closes their queues and joins them.
struct Workers {
    txs: Vec<Sender<Job>>,
    handles: Vec<JoinHandle<()>>,
}

impl Workers {
    fn spawn(n: usize) -> Result<Self, EnvError> {
        let mut workers = Self {
            txs: Vec::with_capacity(n),
            handles: Vec::with_capacity(n),
        };
        for w in 0..n {
            let (tx, rx) = channel();
            let handle = std::thread::Builder::new()
                .name(format!("prizeline-search-{w}"))
                .spawn(move || worker_main(rx))
                .map_err(|_| EnvError::InvalidArg("failed to spawn worker thread"))?;
            workers.txs.push(tx);
            workers.handles.push(handle);
        }
        Ok(workers)
    }

    /// `f(i, ctx, ctx_id)` for `i` in `0..n`, results in index order. Each
    /// participant runs its items with one context taken from `ctxs` (or a
    /// default one); the contexts come back indexed by `ctx_id`. Each call's
    /// panic is caught so the caller can report outcomes in input order
    /// regardless of which thread ran them.
    fn run<T, C, F>(&self, n: usize, mut ctxs: Vec<C>, f: F) -> (Vec<Caught<T>>, Vec<C>)
    where
        T: Send + 'static,
        C: Default + Send + 'static,
        F: Fn(usize, &mut C, usize) -> T + Send + Sync + 'static,
    {
        if self.txs.is_empty() || n < PAR_MIN {
            let mut ctx = ctxs.pop().unwrap_or_default();
            let out = (0..n)
                .map(|i| catch_unwind(AssertUnwindSafe(|| f(i, &mut ctx, 0))))
                .collect();
            return (out, vec![ctx]);
        }
        let participants = self.txs.len() + 1;
        let task = Arc::new(Indexed {
            n,
            chunk: (n / (participants * 4)).max(1),
            next: AtomicUsize::new(0),
            f,
            out: Mutex::new(Vec::with_capacity(n)),
            free: Mutex::new(ctxs),
            next_ctx: AtomicUsize::new(0),
            used: Mutex::new(Vec::with_capacity(participants)),
        });
        let (done, finished) = channel();
        let mut sent = 0;
        for tx in &self.txs {
            let job = Job {
                task: Arc::clone(&task) as Arc<dyn Task>,
                done: done.clone(),
            };
            if tx.send(job).is_ok() {
                sent += 1;
            }
        }
        drop(done);
        task.work();
        for _ in 0..sent {
            // A worker that died dropped its `done`; the length check reports it.
            if finished.recv().is_err() {
                break;
            }
        }
        let mut out = std::mem::take(&mut *task.out.lock().unwrap_or_else(PoisonError::into_inner));
        assert_eq!(out.len(), n, "search worker exited mid-batch");
        out.sort_unstable_by_key(|&(i, _)| i);
        (out.into_iter().map(|(_, r)| r).collect(), task.take_ctxs())
    }
}

impl Drop for Workers {
    fn drop(&mut self) {
        self.txs.clear();
        for h in self.handles.drain(..) {
            let _ = h.join();
        }
    }
}

/// Node arena + encoder for search.
pub struct SearchPool {
    // A Weak keeps the address unique even if the actor was dropped.
    checked_source: Weak<crate::pool::Shared>,
    cards: CardCatalog,
    shared: Arc<Shared>,
    nodes: HashMap<i64, Arc<Node>>,
    ctx_nodes: BTreeMap<u32, Vec<i64>>,
    next_id: i64,
    workers: Workers,
    /// Encode contexts reused across `step_many` rounds.
    ctxs: Vec<EncodeCtx>,
}

impl SearchPool {
    /// Single-threaded pool (`threads = 1`).
    pub fn new(
        cards: CardPool,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        adapter: ActionAdapter,
        obs_mode: ObsMode,
    ) -> Result<Self, EnvError> {
        Self::new_with_threads(cards, schema, vocab, adapter, obs_mode, 1)
    }

    /// Pool whose `step_many` runs on `threads` threads (the caller plus
    /// `threads - 1` persistent workers). Output does not depend on `threads`.
    pub fn new_with_threads(
        cards: CardPool,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        adapter: ActionAdapter,
        obs_mode: ObsMode,
        threads: usize,
    ) -> Result<Self, EnvError> {
        Self::new_versioned(cards, schema, vocab, adapter, obs_mode, threads, SimulationVersion::Legacy)
    }

    pub fn new_versioned(
        cards: impl Into<CardCatalog>,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        adapter: ActionAdapter,
        obs_mode: ObsMode,
        threads: usize,
        version: impl Into<SearchVersion>,
    ) -> Result<Self, EnvError> {
        if threads == 0 || threads > MAX_SEARCH_THREADS {
            return Err(EnvError::InvalidArg("threads must be in 1..=MAX_SEARCH_THREADS"));
        }
        let cards = cards.into();
        let vocab = vocab.validated(cards.card_defs().len())?;
        let version = version.into();
        let shared = Arc::new(Shared {
            version,
            schema: ResolvedSchema::new(schema, version.simulation())?,
            vocab,
            adapter,
            obs_mode,
        });
        Ok(Self {
            checked_source: Weak::new(),
            cards,
            shared,
            nodes: HashMap::new(),
            ctx_nodes: BTreeMap::new(),
            next_id: 1,
            workers: Workers::spawn(threads - 1)?,
            ctxs: Vec::new(),
        })
    }

    /// Threads participating in `step_many` (including the caller).
    pub fn threads(&self) -> usize {
        self.workers.txs.len() + 1
    }

    pub fn version(&self) -> SimulationVersion {
        self.shared.schema.version
    }

    pub fn search_version(&self) -> SearchVersion {
        self.shared.version
    }

    pub fn catalog(&self) -> &CardCatalog {
        &self.cards
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn insert(&mut self, node: Arc<Node>) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        self.ctx_nodes.entry(node.ctx).or_default().push(id);
        self.nodes.insert(id, node);
        id
    }

    fn node(&self, id: i64) -> Result<&Node, EnvError> {
        self.nodes
            .get(&id)
            .map(Arc::as_ref)
            .ok_or(EnvError::InvalidArg("unknown node id"))
    }

    /// Insert an arbitrary root (e.g. from a replay or a test harness).
    pub fn insert_root(
        &mut self,
        ctx: u32,
        state: MatchState,
        spec: Arc<MatchSpec>,
        deck_ext_ids: [i32; MAX_CARDS],
        adapter_state: AdapterState,
    ) -> i64 {
        self.insert_root_at(ctx, state, spec, deck_ext_ids, adapter_state, None)
    }

    /// Supply the episode's action count when it is known to the caller.
    pub fn insert_root_at(
        &mut self,
        ctx: u32,
        state: MatchState,
        spec: Arc<MatchSpec>,
        deck_ext_ids: [i32; MAX_CARDS],
        adapter_state: AdapterState,
        decision_index: Option<u32>,
    ) -> i64 {
        // Vec forks already carry the configured spec. Live roots and synthetic
        // callers may pass an ordinary spec, whose immutable rules can be shared.
        let spec = if self.version() == SimulationVersion::V2
            && spec.simulation_version() == SimulationVersion::Legacy
        {
            Arc::new(self.version().configure((*spec).clone()))
        } else {
            spec
        };
        let (decision_index, mask_step) = match self.shared.version {
            SearchVersion::Legacy => (Some(0), 0),
            SearchVersion::LegacyEpisodeClock => (decision_index, 0),
            SearchVersion::V2 => (decision_index, decision_index.unwrap_or_default()),
        };
        self.insert(Arc::new(Node {
            ctx,
            st: state,
            spec,
            ext: Arc::new(deck_ext_ids),
            adapter_state,
            decision_index,
            mask_step,
            map: OnceLock::new(),
        }))
    }

    /// Fork a root from a vec-env slot (its group must be `Idle`).
    pub fn fork_from_slot(
        &mut self,
        pool: &VecEnvPool,
        slot: usize,
        ctx: u32,
    ) -> Result<i64, EnvError> {
        if pool.version() != self.version() {
            return Err(EnvError::InvalidArg("simulation version mismatch"));
        }
        if self.shared.version != SearchVersion::Legacy
            && self.checked_source.as_ptr() != Arc::as_ptr(&pool.shared)
        {
            // Ditto requests an unmasked root (its actor masks once in the
            // consumer) and already-masked search children.
            let masks_match = self.shared.obs_mode == pool.config().obs_mode
                || matches!((pool.config().obs_mode, self.shared.obs_mode),
                    (ObsMode::NativePlayerView, ObsMode::ServedLiveMasked(_)));
            if !masks_match || self.shared.adapter != pool.config().adapter
                || &self.shared.schema.desc != pool.schema()
                || &self.shared.vocab != pool.vocab()
                || !self.cards.compatible(pool.catalog())
            {
                return Err(EnvError::InvalidArg("incompatible search and actor pools"));
            }
            self.checked_source = Arc::downgrade(&pool.shared);
        }
        let snap = pool.snapshot_slot(slot)?;
        Ok(self.insert_root_at(
            ctx, snap.state, snap.spec, *snap.deck_ext_ids, snap.adapter_state, Some(snap.decisions),
        ))
    }

    /// Reconstruct a settled live main-phase world (`decks_def` = both seats'
    /// definition ids in `MatchSpec` order) and insert it as a root.
    pub fn begin_live_main(
        &mut self,
        ctx: u32,
        decks_def: &[u16],
        snapshot: &SettledMainSnapshot<'_>,
    ) -> Result<i64, EnvError> {
        let spec = Arc::new(self.version().configure(self.cards.match_spec(decks_def)?));
        let (st, ext) = MatchState::from_settled_main_snapshot(&spec, snapshot)
            .map_err(EnvError::Invariant)?;
        Ok(self.insert_root(ctx, st, spec, ext, AdapterState::Idle))
    }

    /// Reconstruct a root with public KO causes and traits from live play.
    pub fn begin_live_main_with_history(
        &mut self,
        ctx: u32,
        decks_def: &[u16],
        snapshot: &SettledMainSnapshot<'_>,
        history: SettledMainHistory,
    ) -> Result<i64, EnvError> {
        let spec = Arc::new(self.version().configure(self.cards.match_spec(decks_def)?));
        let (st, ext) = MatchState::from_settled_main_snapshot_with_history(&spec, snapshot, history)
            .map_err(EnvError::Invariant)?;
        Ok(self.insert_root(ctx, st, spec, ext, AdapterState::Idle))
    }

    /// Drop every node of `ctx`; returns how many were freed.
    pub fn end_context(&mut self, ctx: u32) -> usize {
        let ids = self.ctx_nodes.remove(&ctx).unwrap_or_default();
        for id in &ids {
            self.nodes.remove(id);
        }
        ids.len()
    }

    /// Read-only node state.
    pub fn node_state(&self, id: i64) -> Result<&MatchState, EnvError> {
        Ok(&self.node(id)?.st)
    }

    pub fn node_spec(&self, id: i64) -> Result<&Arc<MatchSpec>, EnvError> {
        Ok(&self.node(id)?.spec)
    }

    /// Mark up to one unrevealed hand copy of `seat` on `id` for each entry in `card_defs`
    /// as publicly revealed so `honest=true` PIMC resampling pins them in `seat`'s hand.
    /// Returns the number of copies newly marked.
    pub fn mark_revealed_hand(
        &mut self,
        id: i64,
        seat: Seat,
        card_defs: &[prizeline_core::CardDefId],
    ) -> Result<usize, EnvError> {
        let node = self
            .nodes
            .get_mut(&id)
            .ok_or(EnvError::InvalidArg("unknown node id"))?;
        let inner = Arc::make_mut(node);
        Ok(inner.st.mark_revealed_hand(&inner.spec, seat, card_defs))
    }

    pub fn terminal_reason(&self, id: i64) -> Result<crate::TerminalReason, EnvError> {
        Ok(self.node(id)?.st.outcome().map_or(crate::TerminalReason::Ongoing, Into::into))
    }

    /// Adapter column map at a decision node (empty for terminal nodes).
    pub fn get_legal_actions(&self, id: i64) -> Result<ActionMap, EnvError> {
        Ok(self.shared.map_of(self.node(id)?).clone())
    }

    /// Legal columns using the same visible rows and external ids as the encoder.
    pub fn legal_options(&self, id: i64) -> Result<Vec<crate::obs::LegalOption>, EnvError> {
        let n = self.node(id)?;
        let view = DecisionView {
            st: &n.st,
            spec: &n.spec,
            ext: &n.ext,
            viewer: n.st.chooser(),
            map: self.shared.map_of(n),
            key: MaskKey::default(),
            dec_idx: n.decision_index,
        };
        Ok(crate::obs::legal_options(&self.shared.schema.desc, &self.shared.vocab, &view))
    }

    /// Step `node_ids[i]` by column `actions[i]` (`-1` = no action) into new child
    /// nodes. Inputs are fully validated before any child is created; the first
    /// failing entry in input order determines the error, and on any error
    /// (including `BufferTooSmall`) no node is inserted.
    pub fn step_many(
        &mut self,
        node_ids: &[i64],
        actions: &[i32],
        honest: &[bool],
        nonces: &[u64],
        out_view: Option<&mut OutView<'_>>,
    ) -> Result<Vec<SearchRecord>, EnvError> {
        let n = node_ids.len();
        if actions.len() != n || honest.len() != n || nonces.len() != n {
            return Err(EnvError::InvalidArg("step_many input lengths differ"));
        }

        // Validate: distinct parents (up to the first unknown id) share one cached map.
        // Few distinct parents (the PIMC common case) resolve by linear scan;
        // the hash index is only built past `SCAN_MAX`.
        const SCAN_MAX: usize = 16;
        let mut parents: Vec<Arc<Node>> = Vec::new();
        let mut parent_ids: Vec<i64> = Vec::new();
        let mut parent_of: HashMap<i64, usize> = HashMap::new();
        let mut parent_idx = Vec::with_capacity(n);
        let mut unknown = false;
        for id in node_ids {
            let found = if parent_ids.len() <= SCAN_MAX {
                parent_ids.iter().position(|p| p == id)
            } else {
                parent_of.get(id).copied()
            };
            let k = match found {
                Some(k) => k,
                None => {
                    let Some(p) = self.nodes.get(id) else {
                        unknown = true;
                        break;
                    };
                    parents.push(Arc::clone(p));
                    parent_ids.push(*id);
                    let k = parent_ids.len() - 1;
                    if parent_ids.len() > SCAN_MAX {
                        if parent_of.is_empty() {
                            parent_of.extend(parent_ids.iter().enumerate().map(|(k, &id)| (id, k)));
                        } else {
                            parent_of.insert(*id, k);
                        }
                    }
                    k
                }
            };
            parent_idx.push(k);
        }
        let parents = Arc::new(parents);
        // Children cache their map at creation; only roots are still unset.
        let pending: Arc<Vec<usize>> = Arc::new(
            (0..parents.len())
                .filter(|&k| parents[k].map.get().is_none())
                .collect(),
        );
        let mut panics: Vec<Option<_>> = (0..parents.len()).map(|_| None).collect();
        if !pending.is_empty() {
            let (shared, parents, todo) = (
                Arc::clone(&self.shared),
                Arc::clone(&parents),
                Arc::clone(&pending),
            );
            let (results, _) = self.workers.run(pending.len(), Vec::<()>::new(), move |j, _, _| {
                shared.map_of(&parents[todo[j]]);
            });
            for (&k, r) in pending.iter().zip(results) {
                panics[k] = r.err();
            }
        }
        let mut choices = Vec::with_capacity(n);
        for (i, &k) in parent_idx.iter().enumerate() {
            if let Some(payload) = panics[k].take() {
                resume_unwind(payload);
            }
            let map = parents[k].map.get().expect("parent map computed");
            let a = actions[i];
            if a < -1 || (a >= 0 && a as usize >= map.visible_count()) {
                return Err(EnvError::InvalidAction { slot: i, action: a });
            }
            choices.push((a >= 0).then(|| map.resolve(a).expect("validated column")));
        }
        if unknown {
            return Err(EnvError::InvalidArg("unknown node id"));
        }

        // Compute every child (pure per entry, any thread).
        let items: Vec<StepItem> = (0..n)
            .map(|i| StepItem {
                parent: Arc::clone(&parents[parent_idx[i]]),
                choice: choices[i],
                honest: honest[i],
                nonce: nonces[i],
            })
            .collect();
        drop(parents);
        let encode = out_view.is_some();
        let mut ctxs = std::mem::take(&mut self.ctxs);
        for c in &mut ctxs {
            c.slab.clear();
        }
        let (mut children, ctxs): (Vec<ChildOut>, Vec<EncodeCtx>) = {
            let (shared, items) = (Arc::clone(&self.shared), Arc::new(items));
            let (results, ctxs) = self.workers.run(n, ctxs, move |i, ctx, id| {
                shared.step_child(&items[i], encode, ctx, id)
            });
            let children = results
                .into_iter()
                .map(|r| r.unwrap_or_else(|payload| resume_unwind(payload)))
                .collect();
            (children, ctxs)
        };

        // Commit in input order.
        for (row, c) in children.iter_mut().filter(|c| c.decision).enumerate() {
            c.rec.batch_row = row as i32;
        }
        if let Some(out) = out_view {
            let slot_records: Vec<SlotRecord> = children.iter().map(|c| c.srec).collect();
            let active: Vec<ActiveEntry<'_>> = children
                .iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    c.obs.as_ref().map(|(seat, ctx, obs)| ActiveEntry {
                        local: i,
                        global: i,
                        seat: *seat,
                        obs: ObsSrc::Packed(obs, &ctxs[*ctx].slab),
                        priv_bags: None,
                    })
                })
                .collect();
            let assembled = assemble(&self.shared.schema, &slot_records, &active, out);
            drop(active);
            self.ctxs = ctxs;
            assembled?;
        } else {
            self.ctxs = ctxs;
        }
        Ok(children
            .into_iter()
            .map(|c| SearchRecord {
                child_id: self.insert(c.node),
                ..c.rec
            })
            .collect())
    }
}
