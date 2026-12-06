//! Card behavior tests for the `colorless_water_tail` card family (printings span several sets).

use crate::author::cost_c;
use crate::test_harness::*;
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::{Action, COND_CONFUSED, Phase, Stage};
use prizeline_core::{COND_BURNED, Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("CRI", "73"),
    ("TWM", "123"),
    ("SSP", "145"),
    ("SSP", "146"),
    ("SSP", "147"),
    ("SSP", "75"),
    ("SFA", "47"),
    ("POR", "19"),
    ("ASC", "84"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("CRI", "105", "CRI", "73"),
    alias("CRI", "119", "CRI", "73"),
    alias("SSP", "212", "SSP", "145"),
    alias("SSP", "227", "SSP", "147"),
];

#[test]
fn verified_printings_stats_costs_and_evolution_links() {
    use Element::{Colorless, Darkness, Dragon, Fighting, Fire, Grass, Metal, Psychic, Water};
    assert_shard_verified(entries(), PRINTING_ALIASES);
    let pool = crate::compile_standard_card_pool().unwrap();
    let expected = [
        (
            "Cinccino ex",
            Stage::Stage1,
            Some("Minccino"),
            Colorless,
            240,
            Some(Fighting),
            None,
            1,
            2,
            cost_c(1),
        ),
        (
            "Heatran",
            Stage::Basic,
            None,
            Metal,
            140,
            Some(Fire),
            Some(Grass),
            4,
            1,
            EnergyCost::single(Metal, 1, 2),
        ),
        (
            "Slakoth",
            Stage::Basic,
            None,
            Colorless,
            60,
            Some(Fighting),
            None,
            2,
            1,
            cost_c(1),
        ),
        (
            "Vigoroth",
            Stage::Stage1,
            Some("Slakoth"),
            Colorless,
            90,
            Some(Fighting),
            None,
            2,
            1,
            cost_c(2),
        ),
        (
            "Slaking ex",
            Stage::Stage2,
            Some("Vigoroth"),
            Colorless,
            340,
            Some(Fighting),
            None,
            4,
            2,
            cost_c(2),
        ),
        (
            "Smoochum",
            Stage::Basic,
            None,
            Psychic,
            30,
            Some(Darkness),
            Some(Fighting),
            0,
            1,
            cost_c(0),
        ),
        (
            "Kyurem",
            Stage::Basic,
            None,
            Dragon,
            130,
            None,
            None,
            2,
            1,
            EnergyCost::dual(Water, 2, Metal, 2, 1),
        ),
        (
            "Dewgong",
            Stage::Stage1,
            Some("Seel"),
            Water,
            130,
            Some(Element::Lightning),
            None,
            2,
            1,
            EnergyCost::single(Water, 2, 0),
        ),
        (
            "Azumarill ex",
            Stage::Stage1,
            Some("Marill"),
            Psychic,
            270,
            Some(Metal),
            None,
            2,
            2,
            cost_c(3),
        ),
    ];
    assert_eq!(entries().len(), expected.len());
    for (name, stage, parent, element, hp, weak, resist, retreat, prizes, cost) in expected {
        let def = &pool.card_defs[usize::from(id(name).0)];
        assert_eq!(def.stage, Some(stage), "{name}");
        assert_eq!(
            def.evolves_from_species,
            parent.map(|p| pool.card_defs[usize::from(id(p).0)].species_id)
        );
        assert_eq!(
            (
                def.element,
                def.hp,
                def.weakness,
                def.resistance,
                def.retreat_cost
            ),
            (element, hp, weak, resist, retreat),
            "{name}"
        );
        assert_eq!(
            (
                def.prize_value,
                def.has_rule_box,
                def.trait_mask,
                def.is_tera,
                def.is_ace_spec
            ),
            (prizes, prizes == 2, 0, false, false),
            "{name}"
        );
        assert_eq!(def.attacks[0].unwrap().cost, cost, "{name}");
        assert!(def.attacks[1].is_none());
    }
    for (set, variant, base) in [
        ("CRI", "105", "73"),
        ("CRI", "119", "73"),
        ("SSP", "212", "145"),
        ("SSP", "227", "147"),
    ] {
        assert_eq!(pid(set, variant), pid(set, base));
    }
    // The name-based condition in Plasma Bane covers every printing in this pool.
    for entry in crate::all_standard_cards() {
        assert_eq!(
            entry.canonical_name.contains("Colress"),
            entry.canonical_name == "Colress's Tenacity"
        );
    }
}

#[test]
fn cinccino_counts_energy_units_and_its_coin_prevents_only_damage() {
    let energy = [card("Ignition Energy")];
    let mut pos = Position::on(board_with("Minccino", "Mega Kangaskhan ex"));
    pos.board[0].attached_energy = &energy;
    pos.hand[0].push(by_printing("CRI", "119"));
    let mut game = pos.game();
    game.act(Action::Evolve {
        def_id: id("Cinccino ex"),
        slot: 0,
    });
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 120);

    let psychic = [card("Psychic Energy"); 2];
    let mut pos = Position::on(board_with("Munkidori", "Cinccino ex"));
    let minccino = [card("Minccino")];
    pos.board[OPP].under_evolutions = &minccino;
    pos.board[0].attached_energy = &psychic;
    for heads in [true, false] {
        let mut game = pos.game();
        game.act(ATTACK_0);
        game.flip(heads);
        assert_eq!(game.damage(OPP), if heads { 0 } else { 60 });
        assert_eq!(game.slot(OPP).special_conditions, COND_CONFUSED);
    }
}

#[test]
fn heatran_discards_all_metal_providers_and_keeps_off_type_energy() {
    let energy = cards(&[
        "Metal Energy",
        "Prism Energy",
        "Fire Energy",
        "Metal Energy",
    ]);
    let mut pos = Position::on(board_with("Heatran", "Mega Kangaskhan ex"));
    pos.board[0].attached_energy = &energy;
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 150);
    assert_eq!(game.energy(0), [id("Fire Energy")]);
    assert_eq!(
        sorted(game.view().own_discard),
        sorted(vec![
            id("Metal Energy"),
            id("Metal Energy"),
            id("Prism Energy")
        ])
    );
    let fire = [card("Fire Energy"); 3];
    pos.board[0].attached_energy = &fire;
    assert!(!pos.game().legal(ATTACK_0));
}

#[test]
fn heatran_burns_the_attacker_even_on_a_knockout() {
    let energy = [card("Water Energy"); 2];
    for initial_damage in [0, 90] {
        let mut pos = Position::on(board_with("Vigoroth", "Heatran"));
        let slakoth = [card("Slakoth")];
        pos.board[0].under_evolutions = &slakoth;
        pos.board[0].attached_energy = &energy;
        pos.board[OPP].damage = initial_damage;
        pos.board[OPP_BENCH] = basic("Slakoth");
        let mut game = pos.game();
        game.act(ATTACK_0);
        assert_ne!(game.slot(0).special_conditions & COND_BURNED, 0);
        if initial_damage == 0 {
            game.flip(false);
            assert_eq!(game.damage(0), 20);
            assert_eq!(game.damage(OPP), 50);
        } else {
            assert!(game.view().opp_discard.contains(&id("Heatran")));
        }
    }
}

#[test]
fn slakoth_heals_and_locks_its_own_retreat_until_after_the_next_own_turn() {
    let energy = [card("Water Energy"); 2];
    let mut pos = Position::on(board_with("Slakoth", "Heatran"));
    pos.board[0].attached_energy = &energy;
    pos.board[1] = basic("Smoochum");
    pos.hand[0] = cards(&["Vigoroth", "Slaking ex"]);
    let cape = [card("Hero's Cape")];
    pos.board[0].attached_tools = &cape;
    let retreat = Action::Retreat { bench_slot: 1 };
    for initial_damage in [0u16, 50, 80] {
        pos.board[0].damage = initial_damage;
        let mut game = pos.game();
        assert!(game.legal(retreat));
        game.act(ATTACK_0);
        assert_eq!(game.damage(0), initial_damage.saturating_sub(60));
        assert_eq!(game.damage(OPP), 0);
        game.act(Action::EndTurn);
        assert!(!game.legal(retreat));
        let mut evolved = game.fork();
        assert!(!evolved.legal(Action::Evolve {
            def_id: id("Slaking ex"),
            slot: 0
        }));
        evolved.act(Action::Evolve {
            def_id: id("Vigoroth"),
            slot: 0,
        });
        assert!(evolved.legal(retreat));
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        assert!(game.legal(retreat));
    }
}

#[test]
fn slaking_checks_the_opponents_entire_board_and_discards_one_chosen_energy() {
    let energy = cards(&["Metal Energy", "Water Energy"]);
    let mut pos = Position::on(board_with("Vigoroth", "Kyurem"));
    let slakoth = [card("Slakoth")];
    pos.board[0].under_evolutions = &slakoth;
    pos.board[0].attached_energy = &energy;
    pos.board[1] = basic("Cinccino ex");
    pos.hand[0].push(by_printing("SSP", "227"));
    let evolve = Action::Evolve {
        def_id: id("Slaking ex"),
        slot: 0,
    };
    let mut game = pos.game();
    game.act(evolve);
    assert!(!game.legal(ATTACK_0));
    pos.stadium = Some((card("Team Rocket's Watchtower"), prizeline_core::Seat::P1));
    let mut game = pos.game();
    game.act(evolve);
    assert!(
        game.legal(ATTACK_0),
        "suppressing Born to Slack lifts the restriction"
    );
    pos.stadium = None;
    pos.board[OPP_BENCH] = basic("Mega Kangaskhan ex");
    let mut game = pos.game();
    game.act(evolve);
    assert!(game.legal(ATTACK_0));
    pos.board.swap(OPP, OPP_BENCH);
    let mut game = pos.game();
    game.act(evolve);
    game.act(ATTACK_0);
    assert!(!game.legal(Action::Done));
    game.act(choose("Metal Energy"));
    assert_eq!(game.damage(OPP), 280);
    assert_eq!(game.energy(0), [id("Water Energy")]);
    assert_eq!(game.view().own_discard, [id("Metal Energy")]);
}

#[test]
fn smoochum_commits_zero_one_or_two_basic_psychic_to_one_benched_target() {
    let mut pos = Position::on(board_with("Smoochum", "Kyurem"));
    pos.board[1] = basic("Heatran");
    pos.board[2] = basic("Slakoth");
    pos.deck[0] = cards(&[
        "Metal Energy",
        "Prism Energy",
        "Psychic Energy",
        "Psychic Energy",
    ]);
    pos.filler = card("Fire Energy");
    for n in 0..=2 {
        let mut game = pos.game();
        let before = game.view().own_deck_len;
        game.act(ATTACK_0);
        for i in 0..2 {
            assert!(!game.legal(choose("Metal Energy")));
            assert!(!game.legal(choose("Prism Energy")));
            game.act(if i < n {
                choose("Psychic Energy")
            } else {
                Action::Done
            });
        }
        if n > 0 {
            assert_eq!(game.legal_actions(), [target(1), target(2)]);
            game.act(target(2));
        }
        game.shuffle();
        assert_eq!(game.view().own_deck_len as usize, before as usize - n);
        assert_eq!(game.energy(2), vec![id("Psychic Energy"); n]);
        assert!(game.energy(0).is_empty() && game.energy(1).is_empty());
    }
    pos.board[1..=2].fill(Default::default());
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.state.phase(), Phase::AwaitChance);
    game.shuffle();
    assert!(game.energy(0).is_empty());
}

#[test]
fn kyurem_requires_the_right_discard_or_full_cost_and_hits_distinct_targets() {
    let water = card("Water Energy");
    let metal = card("Metal Energy");
    let full = [water, water, metal, metal, card("Fire Energy")];
    let mut pos = Position::on(board_with("Kyurem", "Mega Kangaskhan ex"));
    pos.board[0].attached_energy = &full[..1];
    pos.discard[0].push(card("Colress's Tenacity"));
    pos.hand[1].push(card("Colress's Tenacity"));
    pos.discard[1].push(card("Boss's Orders"));
    assert!(!pos.game().legal(ATTACK_0));
    pos.discard[1].push(by_printing("SFA", "87"));
    pos.board[0].attached_energy = &[];
    assert!(!pos.game().legal(ATTACK_0));
    pos.board[0].attached_energy = &full[..1];
    let mut game = pos.game();
    game.act(ATTACK_0);
    game.act(target(OPP));
    assert_eq!(game.damage(OPP), 110);
    assert!(game.energy(0).is_empty());

    pos.discard[1].clear();
    pos.board[0].attached_energy = &full[..4];
    assert!(!pos.game().legal(ATTACK_0));
    let wrong = [water, water, water, water, metal];
    pos.board[0].attached_energy = &wrong;
    assert!(!pos.game().legal(ATTACK_0));
    pos.board[0].attached_energy = &full;
    pos.board[OPP_BENCH] = basic("Heatran");
    pos.board[OPP_BENCH + 1] = basic("Dragapult ex");
    pos.board[OPP_BENCH + 2] = basic("Kyurem");
    let mut game = pos.game();
    game.act(ATTACK_0);
    for slot in [OPP_BENCH, OPP_BENCH + 1] {
        game.act(target(slot));
        assert!(!game.legal(target(slot)) && !game.legal(Action::Done));
    }
    game.act(target(OPP));
    assert_eq!(game.damage(OPP), 110);
    assert_eq!(game.damage(OPP_BENCH), 110);
    assert_eq!(game.damage(OPP_BENCH + 1), 0, "Tera Bench protection");
    assert_eq!(game.damage(OPP_BENCH + 2), 0, "unchosen");
    assert_eq!(
        game.damage(0),
        0,
        "benched Heatran cannot burn the attacker"
    );
    assert!(game.energy(0).is_empty());
    assert_eq!(game.view().own_discard.len(), 1 + full.len());
}
