use prizeline_core::{
    Action, ActionList, MatchSpec, MatchState, Phase, RngDomain, Seat, StepOutcome, keyed_u64,
};

pub(super) const DEPTH: usize = 4;
pub(super) const STATE_BYTES: usize = size_of::<MatchState>();
const _: () = assert!(STATE_BYTES == 2816);
pub(super) const SEED: u64 = 202602;
const WIDTH: usize = 3;
const ROOTS: usize = 4;

pub(super) struct Corpus {
    pub name: &'static str,
    spec: MatchSpec,
    roots: Vec<MatchState>,
    pub episodes: Vec<u64>,
}

impl Corpus {
    pub fn new(name: &'static str, spec: MatchSpec) -> Self {
        let mut roots = Vec::new();
        let mut episodes = Vec::new();
        for episode in 0..128 {
            let mut state = MatchState::new_initial(&spec, SEED, episode, Seat::P0);
            let mut step = state.advance(&spec);
            for ply in 0..256 {
                match step {
                    StepOutcome::Decision { .. } => {
                        if state.turn() == 4 && state.phase() == Phase::Main {
                            roots.push(state);
                            episodes.push(episode);
                            break;
                        }
                        let actions = state.legal_actions(&spec);
                        let draw = keyed_u64(SEED, episode, RngDomain::DrawChoice, ply);
                        let index = (draw % actions.len() as u64) as usize;
                        step = state.apply_verified_action(&spec, actions.as_slice()[index]);
                    }
                    StepOutcome::Chance { .. } => step = state.sample_chance(&spec).unwrap().1,
                    StepOutcome::Terminal { .. } => break,
                }
            }
            if roots.len() == ROOTS {
                break;
            }
        }
        assert_eq!(roots.len(), ROOTS, "insufficient turn-four roots");
        Self {
            name,
            spec,
            roots,
            episodes,
        }
    }

    pub fn worker(&self) -> Worker {
        Worker {
            states: self.roots.clone(),
            slab: vec![self.roots[0].snapshot(); DEPTH],
            actions: std::array::from_fn(|_| ActionList::new()),
        }
    }

    pub fn verify(&self, worker: &Worker) -> u64 {
        assert_eq!(worker.states, self.roots, "backtracking changed a root");
        self.roots.iter().fold(0_u64, |sum, root| {
            sum.rotate_left(11) ^ root.canonical_hash(&self.spec, true)
        })
    }
}

pub(super) struct Worker {
    states: Vec<MatchState>,
    slab: Vec<MatchState>,
    actions: [ActionList; DEPTH],
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counts {
    pub edges: u64,
    pub decisions: u64,
    pub terminal: u64,
    pub horizon: u64,
    pub trace: u64,
}

#[derive(Clone, Copy)]
enum Edge {
    Player(Action),
    Chance(u16),
}

impl Worker {
    pub fn batch<const SLAB: bool, const AUDIT: bool>(
        &mut self,
        corpus: &Corpus,
        repeats: u64,
    ) -> Counts {
        let mut counts = Counts::default();
        for _ in 0..repeats {
            for state in &mut self.states {
                search::<SLAB, AUDIT>(
                    &corpus.spec,
                    state,
                    StepOutcome::Decision {
                        chooser: state.chooser(),
                    },
                    &mut self.actions,
                    &mut self.slab,
                    &mut counts,
                );
            }
        }
        counts
    }
}

// Both strategies use the same caller-owned action buffers. The untimed audit
// also visits every node, priming any action-list spill before measurement.
fn search<const SLAB: bool, const AUDIT: bool>(
    spec: &MatchSpec,
    state: &mut MatchState,
    step: StepOutcome,
    levels: &mut [ActionList],
    slab: &mut [MatchState],
    counts: &mut Counts,
) {
    if matches!(step, StepOutcome::Terminal { .. }) {
        counts.terminal += 1;
        return;
    }
    let Some((actions, remaining)) = levels.split_first_mut() else {
        counts.horizon += 1;
        return;
    };
    let choices = match step {
        StepOutcome::Decision { .. } => {
            state.fill_legal_actions(spec, actions);
            actions.len()
        }
        StepOutcome::Chance { outcomes, .. } => usize::from(outcomes),
        StepOutcome::Terminal { .. } => unreachable!(),
    };
    assert!(choices > 0);
    let branches = choices.min(WIDTH);
    for branch in 0..branches {
        // Cover the canonical list from first to last, including end-turn.
        let index = branch * (choices - 1) / (branches - 1).max(1);
        let edge = match step {
            StepOutcome::Decision { .. } => Edge::Player(actions.as_slice()[index]),
            _ => Edge::Chance(index as u16),
        };
        let parent = if AUDIT {
            state.canonical_hash(spec, true)
        } else {
            0
        };
        let mut descend = |state: &mut MatchState, next_slab: &mut [MatchState]| {
            let next = match edge {
                Edge::Player(action) => {
                    counts.decisions += 1;
                    state.apply_verified_action(spec, action)
                }
                Edge::Chance(outcome) => state.apply_chance(spec, outcome).unwrap(),
            };
            counts.edges += 1;
            let observed = if AUDIT {
                state.canonical_hash(spec, true)
            } else {
                (u64::from(state.turn()) << 8) | state.phase() as u64
            };
            counts.trace = counts
                .trace
                .rotate_left(7)
                .wrapping_add(observed ^ index as u64);
            search::<SLAB, AUDIT>(spec, state, next, remaining, next_slab, counts);
        };
        if SLAB {
            let (image, next_slab) = slab.split_first_mut().unwrap();
            image.clone_from(state);
            descend(state, next_slab);
            state.clone_from(image);
        } else {
            let image = state.snapshot();
            descend(state, slab);
            *state = image;
        }
        if AUDIT {
            assert_eq!(state.canonical_hash(spec, true), parent);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prizeline_cards_micro::tier_0a_match_spec;
    use prizeline_cards_standard::worlds_2026::build_worlds_2026_match_spec;

    #[test]
    fn strategies_visit_identical_states_and_restore_every_edge() {
        for spec in [tier_0a_match_spec(), build_worlds_2026_match_spec().0] {
            let corpus = Corpus::new("smoke", spec);
            let mut a = corpus.worker();
            let mut b = corpus.worker();
            let baseline = a.batch::<false, true>(&corpus, 2);
            assert!(baseline.edges > baseline.decisions && baseline.decisions > 0);
            assert_eq!(baseline, b.batch::<true, true>(&corpus, 2));
            assert_eq!(corpus.verify(&a), corpus.verify(&b));
        }
    }
}
