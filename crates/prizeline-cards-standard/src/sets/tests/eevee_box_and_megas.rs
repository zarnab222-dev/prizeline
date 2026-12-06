//! Card behavior tests for the `eevee_box_and_megas` card family (printings span several sets).

use crate::author::cost_c;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, card as named, *};
use crate::traits::{TRAIT_MEGA, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias, all_standard_cards};
use prizeline_core::{Action, EffectKind, Phase, Seat, SettledBoardSlot, SettledEffect, Stage};
use prizeline_core::{CardFilter, Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SSP", "143"),
    ("PRE", "75"),
    ("PRE", "14"),
    ("PRE", "6"),
    ("SSP", "86"),
    ("MEG", "107"),
    ("PFL", "84"),
    ("MEG", "36"),
    ("POR", "47"),
    ("POR", "12"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVP", "173", "SSP", "143"),
    alias("PRE", "74", "SSP", "143"),
    alias("SVP", "174", "PRE", "75"),
    alias("PRE", "167", "PRE", "75"),
    alias("PRE", "146", "PRE", "14"),
    alias("PRE", "144", "PRE", "6"),
    alias("PRE", "41", "SSP", "86"),
    alias("PRE", "156", "SSP", "86"),
    alias("PFL", "115", "PFL", "84"),
    alias("PFL", "128", "PFL", "84"),
    alias("MEG", "157", "MEG", "36"),
    alias("MEP", "71", "POR", "47"),
    alias("POR", "104", "POR", "47"),
    alias("POR", "120", "POR", "47"),
    alias("POR", "124", "POR", "47"),
    alias("POR", "100", "POR", "12"),
];

fn slot<'a>(root: Card, under: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        root: Some(root),
        under_evolutions: under,
        attached_energy: energy,
        turn_entered: 1,
        ..Default::default()
    }
}

fn eevee() -> Card {
    printing("SSP", "143")
}
fn eevee_ex() -> Card {
    printing("PRE", "75")
}
fn flareon() -> Card {
    printing("PRE", "14")
}
fn leafeon() -> Card {
    printing("PRE", "6")
}
fn sylveon() -> Card {
    printing("SSP", "86")
}
fn buneary() -> Card {
    printing("MEG", "107")
}
fn lopunny() -> Card {
    printing("PFL", "84")
}
fn abomasnow() -> Card {
    printing("MEG", "36")
}
fn zygarde() -> Card {
    printing("POR", "47")
}
fn decidueye() -> Card {
    printing("POR", "12")
}
fn energy(name: &str, n: usize) -> Vec<Card> {
    vec![named(name); n]
}
fn evolve(card: Card, slot: usize) -> Action {
    Action::Evolve {
        def_id: card.0,
        slot: slot as u8,
    }
}

fn snover() -> [Card; 1] {
    [named("Snover")]
}
fn mega_abomasnow_body(energy: &[Card]) -> SettledBoardSlot<'_> {
    static UNDER: std::sync::OnceLock<[Card; 1]> = std::sync::OnceLock::new();
    slot(abomasnow(), UNDER.get_or_init(snover), energy)
}

#[test]
fn compiled_printings_match_printed_stats_costs_species_and_sources() {
    use Element::{Colorless, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use Stage::{Basic, Stage1, Stage2};
    assert_shard_verified(entries(), PRINTING_ALIASES);
    let pool = compile_standard_card_pool().unwrap();
    let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
    let one = |e, n, c| EnergyCost::single(e, n, c);
    type Row = (
        &'static str,
        &'static str,
        Stage,
        Element,
        u16,
        Element,
        u8,
        Option<&'static str>,
        u8,
        u32,
        bool,
        Vec<(EnergyCost, u16)>,
    );
    let rows: Vec<Row> = vec![
        (
            "SSP",
            "143",
            Basic,
            Colorless,
            50,
            Fighting,
            1,
            None,
            1,
            0,
            false,
            vec![(cost_c(2), 30)],
        ),
        (
            "PRE",
            "75",
            Basic,
            Colorless,
            200,
            Fighting,
            1,
            None,
            2,
            TRAIT_TERA,
            true,
            vec![(rwl, 200)],
        ),
        (
            "PRE",
            "14",
            Stage1,
            Fire,
            270,
            Water,
            2,
            Some("Eevee"),
            2,
            TRAIT_TERA,
            true,
            vec![(one(Fire, 1, 1), 130), (rwl, 280)],
        ),
        (
            "PRE",
            "6",
            Stage1,
            Grass,
            270,
            Fire,
            2,
            Some("Eevee"),
            2,
            TRAIT_TERA,
            true,
            vec![
                (one(Grass, 1, 1), 0),
                (EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0), 230),
            ],
        ),
        (
            "SSP",
            "86",
            Stage1,
            Psychic,
            270,
            Metal,
            2,
            Some("Eevee"),
            2,
            TRAIT_TERA,
            true,
            vec![
                (one(Psychic, 1, 2), 160),
                (EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0), 0),
            ],
        ),
        (
            "MEG",
            "107",
            Basic,
            Colorless,
            70,
            Fighting,
            1,
            None,
            1,
            0,
            false,
            vec![(cost_c(1), 0), (cost_c(1), 10)],
        ),
        (
            "PFL",
            "84",
            Stage1,
            Colorless,
            330,
            Fighting,
            1,
            Some("Buneary"),
            3,
            TRAIT_MEGA,
            false,
            vec![(cost_c(1), 60), (cost_c(2), 160)],
        ),
        (
            "MEG",
            "36",
            Stage1,
            Water,
            350,
            Metal,
            4,
            Some("Snover"),
            3,
            TRAIT_MEGA,
            false,
            vec![(one(Water, 2, 0), 0), (one(Water, 3, 0), 200)],
        ),
        (
            "POR",
            "47",
            Basic,
            Fighting,
            310,
            Grass,
            2,
            None,
            3,
            TRAIT_MEGA,
            false,
            vec![(one(Fighting, 3, 0), 200), (one(Fighting, 5, 0), 0)],
        ),
        (
            "POR",
            "12",
            Stage2,
            Grass,
            320,
            Fire,
            2,
            Some("Dartrix"),
            2,
            0,
            false,
            vec![(one(Grass, 1, 3), 240)],
        ),
    ];
    assert_eq!(rows.len(), entries().len());
    for (set, num, stage, element, hp, weak, retreat, base, prizes, traits, tera, attacks) in rows {
        let def = &pool.card_defs[printing(set, num).0.0 as usize];
        assert_eq!(
            (def.stage, def.element, def.hp),
            (Some(stage), element, hp),
            "{set}-{num}"
        );
        assert_eq!(
            (def.weakness, def.resistance, def.retreat_cost),
            (Some(weak), None, retreat)
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|name| pool.card_defs[named(name).0.0 as usize].species_id)
        );
        assert_eq!(
            (def.prize_value, def.trait_mask, def.is_tera),
            (prizes, traits, tera)
        );
        assert_eq!(def.has_rule_box, prizes > 1);
        assert!(!def.is_ace_spec);
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect::<Vec<_>>(),
            attacks
        );
    }
    // The new Eevee shares the species of the earlier printing, so every Eeveelution
    // evolves from either copy.
    let sfa = &pool.card_defs[printing("SFA", "50").0.0 as usize];
    let ssp = &pool.card_defs[eevee().0.0 as usize];
    assert_ne!(sfa.id, ssp.id);
    assert_eq!(sfa.species_id, ssp.species_id);
    let alias = pool.card_defs[eevee_ex().0.0 as usize].evolution_alias;
    assert_eq!(alias, Some((ssp.species_id, CardFilter::RuleBoxCreature)));
    for a in PRINTING_ALIASES {
        assert_eq!(
            printing(a.set, a.number),
            printing(a.canonical_set, a.canonical_number)
        );
    }
}

#[test]
fn rule_box_is_exactly_ex_so_the_rainbow_dna_filter_admits_only_ex() {
    for e in all_standard_cards() {
        if e.has_rule_box {
            assert!(e.canonical_name.ends_with(" ex"), "{}", e.canonical_name);
        }
    }
}

#[test]
fn boosted_evolution_ignores_timing_only_while_active() {
    let flare = flareon();
    // (turn, root, active?, entered this turn?) -> may evolve
    let cases = [
        (3, eevee(), true, true, true),
        (3, eevee(), false, true, false),
        (3, printing("SFA", "50"), true, true, false),
        (1, eevee(), true, true, true),
        (1, printing("SFA", "50"), true, true, false),
        (3, eevee(), false, false, true),
    ];
    for (turn, root, active, fresh, legal) in cases {
        let mut board = empty_board();
        let body = SettledBoardSlot {
            turn_entered: if fresh { turn } else { 1 },
            ..slot(root, &[], &[])
        };
        let at = if active { 0 } else { OWN_BENCH };
        if active {
            board[0] = body;
        } else {
            board[0] = slot(buneary(), &[], &[]);
            board[OWN_BENCH] = body;
        }
        board[OPP] = mega_abomasnow_body(&[]);
        let mut pos = Position::on(board);
        pos.turn = turn;
        pos.hand[0] = vec![flare];
        let g = pos.game();
        assert_eq!(
            g.legal(evolve(flare, at)),
            legal,
            "turn {turn}, {root:?}, active {active}"
        );
    }
}

#[test]
fn reckless_charge_hits_for_thirty_and_ten_to_itself() {
    let colorless = energy("Psychic Energy", 2);
    let mut board = empty_board();
    board[0] = slot(eevee(), &[], &colorless);
    board[OPP] = mega_abomasnow_body(&[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

fn haunter_from_eevee(defs: &mut [prizeline_core::CardDef]) {
    let eevee_species = defs[printing("SFA", "50").0.0 as usize].species_id;
    defs[printing("PFL", "55").0.0 as usize].evolves_from_species = Some(eevee_species);
}

#[test]
fn rainbow_dna_admits_every_ex_from_eevee_from_hand_with_normal_timing() {
    let non_ex = printing("PFL", "55");
    let evolutions = [flareon(), leafeon(), sylveon(), non_ex];
    for (turn, fresh) in [(3, false), (3, true), (1, false)] {
        let mut board = empty_board();
        board[0] = slot(printing("SFA", "50"), &[], &[]);
        board[OWN_BENCH] = SettledBoardSlot {
            turn_entered: if fresh { turn } else { 1 },
            ..slot(eevee_ex(), &[], &[])
        };
        board[OPP] = mega_abomasnow_body(&[]);
        let mut pos = Position::on(board);
        pos.turn = turn;
        pos.hand[0] = evolutions.to_vec();
        pos.patch_defs = Some(haunter_from_eevee);
        let g = pos.game();
        let timing_ok = turn > 2 && !fresh;
        for evo in evolutions {
            // Plain Eevee accepts every evolution, ex or not.
            assert_eq!(g.legal(evolve(evo, 0)), turn > 2, "{evo:?} onto Eevee");
            // Eevee ex accepts only the ex ones, and only with normal timing.
            assert_eq!(
                g.legal(evolve(evo, OWN_BENCH)),
                timing_ok && evo != non_ex,
                "{evo:?} onto Eevee ex at turn {turn}, fresh {fresh}"
            );
        }
        if timing_ok {
            let mut g = g;
            g.act(evolve(sylveon(), OWN_BENCH));
            let body = g.slot(OWN_BENCH);
            assert_eq!(body.root_def, Some(sylveon().0));
            assert_eq!(body.under_evolutions, [eevee_ex().0]);
        }
    }
}

#[test]
fn coruscating_quartz_needs_fire_water_and_lightning() {
    for (third, legal) in [("Lightning Energy", true), ("Psychic Energy", false)] {
        let attached = [named("Fire Energy"), named("Water Energy"), named(third)];
        let mut board = empty_board();
        board[0] = slot(eevee_ex(), &[], &attached);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        assert_eq!(g.legal(ATTACK_0), legal);
        if legal {
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), 200);
        }
    }
}

#[test]
fn burning_charge_puts_up_to_two_basic_energy_on_one_chosen_creature() {
    let fire = named("Fire Energy");
    let water = named("Water Energy");
    let attached = [fire, named("Psychic Energy")];
    let under = [eevee()];
    let mut board = empty_board();
    board[0] = slot(flareon(), &under, &attached);
    board[OWN_BENCH] = slot(printing("SFA", "50"), &[], &[]);
    board[OPP] = mega_abomasnow_body(&[]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![fire, water, named("Buddy-Buddy Poffin")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    g.act(choose_card(fire));
    g.act(choose_card(water));
    assert!(g.legal(target(0)) && g.legal(target(OWN_BENCH)));
    g.act(target(OWN_BENCH));
    g.settle();
    assert_eq!(g.energy(OWN_BENCH), sorted(vec![fire.0, water.0]));
    assert_eq!(g.energy(0), sorted(vec![fire.0, named("Psychic Energy").0]));
}

#[test]
fn carnelian_locks_the_attacker_through_its_next_turn_only() {
    let attached = [
        named("Fire Energy"),
        named("Water Energy"),
        named("Lightning Energy"),
    ];
    let under = [eevee()];
    let mut board = empty_board();
    board[0] = slot(flareon(), &under, &attached);
    board[OPP] = mega_abomasnow_body(&[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
}

#[test]
fn verdant_storm_counts_energy_across_the_whole_opposing_board() {
    let water = named("Water Energy");
    let under = [eevee()];
    let attached = [named("Grass Energy"), named("Psychic Energy")];
    for (active_energy, bench_energy, expected) in
        [(0, 0, 0), (2, 0, 120), (2, 1, 180), (0, 3, 180)]
    {
        let active = energy("Water Energy", active_energy);
        let bench = vec![water; bench_energy];
        let mut board = empty_board();
        board[0] = slot(leafeon(), &under, &attached);
        board[OPP] = mega_abomasnow_body(&active);
        board[OPP_BENCH] = slot(named("Snover"), &[], &bench);
        // Friendly Energy never counts.
        board[OWN_BENCH] = slot(printing("SFA", "50"), &[], &active);
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{active_energy}+{bench_energy}");
    }
}

#[test]
fn moss_agate_heals_each_friendly_bench_creature_but_not_the_active() {
    let attached = [
        named("Grass Energy"),
        named("Fire Energy"),
        named("Water Energy"),
    ];
    let under = [eevee()];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        damage: 100,
        ..slot(leafeon(), &under, &attached)
    };
    board[OWN_BENCH] = SettledBoardSlot {
        damage: 150,
        ..slot(eevee_ex(), &[], &[])
    };
    board[OWN_BENCH + 1] = SettledBoardSlot {
        damage: 30,
        ..slot(buneary(), &[], &[])
    };
    board[OPP] = mega_abomasnow_body(&[]);
    board[OPP_BENCH] = SettledBoardSlot {
        damage: 50,
        ..slot(named("Snover"), &[], &[])
    };
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(g.damage(0), 100);
    assert_eq!(g.damage(OWN_BENCH), 50);
    assert_eq!(g.damage(OWN_BENCH + 1), 0);
    assert_eq!(g.damage(OPP_BENCH), 50);
}

/// P0 attacks with `attack`; P1's Mega Abomasnow ex answers with Frost Barrier (200).
fn answered_by_frost_barrier(mut board: Board<'_>, attack: Action) -> (Game, u16) {
    let water: &'static [Card] = Box::leak(energy("Water Energy", 3).into_boxed_slice());
    board[OPP] = mega_abomasnow_body(water);
    let mut g = Position::on(board).game();
    g.act(attack);
    let dealt = g.damage(OPP);
    g.act_p1(ATTACK_1);
    (g, dealt)
}

#[test]
fn magical_charm_cuts_the_defenders_next_attack_by_one_hundred() {
    let attached = [named("Psychic Energy"); 3];
    let under = [eevee()];
    let mut board = empty_board();
    board[0] = slot(sylveon(), &under, &attached);
    let (g, dealt) = answered_by_frost_barrier(board, ATTACK_0);
    assert_eq!(dealt, 160);
    assert_eq!(g.damage(0), 100);
}

#[test]
fn charm_cuts_the_defenders_next_attack_by_twenty_and_skip_hits_ten() {
    let attached = [named("Psychic Energy")];
    let mut board = empty_board();
    board[0] = slot(buneary(), &[], &attached);
    // Buneary has 70 HP; Snover's Icy Snow (two Water, 30) is answered.
    let water = energy("Water Energy", 2);
    board[OPP] = slot(named("Snover"), &[], &water);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 10);
    let mut board = empty_board();
    board[0] = slot(buneary(), &[], &attached);
    board[OPP] = slot(named("Snover"), &[], &water);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn the_charm_penalty_binds_to_the_defender_not_the_opposing_seat() {
    let attached = [named("Psychic Energy")];
    let fuel = energy("Water Energy", 3);
    let water = energy("Water Energy", 2);
    let mut board = empty_board();
    board[0] = slot(buneary(), &[], &attached);
    board[OPP] = slot(named("Snover"), &[], &fuel);
    board[OPP_BENCH] = slot(named("Snover"), &[], &water);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act_p1(Action::Retreat {
        bench_slot: OPP_BENCH as u8,
    });
    while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == Seat::P1 {
        let legal = g.legal_actions();
        g.act(legal[0]);
    }
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 30);
}

fn angelite_board<'a>(sylveon_energy: &'a [Card], opp_bench: usize) -> Board<'a> {
    let mut board = empty_board();
    board[0] = slot(sylveon(), &[], sylveon_energy);
    board[0].under_evolutions = Box::leak(Box::new([eevee()]));
    board[OPP] = mega_abomasnow_body(&[]);
    let benched = [named("Snover"), buneary(), eevee_ex()];
    for (i, card) in benched.into_iter().take(opp_bench).enumerate() {
        board[OPP_BENCH + i] = slot(card, &[], &[]);
        board[OPP_BENCH + i].attached_energy = Box::leak(Box::new([named("Water Energy")]));
    }
    board
}

#[test]
fn angelite_shuffles_two_chosen_benched_creatures_with_attachments_into_their_deck() {
    let attached = [
        named("Water Energy"),
        named("Lightning Energy"),
        named("Psychic Energy"),
    ];
    let mut g = Position::on(angelite_board(&attached, 3)).game();
    let deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_1);
    assert!(!g.legal(target(OPP)));
    g.act(target(OPP_BENCH));
    assert!(!g.legal(target(OPP_BENCH)));
    g.act(target(OPP_BENCH + 2));
    g.settle();
    assert_eq!(g.slot_def(OPP_BENCH), None);
    assert_eq!(g.slot_def(OPP_BENCH + 2), None);
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(buneary().0));
    assert_eq!(g.damage(OPP), 0);
    // Two creatures and their two Water Energy went back; P1 then drew one.
    assert_eq!(g.opp_view().own_deck_len, deck_before + 4 - 1);
}

#[test]
fn angelite_takes_a_lone_benched_creature_and_whiffs_on_an_empty_bench() {
    let attached = [
        named("Water Energy"),
        named("Lightning Energy"),
        named("Psychic Energy"),
    ];
    for bench in [0, 1] {
        let mut g = Position::on(angelite_board(&attached, bench)).game();
        g.act(ATTACK_1);
        if bench == 1 {
            g.act(target(OPP_BENCH));
            g.settle();
        }
        assert_eq!(g.slot_def(OPP_BENCH), None);
        assert_eq!(g.state.active_seat(), Seat::P1);
    }
}

#[test]
fn angelite_is_locked_the_turn_after_any_friendly_use_only() {
    let attached = [
        named("Water Energy"),
        named("Lightning Energy"),
        named("Psychic Energy"),
    ];
    let mut g = Position::on(angelite_board(&attached, 0)).game();
    g.act(ATTACK_1);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
    // Magical Charm on the previous turn does not lock Angelite.
    let mut g = Position::on(angelite_board(&attached, 0)).game();
    g.act(ATTACK_0);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
    // A seeded history entry from a different Sylveon ex copy locks it as well.
    let mut pos = Position::on(angelite_board(&attached, 0));
    pos.effects = vec![SettledEffect {
        kind: EffectKind::AttackHistory,
        subject_seat: Seat::P0,
        subject_slot: None,
        expiry_turn: 4,
        expiry_phase: Phase::TurnStartDraw,
        param: sylveon().0.0,
        extra: 1,
        source_slot: None,
    }];
    assert!(!pos.game().legal(ATTACK_1));
}

#[test]
fn gale_thrust_adds_170_only_after_moving_up_from_the_bench_this_turn() {
    let colorless = [named("Psychic Energy")];
    let under = [buneary()];
    for moved in [false, true] {
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            moved_to_active_this_turn: moved,
            ..slot(lopunny(), &under, &colorless)
        };
        board[OPP] = mega_abomasnow_body(&[]);
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), if moved { 230 } else { 60 });
    }
    // A real retreat sets the flag.
    let mut board = empty_board();
    let fuel = [named("Psychic Energy")];
    board[0] = slot(buneary(), &[], &fuel);
    board[OWN_BENCH] = slot(lopunny(), &under, &colorless);
    board[OPP] = mega_abomasnow_body(&[]);
    let mut g = Position::on(board).game();
    g.act(Action::Retreat {
        bench_slot: OWN_BENCH as u8,
    });
    assert_eq!(g.slot_def(0), Some(lopunny().0));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
}

#[test]
fn spiky_hopper_ignores_effects_on_the_opposing_active() {
    let colorless = energy("Psychic Energy", 2);
    let under = [buneary()];
    let reduction = [SettledEffect {
        kind: EffectKind::ReduceDamageTakenHost,
        subject_seat: Seat::P1,
        subject_slot: Some(OPP as u8),
        expiry_turn: 10,
        expiry_phase: Phase::TurnStartDraw,
        param: 30,
        extra: 0,
        source_slot: None,
    }];
    for (attack, effects, expected) in [
        (ATTACK_1, &[][..], 160),
        (ATTACK_1, &reduction[..], 160),
        (ATTACK_0, &reduction[..], 30),
    ] {
        let mut board = empty_board();
        board[0] = slot(lopunny(), &under, &colorless);
        board[OPP] = mega_abomasnow_body(&[]);
        let mut pos = Position::on(board);
        pos.effects = effects.to_vec();
        let mut g = pos.game();
        g.act(attack);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn hammer_lanche_mills_six_and_counts_only_basic_water_energy() {
    let water = named("Water Energy");
    let other = named("Psychic Energy");
    let attached = energy("Water Energy", 2);
    let decks: [(Vec<Card>, u16); 3] = [
        (
            vec![water, other, water, named("Snover"), water, other, water],
            300,
        ),
        (vec![other; 7], 0),
        (vec![water, water], 200),
    ];
    for (deck, expected) in decks {
        let short = deck.len() < 6;
        let mut board = empty_board();
        board[0] = mega_abomasnow_body(&attached);
        board[OPP] = slot(zygarde(), &[], &[]);
        let mut pos = Position::on(board);
        pos.deck[0] = deck;
        if short {
            pos.pad = Pad::Discard;
        }
        let mut g = pos.game();
        let discard_before = g.view().own_discard.len();
        let deck_before = g.view().own_deck_len;
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
        let milled = usize::from(deck_before.min(6));
        assert_eq!(g.view().own_discard.len(), discard_before + milled);
    }
}

#[test]
fn frost_barrier_and_gaia_wave_take_thirty_less_during_the_next_opposing_turn() {
    // Mega Abomasnow ex vs Mega Abomasnow ex: 200 dealt, 170 taken back.
    let water = energy("Water Energy", 3);
    let mut board = empty_board();
    board[0] = mega_abomasnow_body(&water);
    let (g, dealt) = answered_by_frost_barrier(board, ATTACK_1);
    assert_eq!((dealt, g.damage(0)), (200, 170));
    // Mega Zygarde ex vs Mega Abomasnow ex: same shape.
    let fighting = energy("Fighting Energy", 3);
    let mut board = empty_board();
    board[0] = slot(zygarde(), &[], &fighting);
    let (g, dealt) = answered_by_frost_barrier(board, ATTACK_0);
    assert_eq!((dealt, g.damage(0)), (200, 170));
}

#[test]
fn nullifying_zero_flips_per_opposing_creature_with_weakness_only_on_the_active() {
    let fighting = energy("Fighting Energy", 5);
    let lopunny_under = [buneary()];
    let mut board = empty_board();
    board[0] = slot(zygarde(), &[], &fighting);
    // Active Mega Lopunny ex is weak to Fighting; the benched copy is not doubled.
    board[OPP] = slot(lopunny(), &lopunny_under, &[]);
    board[OPP_BENCH] = slot(lopunny(), &lopunny_under, &[]);
    board[OPP_BENCH + 1] = slot(eevee_ex(), &[], &[]);
    board[OPP_BENCH + 2] = mega_abomasnow_body(&[]);
    board[OPP_BENCH + 3] = mega_abomasnow_body(&[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    g.resolve(&[HEADS, HEADS, HEADS, TAILS, HEADS]);
    assert_eq!(g.damage(OPP), 300);
    assert_eq!(g.damage(OPP_BENCH), 150);
    // Tera ex on the Bench takes no attack damage.
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
    assert_eq!(g.damage(OPP_BENCH + 2), 0);
    assert_eq!(g.damage(OPP_BENCH + 3), 150);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    g.resolve(&[TAILS; 5]);
    for s in [OPP, OPP_BENCH, OPP_BENCH + 1, OPP_BENCH + 2, OPP_BENCH + 3] {
        assert_eq!(g.damage(s), 0);
    }
}

fn decidueye_game(opp_hand: usize, extra: usize, opp_energy: &[Card]) -> Game {
    let mut attached = vec![named("Grass Energy")];
    attached.extend(energy("Psychic Energy", extra));
    let attached: &'static [Card] = Box::leak(attached.into_boxed_slice());
    let under: &'static [Card] = Box::leak(Box::new([named("Dartrix"), named("Rowlet")]));
    let opp_energy: &'static [Card] = Box::leak(opp_energy.to_vec().into_boxed_slice());
    let mut board = empty_board();
    board[0] = slot(decidueye(), under, attached);
    board[OPP] = mega_abomasnow_body(opp_energy);
    let mut pos = Position::on(board);
    pos.hand[1] = vec![named("Psychic Energy"); opp_hand];
    pos.game()
}

#[test]
fn snipers_eye_ignores_colorless_only_against_exactly_four_cards() {
    for (hand, extra, legal) in [
        (4, 0, true),
        (3, 0, false),
        (5, 0, false),
        (3, 3, true),
        (4, 2, true),
    ] {
        let g = decidueye_game(hand, extra, &[]);
        assert_eq!(g.legal(ATTACK_0), legal, "hand {hand}, extra {extra}");
    }
}

#[test]
fn crushing_arrow_discards_one_energy_from_the_opposing_active() {
    let water = named("Water Energy");
    let mut g = decidueye_game(4, 0, &[water, water]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.energy(OPP), [water.0]);
    let psychic = named("Psychic Energy");
    let mut g = decidueye_game(4, 0, &[water, psychic]);
    g.act(ATTACK_0);
    assert!(g.legal(choose_card(water)) && g.legal(choose_card(psychic)));
    g.act(choose_card(psychic));
    assert_eq!(g.energy(OPP), [water.0]);
    let mut g = decidueye_game(4, 0, &[]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.state.active_seat(), Seat::P1);
}
