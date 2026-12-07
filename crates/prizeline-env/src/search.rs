//! `SearchPool`: opaque `node_id: i64` arena grouped by `ctx: u32` for CRN-PIMC
//! and multi-step rollouts.
//!
//! `step_many` never mutates its input nodes: each entry clones its node,
//! optionally resamples the chooser's hidden information (`honest = true`),
//! applies one adapter column, resolves chance nodes with per-node CRN nonces,
//! and stores the result as a new child node. Sibling candidates sharing a nonce
//! experience identical chance draws.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use prizeline_core::{
    MAX_CARDS, MatchSpec, MatchState, Phase, RngDomain, SettledMainHistory, SettledMainSnapshot, StepOutcome,
    keyed_u64,
};

use crate::adapter::{ActionAdapter, ActionMap, AdapterState};
use crate::obs::{
    ActiveEntry, DecisionView, EncodedObs, MaskKey, ObsMode, OutView, SlotRecord, assemble,
    encode_decision,
};
use crate::pool::VecEnvPool;
use crate::schema::{ResolvedSchema, SchemaDescriptor};
use crate::vocab::VocabRemap;
use crate::{CardPool, EnvError};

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

struct Node {
    ctx: u32,
    st: MatchState,
    spec: Arc<MatchSpec>,
    ext: Arc<[i32; MAX_CARDS]>,
    adapter_state: AdapterState,
    rollout_step: u32,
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

/// Node arena + encoder for search.
pub struct SearchPool {
    cards: CardPool,
    schema: ResolvedSchema,
    vocab: VocabRemap,
    adapter: ActionAdapter,
    obs_mode: ObsMode,
    nodes: HashMap<i64, Node>,
    ctx_nodes: BTreeMap<u32, Vec<i64>>,
    next_id: i64,
}

impl SearchPool {
    pub fn new(
        cards: CardPool,
        schema: SchemaDescriptor,
        vocab: VocabRemap,
        adapter: ActionAdapter,
        obs_mode: ObsMode,
    ) -> Result<Self, EnvError> {
        let vocab = vocab.validated(cards.card_defs.len())?;
        Ok(Self {
            cards,
            schema: ResolvedSchema::new(schema)?,
            vocab,
            adapter,
            obs_mode,
            nodes: HashMap::new(),
            ctx_nodes: BTreeMap::new(),
            next_id: 1,
        })
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn insert(&mut self, node: Node) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        self.ctx_nodes.entry(node.ctx).or_default().push(id);
        self.nodes.insert(id, node);
        id
    }

    fn node(&self, id: i64) -> Result<&Node, EnvError> {
        self.nodes.get(&id).ok_or(EnvError::InvalidArg("unknown node id"))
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
        self.insert(Node {
            ctx,
            st: state,
            spec,
            ext: Arc::new(deck_ext_ids),
            adapter_state,
            rollout_step: 0,
        })
    }

    /// Fork a root from a vec-env slot (its group must be `Idle`).
    pub fn fork_from_slot(
        &mut self,
        pool: &VecEnvPool,
        slot: usize,
        ctx: u32,
    ) -> Result<i64, EnvError> {
        let snap = pool.snapshot_slot(slot)?;
        Ok(self.insert_root(ctx, snap.state, snap.spec, *snap.deck_ext_ids, snap.adapter_state))
    }

    /// Reconstruct a settled live main-phase world (`decks_def` = both seats'
    /// definition ids in `MatchSpec` order) and insert it as a root.
    pub fn begin_live_main(
        &mut self,
        ctx: u32,
        decks_def: &[u16],
        snapshot: &SettledMainSnapshot<'_>,
    ) -> Result<i64, EnvError> {
        let spec = Arc::new(self.cards.match_spec(decks_def)?);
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
        let spec = Arc::new(self.cards.match_spec(decks_def)?);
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

    /// Adapter column map at a decision node (empty for terminal nodes).
    pub fn get_legal_actions(&self, id: i64) -> Result<ActionMap, EnvError> {
        let n = self.node(id)?;
        if !is_decision(&n.st) {
            return Ok(ActionMap::default());
        }
        Ok(self.adapter.build_map_for_state(
            n.adapter_state,
            &n.st,
            &n.spec,
            &n.st.legal_actions(&n.spec),
        ))
    }

    /// Legal columns using the same visible rows and external ids as the encoder.
    pub fn legal_options(&self, id: i64) -> Result<Vec<crate::obs::LegalOption>, EnvError> {
        let n = self.node(id)?;
        let map = self.get_legal_actions(id)?;
        let view = DecisionView {
            st: &n.st,
            spec: &n.spec,
            ext: &n.ext,
            viewer: n.st.chooser(),
            map: &map,
            key: MaskKey::default(),
            dec_idx: n.rollout_step,
        };
        Ok(crate::obs::legal_options(&self.schema.desc, &self.vocab, &view))
    }

    /// Step `node_ids[i]` by column `actions[i]` (`-1` = no action) into new child
    /// nodes. Inputs are fully validated before any child is created.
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
        let mut maps = Vec::with_capacity(n);
        for (i, (&id, &a)) in node_ids.iter().zip(actions).enumerate() {
            let map = self.get_legal_actions(id)?;
            if a < -1 || (a >= 0 && a as usize >= map.visible_count()) {
                return Err(EnvError::InvalidAction { slot: i, action: a });
            }
            maps.push(map);
        }

        let mut children = Vec::with_capacity(n);
        for i in 0..n {
            let parent = self.node(node_ids[i])?;
            let spec = Arc::clone(&parent.spec);
            let mut st = if honest[i] && is_decision(&parent.st) {
                parent
                    .st
                    .clone_with_permuted_hidden(&spec, parent.st.chooser(), nonces[i])
            } else {
                parent.st.snapshot()
            };
            let mut adapter_state = parent.adapter_state;
            if actions[i] >= 0 {
                let choice = maps[i].resolve(actions[i]).expect("validated column");
                if let Some(mut out) = self.adapter.apply(&mut adapter_state, &mut st, &spec, choice)
                {
                    let mut k = 0u32;
                    while let StepOutcome::Chance { .. } = out {
                        out = st
                            .sample_chance_with_nonce(&spec, crn_subnonce(nonces[i], k))
                            .expect("chance resolution exhausted a kernel resource")
                            .1;
                        k += 1;
                    }
                }
            }
            children.push(Node {
                ctx: parent.ctx,
                st,
                spec,
                ext: Arc::clone(&parent.ext),
                adapter_state,
                rollout_step: parent.rollout_step + 1,
            });
        }

        let mut records = Vec::with_capacity(n);
        let mut slot_records = Vec::with_capacity(n);
        let mut encoded: Vec<(usize, prizeline_core::Seat, EncodedObs)> = Vec::new();
        let mut batch_row = 0i32;
        for (i, child) in children.iter().enumerate() {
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
                decision_index: child.rollout_step as i32,
                ..SlotRecord::default()
            };
            if let Some(outcome) = child.st.outcome() {
                rec.terminal = 1;
                rec.winner = match outcome {
                    prizeline_core::MatchOutcome::Winner(s) => s as i32,
                    _ => -1,
                };
                srec.terminal = 1;
                srec.winner = rec.winner;
            } else if is_decision(&child.st) {
                let viewer = child.st.chooser();
                let map = self.adapter.build_map_for_state(
                    child.adapter_state,
                    &child.st,
                    &child.spec,
                    &child.st.legal_actions(&child.spec),
                );
                rec.select_player = viewer as i32;
                rec.option_count = map.option_count() as i32;
                rec.can_submit = i32::from(map.can_submit());
                rec.batch_row = batch_row;
                batch_row += 1;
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
                if out_view.is_some() {
                    let key = match self.obs_mode {
                        // Public-only key: indistinguishable worlds share mask draws.
                        ObsMode::ServedLiveMasked(_) => MaskKey {
                            seed: child.st.player_view(&child.spec, viewer).infoset_hash(),
                            seat: viewer as u32,
                            dec_idx: u64::from(child.rollout_step),
                        },
                        ObsMode::NativePlayerView => MaskKey::default(),
                    };
                    let obs = encode_decision(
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
                            dec_idx: child.rollout_step,
                        },
                    );
                    encoded.push((i, viewer, obs));
                }
            }
            records.push(rec);
            slot_records.push(srec);
        }

        if let Some(out) = out_view {
            let active: Vec<ActiveEntry<'_>> = encoded
                .iter()
                .map(|(i, seat, obs)| ActiveEntry {
                    local: *i,
                    global: *i,
                    seat: *seat,
                    obs,
                    priv_bags: None,
                })
                .collect();
            assemble(&self.schema, &slot_records, &active, out)?;
        }

        for (rec, child) in records.iter_mut().zip(children) {
            rec.child_id = self.insert(child);
        }
        Ok(records)
    }
}
