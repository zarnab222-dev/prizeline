//! End-to-end Worlds 2026 Finals engine tests:
//! - 100 full random legal 120-card games (Hedrick Dragapult ex vs Cassiraga
//!   Alakazam / Dudunsparce) with `verify_invariants()` at every step and
//!   `PlayerView` noninterference on sampled steps;
//! - scripted ruling scenarios for card interactions that random play reaches
//!   too rarely to trust (bench protection vs counters, evolution-skip triggers,
//!   1..=5 discard recovery, ACE SPEC lock, bottom-deck hand disruption,
//!   empty-hand disruption gates, hand-reveal pause / compulsory discard,
//!   no-effect ability gates, self-bounce KO promotion order).

use std::collections::{BTreeMap, BTreeSet};

use prizeline_cards_standard::worlds_2026::{
    CompiledCardPool, build_worlds_2026_match_spec, card_def_id, compile_worlds_2026_card_pool,
};
use prizeline_core::{
    Action, CardDefId, FormatConfig, MatchSpec, MatchState, Phase, PlayerView, PromptKind,
    RngDomain, Seat, StepOutcome, Supertype, active_slot, deck_pile, hand_pile, keyed_bounded,
};

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

fn id(name: &str) -> CardDefId {
    card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}"))
}

fn pool() -> CompiledCardPool {
    compile_worlds_2026_card_pool().expect("pool compiles")
}

fn deck(parts: &[(&str, usize)]) -> Vec<CardDefId> {
    let mut out = Vec::new();
    for &(name, n) in parts {
        out.extend(std::iter::repeat_n(id(name), n));
    }
    assert_eq!(out.len(), 60, "scenario decks must be exactly 60 cards");
    out
}

fn scenario_spec(format: FormatConfig, p0: &[(&str, usize)], p1: &[(&str, usize)]) -> MatchSpec {
    let pool = pool();
    MatchSpec::with_predicates(format, pool.card_defs, pool.programs, pool.predicates, &deck(p0), &deck(p1))
        .expect("scenario spec valid")
}

struct Driver<'a> {
    spec: &'a MatchSpec,
    st: MatchState,
    out: StepOutcome,
    steps: usize,
}

impl<'a> Driver<'a> {
    fn new(spec: &'a MatchSpec, seed: u64, first: Seat) -> Self {
        let mut st = MatchState::new_initial(spec, seed, 0, first);
        st.advance(spec);
        let (_, out) = st.sample_chance(spec).expect("opening deal");
        let mut d = Self {
            spec,
            st,
            out,
            steps: 0,
        };
        d.settle();
        d
    }

    fn settle(&mut self) {
        while let StepOutcome::Chance { .. } = self.out {
            self.out = self.st.sample_chance(self.spec).expect("chance").1;
            self.st
                .verify_invariants()
                .expect("invariants after chance");
        }
    }

    fn running(&self) -> bool {
        !matches!(self.out, StepOutcome::Terminal { .. }) && self.steps < 20_000
    }

    fn chooser(&self) -> Seat {
        self.st.chooser()
    }

    fn legal(&self) -> Vec<Action> {
        self.st.legal_actions(self.spec).as_slice().to_vec()
    }

    fn view(&self, seat: Seat) -> PlayerView {
        self.st.player_view(self.spec, seat)
    }

    fn prompt(&self) -> PromptKind {
        self.view(self.chooser()).prompt_kind
    }

    fn in_main(&self, seat: Seat) -> bool {
        self.running() && self.st.phase() == Phase::Main && self.st.active_seat() == seat
    }

    fn act(&mut self, a: Action) {
        self.out = self
            .st
            .apply_action(self.spec, a)
            .expect("scripted action must be legal");
        self.steps += 1;
        self.st
            .verify_invariants()
            .expect("invariants after action");
        self.settle();
    }

    /// Board damage summed over every occupied slot of `seat`.
    fn board_damage(&self, seat: Seat) -> u16 {
        let v = self.view(seat);
        own_slots(seat)
            .filter_map(|s| v.board[s].as_ref())
            .map(|b| b.damage)
            .sum()
    }

    fn bench_count(&self, seat: Seat) -> usize {
        let v = self.view(seat);
        own_slots(seat)
            .filter(|&s| s != active_slot(seat))
            .filter(|&s| v.board[s].is_some())
            .count()
    }

    fn discard_creatures(&self, seat: Seat) -> usize {
        self.view(seat)
            .own_discard
            .iter()
            .filter(|&&d| self.spec.def(d).supertype == Supertype::Creature)
            .count()
    }
}

fn own_slots(seat: Seat) -> impl Iterator<Item = usize> {
    // Active + bench slots for `seat` (MAX_BOARD_SLOTS = 18, split evenly).
    let base = active_slot(seat);
    base..base + 9
}

fn find(legal: &[Action], pred: impl Fn(&Action) -> bool) -> Option<Action> {
    legal.iter().copied().find(|a| pred(a))
}

/// Default low-agency policy: end the turn, finish optional selections, else first legal.
fn fallback(legal: &[Action]) -> Action {
    find(legal, |a| *a == Action::EndTurn)
        .or_else(|| find(legal, |a| *a == Action::Done))
        .unwrap_or(legal[0])
}

/// Passive opponent: bench everything it can, optionally play a chosen card, never attack.
fn passive_bencher(d: &Driver<'_>, legal: &[Action], play: Option<CardDefId>) -> Action {
    if let Some(def) = play
        && let Some(a) = find(legal, |a| *a == Action::PlayTrainer { def_id: def })
    {
        return a;
    }
    let _ = d;
    find(legal, |a| {
        matches!(
            a,
            Action::SetupPlaceBench { .. } | Action::PlayBasicToBench { .. }
        )
    })
    .unwrap_or_else(|| fallback(legal))
}

// ---------------------------------------------------------------------------
// 1. 100-game random fuzz on the pinned Worlds 2026 Finals 120-card spec
// ---------------------------------------------------------------------------

#[test]
fn worlds_2026_finals_100_random_games_invariants_and_noninterference() {
    let (spec, report) = build_worlds_2026_match_spec();
    assert_eq!(spec.card_count, 120);
    eprintln!("op saturation: {report}");

    let mut completed = 0usize;
    let mut decisions = 0usize;
    let mut chances = 0usize;
    let mut noninterference_checks = 0usize;
    let mut trainers_played: BTreeSet<CardDefId> = BTreeSet::new();
    let mut abilities_used = 0usize;
    let mut attacks = 0usize;
    let mut winners: BTreeMap<String, usize> = BTreeMap::new();
    let mut retreat_checks = 0usize;

    for episode in 0u64..100 {
        let first = if episode.is_multiple_of(2) {
            Seat::P0
        } else {
            Seat::P1
        };
        let mut st = MatchState::new_initial(&spec, 0x2026_F1A1, episode, first);
        st.verify_invariants().expect("initial invariants");
        let mut out = st.advance(&spec);
        let mut ctr = 0u64;
        let mut steps = 0usize;
        loop {
            steps += 1;
            assert!(steps < 200_000, "episode {episode} exceeded step cap");
            st.verify_invariants()
                .unwrap_or_else(|e| panic!("invariant violation ep {episode} step {steps}: {e:?}"));

            if steps.is_multiple_of(5) {
                for viewer in [Seat::P0, Seat::P1] {
                    let perm =
                        st.clone_with_permuted_hidden(&spec, viewer, episode * 7919 + steps as u64);
                    perm.verify_invariants().expect("permuted invariants");
                    let a = st.player_view(&spec, viewer);
                    let b = perm.player_view(&spec, viewer);
                    assert_eq!(
                        a, b,
                        "NONINTERFERENCE LEAK {viewer:?} ep {episode} step {steps}"
                    );
                    assert_eq!(a.infoset_hash(), b.infoset_hash());
                    noninterference_checks += 1;
                }
            }

            match out {
                StepOutcome::Terminal { outcome } => {
                    *winners.entry(format!("{outcome:?}")).or_default() += 1;
                    completed += 1;
                    break;
                }
                StepOutcome::Chance { .. } => {
                    chances += 1;
                    out = st.sample_chance(&spec).expect("sample chance").1;
                }
                StepOutcome::Decision { .. } => {
                    decisions += 1;
                    for (slot, &cost) in st.effective_retreat_costs(&spec).iter().enumerate() {
                        assert_eq!(
                            cost,
                            st.effective_retreat_cost(&spec, slot),
                            "batched retreat cost ep {episode} step {steps} slot {slot}"
                        );
                        retreat_checks += 1;
                    }
                    let legal = st.legal_actions(&spec);
                    assert!(
                        !legal.is_empty(),
                        "empty legal set ep {episode} step {steps}"
                    );
                    let idx = keyed_bounded(
                        0xD1A6_0A11,
                        episode,
                        RngDomain::DrawChoice,
                        &mut ctr,
                        legal.len() as u64,
                    ) as usize;
                    let act = legal.as_slice()[idx];
                    match act {
                        Action::PlayTrainer { def_id } => {
                            trainers_played.insert(def_id);
                        }
                        Action::UseAbility { .. } => abilities_used += 1,
                        Action::Attack { .. } => attacks += 1,
                        _ => {}
                    }
                    out = st.apply_action(&spec, act).unwrap_or_else(|e| {
                        panic!("legal action rejected ep {episode} step {steps}: {e:?}")
                    });
                }
            }
        }
    }

    eprintln!(
        "fuzz: completed={completed} decisions={decisions} chances={chances} \
         noninterference_checks={noninterference_checks} distinct_trainers_played={} \
         abilities={abilities_used} attacks={attacks} outcomes={winners:?}",
        trainers_played.len()
    );
    assert_eq!(completed, 100);
    assert_eq!(retreat_checks, decisions * prizeline_core::MAX_BOARD_SLOTS);
    assert!(decisions > 5_000);
    assert!(chances > 500);
    assert!(attacks > 100);
    assert!(abilities_used > 50);
    assert!(
        trainers_played.len() >= 15,
        "random play exercised too few trainers"
    );
}

// ---------------------------------------------------------------------------
// 2. Phantom-dive-style bench counters: through bench-damage shield, not through Stadium
// ---------------------------------------------------------------------------

fn run_bench_counter_scenario(with_cage: bool) -> usize {
    let p1: &[(&str, usize)] = if with_cage {
        &[
            ("Shaymin", 36),
            ("Battle Cage", 12),
            ("Darkness Energy", 12),
        ]
    } else {
        &[("Shaymin", 40), ("Darkness Energy", 20)]
    };
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[
            ("Dreepy", 20),
            ("Dragapult ex", 12),
            ("Rare Candy", 12),
            ("Fire Energy", 8),
            ("Psychic Energy", 8),
        ],
        p1,
    );
    let (fire, psychic, candy, pult, cage) = (
        id("Fire Energy"),
        id("Psychic Energy"),
        id("Rare Candy"),
        id("Dragapult ex"),
        id("Battle Cage"),
    );
    let act0 = active_slot(Seat::P0) as u8;
    let mut realized = 0;

    for seed in 0u64..40 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        while d.running() {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, with_cage.then_some(cage));
                d.act(a);
                continue;
            }
            if d.in_main(Seat::P0) {
                if let Some(a) = find(&legal, |a| *a == Action::PlayTrainer { def_id: candy }) {
                    d.act(a);
                    continue;
                }
                let has_fire = d.view(Seat::P0).board[act0 as usize]
                    .as_ref()
                    .is_some_and(|b| b.attached_energy.contains(&fire));
                let want = if has_fire { psychic } else { fire };
                if let Some(a) = find(&legal, |a| {
                    *a == Action::AttachEnergy {
                        def_id: want,
                        slot: act0,
                    }
                }) {
                    d.act(a);
                    continue;
                }
                let active_is_pult = d.view(Seat::P0).board[act0 as usize]
                    .as_ref()
                    .is_some_and(|b| b.root_def == Some(pult));
                if active_is_pult && legal.contains(&Action::Attack { attack_idx: 1 }) {
                    let stadium = d.view(Seat::P0).stadium.map(|(s, _)| s);
                    let bench = d.bench_count(Seat::P1);
                    let eligible = bench > 0 && (stadium == Some(cage)) == with_cage;
                    assert_eq!(d.board_damage(Seat::P1), 0, "P1 board starts undamaged");
                    d.act(Action::Attack { attack_idx: 1 });
                    while d.running() && !d.in_main(Seat::P1) {
                        let l = d.legal();
                        d.act(fallback_prompt(&l));
                    }
                    if eligible && d.running() {
                        let dmg = d.board_damage(Seat::P1);
                        if with_cage {
                            assert_eq!(
                                dmg, 0,
                                "Stadium bench-counter shield must block all 6 counters (seed {seed})"
                            );
                        } else {
                            assert_eq!(
                                dmg, 60,
                                "bench-damage passive must NOT stop 6 counters (seed {seed})"
                            );
                        }
                        realized += 1;
                    }
                    break;
                }
                d.act(fallback(&legal));
                continue;
            }
            // P0 prompts: evolution-skip choose target / stage 2.
            let a = match d.prompt() {
                PromptKind::VmChooseSlot => {
                    find(&legal, |a| *a == Action::ChooseSlot { slot: act0 })
                }
                PromptKind::VmChooseCardDef => {
                    find(&legal, |a| *a == Action::ChooseCardDef { def_id: pult })
                }
                _ => None,
            }
            .unwrap_or_else(|| fallback_prompt(&legal));
            d.act(a);
        }
    }
    realized
}

/// Prompt fallback: avoid `EndTurn` preference, just finish or take the first option.
fn fallback_prompt(legal: &[Action]) -> Action {
    find(legal, |a| *a == Action::EndTurn).unwrap_or(legal[0])
}

#[test]
fn ruling_stage2_tera_attacker_bench_counters_ignore_bench_damage_shield() {
    let n = run_bench_counter_scenario(false);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

#[test]
fn ruling_stage2_tera_attacker_bench_counters_blocked_by_bench_counter_stadium() {
    let n = run_bench_counter_scenario(true);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

// ---------------------------------------------------------------------------
// 3. Damage-counter move ability: bench targets stay choosable; the Stadium only
//    stops counters from landing (the source is still debited)
// ---------------------------------------------------------------------------

fn run_counter_move_scenario(with_cage: bool) -> usize {
    let p1: &[(&str, usize)] = if with_cage {
        &[
            ("Shaymin", 36),
            ("Battle Cage", 12),
            ("Darkness Energy", 12),
        ]
    } else {
        &[("Shaymin", 40), ("Darkness Energy", 20)]
    };
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[
            ("Munkidori", 20),
            ("Dreepy", 12),
            ("Risky Ruins", 12),
            ("Darkness Energy", 16),
        ],
        p1,
    );
    let (ruins, dark, munki, cage) = (
        id("Risky Ruins"),
        id("Darkness Energy"),
        id("Munkidori"),
        id("Battle Cage"),
    );
    let opp_active = active_slot(Seat::P1) as u8;
    let mut realized = 0;

    for seed in 0u64..40 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, with_cage.then_some(cage));
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            let v = d.view(Seat::P0);
            let stadium = v.stadium.map(|(s, _)| s);
            if stadium.is_none()
                && let Some(a) = find(&legal, |a| *a == Action::PlayTrainer { def_id: ruins })
            {
                d.act(a);
                continue;
            }
            if let Some(a) = find(&legal, |a| matches!(a, Action::PlayBasicToBench { .. })) {
                d.act(a);
                continue;
            }
            let munki_slots: Vec<u8> = own_slots(Seat::P0)
                .filter(|&s| {
                    v.board[s]
                        .as_ref()
                        .is_some_and(|b| b.root_def == Some(munki))
                })
                .map(|s| s as u8)
                .collect();
            if let Some(a) = find(
                &legal,
                |a| matches!(a, Action::AttachEnergy { def_id, slot } if *def_id == dark && munki_slots.contains(slot)),
            ) {
                d.act(a);
                continue;
            }
            let own_damaged =
                own_slots(Seat::P0).any(|s| v.board[s].as_ref().is_some_and(|b| b.damage >= 10));
            let stadium_ok = (stadium == Some(cage)) == with_cage;
            let use_ab = find(
                &legal,
                |a| matches!(a, Action::UseAbility { slot } if munki_slots.contains(slot)),
            );
            if use_ab.is_some() {
                assert!(
                    own_damaged,
                    "move ability requires an own damaged creature (seed {seed})"
                );
            }
            if let Some(ab) = use_ab
                && stadium_ok
                && d.bench_count(Seat::P1) > 0
            {
                let bench_before = d.board_damage(Seat::P1)
                    - d.view(Seat::P1).board[opp_active as usize]
                        .as_ref()
                        .map_or(0, |b| b.damage);
                d.act(ab);
                // Stage 1: pick own damaged source.
                assert_eq!(d.prompt(), PromptKind::VmChooseSlot);
                let l = d.legal();
                let src = match l[0] {
                    Action::ChooseSlot { slot } => slot as usize,
                    other => panic!("unexpected source action {other:?}"),
                };
                let src_before = d.view(Seat::P0).board[src].as_ref().map_or(0, |b| b.damage);
                assert!(src_before >= 10, "source must be damaged (seed {seed})");
                d.act(l[0]);
                // Stage 2: opponent target set.
                assert_eq!(d.prompt(), PromptKind::VmChooseSlot);
                let targets: Vec<u8> = d
                    .legal()
                    .iter()
                    .filter_map(|a| {
                        if let Action::ChooseSlot { slot } = a {
                            Some(*slot)
                        } else {
                            None
                        }
                    })
                    .collect();
                let bench_targets: Vec<u8> = targets
                    .iter()
                    .copied()
                    .filter(|&s| s != opp_active)
                    .collect();
                assert!(targets.contains(&opp_active), "active target always legal");
                // Bench targets stay legal under both protections: the Stadium only
                // stops the counters from landing, it does not forbid choosing the target.
                assert!(
                    !bench_targets.is_empty(),
                    "bench target must remain choosable (cage={with_cage}, seed {seed})"
                );
                d.act(Action::ChooseSlot {
                    slot: bench_targets[0],
                });
                // Count prompt: move the maximum available.
                let mut moved = 0u16;
                if d.prompt() == PromptKind::VmChooseCount {
                    let l = d.legal();
                    let best = l
                        .iter()
                        .filter_map(|a| {
                            if let Action::ChooseCount { count } = a {
                                Some(*count)
                            } else {
                                None
                            }
                        })
                        .max()
                        .expect("count options");
                    moved = u16::from(best) * 10;
                    d.act(Action::ChooseCount { count: best });
                }
                let bench_after = d.board_damage(Seat::P1)
                    - d.view(Seat::P1).board[opp_active as usize]
                        .as_ref()
                        .map_or(0, |b| b.damage);
                let src_after = d.view(Seat::P0).board[src].as_ref().map_or(0, |b| b.damage);
                assert!(
                    moved > 0,
                    "count prompt must allow >= 1 counter (seed {seed})"
                );
                assert_eq!(
                    src_after,
                    src_before - moved,
                    "source is debited by the chosen count (cage={with_cage}, seed {seed})"
                );
                if with_cage {
                    assert_eq!(
                        bench_after, bench_before,
                        "0 counters may land on bench under the Stadium (seed {seed})"
                    );
                } else {
                    assert_eq!(
                        bench_after,
                        bench_before + moved,
                        "moved counters land on benched target"
                    );
                }
                realized += 1;
                done = true;
                continue;
            }
            d.act(fallback(&legal));
        }
    }
    realized
}

#[test]
fn ruling_counter_move_ability_may_target_shielded_bench_without_stadium() {
    let n = run_counter_move_scenario(false);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

#[test]
fn ruling_counter_move_ability_under_counter_stadium_debits_source_places_zero_on_bench() {
    let n = run_counter_move_scenario(true);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

// ---------------------------------------------------------------------------
// 4. Evolution skip fires the Stage 2 on-evolve-from-hand trigger
// ---------------------------------------------------------------------------

#[test]
fn ruling_evolution_skip_into_stage2_fires_optional_draw_trigger() {
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[
            ("Abra", 20),
            ("Alakazam", 14),
            ("Rare Candy", 14),
            ("Psychic Energy", 12),
        ],
        &[("Shaymin", 40), ("Darkness Energy", 20)],
    );
    let (candy, zam) = (id("Rare Candy"), id("Alakazam"));
    let mut accepted = 0;
    let mut declined = 0;

    for seed in 0u64..40 {
        let accept = seed.is_multiple_of(2);
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if d.in_main(Seat::P0) && legal.contains(&Action::PlayTrainer { def_id: candy }) {
                let v = d.view(Seat::P0);
                let (hand0, deck0) = (v.own_hand.len(), v.own_deck_len as usize);
                d.act(Action::PlayTrainer { def_id: candy });
                assert_eq!(d.prompt(), PromptKind::VmChooseSlot);
                let target = match d.legal()[0] {
                    Action::ChooseSlot { slot } => slot,
                    other => panic!("unexpected {other:?}"),
                };
                d.act(Action::ChooseSlot { slot: target });
                if d.prompt() == PromptKind::VmChooseCardDef {
                    d.act(Action::ChooseCardDef { def_id: zam });
                }
                assert_eq!(
                    d.prompt(),
                    PromptKind::VmConfirmTrigger,
                    "evolution skip must surface the Stage 2 optional trigger (seed {seed})"
                );
                d.act(Action::ChooseCount {
                    count: u8::from(accept),
                });
                let v = d.view(Seat::P0);
                assert_eq!(
                    v.board[target as usize].as_ref().and_then(|b| b.root_def),
                    Some(zam)
                );
                if accept {
                    let drawn = deck0.min(3);
                    assert_eq!(
                        v.own_hand.len(),
                        hand0 - 2 + drawn,
                        "accepted trigger draws 3"
                    );
                    assert_eq!(v.own_deck_len as usize, deck0 - drawn);
                    accepted += 1;
                } else {
                    assert_eq!(
                        v.own_hand.len(),
                        hand0 - 2,
                        "declined trigger draws nothing"
                    );
                    assert_eq!(v.own_deck_len as usize, deck0);
                    declined += 1;
                }
                done = true;
                continue;
            }
            let a = if d.in_main(Seat::P0) {
                fallback(&legal)
            } else {
                fallback_prompt(&legal)
            };
            d.act(a);
        }
    }
    assert!(
        accepted >= 3 && declined >= 3,
        "accepted={accepted} declined={declined}"
    );
}

// ---------------------------------------------------------------------------
// 5. Discard recovery (2026-01 erratum): choose 1..=5, may stop after any pick
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AshPolicy {
    /// Stop as soon as `Done` is legal (after exactly 1 pick).
    StopAtOne,
    /// Keep picking while a matching card is offered.
    Greedy,
}

#[test]
fn ruling_discard_recovery_allows_one_to_five_and_early_stop() {
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[
            ("Abra", 24),
            ("Ultra Ball", 20),
            ("Sacred Ash", 8),
            ("Psychic Energy", 8),
        ],
        &[("Shaymin", 40), ("Darkness Energy", 20)],
    );
    let (ball, ash, abra) = (id("Ultra Ball"), id("Sacred Ash"), id("Abra"));
    let mut early_stop_with_spare = 0;
    let mut greedy_capped_at_five = 0;
    let mut greedy_took_all_below_five = 0;

    for seed in 0u64..90 {
        // seed % 3: 0 = stop at 1 once >= 3 in discard; 1 = greedy once >= 6; 2 = greedy once >= 3.
        let (policy, target) = match seed % 3 {
            0 => (AshPolicy::StopAtOne, 3),
            1 => (AshPolicy::Greedy, 6),
            _ => (AshPolicy::Greedy, 3),
        };
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if d.in_main(Seat::P0) {
                let c = d.discard_creatures(Seat::P0);
                if c >= target && legal.contains(&Action::PlayTrainer { def_id: ash }) {
                    let deck0 = d.view(Seat::P0).own_deck_len as usize;
                    d.act(Action::PlayTrainer { def_id: ash });
                    let mut picked = 0usize;
                    while d.prompt() == PromptKind::VmChooseCardDef && d.chooser() == Seat::P0 {
                        let l = d.legal();
                        let done_legal = l.contains(&Action::Done);
                        assert_eq!(
                            done_legal,
                            picked >= 1,
                            "Done must be legal iff >= 1 picked (picked {picked}, discard {c}, seed {seed})"
                        );
                        let next = find(&l, |a| matches!(a, Action::ChooseCardDef { .. }));
                        if picked >= 5 {
                            assert!(next.is_none(), "no 6th pick may be offered (seed {seed})");
                        }
                        let stop = policy == AshPolicy::StopAtOne && picked >= 1;
                        match next {
                            Some(pick) if !stop => {
                                d.act(pick);
                                picked += 1;
                            }
                            _ => {
                                assert!(done_legal, "must be able to close (seed {seed})");
                                d.act(Action::Done);
                            }
                        }
                    }
                    let expected = match policy {
                        AshPolicy::StopAtOne => 1,
                        AshPolicy::Greedy => c.min(5),
                    };
                    assert_eq!(picked, expected, "{policy:?} discard {c} seed {seed}");
                    assert_eq!(d.discard_creatures(Seat::P0), c - expected);
                    assert_eq!(d.view(Seat::P0).own_deck_len as usize, deck0 + expected);
                    match policy {
                        AshPolicy::StopAtOne => early_stop_with_spare += 1,
                        AshPolicy::Greedy if c >= 5 => greedy_capped_at_five += 1,
                        AshPolicy::Greedy => greedy_took_all_below_five += 1,
                    }
                    done = true;
                    continue;
                }
                if c < target
                    && let Some(a) = find(&legal, |a| *a == Action::PlayTrainer { def_id: ball })
                {
                    d.act(a);
                    continue;
                }
                d.act(fallback(&legal));
                continue;
            }
            // Ultra Ball prompts: discard Abra from hand when possible; skip the deck search.
            let a = find(&legal, |a| *a == Action::ChooseCardDef { def_id: abra })
                .or_else(|| find(&legal, |a| *a == Action::Done))
                .unwrap_or_else(|| fallback_prompt(&legal));
            d.act(a);
        }
    }
    eprintln!(
        "early_stop={early_stop_with_spare} capped={greedy_capped_at_five} \
         all_below_five={greedy_took_all_below_five}"
    );
    assert!(
        early_stop_with_spare >= 2 && greedy_capped_at_five >= 2 && greedy_took_all_below_five >= 2,
        "early_stop={early_stop_with_spare} capped={greedy_capped_at_five} \
         all_below_five={greedy_took_all_below_five}"
    );
}

// ---------------------------------------------------------------------------
// 6. Tool-gated ACE SPEC lock blocks opponent ACE SPEC Items and Special Energy
// ---------------------------------------------------------------------------

#[test]
fn ruling_tool_gated_ace_spec_lock_blocks_ace_spec_item_and_energy() {
    let (genesect, balloon, enriching, stamp) = (
        id("Genesect"),
        id("Air Balloon"),
        id("Enriching Energy"),
        id("Unfair Stamp"),
    );
    let mut locked_checks = 0;
    let mut unlocked_checks = 0;

    for with_tool in [true, false] {
        let spec = scenario_spec(
            FormatConfig::STANDARD_2026_02,
            &[
                ("Genesect", 30),
                ("Air Balloon", 20),
                ("Psychic Energy", 10),
            ],
            &[
                ("Dreepy", 20),
                ("Enriching Energy", 20),
                ("Unfair Stamp", 20),
            ],
        );
        for seed in 0u64..30 {
            let mut d = Driver::new(&spec, seed, Seat::P0);
            let mut done = false;
            while d.running() && !done {
                let legal = d.legal();
                if d.chooser() == Seat::P0 {
                    let a = if d.in_main(Seat::P0) {
                        if with_tool {
                            find(&legal, |a| matches!(a, Action::AttachTool { def_id, .. } if *def_id == balloon))
                                .unwrap_or_else(|| fallback(&legal))
                        } else {
                            fallback(&legal)
                        }
                    } else {
                        fallback_prompt(&legal)
                    };
                    d.act(a);
                    continue;
                }
                if d.in_main(Seat::P1) {
                    let v = d.view(Seat::P1);
                    let tool_on_genesect = own_slots(Seat::P0).any(|s| {
                        v.board[s].as_ref().is_some_and(|b| {
                            b.root_def == Some(genesect) && b.attached_tools.contains(&balloon)
                        })
                    });
                    if v.own_hand.contains(&enriching) && tool_on_genesect == with_tool {
                        let can_attach = legal
                            .iter()
                            .any(|a| matches!(a, Action::AttachEnergy { def_id, .. } if *def_id == enriching));
                        assert!(!legal.contains(&Action::PlayTrainer { def_id: stamp }));
                        if with_tool {
                            assert!(!can_attach, "ACE SPEC energy must be locked (seed {seed})");
                            locked_checks += 1;
                        } else {
                            assert!(
                                can_attach,
                                "ACE SPEC energy attachable without lock (seed {seed})"
                            );
                            // Attach trigger: draw 4.
                            let (hand0, deck0) = (v.own_hand.len(), v.own_deck_len as usize);
                            let slot = active_slot(Seat::P1) as u8;
                            d.act(Action::AttachEnergy {
                                def_id: enriching,
                                slot,
                            });
                            let v2 = d.view(Seat::P1);
                            let drawn = deck0.min(4);
                            assert_eq!(
                                v2.own_hand.len(),
                                hand0 - 1 + drawn,
                                "attach trigger draws 4"
                            );
                            unlocked_checks += 1;
                        }
                        done = true;
                        continue;
                    }
                    d.act(fallback(&legal));
                    continue;
                }
                d.act(fallback_prompt(&legal));
            }
        }
    }
    assert!(
        locked_checks >= 5 && unlocked_checks >= 5,
        "locked={locked_checks} unlocked={unlocked_checks}"
    );
}

// ---------------------------------------------------------------------------
// 7. Bottom-deck hand disruption: opponent hand to deck bottom, redraw 3 from top
// ---------------------------------------------------------------------------

#[test]
fn ruling_bottom_deck_disruption_moves_hand_under_deck_and_redraws_three_from_top() {
    let card = id("Special Red Card");
    let p0 = [
        ("Dreepy", 20),
        ("Special Red Card", 20),
        ("Fire Energy", 20),
    ];
    let p1 = [("Shaymin", 40), ("Darkness Energy", 20)];

    // (a) Standard 6-prize start: opponent is not at <= 3 prizes, so never playable.
    let std_spec = scenario_spec(FormatConfig::STANDARD_2026_02, &p0, &p1);
    let mut gated = 0;
    for seed in 0u64..10 {
        let mut d = Driver::new(&std_spec, seed, Seat::P0);
        while d.running() && !d.in_main(Seat::P0) {
            let l = d.legal();
            d.act(fallback_prompt(&l));
        }
        if d.running() && d.view(Seat::P0).own_hand.contains(&card) {
            assert!(!d.legal().contains(&Action::PlayTrainer { def_id: card }));
            gated += 1;
        }
    }
    assert!(gated >= 3);

    // (b) 3-prize format variant so the prize gate holds from turn 1 (effect test only).
    let fmt = FormatConfig {
        prizes_per_seat: 3,
        ..FormatConfig::STANDARD_2026_02
    };
    let spec = scenario_spec(fmt, &p0, &p1);
    let mut realized = 0;
    for seed in 0u64..20 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        while d.running() && !d.in_main(Seat::P0) {
            let l = d.legal();
            d.act(fallback_prompt(&l));
        }
        if !d.running() || !d.legal().contains(&Action::PlayTrainer { def_id: card }) {
            continue;
        }
        let hand0 = d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1));
        let deck0 = d.st.debug_pile_card_defs(&spec, deck_pile(Seat::P1));
        assert!(!hand0.is_empty() && deck0.len() >= 3);
        d.act(Action::PlayTrainer { def_id: card });
        let hand1 = d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1));
        let deck1 = d.st.debug_pile_card_defs(&spec, deck_pile(Seat::P1));
        assert_eq!(hand1.len(), 3, "opponent redraws exactly 3");
        assert_eq!(deck1.len(), deck0.len() + hand0.len() - 3);
        assert_eq!(
            hand1,
            deck0[..3].to_vec(),
            "redraw comes from the untouched top of deck"
        );
        let mut bottom: Vec<CardDefId> = deck1[deck1.len() - hand0.len()..].to_vec();
        let mut old_hand = hand0.clone();
        bottom.sort();
        old_hand.sort();
        assert_eq!(bottom, old_hand, "old hand sits under the deck");
        realized += 1;
    }
    assert!(realized >= 5, "realized only {realized}");
}

// ---------------------------------------------------------------------------
// 8. Bench snipe attack damage: blocked by Tera on bench and by the bench shield
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SnipeCase {
    /// Target a benched Tera Stage 2: damage prevented.
    TeraBench,
    /// Target a benched non-Rule-Box Basic while the owner has the shield passive in play.
    ShieldedBench,
    /// Target a benched non-Rule-Box Basic with no protection: 100 damage knocks out 70 HP.
    Unprotected,
}

fn run_snipe_scenario(case: SnipeCase) -> usize {
    let p0: &[(&str, usize)] = match case {
        SnipeCase::TeraBench => &[
            ("Dreepy", 20),
            ("Dragapult ex", 14),
            ("Rare Candy", 14),
            ("Fire Energy", 12),
        ],
        SnipeCase::ShieldedBench => &[("Dreepy", 30), ("Shaymin", 20), ("Fire Energy", 10)],
        SnipeCase::Unprotected => &[("Dreepy", 50), ("Fire Energy", 10)],
    };
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        p0,
        &[("Fezandipiti ex", 30), ("Darkness Energy", 30)],
    );
    let (candy, pult, dreepy, shaymin, dark) = (
        id("Rare Candy"),
        id("Dragapult ex"),
        id("Dreepy"),
        id("Shaymin"),
        id("Darkness Energy"),
    );
    let opp_active = active_slot(Seat::P1) as u8;
    let mut realized = 0;

    for seed in 0u64..30 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P0 {
                let a = if d.in_main(Seat::P0) {
                    find(&legal, |a| *a == Action::PlayTrainer { def_id: candy })
                        .or_else(|| find(&legal, |a| matches!(a, Action::PlayBasicToBench { .. })))
                        .unwrap_or(Action::EndTurn)
                } else {
                    match d.prompt() {
                        // Evolution skip: prefer a benched Basic, then the Stage 2.
                        PromptKind::VmChooseSlot => find(&legal, |a| {
                            matches!(a, Action::ChooseSlot { slot } if *slot != active_slot(Seat::P0) as u8)
                        }),
                        PromptKind::VmChooseCardDef => find(&legal, |a| *a == Action::ChooseCardDef { def_id: pult }),
                        _ => find(&legal, |a| matches!(a, Action::SetupPlaceBench { .. })),
                    }
                    .unwrap_or_else(|| fallback_prompt(&legal))
                };
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P1) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            if let Some(a) = find(&legal, |a| {
                *a == Action::AttachEnergy {
                    def_id: dark,
                    slot: opp_active,
                }
            }) {
                d.act(a);
                continue;
            }
            let v = d.view(Seat::P0);
            let bench = |def: CardDefId| {
                own_slots(Seat::P0)
                    .filter(|&s| s != active_slot(Seat::P0))
                    .find(|&s| v.board[s].as_ref().is_some_and(|b| b.root_def == Some(def)))
            };
            let shield_in_play = own_slots(Seat::P0).any(|s| {
                v.board[s]
                    .as_ref()
                    .is_some_and(|b| b.root_def == Some(shaymin))
            });
            let target = match case {
                SnipeCase::TeraBench => bench(pult),
                SnipeCase::ShieldedBench if shield_in_play => bench(dreepy),
                SnipeCase::ShieldedBench => None,
                SnipeCase::Unprotected => bench(dreepy),
            };
            if let Some(t) = target
                && legal.contains(&Action::Attack { attack_idx: 0 })
            {
                let dmg0 = v.board[t].as_ref().map_or(0, |b| b.damage);
                let discard0 = d.discard_creatures(Seat::P0);
                d.act(Action::Attack { attack_idx: 0 });
                assert_eq!(d.prompt(), PromptKind::VmChooseSlot, "snipe target prompt");
                assert!(d.legal().contains(&Action::ChooseSlot { slot: t as u8 }));
                d.act(Action::ChooseSlot { slot: t as u8 });
                let v2 = d.view(Seat::P0);
                match case {
                    SnipeCase::TeraBench | SnipeCase::ShieldedBench => {
                        let after = v2.board[t].as_ref().expect("protected target survives");
                        assert_eq!(
                            after.damage, dmg0,
                            "{case:?}: bench attack damage must be prevented (seed {seed})"
                        );
                    }
                    SnipeCase::Unprotected => {
                        assert!(
                            d.discard_creatures(Seat::P0) > discard0,
                            "unprotected 70 HP bench target must be knocked out by 100 (seed {seed})"
                        );
                    }
                }
                realized += 1;
                done = true;
                continue;
            }
            d.act(Action::EndTurn);
        }
    }
    realized
}

#[test]
fn ruling_bench_snipe_prevented_on_tera_bench_target() {
    let n = run_snipe_scenario(SnipeCase::TeraBench);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

#[test]
fn ruling_bench_snipe_prevented_by_bench_shield_passive() {
    let n = run_snipe_scenario(SnipeCase::ShieldedBench);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

#[test]
fn ruling_bench_snipe_control_unprotected_target_is_knocked_out() {
    let n = run_snipe_scenario(SnipeCase::Unprotected);
    eprintln!("realized={n}");
    assert!(n >= 3, "scenario realized only {n} times");
}

// ---------------------------------------------------------------------------
// 9. Hand disruption: illegal into an empty hand; reveal pause; compulsory discard
// ---------------------------------------------------------------------------

/// Opponent policy that empties its hand every turn: plays every search Item
/// (declining the search), places every Basic, then ends the turn.
fn hand_emptier(legal: &[Action], item: CardDefId) -> Action {
    find(legal, |a| *a == Action::PlayTrainer { def_id: item })
        .or_else(|| {
            find(legal, |a| {
                matches!(
                    a,
                    Action::SetupPlaceBench { .. } | Action::PlayBasicToBench { .. }
                )
            })
        })
        .or_else(|| find(legal, |a| *a == Action::Done))
        .unwrap_or_else(|| fallback(legal))
}

fn sorted(mut v: Vec<CardDefId>) -> Vec<CardDefId> {
    v.sort_unstable();
    v
}

#[test]
fn ruling_hand_disruption_trainers_illegal_against_empty_opponent_hand() {
    let (eri, red, pad) = (id("Eri"), id("Special Red Card"), id("Poké Pad"));
    // 3-prize variant so the bottom-deck card's prize gate already holds.
    let fmt = FormatConfig {
        prizes_per_seat: 3,
        ..FormatConfig::STANDARD_2026_02
    };
    let spec = scenario_spec(
        fmt,
        &[
            ("Dreepy", 20),
            ("Eri", 10),
            ("Special Red Card", 10),
            ("Fire Energy", 20),
        ],
        // 6 Basics fit Active + 5 Bench; every other card is a playable Item.
        &[("Shaymin", 6), ("Poké Pad", 54)],
    );
    let mut eri_gated = 0;
    let mut red_gated = 0;

    for seed in 0u64..30 {
        let mut d = Driver::new(&spec, seed, Seat::P1);
        while d.running() {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                d.act(hand_emptier(&legal, pad));
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            let v = d.view(Seat::P0);
            if v.opp_hand_len == 0 {
                assert_eq!(v.opp_prizes_len, 3, "prize gate holds (seed {seed})");
                if v.own_hand.contains(&eri) {
                    assert!(
                        !legal.contains(&Action::PlayTrainer { def_id: eri }),
                        "hand-reveal Supporter must be illegal into an empty hand (seed {seed})"
                    );
                    eri_gated += 1;
                }
                if v.own_hand.contains(&red) {
                    assert!(
                        !legal.contains(&Action::PlayTrainer { def_id: red }),
                        "bottom-deck Item must be illegal into an empty hand at <= 3 prizes (seed {seed})"
                    );
                    red_gated += 1;
                }
            }
            break;
        }
    }
    eprintln!("eri_gated={eri_gated} red_gated={red_gated}");
    assert!(
        eri_gated >= 5 && red_gated >= 5,
        "eri_gated={eri_gated} red_gated={red_gated}"
    );
}

#[test]
fn ruling_hand_reveal_with_zero_items_pauses_at_observable_done_prompt() {
    let eri = id("Eri");
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[("Dreepy", 20), ("Eri", 20), ("Fire Energy", 20)],
        &[("Shaymin", 40), ("Darkness Energy", 20)],
    );
    let mut realized = 0;

    for seed in 0u64..20 {
        let mut d = Driver::new(&spec, seed, Seat::P1);
        while d.running() {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            if !legal.contains(&Action::PlayTrainer { def_id: eri }) {
                break;
            }
            let opp_hand = sorted(d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1)));
            assert!(!opp_hand.is_empty());
            assert!(d.view(Seat::P0).opp_revealed_hand.is_empty());
            let opp_discard0 = d.view(Seat::P0).opp_discard.len();
            d.act(Action::PlayTrainer { def_id: eri });

            // Observable pause: the revealed hand is public to the caster at a Done-only prompt.
            assert_eq!(
                d.chooser(),
                Seat::P0,
                "caster holds the reveal prompt (seed {seed})"
            );
            assert_eq!(d.prompt(), PromptKind::VmChooseCardDef, "seed {seed}");
            assert_eq!(
                d.legal(),
                vec![Action::Done],
                "0 Items: only Done (seed {seed})"
            );
            let v = d.view(Seat::P0);
            assert_eq!(
                v.opp_revealed_hand, opp_hand,
                "revealed hand must be observable before closing (seed {seed})"
            );
            // Revealed cards are public, so permuting hidden zones must not change the view.
            let perm =
                d.st.clone_with_permuted_hidden(&spec, Seat::P0, seed ^ 0xE41);
            assert_eq!(
                perm.player_view(&spec, Seat::P0),
                v,
                "leak at reveal (seed {seed})"
            );

            d.act(Action::Done);
            let v = d.view(Seat::P0);
            assert!(
                v.opp_revealed_hand.is_empty(),
                "reveal ends on Done (seed {seed})"
            );
            assert_eq!(
                v.opp_discard.len(),
                opp_discard0,
                "nothing discarded (seed {seed})"
            );
            assert_eq!(
                sorted(d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1))),
                opp_hand
            );
            realized += 1;
            break;
        }
    }
    assert!(realized >= 5, "realized only {realized}");
}

#[test]
fn ruling_hand_reveal_with_items_forbids_done_before_first_discard() {
    let (eri, pad) = (id("Eri"), id("Poké Pad"));
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[("Dreepy", 20), ("Eri", 20), ("Fire Energy", 20)],
        &[("Shaymin", 30), ("Poké Pad", 30)],
    );
    let count = |v: &[CardDefId], def: CardDefId| v.iter().filter(|&&c| c == def).count();
    let mut realized = 0;
    let mut took_two = 0;

    for seed in 0u64..20 {
        let mut d = Driver::new(&spec, seed, Seat::P1);
        while d.running() {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                // Never plays its Items, so they stay in hand.
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            let opp_hand = d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1));
            let items = count(&opp_hand, pad);
            if !legal.contains(&Action::PlayTrainer { def_id: eri }) || items == 0 {
                break;
            }
            let discard0 = count(&d.view(Seat::P0).opp_discard, pad);
            d.act(Action::PlayTrainer { def_id: eri });
            assert_eq!(d.chooser(), Seat::P0);
            assert_eq!(d.prompt(), PromptKind::VmChooseCardDef);
            let l = d.legal();
            assert!(
                !l.contains(&Action::Done),
                "Done must be illegal before discarding 1 of {items} Items (seed {seed})"
            );
            assert!(l.contains(&Action::ChooseCardDef { def_id: pad }));
            assert_eq!(
                sorted(d.view(Seat::P0).opp_revealed_hand),
                sorted(opp_hand.clone()),
                "hand revealed during the choice (seed {seed})"
            );
            let mut picked = 0usize;
            while d.prompt() == PromptKind::VmChooseCardDef && d.chooser() == Seat::P0 {
                let l = d.legal();
                assert_eq!(l.contains(&Action::Done), picked >= 1, "seed {seed}");
                assert!(picked < 2, "at most 2 Items may be discarded (seed {seed})");
                if l.contains(&Action::ChooseCardDef { def_id: pad }) {
                    d.act(Action::ChooseCardDef { def_id: pad });
                    picked += 1;
                } else {
                    d.act(Action::Done);
                }
            }
            let expected = items.min(2);
            assert_eq!(picked, expected, "seed {seed}");
            let v = d.view(Seat::P0);
            assert!(v.opp_revealed_hand.is_empty(), "reveal ends (seed {seed})");
            assert_eq!(count(&v.opp_discard, pad), discard0 + expected);
            assert_eq!(
                count(&d.st.debug_pile_card_defs(&spec, hand_pile(Seat::P1)), pad),
                items - expected
            );
            if expected == 2 {
                took_two += 1;
            }
            realized += 1;
            break;
        }
    }
    assert!(
        realized >= 5 && took_two >= 2,
        "realized={realized} took_two={took_two}"
    );
}

// ---------------------------------------------------------------------------
// 10. Abilities with no possible effect are not usable
// ---------------------------------------------------------------------------

#[test]
fn ruling_counter_move_ability_illegal_without_own_damaged_creature() {
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[("Munkidori", 30), ("Darkness Energy", 30)],
        &[("Shaymin", 40), ("Darkness Energy", 20)],
    );
    let (munki, dark) = (id("Munkidori"), id("Darkness Energy"));
    let mut checks = 0;

    for seed in 0u64..20 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut p0_turns = 0;
        while d.running() && p0_turns < 4 {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            if let Some(a) = find(&legal, |a| matches!(a, Action::PlayBasicToBench { .. })) {
                d.act(a);
                continue;
            }
            let v = d.view(Seat::P0);
            let charged = |s: usize| {
                v.board[s]
                    .as_ref()
                    .is_some_and(|b| b.root_def == Some(munki) && b.attached_energy.contains(&dark))
            };
            if let Some(a) = find(
                &legal,
                |a| matches!(a, Action::AttachEnergy { def_id, slot } if *def_id == dark && !charged(*slot as usize)),
            ) {
                d.act(a);
                continue;
            }
            assert_eq!(
                d.board_damage(Seat::P0),
                0,
                "nothing damages P0 (seed {seed})"
            );
            for s in own_slots(Seat::P0).filter(|&s| charged(s)) {
                assert!(
                    !legal.contains(&Action::UseAbility { slot: s as u8 }),
                    "Darkness-charged move ability must be illegal with 0 own damaged (seed {seed})"
                );
                checks += 1;
            }
            p0_turns += 1;
            d.act(Action::EndTurn);
        }
    }
    assert!(checks >= 20, "checks={checks}");
}

#[test]
fn ruling_top_deck_peek_ability_illegal_on_empty_deck() {
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[("Dreepy", 8), ("Drakloak", 8), ("Enriching Energy", 44)],
        &[("Shaymin", 40), ("Darkness Energy", 20)],
    );
    let (drak, enriching) = (id("Drakloak"), id("Enriching Energy"));
    let mut gated = 0;
    let mut control = 0;

    for seed in 0u64..20 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            // Drain the deck: evolve, bench, then attach the draw-4 energy every turn.
            if let Some(a) = find(&legal, |a| matches!(a, Action::Evolve { .. }))
                .or_else(|| find(&legal, |a| matches!(a, Action::PlayBasicToBench { .. })))
                .or_else(|| {
                    find(
                        &legal,
                        |a| matches!(a, Action::AttachEnergy { def_id, .. } if *def_id == enriching),
                    )
                })
            {
                d.act(a);
                continue;
            }
            let v = d.view(Seat::P0);
            let drak_slots: Vec<u8> = own_slots(Seat::P0)
                .filter(|&s| {
                    v.board[s]
                        .as_ref()
                        .is_some_and(|b| b.root_def == Some(drak))
                })
                .map(|s| s as u8)
                .collect();
            if !drak_slots.is_empty() {
                let usable = drak_slots
                    .iter()
                    .any(|&slot| legal.contains(&Action::UseAbility { slot }));
                if v.own_deck_len == 0 {
                    assert!(
                        !usable,
                        "peek ability must be illegal on an empty deck (seed {seed})"
                    );
                    gated += 1;
                    done = true;
                    continue;
                }
                assert!(
                    usable,
                    "peek ability legal while deck non-empty (seed {seed})"
                );
                control += 1;
            }
            d.act(Action::EndTurn);
        }
    }
    assert!(
        gated >= 5 && control >= 5,
        "gated={gated} control={control}"
    );
}

// ---------------------------------------------------------------------------
// 11. Self-bounce attack that KOs: attacker promotes before the defender
// ---------------------------------------------------------------------------

#[test]
fn ruling_self_bounce_lethal_attack_attacker_promotes_before_defender() {
    let spec = scenario_spec(
        FormatConfig::STANDARD_2026_02,
        &[("Meowth ex", 30), ("Psychic Energy", 30)],
        &[("Abra", 40), ("Darkness Energy", 20)],
    );
    let (meowth, psychic, abra) = (id("Meowth ex"), id("Psychic Energy"), id("Abra"));
    let act0 = active_slot(Seat::P0);
    let act1 = active_slot(Seat::P1);
    let mut realized = 0;

    for seed in 0u64..30 {
        let mut d = Driver::new(&spec, seed, Seat::P0);
        let mut done = false;
        while d.running() && !done {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                let a = passive_bencher(&d, &legal, None);
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(fallback_prompt(&legal));
                continue;
            }
            if let Some(a) =
                find(&legal, |a| matches!(a, Action::PlayBasicToBench { .. })).or_else(|| {
                    find(&legal, |a| {
                        *a == Action::AttachEnergy {
                            def_id: psychic,
                            slot: act0 as u8,
                        }
                    })
                })
            {
                d.act(a);
                continue;
            }
            let v = d.view(Seat::P0);
            let meowth_active = v.board[act0]
                .as_ref()
                .is_some_and(|b| b.root_def == Some(meowth));
            // 60 damage is lethal on an undamaged 50 HP defender.
            let lethal = v.board[act1]
                .as_ref()
                .is_some_and(|b| b.root_def == Some(abra) && b.damage == 0);
            if meowth_active
                && lethal
                && legal.contains(&Action::Attack { attack_idx: 0 })
                && d.bench_count(Seat::P0) > 0
                && d.bench_count(Seat::P1) > 0
            {
                let hand_meowth0 = v.own_hand.iter().filter(|&&c| c == meowth).count();
                let opp_discard0 = v.opp_discard.len();
                let prizes0 = v.own_prizes_len;
                d.act(Action::Attack { attack_idx: 0 });
                let mut promoters = Vec::new();
                while d.running() && !d.in_main(Seat::P1) {
                    if d.prompt() == PromptKind::PromoteBenched {
                        promoters.push(d.chooser());
                    }
                    let l = d.legal();
                    d.act(fallback_prompt(&l));
                }
                assert!(d.running(), "game continues (seed {seed})");
                assert_eq!(
                    promoters,
                    vec![Seat::P0, Seat::P1],
                    "attacking player must choose its new Active before the KO'd defender (seed {seed})"
                );
                let v = d.view(Seat::P0);
                // The KO also hands the attacker 1 Prize card, which may itself be a copy.
                let taken = usize::from(prizes0 - v.own_prizes_len);
                assert_eq!(taken, 1, "1 Prize for a non-Rule-Box KO (seed {seed})");
                let hand_meowth1 = v.own_hand.iter().filter(|&&c| c == meowth).count();
                assert!(
                    (hand_meowth0 + 1..=hand_meowth0 + 1 + taken).contains(&hand_meowth1),
                    "attacker returned to hand (seed {seed}): {hand_meowth0} -> {hand_meowth1}"
                );
                assert!(
                    v.opp_discard.len() > opp_discard0,
                    "defender KO'd (seed {seed})"
                );
                assert!(v.board[act0].is_some() && v.board[act1].is_some());
                realized += 1;
                done = true;
                continue;
            }
            d.act(fallback(&legal));
        }
    }
    assert!(realized >= 5, "realized only {realized}");
}
