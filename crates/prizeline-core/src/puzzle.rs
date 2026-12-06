//! Exact tactical puzzle solvers (ARCHITECTURE §6): deterministic lethal OR/AND
//! search, exact-rational expectimax, and a conformant hidden-information verifier.
//!
//! # Semantics shared by all solvers
//!
//! - **Open information.** Solvers 1 and 2 search the full `MatchState` (the solver
//!   "sees" deck order). They key their transposition tables on
//!   `MatchState::canonical_hash(spec, false)`, which is only sound for open-info
//!   puzzles. Solver 3 checks robustness across hidden-zone permutations.
//! - **Win.** Only `MatchOutcome::Winner(cfg.solver_seat)` counts; draws, sudden-death
//!   tiebreaks, and opponent wins are losses (value `0`).
//! - **Turn horizon.** A terminal state is scored first. Otherwise any state whose
//!   `turn() > cfg.max_turn` is a loss (the solver failed to win in time).
//! - **Ply cap.** Every `Decision` or `Chance` node consumes one unit of
//!   `cfg.max_depth`. A node reached with zero remaining depth is a loss.
//! - **Adversary.** Every opponent decision (including mandatory prompts such as
//!   `PromoteBenched` during the solver's turn) is an `AND` / `min` node, so a forced
//!   win holds against every reply.
//! - **Chance.** `ChanceSpec::FairCoin` enumerates its outcomes exactly.
//!   `ChanceSpec::MacroShuffle` is enumerated exactly over every *distinct* ordering
//!   of the shuffled pile's card definitions when that count is at most
//!   [`MAX_SHUFFLE_WORLDS`] (the kernel shuffle is a content-independent position
//!   permutation, so distinct pre-shuffle orderings biject onto distinct post-shuffle
//!   orderings and each carries weight `1/N`). Larger shuffles and `OpeningDeal` fall
//!   back conservatively to a loss and are counted in `shuffle_fallbacks`. Because the
//!   solver then sees the post-shuffle order, this is the open-information
//!   (clairvoyant) value; hidden-information robustness is Solver 3's job.
//! - **Budgets are sound.** Budget exhaustion substitutes a loss for unexplored
//!   nodes. Every combinator (`OR`/`AND`, `max`/`min`/mean) is monotone, so a reported
//!   lethal is always a real forced win and a reported probability is always a valid
//!   lower bound, even when `budget_exhausted` is set.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;

use crate::spec::{CardDefId, MatchSpec};
use crate::state::{ChanceKind, MatchState, deck_pile, shuffle_buf_pile};
use crate::view::Action;
use crate::{CardId, ChanceSpec, MAX_CARDS, MatchOutcome, Seat, StepOutcome};

/// Largest number of distinct pile orderings a `MacroShuffle` node is expanded into.
pub const MAX_SHUFFLE_WORLDS: u128 = 5_040;

/// Transposition-table depth marker for results that never hit the ply cap and are
/// therefore valid at every remaining depth.
const DEPTH_ANY: u16 = u16::MAX;

// ---------------------------------------------------------------------------
// Exact rationals
// ---------------------------------------------------------------------------

/// Exact non-negative rational probability. Invariant: `den > 0` and
/// `gcd(num, den) == 1` (construct through [`Rational::new`] to maintain it).
#[derive(Debug, Clone, Copy)]
pub struct Rational {
    pub num: u128,
    pub den: u128,
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Rational {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Reduced `num / den`. Panics if `den == 0`.
    pub const fn new(num: u128, den: u128) -> Self {
        assert!(den > 0, "Rational denominator must be > 0");
        let g = gcd(num, den);
        Self {
            num: num / g,
            den: den / g,
        }
    }

    /// Exact sum, reducing by `gcd(den_a, den_b)` before any multiplication.
    /// Returns `None` only if the reduced result does not fit in `u128`.
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        let g = gcd(self.den, rhs.den);
        let lhs_scale = rhs.den / g;
        let rhs_scale = self.den / g;
        let den = self.den.checked_mul(lhs_scale)?;
        let num = self
            .num
            .checked_mul(lhs_scale)?
            .checked_add(rhs.num.checked_mul(rhs_scale)?)?;
        Some(Self::new(num, den))
    }

    /// Exact `self / k` for a positive integer `k`, cancelling `gcd(num, k)` first.
    pub fn checked_div_int(self, k: u128) -> Option<Self> {
        assert!(k > 0, "Rational division by zero");
        let g = gcd(self.num, k);
        if g == 0 {
            return Some(Self::ZERO);
        }
        let den = self.den.checked_mul(k / g)?;
        Some(Self::new(self.num / g, den))
    }

    /// Exact `self / k`. Panics on `u128` overflow.
    pub fn div_int(self, k: u128) -> Self {
        self.checked_div_int(k)
            .expect("Rational overflow in div_int")
    }

    /// Exact mean of two values: `(a + b) / 2`.
    pub fn avg_two(a: Self, b: Self) -> Self {
        (a + b).div_int(2)
    }

    /// Lossy conversion for display and logging only.
    pub fn to_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }
}

impl std::ops::Add for Rational {
    type Output = Self;

    /// Exact sum. Panics on `u128` overflow (use [`Rational::checked_add`] to recover).
    fn add(self, rhs: Self) -> Self {
        self.checked_add(rhs).expect("Rational overflow in add")
    }
}

/// Overflow-free comparison of `a/b` against `c/d` via a continued-fraction walk.
fn cmp_fractions(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    loop {
        let (qa, ra) = (a / b, a % b);
        let (qc, rc) = (c / d, c % d);
        if qa != qc {
            return qa.cmp(&qc);
        }
        match (ra == 0, rc == 0) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            // ra/b vs rc/d  <=>  d/rc vs b/ra.
            (false, false) => {
                (a, b, c, d) = (d, rc, b, ra);
            }
        }
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        cmp_fractions(self.num, self.den, other.num, other.den)
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Rational {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Rational {}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

// ---------------------------------------------------------------------------
// Configuration and results
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PuzzleConfig {
    pub solver_seat: Seat,
    /// Last turn on which a win still counts (`state.turn()` = "lethal this turn").
    pub max_turn: u16,
    /// Action + chance ply cap.
    pub max_depth: u16,
    /// Node-expansion budget (transposition hits are free).
    pub max_nodes: u64,
}

impl PuzzleConfig {
    pub const DEFAULT_MAX_DEPTH: u16 = 48;
    pub const DEFAULT_MAX_NODES: u64 = 2_000_000;

    /// "Win before the turn passes": the seat to act wins on `state.turn()`.
    pub fn lethal_this_turn(state: &MatchState) -> Self {
        Self {
            solver_seat: state.active_seat(),
            max_turn: state.turn(),
            max_depth: Self::DEFAULT_MAX_DEPTH,
            max_nodes: Self::DEFAULT_MAX_NODES,
        }
    }

    /// Extend the horizon by `extra_turns` whole turns (both seats' turns count).
    pub fn with_extra_turns(mut self, extra_turns: u16) -> Self {
        self.max_turn = self.max_turn.saturating_add(extra_turns);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LethalResult {
    pub solvable: bool,
    /// Principal variation: solver and opponent actions along the proof, following
    /// the first opponent reply and the first chance outcome at `AND` nodes.
    pub pv: Vec<Action>,
    pub nodes_expanded: u64,
    pub budget_exhausted: bool,
    /// Transposition-table hits (deduplicated move orders).
    pub tt_hits: u64,
    /// Chance nodes conservatively scored as losses (oversized shuffles, opening deal).
    pub shuffle_fallbacks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectimaxResult {
    /// Exact optimal win probability (a lower bound when `budget_exhausted`).
    pub win_prob: Rational,
    /// Best solver line against the minimizing opponent, following the lowest-value
    /// (first on ties) outcome at chance nodes.
    pub best_line: Vec<Action>,
    pub nodes_expanded: u64,
    pub budget_exhausted: bool,
    pub tt_hits: u64,
    pub shuffle_fallbacks: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConformantResult {
    /// One fixed sequence of solver actions wins in every checked world against every
    /// opponent reply and chance outcome.
    pub conformant: bool,
    /// The conformant plan (solver actions only); empty when `conformant == false`.
    pub plan: Vec<Action>,
    /// Worlds checked: the given state plus one per permutation seed.
    pub worlds_checked: usize,
    /// Worlds that are full-information lethal on their own (per-world solvability).
    pub worlds_solvable: usize,
    /// Permutation seeds whose world is not full-information lethal.
    pub unsolvable_seeds: Vec<u64>,
    pub nodes_expanded: u64,
    pub budget_exhausted: bool,
}

// ---------------------------------------------------------------------------
// Shared traversal helpers
// ---------------------------------------------------------------------------

/// Terminal / horizon scoring: `Some(win)` at a leaf, `None` for interior nodes.
fn leaf_value(st: &MatchState, step: StepOutcome, cfg: &PuzzleConfig) -> Option<bool> {
    match step {
        StepOutcome::Terminal { outcome } => Some(outcome == MatchOutcome::Winner(cfg.solver_seat)),
        _ if st.turn() > cfg.max_turn => Some(false),
        _ => None,
    }
}

fn root_node(state: &MatchState, spec: &MatchSpec) -> (MatchState, StepOutcome) {
    let mut st = state.snapshot();
    let step = st.advance(spec);
    (st, step)
}

/// Equally weighted children of a chance node, or `None` when the node is not
/// exactly enumerable (caller scores it as a conservative loss).
fn chance_children(
    st: &MatchState,
    spec: &MatchSpec,
    chance: ChanceSpec,
    outcomes: u16,
) -> Option<Vec<(MatchState, StepOutcome)>> {
    match chance {
        ChanceSpec::FairCoin => (0..outcomes)
            .map(|i| {
                let mut child = st.snapshot();
                child.apply_chance(spec, i).ok().map(|step| (child, step))
            })
            .collect(),
        ChanceSpec::MacroShuffle { seat, .. } => shuffle_children(st, spec, seat),
        ChanceSpec::OpeningDeal => None,
    }
}

/// Distinct multiset permutations of `sizes`, or `None` above `cap`.
fn multiset_permutations(sizes: &[usize], cap: u128) -> Option<u128> {
    let mut total = 0u128;
    let mut acc = 1u128;
    for &k in sizes {
        for i in 1..=k as u128 {
            total += 1;
            // Each prefix is itself a multinomial coefficient, so the division is exact
            // and the sequence is non-decreasing (early abort is valid).
            acc = acc.checked_mul(total)? / i;
            if acc > cap {
                return None;
            }
        }
    }
    Some(acc)
}

/// Expand a `MacroShuffle` into one child per distinct card-definition ordering of
/// the shuffled pile. The kernel's Fisher-Yates permutation depends only on the RNG
/// counter, never on contents, so pre-arranging each distinct ordering and resolving
/// the chance node yields every distinct post-shuffle ordering exactly once.
fn shuffle_children(
    st: &MatchState,
    spec: &MatchSpec,
    seat: Seat,
) -> Option<Vec<(MatchState, StepOutcome)>> {
    let pile = match ChanceKind::from_u8(st.header.chance_kind) {
        ChanceKind::ShuffleDeck => deck_pile(seat),
        ChanceKind::ShuffleHandToBottom => shuffle_buf_pile(seat),
        _ => return None,
    };
    let mut buf = [CardId(0); MAX_CARDS];
    let n = st.collect_pile(pile, &mut buf);
    let mut group_defs: Vec<CardDefId> = Vec::new();
    let mut groups: Vec<Vec<CardId>> = Vec::new();
    for &cid in &buf[..n] {
        let d = spec.def_id_of(cid);
        match group_defs.iter().position(|&g| g == d) {
            Some(i) => groups[i].push(cid),
            None => {
                group_defs.push(d);
                groups.push(vec![cid]);
            }
        }
    }
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let count = multiset_permutations(&sizes, MAX_SHUFFLE_WORLDS)?;

    let mut out = Vec::with_capacity(count as usize);
    let mut remaining = sizes;
    let mut seq = Vec::with_capacity(n);
    let mut failed = false;
    enumerate_orderings(&mut remaining, &mut seq, n, &mut |order: &[usize]| {
        let mut child = st.snapshot();
        while child.pop_pile_front(pile).is_some() {}
        let mut next = vec![0usize; groups.len()];
        for &g in order {
            let cid = groups[g][next[g]];
            next[g] += 1;
            let row = st.cards[cid.0 as usize];
            child.push_pile_back(pile, cid, crate::state::Zone::Deck, row.reveal_mask);
            child.cards[cid.0 as usize].zone = row.zone;
        }
        match child.apply_chance(spec, 0) {
            Ok(step) => out.push((child, step)),
            Err(_) => failed = true,
        }
    });
    if failed {
        return None;
    }
    debug_assert_eq!(out.len() as u128, count);
    Some(out)
}

fn enumerate_orderings(
    remaining: &mut [usize],
    seq: &mut Vec<usize>,
    n: usize,
    visit: &mut impl FnMut(&[usize]),
) {
    if seq.len() == n {
        visit(seq);
        return;
    }
    for g in 0..remaining.len() {
        if remaining[g] == 0 {
            continue;
        }
        remaining[g] -= 1;
        seq.push(g);
        enumerate_orderings(remaining, seq, n, visit);
        seq.pop();
        remaining[g] += 1;
    }
}

/// Completeness flags propagated from a subtree.
#[derive(Debug, Clone, Copy, Default)]
struct Cut {
    /// Some leaf was scored by the ply cap (result valid only at this depth).
    depth: bool,
    /// Some leaf was scored by budget exhaustion (never cache).
    budget: bool,
}

impl Cut {
    fn merge(&mut self, other: Self) {
        self.depth |= other.depth;
        self.budget |= other.budget;
    }
}

#[derive(Debug, Clone, Copy)]
struct PvStep {
    chooser: Seat,
    action: Action,
}

// ---------------------------------------------------------------------------
// Solver 1: deterministic lethal (OR/AND search over the transposition DAG)
// ---------------------------------------------------------------------------

struct LethalSearch<'a> {
    spec: &'a MatchSpec,
    cfg: PuzzleConfig,
    tt: HashMap<(u64, u16), (bool, Vec<PvStep>)>,
    nodes: u64,
    tt_hits: u64,
    exhausted: bool,
    shuffle_fallbacks: u64,
}

struct LethalNode {
    win: bool,
    cut: Cut,
    pv: Vec<PvStep>,
}

impl LethalNode {
    fn leaf(win: bool, cut: Cut) -> Self {
        Self {
            win,
            cut,
            pv: Vec::new(),
        }
    }
}

impl<'a> LethalSearch<'a> {
    fn new(spec: &'a MatchSpec, cfg: PuzzleConfig) -> Self {
        Self {
            spec,
            cfg,
            tt: HashMap::new(),
            nodes: 0,
            tt_hits: 0,
            exhausted: false,
            shuffle_fallbacks: 0,
        }
    }

    fn search(&mut self, st: &MatchState, step: StepOutcome, depth: u16) -> LethalNode {
        if let Some(win) = leaf_value(st, step, &self.cfg) {
            return LethalNode::leaf(win, Cut::default());
        }
        if depth == 0 {
            return LethalNode::leaf(
                false,
                Cut {
                    depth: true,
                    budget: false,
                },
            );
        }
        let hash = st.canonical_hash(self.spec, false);
        for (key_depth, depth_cut) in [(DEPTH_ANY, false), (depth, true)] {
            if let Some((win, pv)) = self.tt.get(&(hash, key_depth)) {
                self.tt_hits += 1;
                return LethalNode {
                    win: *win,
                    cut: Cut {
                        depth: depth_cut,
                        budget: false,
                    },
                    pv: pv.clone(),
                };
            }
        }
        if self.nodes >= self.cfg.max_nodes {
            self.exhausted = true;
            return LethalNode::leaf(
                false,
                Cut {
                    depth: false,
                    budget: true,
                },
            );
        }
        self.nodes += 1;

        let node = match step {
            StepOutcome::Decision { chooser } => self.decision(st, chooser, depth),
            StepOutcome::Chance {
                spec: chance,
                outcomes,
            } => self.chance(st, chance, outcomes, depth),
            StepOutcome::Terminal { .. } => unreachable!("terminal handled by leaf_value"),
        };

        if !node.cut.budget {
            let key_depth = if node.cut.depth { depth } else { DEPTH_ANY };
            self.tt
                .insert((hash, key_depth), (node.win, node.pv.clone()));
        }
        node
    }

    fn decision(&mut self, st: &MatchState, chooser: Seat, depth: u16) -> LethalNode {
        let actions = st.legal_actions(self.spec);
        let is_or = chooser == self.cfg.solver_seat;
        let mut cut = Cut::default();
        let mut first_pv: Option<Vec<PvStep>> = None;
        for &action in actions.as_slice() {
            let mut child = st.snapshot();
            let Ok(step) = child.apply_action(self.spec, action) else {
                continue;
            };
            let r = self.search(&child, step, depth - 1);
            let mut pv = Vec::with_capacity(r.pv.len() + 1);
            pv.push(PvStep { chooser, action });
            pv.extend_from_slice(&r.pv);
            if is_or {
                if r.win {
                    // A proven win is complete regardless of earlier failed siblings.
                    return LethalNode {
                        win: true,
                        cut: Cut {
                            depth: r.cut.depth,
                            budget: false,
                        },
                        pv,
                    };
                }
                cut.merge(r.cut);
            } else {
                if !r.win {
                    return LethalNode {
                        win: false,
                        cut: r.cut,
                        pv,
                    };
                }
                cut.depth |= r.cut.depth;
                first_pv.get_or_insert(pv);
            }
        }
        match first_pv {
            // AND node: every reply was a proven win.
            Some(pv) => LethalNode { win: true, cut, pv },
            // OR node with no winning move, or a decision with no applicable action.
            None => LethalNode::leaf(false, cut),
        }
    }

    fn chance(
        &mut self,
        st: &MatchState,
        chance: ChanceSpec,
        outcomes: u16,
        depth: u16,
    ) -> LethalNode {
        let Some(children) = chance_children(st, self.spec, chance, outcomes) else {
            self.shuffle_fallbacks += 1;
            return LethalNode::leaf(false, Cut::default());
        };
        // Deterministic lethal must win on every outcome (AND node).
        let mut cut = Cut::default();
        let mut first_pv: Option<Vec<PvStep>> = None;
        for (child, step) in &children {
            let r = self.search(child, *step, depth - 1);
            if !r.win {
                return LethalNode {
                    win: false,
                    cut: r.cut,
                    pv: r.pv,
                };
            }
            cut.depth |= r.cut.depth;
            first_pv.get_or_insert(r.pv);
        }
        match first_pv {
            Some(pv) => LethalNode { win: true, cut, pv },
            None => LethalNode::leaf(false, cut),
        }
    }
}

fn lethal_internal(
    state: &MatchState,
    spec: &MatchSpec,
    cfg: PuzzleConfig,
) -> (LethalResult, Vec<PvStep>) {
    let (root, step) = root_node(state, spec);
    let mut s = LethalSearch::new(spec, cfg);
    let node = s.search(&root, step, cfg.max_depth);
    let pv_steps = if node.win { node.pv } else { Vec::new() };
    let result = LethalResult {
        solvable: node.win,
        pv: pv_steps.iter().map(|p| p.action).collect(),
        nodes_expanded: s.nodes,
        budget_exhausted: s.exhausted,
        tt_hits: s.tt_hits,
        shuffle_fallbacks: s.shuffle_fallbacks,
    };
    (result, pv_steps)
}

/// Solver 1: is there a forced win for `cfg.solver_seat` within the horizon against
/// every opponent reply and every chance outcome?
pub fn solve_deterministic_lethal(
    state: &MatchState,
    spec: &MatchSpec,
    cfg: PuzzleConfig,
) -> LethalResult {
    lethal_internal(state, spec, cfg).0
}

// ---------------------------------------------------------------------------
// Solver 2: exact-rational expectimax
// ---------------------------------------------------------------------------

struct ExpectiSearch<'a> {
    spec: &'a MatchSpec,
    cfg: PuzzleConfig,
    tt: HashMap<(u64, u16), (Rational, Vec<Action>)>,
    nodes: u64,
    tt_hits: u64,
    exhausted: bool,
    shuffle_fallbacks: u64,
}

struct ExpectiNode {
    value: Rational,
    cut: Cut,
    line: Vec<Action>,
}

impl ExpectiNode {
    fn leaf(value: Rational, cut: Cut) -> Self {
        Self {
            value,
            cut,
            line: Vec::new(),
        }
    }
}

impl<'a> ExpectiSearch<'a> {
    fn search(&mut self, st: &MatchState, step: StepOutcome, depth: u16) -> ExpectiNode {
        if let Some(win) = leaf_value(st, step, &self.cfg) {
            let v = if win { Rational::ONE } else { Rational::ZERO };
            return ExpectiNode::leaf(v, Cut::default());
        }
        if depth == 0 {
            return ExpectiNode::leaf(
                Rational::ZERO,
                Cut {
                    depth: true,
                    budget: false,
                },
            );
        }
        let hash = st.canonical_hash(self.spec, false);
        for (key_depth, depth_cut) in [(DEPTH_ANY, false), (depth, true)] {
            if let Some((value, line)) = self.tt.get(&(hash, key_depth)) {
                self.tt_hits += 1;
                return ExpectiNode {
                    value: *value,
                    cut: Cut {
                        depth: depth_cut,
                        budget: false,
                    },
                    line: line.clone(),
                };
            }
        }
        if self.nodes >= self.cfg.max_nodes {
            self.exhausted = true;
            return ExpectiNode::leaf(
                Rational::ZERO,
                Cut {
                    depth: false,
                    budget: true,
                },
            );
        }
        self.nodes += 1;

        let node = match step {
            StepOutcome::Decision { chooser } => self.decision(st, chooser, depth),
            StepOutcome::Chance {
                spec: chance,
                outcomes,
            } => self.chance(st, chance, outcomes, depth),
            StepOutcome::Terminal { .. } => unreachable!("terminal handled by leaf_value"),
        };

        if !node.cut.budget {
            let key_depth = if node.cut.depth { depth } else { DEPTH_ANY };
            self.tt
                .insert((hash, key_depth), (node.value, node.line.clone()));
        }
        node
    }

    fn decision(&mut self, st: &MatchState, chooser: Seat, depth: u16) -> ExpectiNode {
        let actions = st.legal_actions(self.spec);
        let maximize = chooser == self.cfg.solver_seat;
        let mut best: Option<ExpectiNode> = None;
        let mut cut = Cut::default();
        for &action in actions.as_slice() {
            let mut child = st.snapshot();
            let Ok(step) = child.apply_action(self.spec, action) else {
                continue;
            };
            let r = self.search(&child, step, depth - 1);
            cut.merge(r.cut);
            let better = match &best {
                None => true,
                Some(b) if maximize => r.value > b.value,
                Some(b) => r.value < b.value,
            };
            if better {
                let mut line = Vec::with_capacity(r.line.len() + 1);
                line.push(action);
                line.extend_from_slice(&r.line);
                best = Some(ExpectiNode {
                    value: r.value,
                    cut: Cut::default(),
                    line,
                });
            }
            // The extreme value is attained exactly; remaining siblings cannot change it.
            let v = best.as_ref().map(|b| b.value);
            if (maximize && v == Some(Rational::ONE)) || (!maximize && v == Some(Rational::ZERO)) {
                break;
            }
        }
        match best {
            Some(mut b) => {
                b.cut = cut;
                b
            }
            None => ExpectiNode::leaf(Rational::ZERO, cut),
        }
    }

    fn chance(
        &mut self,
        st: &MatchState,
        chance: ChanceSpec,
        outcomes: u16,
        depth: u16,
    ) -> ExpectiNode {
        let Some(children) = chance_children(st, self.spec, chance, outcomes) else {
            self.shuffle_fallbacks += 1;
            return ExpectiNode::leaf(Rational::ZERO, Cut::default());
        };
        if children.is_empty() {
            return ExpectiNode::leaf(Rational::ZERO, Cut::default());
        }
        let mut cut = Cut::default();
        let mut values = Vec::with_capacity(children.len());
        let mut worst: Option<(Rational, Vec<Action>)> = None;
        for (child, step) in &children {
            let r = self.search(child, *step, depth - 1);
            cut.merge(r.cut);
            if worst.as_ref().is_none_or(|(w, _)| r.value < *w) {
                worst = Some((r.value, r.line));
            }
            values.push(r.value);
        }
        let value = if values.len() == 2 {
            Rational::avg_two(values[0], values[1])
        } else {
            let sum = values.iter().fold(Rational::ZERO, |acc, &v| acc + v);
            sum.div_int(values.len() as u128)
        };
        let line = worst.map(|(_, l)| l).unwrap_or_default();
        ExpectiNode { value, cut, line }
    }
}

/// Solver 2: exact optimal win probability for `cfg.solver_seat` (max over own
/// actions, min over opponent replies, exact mean over chance outcomes).
pub fn solve_max_win_prob(
    state: &MatchState,
    spec: &MatchSpec,
    cfg: PuzzleConfig,
) -> ExpectimaxResult {
    let (root, step) = root_node(state, spec);
    let mut s = ExpectiSearch {
        spec,
        cfg,
        tt: HashMap::new(),
        nodes: 0,
        tt_hits: 0,
        exhausted: false,
        shuffle_fallbacks: 0,
    };
    let node = s.search(&root, step, cfg.max_depth);
    ExpectimaxResult {
        win_prob: node.value,
        best_line: node.line,
        nodes_expanded: s.nodes,
        budget_exhausted: s.exhausted,
        tt_hits: s.tt_hits,
        shuffle_fallbacks: s.shuffle_fallbacks,
    }
}

// ---------------------------------------------------------------------------
// Solver 3: conformant hidden-information verifier
// ---------------------------------------------------------------------------

struct PlanCheck<'a> {
    spec: &'a MatchSpec,
    cfg: PuzzleConfig,
    nodes: u64,
    exhausted: bool,
}

impl PlanCheck<'_> {
    /// Does the fixed solver action sequence `plan[idx..]` win from here against every
    /// opponent reply and chance outcome? (Sound and conservative: the plan may not
    /// branch on observations.)
    fn wins(
        &mut self,
        st: &MatchState,
        step: StepOutcome,
        plan: &[Action],
        idx: usize,
        depth: u16,
    ) -> bool {
        if let Some(win) = leaf_value(st, step, &self.cfg) {
            return win;
        }
        if depth == 0 {
            return false;
        }
        if self.nodes >= self.cfg.max_nodes {
            self.exhausted = true;
            return false;
        }
        self.nodes += 1;
        match step {
            StepOutcome::Decision { chooser } if chooser == self.cfg.solver_seat => {
                let Some(&action) = plan.get(idx) else {
                    return false;
                };
                let mut child = st.snapshot();
                match child.apply_action(self.spec, action) {
                    Ok(next) => self.wins(&child, next, plan, idx + 1, depth - 1),
                    Err(_) => false,
                }
            }
            StepOutcome::Decision { .. } => {
                let actions = st.legal_actions(self.spec);
                let mut any = false;
                for &action in actions.as_slice() {
                    let mut child = st.snapshot();
                    let Ok(next) = child.apply_action(self.spec, action) else {
                        continue;
                    };
                    any = true;
                    if !self.wins(&child, next, plan, idx, depth - 1) {
                        return false;
                    }
                }
                any
            }
            StepOutcome::Chance {
                spec: chance,
                outcomes,
            } => {
                let Some(children) = chance_children(st, self.spec, chance, outcomes) else {
                    return false;
                };
                !children.is_empty()
                    && children
                        .iter()
                        .all(|(child, next)| self.wins(child, *next, plan, idx, depth - 1))
            }
            StepOutcome::Terminal { .. } => unreachable!("terminal handled by leaf_value"),
        }
    }
}

/// Solver 3: verify lethal across hidden-zone permutations consistent with the
/// solver's view (`clone_with_permuted_hidden(spec, cfg.solver_seat, seed)` per seed,
/// plus the given state itself).
///
/// `conformant` requires a single fixed sequence of solver actions that wins in every
/// world. Candidate plans are the solver actions of each world's full-information PV.
/// `worlds_solvable` / `unsolvable_seeds` report the weaker per-world solvability.
pub fn verify_conformant_lethal(
    state: &MatchState,
    spec: &MatchSpec,
    cfg: PuzzleConfig,
    perm_seeds: &[u64],
) -> ConformantResult {
    let mut worlds: Vec<(Option<u64>, MatchState)> = vec![(None, state.snapshot())];
    worlds.extend(perm_seeds.iter().map(|&seed| {
        (
            Some(seed),
            state.clone_with_permuted_hidden(spec, cfg.solver_seat, seed),
        )
    }));

    let mut nodes = 0u64;
    let mut exhausted = false;
    let mut worlds_solvable = 0usize;
    let mut unsolvable_seeds = Vec::new();
    let mut candidates: Vec<Vec<Action>> = Vec::new();
    for (seed, world) in &worlds {
        let (res, pv) = lethal_internal(world, spec, cfg);
        nodes += res.nodes_expanded;
        exhausted |= res.budget_exhausted;
        if res.solvable {
            worlds_solvable += 1;
            let plan: Vec<Action> = pv
                .iter()
                .filter(|p| p.chooser == cfg.solver_seat)
                .map(|p| p.action)
                .collect();
            if !candidates.contains(&plan) {
                candidates.push(plan);
            }
        } else if let Some(seed) = seed {
            unsolvable_seeds.push(*seed);
        }
    }

    let mut plan = Vec::new();
    let mut conformant = false;
    if worlds_solvable == worlds.len() {
        for candidate in candidates {
            let mut check = PlanCheck {
                spec,
                cfg,
                nodes: 0,
                exhausted: false,
            };
            let ok = worlds.iter().all(|(_, world)| {
                let (root, step) = root_node(world, spec);
                check.wins(&root, step, &candidate, 0, cfg.max_depth)
            });
            nodes += check.nodes;
            exhausted |= check.exhausted;
            if ok {
                conformant = true;
                plan = candidate;
                break;
            }
        }
    }

    ConformantResult {
        conformant,
        plan,
        worlds_checked: worlds.len(),
        worlds_solvable,
        unsolvable_seeds,
        nodes_expanded: nodes,
        budget_exhausted: exhausted,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{
        AttackDef, AttackEffect, CardDef, Element, EnergyCost, FormatConfig, PassiveEffect,
        SimpleEffect, Stage, Supertype, TrainerKind,
    };
    use crate::state::{
        ChanceKind, Phase, PromptKind, Zone, active_slot, bench_slot, hand_pile, prize_pile,
        reveal_bit_for,
    };

    // Synthetic, IP-free fixture vocabulary.
    const ENERGY: u16 = 0;
    const STRIKER: u16 = 1; // 60 damage for 1 energy
    const PIVOT: u16 = 2; // 10 damage free, retreat 1
    const FLIPPER: u16 = 3; // 20 (+30 on heads), free
    const CHIPPER: u16 = 4; // 10 (+40 on heads), free
    const TARGET: u16 = 5; // 50 hp, cannot attack or retreat without energy
    const TANK: u16 = 6; // 200 hp, cannot attack or retreat without energy
    const DRAW_ONE: u16 = 7; // Item: draw 1
    const INERT: u16 = 8; // Stage 1 of an absent species: never playable
    const RESHUFFLE: u16 = 9; // Item: shuffle hand into deck, draw 1

    fn creature(id: u16, hp: u16, retreat: u8, atk: Option<AttackDef>) -> CardDef {
        CardDef {
            id: CardDefId(id),
            species_id: 10 + id,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Colorless,
            hp,
            weakness: None,
            resistance: None,
            retreat_cost: retreat,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            trait_mask: 0,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            energy_provision: crate::spec::EnergyProvision::Standard,
            attacks: [atk, None],
            ability: None,
            stadium_ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive: PassiveEffect::None,
        }
    }

    fn attack(cost: u8, damage: u16, effect: AttackEffect) -> Option<AttackDef> {
        Some(AttackDef {
            cost: EnergyCost::colorless(cost),
            base_damage: damage,
            effect,
            program: None,
        })
    }

    fn item(id: u16, effect: SimpleEffect) -> CardDef {
        CardDef {
            supertype: Supertype::Trainer,
            stage: None,
            trainer_kind: Some(TrainerKind::Item),
            hp: 0,
            retreat_cost: 0,
            prize_value: 0,
            attacks: [None, None],
            trainer_effect: Some(effect),
            ..creature(id, 1, 0, None)
        }
    }

    fn spec_with_target_hp(target_hp: u16) -> MatchSpec {
        let mut inert = creature(INERT, 90, 1, None);
        inert.stage = Some(Stage::Stage1);
        inert.evolves_from_species = Some(999);
        let defs = vec![
            CardDef::basic_energy(CardDefId(ENERGY), 1, Element::Fire),
            creature(STRIKER, 100, 1, attack(1, 60, AttackEffect::None)),
            creature(PIVOT, 100, 1, attack(0, 10, AttackEffect::None)),
            creature(
                FLIPPER,
                100,
                1,
                attack(
                    0,
                    20,
                    AttackEffect::CoinFlipBonusDamage { bonus_damage: 30 },
                ),
            ),
            creature(
                CHIPPER,
                100,
                1,
                attack(
                    0,
                    10,
                    AttackEffect::CoinFlipBonusDamage { bonus_damage: 40 },
                ),
            ),
            creature(TARGET, target_hp, 3, attack(3, 10, AttackEffect::None)),
            creature(TANK, 200, 3, attack(3, 10, AttackEffect::None)),
            item(DRAW_ONE, SimpleEffect::Draw { count: 1 }),
            inert,
            item(RESHUFFLE, SimpleEffect::ShuffleHandAndDraw { count: 1 }),
        ];
        let format = FormatConfig {
            deck_size_per_seat: 12,
            opening_hand_size: 4,
            prizes_per_seat: 2,
            bench_limit: 5,
            turn_limit: 0,
            allow_turn1_supporter: true,
            allow_turn1_attack: true,
            ..FormatConfig::TIER_0A_MICRO
        };
        let ids = |v: &[u16]| v.iter().map(|&d| CardDefId(d)).collect::<Vec<_>>();
        let p0 = ids(&[
            ENERGY, ENERGY, ENERGY, ENERGY, STRIKER, PIVOT, FLIPPER, CHIPPER, DRAW_ONE, RESHUFFLE,
            INERT, INERT,
        ]);
        let p1 = ids(&[
            TARGET, TARGET, TARGET, TANK, INERT, INERT, INERT, INERT, INERT, INERT, INERT, INERT,
        ]);
        MatchSpec::new(format, defs, &p0, &p1).expect("fixture spec")
    }

    #[derive(Default)]
    struct SeatSetup<'a> {
        /// (def, attached energy count)
        active: (u16, u8),
        bench: &'a [(u16, u8)],
        hand: &'a [u16],
        prizes: &'a [u16],
        /// Deck cards forced to the top, in draw order; the rest keep list order.
        deck_top: &'a [u16],
    }

    fn take(st: &mut MatchState, spec: &MatchSpec, seat: Seat, def: u16) -> CardId {
        let cid = st
            .find_first_in_pile_by_def(spec, deck_pile(seat), CardDefId(def))
            .expect("fixture card available in deck");
        st.remove_from_pile(deck_pile(seat), cid);
        cid
    }

    fn place(
        st: &mut MatchState,
        spec: &MatchSpec,
        seat: Seat,
        slot: usize,
        (def, energy): (u16, u8),
    ) {
        let cid = take(st, spec, seat, def);
        st.place_basic_on_slot(slot, cid, false);
        for _ in 0..energy {
            let e = take(st, spec, seat, ENERGY);
            st.attach_card_to_slot(slot, e, Zone::AttachedEnergy);
        }
    }

    /// Main-phase position on turn 3 with P0 to act; every physical card conserved.
    fn position(spec: &MatchSpec, p0: SeatSetup<'_>, p1: SeatSetup<'_>) -> MatchState {
        let mut st = MatchState::new_initial(spec, 4242, 7, Seat::P0);
        st.header.turn = 3;
        for (seat, setup) in [(Seat::P0, &p0), (Seat::P1, &p1)] {
            place(&mut st, spec, seat, active_slot(seat), setup.active);
            for (i, &b) in setup.bench.iter().enumerate() {
                place(&mut st, spec, seat, bench_slot(seat, i), b);
            }
            for &d in setup.hand {
                let cid = take(&mut st, spec, seat, d);
                st.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
            }
            for &d in setup.prizes {
                let cid = take(&mut st, spec, seat, d);
                st.push_pile_back(prize_pile(seat), cid, Zone::Prizes, 0);
            }
            let top: Vec<CardId> = setup
                .deck_top
                .iter()
                .map(|&d| take(&mut st, spec, seat, d))
                .collect();
            let mut rest = Vec::new();
            while let Some(cid) = st.pop_pile_front(deck_pile(seat)) {
                rest.push(cid);
            }
            for cid in top.into_iter().chain(rest) {
                st.push_pile_back(deck_pile(seat), cid, Zone::Deck, 0);
            }
        }
        st.header.active_seat = Seat::P0 as u8;
        st.header.chooser = Seat::P0 as u8;
        st.header.phase = Phase::Main as u8;
        st.header.prompt_kind = PromptKind::MainAction as u8;
        st.header.chance_kind = ChanceKind::None as u8;
        st.verify_invariants().expect("fixture invariants");
        assert_eq!(st.total_card_count(), 24);
        st
    }

    const P0_PRIZES: &[u16] = &[INERT, INERT];
    const P1_PRIZES: &[u16] = &[INERT, INERT];
    /// Opponent turn-start draws in multi-turn puzzles: dead cards, so the opponent can
    /// only pass (a drawn Basic could be benched and dodge the "no board" win).
    const P1_DRAWS: &[u16] = &[INERT, INERT];

    /// Pivot (1 energy) active, Striker benched, 1 energy in hand vs. a lone Target.
    /// Lethal requires attaching to the bench Striker, retreating, then attacking.
    fn retreat_puzzle(spec: &MatchSpec) -> MatchState {
        position(
            spec,
            SeatSetup {
                active: (PIVOT, 1),
                bench: &[(STRIKER, 0)],
                hand: &[ENERGY],
                prizes: P0_PRIZES,
                ..SeatSetup::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..SeatSetup::default()
            },
        )
    }

    fn lone_attacker(spec: &MatchSpec, attacker: u16) -> MatchState {
        position(
            spec,
            SeatSetup {
                active: (attacker, 0),
                prizes: P0_PRIZES,
                ..SeatSetup::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                deck_top: P1_DRAWS,
                ..SeatSetup::default()
            },
        )
    }

    // --- Rational ---

    #[test]
    fn rational_reduces_and_averages_exactly() {
        let half = Rational::new(2, 4);
        assert_eq!((half.num, half.den), (1, 2));
        assert_eq!(Rational::new(0, 9), Rational::ZERO);
        assert_eq!((Rational::new(0, 9).num, Rational::new(0, 9).den), (0, 1));
        assert_eq!(
            Rational::avg_two(Rational::ZERO, Rational::ONE),
            Rational::new(1, 2)
        );
        let three_quarters = Rational::avg_two(half, Rational::ONE);
        assert_eq!((three_quarters.num, three_quarters.den), (3, 4));
        let five_eighths = Rational::avg_two(three_quarters, half);
        assert_eq!((five_eighths.num, five_eighths.den), (5, 8));
        assert_eq!(Rational::new(1, 3) + Rational::new(1, 6), half);
        assert_eq!(Rational::new(3, 4).div_int(3), Rational::new(1, 4));
        assert_eq!(Rational::ZERO.div_int(7), Rational::ZERO);
        assert_eq!(five_eighths.to_string(), "5/8");
    }

    #[test]
    fn rational_ordering_is_exact_and_overflow_free() {
        let half = Rational::new(1, 2);
        let five_eighths = Rational::new(5, 8);
        let three_quarters = Rational::new(3, 4);
        assert!(Rational::ZERO < half && half < five_eighths && five_eighths < three_quarters);
        assert!(three_quarters < Rational::ONE);
        assert_eq!(five_eighths.max(three_quarters), three_quarters);
        // Cross-multiplication would overflow u128 here.
        let big = u128::MAX / 3;
        let a = Rational::new(big - 1, big);
        let b = Rational::new(big - 2, big - 1);
        assert!(b < a);
        assert_eq!(Rational { num: 2, den: 4 }, Rational::new(1, 2));
        // GCD-before-multiply keeps huge power-of-two denominators in range.
        let tiny = Rational::new(1, 1u128 << 120);
        assert_eq!(tiny + tiny, Rational::new(1, 1u128 << 119));
        assert_eq!(Rational::avg_two(tiny, tiny), tiny);
    }

    // --- Solver 1 ---

    #[test]
    fn lethal_finds_attach_retreat_attack_pv() {
        let spec = spec_with_target_hp(50);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        let res = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(res.solvable);
        assert!(!res.budget_exhausted);
        let striker_bench = bench_slot(Seat::P0, 0) as u8;
        assert_eq!(
            res.pv,
            vec![
                Action::AttachEnergy {
                    def_id: CardDefId(ENERGY),
                    slot: striker_bench
                },
                Action::Retreat {
                    bench_slot: striker_bench
                },
                Action::Attack { attack_idx: 0 },
            ]
        );
        // Replaying the PV really wins.
        let mut replay = st.snapshot();
        let mut last = None;
        for &a in &res.pv {
            last = Some(replay.apply_action(&spec, a).expect("pv legal"));
        }
        assert_eq!(
            last,
            Some(StepOutcome::Terminal {
                outcome: MatchOutcome::Winner(Seat::P0)
            })
        );
    }

    #[test]
    fn transpositions_are_deduplicated_in_exhaustive_search() {
        // 70 hp survives the 60-damage line, forcing exhaustive search of all orders.
        // Attach-to-Pivot-then-retreat and retreat-then-attach-to-benched-Pivot reach the
        // same canonical state, so the TT must collapse those move orders.
        let spec = spec_with_target_hp(70);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        let res = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(!res.solvable);
        assert!(res.pv.is_empty());
        assert!(res.tt_hits > 0);
        // A tiny budget is reported and never fabricates a win.
        let starved = solve_deterministic_lethal(
            &st,
            &spec,
            PuzzleConfig {
                max_nodes: 2,
                ..cfg
            },
        );
        assert!(starved.budget_exhausted && !starved.solvable);
        assert!(starved.nodes_expanded <= 2);
    }

    #[test]
    fn unsolvable_puzzle_rejected_by_both_solvers() {
        let spec = spec_with_target_hp(70);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        let ev = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!(ev.win_prob, Rational::ZERO);
        assert_eq!((ev.win_prob.num, ev.win_prob.den), (0, 1));
        assert!(!ev.budget_exhausted);
    }

    #[test]
    fn depth_cap_is_a_conservative_loss() {
        let spec = spec_with_target_hp(50);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig {
            max_depth: 2,
            ..PuzzleConfig::lethal_this_turn(&st)
        };
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        let cfg = PuzzleConfig {
            max_depth: 3,
            ..cfg
        };
        assert!(solve_deterministic_lethal(&st, &spec, cfg).solvable);
    }

    /// Striker KOs the Target on turn 3 (one prize left), the opponent promotes, passes
    /// turn 4, and Striker must KO the promoted creature on turn 5.
    fn promotion_puzzle(spec: &MatchSpec, p1_bench: &[(u16, u8)]) -> MatchState {
        position(
            spec,
            SeatSetup {
                active: (STRIKER, 1),
                prizes: &[INERT, INERT],
                ..SeatSetup::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                bench: p1_bench,
                prizes: P1_PRIZES,
                deck_top: P1_DRAWS,
                ..SeatSetup::default()
            },
        )
    }

    #[test]
    fn opponent_promotion_is_an_and_node() {
        let spec = spec_with_target_hp(50);
        let st = promotion_puzzle(&spec, &[(TANK, 0), (TARGET, 0)]);
        let cfg = PuzzleConfig::lethal_this_turn(&st).with_extra_turns(2);
        let res = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(!res.solvable, "opponent can promote the tank to survive");
        assert_eq!(solve_max_win_prob(&st, &spec, cfg).win_prob, Rational::ZERO);

        let st = promotion_puzzle(&spec, &[(TARGET, 0), (TARGET, 0)]);
        let res = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(res.solvable, "both promotion targets fall: {res:?}");
        assert!(!res.budget_exhausted);
        assert_eq!(res.pv.first(), Some(&Action::Attack { attack_idx: 0 }));
        assert!(
            res.pv
                .iter()
                .any(|a| matches!(a, Action::ChooseSlot { .. })),
            "pv records the opponent's promotion reply: {:?}",
            res.pv
        );
        assert_eq!(solve_max_win_prob(&st, &spec, cfg).win_prob, Rational::ONE);
        // A this-turn horizon cannot reach the second KO.
        let this_turn = PuzzleConfig::lethal_this_turn(&st);
        assert!(!solve_deterministic_lethal(&st, &spec, this_turn).solvable);
    }

    // --- Solver 2 ---

    #[test]
    fn single_coin_flip_is_exactly_one_half() {
        let spec = spec_with_target_hp(50);
        let st = lone_attacker(&spec, FLIPPER);
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        let ev = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!((ev.win_prob.num, ev.win_prob.den), (1, 2));
        assert_eq!(ev.best_line, vec![Action::Attack { attack_idx: 0 }]);
        assert!(!ev.budget_exhausted);
    }

    #[test]
    fn second_chance_next_turn_is_exactly_three_quarters() {
        // Heads now (50) KOs; tails leaves 10 damage, and only heads next turn finishes.
        let spec = spec_with_target_hp(50);
        let st = lone_attacker(&spec, CHIPPER);
        let cfg = PuzzleConfig::lethal_this_turn(&st).with_extra_turns(2);
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        let ev = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!((ev.win_prob.num, ev.win_prob.den), (3, 4));
        assert_eq!(
            ev.best_line.first(),
            Some(&Action::Attack { attack_idx: 0 })
        );
        assert_eq!(ev.best_line.last(), Some(&Action::Attack { attack_idx: 0 }));
        // Horizon limited to this turn: exactly one half.
        let one_turn = solve_max_win_prob(&st, &spec, PuzzleConfig::lethal_this_turn(&st));
        assert_eq!(one_turn.win_prob, Rational::new(1, 2));
    }

    #[test]
    fn macro_shuffle_is_enumerated_exactly() {
        // Reshuffle (deck: 4 energy, chipper, draw-one, 2 inert) then draw 1. Win iff the
        // top card is energy (4/8), or draw-one followed by energy (1/8 * 4/7) = 4/7.
        let spec = spec_with_target_hp(50);
        let st = position(
            &spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[RESHUFFLE],
                prizes: &[PIVOT, FLIPPER],
                ..SeatSetup::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..SeatSetup::default()
            },
        );
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        let ev = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!(ev.shuffle_fallbacks, 0);
        assert!(!ev.budget_exhausted);
        assert_eq!((ev.win_prob.num, ev.win_prob.den), (4, 7));
        assert_eq!(
            ev.best_line.first(),
            Some(&Action::PlayTrainer {
                def_id: CardDefId(RESHUFFLE)
            })
        );
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        assert_eq!(
            multiset_permutations(&[4, 1, 1, 2], MAX_SHUFFLE_WORLDS),
            Some(840)
        );
        assert_eq!(multiset_permutations(&[1; 8], 100), None);
    }

    // --- Solver 3 ---

    const SEEDS: &[u64] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

    #[test]
    fn conformant_passes_on_open_board_lethal() {
        let spec = spec_with_target_hp(50);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        let res = verify_conformant_lethal(&st, &spec, cfg, SEEDS);
        assert!(res.conformant, "{res:?}");
        assert_eq!(res.worlds_checked, SEEDS.len() + 1);
        assert_eq!(res.worlds_solvable, res.worlds_checked);
        assert!(res.unsolvable_seeds.is_empty());
        assert_eq!(res.plan, solve_deterministic_lethal(&st, &spec, cfg).pv);
    }

    #[test]
    fn conformant_fails_when_lethal_needs_unrevealed_top_card() {
        // Striker has no energy; draw-one finds the energy only if it is on top.
        let spec = spec_with_target_hp(50);
        let st = position(
            &spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[DRAW_ONE],
                prizes: P0_PRIZES,
                deck_top: &[ENERGY],
                ..SeatSetup::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..SeatSetup::default()
            },
        );
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        let open = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(open.solvable, "open-info solver sees the energy on top");
        assert_eq!(
            open.pv,
            vec![
                Action::PlayTrainer {
                    def_id: CardDefId(DRAW_ONE)
                },
                Action::AttachEnergy {
                    def_id: CardDefId(ENERGY),
                    slot: active_slot(Seat::P0) as u8
                },
                Action::Attack { attack_idx: 0 },
            ]
        );
        let res = verify_conformant_lethal(&st, &spec, cfg, SEEDS);
        assert!(!res.conformant, "{res:?}");
        assert!(res.plan.is_empty());
        assert!(
            !res.unsolvable_seeds.is_empty(),
            "some hidden world hides the energy"
        );
        assert!(res.worlds_solvable < res.worlds_checked);
        assert!(!res.budget_exhausted);
    }
}
