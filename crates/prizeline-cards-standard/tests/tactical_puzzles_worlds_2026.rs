//! Stage 4 adjudicated CI tactical puzzle pack on the pinned 2026 Worlds Finals
//! 42-card pool.
//!
//! BENCHMARKS.md §1 "puzzle regression": CI re-solves every committed tactical
//! puzzle, verifies the exact value and PV validity, and logs expanded nodes.
//!
//! Every position is reached only through public kernel transitions from
//! `MatchState::new_initial` (opening deal, setup, scripted turns, explicit chance
//! outcomes) with `verify_invariants()` after every step: no state surgery.
//!
//! Endgame construction variant (effect tests only, same precedent as the 3-prize
//! variant in `worlds_2026_e2e.rs`): `deck_size_per_seat` and `prizes_per_seat`
//! are reduced per puzzle so a seed scan can reach the exact position; opening
//! hand size, bench size, turn-1 rules, and every in-turn rule stay
//! `STANDARD_2026_02`. Each builder carries a pinned seed.
//!
//! ruling_ref: official-rulebook-2026-02, setup, turn actions, attacks and winning.
//! Each named card uses its printing-specific ruling_ref from the Standard registry.

use std::time::Instant;

use prizeline_cards_standard::worlds_2026::{card_def_id, compile_worlds_2026_card_pool};
use prizeline_core::puzzle::{
    PuzzleConfig, Rational, solve_deterministic_lethal, solve_max_win_prob,
    verify_conformant_lethal,
};
use prizeline_core::{
    Action, CardDefId, ChanceSpec, FormatConfig, MatchOutcome, MatchSpec, MatchState, Phase, Seat,
    StepOutcome, active_slot, bench_slot, deck_pile, hand_pile,
};

// ---------------------------------------------------------------------------
// Harness: reachable-position scripting
// ---------------------------------------------------------------------------

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const PERM_SEEDS: &[u64] = &[11, 22, 33, 44];

const A0: u8 = active_slot(P0) as u8;
const B0: u8 = bench_slot(P0, 0) as u8;
const B0_1: u8 = bench_slot(P0, 1) as u8;
const A1: u8 = active_slot(P1) as u8;
const B1_0: u8 = bench_slot(P1, 0) as u8;
const B1_1: u8 = bench_slot(P1, 1) as u8;
const B1_2: u8 = bench_slot(P1, 2) as u8;

fn id(name: &str) -> CardDefId {
    card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}"))
}

fn std_format(deck: u8, prizes: u8) -> FormatConfig {
    FormatConfig {
        deck_size_per_seat: deck,
        prizes_per_seat: prizes,
        ..FormatConfig::STANDARD_2026_02
    }
}

fn spec_of(format: FormatConfig, p0: &[(&str, usize)], p1: &[(&str, usize)]) -> MatchSpec {
    let expand = |parts: &[(&str, usize)]| {
        let mut out = Vec::new();
        for &(name, n) in parts {
            out.extend(std::iter::repeat_n(id(name), n));
        }
        out
    };
    let pool = compile_worlds_2026_card_pool().expect("pool compiles");
    MatchSpec::with_predicates(
        format,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &expand(p0),
        &expand(p1),
    )
    .expect("puzzle spec")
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

    fn setup(&mut self, active: &str, bench: &[&str]) -> Result<(), String> {
        self.act(Action::SetupPlaceActive { def_id: id(active) })?;
        for &b in bench {
            self.act(Action::SetupPlaceBench { def_id: id(b) })?;
        }
        self.act(Action::Done)
    }

    fn end_turn(&mut self) -> Result<(), String> {
        self.act(Action::EndTurn)
    }

    fn attach(&mut self, energy: &str, slot: u8) -> Result<(), String> {
        self.act(Action::AttachEnergy {
            def_id: id(energy),
            slot,
        })
    }

    fn play(&mut self, trainer: &str) -> Result<(), String> {
        self.act(Action::PlayTrainer {
            def_id: id(trainer),
        })
    }

    /// Rare Candy onto `slot`, choosing Stage 2 `stage2`.
    fn candy(&mut self, slot: u8, stage2: &str) -> Result<(), String> {
        self.play("Rare Candy")?;
        self.act(Action::ChooseSlot { slot })?;
        self.act(Action::ChooseCardDef { def_id: id(stage2) })
    }

    fn hand(&self, seat: Seat) -> Vec<CardDefId> {
        let mut h = self.st.debug_pile_card_defs(self.spec, hand_pile(seat));
        h.sort();
        h
    }

    fn need_in_hand(&self, seat: Seat, cards: &[&str]) -> Result<(), String> {
        let mut h = self.hand(seat);
        for &c in cards {
            let i = h
                .iter()
                .position(|x| *x == id(c))
                .ok_or_else(|| format!("{c} not in hand"))?;
            h.remove(i);
        }
        Ok(())
    }

    fn lacks_in_hand(&self, seat: Seat, cards: &[&str]) -> Result<(), String> {
        let h = self.hand(seat);
        match cards.iter().find(|c| h.contains(&id(c))) {
            Some(c) => Err(format!("{c} unexpectedly in hand")),
            None => Ok(()),
        }
    }

    fn need_hand_len(&self, seat: Seat, n: usize) -> Result<(), String> {
        let len = self.hand(seat).len();
        if len == n {
            Ok(())
        } else {
            Err(format!("hand len {len} != {n}"))
        }
    }

    fn need_deck_len(&self, seat: Seat, n: usize) -> Result<(), String> {
        let len = self
            .st
            .debug_pile_card_defs(self.spec, deck_pile(seat))
            .len();
        if len >= n {
            Ok(())
        } else {
            Err(format!("deck len {len} < {n}"))
        }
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

fn damage(st: &MatchState, spec: &MatchSpec, slot: u8) -> u16 {
    st.player_view(spec, P0).board[slot as usize]
        .as_ref()
        .map_or(0, |b| b.damage)
}

// ---------------------------------------------------------------------------
// Harness: adjudication
// ---------------------------------------------------------------------------

/// Replay a line from `st`: listed actions at decisions, `coin` at every fair coin,
/// outcome 0 at shuffles. Returns the replayed state and its final step outcome.
fn replay(
    st: &MatchState,
    spec: &MatchSpec,
    line: &[Action],
    coin: u16,
) -> (MatchState, StepOutcome) {
    let mut s = st.snapshot();
    let mut out = s.advance(spec);
    let mut it = line.iter();
    loop {
        match out {
            StepOutcome::Terminal { .. } => {
                assert!(it.next().is_none(), "trailing action after terminal");
                return (s, out);
            }
            StepOutcome::Chance { spec: cs, .. } => {
                let o = if cs == ChanceSpec::FairCoin { coin } else { 0 };
                out = s.apply_chance(spec, o).expect("replay chance");
            }
            StepOutcome::Decision { .. } => {
                let Some(&a) = it.next() else {
                    return (s, out);
                };
                out = s
                    .apply_action(spec, a)
                    .unwrap_or_else(|e| panic!("line illegal {a:?}: {e:?}"));
            }
        }
        s.verify_invariants().expect("replay invariants");
    }
}

fn wins(out: StepOutcome, seat: Seat) -> bool {
    out == StepOutcome::Terminal {
        outcome: MatchOutcome::Winner(seat),
    }
}

#[derive(Debug, Clone, Copy)]
struct Expect {
    solvable: bool,
    win_prob: Rational,
    /// Coin outcome that replays the expectimax best line to a win, when it ends
    /// on the chance node (`None`: checked by the caller).
    win_coin: Option<u16>,
    extra_turns: u16,
}

impl Expect {
    const LETHAL: Self = Self {
        solvable: true,
        win_prob: Rational::ONE,
        win_coin: Some(0),
        extra_turns: 0,
    };
    const DEAD: Self = Self {
        solvable: false,
        win_prob: Rational::ZERO,
        win_coin: None,
        extra_turns: 0,
    };
}

struct Report {
    best_line: Vec<Action>,
    pv: Vec<Action>,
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
        let (_, out) = replay(st, spec, &lethal.pv, 0);
        assert!(
            wins(out, solver),
            "[{name}] PV does not win: {:?}",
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
    if let Some(coin) = exp.win_coin {
        let (_, out) = replay(st, spec, &ev.best_line, coin);
        assert!(
            wins(out, solver),
            "[{name}] best line does not win on coin {coin}: {:?}",
            ev.best_line
        );
    }

    let mut conf_nodes = 0;
    if exp.solvable {
        let conf = verify_conformant_lethal(st, spec, cfg, PERM_SEEDS)
            .expect("nonempty permutation seeds");
        assert!(
            conf.conformant,
            "[{name}] lethal must be conformant: {conf:?}"
        );
        assert!(!conf.budget_exhausted);
        assert_eq!(conf.worlds_solvable, PERM_SEEDS.len() + 1);
        conf_nodes = conf.nodes_expanded;
    }

    eprintln!(
        "[{name}] solvable={} win_prob={} lethal_nodes={} ev_nodes={} conformant_nodes={} \
         tt_hits={} elapsed={:?} pv={:?}",
        lethal.solvable,
        ev.win_prob,
        lethal.nodes_expanded,
        ev.nodes_expanded,
        conf_nodes,
        lethal.tt_hits,
        t0.elapsed(),
        lethal.pv
    );
    Report {
        pv: lethal.pv,
        best_line: ev.best_line,
    }
}

fn has(pv: &[Action], a: Action) -> bool {
    pv.contains(&a)
}

fn pos(pv: &[Action], a: Action) -> usize {
    pv.iter()
        .position(|x| *x == a)
        .unwrap_or_else(|| panic!("{a:?} not in {pv:?}"))
}

// ---------------------------------------------------------------------------
// W01 / W02 / W11: Phantom Dive multi-KO for the last 3 prizes
// ---------------------------------------------------------------------------

/// T3, P0: Dreepy (Fire, T1) active; hand Rare Candy + Dragapult ex + Psychic.
/// P1 (3 prizes left): Active `p1_active`, bench Budew, Budew, Fezandipiti ex.
/// Phantom Dive 200 KOs the Active and exactly 3 + 3 counters KO both Budew:
/// 3 prizes. Fezandipiti ex (210) survives, so prizes, not board-out, decide it.
fn dive_build(
    spec: &MatchSpec,
    seed: u64,
    p1_active: &str,
    p1_t2: &[Action],
    need: &[&str],
) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Dreepy", &[])?;
    s.setup(p1_active, &["Budew", "Budew", "Fezandipiti ex"])?;
    s.attach("Fire Energy", A0)?;
    s.end_turn()?;
    for &a in p1_t2 {
        s.act(a)?;
    }
    if s.st.active_seat() == P1 {
        s.end_turn()?;
    }
    s.need_in_hand(P0, &["Rare Candy", "Dragapult ex", "Psychic Energy"])?;
    s.need_in_hand(P0, need)?;
    s.finish(P0)
}

fn dive_spec(p0_extra: &[(&str, usize)], p1: &[(&str, usize)]) -> MatchSpec {
    let mut p0 = vec![
        ("Dreepy", 1),
        ("Fire Energy", 1),
        ("Psychic Energy", 1),
        ("Rare Candy", 1),
        ("Dragapult ex", 1),
    ];
    let extra: usize = p0_extra.iter().map(|&(_, n)| n).sum();
    p0.extend_from_slice(p0_extra);
    p0.push(("Kadabra", 9 - extra));
    spec_of(std_format(14, 3), &p0, p1)
}

fn counter_picks(pv: &[Action], slot: u8) -> usize {
    let attack = pos(pv, Action::Attack { attack_idx: 1 });
    pv[attack..]
        .iter()
        .filter(|a| **a == Action::ChooseSlot { slot })
        .count()
}

/// ruling_ref { source: "limitless:TWM/130", note: "attack damage and bench counter placement" }
#[test]
fn w01_phantom_dive_200_plus_six_counters_takes_last_three_prizes() {
    let spec = dive_spec(&[], &[("Shaymin", 4), ("Budew", 6), ("Fezandipiti ex", 4)]);
    let st = find("W01", 6, |seed| {
        dive_build(&spec, seed, "Shaymin", &[], &[])
    });
    let r = adjudicate("W01", &spec, &st, Expect::LETHAL);
    assert_eq!(counter_picks(&r.pv, B1_0), 3, "{:?}", r.pv);
    assert_eq!(counter_picks(&r.pv, B1_1), 3, "{:?}", r.pv);
    assert_eq!(counter_picks(&r.pv, B1_2), 0, "{:?}", r.pv);
}

/// ruling_ref { source: "limitless:PFL/85, limitless:MEG/127, limitless:TWM/130", note: "stadium replacement and counter prevention" }
#[test]
fn w02_battle_cage_forces_risky_ruins_before_phantom_dive() {
    let cage = [Action::PlayTrainer {
        def_id: id("Battle Cage"),
    }];
    let p1 = [
        ("Shaymin", 4),
        ("Budew", 5),
        ("Fezandipiti ex", 3),
        ("Battle Cage", 2),
    ];
    let spec = dive_spec(&[("Risky Ruins", 1)], &p1);
    let st = find("W02", 107, |seed| {
        dive_build(&spec, seed, "Shaymin", &cage, &["Risky Ruins"])
    });
    assert_eq!(
        st.player_view(&spec, P0).stadium.map(|(d, _)| d),
        Some(id("Battle Cage"))
    );
    let r = adjudicate("W02", &spec, &st, Expect::LETHAL);
    let ruins = pos(
        &r.pv,
        Action::PlayTrainer {
            def_id: id("Risky Ruins"),
        },
    );
    assert!(ruins < pos(&r.pv, Action::Attack { attack_idx: 1 }));

    // Control: no Risky Ruins -> Battle Cage stops all 6 counters -> one prize only.
    let ctrl = dive_spec(&[], &p1);
    let st = find("W02c", 6, |seed| {
        dive_build(&ctrl, seed, "Shaymin", &cage, &[])
    });
    adjudicate("W02-control", &ctrl, &st, Expect::DEAD);
}

/// ruling_ref { source: "limitless:ASC/16, limitless:MEG/125", note: "item lock across the turn boundary" }
#[test]
fn w11_budew_item_lock_blocks_rare_candy_lethal() {
    let spec = dive_spec(&[], &[("Budew", 10), ("Fezandipiti ex", 4)]);
    let lock = [Action::Attack { attack_idx: 0 }];
    // Locked: Budew's T2 attack locks Items on T3 -> no Rare Candy; Dreepy's 40
    // only takes the Active Budew (1 of 3 prizes).
    let st = find("W11", 6, |seed| {
        dive_build(&spec, seed, "Budew", &lock, &[])
    });
    assert_eq!(damage(&st, &spec, A0), 10);
    assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer {
        def_id: id("Rare Candy")
    }));
    adjudicate("W11-locked", &spec, &st, Expect::DEAD);
    // Unlocked: same deal, Budew passes T2 -> Rare Candy line takes 3 prizes.
    let st = find("W11u", 6, |seed| dive_build(&spec, seed, "Budew", &[], &[]));
    let r = adjudicate("W11-unlocked", &spec, &st, Expect::LETHAL);
    assert!(has(
        &r.pv,
        Action::PlayTrainer {
            def_id: id("Rare Candy")
        }
    ));
}

// ---------------------------------------------------------------------------
// W03: Munkidori moves counters into Phantom Dive range
// ---------------------------------------------------------------------------

/// T5, P0 (2 prizes): Dreepy (Fire) active, Munkidori (+Darkness on T3 unless
/// `control`) and a Risky-Ruins-damaged Dreepy (20) benched; hand Rare Candy +
/// Dragapult ex + Psychic (+ Darkness). P1: lone Fezandipiti ex (210).
/// Dive 200 alone falls short; Munkidori moves 2 counters first: 220.
/// Control (no Darkness on T3): one attach cannot fund both Dive and the ability.
fn w03_build(spec: &MatchSpec, seed: u64, control: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Dreepy", &["Munkidori"])?;
    s.setup("Fezandipiti ex", &[])?;
    s.attach("Fire Energy", A0)?;
    s.play("Risky Ruins")?;
    s.act(Action::PlayBasicToBench {
        def_id: id("Dreepy"),
    })?;
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Darkness Energy"])?;
    if !control {
        s.attach("Darkness Energy", B0)?;
    }
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Rare Candy", "Dragapult ex", "Psychic Energy"])?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:TWM/95, limitless:TWM/130", note: "counter movement before the attack" }
#[test]
fn w03_munkidori_adrena_brain_moves_counters_into_phantom_dive_range() {
    let spec = spec_of(
        std_format(16, 2),
        &[
            ("Dreepy", 2),
            ("Munkidori", 1),
            ("Fire Energy", 1),
            ("Darkness Energy", 1),
            ("Psychic Energy", 1),
            ("Rare Candy", 1),
            ("Dragapult ex", 1),
            ("Risky Ruins", 1),
            ("Kadabra", 7),
        ],
        &[("Fezandipiti ex", 4), ("Kadabra", 12)],
    );
    let st = find("W03", 8195, |seed| w03_build(&spec, seed, false));
    assert_eq!(
        damage(&st, &spec, B0_1),
        20,
        "Risky Ruins counters on own Dreepy"
    );
    let r = adjudicate("W03", &spec, &st, Expect::LETHAL);
    let ability = pos(&r.pv, Action::UseAbility { slot: B0 });
    assert!(ability < pos(&r.pv, Action::Attack { attack_idx: 1 }));

    let st = find("W03c", 8195, |seed| w03_build(&spec, seed, true));
    adjudicate("W03-control", &spec, &st, Expect::DEAD);
}

// ---------------------------------------------------------------------------
// W04: Boss's Orders onto the benched 2-prize Fezandipiti ex
// ---------------------------------------------------------------------------

/// 3 prizes. T3: Dive KOs Active Budew (1 prize) and parks 6 counters on benched
/// Fezandipiti ex; P1 promotes Shaymin. T5 (2 prizes left): Diving Shaymin is 1
/// prize; Boss's Orders onto the 150-HP-left Fezandipiti ex is 2 prizes and game.
fn w04_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Dreepy", &[])?;
    s.setup("Budew", &["Fezandipiti ex", "Shaymin"])?;
    s.attach("Fire Energy", A0)?;
    s.end_turn()?;
    s.end_turn()?;
    s.candy(A0, "Dragapult ex")?;
    s.attach("Psychic Energy", A0)?;
    s.act(Action::Attack { attack_idx: 1 })?;
    for _ in 0..6 {
        s.act(Action::ChooseSlot { slot: B1_0 })?;
    }
    s.act(Action::ChooseSlot { slot: B1_1 })?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Boss's Orders"])?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:MEG/114, limitless:ASC/142", note: "forced switch and prize value" }
#[test]
fn w04_boss_orders_pulls_two_prize_fezandipiti_for_game() {
    let spec = spec_of(
        std_format(15, 3),
        &[
            ("Dreepy", 1),
            ("Fire Energy", 1),
            ("Psychic Energy", 1),
            ("Rare Candy", 1),
            ("Dragapult ex", 1),
            ("Boss's Orders", 1),
            ("Kadabra", 9),
        ],
        &[
            ("Budew", 4),
            ("Fezandipiti ex", 4),
            ("Shaymin", 4),
            ("Kadabra", 3),
        ],
    );
    let st = find("W04", 19, |seed| w04_build(&spec, seed));
    assert_eq!(damage(&st, &spec, B1_0), 60);
    assert_eq!(st.player_view(&spec, P0).own_prizes_len, 2);
    let r = adjudicate("W04", &spec, &st, Expect::LETHAL);
    let boss = pos(
        &r.pv,
        Action::PlayTrainer {
            def_id: id("Boss's Orders"),
        },
    );
    assert_eq!(r.pv[boss + 1], Action::ChooseSlot { slot: B1_0 });
}

// ---------------------------------------------------------------------------
// W05: Air Balloon frees a trapped Active
// ---------------------------------------------------------------------------

/// T5, P0: Munkidori (no energy, retreat 1) active, fully powered Dragapult ex
/// benched, no energy left anywhere. P1: lone Shaymin. Air Balloon -> free retreat
/// -> Phantom Dive. Control (no Balloon in the list): trapped, dead.
fn w05_build(spec: &MatchSpec, seed: u64, balloon: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Munkidori", &["Dreepy"])?;
    s.setup("Shaymin", &[])?;
    s.attach("Fire Energy", B0)?;
    s.end_turn()?;
    s.end_turn()?;
    s.candy(B0, "Dragapult ex")?;
    s.attach("Psychic Energy", B0)?;
    s.end_turn()?;
    s.end_turn()?;
    if balloon {
        s.need_in_hand(P0, &["Air Balloon"])?;
    }
    s.finish(P0)
}

/// ruling_ref { source: "limitless:ASC/181, limitless:TWM/130", note: "retreat cost and the ensuing attack" }
#[test]
fn w05_air_balloon_free_retreat_into_dragapult_lethal() {
    let deck = |balloon: usize| {
        spec_of(
            std_format(15, 2),
            &[
                ("Munkidori", 1),
                ("Dreepy", 1),
                ("Fire Energy", 1),
                ("Psychic Energy", 1),
                ("Rare Candy", 1),
                ("Dragapult ex", 1),
                ("Air Balloon", balloon),
                ("Kadabra", 9 - balloon),
            ],
            &[("Shaymin", 4), ("Kadabra", 11)],
        )
    };
    let spec = deck(1);
    let st = find("W05", 1917, |seed| w05_build(&spec, seed, true));
    let r = adjudicate("W05", &spec, &st, Expect::LETHAL);
    let balloon = pos(
        &r.pv,
        Action::AttachTool {
            def_id: id("Air Balloon"),
            slot: A0,
        },
    );
    assert!(balloon < pos(&r.pv, Action::Retreat { bench_slot: B0 }));

    let ctrl = deck(0);
    let st = find("W05c", 111, |seed| w05_build(&ctrl, seed, false));
    adjudicate("W05-control", &ctrl, &st, Expect::DEAD);
}

// ---------------------------------------------------------------------------
// W06 / W07 / W12: Powerful Hand hand-size thresholds
// ---------------------------------------------------------------------------

/// T5, P0: Alakazam (Psychic) active (Rare Candy on T3, draw trigger declined),
/// Dunsparce benched; 5-card hand incl. Dudunsparce. P1: lone Genesect (110).
/// 5 x 20 = 100 falls short; evolving Dudunsparce (-1) and Run Away Draw (+3) first
/// gives 7 x 20 = 140.
fn w06_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Abra", &["Dunsparce"])?;
    s.setup("Genesect", &[])?;
    s.attach("Psychic Energy", A0)?;
    s.end_turn()?;
    s.end_turn()?;
    s.candy(A0, "Alakazam")?;
    s.act(Action::ChooseCount { count: 0 })?;
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Dudunsparce"])?;
    s.need_hand_len(P0, 5)?;
    s.need_deck_len(P0, 3)?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:TEF/129, limitless:MEG/56", note: "hand growth before counter placement" }
#[test]
fn w06_dudunsparce_run_away_draw_grows_hand_before_powerful_hand() {
    let spec = spec_of(
        std_format(15, 2),
        &[
            ("Abra", 1),
            ("Dunsparce", 1),
            ("Psychic Energy", 1),
            ("Rare Candy", 1),
            ("Alakazam", 1),
            ("Dudunsparce", 1),
            ("Drakloak", 9),
        ],
        &[("Genesect", 4), ("Kadabra", 11)],
    );
    let st = find("W06", 111, |seed| w06_build(&spec, seed));
    let r = adjudicate("W06", &spec, &st, Expect::LETHAL);
    let draw = pos(&r.pv, Action::UseAbility { slot: B0 });
    assert!(draw < pos(&r.pv, Action::Attack { attack_idx: 0 }));
}

/// T3, P0: Abra (Psychic) active; 7-card hand incl. Rare Candy + Alakazam.
/// P1: lone Munkidori (110). Candy + evolve leaves 5 cards (100); accepting the
/// evolve-from-hand draw 3 makes 8 cards (160).
fn w07_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Abra", &[])?;
    s.setup("Munkidori", &[])?;
    s.attach("Psychic Energy", A0)?;
    s.end_turn()?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Rare Candy", "Alakazam"])?;
    s.need_hand_len(P0, 7)?;
    s.need_deck_len(P0, 3)?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:MEG/125, limitless:MEG/56", note: "evolution and draw before counter placement" }
#[test]
fn w07_rare_candy_alakazam_psychic_draw_then_powerful_hand() {
    let spec = spec_of(
        std_format(14, 2),
        &[
            ("Abra", 1),
            ("Psychic Energy", 1),
            ("Rare Candy", 1),
            ("Alakazam", 1),
            ("Drakloak", 10),
        ],
        &[("Munkidori", 4), ("Kadabra", 10)],
    );
    let st = find("W07", 6, |seed| w07_build(&spec, seed));
    let r = adjudicate("W07", &spec, &st, Expect::LETHAL);
    let accept = pos(&r.pv, Action::ChooseCount { count: 1 });
    assert!(accept < pos(&r.pv, Action::Attack { attack_idx: 0 }));
}

/// T3, P0: Abra (Psychic) active; 7-card hand incl. Rare Candy, Alakazam, Enriching
/// Energy. P1: Active Fezandipiti ex (210), benched Genesect (+ Air Balloon on T2).
/// Candy + draw 3 = 8 cards (160); Enriching (-1, +4) = 11 cards (220). Genesect
/// with a Tool locks the ACE SPEC energy: 160 < 210, dead.
fn w12_build(spec: &MatchSpec, seed: u64, tool: bool) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Abra", &[])?;
    s.setup("Fezandipiti ex", &["Genesect"])?;
    s.attach("Psychic Energy", A0)?;
    s.end_turn()?;
    if tool {
        s.act(Action::AttachTool {
            def_id: id("Air Balloon"),
            slot: B1_0,
        })?;
    }
    s.end_turn()?;
    s.need_in_hand(P0, &["Rare Candy", "Alakazam", "Enriching Energy"])?;
    s.need_hand_len(P0, 7)?;
    s.need_deck_len(P0, 7)?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:SFA/40, limitless:ASC/181, limitless:SSP/191", note: "tool-dependent restriction on special energy" }
#[test]
fn w12_genesect_tool_locks_enriching_energy_for_powerful_hand() {
    let spec = spec_of(
        std_format(18, 2),
        &[
            ("Abra", 1),
            ("Psychic Energy", 1),
            ("Rare Candy", 1),
            ("Alakazam", 1),
            ("Enriching Energy", 1),
            ("Drakloak", 13),
        ],
        &[
            ("Fezandipiti ex", 3),
            ("Genesect", 3),
            ("Air Balloon", 3),
            ("Kadabra", 9),
        ],
    );
    let st = find("W12", 2, |seed| w12_build(&spec, seed, true));
    assert!(!st.legal_actions(&spec).as_slice().iter().any(
        |a| matches!(a, Action::AttachEnergy { def_id, .. } if *def_id == id("Enriching Energy"))
    ));
    adjudicate("W12-tool", &spec, &st, Expect::DEAD);

    let st = find("W12u", 2, |seed| w12_build(&spec, seed, false));
    let r = adjudicate("W12-no-tool", &spec, &st, Expect::LETHAL);
    assert!(r.pv.iter().any(
        |a| matches!(a, Action::AttachEnergy { def_id, .. } if *def_id == id("Enriching Energy"))
    ));
}

// ---------------------------------------------------------------------------
// W08 / W09: Cruel Arrow vs bench protections
// ---------------------------------------------------------------------------

/// T5, P0 (1 prize): Fezandipiti ex with 2 Darkness, a third in hand.
fn arrow_build(
    spec: &MatchSpec,
    seed: u64,
    p1_active: &str,
    p1_bench: &[&str],
    p1_t4: &[Action],
) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Fezandipiti ex", &[])?;
    s.setup(p1_active, p1_bench)?;
    s.attach("Darkness Energy", A0)?;
    s.end_turn()?;
    s.end_turn()?;
    s.attach("Darkness Energy", A0)?;
    s.end_turn()?;
    for &a in p1_t4 {
        s.act(a)?;
    }
    s.end_turn()?;
    s.need_in_hand(P0, &["Darkness Energy"])?;
    s.finish(P0)
}

fn arrow_line(target: u8) -> [Action; 3] {
    [
        Action::AttachEnergy {
            def_id: id("Darkness Energy"),
            slot: A0,
        },
        Action::Attack { attack_idx: 0 },
        Action::ChooseSlot { slot: target },
    ]
}

/// Bench damage dealt by Cruel Arrow into `target` from `st`.
fn arrow_damage(st: &MatchState, spec: &MatchSpec, target: u8) -> u16 {
    let before = damage(st, spec, target);
    let (after, _) = replay(st, spec, &arrow_line(target), 0);
    assert!(
        after.player_view(spec, P0).board[target as usize].is_some(),
        "target was knocked out"
    );
    damage(&after, spec, target) - before
}

/// ruling_ref { source: "limitless:ASC/142, limitless:DRI/10", note: "bench protection against targeted damage" }
#[test]
fn w08_cruel_arrow_shaymin_shield_forces_active_target() {
    let spec = spec_of(
        std_format(14, 1),
        &[
            ("Fezandipiti ex", 1),
            ("Darkness Energy", 4),
            ("Kadabra", 9),
        ],
        &[
            ("Dunsparce", 3),
            ("Shaymin", 3),
            ("Budew", 3),
            ("Meowth ex", 3),
            ("Kadabra", 2),
        ],
    );
    // P1: Active Dunsparce (70); bench Shaymin, Budew (30, shielded), Meowth ex (170).
    let st = find("W08", 6, |seed| {
        arrow_build(
            &spec,
            seed,
            "Dunsparce",
            &["Shaymin", "Budew", "Meowth ex"],
            &[],
        )
    });
    let r = adjudicate("W08", &spec, &st, Expect::LETHAL);
    assert_eq!(r.pv.last(), Some(&Action::ChooseSlot { slot: A1 }));
    assert_eq!(
        arrow_damage(&st, &spec, B1_1),
        0,
        "Budew shielded by Shaymin"
    );
    assert_eq!(arrow_damage(&st, &spec, B1_0), 0, "Shaymin shields itself");
    assert_eq!(
        arrow_damage(&st, &spec, B1_2),
        100,
        "Rule Box target not shielded"
    );
}

/// ruling_ref { source: "limitless:ASC/142, limitless:TWM/130", note: "bench protection on the defending creature" }
#[test]
fn w09_cruel_arrow_blocked_by_tera_on_benched_dragapult_ex() {
    let spec = spec_of(
        std_format(14, 1),
        &[
            ("Fezandipiti ex", 1),
            ("Darkness Energy", 4),
            ("Kadabra", 9),
        ],
        &[
            ("Fezandipiti ex", 2),
            ("Dreepy", 2),
            ("Shaymin", 2),
            ("Budew", 2),
            ("Rare Candy", 2),
            ("Dragapult ex", 2),
            ("Kadabra", 2),
        ],
    );
    // P1: Active Fezandipiti ex (210); bench Dreepy -> Dragapult ex (Rare Candy T4),
    // Shaymin, Budew. P1 builds its Stage 2 on T4 through public transitions.
    let t4 = [
        Action::PlayTrainer {
            def_id: id("Rare Candy"),
        },
        Action::ChooseSlot { slot: B1_0 },
        Action::ChooseCardDef {
            def_id: id("Dragapult ex"),
        },
    ];
    let st = find("W09", 11, |seed| {
        arrow_build(
            &spec,
            seed,
            "Fezandipiti ex",
            &["Dreepy", "Shaymin", "Budew"],
            &t4,
        )
    });
    let v = st.player_view(&spec, P0);
    assert_eq!(
        v.board[B1_0 as usize].as_ref().and_then(|b| b.root_def),
        Some(id("Dragapult ex"))
    );
    adjudicate("W09", &spec, &st, Expect::DEAD);
    assert_eq!(
        arrow_damage(&st, &spec, B1_0),
        0,
        "Tera: benched Dragapult ex takes 0"
    );
    assert_eq!(
        arrow_damage(&st, &spec, B1_2),
        0,
        "Budew shielded by Shaymin"
    );
    assert_eq!(
        arrow_damage(&st, &spec, A1),
        100,
        "Active Fezandipiti ex takes 100"
    );
}

// ---------------------------------------------------------------------------
// W10: Crushing Hammer exact-rational expectimax (2-turn horizon)
// ---------------------------------------------------------------------------

/// T3, P0 (1 prize): lone Dreepy (Fire); hand Crushing Hammer + Psychic. P1:
/// Shaymin (80, 1 Darkness) active, Fezandipiti ex benched, no energy left in P1's
/// list. Dreepy hits 40 now and 40 on T5. Heads strips Shaymin's only energy, so it
/// cannot retreat and falls on T5; tails lets P1 retreat into the 210-HP Fez.
fn w10_build(spec: &MatchSpec, seed: u64) -> Built {
    let mut s = Script::deal(spec, seed)?;
    s.setup("Dreepy", &[])?;
    s.setup("Shaymin", &["Fezandipiti ex"])?;
    s.attach("Fire Energy", A0)?;
    s.end_turn()?;
    s.attach("Darkness Energy", A1)?;
    s.end_turn()?;
    s.need_in_hand(P0, &["Crushing Hammer", "Psychic Energy"])?;
    s.lacks_in_hand(P0, &["Boss's Orders"])?;
    s.finish(P0)
}

/// ruling_ref { source: "limitless:POR/71, limitless:TWM/128, limitless:DRI/10", note: "coin-dependent energy discard and retreat" }
#[test]
fn w10_crushing_hammer_coin_is_exactly_one_half_over_two_turns() {
    let spec = spec_of(
        std_format(13, 1),
        &[
            ("Dreepy", 1),
            ("Fire Energy", 1),
            ("Psychic Energy", 1),
            ("Crushing Hammer", 1),
            ("Kadabra", 9),
        ],
        &[
            ("Shaymin", 3),
            ("Fezandipiti ex", 3),
            ("Darkness Energy", 1),
            ("Kadabra", 6),
        ],
    );
    let st = find("W10", 6, |seed| w10_build(&spec, seed));
    let report = adjudicate(
        "W10",
        &spec,
        &st,
        Expect {
            solvable: false,
            win_prob: Rational::new(1, 2),
            win_coin: None,
            extra_turns: 2,
        },
    );
    assert!(report.best_line.contains(&Action::PlayTrainer {
        def_id: id("Crushing Hammer")
    }));
    let (tail, outcome) = replay(&st, &spec, &report.best_line, 0);
    assert!(!wins(outcome, P0));
    assert!(tail.turn() > st.turn() + 2 || matches!(outcome, StepOutcome::Terminal { .. }));
    // Adjudicate the coin branches exactly: heads is a forced win, tails is lost.
    let hammer = [
        Action::AttachEnergy {
            def_id: id("Psychic Energy"),
            slot: A0,
        },
        Action::PlayTrainer {
            def_id: id("Crushing Hammer"),
        },
    ];
    let cfg = PuzzleConfig::lethal_this_turn(&st).with_extra_turns(2);
    for (coin, expect_win) in [(1u16, true), (0u16, false)] {
        let (branch, out) = replay(&st, &spec, &hammer, coin);
        assert!(matches!(out, StepOutcome::Decision { chooser: P0 }));
        let res = solve_deterministic_lethal(&branch, &spec, cfg);
        assert_eq!(res.solvable, expect_win, "coin {coin}: {res:?}");
        assert!(res.nodes_expanded > 0 && !res.budget_exhausted);
        if expect_win {
            let (_, out) = replay(&branch, &spec, &res.pv, 0);
            assert!(wins(out, P0));
        }
        eprintln!(
            "[W10 coin={coin}] solvable={} nodes={}",
            res.solvable, res.nodes_expanded
        );
    }
}
