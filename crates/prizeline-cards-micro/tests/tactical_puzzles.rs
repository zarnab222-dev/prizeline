//! Stage 4 adjudicated CI tactical puzzle pack, synthetic Tier 0a pool (IP-free).
//!
//! BENCHMARKS.md §1 "puzzle regression": CI re-solves every committed tactical
//! puzzle, verifies the exact value and PV validity, and logs expanded nodes.
//!
//! Every position is reached only through public kernel transitions from
//! `MatchState::new_initial` (opening deal, setup, scripted turns, explicit chance
//! outcomes) with `verify_invariants()` after every step: no state surgery. Each
//! builder carries a pinned seed.
//!
//! ruling_ref: official-rulebook-2026-02, setup, turn actions, attacks and winning.
//! Synthetic card effects use the Tier 0a definitions cited by MICRO_RULES_REF.
//!
//! Formats are `TIER_0A_MICRO` with only `prizes_per_seat` / `bench_limit`
//! varied per puzzle (stated on each builder); every in-turn rule is unchanged.

use std::time::Instant;

use prizeline_cards_micro::{
    CRUSHER_FLIP, FEATHER_STRAP, FIELD_PULSE, GALEWING, GUST_COMMAND, IRONVEIL, SPARKLING,
    TIDE_ENERGY, TIDECUB, VOLT_ENERGY, VOLTCREST, WARD_SANCTUM, tier_0a_card_defs,
};
use prizeline_core::puzzle::{
    PuzzleConfig, Rational, solve_deterministic_lethal, solve_max_win_prob,
    verify_conformant_lethal,
};
use prizeline_core::{
    Action, CardDefId, ChanceSpec, FormatConfig, MatchOutcome, MatchSpec, MatchState, Phase,
    PlayerView, Seat, StepOutcome, active_slot, bench_slot, hand_pile,
};

// ---------------------------------------------------------------------------
// Harness: reachable-position scripting
// ---------------------------------------------------------------------------

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const PERM_SEEDS: &[u64] = &[11, 22, 33, 44];

fn micro_format(prizes: u8, bench: u8) -> FormatConfig {
    FormatConfig {
        prizes_per_seat: prizes,
        bench_limit: bench,
        ..FormatConfig::TIER_0A_MICRO
    }
}

fn spec_of(
    format: FormatConfig,
    p0: &[(CardDefId, usize)],
    p1: &[(CardDefId, usize)],
) -> MatchSpec {
    let expand = |parts: &[(CardDefId, usize)]| {
        let mut out = Vec::new();
        for &(d, n) in parts {
            out.extend(std::iter::repeat_n(d, n));
        }
        out
    };
    MatchSpec::new(format, tier_0a_card_defs(), &expand(p0), &expand(p1)).expect("puzzle spec")
}

type Built = Result<MatchState, String>;

struct Script<'a> {
    spec: &'a MatchSpec,
    st: MatchState,
    out: StepOutcome,
}

impl<'a> Script<'a> {
    /// Opening shuffle + deal for `seed`; rejects mulligans so setups stay canonical.
    fn deal(spec: &'a MatchSpec, seed: u64) -> Result<Self, String> {
        let mut st = MatchState::new_initial(spec, seed, 0, P0);
        st.verify_invariants().map_err(|e| format!("{e:?}"))?;
        st.advance(spec);
        let out = st.apply_chance(spec, 0).map_err(|e| format!("{e:?}"))?;
        if st.mulligan_counts() != [0, 0] {
            return Err("mulligan".into());
        }
        Ok(Self { spec, st, out })
    }

    fn settle_shuffles(&mut self) -> Result<(), String> {
        while let StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle { .. },
            ..
        } = self.out
        {
            self.out = self
                .st
                .apply_chance(self.spec, 0)
                .map_err(|e| format!("{e:?}"))?;
            self.st.verify_invariants().map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    fn act(&mut self, a: Action) -> Result<(), String> {
        if !matches!(self.out, StepOutcome::Decision { .. }) {
            return Err(format!("{a:?} at non-decision {:?}", self.out));
        }
        self.out = self
            .st
            .apply_action(self.spec, a)
            .map_err(|e| format!("{a:?}: {e:?}"))?;
        self.st.verify_invariants().map_err(|e| format!("{e:?}"))?;
        self.settle_shuffles()
    }

    fn flip(&mut self, heads: bool) -> Result<(), String> {
        if !matches!(
            self.out,
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                ..
            }
        ) {
            return Err(format!("expected coin, got {:?}", self.out));
        }
        self.out = self
            .st
            .apply_chance(self.spec, u16::from(heads))
            .map_err(|e| format!("{e:?}"))?;
        self.st.verify_invariants().map_err(|e| format!("{e:?}"))?;
        self.settle_shuffles()
    }

    fn setup(&mut self, active: CardDefId, bench: &[CardDefId]) -> Result<(), String> {
        self.act(Action::SetupPlaceActive { def_id: active })?;
        for &b in bench {
            self.act(Action::SetupPlaceBench { def_id: b })?;
        }
        self.act(Action::Done)
    }

    fn end_turn(&mut self) -> Result<(), String> {
        self.act(Action::EndTurn)
    }

    fn hand(&self, seat: Seat) -> Vec<CardDefId> {
        let mut h = self.st.debug_pile_card_defs(self.spec, hand_pile(seat));
        h.sort();
        h
    }

    fn need_in_hand(&self, seat: Seat, cards: &[CardDefId]) -> Result<(), String> {
        let mut h = self.hand(seat);
        for c in cards {
            let i = h
                .iter()
                .position(|x| x == c)
                .ok_or_else(|| format!("{c:?} not in hand"))?;
            h.remove(i);
        }
        Ok(())
    }

    fn lacks_in_hand(&self, seat: Seat, cards: &[CardDefId]) -> Result<(), String> {
        let h = self.hand(seat);
        match cards.iter().find(|c| h.contains(c)) {
            Some(c) => Err(format!("{c:?} unexpectedly in hand")),
            None => Ok(()),
        }
    }

    fn view(&self, seat: Seat) -> PlayerView {
        self.st.player_view(self.spec, seat)
    }

    fn finish(self, solver: Seat) -> Built {
        if self.st.phase() != Phase::Main || self.st.active_seat() != solver {
            return Err(format!("not at {solver:?} main: {:?}", self.st.phase()));
        }
        self.st.verify_invariants().map_err(|e| format!("{e:?}"))?;
        Ok(self.st)
    }
}

fn find(name: &str, pinned: u64, build: impl Fn(u64) -> Built) -> MatchState {
    build(pinned).unwrap_or_else(|e| panic!("[{name}] pinned seed {pinned} failed: {e}"))
}

fn damage(st: &MatchState, spec: &MatchSpec, slot: usize) -> u16 {
    st.player_view(spec, P0).board[slot]
        .as_ref()
        .map_or(0, |b| b.damage)
}

fn scripted_attack(mut program: prizeline_dsl::ProgramBuilder, deck: &[CardDefId]) -> MatchSpec {
    use prizeline_core::bytecode::ProgramId;
    use prizeline_core::{AttackDef, AttackEffect, EnergyCost};

    let mut defs = tier_0a_card_defs();
    defs[SPARKLING.0 as usize].attacks[0] = Some(AttackDef {
        usable_turn_one_going_first: false,
        cost: EnergyCost::colorless(0),
        base_damage: 0,
        effect: AttackEffect::None,
        program: Some(ProgramId(0)),
    });
    MatchSpec::with_programs(
        FormatConfig::TIER_0A_MICRO,
        defs,
        vec![program.build().unwrap()],
        deck,
        deck,
    )
    .unwrap()
}

/// Synthetic attack using MICRO_RULES_REF. Both copies become public together,
/// but the selected counting rule determines the size of the hit.
#[test]
fn joint_reveals_can_count_cards_or_elements_without_leaking_the_first_pick() {
    use prizeline_core::CardFilter;
    use prizeline_core::bytecode::DamageScale;
    use prizeline_dsl::ProgramBuilder;

    for (distinct, expected_damage) in [(false, 20), (true, 10)] {
        let mut b = ProgramBuilder::new();
        if distinct {
            b.reveal_in_hand_count_elements(CardFilter::AnyCreature, 2);
        } else {
            b.reveal_in_hand(CardFilter::AnyCreature, 0, 2);
        }
        b.deal_scaled_damage(0, 10, DamageScale::LastCount, false);
        let spec = scripted_attack(b, &[SPARKLING; 12]);
        let mut s = Script::deal(&spec, 19).unwrap();
        s.setup(SPARKLING, &[]).unwrap();
        s.setup(SPARKLING, &[]).unwrap();
        s.end_turn().unwrap();
        let hand = s.hand(P1);
        s.act(Action::Attack { attack_idx: 0 }).unwrap();
        let mut skipped = s.st.snapshot();
        skipped.apply_action(&spec, Action::Done).unwrap();
        let pick = Action::ChooseCardDef { def_id: SPARKLING };
        s.act(pick).unwrap();
        assert_eq!(s.st.player_view(&spec, P0), skipped.player_view(&spec, P0));
        s.act(pick).unwrap();
        assert_eq!(s.st.player_view(&spec, P0).opp_revealed_hand, [SPARKLING; 2]);
        assert_eq!(s.hand(P1), hand);
        assert_eq!(damage(&s.st, &spec, active_slot(P0)), expected_damage);
    }
}

/// Synthetic attack using MICRO_RULES_REF. The discard is visible even before
/// the recovery, and resampling cannot change the choices or hide the result.
#[test]
fn discard_then_recover_keeps_the_public_group_across_resampling() {
    let mut program = prizeline_dsl::ProgramBuilder::new();
    program.discard_top_and_recover(3);
    let deck = [[SPARKLING; 6], [VOLT_ENERGY; 6]].concat();
    let spec = scripted_attack(program, &deck);
    let mut s = Script::deal(&spec, 19).unwrap();
    s.setup(SPARKLING, &[]).unwrap();
    s.setup(SPARKLING, &[]).unwrap();
    s.end_turn().unwrap();
    s.act(Action::Attack { attack_idx: 0 }).unwrap();
    let group = s.view(P0).opp_discard;
    assert_eq!(group.len(), 3);
    assert_eq!(group, s.view(P1).own_discard);
    let actions = s.st.legal_actions(&spec);
    for viewer in [P0, P1] {
        for &seed in PERM_SEEDS {
            let mut sampled = s.st.clone_with_permuted_hidden(&spec, viewer, seed);
            assert_eq!(sampled.player_view(&spec, viewer), s.view(viewer));
            assert_eq!(sampled.legal_actions(&spec).as_slice(), actions.as_slice());
            sampled.apply_action(&spec, Action::ChooseCardDef { def_id: group[0] }).unwrap();
            sampled.verify_invariants().unwrap();
            let view = sampled.player_view(&spec, P0);
            assert_eq!(view.opp_discard.len(), 2);
            assert_eq!(view.opp_revealed_hand, [group[0]]);
        }
    }
}

/// Compendium 2002. Public declarations must survive a hidden-zone resample.
#[test]
fn declared_energy_stays_attached_and_public_until_the_hit() {
    let mut program = prizeline_dsl::ProgramBuilder::new();
    program.hit_with_energy_discard(20, 2, None, false);
    let deck = [[SPARKLING; 6], [VOLT_ENERGY; 6]].concat();
    let spec = scripted_attack(program, &deck);
    let mut s = Script::deal(&spec, 19).unwrap();
    s.setup(SPARKLING, &[]).unwrap();
    s.setup(SPARKLING, &[]).unwrap();
    let attach = Action::AttachEnergy { def_id: VOLT_ENERGY, slot: A0 };
    s.act(attach).unwrap();
    s.end_turn().unwrap();
    s.end_turn().unwrap();
    s.act(attach).unwrap();
    s.act(Action::Attack { attack_idx: 0 }).unwrap();
    let pick = Action::ChooseCardDef { def_id: VOLT_ENERGY };
    s.act(pick).unwrap();
    for viewer in [P0, P1] {
        let view = s.view(viewer);
        assert_eq!(view.group_selection, [VOLT_ENERGY]);
        assert_eq!(view.group_rounds_left, None);
        assert_eq!(view.remaining_energy_units, Some(1));
        assert_eq!(view.board[active_slot(P0)].as_ref().unwrap().attached_energy, [VOLT_ENERGY; 2]);
        assert_eq!(view.board[active_slot(P1)].as_ref().unwrap().damage, 0);
        for &seed in PERM_SEEDS {
            let mut sampled = s.st.clone_with_permuted_hidden(&spec, viewer, seed);
            assert_eq!(sampled.player_view(&spec, viewer), view);
            sampled.apply_action(&spec, pick).unwrap();
            sampled.verify_invariants().unwrap();
            assert_eq!(damage(&sampled, &spec, active_slot(P1)), 20);
            let after = sampled.player_view(&spec, P0);
            assert!(after.group_selection.is_empty());
            assert_eq!(after.own_discard, [VOLT_ENERGY; 2]);
        }
    }
}

// ---------------------------------------------------------------------------
// Harness: adjudication
// ---------------------------------------------------------------------------

/// Replay a line from `st`: listed actions at decisions, `coin` at every fair coin,
/// outcome 0 at shuffles. Returns the final step outcome.
fn replay(st: &MatchState, spec: &MatchSpec, line: &[Action], coin: u16) -> StepOutcome {
    let mut s = st.snapshot();
    let mut out = s.advance(spec);
    let mut it = line.iter();
    loop {
        match out {
            StepOutcome::Terminal { .. } => {
                assert!(it.next().is_none(), "trailing action after terminal");
                return out;
            }
            StepOutcome::Chance { spec: cs, .. } => {
                let o = if cs == ChanceSpec::FairCoin { coin } else { 0 };
                out = s.apply_chance(spec, o).expect("replay chance");
            }
            StepOutcome::Decision { .. } => {
                let Some(&a) = it.next() else { return out };
                out = s
                    .apply_action(spec, a)
                    .unwrap_or_else(|e| panic!("PV illegal {a:?}: {e:?}"));
            }
        }
        s.verify_invariants().expect("replay invariants");
    }
}

#[derive(Debug, Clone, Copy)]
struct Expect {
    solvable: bool,
    win_prob: Rational,
    /// Coin outcome used to replay the expectimax best line to a win (when > 0).
    win_coin: u16,
    extra_turns: u16,
    /// Lethal uses only open board + own hand (checked with `verify_conformant_lethal`).
    conformant: bool,
}

impl Expect {
    const fn lethal() -> Self {
        Self {
            solvable: true,
            win_prob: Rational::ONE,
            win_coin: 0,
            extra_turns: 0,
            conformant: true,
        }
    }
    const fn dead() -> Self {
        Self {
            solvable: false,
            win_prob: Rational::ZERO,
            win_coin: 0,
            extra_turns: 0,
            conformant: false,
        }
    }
}

struct Report {
    pv: Vec<Action>,
    lethal_nodes: u64,
    ev_nodes: u64,
}

fn adjudicate(name: &str, spec: &MatchSpec, st: &MatchState, exp: Expect) -> Report {
    st.verify_invariants().expect("puzzle invariants");
    let solver = st.active_seat();
    let cfg = PuzzleConfig::lethal_this_turn(st).with_extra_turns(exp.extra_turns);
    let t0 = Instant::now();

    let lethal = solve_deterministic_lethal(st, spec, cfg);
    assert_eq!(
        lethal.solvable, exp.solvable,
        "[{name}] solvable: {lethal:?}"
    );
    assert!(lethal.nodes_expanded > 0, "[{name}] no nodes expanded");
    assert!(!lethal.budget_exhausted, "[{name}] lethal budget exhausted");
    assert_eq!(
        lethal.shuffle_fallbacks, 0,
        "[{name}] lethal shuffle fallback"
    );
    if exp.solvable {
        assert_eq!(
            replay(st, spec, &lethal.pv, 0),
            StepOutcome::Terminal {
                outcome: MatchOutcome::Winner(solver)
            },
            "[{name}] lethal PV does not win: {:?}",
            lethal.pv
        );
    } else {
        assert!(lethal.pv.is_empty());
    }

    let ev = solve_max_win_prob(st, spec, cfg);
    assert_eq!(
        (ev.win_prob.num(), ev.win_prob.den()),
        (exp.win_prob.num(), exp.win_prob.den()),
        "[{name}] exact win_prob"
    );
    assert!(ev.nodes_expanded > 0, "[{name}] no ev nodes expanded");
    assert!(!ev.budget_exhausted, "[{name}] ev budget exhausted");
    assert_eq!(ev.shuffle_fallbacks, 0, "[{name}] ev shuffle fallback");
    if ev.win_prob > Rational::ZERO {
        assert_eq!(
            replay(st, spec, &ev.best_line, exp.win_coin),
            StepOutcome::Terminal {
                outcome: MatchOutcome::Winner(solver)
            },
            "[{name}] best line does not win on coin {}: {:?}",
            exp.win_coin,
            ev.best_line
        );
    }

    if exp.solvable && exp.conformant {
        let conf = verify_conformant_lethal(st, spec, cfg, PERM_SEEDS)
            .expect("nonempty permutation seeds");
        assert!(
            conf.conformant,
            "[{name}] open-board lethal must be conformant: {conf:?}"
        );
        assert!(!conf.budget_exhausted);
        assert_eq!(conf.worlds_solvable, PERM_SEEDS.len() + 1);
    }

    eprintln!(
        "[{name}] solvable={} win_prob={} lethal_nodes={} ev_nodes={} tt_hits={} elapsed={:?} pv={:?}",
        lethal.solvable,
        ev.win_prob,
        lethal.nodes_expanded,
        ev.nodes_expanded,
        lethal.tt_hits,
        t0.elapsed(),
        lethal.pv
    );
    Report {
        pv: lethal.pv,
        lethal_nodes: lethal.nodes_expanded,
        ev_nodes: ev.nodes_expanded,
    }
}

const A0: u8 = active_slot(P0) as u8;
const B0: u8 = bench_slot(P0, 0) as u8;
const A1: u8 = active_slot(P1) as u8;
const B1_0: u8 = bench_slot(P1, 0) as u8;

// ---------------------------------------------------------------------------
// P01: attach + retreat + attack (1 prize, bench 1)
// ---------------------------------------------------------------------------

/// T5, P0: Sparkling (Volt) active, Tidecub benched with no energy, Tide in hand.
/// P1: lone Galewing at 30 HP left (20 from a T3 tails hit). Sparkling alone wins
/// only on heads; the forced win is attach Tide to the bench, retreat, snipe 30.
fn p01_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(SPARKLING, &[TIDECUB])?;
    s.setup(GALEWING, &[])?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.act(Action::Attack { attack_idx: 0 })?;
    s.flip(false)?;
    s.end_turn()?;
    s.need_in_hand(P0, &[TIDE_ENERGY])?;
    s.finish(P0)
}

fn p01() -> (MatchSpec, MatchState) {
    let spec = spec_of(
        micro_format(2, 1),
        &[
            (SPARKLING, 1),
            (TIDECUB, 1),
            (VOLT_ENERGY, 5),
            (TIDE_ENERGY, 5),
        ],
        &[(GALEWING, 12)],
    );
    let st = find("P01", 2, |seed| p01_build(&spec, seed));
    (spec, st)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "manual attachment, retreat and the attack step" }
#[test]
fn p01_energy_attach_retreat_attack_lethal() {
    let (spec, st) = p01();
    assert_eq!(damage(&st, &spec, A1 as usize), 20);
    let r = adjudicate("P01", &spec, &st, Expect::lethal());
    assert!(r.pv.contains(&Action::AttachEnergy {
        def_id: TIDE_ENERGY,
        slot: B0
    }));
    assert!(r.pv.contains(&Action::Retreat { bench_slot: B0 }));
    assert_eq!(r.pv.last(), Some(&Action::ChooseSlot { slot: A1 }));
    assert!(r.lethal_nodes > 0 && r.ev_nodes > 0);
}

// ---------------------------------------------------------------------------
// P02: Weakness x2 (Lightning into Water) vs non-weak control
// ---------------------------------------------------------------------------

/// T5, P0: Sparkling (Volt) vs a lone defender hit once on T3 (tails).
/// Water defender: 20 x2 = 40 on T3 -> 30 left; tails 40 now kills (forced win).
/// Metal control: 20 on T3 -> 40 left; tails 20 fails, heads 40 kills (1/2).
fn p02_build(spec: &MatchSpec, seed: u64, defender: CardDefId) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(SPARKLING, &[])?;
    s.setup(defender, &[])?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.act(Action::Attack { attack_idx: 0 })?;
    s.flip(false)?;
    s.end_turn()?;
    s.finish(P0)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "applying weakness to active attack damage" }
#[test]
fn p02_weakness_doubles_into_lethal_vs_non_weak_control() {
    let weak_spec = spec_of(
        micro_format(2, 1),
        &[(SPARKLING, 1), (VOLT_ENERGY, 11)],
        &[(TIDECUB, 12)],
    );
    let st = find("P02", 0, |seed| p02_build(&weak_spec, seed, TIDECUB));
    assert_eq!(damage(&st, &weak_spec, A1 as usize), 40, "tails 20 doubled");
    let r = adjudicate("P02-weak", &weak_spec, &st, Expect::lethal());
    assert_eq!(r.pv.last(), Some(&Action::Attack { attack_idx: 0 }));

    let ctrl_spec = spec_of(
        micro_format(2, 1),
        &[(SPARKLING, 1), (VOLT_ENERGY, 11)],
        &[(IRONVEIL, 12)],
    );
    let st = find("P02c", 0, |seed| p02_build(&ctrl_spec, seed, IRONVEIL));
    assert_eq!(damage(&st, &ctrl_spec, A1 as usize), 20, "no weakness");
    adjudicate(
        "P02-control",
        &ctrl_spec,
        &st,
        Expect {
            solvable: false,
            win_prob: Rational::new(1, 2),
            win_coin: 1,
            extra_turns: 0,
            conformant: false,
        },
    );
}

// ---------------------------------------------------------------------------
// P03: Resistance -30 prevents lethal
// ---------------------------------------------------------------------------

/// T5, P0: Tidecub (Volt only after a heads Crusher stripped its Tide) active,
/// Galewing benched; P1 lone Ironveil at 10 HP left (T3 50-damage hit). The only
/// attacker is Galewing (Grass 10) into Grass resistance: 10 - 30 = 0. No Water
/// energy remains, so Tidecub can never attack again.
fn p03_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(TIDECUB, &[GALEWING])?;
    s.setup(IRONVEIL, &[])?;
    s.act(Action::AttachEnergy {
        def_id: TIDE_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: A0,
    })?;
    s.act(Action::Attack { attack_idx: 1 })?;
    s.act(Action::PlayTrainer {
        def_id: CRUSHER_FLIP,
    })?;
    s.flip(true)?;
    s.act(Action::ChooseSlot { slot: A0 })?;
    s.act(Action::ChooseCardDef {
        def_id: TIDE_ENERGY,
    })?;
    s.end_turn()?;
    s.lacks_in_hand(P0, &[TIDE_ENERGY])?;
    s.finish(P0)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "resistance after weakness in the damage calculation" }
#[test]
fn p03_resistance_minus_30_prevents_lethal() {
    let spec = spec_of(
        micro_format(2, 1),
        &[
            (TIDECUB, 1),
            (GALEWING, 1),
            (TIDE_ENERGY, 1),
            (VOLT_ENERGY, 9),
        ],
        &[(IRONVEIL, 6), (CRUSHER_FLIP, 6)],
    );
    let st = find("P03", 10, |seed| p03_build(&spec, seed));
    assert_eq!(damage(&st, &spec, A1 as usize), 50);
    adjudicate("P03", &spec, &st, Expect::dead());
    // Mechanism: the only attack line lands 10 Grass into Grass resistance -> 0.
    let out = replay(
        &st,
        &spec,
        &[
            Action::Retreat { bench_slot: B0 },
            Action::Attack { attack_idx: 0 },
        ],
        0,
    );
    assert!(!matches!(out, StepOutcome::Terminal { .. }));
}

// ---------------------------------------------------------------------------
// P04: Tool retreat-cost reduction enables retreat-to-attacker lethal
// ---------------------------------------------------------------------------

/// T3, P0: Tidecub (no energy, retreat 1) active, Sparkling (Volt) benched; hand has
/// Voltcrest + energy (+ Feather Strap). One energy attach: it either pays the
/// retreat or completes Voltcrest's [L+C]. Strap makes retreat free, so the attach
/// goes to Voltcrest: 60 x2 into the lone Water Tidecub. Control (no Strap): the
/// attach pays the retreat and Sparkling's 40/80 coin attack is worth exactly 1/2.
fn p04_build(spec: &MatchSpec, seed: u64, strap: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(TIDECUB, &[SPARKLING])?;
    s.setup(TIDECUB, &[])?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: B0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &[VOLTCREST, VOLT_ENERGY])?;
    if strap {
        s.need_in_hand(P0, &[FEATHER_STRAP])?;
    }
    s.lacks_in_hand(P0, &[TIDE_ENERGY])?;
    s.finish(P0)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "tool adjustment to the energy retreat cost" }
#[test]
fn p04_feather_strap_enables_retreat_into_voltcrest_lethal() {
    let spec = spec_of(
        micro_format(2, 1),
        &[
            (TIDECUB, 1),
            (SPARKLING, 1),
            (VOLTCREST, 1),
            (FEATHER_STRAP, 1),
            (VOLT_ENERGY, 8),
        ],
        &[(TIDECUB, 12)],
    );
    let st = find("P04", 2, |seed| p04_build(&spec, seed, true));
    let r = adjudicate("P04", &spec, &st, Expect::lethal());
    assert!(r.pv.contains(&Action::AttachTool {
        def_id: FEATHER_STRAP,
        slot: A0
    }));

    let ctrl = spec_of(
        micro_format(2, 1),
        &[
            (TIDECUB, 1),
            (SPARKLING, 1),
            (VOLTCREST, 1),
            (VOLT_ENERGY, 9),
        ],
        &[(TIDECUB, 12)],
    );
    let st = find("P04c", 2, |seed| p04_build(&ctrl, seed, false));
    // Without Strap the attach must pay the retreat: Sparkling's coin is the best line.
    adjudicate(
        "P04-control",
        &ctrl,
        &st,
        Expect {
            solvable: false,
            win_prob: Rational::new(1, 2),
            win_coin: 1,
            extra_turns: 0,
            conformant: false,
        },
    );
}

// ---------------------------------------------------------------------------
// P05 / P06: Supporter gust onto a damaged bench target; bench shield
// ---------------------------------------------------------------------------

/// Shared line (1 prize each, bench 3). P0: Tidecub (Tide T1, second energy T3)
/// snipes P1's benched Galewing for 30 on T3 (20 HP left). On T4 P1 optionally
/// benches Ironveil (bench-damage shield). T5 is the puzzle.
fn shield_build(spec: &MatchSpec, seed: u64, ironveil: bool, gust_in_hand: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(TIDECUB, &[])?;
    s.setup(TIDECUB, &[GALEWING])?;
    s.act(Action::AttachEnergy {
        def_id: TIDE_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: A0,
    })?;
    s.act(Action::Attack { attack_idx: 0 })?;
    s.act(Action::ChooseSlot { slot: B1_0 })?;
    if ironveil {
        s.act(Action::PlayBasicToBench { def_id: IRONVEIL })?;
    }
    s.end_turn()?;
    if gust_in_hand {
        s.need_in_hand(P0, &[GUST_COMMAND])?;
    } else {
        s.lacks_in_hand(P0, &[GUST_COMMAND])?;
    }
    s.finish(P0)
}

fn shield_spec(gust: bool) -> MatchSpec {
    let p0: &[(CardDefId, usize)] = if gust {
        &[
            (TIDECUB, 1),
            (GUST_COMMAND, 1),
            (TIDE_ENERGY, 4),
            (VOLT_ENERGY, 6),
        ]
    } else {
        &[(TIDECUB, 1), (TIDE_ENERGY, 5), (VOLT_ENERGY, 6)]
    };
    spec_of(
        micro_format(1, 3),
        p0,
        &[(TIDECUB, 4), (GALEWING, 4), (IRONVEIL, 4)],
    )
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "forced switch and taking the final prize" }
#[test]
fn p05_gust_command_drags_damaged_bench_target_for_last_prize() {
    let spec = shield_spec(true);
    let st = find("P05", 0, |seed| shield_build(&spec, seed, true, true));
    assert_eq!(damage(&st, &spec, B1_0 as usize), 30);
    let r = adjudicate("P05", &spec, &st, Expect::lethal());
    assert!(r.pv.contains(&Action::PlayTrainer {
        def_id: GUST_COMMAND
    }));
    assert!(r.pv.contains(&Action::ChooseSlot { slot: B1_0 }));
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "prevention of attack damage on the bench" }
#[test]
fn p06_bench_snipe_blocked_by_ironveil_shield_vs_unshielded_control() {
    let spec = shield_spec(false);
    // Shielded: bench snipe deals 0, Active Tidecub (70) survives 30 / 50 -> dead.
    let st = find("P06", 0, |seed| shield_build(&spec, seed, true, false));
    adjudicate("P06-shielded", &spec, &st, Expect::dead());
    let out = replay(
        &st,
        &spec,
        &[
            Action::Attack { attack_idx: 0 },
            Action::ChooseSlot { slot: B1_0 },
        ],
        0,
    );
    assert!(!matches!(out, StepOutcome::Terminal { .. }));
    // Control: no shield on the board -> the same bench snipe takes the last prize.
    let st = find("P06c", 0, |seed| shield_build(&spec, seed, false, false));
    let r = adjudicate("P06-unshielded", &spec, &st, Expect::lethal());
    assert_eq!(r.pv.last(), Some(&Action::ChooseSlot { slot: B1_0 }));
}

// ---------------------------------------------------------------------------
// P07 / P08: bench counters bypass the shield; Stadium blocks counters
// ---------------------------------------------------------------------------

/// 2 prizes, bench 3. T1 Tide on Tidecub; T3 Volt on benched Sparkling + snipe
/// P1's benched Galewing (20 HP left); T4 P1 benches Ironveil (+ Ward Sanctum).
/// T5: evolve Voltcrest, attach, retreat Tidecub: 60 x2 KOs Active Tidecub and two
/// counters (not damage, so the shield ignores them) KO Galewing: 2 prizes.
fn counters_build(spec: &MatchSpec, seed: u64, stadium: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(TIDECUB, &[SPARKLING])?;
    s.setup(TIDECUB, &[GALEWING])?;
    s.act(Action::AttachEnergy {
        def_id: TIDE_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: B0,
    })?;
    s.act(Action::Attack { attack_idx: 0 })?;
    s.act(Action::ChooseSlot { slot: B1_0 })?;
    s.act(Action::PlayBasicToBench { def_id: IRONVEIL })?;
    if stadium {
        s.act(Action::PlayTrainer {
            def_id: WARD_SANCTUM,
        })?;
    }
    s.end_turn()?;
    s.need_in_hand(P0, &[VOLTCREST, VOLT_ENERGY])?;
    s.finish(P0)
}

fn counters_spec() -> MatchSpec {
    spec_of(
        micro_format(2, 3),
        &[
            (TIDECUB, 1),
            (SPARKLING, 1),
            (VOLTCREST, 1),
            (TIDE_ENERGY, 1),
            (VOLT_ENERGY, 8),
        ],
        &[
            (TIDECUB, 3),
            (GALEWING, 3),
            (IRONVEIL, 3),
            (WARD_SANCTUM, 3),
        ],
    )
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "placing damage counters and resolving simultaneous knockouts" }
#[test]
fn p07_voltcrest_bench_counters_bypass_shield_for_double_ko() {
    let spec = counters_spec();
    let st = find("P07", 112, |seed| counters_build(&spec, seed, false));
    let r = adjudicate("P07", &spec, &st, Expect::lethal());
    assert!(r.pv.contains(&Action::Evolve {
        def_id: VOLTCREST,
        slot: B0
    }));
    let counter_picks =
        r.pv.iter()
            .filter(|a| **a == Action::ChooseSlot { slot: B1_0 })
            .count();
    assert_eq!(
        counter_picks, 2,
        "both counters on the damaged Galewing: {:?}",
        r.pv
    );
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "stadium prevention of bench counter placement" }
#[test]
fn p08_ward_sanctum_blocks_bench_counters_leaving_single_prize() {
    let spec = counters_spec();
    let st = find("P08", 340, |seed| counters_build(&spec, seed, true));
    let v = st.player_view(&spec, P0);
    assert_eq!(v.stadium.map(|(d, _)| d), Some(WARD_SANCTUM));
    adjudicate("P08", &spec, &st, Expect::dead());
}

// ---------------------------------------------------------------------------
// P09: coin-flip exact-rational expectimax
// ---------------------------------------------------------------------------

/// T3, P0: Sparkling (Volt) vs a lone undamaged Tidecub (70). 20 x2 = 40 on tails,
/// (20+20) x2 = 80 on heads: exactly 1/2, never a forced win.
fn p09_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(SPARKLING, &[])?;
    s.setup(TIDECUB, &[])?;
    s.act(Action::AttachEnergy {
        def_id: VOLT_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.finish(P0)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "coin bonus under the synthetic attack definition" }
#[test]
fn p09_sparkling_coin_flip_is_exactly_one_half() {
    let spec = spec_of(
        micro_format(2, 1),
        &[(SPARKLING, 1), (VOLT_ENERGY, 11)],
        &[(TIDECUB, 12)],
    );
    let st = find("P09", 0, |seed| p09_build(&spec, seed));
    adjudicate(
        "P09",
        &spec,
        &st,
        Expect {
            solvable: false,
            win_prob: Rational::new(1, 2),
            win_coin: 1,
            extra_turns: 0,
            conformant: false,
        },
    );
    assert_eq!(
        replay(&st, &spec, &[Action::Attack { attack_idx: 0 }], 0),
        StepOutcome::Decision { chooser: P1 },
        "tails leaves the defender alive"
    );
}

// ---------------------------------------------------------------------------
// P10: conformant hidden-information lethal check
// ---------------------------------------------------------------------------

/// T3, P0: Tidecub (Tide) vs a lone Galewing (50); hand Field Pulse + dead Gusts
/// and no energy. Open-info lethal: draw 2 finds the Volt on top -> [W+C] 50. The
/// line depends on the unrevealed deck order, so it is not conformant.
fn p10_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup(TIDECUB, &[])?;
    s.setup(GALEWING, &[])?;
    s.act(Action::AttachEnergy {
        def_id: TIDE_ENERGY,
        slot: A0,
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &[FIELD_PULSE])?;
    s.lacks_in_hand(P0, &[VOLT_ENERGY, TIDE_ENERGY])?;
    let top2 = &s
        .st
        .debug_pile_card_defs(spec, prizeline_core::deck_pile(P0))[..2];
    if !top2.contains(&VOLT_ENERGY) {
        return Err("no volt in top 2".into());
    }
    let _ = s.view(P0);
    s.finish(P0)
}

/// ruling_ref { source: "official-rulebook-2026-02; prizeline-micro-spec-v0.1", note: "draw order and concealed prize cards" }
#[test]
fn p10_conformant_passes_on_open_board_and_fails_on_hidden_top_deck() {
    // Pass: P01's lethal uses only the open board and the solver's own hand.
    let (spec, st) = p01();
    let cfg = PuzzleConfig::lethal_this_turn(&st);
    let conf = verify_conformant_lethal(&st, &spec, cfg, &[1, 2, 3, 4, 5, 6, 7, 8])
        .expect("nonempty permutation seeds");
    assert!(conf.conformant, "{conf:?}");
    assert_eq!(conf.plan, solve_deterministic_lethal(&st, &spec, cfg).pv);
    assert_eq!(conf.worlds_checked, 9);
    assert!(conf.nodes_expanded > 0 && !conf.budget_exhausted);
    eprintln!("[P10-pass] conformant nodes={}", conf.nodes_expanded);

    // Fail: lethal needs the unrevealed top-deck Volt.
    let spec = spec_of(
        micro_format(2, 1),
        &[
            (TIDECUB, 1),
            (FIELD_PULSE, 1),
            (TIDE_ENERGY, 1),
            (VOLT_ENERGY, 2),
            (GUST_COMMAND, 7),
        ],
        &[(GALEWING, 12)],
    );
    let st = find("P10", 0, |seed| p10_build(&spec, seed));
    // Open-info lethal holds; conformance is checked separately below.
    let r = adjudicate(
        "P10-open-info",
        &spec,
        &st,
        Expect {
            conformant: false,
            ..Expect::lethal()
        },
    );
    assert_eq!(
        r.pv.first(),
        Some(&Action::PlayTrainer {
            def_id: FIELD_PULSE
        })
    );
    let cfg = PuzzleConfig::lethal_this_turn(&st);
    let conf = verify_conformant_lethal(&st, &spec, cfg, &[1, 2, 3, 4, 5, 6, 7, 8])
        .expect("nonempty permutation seeds");
    assert!(!conf.conformant, "{conf:?}");
    assert!(conf.plan.is_empty());
    assert!(!conf.unsolvable_seeds.is_empty(), "{conf:?}");
    assert!(conf.worlds_solvable < conf.worlds_checked);
    assert!(conf.nodes_expanded > 0 && !conf.budget_exhausted);
    eprintln!(
        "[P10-fail] conformant=false worlds_solvable={}/{} nodes={}",
        conf.worlds_solvable, conf.worlds_checked, conf.nodes_expanded
    );
}
