//! Dual replay logs (seed + outcome) and branching `LineTree` rewind.
//!
//! A [`DualReplayLog`] stores every player action and every resolved chance
//! outcome, so one log supports two independent verifications:
//!
//! - **seed replay** re-samples every chance node from `(run_seed, episode_id)`
//!   and demands the sampled outcome equal the recorded one (strict determinism);
//! - **outcome replay** feeds the recorded outcome to `apply_chance` and never
//!   consults the coin-flip sampler.
//!
//! Outcome replay is only as RNG-independent as the kernel's chance boundary:
//! macro shuffles surface as single-outcome nodes whose permutation still
//! derives from `(run_seed, episode_id, rng_counter)`, so a change to the
//! shuffle derivation is caught by the final-hash check rather than survived.
//!
//! [`LineTree`] is a PGN-style variation tree over full-state snapshots with
//! common-random-number (`SameFuture`) or re-seeded (`Reroll`) branching and an
//! explicit analysis-mode gate on rewinds that cross a reveal of hidden cards.

use crate::engine::StepError;
use crate::spec::MatchSpec;
use crate::state::{FnvHasher, MatchState, NONE_U8, REVEAL_P0, REVEAL_P1, REVEAL_PUBLIC, Zone};
use crate::view::{Action, PlayerView};
use crate::{ChanceSpec, RulesetVersion, Seat, StepOutcome};
use std::hash::Hash;

/// Version stamped into every recorded [`ReplayHeader`].
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReplayHeader {
    pub engine_version: &'static str,
    pub ruleset: RulesetVersion,
    pub spec_fingerprint: u64,
    pub run_seed: u64,
    pub episode_id: u64,
    pub first_seat: Seat,
}

fn spec_fingerprint(spec: &MatchSpec) -> u64 {
    let mut h = FnvHasher::new();
    spec.predicates.hash(&mut h);
    spec.format.hash(&mut h);
    spec.card_defs.hash(&mut h);
    spec.card_to_def[..spec.card_count as usize].hash(&mut h);
    for program in spec.programs() {
        program.any_preconditions.hash(&mut h);
        program.preconditions.hash(&mut h);
        program.instrs.hash(&mut h);
        program.max_fuel.hash(&mut h);
        program.op_mask.hash(&mut h);
    }
    h.finish()
}

impl ReplayHeader {
    fn verify(&self, spec: &MatchSpec) -> Result<(), ReplayError> {
        if self.ruleset != spec.format.ruleset {
            return Err(ReplayError::RulesetMismatch {
                recorded: self.ruleset,
                spec: spec.format.ruleset,
            });
        }
        if self.spec_fingerprint != spec_fingerprint(spec) {
            return Err(ReplayError::SpecMismatch);
        }
        Ok(())
    }
}

/// One kernel boundary crossing: a player decision or a resolved chance node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReplayEvent {
    Action(Action),
    Chance { spec: ChanceSpec, outcome: u16 },
}

/// Which canonical hash a final-state check compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HashKind {
    /// `canonical_hash(spec, true)`: includes seed, episode, and RNG counter.
    Full,
    /// `canonical_hash(spec, false)`: game position only.
    Strategic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayError {
    SpecMismatch,
    /// Seed replay is only defined against the engine build that recorded the log.
    EngineVersionMismatch {
        recorded: &'static str,
        current: &'static str,
    },
    RulesetMismatch {
        recorded: RulesetVersion,
        spec: RulesetVersion,
    },
    /// The recorded event kind does not fit the live kernel boundary.
    BoundaryMismatch {
        index: usize,
        event: ReplayEvent,
        live: StepOutcome,
    },
    ChanceSpecMismatch {
        index: usize,
        recorded: ChanceSpec,
        live: ChanceSpec,
    },
    /// Seed replay sampled a different outcome than the log recorded.
    ChanceOutcomeMismatch {
        index: usize,
        recorded: u16,
        sampled: u16,
    },
    /// The kernel rejected event `index`.
    Step {
        index: usize,
        error: StepError,
    },
    FinalHashMismatch {
        kind: HashKind,
        recorded: u64,
        replayed: u64,
    },
    /// A recording policy was asked to choose from an empty legal-action list.
    NoLegalActions {
        index: usize,
    },
    UnknownNode(usize),
    /// The kernel rejected a branch from `parent`.
    Branch {
        parent: usize,
        error: StepError,
    },
    /// Branching from `parent` would use hidden information revealed further
    /// down the tree; only allowed with `analysis_mode = true`.
    RevealBoundary {
        parent: usize,
    },
}

impl core::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SpecMismatch => write!(f, "replay specification fingerprint mismatch"),
            Self::EngineVersionMismatch { recorded, current } => {
                write!(f, "seed replay needs engine {recorded}, running {current}")
            }
            Self::RulesetMismatch { recorded, spec } => {
                write!(
                    f,
                    "log ruleset {recorded:?} differs from spec ruleset {spec:?}"
                )
            }
            Self::BoundaryMismatch { index, event, live } => {
                write!(
                    f,
                    "event {index} ({event:?}) does not fit live boundary {live:?}"
                )
            }
            Self::ChanceSpecMismatch {
                index,
                recorded,
                live,
            } => write!(
                f,
                "event {index}: recorded chance {recorded:?}, live chance {live:?}"
            ),
            Self::ChanceOutcomeMismatch {
                index,
                recorded,
                sampled,
            } => write!(
                f,
                "event {index}: recorded outcome {recorded}, seed sampled {sampled}"
            ),
            Self::Step { index, error } => write!(f, "event {index} rejected: {error:?}"),
            Self::FinalHashMismatch {
                kind,
                recorded,
                replayed,
            } => write!(
                f,
                "final {kind:?} hash {replayed:#018x} differs from recorded {recorded:#018x}"
            ),
            Self::NoLegalActions { index } => {
                write!(f, "decision before event {index} has no legal actions")
            }
            Self::UnknownNode(id) => write!(f, "unknown line node {id}"),
            Self::Branch { parent, error } => {
                write!(f, "branch from node {parent} rejected: {error:?}")
            }
            Self::RevealBoundary { parent } => write!(
                f,
                "branch from node {parent} crosses a reveal boundary outside analysis mode"
            ),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Steps a live match while capturing its event stream.
#[derive(Debug, Clone)]
pub struct ReplayRecorder {
    header: ReplayHeader,
    events: Vec<ReplayEvent>,
    state: MatchState,
    pending: StepOutcome,
}

impl ReplayRecorder {
    /// Start a fresh match and advance it to its first boundary (the opening deal).
    pub fn new(spec: &MatchSpec, run_seed: u64, episode_id: u64, first_seat: Seat) -> Self {
        let mut state = MatchState::new_initial(spec, run_seed, episode_id, first_seat);
        let pending = state.advance(spec);
        Self {
            header: ReplayHeader {
                engine_version: ENGINE_VERSION,
                ruleset: spec.format.ruleset,
                spec_fingerprint: spec_fingerprint(spec),
                run_seed,
                episode_id,
                first_seat,
            },
            events: Vec::new(),
            state,
            pending,
        }
    }

    pub fn state(&self) -> &MatchState {
        &self.state
    }

    /// The boundary the match is currently waiting at.
    pub fn pending(&self) -> StepOutcome {
        self.pending
    }

    pub fn events(&self) -> &[ReplayEvent] {
        &self.events
    }

    pub fn apply_action(
        &mut self,
        spec: &MatchSpec,
        action: Action,
    ) -> Result<StepOutcome, StepError> {
        self.pending = self.state.apply_action(spec, action)?;
        self.events.push(ReplayEvent::Action(action));
        Ok(self.pending)
    }

    /// Resolve the pending chance node from the match's own RNG stream.
    pub fn sample_chance(&mut self, spec: &MatchSpec) -> Result<(u16, StepOutcome), StepError> {
        let chance = self.pending_chance()?;
        let (outcome, next) = self.state.sample_chance(spec)?;
        self.pending = next;
        self.events.push(ReplayEvent::Chance {
            spec: chance,
            outcome,
        });
        Ok((outcome, next))
    }

    /// Resolve the pending chance node with a forced outcome. A log containing an
    /// outcome the seed would not have sampled replays by outcomes only.
    pub fn apply_chance(
        &mut self,
        spec: &MatchSpec,
        outcome: u16,
    ) -> Result<StepOutcome, StepError> {
        let chance = self.pending_chance()?;
        self.pending = self.state.apply_chance(spec, outcome)?;
        self.events.push(ReplayEvent::Chance {
            spec: chance,
            outcome,
        });
        Ok(self.pending)
    }

    /// Snapshot the log so far; valid mid-match as a checkpoint.
    pub fn finish(&self, spec: &MatchSpec) -> DualReplayLog {
        DualReplayLog {
            header: self.header,
            events: self.events.clone(),
            final_full_hash: self.state.canonical_hash(spec, true),
            final_strategic_hash: self.state.canonical_hash(spec, false),
        }
    }

    fn pending_chance(&self) -> Result<ChanceSpec, StepError> {
        match self.pending {
            StepOutcome::Chance { spec, .. } => Ok(spec),
            StepOutcome::Decision { .. } => Err(StepError::NotAtChance),
            StepOutcome::Terminal { .. } => Err(StepError::MatchAlreadyTerminal),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChanceSource {
    Seed,
    RecordedOutcome,
}

/// Complete record of one match (or a prefix of one) under a fixed `MatchSpec`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DualReplayLog {
    pub header: ReplayHeader,
    pub events: Vec<ReplayEvent>,
    /// `canonical_hash(spec, true)` of the state after the last event.
    pub final_full_hash: u64,
    /// `canonical_hash(spec, false)` of the state after the last event.
    pub final_strategic_hash: u64,
}

impl DualReplayLog {
    /// Play a match to its terminal state (or `max_events`), sampling chance from
    /// the seed and asking `policy` at every decision. Returns the log and the
    /// state it ends in.
    pub fn record(
        spec: &MatchSpec,
        run_seed: u64,
        episode_id: u64,
        first_seat: Seat,
        max_events: usize,
        mut policy: impl FnMut(&PlayerView, &[Action]) -> Action,
    ) -> Result<(Self, MatchState), ReplayError> {
        let mut rec = ReplayRecorder::new(spec, run_seed, episode_id, first_seat);
        while rec.events.len() < max_events {
            let index = rec.events.len();
            match rec.pending {
                StepOutcome::Terminal { .. } => break,
                StepOutcome::Decision { chooser } => {
                    let view = rec.state.player_view(spec, chooser);
                    if view.legal_actions.is_empty() {
                        return Err(ReplayError::NoLegalActions { index });
                    }
                    let action = policy(&view, &view.legal_actions);
                    rec.apply_action(spec, action)
                        .map_err(|error| ReplayError::Step { index, error })?;
                }
                StepOutcome::Chance { .. } => {
                    rec.sample_chance(spec)
                        .map_err(|error| ReplayError::Step { index, error })?;
                }
            }
        }
        let log = rec.finish(spec);
        Ok((log, rec.state))
    }

    /// Re-run the match sampling every chance node from the recorded seed.
    /// Fails on the first sampled outcome that differs from the log, and on any
    /// final-hash difference.
    pub fn replay_by_seed(&self, spec: &MatchSpec) -> Result<MatchState, ReplayError> {
        if self.header.engine_version != ENGINE_VERSION {
            return Err(ReplayError::EngineVersionMismatch {
                recorded: self.header.engine_version,
                current: ENGINE_VERSION,
            });
        }
        let state = self.replay(spec, ChanceSource::Seed)?;
        self.verify_final(spec, &state, [HashKind::Full, HashKind::Strategic])?;
        Ok(state)
    }

    /// Re-run the match feeding every recorded chance outcome to `apply_chance`.
    /// Accepts logs from other engine versions; the final hashes decide.
    pub fn replay_by_outcomes(&self, spec: &MatchSpec) -> Result<MatchState, ReplayError> {
        let state = self.replay(spec, ChanceSource::RecordedOutcome)?;
        self.verify_final(spec, &state, [HashKind::Strategic, HashKind::Full])?;
        Ok(state)
    }

    fn replay(&self, spec: &MatchSpec, source: ChanceSource) -> Result<MatchState, ReplayError> {
        self.header.verify(spec)?;
        let mut state = MatchState::new_initial(
            spec,
            self.header.run_seed,
            self.header.episode_id,
            self.header.first_seat,
        );
        let mut live = state.advance(spec);
        for (index, &event) in self.events.iter().enumerate() {
            live = match (event, live) {
                (ReplayEvent::Action(action), StepOutcome::Decision { .. }) => state
                    .apply_action(spec, action)
                    .map_err(|error| ReplayError::Step { index, error })?,
                (
                    ReplayEvent::Chance {
                        spec: recorded,
                        outcome,
                    },
                    StepOutcome::Chance {
                        spec: live_chance, ..
                    },
                ) => {
                    if recorded != live_chance {
                        return Err(ReplayError::ChanceSpecMismatch {
                            index,
                            recorded,
                            live: live_chance,
                        });
                    }
                    match source {
                        ChanceSource::Seed => {
                            let (sampled, next) = state
                                .sample_chance(spec)
                                .map_err(|error| ReplayError::Step { index, error })?;
                            if sampled != outcome {
                                return Err(ReplayError::ChanceOutcomeMismatch {
                                    index,
                                    recorded: outcome,
                                    sampled,
                                });
                            }
                            next
                        }
                        ChanceSource::RecordedOutcome => state
                            .apply_chance(spec, outcome)
                            .map_err(|error| ReplayError::Step { index, error })?,
                    }
                }
                _ => return Err(ReplayError::BoundaryMismatch { index, event, live }),
            };
        }
        Ok(state)
    }

    fn verify_final(
        &self,
        spec: &MatchSpec,
        state: &MatchState,
        order: [HashKind; 2],
    ) -> Result<(), ReplayError> {
        for kind in order {
            let (recorded, replayed) = match kind {
                HashKind::Full => (self.final_full_hash, state.canonical_hash(spec, true)),
                HashKind::Strategic => {
                    (self.final_strategic_hash, state.canonical_hash(spec, false))
                }
            };
            if recorded != replayed {
                return Err(ReplayError::FinalHashMismatch {
                    kind,
                    recorded,
                    replayed,
                });
            }
        }
        Ok(())
    }
}

/// How a new branch relates to its parent's RNG stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BranchRngMode {
    /// Common random numbers: keep `run_seed` and `rng_counter`, so the n-th
    /// future coin flip or shuffle draw is the same on every sibling line.
    SameFuture,
    /// Re-seed the branch (and everything below it) with `new_seed`.
    Reroll { new_seed: u64 },
}

#[derive(Clone, PartialEq, Eq)]
pub struct LineNode {
    pub id: usize,
    pub parent: Option<usize>,
    /// Event that led here from `parent`; `None` only at the root.
    event: Option<ReplayEvent>,
    /// `canonical_hash(spec, true)` of `snapshot`.
    state_hash: u64,
    snapshot: MatchState,
    path_reveals: usize,
    private_search_decision: bool,
    /// True when this line was branched with hindsight: at creation its parent
    /// excluded a reveal elsewhere in the tree, or was itself flagged.
    pub crossed_reveal_boundary: bool,
    /// True when `event` made some seat learn a card it did not know before.
    pub reveals_hidden_info: bool,
    pub rng_mode: BranchRngMode,
}

impl core::fmt::Debug for LineNode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LineNode")
            .field("id", &self.id)
            .field("parent", &self.parent)
            .field("crossed_reveal_boundary", &self.crossed_reveal_boundary)
            .finish_non_exhaustive()
    }
}

impl LineNode {
    pub fn player_view(&self, spec: &MatchSpec, seat: Seat) -> PlayerView {
        self.snapshot.player_view(spec, seat)
    }

    pub fn analysis_snapshot(&self, analysis_mode: bool) -> Option<&MatchState> {
        analysis_mode.then_some(&self.snapshot)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectedEvent {
    Visible(ReplayEvent),
    ConcealedDecision,
}

/// PGN-style variation tree of full-state snapshots.
///
/// **Reveal boundary.** An event reveals hidden information when any seat learns
/// a card it did not know: a draw, the opening deal, taking a prize, a top-deck
/// peek, opening a deck-search view, a public reveal, or a card leaving a hand
/// face up. Extending a line with knowledge gained outside its prefix requires
/// analysis mode. Re-walking an existing blind line does not create a variation.
#[derive(Debug, Clone)]
pub struct LineTree {
    nodes: Vec<LineNode>,
    children: Vec<Vec<usize>>,
    cursor: usize,
    rewind_crossed_reveal: bool,
    total_reveals: usize,
}

impl LineTree {
    pub const ROOT: usize = 0;

    /// Root the tree at `root`, advanced to its next kernel boundary (a no-op for
    /// any state already waiting at a decision, chance node, or terminal).
    pub fn new(mut root: MatchState, spec: &MatchSpec) -> Self {
        root.advance(spec);
        Self {
            nodes: vec![LineNode {
                id: Self::ROOT,
                parent: None,
                event: None,
                state_hash: root.canonical_hash(spec, true),
                path_reveals: 0,
                private_search_decision: false,
                snapshot: root,
                crossed_reveal_boundary: false,
                reveals_hidden_info: false,
                rng_mode: BranchRngMode::SameFuture,
            }],
            children: vec![Vec::new()],
            cursor: Self::ROOT,
            rewind_crossed_reveal: false,
            total_reveals: 0,
        }
    }

    /// Lay a recorded log out as the tree's main line by outcome replay and
    /// verify the recording specification and both final hashes.
    pub fn from_log(log: &DualReplayLog, spec: &MatchSpec) -> Result<Self, ReplayError> {
        log.header.verify(spec)?;
        let root = MatchState::new_initial(
            spec,
            log.header.run_seed,
            log.header.episode_id,
            log.header.first_seat,
        );
        let mut tree = Self::new(root, spec);
        let mut tip = Self::ROOT;
        for (index, &event) in log.events.iter().enumerate() {
            tip = match event {
                ReplayEvent::Action(action) => {
                    tree.branch_action(tip, spec, action, BranchRngMode::SameFuture, false)?
                }
                ReplayEvent::Chance {
                    spec: recorded,
                    outcome,
                } => {
                    let id = tree.branch_chance(
                        tip,
                        spec,
                        Some(outcome),
                        BranchRngMode::SameFuture,
                        false,
                    )?;
                    if let Some(ReplayEvent::Chance { spec: live, .. }) = tree.nodes[id].event
                        && live != recorded
                    {
                        return Err(ReplayError::ChanceSpecMismatch {
                            index,
                            recorded,
                            live,
                        });
                    }
                    id
                }
            };
        }
        log.verify_final(
            spec,
            &tree.nodes[tip].snapshot,
            [HashKind::Full, HashKind::Strategic],
        )?;
        Ok(tree)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn node(&self, node_id: usize) -> Option<&LineNode> {
        self.nodes.get(node_id)
    }

    /// Node most recently created, revisited, or rewound to.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Child ids in creation order; empty for a leaf or an unknown id.
    pub fn children(&self, node_id: usize) -> &[usize] {
        self.children.get(node_id).map_or(&[], Vec::as_slice)
    }

    /// Node ids from the root down to `node_id` inclusive; empty for an unknown id.
    pub fn path_to(&self, node_id: usize) -> Vec<usize> {
        let mut path = Vec::new();
        let mut cur = self.nodes.get(node_id).map(|n| n.id);
        while let Some(id) = cur {
            path.push(id);
            cur = self.nodes[id].parent;
        }
        path.reverse();
        path
    }

    /// Redact concealed opposing selections at the time the decision was made.
    pub fn line_events(&self, node_id: usize, seat: Seat) -> Vec<ProjectedEvent> {
        self.path_to(node_id)
            .into_iter()
            .filter_map(|id| {
                let node = &self.nodes[id];
                let event = node.event?;
                let parent = &self.nodes[node.parent?];
                let concealed = parent.snapshot.chooser() != seat
                    && (node.private_search_decision || matches!(
                        event,
                        ReplayEvent::Action(
                            Action::SetupPlaceActive { .. }
                                | Action::SetupPlaceBench { .. }
                                | Action::ChooseCardDef { .. }
                        )
                    ));
                Some(if concealed {
                    ProjectedEvent::ConcealedDecision
                } else {
                    ProjectedEvent::Visible(event)
                })
            })
            .collect()
    }

    pub fn raw_line_events(&self, node_id: usize, analysis_mode: bool) -> Option<Vec<ReplayEvent>> {
        analysis_mode.then(|| {
            self.path_to(node_id)
                .into_iter()
                .filter_map(|id| self.nodes[id].event)
                .collect()
        })
    }

    /// Move to a node. Its state is accessible through the seat projection or analysis API.
    pub fn rewind_to(&mut self, node_id: usize) -> &LineNode {
        assert!(
            node_id < self.nodes.len(),
            "LineTree::rewind_to: unknown node {node_id}"
        );
        let source = self.path_to(self.cursor);
        let target = self.path_to(node_id);
        let sibling_jump = !source.starts_with(&target) && !target.starts_with(&source);
        self.rewind_crossed_reveal = self.reveal_between(node_id, self.cursor).is_some()
            || (sibling_jump && self.total_reveals > 0);
        self.cursor = node_id;
        &self.nodes[node_id]
    }

    /// Whether the latest `rewind_to` stepped back from a descendant past an
    /// event that revealed hidden information.
    pub fn last_rewind_crossed_reveal(&self) -> bool {
        self.rewind_crossed_reveal
    }

    /// The revealing node closest to `ancestor` on the path down to `descendant`
    /// (excluding `ancestor` itself); `None` if there is none or the two nodes
    /// are not on one line.
    pub fn reveal_between(&self, ancestor: usize, descendant: usize) -> Option<usize> {
        let mut found = None;
        let mut cur = descendant;
        while cur != ancestor {
            let node = self.nodes.get(cur)?;
            if node.reveals_hidden_info {
                found = Some(cur);
            }
            cur = node.parent?;
        }
        found
    }

    /// The earliest-created node below `node_id` whose event revealed hidden
    /// information, if the tree holds one.
    pub fn reveal_boundary_after(&self, node_id: usize) -> Option<usize> {
        let mut stack = self.children.get(node_id)?.clone();
        let mut first: Option<usize> = None;
        while let Some(id) = stack.pop() {
            if self.nodes[id].reveals_hidden_info {
                first = Some(first.map_or(id, |f| f.min(id)));
            }
            stack.extend_from_slice(&self.children[id]);
        }
        first
    }

    /// Whether a new branch from `parent_id` would be flagged
    /// `crossed_reveal_boundary` (and so need `analysis_mode`).
    pub fn would_cross_reveal_boundary(&self, parent_id: usize) -> bool {
        self.nodes
            .get(parent_id)
            .is_some_and(|n| n.crossed_reveal_boundary || n.path_reveals < self.total_reveals)
    }

    /// Add (or revisit) the variation playing `action` at `parent_id`.
    pub fn branch_action(
        &mut self,
        parent_id: usize,
        spec: &MatchSpec,
        action: Action,
        rng_mode: BranchRngMode,
        analysis_mode: bool,
    ) -> Result<usize, ReplayError> {
        let mut state = self.branch_base(parent_id, rng_mode)?;
        state
            .apply_action(spec, action)
            .map_err(|error| ReplayError::Branch {
                parent: parent_id,
                error,
            })?;
        self.insert(
            parent_id,
            spec,
            ReplayEvent::Action(action),
            state,
            rng_mode,
            analysis_mode,
        )
    }

    /// Add (or revisit) the variation resolving the chance node at `parent_id`:
    /// `Some(outcome)` forces that outcome, `None` samples it from the branch's
    /// RNG stream.
    pub fn branch_chance(
        &mut self,
        parent_id: usize,
        spec: &MatchSpec,
        outcome: Option<u16>,
        rng_mode: BranchRngMode,
        analysis_mode: bool,
    ) -> Result<usize, ReplayError> {
        let mut state = self.branch_base(parent_id, rng_mode)?;
        let reject = |error| ReplayError::Branch {
            parent: parent_id,
            error,
        };
        let chance = match state.advance(spec) {
            StepOutcome::Chance { spec, .. } => spec,
            StepOutcome::Decision { .. } => return Err(reject(StepError::NotAtChance)),
            StepOutcome::Terminal { .. } => return Err(reject(StepError::MatchAlreadyTerminal)),
        };
        let outcome = match outcome {
            Some(forced) => {
                state.apply_chance(spec, forced).map_err(reject)?;
                forced
            }
            None => state.sample_chance(spec).map_err(reject)?.0,
        };
        self.insert(
            parent_id,
            spec,
            ReplayEvent::Chance {
                spec: chance,
                outcome,
            },
            state,
            rng_mode,
            analysis_mode,
        )
    }

    fn branch_base(
        &self,
        parent_id: usize,
        rng_mode: BranchRngMode,
    ) -> Result<MatchState, ReplayError> {
        let parent = self
            .nodes
            .get(parent_id)
            .ok_or(ReplayError::UnknownNode(parent_id))?;
        let mut state = parent.snapshot.snapshot();
        if let BranchRngMode::Reroll { new_seed } = rng_mode {
            state.header.run_seed = new_seed;
        }
        Ok(state)
    }

    fn insert(
        &mut self,
        parent_id: usize,
        spec: &MatchSpec,
        event: ReplayEvent,
        state: MatchState,
        rng_mode: BranchRngMode,
        analysis_mode: bool,
    ) -> Result<usize, ReplayError> {
        let state_hash = state.canonical_hash(spec, true);
        let existing = self.children[parent_id].iter().copied().find(|&child| {
            let node = &self.nodes[child];
            node.event == Some(event) && node.state_hash == state_hash && node.snapshot == state
        });
        let crossed = match existing {
            Some(child) => self.nodes[child].crossed_reveal_boundary,
            None => self.would_cross_reveal_boundary(parent_id),
        };
        if crossed && !analysis_mode {
            return Err(ReplayError::RevealBoundary { parent: parent_id });
        }
        let id = existing.unwrap_or_else(|| {
            let id = self.nodes.len();
            let reveals_hidden_info =
                transition_reveals(spec, &self.nodes[parent_id].snapshot, &state);
            self.total_reveals += usize::from(reveals_hidden_info);
            self.nodes.push(LineNode {
                private_search_decision: self.nodes[parent_id].snapshot.is_private_group_pick() || self.nodes[parent_id].snapshot.pending_pair_search(spec, self.nodes[parent_id].snapshot.chooser()),
                path_reveals: self.nodes[parent_id].path_reveals + usize::from(reveals_hidden_info),
                id,
                parent: Some(parent_id),
                event: Some(event),
                state_hash,
                snapshot: state,
                crossed_reveal_boundary: crossed,
                reveals_hidden_info,
                rng_mode,
            });
            self.children.push(Vec::new());
            self.children[parent_id].push(id);
            id
        });
        self.cursor = id;
        Ok(id)
    }
}

/// True when the transition `before -> after` made some seat learn a card:
/// a knowledge bit was gained, a card left the deck or prizes into a known
/// location (covers a known card reshuffled and redrawn in one step), the public
/// reveal ring changed, or a seat opened a deck-search view. A resolved hidden
/// predicate conservatively marks the edge, including the absence of a gated effect.
fn transition_reveals(spec: &MatchSpec, before: &MatchState, after: &MatchState) -> bool {
    const KNOWN: u8 = REVEAL_P0 | REVEAL_P1 | REVEAL_PUBLIC;
    let hidden_zone = |zone: u8| zone == Zone::Deck as u8 || zone == Zone::Prizes as u8;
    let count = after.header.card_count as usize;
    let card_learned = before.cards[..count]
        .iter()
        .zip(&after.cards[..count])
        .any(|(b, a)| {
            (a.reveal_mask & !b.reveal_mask & KNOWN != 0 && b.reveal_mask & REVEAL_PUBLIC == 0)
                || (hidden_zone(b.zone)
                    && !hidden_zone(a.zone)
                    && a.reveal_mask & KNOWN != 0
                    && (b.prev != NONE_U8 || b.next != NONE_U8))
        });
    card_learned
        || after.scratch[crate::state::HIDDEN_CONDITION_READ] != 0
        || before.header.event_len != after.header.event_len
        || before.events != after.events
        || [Seat::P0, Seat::P1].into_iter().any(|viewer| {
            let view = after.active_deck_search_owner(spec, viewer);
            view.is_some() && view != before.active_deck_search_owner(spec, viewer)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::{RngDomain, keyed_u64};
    use crate::spec::{
        AttackDef, AttackEffect, CardDef, CardDefId, CardFilter, Element, EnergyCost, FormatConfig,
        PassiveEffect, SimpleEffect, Stage, Supertype, TrainerKind,
    };
    use crate::state::{
        ChanceKind, PUB_EVENT_SEARCH_REVEAL, Phase, PromptKind, active_slot, bench_slot, deck_pile,
        hand_pile, prize_pile, reveal_bit_for,
    };

    const CREATURE_A: CardDefId = CardDefId(0);
    const CREATURE_B: CardDefId = CardDefId(1);
    const ENERGY: CardDefId = CardDefId(2);
    const DRAW_ITEM: CardDefId = CardDefId(3);
    const FLIP_ITEM: CardDefId = CardDefId(4);
    const SEARCH_ITEM: CardDefId = CardDefId(5);
    const SPLIT_ITEM: CardDefId = CardDefId(6);
    const RESHUFFLE_SUPPORTER: CardDefId = CardDefId(7);

    fn attack(base_damage: u16, effect: AttackEffect) -> Option<AttackDef> {
        Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::FREE,
            base_damage,
            effect,
            program: None,
        })
    }

    fn creature(id: CardDefId, hp: u16, attacks: [Option<AttackDef>; 2]) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id,
            species_id: id.0,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Colorless,
            hp,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            trait_mask: 0,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            energy_provision: crate::spec::EnergyProvision::Standard,
            attacks,
            ability: None,
            stadium_ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        }
    }

    fn trainer(id: CardDefId, kind: TrainerKind, effect: SimpleEffect) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            supertype: Supertype::Trainer,
            stage: None,
            trainer_kind: Some(kind),
            hp: 0,
            prize_value: 0,
            attacks: [None, None],
            trainer_effect: Some(effect),
            ..creature(id, 1, [None, None])
        }
    }

    /// 20-card decks covering every chance and reveal source reachable without
    /// bytecode: opening deal, mulligans, coin flips, macro shuffles, draws,
    /// top-deck peeks, and public deck searches.
    fn test_spec() -> MatchSpec {
        let defs = vec![
            creature(
                CREATURE_A,
                60,
                [
                    attack(20, AttackEffect::None),
                    attack(10, AttackEffect::CoinFlipBonusDamage { bonus_damage: 30 }),
                ],
            ),
            creature(
                CREATURE_B,
                90,
                [
                    attack(10, AttackEffect::CoinFlipBonusDamage { bonus_damage: 20 }),
                    None,
                ],
            ),
            CardDef::basic_energy(ENERGY, ENERGY.0, Element::Fire),
            trainer(
                DRAW_ITEM,
                TrainerKind::Item,
                SimpleEffect::Draw { count: 2 },
            ),
            trainer(
                FLIP_ITEM,
                TrainerKind::Item,
                SimpleEffect::CoinFlipDiscardOppEnergy,
            ),
            trainer(
                SEARCH_ITEM,
                TrainerKind::Item,
                SimpleEffect::SearchDeckToHand {
                    filter: CardFilter::BasicEnergy,
                    min_count: 0,
                    max_count: 1,
                    reveal_public: true,
                },
            ),
            trainer(
                SPLIT_ITEM,
                TrainerKind::Item,
                SimpleEffect::TopDeckSplit { look: 3 },
            ),
            trainer(
                RESHUFFLE_SUPPORTER,
                TrainerKind::Supporter,
                SimpleEffect::ShuffleHandAndDraw { count: 4 },
            ),
        ];
        let mut deck = Vec::new();
        for (def, copies) in [
            (CREATURE_A, 4),
            (CREATURE_B, 3),
            (ENERGY, 6),
            (DRAW_ITEM, 1),
            (FLIP_ITEM, 4),
            (SEARCH_ITEM, 1),
            (SPLIT_ITEM, 1),
        ] {
            deck.extend(std::iter::repeat_n(def, copies));
        }
        let format = FormatConfig {
            ruleset: RulesetVersion::Standard2026_02,
            deck_size_per_seat: 20,
            opening_hand_size: 5,
            prizes_per_seat: 2,
            bench_limit: 3,
            turn_limit: 24,
            allow_turn1_supporter: true,
            allow_turn1_attack: true,
        };
        // Swap one energy for the supporter in P1's list so the decks differ.
        let mut p1_deck = deck.clone();
        p1_deck[7] = RESHUFFLE_SUPPORTER;
        MatchSpec::new(format, defs, &deck, &p1_deck).expect("valid test spec")
    }

    /// Deterministic pseudo-random policy keyed by the acting seat's observation.
    fn hashed_policy(salt: u64) -> impl FnMut(&PlayerView, &[Action]) -> Action {
        move |state, legal| {
            let word = keyed_u64(state.infoset_hash(), salt, RngDomain::DrawChoice, 0);
            legal[(word % legal.len() as u64) as usize]
        }
    }

    fn record_episode(spec: &MatchSpec, episode: u64) -> (DualReplayLog, MatchState) {
        let first_seat = if episode.is_multiple_of(2) {
            Seat::P0
        } else {
            Seat::P1
        };
        DualReplayLog::record(
            spec,
            0x5EED_0000 + episode,
            episode,
            first_seat,
            20_000,
            hashed_policy(17),
        )
        .expect("recording succeeds")
    }

    fn move_deck_to_hand(st: &mut MatchState, spec: &MatchSpec, seat: Seat, def: CardDefId) {
        let card = st
            .find_first_in_pile_by_def(spec, deck_pile(seat), def)
            .expect("card in deck");
        st.remove_from_pile(deck_pile(seat), card);
        st.push_pile_back(hand_pile(seat), card, Zone::Hand, reveal_bit_for(seat));
    }

    /// Hand-built turn-3 Main state for P0: both seats have an active A and a
    /// benched B, P0 holds four flip items plus one of each other item, and P1's
    /// active carries five energy so every flip item stays playable.
    fn crafted_main_state(spec: &MatchSpec, run_seed: u64) -> MatchState {
        let mut st = MatchState::new_initial(spec, run_seed, 3, Seat::P0);
        for seat in [Seat::P0, Seat::P1] {
            for (def, slot) in [
                (CREATURE_A, active_slot(seat)),
                (CREATURE_B, bench_slot(seat, 0)),
            ] {
                let card = st
                    .find_first_in_pile_by_def(spec, deck_pile(seat), def)
                    .expect("creature in deck");
                st.remove_from_pile(deck_pile(seat), card);
                st.place_basic_on_slot(slot, card, false);
            }
        }
        for def in [
            FLIP_ITEM,
            FLIP_ITEM,
            FLIP_ITEM,
            FLIP_ITEM,
            DRAW_ITEM,
            SEARCH_ITEM,
            SPLIT_ITEM,
        ] {
            move_deck_to_hand(&mut st, spec, Seat::P0, def);
        }
        for _ in 0..5 {
            let card = st
                .find_first_in_pile_by_def(spec, deck_pile(Seat::P1), ENERGY)
                .expect("energy in deck");
            st.remove_from_pile(deck_pile(Seat::P1), card);
            st.attach_card_to_slot(active_slot(Seat::P1), card, Zone::AttachedEnergy);
        }
        for seat in [Seat::P0, Seat::P1] {
            for _ in 0..spec.format.prizes_per_seat {
                let card = st.pop_pile_front(deck_pile(seat)).expect("prize card");
                st.push_pile_back(prize_pile(seat), card, Zone::Prizes, 0);
            }
        }
        st.header.turn = 3;
        st.header.active_seat = Seat::P0 as u8;
        st.header.chooser = Seat::P0 as u8;
        st.header.phase = Phase::Main as u8;
        st.header.prompt_kind = PromptKind::MainAction as u8;
        st.header.chance_kind = ChanceKind::None as u8;
        st.verify_invariants().expect("crafted state is consistent");
        st
    }

    fn coin_outcome(tree: &LineTree, node: usize) -> u16 {
        match tree.node(node).expect("node").event {
            Some(ReplayEvent::Chance {
                spec: ChanceSpec::FairCoin,
                outcome,
            }) => outcome,
            other => panic!("expected a fair coin event, got {other:?}"),
        }
    }

    /// Play `flips` flip items in a row below `node`, sampling each coin from the
    /// line's RNG stream. Returns the tip and the coin outcomes in order.
    fn flip_line(
        tree: &mut LineTree,
        spec: &MatchSpec,
        mut node: usize,
        flips: usize,
        first_mode: BranchRngMode,
    ) -> (usize, Vec<u16>) {
        let same = BranchRngMode::SameFuture;
        let mut mode = first_mode;
        let mut outcomes = Vec::new();
        for _ in 0..flips {
            let play = Action::PlayTrainer { def_id: FLIP_ITEM };
            node = tree
                .branch_action(node, spec, play, mode, true)
                .expect("flip item is playable");
            mode = same;
            node = tree
                .branch_chance(node, spec, None, same, true)
                .expect("coin pending");
            let outcome = coin_outcome(tree, node);
            outcomes.push(outcome);
            if outcome == 1 {
                let target = Action::ChooseSlot {
                    slot: active_slot(Seat::P1) as u8,
                };
                node = tree
                    .branch_action(node, spec, target, same, true)
                    .expect("heads prompts for a discard target");
            }
        }
        (node, outcomes)
    }

    #[test]
    fn full_match_dual_replay_is_bit_identical() {
        let spec = test_spec();
        let (mut coins, mut shuffles, mut deals, mut mulligans) = (0, 0, 0, 0);
        for episode in 0..16 {
            let (log, final_state) = record_episode(&spec, episode);
            assert!(final_state.outcome().is_some(), "episode {episode} ends");
            final_state.verify_invariants().expect("final invariants");
            assert_eq!(log.header.engine_version, ENGINE_VERSION);
            assert_eq!(log.final_full_hash, final_state.canonical_hash(&spec, true));
            assert_eq!(
                log.final_strategic_hash,
                final_state.canonical_hash(&spec, false)
            );

            let by_seed = log.replay_by_seed(&spec).expect("seed replay");
            let by_outcomes = log.replay_by_outcomes(&spec).expect("outcome replay");
            assert_eq!(by_seed, final_state);
            assert_eq!(by_outcomes, final_state);
            assert_eq!(by_seed.canonical_hash(&spec, true), log.final_full_hash);
            assert_eq!(
                by_outcomes.canonical_hash(&spec, false),
                log.final_strategic_hash
            );

            for event in &log.events {
                match event {
                    ReplayEvent::Chance {
                        spec: ChanceSpec::FairCoin | ChanceSpec::UniformChoice,
                        ..
                    } => coins += 1,
                    ReplayEvent::Chance {
                        spec: ChanceSpec::MacroShuffle { .. },
                        ..
                    } => shuffles += 1,
                    ReplayEvent::Chance {
                        spec: ChanceSpec::OpeningDeal,
                        ..
                    } => deals += 1,
                    ReplayEvent::Action(_) => {}
                }
            }
            mulligans += u32::from(final_state.mulligan_counts().iter().sum::<u8>());
        }
        // The corpus must exercise every chance source, or the checks above are vacuous.
        assert_eq!(deals, 16);
        assert!(coins > 0, "no coin flips recorded");
        assert!(shuffles > 0, "no macro shuffles recorded");
        assert!(mulligans > 0, "no mulligans recorded");
    }

    #[test]
    fn mid_match_checkpoint_replays_both_ways() {
        let spec = test_spec();
        let (log, state) = DualReplayLog::record(&spec, 7, 1, Seat::P1, 25, hashed_policy(17))
            .expect("recording succeeds");
        assert_eq!(log.events.len(), 25);
        assert!(state.outcome().is_none());
        assert_eq!(log.replay_by_seed(&spec).expect("seed replay"), state);
        assert_eq!(
            log.replay_by_outcomes(&spec).expect("outcome replay"),
            state
        );
    }

    #[test]
    fn replay_detects_tampered_logs() {
        let spec = test_spec();
        let (log, coin_index) = (0..64)
            .find_map(|episode| {
                let (log, _) = record_episode(&spec, episode);
                let index = log.events.iter().position(|e| {
                    matches!(
                        e,
                        ReplayEvent::Chance {
                            spec: ChanceSpec::FairCoin,
                            ..
                        }
                    )
                })?;
                Some((log, index))
            })
            .expect("some episode flips a coin");

        let mut flipped = log.clone();
        let ReplayEvent::Chance { outcome, .. } = &mut flipped.events[coin_index] else {
            unreachable!()
        };
        let recorded = *outcome ^ 1;
        *outcome = recorded;
        assert_eq!(
            flipped.replay_by_seed(&spec),
            Err(ReplayError::ChanceOutcomeMismatch {
                index: coin_index,
                recorded,
                sampled: recorded ^ 1,
            })
        );
        assert!(flipped.replay_by_outcomes(&spec).is_err());

        let mut bad_full = log.clone();
        bad_full.final_full_hash ^= 1;
        assert!(matches!(
            bad_full.replay_by_seed(&spec),
            Err(ReplayError::FinalHashMismatch {
                kind: HashKind::Full,
                ..
            })
        ));
        assert!(matches!(
            bad_full.replay_by_outcomes(&spec),
            Err(ReplayError::FinalHashMismatch {
                kind: HashKind::Full,
                ..
            })
        ));

        let mut bad_strategic = log.clone();
        bad_strategic.final_strategic_hash ^= 1;
        assert!(matches!(
            bad_strategic.replay_by_outcomes(&spec),
            Err(ReplayError::FinalHashMismatch {
                kind: HashKind::Strategic,
                ..
            })
        ));

        let mut truncated = log.clone();
        truncated.events.pop();
        assert!(matches!(
            truncated.replay_by_seed(&spec),
            Err(ReplayError::FinalHashMismatch { .. })
        ));

        let mut reseeded = log.clone();
        reseeded.header.run_seed ^= 0xDEAD;
        assert!(reseeded.replay_by_seed(&spec).is_err());

        // A decision event where the kernel waits on chance (the opening deal).
        let mut misordered = log.clone();
        misordered.events[0] = ReplayEvent::Action(Action::EndTurn);
        assert!(matches!(
            misordered.replay_by_outcomes(&spec),
            Err(ReplayError::BoundaryMismatch { index: 0, .. })
        ));

        // Seed replay is pinned to the recording engine; outcome replay is not.
        let mut other_engine = log.clone();
        other_engine.header.engine_version = "0.0.0-other";
        assert_eq!(
            other_engine.replay_by_seed(&spec),
            Err(ReplayError::EngineVersionMismatch {
                recorded: "0.0.0-other",
                current: ENGINE_VERSION,
            })
        );
        assert!(other_engine.replay_by_outcomes(&spec).is_ok());
    }

    #[test]
    fn outcome_replay_does_not_consult_the_coin_sampler() {
        let spec = test_spec();
        let mut found = None;
        for episode in 0..64 {
            let mut rec = ReplayRecorder::new(&spec, 0xC01E + episode, episode, Seat::P0);
            let mut policy = hashed_policy(17);
            let mut forced = None;
            loop {
                match rec.pending() {
                    StepOutcome::Terminal { .. } => break,
                    StepOutcome::Decision { .. } => {
                        let legal = rec.state().legal_actions(&spec);
                        let action = policy(
                            &rec.state().player_view(&spec, rec.state().chooser()),
                            legal.as_slice(),
                        );
                        rec.apply_action(&spec, action).expect("legal action");
                    }
                    StepOutcome::Chance {
                        spec: ChanceSpec::FairCoin,
                        ..
                    } if forced.is_none() => {
                        let (sampled, _) = rec
                            .state()
                            .snapshot()
                            .sample_chance(&spec)
                            .expect("coin pending");
                        forced = Some((rec.events().len(), sampled));
                        rec.apply_chance(&spec, sampled ^ 1).expect("forced coin");
                    }
                    StepOutcome::Chance { .. } => {
                        rec.sample_chance(&spec).expect("chance pending");
                    }
                }
            }
            if let Some(forced) = forced {
                found = Some((rec, forced));
                break;
            }
        }
        let (rec, (index, sampled)) = found.expect("some episode flips a coin");
        let log = rec.finish(&spec);

        assert_eq!(
            log.replay_by_outcomes(&spec).expect("outcome replay"),
            *rec.state()
        );
        assert_eq!(
            log.replay_by_seed(&spec),
            Err(ReplayError::ChanceOutcomeMismatch {
                index,
                recorded: sampled ^ 1,
                sampled,
            })
        );
    }

    #[test]
    fn recorder_rejects_steps_that_do_not_fit_the_boundary() {
        let spec = test_spec();
        let mut rec = ReplayRecorder::new(&spec, 1, 1, Seat::P0);
        assert_eq!(
            rec.pending(),
            StepOutcome::Chance {
                spec: ChanceSpec::OpeningDeal,
                outcomes: 1
            }
        );
        assert_eq!(
            rec.apply_action(&spec, Action::EndTurn),
            Err(StepError::NotAtDecision)
        );
        assert!(rec.events().is_empty());
        rec.sample_chance(&spec).expect("opening deal");
        assert_eq!(rec.sample_chance(&spec), Err(StepError::NotAtChance));
        assert_eq!(rec.apply_chance(&spec, 0), Err(StepError::NotAtChance));
        assert_eq!(rec.events().len(), 1);
    }

    #[test]
    fn same_future_shares_the_coin_stream_and_reroll_diverges() {
        let spec = test_spec();
        let mut tree = LineTree::new(crafted_main_state(&spec, 4242), &spec);
        let same = BranchRngMode::SameFuture;

        // Line A: four flip items straight away.
        let (tip_a, flips_a) = flip_line(&mut tree, &spec, LineTree::ROOT, 4, same);
        assert_eq!(flips_a.len(), 4);
        assert!(!tree.node(tip_a).expect("tip").crossed_reveal_boundary);

        // Line B: a different first move, then the same four flip items.
        let retreat = Action::Retreat {
            bench_slot: bench_slot(Seat::P0, 0) as u8,
        };
        let b_first = tree
            .branch_action(LineTree::ROOT, &spec, retreat, same, true)
            .expect("free retreat");
        let (tip_b, flips_b) = flip_line(&mut tree, &spec, b_first, 4, same);
        assert_eq!(flips_a, flips_b, "common random numbers across siblings");
        let (state_a, state_b) = (
            &tree.node(tip_a).expect("tip").snapshot,
            &tree.node(tip_b).expect("tip").snapshot,
        );
        assert_eq!(state_a.header.run_seed, 4242);
        assert_eq!(state_b.header.run_seed, 4242);
        assert_eq!(state_a.header.rng_counter, state_b.header.rng_counter);
        assert_eq!(state_a.header.rng_counter, 4);
        assert_ne!(
            tree.node(tip_a).expect("tip").state_hash,
            tree.node(tip_b).expect("tip").state_hash
        );

        // Re-requesting line A's first move under SameFuture revisits the node.
        let play = Action::PlayTrainer { def_id: FLIP_ITEM };
        let a_first = tree.children(LineTree::ROOT)[0];
        let nodes_before = tree.node_count();
        assert_eq!(
            tree.branch_action(LineTree::ROOT, &spec, play, same, false),
            Ok(a_first)
        );
        assert_eq!(tree.node_count(), nodes_before);
        assert_eq!(tree.cursor(), a_first);

        // Rerolled siblings of that move: same position, fresh stream.
        let mut rerolled = Vec::new();
        for new_seed in 1..=16u64 {
            let mode = BranchRngMode::Reroll { new_seed };
            let first = tree
                .branch_action(LineTree::ROOT, &spec, play, mode, true)
                .expect("reroll branch");
            let node = tree.node(first).expect("node");
            let sibling = tree.node(a_first).expect("node");
            assert_eq!(node.rng_mode, mode);
            assert_eq!(node.snapshot.header.run_seed, new_seed);
            assert_eq!(
                node.snapshot.header.rng_counter,
                sibling.snapshot.header.rng_counter
            );
            assert_ne!(node.state_hash, sibling.state_hash);
            assert_eq!(
                node.snapshot.canonical_hash(&spec, false),
                sibling.snapshot.canonical_hash(&spec, false)
            );

            // `flip_line` revisits `first`, then continues under the new seed.
            let (tip, flips) = flip_line(&mut tree, &spec, LineTree::ROOT, 4, mode);
            assert_eq!(
                tree.node(tip).expect("tip").snapshot.header.run_seed,
                new_seed
            );
            assert_eq!(tree.path_to(tip)[1], first);
            rerolled.push(flips);
        }
        assert!(
            rerolled.iter().any(|flips| *flips != flips_a),
            "rerolled streams must not all equal the original"
        );
        let mut distinct = rerolled.clone();
        distinct.sort();
        distinct.dedup();
        assert!(distinct.len() > 4, "rerolled streams are independent");

        // A forced outcome is an explicit what-if, distinct from the sampled child.
        let pending = tree.path_to(tip_a)[1];
        let sampled = tree.children(pending)[0];
        let forced = tree
            .branch_chance(pending, &spec, Some(flips_a[0] ^ 1), same, true)
            .expect("forced coin");
        assert_ne!(forced, sampled);
        assert_eq!(coin_outcome(&tree, forced), flips_a[0] ^ 1);
    }

    #[test]
    fn reveal_boundary_gates_rewinds_outside_analysis_mode() {
        let spec = test_spec();
        let same = BranchRngMode::SameFuture;

        // Opening deal: rewinding to before it and re-dealing is hindsight.
        let mut tree = LineTree::new(MatchState::new_initial(&spec, 9, 9, Seat::P0), &spec);
        let deal = tree
            .branch_chance(LineTree::ROOT, &spec, None, same, false)
            .expect("opening deal");
        let deal_node = tree.node(deal).expect("node");
        assert_eq!(
            deal_node.event,
            Some(ReplayEvent::Chance {
                spec: ChanceSpec::OpeningDeal,
                outcome: 0
            })
        );
        assert!(deal_node.reveals_hidden_info);
        assert!(!deal_node.crossed_reveal_boundary);

        tree.rewind_to(LineTree::ROOT);
        assert!(tree.last_rewind_crossed_reveal());
        assert_eq!(tree.reveal_boundary_after(LineTree::ROOT), Some(deal));
        assert!(tree.would_cross_reveal_boundary(LineTree::ROOT));
        let reroll = BranchRngMode::Reroll { new_seed: 99 };
        assert_eq!(
            tree.branch_chance(LineTree::ROOT, &spec, Some(0), reroll, false),
            Err(ReplayError::RevealBoundary {
                parent: LineTree::ROOT
            })
        );
        assert_eq!(tree.node_count(), 2, "a refused branch adds no node");
        let redeal = tree
            .branch_chance(LineTree::ROOT, &spec, Some(0), reroll, true)
            .expect("analysis mode allows the re-deal");
        assert!(tree.node(redeal).expect("node").crossed_reveal_boundary);
        assert_ne!(
            tree.node(redeal).expect("node").state_hash,
            tree.node(deal).expect("node").state_hash
        );
        // Re-walking the original line is not a new branch and stays blind-safe.
        assert_eq!(
            tree.branch_chance(LineTree::ROOT, &spec, None, same, false),
            Ok(deal)
        );

        // Mid-game lines from a crafted Main state.
        let mut tree = LineTree::new(crafted_main_state(&spec, 77), &spec);
        let retreat = tree
            .branch_action(
                LineTree::ROOT,
                &spec,
                Action::Retreat {
                    bench_slot: bench_slot(Seat::P0, 0) as u8,
                },
                same,
                false,
            )
            .expect("free retreat");
        assert!(!tree.node(retreat).expect("node").reveals_hidden_info);
        tree.rewind_to(LineTree::ROOT);
        assert!(!tree.last_rewind_crossed_reveal());
        assert!(!tree.would_cross_reveal_boundary(LineTree::ROOT));

        // Taking back a move that revealed nothing is blind play.
        let end_turn = tree
            .branch_action(LineTree::ROOT, &spec, Action::EndTurn, same, false)
            .expect("take-back past a public-only move");
        let end_node = tree.node(end_turn).expect("node");
        assert!(!end_node.crossed_reveal_boundary);
        assert!(end_node.reveals_hidden_info, "the next seat drew a card");

        // Now the root has a draw below it: a top-deck peek from there is hindsight.
        let split = Action::PlayTrainer { def_id: SPLIT_ITEM };
        assert_eq!(
            tree.branch_action(LineTree::ROOT, &spec, split, same, false),
            Err(ReplayError::RevealBoundary {
                parent: LineTree::ROOT
            })
        );
        let peek = tree
            .branch_action(LineTree::ROOT, &spec, split, same, true)
            .expect("analysis mode");
        let peek_node = tree.node(peek).expect("node");
        assert!(peek_node.crossed_reveal_boundary);
        assert!(peek_node.reveals_hidden_info);

        // The flag is inherited down the hindsight line.
        let keep = peek_node.snapshot.legal_actions(&spec).as_slice()[0];
        assert_eq!(
            tree.branch_action(peek, &spec, keep, same, false),
            Err(ReplayError::RevealBoundary { parent: peek })
        );
        let kept = tree
            .branch_action(peek, &spec, keep, same, true)
            .expect("analysis mode");
        assert!(tree.node(kept).expect("node").crossed_reveal_boundary);

        // The sibling peek is now known even at the pre-existing end-turn tip.
        tree.rewind_to(end_turn);
        assert!(tree.last_rewind_crossed_reveal());
        assert_eq!(
            tree.branch_action(end_turn, &spec, Action::EndTurn, same, false),
            Err(ReplayError::RevealBoundary { parent: end_turn })
        );
        let next = tree
            .branch_action(end_turn, &spec, Action::EndTurn, same, true)
            .expect("tip extension");
        assert!(tree.node(next).expect("node").crossed_reveal_boundary);

        // Public deck search below the retreat: view, reveal, then a silent shuffle.
        let search = tree
            .branch_action(
                retreat,
                &spec,
                Action::PlayTrainer {
                    def_id: SEARCH_ITEM,
                },
                same,
                true,
            )
            .expect("search item");
        let pick = tree
            .branch_action(
                search,
                &spec,
                Action::ChooseCardDef { def_id: ENERGY },
                same,
                true,
            )
            .expect("search pick");
        let shuffle = tree
            .branch_chance(pick, &spec, None, same, true)
            .expect("post-search shuffle");
        assert!(tree.node(search).expect("node").reveals_hidden_info);
        assert!(tree.node(pick).expect("node").reveals_hidden_info);
        let picked = tree.node(pick).unwrap().analysis_snapshot(true).unwrap();
        for seed in 0..16 {
            let world = picked.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert!(
                world
                    .player_view(&spec, Seat::P1)
                    .opp_revealed_hand
                    .contains(&ENERGY)
            );
        }
        let shuffle_node = tree.node(shuffle).expect("node");
        assert!(matches!(
            shuffle_node.event,
            Some(ReplayEvent::Chance {
                spec: ChanceSpec::MacroShuffle { seat: Seat::P0, .. },
                outcome: 0
            })
        ));
        assert!(!shuffle_node.reveals_hidden_info);
        assert_eq!(tree.reveal_between(retreat, shuffle), Some(search));
        assert_eq!(tree.reveal_between(pick, shuffle), None);
        assert_eq!(
            tree.reveal_between(end_turn, shuffle),
            None,
            "different lines"
        );

        assert_eq!(tree.cursor(), shuffle);
        let rewound = tree
            .rewind_to(retreat)
            .analysis_snapshot(true)
            .unwrap()
            .snapshot();
        assert_eq!(rewound, tree.node(retreat).expect("node").snapshot);
        assert!(tree.last_rewind_crossed_reveal());
        tree.rewind_to(shuffle);
        assert!(
            !tree.last_rewind_crossed_reveal(),
            "moving forward is not a rewind"
        );
        tree.rewind_to(pick);
        assert!(
            !tree.last_rewind_crossed_reveal(),
            "only the shuffle was undone"
        );

        assert_eq!(
            tree.branch_action(77_777, &spec, Action::EndTurn, same, true),
            Err(ReplayError::UnknownNode(77_777))
        );
        assert_eq!(
            tree.branch_chance(retreat, &spec, None, same, true),
            Err(ReplayError::Branch {
                parent: retreat,
                error: StepError::NotAtChance
            })
        );
        assert!(tree.children(77_777).is_empty());
        assert!(tree.path_to(77_777).is_empty());
    }

    #[test]
    fn transition_reveal_detector_tracks_card_knowledge() {
        let spec = test_spec();
        let before = crafted_main_state(&spec, 5);
        assert!(!transition_reveals(&spec, &before, &before));

        let mut damaged = before.snapshot();
        damaged.board[active_slot(Seat::P1)].damage = 30;
        assert!(!transition_reveals(&spec, &before, &damaged));

        let mut shuffled = before.snapshot();
        shuffled.shuffle_pile(deck_pile(Seat::P0), Zone::Deck, RngDomain::DeckShuffle);
        assert!(!transition_reveals(&spec, &before, &shuffled));

        let mut drew = before.snapshot();
        assert_eq!(drew.draw_cards(Seat::P1, 1), 1);
        assert!(transition_reveals(&spec, &before, &drew));

        let mut announced = before.snapshot();
        announced.record_public_event(PUB_EVENT_SEARCH_REVEAL, Seat::P0, ENERGY);
        assert!(transition_reveals(&spec, &before, &announced));

        // A card the owner already knew sits in the deck, then turns up in hand
        // with unchanged knowledge bits: its position was still learned.
        let mut known_in_deck = before.snapshot();
        let card = known_in_deck.piles[deck_pile(Seat::P0)].tail;
        known_in_deck.cards[card as usize].reveal_mask = reveal_bit_for(Seat::P0);
        let mut redrawn = known_in_deck.snapshot();
        redrawn.remove_from_pile(deck_pile(Seat::P0), crate::CardId(card));
        redrawn.push_pile_back(
            hand_pile(Seat::P0),
            crate::CardId(card),
            Zone::Hand,
            reveal_bit_for(Seat::P0),
        );
        assert!(transition_reveals(&spec, &known_in_deck, &redrawn));

        while known_in_deck.piles[deck_pile(Seat::P0)].len > 1 {
            known_in_deck.draw_cards(Seat::P0, 1);
        }
        let mut sole_known = known_in_deck.snapshot();
        sole_known.draw_cards(Seat::P0, 1);
        assert!(!transition_reveals(&spec, &known_in_deck, &sole_known));
    }

    #[test]
    fn hidden_condition_gating_public_damage_is_a_reveal() {
        use crate::{CompiledProgram, Condition, Instr, PickZone, ProgramId, RelSeat};
        let mut spec = test_spec();
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 4 },
                Instr::JumpIf {
                    cond: Condition::HasZoneMatching {
                        seat: RelSeat::Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::Item,
                        min: 1,
                    },
                    target_pc: 3,
                },
                Instr::Jump { target_pc: 4 },
                Instr::DealActiveDamage { base: 10 },
                Instr::Halt,
            ],
        ));
        spec.card_defs[FLIP_ITEM.0 as usize].trainer_effect = None;
        spec.card_defs[FLIP_ITEM.0 as usize].trainer_program = Some(ProgramId(0));
        let mut before = crafted_main_state(&spec, 5);
        before
            .apply_action(&spec, Action::PlayTrainer { def_id: FLIP_ITEM })
            .unwrap();
        let mut after = before.snapshot();
        after.apply_chance(&spec, 1).unwrap();
        assert_eq!(before.cards, after.cards);
        assert_eq!(before.events, after.events);
        assert!(
            after.board[active_slot(Seat::P1)].damage > before.board[active_slot(Seat::P1)].damage
        );
        assert!(transition_reveals(&spec, &before, &after));
        let mut tails = before.snapshot();
        tails.apply_chance(&spec, 0).unwrap();
        assert!(!transition_reveals(&spec, &before, &tails));
    }

    #[test]
    fn from_log_checks_format_decks_programs_and_strategic_hash() {
        let spec = test_spec();
        let recorder = ReplayRecorder::new(&spec, 5, 0, Seat::P0);
        let log = recorder.finish(&spec);
        for flag in [true, false] {
            let mut other = spec.clone();
            if flag {
                other.format.allow_turn1_attack = false;
            } else {
                other.format.allow_turn1_supporter = false;
            }
            assert_ne!(
                recorder.state().canonical_hash(&other, false),
                log.final_strategic_hash
            );
            assert!(matches!(
                LineTree::from_log(&log, &other),
                Err(ReplayError::SpecMismatch)
            ));
        }
        let mut other = spec.clone();
        other.card_to_def.swap(0, 7);
        assert!(matches!(
            LineTree::from_log(&log, &other),
            Err(ReplayError::SpecMismatch)
        ));
        let mut other = spec.clone();
        other.card_defs[CREATURE_A.0 as usize].hp += 1;
        assert!(matches!(
            log.replay_by_outcomes(&other),
            Err(ReplayError::SpecMismatch)
        ));
        let mut other = spec.clone();
        other.programs.push(crate::CompiledProgram::from_instrs(
            vec![],
            vec![crate::Instr::Halt],
        ));
        assert!(matches!(
            LineTree::from_log(&log, &other),
            Err(ReplayError::SpecMismatch)
        ));
        let mut corrupt = log;
        corrupt.final_strategic_hash ^= 1;
        assert!(matches!(
            LineTree::from_log(&corrupt, &spec),
            Err(ReplayError::FinalHashMismatch {
                kind: HashKind::Strategic,
                ..
            })
        ));
    }

    #[test]
    fn setup_and_log_projections_hide_opposing_identity() {
        let spec = test_spec();
        let mut st = MatchState::new_initial(&spec, 5, 0, Seat::P0);
        st.advance(&spec);
        st.apply_chance(&spec, 0).unwrap();
        let actor = st.chooser();
        let opponent = actor.opponent();
        let setup_view = st.player_view(&spec, opponent);
        let hand = st.player_view(&spec, actor).own_hand;
        let mut changed = false;
        for seed in 0..64 {
            let world = st.clone_with_permuted_hidden(&spec, opponent, seed);
            assert_eq!(world.player_view(&spec, opponent), setup_view);
            let resampled = world.player_view(&spec, actor).own_hand;
            assert!(resampled.iter().any(|&id| spec.def(id).is_basic_creature()));
            changed |= hand != resampled;
            world.verify_invariants().unwrap();
        }
        assert!(changed);
        let action = st.legal_actions(&spec).as_slice()[0];
        let mut tree = LineTree::new(st, &spec);
        let id = tree
            .branch_action(0, &spec, action, BranchRngMode::SameFuture, false)
            .unwrap();
        let node = tree.node(id).unwrap();
        assert!(node.analysis_snapshot(false).is_none());
        assert!(
            node.player_view(&spec, opponent).board[active_slot(actor)]
                .as_ref()
                .unwrap()
                .root_def
                .is_none()
        );
        assert_eq!(
            tree.line_events(id, opponent),
            [ProjectedEvent::ConcealedDecision]
        );
        assert_eq!(
            tree.line_events(id, actor),
            [ProjectedEvent::Visible(ReplayEvent::Action(action))]
        );
        assert!(tree.raw_line_events(id, false).is_none());
        let st = node.analysis_snapshot(true).unwrap();
        let view = st.player_view(&spec, opponent);
        let mut roots = std::collections::HashSet::new();
        for seed in 0..64 {
            let world = st.clone_with_permuted_hidden(&spec, opponent, seed);
            assert_eq!(view, world.player_view(&spec, opponent));
            let root = spec.def_id_of(crate::CardId(world.board[active_slot(actor)].root_card));
            assert!(spec.def(root).is_basic_creature());
            roots.insert(root);
            world.verify_invariants().unwrap();
        }
        assert!(roots.len() > 1);

        // A bonus-draw prompt precedes the joint reveal. Both active and
        // benched placements must still draw from the concealed Basic pool.
        let mut pending = st.snapshot();
        let bench = bench_slot(actor, 0);
        let card = pending
            .find_first_in_pile_by_def(&spec, deck_pile(actor), CREATURE_B)
            .unwrap();
        pending.remove_from_pile(deck_pile(actor), card);
        pending.place_basic_on_slot(bench, card, true);
        pending.header.phase = Phase::AwaitPrompt as u8;
        pending.header.prompt_kind = PromptKind::ChooseMulliganDrawCount as u8;
        pending.header.chooser = opponent as u8;
        pending.header.mulligan_draws_pending = 1;
        let view = pending.player_view(&spec, opponent);
        let mut bench_defs = std::collections::HashSet::new();
        for seed in 0..64 {
            let world = pending.clone_with_permuted_hidden(&spec, opponent, seed);
            world.verify_invariants().unwrap();
            assert_eq!(world.player_view(&spec, opponent), view);
            bench_defs.insert(spec.def_id_of(crate::CardId(world.board[bench].root_card)));
        }
        assert!(bench_defs.len() > 1);
    }

    #[test]
    fn line_tree_from_log_reproduces_the_recorded_line() {
        let spec = test_spec();
        let (log, final_state) = record_episode(&spec, 3);
        let mut tree = LineTree::from_log(&log, &spec).expect("main line");
        let tip = tree.cursor();

        assert_eq!(tree.node_count(), log.events.len() + 1);
        assert_eq!(
            tree.path_to(tip),
            (0..=log.events.len()).collect::<Vec<_>>()
        );
        assert_eq!(tree.raw_line_events(tip, true).unwrap(), log.events);
        let tip_node = tree.node(tip).expect("tip");
        assert_eq!(tip_node.snapshot, final_state);
        assert_eq!(tip_node.state_hash, log.final_full_hash);
        for id in 0..tree.node_count() {
            let node = tree.node(id).expect("node");
            assert!(!node.crossed_reveal_boundary, "the main line is blind play");
            assert_eq!(node.state_hash, node.snapshot.canonical_hash(&spec, true));
            assert_eq!(tree.children(id).len(), usize::from(id != tip));
        }

        // Rewinding to any prefix yields exactly the state a prefix log replays to.
        let cut = log.events.len() / 2;
        let rewound = tree
            .rewind_to(cut)
            .analysis_snapshot(true)
            .unwrap()
            .snapshot();
        assert!(tree.last_rewind_crossed_reveal());
        let prefix = DualReplayLog {
            header: log.header,
            events: log.events[..cut].to_vec(),
            final_full_hash: rewound.canonical_hash(&spec, true),
            final_strategic_hash: rewound.canonical_hash(&spec, false),
        };
        assert_eq!(
            prefix.replay_by_seed(&spec).expect("prefix replay"),
            rewound
        );

        let mut corrupted = log.clone();
        corrupted.final_full_hash ^= 1;
        assert!(matches!(
            LineTree::from_log(&corrupted, &spec),
            Err(ReplayError::FinalHashMismatch {
                kind: HashKind::Full,
                ..
            })
        ));
    }

    #[test]
    fn dual_replay_is_deterministic_across_1_and_4_threads() {
        let spec = test_spec();
        let episodes: Vec<u64> = (100..132).collect();
        let record_and_verify = |chunk: &[u64]| -> Vec<(DualReplayLog, u64, u64)> {
            chunk
                .iter()
                .map(|&episode| {
                    let (log, final_state) = record_episode(&spec, episode);
                    let by_seed = log.replay_by_seed(&spec).expect("seed replay");
                    let by_outcomes = log.replay_by_outcomes(&spec).expect("outcome replay");
                    assert_eq!(by_seed, final_state);
                    assert_eq!(by_outcomes, final_state);
                    (
                        log,
                        by_seed.canonical_hash(&spec, true),
                        by_outcomes.canonical_hash(&spec, false),
                    )
                })
                .collect()
        };

        let one_thread = record_and_verify(&episodes);
        let four_threads: Vec<_> = std::thread::scope(|scope| {
            let workers: Vec<_> = episodes
                .chunks(episodes.len() / 4)
                .map(|chunk| scope.spawn(move || record_and_verify(chunk)))
                .collect();
            assert_eq!(workers.len(), 4);
            workers
                .into_iter()
                .flat_map(|worker| worker.join().expect("worker finished"))
                .collect()
        });
        assert_eq!(one_thread, four_threads);
        let mut corpus = FnvHasher::new();
        for (_, full, strategic) in &one_thread {
            corpus.write_u64(*full);
            corpus.write_u64(*strategic);
        }
        // Public bench-to-active history changes infoset hashes used by the replay policy.
        assert_eq!(
            corpus.finish(),
            616_691_119_896_112_030u64,
            "pinned 32-episode replay digest"
        );

        // Logs recorded on one thread verify on four, and the reverse.
        std::thread::scope(|scope| {
            for (recorded_here, recorded_there) in one_thread
                .chunks(one_thread.len() / 4)
                .zip(four_threads.chunks(four_threads.len() / 4))
            {
                let spec = &spec;
                scope.spawn(move || {
                    for ((log, full, strategic), (other, ..)) in
                        recorded_here.iter().zip(recorded_there)
                    {
                        let replayed = other.replay_by_seed(spec).expect("seed replay");
                        assert_eq!(replayed.canonical_hash(spec, true), *full);
                        assert_eq!(replayed.canonical_hash(spec, false), *strategic);
                        assert!(log.replay_by_outcomes(spec).is_ok());
                    }
                });
            }
        });
    }
}
