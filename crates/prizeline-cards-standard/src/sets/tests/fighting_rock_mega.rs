//! Card behavior tests for the `fighting_rock_mega` card family (printings span several sets).

use crate::sets::author_card;
use crate::sets::meg::LUNAR_GROUP_BIT;
use crate::sets::shared::{cost_f, registry_species};
use crate::traits::TRAIT_MEGA;
use crate::worlds_2026::{CompiledCardPool, card_def_id, render_card_text};
use crate::{PrintingAlias, PrintingId, StandardCardEntry, alias, resolve_printing};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    Action, BoardSlotView, COND_CONFUSED, CardDefId, FormatConfig, Instr, MatchSpec, MatchState,
    Phase, PlayerView, ProgramId, RngDomain, Seat, Stage, StepOutcome, Supertype, active_slot,
    keyed_bounded,
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, PassiveEffect, PickDest, PickZone, RelSeat,
    TriggerKind,
};
use prizeline_dsl::EnergyKind;
use prizeline_dsl::{render_program_text, verify_program};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("MEG", "76"),
    ("MEG", "77"),
    ("MEG", "74"),
    ("PBL", "46"),
    ("PFL", "27"),
    ("MEG", "116"),
    ("MEG", "124"),
    ("SSP", "177"),
    ("DRI", "176"),
    ("MEE", "14"),
    ("MEE", "16"),
    ("JTG", "159"),
    ("POR", "86"),
    ("TEF", "161"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "112", "MEG", "76"),
    alias("MEP", "10", "MEG", "76"),
    alias("MEG", "160", "MEG", "77"),
    alias("MEG", "179", "MEG", "77"),
    alias("MEG", "188", "MEG", "77"),
    alias("ASC", "113", "MEG", "77"),
    alias("MEP", "12", "MEG", "77"),
    alias("ASC", "105", "MEG", "74"),
    alias("MEP", "4", "MEG", "74"),
    alias("PFL", "98", "PFL", "27"),
    alias("MEG", "168", "MEG", "116"),
    alias("ASC", "187", "MEG", "116"),
    alias("MEG", "174", "MEG", "124"),
    alias("ASC", "199", "MEG", "124"),
    alias("SSP", "250", "SSP", "177"),
    alias("DRI", "226", "DRI", "176"),
    alias("ASC", "207", "DRI", "176"),
    alias("JTG", "190", "JTG", "159"),
    alias("DLR", "133", "POR", "86"),
    alias("MEE", "6", "MEE", "14"),
    alias("SVE", "6", "MEE", "14"),
    alias("SVE", "14", "MEE", "14"),
    alias("SVE", "22", "MEE", "14"),
    alias("MEE", "8", "MEE", "16"),
    alias("SVE", "8", "MEE", "16"),
    alias("SVE", "16", "MEE", "16"),
    alias("SVE", "24", "MEE", "16"),
];

fn pool() -> CompiledCardPool {
    crate::compile_standard_card_pool().expect("standard pool compiles")
}

/// Dense id of `name`, preferring this suite's own printing when the name has several.
fn id(name: &str) -> CardDefId {
    match entries().iter().find(|e| e.canonical_name == name) {
        Some(e) => CardDefId(
            resolve_printing(&PrintingId::new(e.canonical_set, e.canonical_number))
                .expect("suite printing is registered") as u16,
        ),
        None => card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}")),
    }
}

fn deck(parts: &[(&str, usize)]) -> Vec<CardDefId> {
    let mut out = Vec::new();
    for &(name, n) in parts {
        out.extend(std::iter::repeat_n(id(name), n));
    }
    assert_eq!(out.len(), 60, "scenario decks must be exactly 60 cards");
    out
}

fn spec_for(p0: &[(&str, usize)], p1: &[(&str, usize)]) -> MatchSpec {
    let pool = pool();
    MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &deck(p0),
        &deck(p1),
    )
    .expect("scenario spec admitted")
}

#[test]
fn every_shard_card_compiles_verifies_renders_and_cites_its_printing() {
    let pool = pool();
    let names: Vec<&str> = crate::all_standard_cards()
        .iter()
        .filter(|c| c.energy_kind != Some(EnergyKind::Basic))
        .map(|c| c.canonical_name)
        .collect();
    for entry in entries() {
        let name = entry.canonical_name;
        assert!(
            author_card(entry).is_some_and(|d| d.is_ok()),
            "{name}: authored"
        );
        let printing = format!("{}/{}", entry.canonical_set, entry.canonical_number);
        assert!(
            entry.provenance.ruling.source.contains(&printing),
            "{name}: ruling cites {printing}"
        );
        assert!(!entry.provenance.ruling.note.is_empty(), "{name}: note");

        let idx = id(name).0 as usize;
        let def = &pool.card_defs[idx];
        assert_eq!(def.id, CardDefId(idx as u16));
        let mut pids: Vec<ProgramId> = def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .collect();
        pids.extend(def.ability.and_then(|a| a.program));
        pids.extend(def.trainer_program);
        pids.extend(def.trigger.map(|t| t.program));
        for pid in pids {
            let prog = &pool.programs[pid.0 as usize];
            verify_program(prog).unwrap_or_else(|e| panic!("{name}: {e:?}"));
            assert!(!render_program_text(prog).trim().is_empty(), "{name}");
        }
        for atk in def.attacks.iter().flatten() {
            assert!(atk.program.is_some(), "{name}: attack is program-backed");
        }

        let text = &pool.card_text[idx];
        assert_eq!(text, &render_card_text(entry, def, &pool.programs));
        assert!(!text.trim().is_empty(), "{name}: empty text");
        for other in &names {
            assert!(
                !text.contains(other),
                "{name}: rendered text leaks card name '{other}'"
            );
        }
    }
    for a in PRINTING_ALIASES {
        let target = crate::lookup_card(&crate::PrintingId::new(a.set, a.number))
            .unwrap_or_else(|| panic!("alias {} {} unresolved", a.set, a.number));
        assert_eq!(
            (target.canonical_set, target.canonical_number),
            (a.canonical_set, a.canonical_number)
        );
    }
}

type Golden = (
    &'static str,
    u16,
    Element,
    Stage,
    Option<&'static str>,
    Option<Element>,
    u8,
    u8,
    bool,
    u32,
);

/// (name, hp, element, stage, evolves_from, weakness, retreat, prizes, rule_box, traits).
#[test]
fn creature_stats_match_printed_golden_table() {
    use Element::*;
    let golden: &[Golden] = &[
        (
            "Riolu",
            80,
            Fighting,
            Stage::Basic,
            None,
            Some(Psychic),
            2,
            1,
            false,
            0,
        ),
        (
            "Mega Lucario ex",
            340,
            Fighting,
            Stage::Stage1,
            Some("Riolu"),
            Some(Psychic),
            2,
            3,
            true,
            TRAIT_MEGA,
        ),
        (
            "Lunatone",
            110,
            Fighting,
            Stage::Basic,
            None,
            Some(Grass),
            1,
            1,
            false,
            0,
        ),
        (
            "Drilbur",
            70,
            Fighting,
            Stage::Basic,
            None,
            Some(Grass),
            2,
            1,
            false,
            0,
        ),
        (
            "Piplup",
            70,
            Water,
            Stage::Basic,
            None,
            Some(Lightning),
            1,
            1,
            false,
            0,
        ),
    ];
    let pool = pool();
    let def = |n: &str| &pool.card_defs[id(n).0 as usize];
    for &(name, hp, elem, stage, evo, weak, retreat, prizes, rule_box, traits) in golden {
        let d = def(name);
        assert_eq!(d.supertype, Supertype::Creature, "{name}");
        assert_eq!(d.hp, hp, "{name} hp");
        assert_eq!(d.element, elem, "{name} element");
        assert_eq!(d.stage, Some(stage), "{name} stage");
        assert_eq!(
            d.evolves_from_species,
            evo.map(|e| def(e).species_id),
            "{name} evolves_from"
        );
        assert_eq!(d.weakness, weak, "{name} weakness");
        assert_eq!(d.resistance, None, "{name} resistance");
        assert_eq!(d.retreat_cost, retreat, "{name} retreat");
        assert_eq!(d.prize_value, prizes, "{name} prizes");
        assert_eq!(d.has_rule_box, rule_box, "{name} rule box");
        assert_eq!(d.trait_mask, traits, "{name} traits");
        assert!(!d.is_tera && !d.is_ace_spec, "{name}");
    }
    // Energy provisions.
    for (name, elem) in [
        ("Fighting Energy", Fighting),
        ("Metal Energy", Metal),
        ("Spiky Energy", Colorless),
        ("Growing Grass Energy", Grass),
        ("Mist Energy", Colorless),
    ] {
        assert_eq!(
            (def(name).energy_provides, def(name).energy_amount),
            (elem, 1)
        );
    }
}

#[test]
fn effect_shapes_match_authored_spec() {
    let pool = pool();
    let def = |n: &str| pool.card_defs[id(n).0 as usize];
    let prog = |pid: Option<ProgramId>| &pool.programs[pid.unwrap().0 as usize];
    let lock = Instr::ApplyHostLock {
        kind: HostLockKind::CantUseAttackSlot,
        turns_ahead: 3,
    };

    let lucario = def("Mega Lucario ex");
    assert_eq!(lucario.attacks[0].unwrap().cost, cost_f(1));
    assert_eq!(lucario.attacks[1].unwrap().cost, cost_f(2));
    assert_eq!(
        prog(lucario.attacks[1].unwrap().program).instrs,
        vec![Instr::DealActiveDamage { base: 270 }, lock, Instr::Halt]
    );
    assert!(
        prog(lucario.attacks[0].unwrap().program)
            .instrs
            .contains(&Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Discard,
                filter: CardFilter::BasicEnergyOfElement(Element::Fighting),
                min: 0,
                max: 3,
                distinct_elements: false,
                dest: PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                reveal_public: true,
            })
    );
    assert_eq!(
        prog(def("Riolu").attacks[0].unwrap().program).instrs,
        vec![Instr::DealActiveDamage { base: 30 }, lock, Instr::Halt]
    );

    // The partner-species gate tracks the registry: with no partner registered
    // it points at species 0, which no compiled definition carries.
    let luna = def("Lunatone").ability.unwrap();
    assert_eq!(luna.named_group_bit, Some(LUNAR_GROUP_BIT));
    let partner = registry_species("Solrock");
    assert_eq!(
        prog(luna.program).preconditions[0],
        Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: BoardFilter::HasSpecies(partner),
        }
    );
    let expected = pool
        .card_defs
        .iter()
        .zip(crate::all_standard_cards())
        .find(|(_, e)| e.canonical_name == "Solrock")
        .map_or(0, |(d, _)| d.species_id);
    assert_eq!(partner, expected);
    assert!(pool.card_defs.iter().all(|d| d.species_id != 0));

    assert_eq!(
        prog(def("Premium Power Pro").trainer_program).instrs,
        vec![
            Instr::AddTurnDamageBoost {
                attacker_filter: BoardFilter::HasElement(Element::Fighting),
                defender_filter: BoardFilter::ActiveOnly,
                amount: 30,
            },
            Instr::Halt
        ]
    );
    assert_eq!(
        prog(def("Fighting Gong").trainer_program).preconditions,
        vec![Condition::DeckNonEmpty(RelSeat::Actor)]
    );
    let spiky = def("Spiky Energy").trigger.unwrap();
    assert_eq!(
        (spiky.kind, spiky.optional),
        (TriggerKind::OnActiveDamagedByOppAttack, false)
    );
    assert_eq!(
        def("Gravity Mountain").passive,
        PassiveEffect::Stage2HpModifierStadium { delta: -30 }
    );
    assert_eq!(
        def("Mist Energy").passive,
        PassiveEffect::PreventOppAttackEffects
    );
    assert_eq!(
        def("Growing Grass Energy").passive,
        PassiveEffect::MaxHpBonusIfElement {
            element: Element::Grass,
            amount: 20
        }
    );
}

// -----------------------------------------------------------------------
// Engine-driven scenarios (public action API only)
// -----------------------------------------------------------------------

struct Driver<'a> {
    spec: &'a MatchSpec,
    st: MatchState,
    out: StepOutcome,
    steps: usize,
}

impl<'a> Driver<'a> {
    fn new(spec: &'a MatchSpec, seed: u64) -> Self {
        let mut st = MatchState::new_initial(spec, seed, 0, Seat::P0);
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
        }
    }

    fn running(&self) -> bool {
        !matches!(self.out, StepOutcome::Terminal { .. }) && self.steps < 6_000
    }

    fn legal(&self) -> Vec<Action> {
        self.st.legal_actions(self.spec).as_slice().to_vec()
    }

    fn view(&self, seat: Seat) -> PlayerView {
        self.st.player_view(self.spec, seat)
    }

    fn chooser(&self) -> Seat {
        self.st.chooser()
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
        self.st.verify_invariants().expect("invariants");
        self.settle();
    }

    fn active(&self, seat: Seat) -> Option<BoardSlotView> {
        self.view(seat).board[active_slot(seat)].clone()
    }

    fn hand_has(&self, seat: Seat, def: CardDefId) -> bool {
        self.view(seat).own_hand.contains(&def)
    }

    /// Resolve prompts and the opponent's turn until `seat` reaches its next
    /// main phase (or the game ends). The opponent only ends its turn.
    fn pass_to_main(&mut self, seat: Seat) {
        while self.running() && !self.in_main(seat) {
            let legal = self.legal();
            self.act(prompt_or_end(&legal));
        }
    }

    /// Resolve only prompts until any main phase (or the game ends).
    fn resolve_prompts(&mut self) {
        while self.running() && self.st.phase() != Phase::Main {
            let legal = self.legal();
            self.act(prompt_or_end(&legal));
        }
    }
}

fn prompt_or_end(legal: &[Action]) -> Action {
    legal
        .iter()
        .copied()
        .find(|a| *a == Action::EndTurn)
        .unwrap_or(legal[0])
}

fn attach_to_active(d: &Driver<'_>, seat: Seat, energy: CardDefId) -> Option<Action> {
    let a = Action::AttachEnergy {
        def_id: energy,
        slot: active_slot(seat) as u8,
    };
    d.legal().contains(&a).then_some(a)
}

/// Opponent that keeps `special` attached to its Active and never attacks.
fn defender_turn(d: &mut Driver<'_>, special: Option<CardDefId>) {
    let seat = Seat::P1;
    if let Some(sp) = special
        && !d
            .active(seat)
            .is_some_and(|b| b.attached_energy.contains(&sp))
        && let Some(a) = attach_to_active(d, seat, sp)
    {
        d.act(a);
        return;
    }
    let legal = d.legal();
    d.act(prompt_or_end(&legal));
}

#[test]
fn premium_power_pro_boosts_fighting_attack_and_attack_slot_lock_holds_next_turn() {
    let spec = spec_for(
        &[
            ("Riolu", 20),
            ("Premium Power Pro", 16),
            ("Fighting Energy", 24),
        ],
        &[("Piplup", 40), ("Metal Energy", 20)],
    );
    let (pro, fighting) = (id("Premium Power Pro"), id("Fighting Energy"));
    let (mut boosted, mut plain, mut locks) = (0, 0, 0);
    for seed in 0u64..24 {
        let boost = seed % 2 == 0;
        let mut d = Driver::new(&spec, seed);
        let mut boost_turn = None;
        let mut locked_inc = None;
        while d.running() {
            if d.chooser() == Seat::P1 && d.st.phase() == Phase::Main {
                defender_turn(&mut d, None);
                continue;
            }
            if !d.in_main(Seat::P0) {
                let legal = d.legal();
                d.act(prompt_or_end(&legal));
                continue;
            }
            let legal = d.legal();
            let me = d.active(Seat::P0).expect("active");
            if let Some(inc) = locked_inc.take()
                && me.incarnation == Some(inc)
                && !me.attached_energy.is_empty()
            {
                assert!(
                    !legal.contains(&Action::Attack { attack_idx: 0 }),
                    "seed {seed}: attack reused during the locked turn"
                );
                locks += 1;
            }
            if me.attached_energy.is_empty()
                && let Some(a) = attach_to_active(&d, Seat::P0, fighting)
            {
                d.act(a);
                continue;
            }
            let can_attack = legal.contains(&Action::Attack { attack_idx: 0 });
            if can_attack && boost && boost_turn != Some(d.st.turn()) && d.hand_has(Seat::P0, pro) {
                d.act(Action::PlayTrainer { def_id: pro });
                boost_turn = Some(d.st.turn());
                continue;
            }
            if can_attack {
                let target = d.active(Seat::P1).expect("defender");
                let is_boosted = boost_turn == Some(d.st.turn());
                d.act(Action::Attack { attack_idx: 0 });
                d.resolve_prompts();
                let after = d.active(Seat::P1);
                if let Some(after) = after.filter(|a| a.incarnation == target.incarnation) {
                    let dealt = after.damage - target.damage;
                    if is_boosted {
                        assert_eq!(dealt, 60, "seed {seed}: 30 + 30 boost");
                        boosted += 1;
                    } else {
                        assert_eq!(dealt, 30, "seed {seed}: unboosted");
                        plain += 1;
                    }
                }
                locked_inc = me.incarnation;
                continue;
            }
            d.act(Action::EndTurn);
        }
    }
    eprintln!("boosted={boosted} plain={plain} locks={locks}");
    assert!(boosted >= 5 && plain >= 5 && locks >= 5);
}

/// Attack a non-attacking P1 Active that keeps `special` attached on even
/// seeds only (odd seeds are the control arm), then call
/// `check(had_special, attacker_before, defender_before, defender_after, attacker_after)`.
fn riolu_into_defender(
    p1: &[(&str, usize)],
    special: &str,
    attacker: &[(&str, usize)],
    attacker_energy: &str,
    attack_idx: u8,
    mut check: impl FnMut(bool, &BoardSlotView, &BoardSlotView, Option<BoardSlotView>, BoardSlotView),
) -> (usize, usize) {
    let spec = spec_for(attacker, p1);
    let sp = id(special);
    let energy = id(attacker_energy);
    let (mut with, mut without) = (0, 0);
    for seed in 0u64..30 {
        let mut d = Driver::new(&spec, seed);
        while d.running() {
            if d.chooser() == Seat::P1 && d.st.phase() == Phase::Main {
                defender_turn(&mut d, (seed % 2 == 0).then_some(sp));
                continue;
            }
            if !d.in_main(Seat::P0) {
                let legal = d.legal();
                d.act(prompt_or_end(&legal));
                continue;
            }
            let legal = d.legal();
            if legal.contains(&Action::Attack { attack_idx }) {
                let me = d.active(Seat::P0).expect("attacker");
                let target = d.active(Seat::P1).expect("defender");
                let had = target.attached_energy.contains(&sp);
                d.act(Action::Attack { attack_idx });
                d.resolve_prompts();
                let Some(me_after) = d.active(Seat::P0) else {
                    break;
                };
                if me_after.incarnation != me.incarnation || !d.running() {
                    break;
                }
                check(had, &me, &target, d.active(Seat::P1), me_after);
                if had {
                    with += 1;
                } else {
                    without += 1;
                }
                d.pass_to_main(Seat::P0);
                continue;
            }
            if let Some(a) = attach_to_active(&d, Seat::P0, energy) {
                d.act(a);
                continue;
            }
            d.act(Action::EndTurn);
        }
    }
    (with, without)
}

#[test]
fn spiky_energy_counters_the_attacker_even_through_a_knockout() {
    let (with, without) = riolu_into_defender(
        &[("Piplup", 30), ("Spiky Energy", 30)],
        "Spiky Energy",
        &[("Riolu", 20), ("Fighting Energy", 40)],
        "Fighting Energy",
        0,
        |had, me, _target, _def_after, me_after| {
            let expected = if had { 20 } else { 0 };
            assert_eq!(me_after.damage - me.damage, expected, "spiky recoil");
        },
    );
    eprintln!("spiky with={with} without={without}");
    assert!(with >= 5 && without >= 3);
}

#[test]
fn mist_energy_blocks_attack_effects_but_not_damage() {
    let (with, without) = riolu_into_defender(
        &[("Piplup", 30), ("Mist Energy", 30)],
        "Mist Energy",
        &[("Munkidori", 20), ("Psychic Energy", 40)],
        "Psychic Energy",
        0,
        |had, _me, target, def_after, _me_after| {
            let Some(after) = def_after.filter(|a| a.incarnation == target.incarnation) else {
                return;
            };
            assert_eq!(after.damage - target.damage, 60, "damage is not an effect");
            assert_eq!(
                after.special_conditions & COND_CONFUSED != 0,
                !had,
                "confusion blocked iff shielded"
            );
        },
    );
    eprintln!("mist with={with} without={without}");
    assert!(with >= 5 && without >= 3);
}

#[test]
fn growing_grass_energy_raises_only_grass_hosts_max_hp() {
    let budew = id("Budew");
    let (with, without) = riolu_into_defender(
        &[("Budew", 30), ("Growing Grass Energy", 30)],
        "Growing Grass Energy",
        &[("Riolu", 20), ("Fighting Energy", 40)],
        "Fighting Energy",
        0,
        |had, _me, target, def_after, _me_after| {
            assert_eq!(target.root_def, Some(budew));
            if target.damage > 0 {
                return;
            }
            let survived = def_after.is_some_and(|a| a.incarnation == target.incarnation);
            assert_eq!(survived, had, "30 HP + 20 survives a 30-damage hit");
        },
    );
    eprintln!("growing grass with={with} without={without}");
    assert!(with >= 5 && without >= 3);
}

#[test]
fn fighting_gong_offers_only_basic_fighting_creatures_and_basic_fighting_energy() {
    let spec = spec_for(
        &[
            ("Fighting Gong", 12),
            ("Riolu", 8),
            ("Mega Lucario ex", 8),
            ("Piplup", 8),
            ("Fighting Energy", 12),
            ("Metal Energy", 12),
        ],
        &[("Piplup", 40), ("Metal Energy", 20)],
    );
    let gong = id("Fighting Gong");
    let allowed = [id("Riolu"), id("Fighting Energy")];
    let mut realized = 0;
    for seed in 0u64..12 {
        let mut d = Driver::new(&spec, seed);
        d.pass_to_main(Seat::P0);
        if !d.running() || !d.hand_has(Seat::P0, gong) {
            continue;
        }
        let riolu_before = d
            .view(Seat::P0)
            .own_hand
            .iter()
            .filter(|&&c| c == allowed[0])
            .count();
        d.act(Action::PlayTrainer { def_id: gong });
        let offered: Vec<CardDefId> = d
            .legal()
            .into_iter()
            .filter_map(|a| match a {
                Action::ChooseCardDef { def_id } => Some(def_id),
                _ => None,
            })
            .collect();
        assert!(!offered.is_empty(), "seed {seed}: search prompt");
        assert!(
            offered.iter().all(|c| allowed.contains(c)),
            "seed {seed}: {offered:?}"
        );
        if offered.contains(&allowed[0]) {
            d.act(Action::ChooseCardDef { def_id: allowed[0] });
            d.resolve_prompts();
            let riolu_after = d
                .view(Seat::P0)
                .own_hand
                .iter()
                .filter(|&&c| c == allowed[0])
                .count();
            assert_eq!(riolu_after, riolu_before + 1, "seed {seed}");
            realized += 1;
        }
    }
    assert!(realized >= 5, "realized {realized}");
}

/// Lucario attacker into a Stage 2 Dragon (320 HP, no W/R) Active: each hit KOs
/// iff accumulated damage reaches the printed HP, minus 30 under the Stadium.
#[test]
fn gravity_mountain_lowers_stage2_knockout_threshold_by_30() {
    let spec = spec_for(
        &[
            ("Riolu", 14),
            ("Mega Lucario ex", 12),
            ("Premium Power Pro", 10),
            ("Gravity Mountain", 6),
            ("Fighting Energy", 18),
        ],
        &[
            ("Dreepy", 24),
            ("Rare Candy", 16),
            ("Dragapult ex", 12),
            ("Psychic Energy", 8),
        ],
    );
    let (lucario, pro, mountain, fighting) = (
        id("Mega Lucario ex"),
        id("Premium Power Pro"),
        id("Gravity Mountain"),
        id("Fighting Energy"),
    );
    let (dreepy, pult, candy) = (id("Dreepy"), id("Dragapult ex"), id("Rare Candy"));
    let p1_act = active_slot(Seat::P1) as u8;
    let (mut hits, mut decisive) = (0, 0);
    for seed in 0u64..40 {
        let use_mountain = seed % 2 == 0;
        let mut d = Driver::new(&spec, seed);
        let mut boost_turn = None;
        while d.running() {
            let legal = d.legal();
            if d.chooser() == Seat::P1 {
                // Candy straight into an Active Stage 2; otherwise only end turns.
                let a = if d.in_main(Seat::P1) {
                    legal
                        .iter()
                        .copied()
                        .find(|a| *a == Action::PlayTrainer { def_id: candy })
                        .filter(|_| {
                            d.active(Seat::P1)
                                .is_some_and(|b| b.root_def == Some(dreepy))
                        })
                        .unwrap_or(Action::EndTurn)
                } else {
                    legal
                        .iter()
                        .copied()
                        .find(|a| {
                            *a == Action::ChooseSlot { slot: p1_act }
                                || *a == Action::ChooseCardDef { def_id: pult }
                        })
                        .unwrap_or_else(|| prompt_or_end(&legal))
                };
                d.act(a);
                continue;
            }
            if !d.in_main(Seat::P0) {
                d.act(prompt_or_end(&legal));
                continue;
            }
            let me_slot = active_slot(Seat::P0) as u8;
            if let Some(a) = legal.iter().copied().find(|a| {
                *a == Action::Evolve {
                    def_id: lucario,
                    slot: me_slot,
                }
            }) {
                d.act(a);
                continue;
            }
            let stadium_up = d.view(Seat::P0).stadium.is_some_and(|(s, _)| s == mountain);
            if use_mountain
                && !stadium_up
                && legal.contains(&Action::PlayTrainer { def_id: mountain })
            {
                d.act(Action::PlayTrainer { def_id: mountain });
                continue;
            }
            if let Some(a) = attach_to_active(&d, Seat::P0, fighting) {
                d.act(a);
                continue;
            }
            let target = d.active(Seat::P1).expect("defender");
            let is_lucario = d
                .active(Seat::P0)
                .is_some_and(|b| b.root_def == Some(lucario));
            let idx = [1u8, 0]
                .into_iter()
                .find(|&i| legal.contains(&Action::Attack { attack_idx: i }));
            let (Some(idx), true, true) = (idx, is_lucario, target.root_def == Some(pult)) else {
                d.act(Action::EndTurn);
                continue;
            };
            if boost_turn != Some(d.st.turn())
                && legal.contains(&Action::PlayTrainer { def_id: pro })
            {
                d.act(Action::PlayTrainer { def_id: pro });
                boost_turn = Some(d.st.turn());
                continue;
            }
            let hp: u16 = if stadium_up { 290 } else { 320 };
            let dealt = [130u16, 270][idx as usize]
                + if boost_turn == Some(d.st.turn()) {
                    30
                } else {
                    0
                };
            let total = target.damage + dealt;
            d.act(Action::Attack { attack_idx: idx });
            d.resolve_prompts();
            let survived = d.view(Seat::P0).board[p1_act as usize]
                .as_ref()
                .is_some_and(|b| b.incarnation == target.incarnation);
            assert_eq!(survived, total < hp, "seed {seed}: {total} vs {hp} HP");
            if survived {
                assert_eq!(d.active(Seat::P1).unwrap().damage, total, "seed {seed}");
            }
            hits += 1;
            if (290..320).contains(&total) {
                decisive += 1;
            }
        }
    }
    eprintln!("gravity mountain hits={hits} decisive={decisive}");
    assert!(
        hits >= 5 && decisive >= 1,
        "hits={hits} decisive={decisive}"
    );
}

/// Lucario mirror: knocking out a Mega Evolution ex takes 3 prizes, a Basic 1.
#[test]
fn mega_lucario_ex_knockout_awards_three_prizes() {
    let spec = spec_for(
        &[
            ("Riolu", 16),
            ("Mega Lucario ex", 12),
            ("Premium Power Pro", 12),
            ("Fighting Energy", 20),
        ],
        &[
            ("Riolu", 16),
            ("Mega Lucario ex", 12),
            ("Premium Power Pro", 12),
            ("Fighting Energy", 20),
        ],
    );
    let (riolu, lucario, pro, fighting) = (
        id("Riolu"),
        id("Mega Lucario ex"),
        id("Premium Power Pro"),
        id("Fighting Energy"),
    );
    let (mut mega_kos, mut basic_kos) = (0, 0);
    for seed in 0u64..30 {
        let mut d = Driver::new(&spec, seed);
        let mut boost_turn = None;
        while d.running() {
            let legal = d.legal();
            let seat = d.st.active_seat();
            if !d.in_main(seat) || d.chooser() != seat {
                d.act(prompt_or_end(&legal));
                continue;
            }
            let opp = seat.opponent();
            let my_slot = active_slot(seat) as u8;
            if let Some(a) = legal.iter().copied().find(|a| {
                *a == Action::Evolve {
                    def_id: lucario,
                    slot: my_slot,
                }
            }) {
                d.act(a);
                continue;
            }
            if let Some(a) = attach_to_active(&d, seat, fighting) {
                d.act(a);
                continue;
            }
            let Some(idx) = [1u8, 0]
                .into_iter()
                .find(|&i| legal.contains(&Action::Attack { attack_idx: i }))
            else {
                d.act(Action::EndTurn);
                continue;
            };
            if boost_turn != Some(d.st.turn())
                && legal.contains(&Action::PlayTrainer { def_id: pro })
            {
                d.act(Action::PlayTrainer { def_id: pro });
                boost_turn = Some(d.st.turn());
                continue;
            }
            let target = d.active(opp).expect("defender");
            let prizes_before = d.view(seat).own_prizes_len;
            d.act(Action::Attack { attack_idx: idx });
            d.resolve_prompts();
            let knocked_out = d
                .active(opp)
                .is_none_or(|b| b.incarnation != target.incarnation);
            if !knocked_out {
                continue;
            }
            let taken = prizes_before - d.view(seat).own_prizes_len;
            if target.root_def == Some(lucario) {
                assert_eq!(taken, prizes_before.min(3), "seed {seed}: mega ex KO");
                mega_kos += 1;
            } else {
                assert_eq!(target.root_def, Some(riolu));
                assert_eq!(taken, prizes_before.min(1), "seed {seed}: basic KO");
                basic_kos += 1;
            }
        }
    }
    eprintln!("mega_kos={mega_kos} basic_kos={basic_kos}");
    assert!(mega_kos >= 3 && basic_kos >= 3);
}

#[test]
fn lunatone_ability_stays_unusable_without_its_partner_in_play() {
    let spec = spec_for(
        &[("Lunatone", 20), ("Fighting Energy", 40)],
        &[("Piplup", 40), ("Metal Energy", 20)],
    );
    let luna = id("Lunatone");
    let mut checked = 0;
    for seed in 0u64..8 {
        let mut d = Driver::new(&spec, seed);
        while d.running() && d.steps < 400 {
            let legal = d.legal();
            if d.in_main(Seat::P0) {
                assert!(
                    !legal.iter().any(|a| matches!(a, Action::UseAbility { .. })),
                    "seed {seed}: ability offered without partner"
                );
                checked += 1;
                let bench = legal
                    .iter()
                    .copied()
                    .find(|a| *a == Action::PlayBasicToBench { def_id: luna });
                d.act(bench.unwrap_or(Action::EndTurn));
                continue;
            }
            d.act(prompt_or_end(&legal));
        }
    }
    assert!(checked >= 20);
}

/// Two shard decks (one per printed alias form) parse, validate, admit into a
/// `MatchSpec`, and survive random legal play with invariants and noninterference.
#[test]
fn shard_decklists_validate_and_survive_random_play() {
    let fighting = "\
Pokémon: 13
4 Riolu ASC 112
3 Mega Lucario ex MEG 77
2 Lunatone MEP 4
2 Drilbur PBL 46
2 Piplup PFL 98
Trainer: 14
4 Fighting Gong MEG 168
4 Premium Power Pro MEG 124
4 Team Rocket's Petrel DRI 226
2 Gravity Mountain SSP 250
Energy: 33
4 Spiky Energy JTG 159
29 Basic {F} Energy SVE 14
";
    let metal = "\
4 Piplup PFL 27
4 Drilbur PBL 46
4 Team Rocket's Petrel ASC 207
4 Mist Energy TEF 161
4 Growing Grass Energy DLR 133
20 Metal Energy SVE 16
20 Metal Energy MEE 16
";
    let to_ids = |text: &str| {
        let deck = crate::parse_and_validate_standard_deck(text).expect("deck validates");
        crate::worlds_2026::resolved_deck_def_ids(&deck)
    };
    let (p0, p1) = (to_ids(fighting), to_ids(metal));
    let pool = pool();
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &p0,
        &p1,
    )
    .expect("shard decks admitted");

    let (mut completed, mut attacks, mut trainers, mut checks) = (0, 0, 0, 0);
    for episode in 0u64..24 {
        let first = if episode % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let mut st = MatchState::new_initial(&spec, 0x07EB_1F16, episode, first);
        let mut out = st.advance(&spec);
        let mut ctr = 0u64;
        for step in 0usize.. {
            assert!(step < 100_000, "episode {episode} step cap");
            st.verify_invariants()
                .unwrap_or_else(|e| panic!("ep {episode} step {step}: {e:?}"));
            if step % 7 == 0 {
                for viewer in [Seat::P0, Seat::P1] {
                    let perm =
                        st.clone_with_permuted_hidden(&spec, viewer, episode * 131 + step as u64);
                    assert_eq!(
                        st.player_view(&spec, viewer),
                        perm.player_view(&spec, viewer),
                        "noninterference ep {episode} step {step}"
                    );
                    checks += 1;
                }
            }
            match out {
                StepOutcome::Terminal { .. } => {
                    completed += 1;
                    break;
                }
                StepOutcome::Chance { .. } => out = st.sample_chance(&spec).expect("chance").1,
                StepOutcome::Decision { .. } => {
                    let legal = st.legal_actions(&spec);
                    let i = keyed_bounded(
                        0x5B1C,
                        episode,
                        RngDomain::DrawChoice,
                        &mut ctr,
                        legal.len() as u64,
                    );
                    let a = legal.as_slice()[i as usize];
                    match a {
                        Action::Attack { .. } => attacks += 1,
                        Action::PlayTrainer { .. } => trainers += 1,
                        _ => {}
                    }
                    out = st.apply_action(&spec, a).expect("legal action");
                }
            }
        }
    }
    eprintln!("completed={completed} attacks={attacks} trainers={trainers} checks={checks}");
    assert_eq!(completed, 24);
    assert!(attacks > 50 && trainers > 50);
}
