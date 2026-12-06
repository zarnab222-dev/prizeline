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
//! - **Turn horizon.** Any state whose
//!   `turn() > cfg.max_turn` is a loss (the solver failed to win in time).
//! - **Ply cap.** Every `Decision` or `Chance` node consumes one unit of
//!   `cfg.max_depth`. A node reached with zero remaining depth is a loss.
//! - **Adversary.** Every opponent decision (including mandatory prompts such as
//!   `PromoteBenched` during the solver's turn) is an `AND` / `min` node, so a forced
//!   win holds against every reply.
//! - **Chance.** `ChanceSpec::FairCoin` enumerates its outcomes exactly.
//!   `ChanceSpec::MacroShuffle` is enumerated exactly over every *distinct* ordering
//!   of the shuffled pile's (definition, owner) pairs when that count is at most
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
use crate::state::{ChanceKind, MatchState, deck_pile, prize_pile, shuffle_buf_pile};
use crate::view::Action;
use crate::{CardId, ChanceSpec, MAX_CARDS, MatchOutcome, Seat, StepOutcome};

/// Largest number of distinct pile orderings a `MacroShuffle` node is expanded into.
pub const MAX_SHUFFLE_WORLDS: u128 = 5_040;

// ---------------------------------------------------------------------------
// Exact rationals
// ---------------------------------------------------------------------------

/// Exact non-negative rational probability. Invariant: `den > 0` and
/// `gcd(num, den) == 1` (construct through [`Rational::new`] to maintain it).
#[derive(Debug, Clone, Copy)]
pub struct Rational {
    num: u128,
    den: u128,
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

    pub const fn checked_new(num: u128, den: u128) -> Option<Self> {
        if den == 0 {
            None
        } else {
            Some(Self::new(num, den))
        }
    }

    pub const fn num(&self) -> u128 {
        self.num
    }
    pub const fn den(&self) -> u128 {
        self.den
    }

    fn fast_add(self, rhs: Self) -> Option<Self> {
        let g = gcd(self.den, rhs.den);
        let scale = rhs.den / g;
        let num = self
            .num
            .checked_mul(scale)?
            .checked_add(rhs.num.checked_mul(self.den / g)?)?;
        Some(Self::new(num, self.den.checked_mul(scale)?))
    }

    /// Returns None only if the reduced sum exceeds the public representation.
    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.fast_add(rhs)
            .or_else(|| exact_sum_divided(&[self, rhs], 1))
    }

    /// Exact `self / k` for a positive integer `k`, cancelling `gcd(num, k)` first.
    pub fn checked_div_int(self, k: u128) -> Option<Self> {
        if k == 0 {
            return None;
        }
        let g = gcd(self.num, k);
        let den = self.den.checked_mul(k / g)?;
        Some(Self::new(self.num / g, den))
    }

    /// Exact `self / k`. Panics on zero division or `u128` overflow.
    pub fn div_int(self, k: u128) -> Self {
        self.checked_div_int(k)
            .expect("zero divisor or rational overflow")
    }

    /// Exact mean of two values: `(a + b) / 2`.
    pub fn avg_two(a: Self, b: Self) -> Self {
        checked_mean(&[a, b]).expect("reduced mean exceeds u128")
    }

    /// Lossy conversion for display and logging only.
    pub fn to_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }
}

// Little-endian base-2^32 limbs for the rare case where an intermediate
// sum or common denominator overflows before reduction. All divisors are
// single u128 values, including the cancellation factor at each addition.
#[derive(Clone)]
struct Natural(Vec<u32>);

impl Natural {
    fn from_word(mut word: u128) -> Self {
        let mut limbs = Vec::new();
        while word != 0 {
            limbs.push(word as u32);
            word >>= 32;
        }
        Self(limbs)
    }

    fn into_word(self) -> Option<u128> {
        (self.0.len() <= 4).then(|| {
            self.0
                .iter()
                .rev()
                .fold(0, |n, &v| (n << 32) | u128::from(v))
        })
    }

    fn times(&self, word: u128) -> Self {
        let digits = Self::from_word(word);
        let mut out = vec![0; self.0.len() + digits.0.len()];
        for (i, &x) in self.0.iter().enumerate() {
            let mut carry = 0;
            for (j, &y) in digits.0.iter().enumerate() {
                let n = u64::from(x) * u64::from(y) + u64::from(out[i + j]) + carry;
                out[i + j] = n as u32;
                carry = n >> 32;
            }
            if carry != 0 {
                out[i + digits.0.len()] = carry as u32;
            }
        }
        while out.last() == Some(&0) {
            out.pop();
        }
        Self(out)
    }

    fn add(&mut self, rhs: &Self) {
        self.0.resize(self.0.len().max(rhs.0.len()), 0);
        let mut carry = 0;
        for (i, digit) in self.0.iter_mut().enumerate() {
            let sum = u64::from(*digit) + u64::from(rhs.0.get(i).copied().unwrap_or(0)) + carry;
            *digit = sum as u32;
            carry = sum >> 32;
        }
        if carry != 0 {
            self.0.push(carry as u32);
        }
    }

    fn div_rem(&self, divisor: u128) -> (Self, u128) {
        if divisor == 1 {
            return (self.clone(), 0);
        }
        let mut quotient = self.clone();
        let mut rem = 0u128;
        for digit in quotient.0.iter_mut().rev() {
            let input = *digit;
            *digit = 0;
            for bit in (0..32).rev() {
                let high = rem >> 127;
                rem = (rem << 1) | u128::from((input >> bit) & 1);
                if high != 0 || rem >= divisor {
                    rem = rem.wrapping_sub(divisor);
                    *digit |= 1 << bit;
                }
            }
        }
        while quotient.0.last() == Some(&0) {
            quotient.0.pop();
        }
        (quotient, rem)
    }
}

fn exact_sum_divided(values: &[Rational], divisor: u128) -> Option<Rational> {
    let mut num = Natural::from_word(0);
    let mut den = Natural::from_word(1);
    for &v in values {
        let g = gcd(den.div_rem(v.den).1, v.den);
        let base = den.div_rem(g).0;
        num = num.times(v.den / g);
        num.add(&base.times(v.num));
        let cancel = gcd(num.div_rem(g).1, g);
        num = num.div_rem(cancel).0;
        den = base.times(v.den / cancel);
    }
    let cancel = gcd(num.div_rem(divisor).1, divisor);
    Rational::checked_new(
        num.div_rem(cancel).0.into_word()?,
        den.times(divisor / cancel).into_word()?,
    )
}

fn checked_mean(values: &[Rational]) -> Option<Rational> {
    let count = values.len() as u128;
    values
        .iter()
        .try_fold(Rational::ZERO, |sum, &v| sum.fast_add(v))
        .and_then(|sum| sum.checked_div_int(count))
        .or_else(|| exact_sum_divided(values, count))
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
    pub resolution_errors: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectimaxResult {
    /// Optimal win probability, a lower bound on budget exhaustion, fallback or resolution error.
    pub win_prob: Rational,
    /// Best solver line against the minimizing opponent, following the lowest-value
    /// (first on ties) outcome at chance nodes.
    pub best_line: Vec<Action>,
    pub nodes_expanded: u64,
    pub budget_exhausted: bool,
    pub tt_hits: u64,
    pub shuffle_fallbacks: u64,
    pub resolution_errors: u64,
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
    /// Seeds for which a resource limit or resolution failure left a check inconclusive.
    pub unresolved_seeds: Vec<u64>,
    pub shuffle_fallbacks: u64,
    pub resolution_errors: u64,
    pub nodes_expanded: u64,
    pub budget_exhausted: bool,
}

// ---------------------------------------------------------------------------
// Shared traversal helpers
// ---------------------------------------------------------------------------

/// Terminal / horizon scoring: `Some(win)` at a leaf, `None` for interior nodes.
fn leaf_value(st: &MatchState, step: StepOutcome, cfg: &PuzzleConfig) -> Option<bool> {
    match step {
        _ if st.turn() > cfg.max_turn => Some(false),
        StepOutcome::Terminal { outcome } => Some(outcome == MatchOutcome::Winner(cfg.solver_seat)),
        _ => None,
    }
}

fn root_node(state: &MatchState, spec: &MatchSpec) -> (MatchState, StepOutcome) {
    let mut st = state.snapshot();
    let step = st.advance(spec);
    (st, step)
}

#[derive(Debug)]
enum ChanceFailure {
    ShuffleFallback,
    Resolution,
}

impl ChanceFailure {
    fn record(self, shuffle_fallbacks: &mut u64, resolution_errors: &mut u64) {
        match self {
            Self::ShuffleFallback => *shuffle_fallbacks += 1,
            Self::Resolution => *resolution_errors += 1,
        }
    }
}

/// Equally weighted children of a chance node, or the reason for a conservative loss.
fn chance_children(
    st: &MatchState,
    spec: &MatchSpec,
    chance: ChanceSpec,
    outcomes: u16,
    remaining_nodes: u64,
) -> Result<Vec<(MatchState, StepOutcome)>, ChanceFailure> {
    match chance {
        ChanceSpec::FairCoin | ChanceSpec::UniformChoice => (0..outcomes)
            .map(|i| {
                let mut child = st.snapshot();
                child
                    .apply_chance(spec, i)
                    .map(|step| (child, step))
                    .map_err(|_| ChanceFailure::Resolution)
            })
            .collect(),
        ChanceSpec::MacroShuffle { seat, .. } => shuffle_children(st, spec, seat, remaining_nodes),
        ChanceSpec::OpeningDeal => Err(ChanceFailure::ShuffleFallback),
    }
}

/// Distinct multiset permutations of `sizes`, or `None` above `cap`.
fn multiset_permutations(sizes: &[usize], cap: u128) -> Option<u128> {
    if cap == 0 {
        return None;
    }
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
    remaining_nodes: u64,
) -> Result<Vec<(MatchState, StepOutcome)>, ChanceFailure> {
    let pile = match ChanceKind::from_u8(st.header.chance_kind) {
        ChanceKind::ShuffleDeck => deck_pile(seat),
        ChanceKind::ShuffleHandToBottom => shuffle_buf_pile(seat),
        ChanceKind::ShufflePrizesToBottom => prize_pile(seat),
        _ => return Err(ChanceFailure::ShuffleFallback),
    };
    let mut buf = [CardId(0); MAX_CARDS];
    let n = st.collect_pile(pile, &mut buf);
    let mut group_defs: Vec<(CardDefId, u8)> = Vec::new();
    let mut groups: Vec<Vec<CardId>> = Vec::new();
    for &cid in &buf[..n] {
        let d = (spec.def_id_of(cid), st.cards[cid.0 as usize].owner);
        match group_defs.iter().position(|&g| g == d) {
            Some(i) => groups[i].push(cid),
            None => {
                group_defs.push(d);
                groups.push(vec![cid]);
            }
        }
    }
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    bounded_orderings(sizes, remaining_nodes, |order| {
        let mut child = st.snapshot();
        while child.pop_pile_front(pile).is_some() {}
        let mut next = vec![0usize; groups.len()];
        for &g in order {
            let cid = groups[g][next[g]];
            next[g] += 1;
            let row = st.cards[cid.0 as usize];
            let zone = match ChanceKind::from_u8(st.header.chance_kind) {
                ChanceKind::ShufflePrizesToBottom => crate::state::Zone::Prizes,
                ChanceKind::ShuffleHandToBottom => crate::state::Zone::TempReveal,
                _ => crate::state::Zone::Deck,
            };
            child.push_pile_back(pile, cid, zone, row.reveal_mask);
            child.cards[cid.0 as usize].flags = row.flags;
        }
        let step = child
            .apply_chance(spec, 0)
            .map_err(|_| ChanceFailure::Resolution)?;
        Ok((child, step))
    })
}

fn bounded_orderings<T>(
    mut sizes: Vec<usize>,
    remaining_nodes: u64,
    materialize: impl Fn(&[usize]) -> Result<T, ChanceFailure>,
) -> Result<Vec<T>, ChanceFailure> {
    let cap = MAX_SHUFFLE_WORLDS.min(remaining_nodes.into());
    let count = multiset_permutations(&sizes, cap).ok_or(ChanceFailure::ShuffleFallback)?;
    let mut children = Vec::with_capacity(count as usize);
    let n = sizes.iter().sum();
    enumerate_orderings(&mut sizes, &mut Vec::with_capacity(n), n, &mut |order| {
        children.push(materialize(order)?);
        Ok(())
    })?;
    Ok(children)
}

fn enumerate_orderings(
    remaining: &mut [usize],
    seq: &mut Vec<usize>,
    n: usize,
    visit: &mut impl FnMut(&[usize]) -> Result<(), ChanceFailure>,
) -> Result<(), ChanceFailure> {
    if seq.len() == n {
        return visit(seq);
    }
    for g in 0..remaining.len() {
        if remaining[g] == 0 {
            continue;
        }
        remaining[g] -= 1;
        seq.push(g);
        enumerate_orderings(remaining, seq, n, visit)?;
        seq.pop();
        remaining[g] += 1;
    }
    Ok(())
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
    resolution_errors: u64,
}

struct LethalNode {
    win: bool,
    pv: Vec<PvStep>,
}

impl LethalNode {
    fn leaf(win: bool) -> Self {
        Self {
            win,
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
            resolution_errors: 0,
        }
    }

    fn search(&mut self, st: &MatchState, step: StepOutcome, depth: u16) -> LethalNode {
        if let Some(win) = leaf_value(st, step, &self.cfg) {
            return LethalNode::leaf(win);
        }
        if depth == 0 {
            return LethalNode::leaf(false);
        }
        let hash = st.canonical_hash(self.spec, false);
        if let Some((win, pv)) = self.tt.get(&(hash, depth)) {
            self.tt_hits += 1;
            return LethalNode {
                win: *win,
                pv: pv.clone(),
            };
        }
        if self.nodes >= self.cfg.max_nodes {
            self.exhausted = true;
            return LethalNode::leaf(false);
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

        if !self.exhausted {
            self.tt.insert((hash, depth), (node.win, node.pv.clone()));
        }
        node
    }

    fn decision(&mut self, st: &MatchState, chooser: Seat, depth: u16) -> LethalNode {
        let actions = st.legal_actions(self.spec);
        let is_or = chooser == self.cfg.solver_seat;
        let mut first_pv: Option<Vec<PvStep>> = None;
        for &action in actions.as_slice() {
            let mut child = st.snapshot();
            let Ok(step) = child.apply_action(self.spec, action) else {
                self.resolution_errors += 1;
                if !is_or {
                    return LethalNode::leaf(false);
                }
                continue;
            };
            let r = self.search(&child, step, depth - 1);
            let mut pv = Vec::with_capacity(r.pv.len() + 1);
            pv.push(PvStep { chooser, action });
            pv.extend_from_slice(&r.pv);
            if is_or {
                if r.win {
                    // A proven win is complete regardless of earlier failed siblings.
                    return LethalNode { win: true, pv };
                }
            } else {
                if !r.win {
                    return LethalNode { win: false, pv };
                }
                first_pv.get_or_insert(pv);
            }
        }
        match first_pv {
            // AND node: every reply was a proven win.
            Some(pv) => LethalNode { win: true, pv },
            // OR node with no winning move, or a decision with no applicable action.
            None => LethalNode::leaf(false),
        }
    }

    fn chance(
        &mut self,
        st: &MatchState,
        chance: ChanceSpec,
        outcomes: u16,
        depth: u16,
    ) -> LethalNode {
        let children = match chance_children(
            st,
            self.spec,
            chance,
            outcomes,
            self.cfg.max_nodes - self.nodes,
        ) {
            Ok(children) => children,
            Err(failure) => {
                failure.record(&mut self.shuffle_fallbacks, &mut self.resolution_errors);
                return LethalNode::leaf(false);
            }
        };
        // Deterministic lethal must win on every outcome (AND node).
        let mut first_pv: Option<Vec<PvStep>> = None;
        for (child, step) in &children {
            let r = self.search(child, *step, depth - 1);
            if !r.win {
                return LethalNode {
                    win: false,
                    pv: r.pv,
                };
            }
            first_pv.get_or_insert(r.pv);
        }
        match first_pv {
            Some(pv) => LethalNode { win: true, pv },
            None => LethalNode::leaf(false),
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
        resolution_errors: s.resolution_errors,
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
    resolution_errors: u64,
}

struct ExpectiNode {
    value: Rational,
    line: Vec<Action>,
}

impl ExpectiNode {
    fn leaf(value: Rational) -> Self {
        Self {
            value,
            line: Vec::new(),
        }
    }
}

impl<'a> ExpectiSearch<'a> {
    fn search(&mut self, st: &MatchState, step: StepOutcome, depth: u16) -> ExpectiNode {
        if let Some(win) = leaf_value(st, step, &self.cfg) {
            let v = if win { Rational::ONE } else { Rational::ZERO };
            return ExpectiNode::leaf(v);
        }
        if depth == 0 {
            return ExpectiNode::leaf(Rational::ZERO);
        }
        let hash = st.canonical_hash(self.spec, false);
        if let Some((value, line)) = self.tt.get(&(hash, depth)) {
            self.tt_hits += 1;
            return ExpectiNode {
                value: *value,
                line: line.clone(),
            };
        }
        if self.nodes >= self.cfg.max_nodes {
            self.exhausted = true;
            return ExpectiNode::leaf(Rational::ZERO);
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

        if !self.exhausted {
            self.tt
                .insert((hash, depth), (node.value, node.line.clone()));
        }
        node
    }

    fn decision(&mut self, st: &MatchState, chooser: Seat, depth: u16) -> ExpectiNode {
        let actions = st.legal_actions(self.spec);
        let maximize = chooser == self.cfg.solver_seat;
        let mut best: Option<ExpectiNode> = None;
        for &action in actions.as_slice() {
            let mut child = st.snapshot();
            let Ok(step) = child.apply_action(self.spec, action) else {
                self.resolution_errors += 1;
                if !maximize {
                    return ExpectiNode::leaf(Rational::ZERO);
                }
                continue;
            };
            let r = self.search(&child, step, depth - 1);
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
            Some(b) => b,
            None => ExpectiNode::leaf(Rational::ZERO),
        }
    }

    fn chance(
        &mut self,
        st: &MatchState,
        chance: ChanceSpec,
        outcomes: u16,
        depth: u16,
    ) -> ExpectiNode {
        let children = match chance_children(
            st,
            self.spec,
            chance,
            outcomes,
            self.cfg.max_nodes - self.nodes,
        ) {
            Ok(children) => children,
            Err(failure) => {
                failure.record(&mut self.shuffle_fallbacks, &mut self.resolution_errors);
                return ExpectiNode::leaf(Rational::ZERO);
            }
        };
        if children.is_empty() {
            return ExpectiNode::leaf(Rational::ZERO);
        }
        let mut values = Vec::with_capacity(children.len());
        let mut worst: Option<(Rational, Vec<Action>)> = None;
        for (child, step) in &children {
            let r = self.search(child, *step, depth - 1);
            if worst.as_ref().is_none_or(|(w, _)| r.value < *w) {
                worst = Some((r.value, r.line));
            }
            values.push(r.value);
        }
        let value = checked_mean(&values).unwrap_or_else(|| {
            self.resolution_errors += 1;
            Rational::ZERO
        });
        let line = worst.map(|(_, l)| l).unwrap_or_default();
        ExpectiNode { value, line }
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
        resolution_errors: 0,
    };
    let node = s.search(&root, step, cfg.max_depth);
    ExpectimaxResult {
        win_prob: node.value,
        best_line: node.line,
        nodes_expanded: s.nodes,
        budget_exhausted: s.exhausted,
        tt_hits: s.tt_hits,
        shuffle_fallbacks: s.shuffle_fallbacks,
        resolution_errors: s.resolution_errors,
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
    shuffle_fallbacks: u64,
    resolution_errors: u64,
    extensions: Vec<Action>,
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
                    self.extensions = st.legal_actions(self.spec).as_slice().to_vec();
                    return false;
                };
                let mut child = st.snapshot();
                match child.apply_action(self.spec, action) {
                    Ok(next) => self.wins(&child, next, plan, idx + 1, depth - 1),
                    Err(crate::StepError::IllegalAction(_)) => false,
                    Err(_) => {
                        self.resolution_errors += 1;
                        false
                    }
                }
            }
            StepOutcome::Decision { .. } => {
                let actions = st.legal_actions(self.spec);
                let mut any = false;
                for &action in actions.as_slice() {
                    let mut child = st.snapshot();
                    let Ok(next) = child.apply_action(self.spec, action) else {
                        self.resolution_errors += 1;
                        return false;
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
                let children = match chance_children(
                    st,
                    self.spec,
                    chance,
                    outcomes,
                    self.cfg.max_nodes - self.nodes,
                ) {
                    Ok(children) => children,
                    Err(failure) => {
                        failure.record(&mut self.shuffle_fallbacks, &mut self.resolution_errors);
                        return false;
                    }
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
/// world. Try each world's full-information PV, then search fixed action prefixes.
/// `worlds_solvable` / `unsolvable_seeds` report the weaker per-world solvability.
pub fn verify_conformant_lethal(
    state: &MatchState,
    spec: &MatchSpec,
    cfg: PuzzleConfig,
    perm_seeds: &[u64],
) -> Result<ConformantResult, &'static str> {
    if perm_seeds.is_empty() {
        return Err("at least one hidden-world permutation seed is required");
    }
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
    let mut unresolved_seeds = Vec::new();
    let mut shuffle_fallbacks = 0;
    let mut resolution_errors = 0;
    let mut candidates: Vec<Vec<Action>> = Vec::new();
    for (seed, world) in &worlds {
        let (res, pv) = lethal_internal(world, spec, cfg);
        nodes += res.nodes_expanded;
        exhausted |= res.budget_exhausted;
        shuffle_fallbacks += res.shuffle_fallbacks;
        resolution_errors += res.resolution_errors;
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
            if res.budget_exhausted || res.shuffle_fallbacks > 0 || res.resolution_errors > 0 {
                unresolved_seeds.push(*seed);
            } else {
                unsolvable_seeds.push(*seed);
            }
        }
    }

    let mut plan = Vec::new();
    let mut conformant = false;
    if worlds_solvable == worlds.len() {
        // Try the cheap per-world witnesses first. If they disagree or a PV
        // ended early on a terminal chance branch, synthesize a common sequence
        // by extending the first unfinished solver decision of each prefix.
        let mut check = PlanCheck {
            spec,
            cfg,
            nodes: 0,
            exhausted: false,
            shuffle_fallbacks: 0,
            resolution_errors: 0,
            extensions: Vec::new(),
        };
        candidates.insert(0, Vec::new());
        while let Some(candidate) = candidates.pop() {
            check.extensions.clear();
            let ok = worlds.iter().all(|(seed, world)| {
                let (root, step) = root_node(world, spec);
                let previous = (check.shuffle_fallbacks, check.resolution_errors);
                let won = check.wins(&root, step, &candidate, 0, cfg.max_depth);
                if !won
                    && (check.exhausted
                        || previous != (check.shuffle_fallbacks, check.resolution_errors))
                    && let Some(seed) = seed
                    && !unresolved_seeds.contains(seed)
                {
                    unresolved_seeds.push(*seed);
                }
                won
            });
            if ok {
                conformant = true;
                unresolved_seeds.clear();
                plan = candidate;
                break;
            }
            if check.exhausted {
                break;
            }
            for action in check.extensions.drain(..).rev() {
                let mut longer = candidate.clone();
                longer.push(action);
                candidates.push(longer);
            }
        }
        nodes += check.nodes;
        exhausted |= check.exhausted;
        shuffle_fallbacks += check.shuffle_fallbacks;
        resolution_errors += check.resolution_errors;
    }

    Ok(ConformantResult {
        unresolved_seeds,
        shuffle_fallbacks,
        resolution_errors,
        conformant,
        plan,
        worlds_checked: worlds.len(),
        worlds_solvable,
        unsolvable_seeds,
        nodes_expanded: nodes,
        budget_exhausted: exhausted,
    })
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
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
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
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        }
    }

    fn attack(cost: u8, damage: u16, effect: AttackEffect) -> Option<AttackDef> {
        Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::colorless(cost),
            base_damage: damage,
            effect,
            program: None,
        })
    }

    fn item(id: u16, effect: SimpleEffect) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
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

    fn scripted_item(code: Vec<crate::Instr>) -> MatchSpec {
        let base = spec_with_target_hp(50);
        let mut defs = base.card_defs;
        defs[DRAW_ONE as usize].trainer_effect = None;
        defs[DRAW_ONE as usize].trainer_program = Some(crate::ProgramId(0));
        MatchSpec::with_programs(
            base.format,
            defs,
            vec![crate::CompiledProgram::from_instrs(vec![], code)],
            &base.card_to_def[..12],
            &base.card_to_def[12..24],
        )
        .unwrap()
    }

    fn item_position(spec: &MatchSpec) -> MatchState {
        position(
            spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[ENERGY, DRAW_ONE],
                prizes: P0_PRIZES,
                ..Default::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..Default::default()
            },
        )
    }

    const PLAY_ITEM: Action = Action::PlayTrainer {
        def_id: CardDefId(DRAW_ONE),
    };

    #[test]
    fn two_coins_share_main_position_but_not_remaining_depth() {
        use crate::Instr::*;
        let spec = scripted_item(vec![
            FlipCoinJump { on_tails_pc: 2 },
            FlipCoinJump { on_tails_pc: 2 },
            Halt,
        ]);
        let mut st = item_position(&spec);
        st.apply_action(&spec, PLAY_ITEM).unwrap();
        let mut short = st.snapshot();
        short.apply_chance(&spec, 0).unwrap();
        let mut long = st.snapshot();
        long.apply_chance(&spec, 1).unwrap();
        long.apply_chance(&spec, 1).unwrap();
        assert_eq!(
            short.canonical_hash(&spec, false),
            long.canonical_hash(&spec, false)
        );
        let cfg = PuzzleConfig {
            max_depth: 3,
            ..PuzzleConfig::lethal_this_turn(&st)
        };
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        assert_eq!(
            solve_max_win_prob(&st, &spec, cfg).win_prob,
            Rational::new(1, 2)
        );
    }

    #[test]
    fn terminal_chance_branch_does_not_truncate_the_common_plan() {
        use crate::Instr::*;
        let spec = scripted_item(vec![
            FlipCoinJump { on_tails_pc: 2 },
            Jump { target_pc: 3 },
            DealActiveDamage { base: 100 },
            Halt,
        ]);
        let mut st = item_position(&spec);
        st.apply_action(&spec, PLAY_ITEM).unwrap();
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        assert!(solve_deterministic_lethal(&st, &spec, cfg).pv.is_empty());
        assert!(verify_conformant_lethal(&st, &spec, cfg, &[]).is_err());
        let result = verify_conformant_lethal(&st, &spec, cfg, &[71]).unwrap();
        assert!(result.conformant);
        assert_eq!(
            result.plan,
            [
                Action::AttachEnergy {
                    def_id: CardDefId(ENERGY),
                    slot: 0
                },
                Action::Attack { attack_idx: 0 }
            ]
        );
    }

    #[test]
    fn unresolved_opponent_action_refutes_all_three_proofs() {
        let mut code = vec![crate::Instr::Noop; 256];
        code.push(crate::Instr::Halt);
        let spec = scripted_item(code);
        let mut st = item_position(&spec);
        let solver = Seat::P1;
        // Give the solver an immediate forced KO after the pass.
        st.board[active_slot(Seat::P0)].damage = 99;
        let target = active_slot(solver);
        for _ in 0..3 {
            let cid = take(&mut st, &spec, Seat::P0, ENERGY);
            st.attach_card_to_slot(target, cid, Zone::AttachedEnergy);
        }
        // Clear the opponent's energy so it cannot attack.
        let energy = st
            .find_first_in_pile_by_def(&spec, hand_pile(Seat::P0), CardDefId(ENERGY))
            .unwrap();
        st.remove_from_pile(hand_pile(Seat::P0), energy);
        st.push_pile_back(
            crate::discard_pile(Seat::P0),
            energy,
            Zone::Discard,
            crate::state::REVEAL_PUBLIC,
        );
        let cfg = PuzzleConfig {
            solver_seat: solver,
            ..PuzzleConfig::lethal_this_turn(&st).with_extra_turns(1)
        };
        assert!(matches!(
            st.apply_action(&spec, PLAY_ITEM),
            Err(crate::StepError::ResolutionLimit(_))
        ));
        let mut passed = st.snapshot();
        passed.apply_action(&spec, Action::EndTurn).unwrap();
        assert!(solve_deterministic_lethal(&passed, &spec, cfg).solvable);
        let proof = solve_deterministic_lethal(&st, &spec, cfg);
        assert!(!proof.solvable && proof.resolution_errors > 0);
        let ev = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!(ev.win_prob, Rational::ZERO);
        assert!(ev.resolution_errors > 0);
        let mut check = PlanCheck {
            spec: &spec,
            cfg,
            nodes: 0,
            exhausted: false,
            shuffle_fallbacks: 0,
            resolution_errors: 0,
            extensions: vec![],
        };
        assert!(!check.wins(
            &st,
            st.snapshot().advance(&spec),
            &[Action::Attack { attack_idx: 0 }],
            0,
            cfg.max_depth
        ));
        assert_eq!(check.resolution_errors, 1);
    }

    #[test]
    fn budget_limited_worlds_are_unresolved() {
        let spec = spec_with_target_hp(50);
        let st = retreat_puzzle(&spec);
        let cfg = PuzzleConfig {
            max_nodes: 0,
            ..PuzzleConfig::lethal_this_turn(&st)
        };
        let res = verify_conformant_lethal(&st, &spec, cfg, &[1, 7]).unwrap();
        assert!(res.budget_exhausted && !res.conformant);
        assert!(res.unsolvable_seeds.is_empty());
        assert_eq!(res.unresolved_seeds, [1, 7]);
    }

    #[test]
    fn a_next_turn_deck_out_is_outside_this_turn() {
        let spec = spec_with_target_hp(200);
        let mut st = lone_attacker(&spec, STRIKER);
        while let Some(cid) = st.pop_pile_front(deck_pile(Seat::P1)) {
            st.push_pile_back(
                crate::discard_pile(Seat::P1),
                cid,
                Zone::Discard,
                crate::state::REVEAL_PUBLIC,
            );
        }
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        assert!(!solve_deterministic_lethal(&st, &spec, cfg).solvable);
        assert_eq!(solve_max_win_prob(&st, &spec, cfg).win_prob, Rational::ZERO);
        assert!(solve_deterministic_lethal(&st, &spec, cfg.with_extra_turns(1)).solvable);
    }

    #[test]
    fn prize_replacement_expands_the_distinct_old_prize_orders() {
        let spec = scripted_item(vec![
            crate::Instr::ReplacePrizesFromDeck,
            crate::Instr::Halt,
        ]);
        let mut st = position(
            &spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[DRAW_ONE],
                prizes: &[ENERGY, INERT],
                ..Default::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..Default::default()
            },
        );
        assert!(matches!(
            st.apply_action(&spec, PLAY_ITEM).unwrap(),
            StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle { pile_len: 2, .. },
                ..
            }
        ));
        let children = shuffle_children(&st, &spec, Seat::P0, 2).unwrap();
        assert_eq!(children.len(), 2);
        let tails: std::collections::BTreeSet<_> = children
            .iter()
            .map(|(child, _)| {
                child.verify_invariants().unwrap();
                spec.def_id_of(CardId(child.piles[deck_pile(Seat::P0)].tail))
            })
            .collect();
        assert_eq!(
            tails,
            [CardDefId(ENERGY), CardDefId(INERT)].into_iter().collect()
        );
    }

    #[test]
    fn one_node_budget_never_materializes_the_seven_card_shuffle() {
        let mut spec = scripted_item(vec![
            crate::Instr::ShuffleDeck {
                seat: crate::RelSeat::Actor,
            },
            crate::Instr::Halt,
        ]);
        let deck = [
            STRIKER, DRAW_ONE, PIVOT, FLIPPER, CHIPPER, RESHUFFLE, INERT, ENERGY, TARGET, INERT,
            INERT, INERT,
        ]
        .map(CardDefId);
        spec.card_to_def[..12].copy_from_slice(&deck);
        let mut st = position(
            &spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[DRAW_ONE],
                prizes: P0_PRIZES,
                ..Default::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..Default::default()
            },
        );
        let surplus = take(&mut st, &spec, Seat::P0, INERT);
        st.push_pile_back(
            crate::discard_pile(Seat::P0),
            surplus,
            Zone::Discard,
            crate::state::REVEAL_PUBLIC,
        );
        assert!(matches!(
            st.apply_action(&spec, PLAY_ITEM).unwrap(),
            StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle { pile_len: 7, .. },
                ..
            }
        ));
        let cfg = PuzzleConfig {
            max_nodes: 1,
            ..PuzzleConfig::lethal_this_turn(&st)
        };
        let result = solve_max_win_prob(&st, &spec, cfg);
        assert_eq!((result.nodes_expanded, result.shuffle_fallbacks), (1, 1));
        let remaining = cfg.max_nodes - result.nodes_expanded;
        assert_eq!(
            multiset_permutations(&[1; 7], MAX_SHUFFLE_WORLDS),
            Some(5040)
        );
        let result =
            bounded_orderings::<()>(vec![1; 7], remaining, |_| panic!("allocated a child"));
        assert!(matches!(result, Err(ChanceFailure::ShuffleFallback)));
    }

    #[test]
    fn cross_owned_duplicates_have_two_shuffle_and_discard_outcomes() {
        use crate::{CardFilter, Condition, Instr, PickDest, PickZone, RelSeat};
        let pick = |zone_owner, src, dest| Instr::PickFromZone {
            zone_owner,
            src,
            dest,
            filter: CardFilter::EvolutionCreature,
            min: 1,
            max: 1,
            distinct_elements: false,
            reveal_public: false,
        };
        let spec = scripted_item(vec![
            pick(RelSeat::Opponent, PickZone::Discard, PickDest::ActorDeck),
            Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            },
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
            pick(RelSeat::Actor, PickZone::Hand, PickDest::ZoneOwnerDiscard),
            Instr::JumpIf {
                cond: Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::EvolutionCreature,
                    min: 1,
                },
                target_pc: 6,
            },
            Instr::Jump { target_pc: 7 },
            Instr::DealActiveDamage { base: 100 },
            Instr::Halt,
        ]);
        let mut st = position(
            &spec,
            SeatSetup {
                active: (STRIKER, 0),
                hand: &[DRAW_ONE],
                prizes: &[PIVOT, FLIPPER],
                ..Default::default()
            },
            SeatSetup {
                active: (TARGET, 0),
                prizes: P1_PRIZES,
                ..Default::default()
            },
        );
        let own = take(&mut st, &spec, Seat::P0, INERT);
        while let Some(cid) = st.pop_pile_front(deck_pile(Seat::P0)) {
            st.push_pile_back(
                crate::lost_pile(Seat::P0),
                cid,
                Zone::LostZone,
                crate::state::REVEAL_PUBLIC,
            );
        }
        st.push_pile_back(deck_pile(Seat::P0), own, Zone::Deck, 0);
        let opp = take(&mut st, &spec, Seat::P1, INERT);
        st.push_pile_back(
            crate::discard_pile(Seat::P1),
            opp,
            Zone::Discard,
            crate::state::REVEAL_PUBLIC,
        );
        st.apply_action(&spec, PLAY_ITEM).unwrap();
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(INERT),
            },
        )
        .unwrap();
        let children = shuffle_children(&st, &spec, Seat::P0, 2).unwrap();
        assert_eq!(children.len(), 2);
        assert_ne!(
            children[0].0.canonical_hash(&spec, false),
            children[1].0.canonical_hash(&spec, false)
        );
        for (child, _) in children {
            child.verify_invariants().unwrap();
        }
        let cfg = PuzzleConfig::lethal_this_turn(&st);
        assert_eq!(
            solve_max_win_prob(&st, &spec, cfg).win_prob,
            Rational::new(1, 2)
        );
        let limited = PuzzleConfig {
            max_nodes: 1,
            ..cfg
        };
        let ev = solve_max_win_prob(&st, &spec, limited);
        assert_eq!((ev.nodes_expanded, ev.shuffle_fallbacks), (1, 1));
        let check = verify_conformant_lethal(&st, &spec, limited, &[7]).unwrap();
        assert!(check.unsolvable_seeds.is_empty());
        assert_eq!(check.unresolved_seeds, [7]);
        assert_eq!(check.shuffle_fallbacks, 2);
    }

    #[test]
    fn wide_rational_intermediates_reduce_before_narrowing() {
        let n = 1u128 << 127;
        let x = Rational::new(n + 1, n + 2);
        assert_eq!(Rational::avg_two(x, x), x);
        assert_eq!(checked_mean(&[x, x, x]), Some(x));
        assert_eq!(x.checked_add(x), Some(Rational::new(n + 1, n / 2 + 1)));
        assert!(Rational::checked_new(10, 0).is_none());
        assert!(
            Rational::new(u128::MAX, 1)
                .checked_add(Rational::ONE)
                .is_none()
        );
        // The unreduced common denominator exceeds 128 bits.
        let g = (1u128 << 126) + 1;
        assert_eq!(
            Rational::new(1, 2 * g).checked_add(Rational::new((g - 3) / 2, 3 * g)),
            Some(Rational::new(1, 6))
        );
        assert_eq!(
            Rational::avg_two(Rational::new(u128::MAX - 2, 1), Rational::new(u128::MAX, 1)),
            Rational::new(u128::MAX - 1, 1)
        );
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
        let res = verify_conformant_lethal(&st, &spec, cfg, SEEDS).unwrap();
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
        let res = verify_conformant_lethal(&st, &spec, cfg, SEEDS).unwrap();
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
