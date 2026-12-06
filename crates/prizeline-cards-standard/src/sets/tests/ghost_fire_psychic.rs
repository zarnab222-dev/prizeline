//! Card behavior tests for the `ghost_fire_psychic` card family (printings span several sets).

use crate::author::cost_c;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, card as named, *};
use crate::traits::{TRAIT_LILLIE, TRAIT_MEGA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::{Action, Phase, PromptKind, SettledBoardSlot, Stage};
use prizeline_core::{Element, EnergyCost};
use prizeline_dsl::CardSupertype;

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("30C", "90"),
    ("PFL", "56"),
    ("PBL", "37"),
    ("PBL", "38"),
    ("TWM", "38"),
    ("MEG", "28"),
    ("JTG", "67"),
    ("30C", "66"),
    ("SCR", "58"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("30C", "154", "30C", "90"),
    alias("MEP", "73", "PFL", "56"),
    alias("ASC", "125", "PFL", "56"),
    alias("ASC", "269", "PFL", "56"),
    alias("ASC", "284", "PFL", "56"),
    alias("PBL", "99", "PBL", "38"),
    alias("PBL", "115", "PBL", "38"),
    alias("SVP", "183", "JTG", "67"),
    alias("JTG", "164", "JTG", "67"),
    alias("30C", "152", "30C", "66"),
    alias("30C", "158", "30C", "66"),
];

const ACCEPT: Action = Action::ChooseCount { count: 1 };

fn gengar_ex() -> Card {
    printing("30C", "90")
}
fn mega_gengar() -> Card {
    printing("PFL", "56")
}
fn mega_chandelure() -> Card {
    printing("PBL", "38")
}

/// In-play fixture that entered on turn 1; its slices are leaked so fixtures stay `'static`.
fn mon(root: Card, under: &[Card], energy: &[Card]) -> SettledBoardSlot<'static> {
    SettledBoardSlot {
        root: Some(root),
        under_evolutions: Box::leak(under.to_vec().into_boxed_slice()),
        attached_energy: Box::leak(energy.to_vec().into_boxed_slice()),
        turn_entered: 1,
        ..Default::default()
    }
}

fn hurt<'a>(slot: SettledBoardSlot<'a>, damage: u16) -> SettledBoardSlot<'a> {
    SettledBoardSlot { damage, ..slot }
}

/// Turn-3 P0 Main. `own[0]` / `opp[0]` are the Actives; the rest fill each Bench.
fn game<'a>(own: &[SettledBoardSlot<'a>], opp: &[SettledBoardSlot<'a>]) -> Position<'a> {
    let mut board = empty_board();
    board[..own.len()].copy_from_slice(own);
    board[OPP..OPP + opp.len()].copy_from_slice(opp);
    let mut pos = Position::on(board);
    pos.run_seed = 6;
    pos
}

fn haunted() -> [Card; 2] {
    [printing("POR", "49"), named("Gastly")]
}

fn lamp_line() -> [Card; 2] {
    [printing("PBL", "37"), named("Litwick")]
}

#[test]
fn compiled_printings_match_printed_stats_species_and_sources() {
    use Element::{Darkness, Fighting, Fire, Metal, Psychic, Water};
    use Stage::{Basic, Stage1, Stage2};
    let pool = compile_standard_card_pool().unwrap();
    let p = |n| EnergyCost::single(Psychic, n, 0);
    let rows: &[(_, _, _, _, _, _, _, _, _, _, u32, &[_])] = &[
        (
            "30C",
            "90",
            Stage2,
            Darkness,
            280,
            Fighting,
            None,
            2,
            Some("Haunter"),
            2,
            0,
            &[(EnergyCost::single(Darkness, 2, 0), 0)],
        ),
        (
            "PFL",
            "56",
            Stage2,
            Darkness,
            350,
            Fighting,
            None,
            2,
            Some("Haunter"),
            3,
            TRAIT_MEGA,
            &[(EnergyCost::single(Darkness, 2, 0), 230)],
        ),
        (
            "PBL",
            "37",
            Stage1,
            Psychic,
            90,
            Darkness,
            Some(Fighting),
            1,
            Some("Litwick"),
            1,
            0,
            &[(p(1), 0)],
        ),
        (
            "PBL",
            "38",
            Stage2,
            Psychic,
            350,
            Darkness,
            Some(Fighting),
            2,
            Some("Lampent"),
            3,
            TRAIT_MEGA,
            &[(p(2), 130)],
        ),
        (
            "TWM",
            "38",
            Stage2,
            Fire,
            130,
            Water,
            None,
            2,
            Some("Lampent"),
            1,
            0,
            &[(EnergyCost::single(Fire, 1, 0), 0)],
        ),
        (
            "MEG",
            "28",
            Stage2,
            Fire,
            160,
            Water,
            None,
            0,
            Some("Raboot"),
            1,
            0,
            &[(cost_c(1), 50)],
        ),
        (
            "JTG",
            "67",
            Stage1,
            Psychic,
            70,
            Metal,
            None,
            0,
            Some("Lillie's Cutiefly"),
            1,
            TRAIT_LILLIE,
            &[(p(1), 50)],
        ),
        (
            "30C",
            "66",
            Basic,
            Psychic,
            160,
            Darkness,
            Some(Fighting),
            0,
            None,
            2,
            0,
            &[(p(1), 30)],
        ),
        (
            "SCR",
            "58",
            Stage1,
            Psychic,
            120,
            Darkness,
            Some(Fighting),
            3,
            Some("Slowpoke"),
            1,
            0,
            &[
                (EnergyCost::single(Psychic, 1, 1), 0),
                (EnergyCost::single(Psychic, 2, 1), 120),
            ],
        ),
    ];
    assert_eq!(rows.len(), entries().len());
    for &(set, num, stage, element, hp, weak, res, retreat, base, prizes, traits, attacks) in rows {
        let def = &pool.card_defs[printing(set, num).0.0 as usize];
        assert_eq!(
            (def.stage, def.element, def.hp),
            (Some(stage), element, hp),
            "{set}-{num}"
        );
        assert_eq!(
            (def.weakness, def.resistance, def.retreat_cost),
            (Some(weak), res, retreat)
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|name| pool.card_defs[named(name).0.0 as usize].species_id)
        );
        assert_eq!((def.prize_value, def.trait_mask), (prizes, traits));
        assert_eq!(def.has_rule_box, prizes > 1);
        assert!(!def.is_tera && !def.is_ace_spec);
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect::<Vec<_>>(),
            attacks
        );
    }
    let cinderace = &pool.card_defs[printing("MEG", "28").0.0 as usize];
    assert!(cinderace.setup_place_active && cinderace.can_start_active());
    assert!(!pool.card_defs[printing("TWM", "38").0.0 as usize].can_start_active());
    // Two Chandelure printings evolve from the same Lampent species.
    assert_eq!(
        pool.card_defs[printing("TWM", "38").0.0 as usize].evolves_from_species,
        pool.card_defs[mega_chandelure().0.0 as usize].evolves_from_species
    );
    assert_shard_verified(entries(), PRINTING_ALIASES);
    for entry in entries() {
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
    }
    for (alias, canonical) in [
        (("30C", "154"), gengar_ex()),
        (("MEP", "73"), mega_gengar()),
        (("ASC", "125"), mega_gengar()),
        (("ASC", "269"), mega_gengar()),
        (("ASC", "284"), mega_gengar()),
        (("PBL", "99"), mega_chandelure()),
        (("PBL", "115"), mega_chandelure()),
        (("SVP", "183"), printing("JTG", "67")),
        (("JTG", "164"), printing("JTG", "67")),
        (("30C", "152"), printing("30C", "66")),
        (("30C", "158"), printing("30C", "66")),
    ] {
        assert_eq!(printing(alias.0, alias.1), canonical);
    }
    // The TEF Gengar ex is a different card and must not resolve to the 30C printing.
    assert_ne!(
        crate::resolve_printing(&crate::PrintingId::new("TEF", "104")),
        Some(gengar_ex().0.0 as usize)
    );
}

/// `BoardFilter::RuleBox` stands for "ex" in Mega Gengar ex's prize reduction: guard that
/// every Rule Box creature in this Standard pool is an ex.
#[test]
fn every_rule_box_creature_in_the_pool_is_an_ex() {
    for entry in crate::all_standard_cards() {
        if entry.supertype == CardSupertype::Creature && entry.has_rule_box {
            assert!(
                entry.canonical_name.ends_with(" ex"),
                "{}",
                entry.canonical_name
            );
        }
    }
}

#[test]
fn chaotic_pain_places_thirteen_counters_on_any_opposing_creature() {
    let dark = [named("Darkness Energy"); 2];
    let under = haunted();
    for target_slot in [OPP, OPP_BENCH] {
        let mut g = game(
            &[mon(gengar_ex(), &under, &dark)],
            &[
                mon(mega_gengar(), &under, &[]),
                mon(mega_chandelure(), &lamp_line(), &[]),
            ],
        )
        .game();
        g.act(ATTACK_0);
        assert!(g.legal(target(OPP)) && g.legal(target(OPP_BENCH)));
        assert!(!g.legal(target(0)));
        g.act(target(target_slot));
        assert_eq!(g.damage(target_slot), 130);
        let other = if target_slot == OPP { OPP_BENCH } else { OPP };
        assert_eq!(g.damage(other), 0);
    }
}

/// P0's `attacker` swings into P1's damaged Gengar ex; returns the game after the attack.
fn ko_gengar_ex<'a>(attacker: SettledBoardSlot<'a>, opp_bench: &[SettledBoardSlot<'a>]) -> Game {
    let under = haunted();
    let mut opp = vec![hurt(mon(gengar_ex(), &under, &[]), 270)];
    opp.extend_from_slice(opp_bench);
    let mut g = game(&[attacker, basic("Litwick")], &opp).game();
    g.act(ATTACK_0);
    g
}

fn haunter_attacker() -> SettledBoardSlot<'static> {
    mon(
        printing("PFL", "55"),
        &[named("Gastly")],
        &[named("Darkness Energy")],
    )
}

fn mega_attacker() -> SettledBoardSlot<'static> {
    mon(mega_gengar(), &haunted(), &[named("Darkness Energy"); 2])
}

/// Finish Void Gale's mandatory Energy move (the attack resolves before any KO trigger),
/// resolve the KO coin (`None`: assert none is pending), then let P1 promote.
fn finish_ko(g: &mut Game, heads: Option<bool>) {
    while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == prizeline_core::Seat::P0 {
        let legal = g.legal_actions();
        g.act(legal[0]);
    }
    match heads {
        Some(heads) => {
            assert_eq!(g.state.phase(), Phase::AwaitChance);
            g.flip(heads);
        }
        None => assert_ne!(g.state.phase(), Phase::AwaitChance),
    }
    for _ in 0..8 {
        if g.state.phase() == Phase::AwaitChance {
            g.settle();
            continue;
        }
        if g.state.phase() != Phase::AwaitPrompt {
            break;
        }
        let legal = g.legal_actions();
        g.act(legal[0]);
    }
}

#[test]
fn fainting_spell_flips_on_attack_ko_and_heads_knocks_out_the_attacker() {
    for heads in [false, true] {
        let mut g = ko_gengar_ex(haunter_attacker(), &[basic("Litwick")]);
        finish_ko(&mut g, Some(heads));
        let v = g.view();
        assert_eq!(v.own_prizes_len, 4, "P0 takes two for the ex");
        assert_eq!(v.opp_prizes_len, if heads { 5 } else { 6 });
        let attacker_alive = v
            .board
            .iter()
            .flatten()
            .any(|s| s.root_def == Some(printing("PFL", "55").0));
        assert_eq!(attacker_alive, !heads);
    }
    // Counters placed by an attack are not attack damage: no flip at all.
    let dark = [named("Darkness Energy"); 2];
    let under = haunted();
    let mut g = game(
        &[mon(gengar_ex(), &under, &dark), basic("Litwick")],
        &[hurt(mon(gengar_ex(), &under, &[]), 160), basic("Litwick")],
    )
    .game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_ne!(g.state.phase(), Phase::AwaitChance);
    assert_eq!(g.view().own_prizes_len, 4);
}

#[test]
fn shadowy_concealment_cuts_one_prize_only_against_ex_attackers_and_never_stacks() {
    let mega_bench = || mon(mega_gengar(), &haunted(), &[]);
    // (attacker, Mega Gengar ex copies on P1's Bench, Prizes P0 should take).
    for (ex_attacker, copies, taken) in [
        (false, 0, 2),
        (false, 1, 2),
        (true, 0, 2),
        (true, 1, 1),
        (true, 2, 1),
    ] {
        let attacker = if ex_attacker {
            mega_attacker()
        } else {
            haunter_attacker()
        };
        let mut bench = vec![basic("Litwick")];
        bench.extend((0..copies).map(|_| mega_bench()));
        let mut g = ko_gengar_ex(attacker, &bench);
        finish_ko(&mut g, Some(false));
        assert_eq!(
            6 - g.view().own_prizes_len,
            taken,
            "ex={ex_attacker} copies={copies}"
        );
    }
    // Mega Gengar ex shields itself: an ex knocking it out takes two, not three.
    let mut g = game(
        &[mega_attacker(), basic("Litwick")],
        &[hurt(mega_bench(), 130), basic("Litwick")],
    )
    .game();
    g.act(ATTACK_0);
    finish_ko(&mut g, None);
    assert_eq!(g.view().own_prizes_len, 4);
}

#[test]
fn fainting_spell_ko_of_a_mega_attacker_is_not_attack_damage_so_three_prizes_go() {
    let mut g = ko_gengar_ex(mega_attacker(), &[basic("Litwick")]);
    finish_ko(&mut g, Some(true));
    assert_eq!(g.view().opp_prizes_len, 3);
}

#[test]
fn void_gale_hits_for_230_and_must_shift_one_energy_to_the_bench() {
    let energy = [
        named("Darkness Energy"),
        named("Darkness Energy"),
        named("Psychic Energy"),
    ];
    let under = haunted();
    let mut g = game(
        &[
            mon(mega_gengar(), &under, &energy),
            basic("Litwick"),
            basic("Scorbunny"),
        ],
        &[mon(mega_gengar(), &under, &[]), basic("Litwick")],
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    assert!(!g.legal(target(0)));
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.energy(OWN_BENCH + 1), [id("Psychic Energy")]);
    assert_eq!(g.energy(0), [id("Darkness Energy"); 2]);

    let mut g = game(
        &[mon(mega_gengar(), &under, &energy[..2])],
        &[mon(mega_gengar(), &under, &[]), basic("Litwick")],
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(
        g.energy(0),
        [id("Darkness Energy"); 2],
        "no Bench: nothing moves"
    );
}

#[test]
fn spreading_light_benches_up_to_three_lampent_from_the_deck() {
    let litwick = [named("Litwick")];
    let lampent = printing("PBL", "37");
    let mut pos = game(
        &[
            mon(lampent, &litwick, &[named("Psychic Energy")]),
            basic("Litwick"),
        ],
        &[mon(mega_gengar(), &haunted(), &[])],
    );
    pos.deck[0] = vec![named("Litwick"), lampent, lampent, lampent, lampent];
    let mut g = pos.game();
    let deck_before = g.view().own_deck_len;
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Litwick")));
    for _ in 0..3 {
        g.act(choose_card(lampent));
    }
    g.settle();
    assert_eq!(g.state.phase(), Phase::Main);
    let benched: Vec<_> = (OWN_BENCH..OWN_BENCH + 4).map(|s| g.slot_def(s)).collect();
    assert_eq!(
        benched,
        [
            Some(id("Litwick")),
            Some(lampent.0),
            Some(lampent.0),
            Some(lampent.0)
        ]
    );
    assert_eq!(g.view().own_deck_len, deck_before - 3);

    // Bench space caps the search: one free slot admits a single Lampent.
    let mut pos = game(
        &[
            mon(lampent, &litwick, &[named("Psychic Energy")]),
            basic("Litwick"),
            basic("Litwick"),
            basic("Litwick"),
            basic("Scorbunny"),
        ],
        &[mon(mega_gengar(), &haunted(), &[])],
    );
    pos.deck[0] = vec![lampent, lampent];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_card(lampent));
    g.settle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.slot_def(OWN_BENCH + 4), Some(lampent.0));
}

#[test]
fn binding_flame_stacks_from_the_bench_and_phantom_maze_counts_modified_retreat() {
    let psychic = [named("Psychic Energy"); 2];
    let lamp = lamp_line();
    let defender = || mon(mega_gengar(), &haunted(), &[]);
    // Mega Gengar ex prints Retreat 2; each Mega Chandelure ex in play adds one.
    for (bench_copies, expected) in [(0, 280), (1, 330)] {
        let mut own = vec![mon(mega_chandelure(), &lamp, &psychic)];
        own.extend((0..bench_copies).map(|_| mon(mega_chandelure(), &lamp, &[])));
        let mut g = game(&own, &[defender()]).game();
        assert_eq!(
            g.state.effective_retreat_cost(&g.spec, OPP),
            3 + bench_copies
        );
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    // Only the opposing Active is taxed, not friendly creatures or the opposing Bench.
    let g = game(
        &[
            mon(mega_chandelure(), &lamp, &[]),
            mon(mega_chandelure(), &lamp, &[]),
        ],
        &[defender(), defender()],
    )
    .game();
    assert_eq!(g.state.effective_retreat_cost(&g.spec, 0), 2);
    assert_eq!(g.state.effective_retreat_cost(&g.spec, OPP_BENCH), 2);
    assert_eq!(g.state.effective_retreat_cost(&g.spec, OPP), 4);
}

#[test]
fn alluring_light_draws_for_both_players_once_and_mind_ruler_scales_with_their_hand() {
    let chandelure = printing("TWM", "38");
    let fire = [named("Fire Energy")];
    let mut pos = game(
        &[mon(chandelure, &lamp_line(), &fire)],
        &[mon(mega_gengar(), &haunted(), &[])],
    );
    pos.hand[1] = vec![named("Litwick"); 3];
    let mut g = pos.game();
    let (own_deck, opp_deck) = (g.view().own_deck_len, g.view().opp_deck_len);
    g.act(Action::UseAbility { slot: 0 });
    g.settle();
    let v = g.view();
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (1, 4));
    assert_eq!(
        (v.own_deck_len, v.opp_deck_len),
        (own_deck - 1, opp_deck - 1)
    );
    assert!(!g.legal(Action::UseAbility { slot: 0 }));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    let mut g = game(
        &[mon(chandelure, &lamp_line(), &fire)],
        &[mon(mega_gengar(), &haunted(), &[])],
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0, "an empty opposing hand scores nothing");
}

#[test]
fn turbo_flare_hits_then_splits_up_to_three_basic_energy_across_the_bench() {
    let cinderace = printing("MEG", "28");
    let raboot = [printing("MEG", "27"), named("Scorbunny")];
    let mut pos = game(
        &[
            mon(cinderace, &raboot, &[named("Fire Energy")]),
            basic("Litwick"),
            basic("Scorbunny"),
        ],
        &[mon(mega_gengar(), &haunted(), &[])],
    );
    pos.deck[0] = vec![
        named("Fire Energy"),
        named("Darkness Energy"),
        printing("PBL", "37"),
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(!g.legal(choose_card(printing("PBL", "37"))));
    assert!(g.legal(Action::Done), "up to three: zero is allowed");
    for (energy, host) in [
        ("Fire Energy", OWN_BENCH),
        ("Darkness Energy", OWN_BENCH),
        ("Psychic Energy", OWN_BENCH + 1),
    ] {
        g.act(choose(energy));
        assert!(!g.legal(target(0)), "Active cannot receive");
        assert!(g.legal(target(OWN_BENCH)) && g.legal(target(OWN_BENCH + 1)));
        g.act(target(host));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(
        g.energy(OWN_BENCH),
        sorted(vec![id("Fire Energy"), id("Darkness Energy")])
    );
    assert_eq!(g.energy(OWN_BENCH + 1), [id("Psychic Energy")]);
    assert_eq!(g.energy(0), [id("Fire Energy")]);
}

#[test]
fn inviting_wink_may_bench_the_opponents_revealed_basics_on_evolution() {
    let ribombee = printing("JTG", "67");
    let evolve = Action::Evolve {
        def_id: ribombee.0,
        slot: 0,
    };
    let setup = || {
        let mut pos = game(
            &[basic("Lillie's Cutiefly")],
            &[mon(mega_gengar(), &haunted(), &[]), basic("Litwick")],
        );
        pos.hand[0] = vec![ribombee];
        pos.hand[1] = vec![
            named("Scorbunny"),
            printing("PBL", "37"),
            named("Litwick"),
            named("Psychic Energy"),
        ];
        pos.game()
    };
    // Declining leaves the opposing hand alone.
    let mut g = setup();
    g.act(evolve);
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(Action::ChooseCount { count: 0 });
    assert_eq!(g.view().opp_hand_len, 4);
    assert_eq!(g.slot_def(OPP_BENCH + 1), None);

    // Accepting: only Basic creatures qualify, any number may go.
    let mut g = setup();
    g.act(evolve);
    g.act(ACCEPT);
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose_card(printing("PBL", "37"))));
    assert!(!g.legal(choose("Psychic Energy")));
    g.act(choose("Scorbunny"));
    g.act(choose("Litwick"));
    // No Basic creature remains in the revealed hand, so the pick closes itself.
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.view().opp_hand_len, 2);
    let mut benched: Vec<_> = (OPP_BENCH + 1..OPP_BENCH + 3)
        .filter_map(|s| g.slot_def(s))
        .collect();
    benched.sort();
    assert_eq!(benched, sorted(vec![id("Scorbunny"), id("Litwick")]));
    assert_eq!(g.slot_def(0), Some(ribombee.0));

    // Accepting but choosing none is allowed.
    let mut g = setup();
    g.act(evolve);
    g.act(ACCEPT);
    g.act(Action::Done);
    assert_eq!(g.view().opp_hand_len, 4);
}

#[test]
fn memory_helix_borrows_benched_attacks_paid_by_mew_and_typed_as_mew() {
    let mew = printing("30C", "66");
    let haunter = printing("PFL", "55");
    let lamp = lamp_line();
    let latias_side = || [mon(mega_chandelure(), &lamp, &[])];
    // Mew ex (Psychic) borrows Haunter's one-Darkness 40: Mega Chandelure ex is weak to
    // Darkness, not Psychic, so the borrowed hit stays 40.
    let mut g = game(
        &[
            mon(mew, &[], &[named("Darkness Energy")]),
            mon(haunter, &[named("Gastly")], &[]),
        ],
        &latias_side(),
    )
    .game();
    assert!(!g.legal(ATTACK_0), "Mew's own attack needs Psychic");
    g.act(Action::Attack { attack_idx: 2 });
    assert_eq!(g.damage(OPP), 40);

    // The Bench creature's Energy does not pay for Mew.
    let g = game(
        &[
            mon(mew, &[], &[]),
            mon(haunter, &[named("Gastly")], &[named("Darkness Energy")]),
        ],
        &latias_side(),
    )
    .game();
    assert!(!g.legal(Action::Attack { attack_idx: 2 }));
}

#[test]
fn teleportation_burst_deals_30_then_may_switch_with_the_bench() {
    let mew = printing("30C", "66");
    let psychic = [named("Psychic Energy")];
    for swap in [false, true] {
        let mut g = game(
            &[mon(mew, &[], &psychic), basic("Litwick")],
            &[mon(mega_gengar(), &haunted(), &[])],
        )
        .game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30);
        g.act(Action::ChooseCount {
            count: u8::from(swap),
        });
        if swap {
            g.act(target(OWN_BENCH));
        }
        let active = g.view().board[0].as_ref().unwrap().root_def;
        assert_eq!(active, Some(if swap { id("Litwick") } else { mew.0 }));
    }
    // Alone, there is no switch prompt.
    let mut g = game(
        &[mon(mew, &[], &psychic)],
        &[mon(mega_gengar(), &haunted(), &[])],
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.state.phase(), Phase::Main);
}
