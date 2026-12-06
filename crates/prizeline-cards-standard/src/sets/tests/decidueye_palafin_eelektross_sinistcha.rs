//! Card behavior tests for the `decidueye_palafin_eelektross_sinistcha` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::StandardCardEntry;
use crate::author::cost_c;
use crate::test_harness::*;
use crate::{PrintingId, compile_standard_card_pool, resolve_printing};
use prizeline_core::{Action, Seat, SettledBoardSlot, Stage, active_slot};
use prizeline_core::{COND_PARALYZED, Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SFA", "3"),
    ("POR", "11"),
    ("POR", "7"),
    ("POR", "8"),
    ("POR", "9"),
    ("TWM", "59"),
    ("CRI", "27"),
    ("CRI", "28"),
    ("DLR", "4"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

const TANK: &str = "Mega Kangaskhan ex";
const GRASS: &str = "Grass Energy";
const LIGHTNING: &str = "Lightning Energy";
const WATER: &str = "Water Energy";

// Each side has a second copy of its Active on the Bench without attachments.
fn new_game(active: [&str; 2], attached: [&[&str]; 2], hands: [&[&str]; 2]) -> Game {
    let energy = attached.map(cards);
    let under = active.map(|name| match name {
        "Dartrix" => cards(&["Rowlet"]),
        "Spewpa" => cards(&["Scatterbug"]),
        "Vivillon" => cards(&["Spewpa", "Scatterbug"]),
        "Flaaffy" => cards(&["Mareep"]),
        _ => Vec::new(),
    });
    let mut board = empty_board();
    for (i, seat) in [Seat::P0, Seat::P1].into_iter().enumerate() {
        let slot = active_slot(seat);
        board[slot] = SettledBoardSlot {
            root: Some(card(active[i])),
            under_evolutions: &under[i],
            turn_entered: 1,
            ..Default::default()
        };
        board[slot + 1] = board[slot];
        board[slot].attached_energy = &energy[i];
    }
    let mut pos = Position::on(board);
    pos.run_seed = 1;
    pos.hand = hands.map(cards);
    pos.game()
}

#[test]
fn verified_printings_compile_with_their_stats_lineages_and_attack_costs() {
    use Element::{Fighting, Fire, Grass, Lightning, Water};
    let pool = compile_standard_card_pool().unwrap();
    let grass = EnergyCost::single(Grass, 1, 0);
    let water = EnergyCost::single(Water, 1, 0);
    let lc = EnergyCost::single(Lightning, 1, 1);
    let cases = [
        (
            "SFA",
            "3",
            "Rowlet",
            70,
            Grass,
            Fire,
            1,
            Stage::Basic,
            None,
            vec![cost_c(1), grass],
        ),
        (
            "POR",
            "11",
            "Dartrix",
            100,
            Grass,
            Fire,
            2,
            Stage::Stage1,
            Some("Rowlet"),
            vec![grass, cost_c(3)],
        ),
        (
            "POR",
            "7",
            "Scatterbug",
            40,
            Grass,
            Fire,
            1,
            Stage::Basic,
            None,
            vec![grass],
        ),
        (
            "POR",
            "8",
            "Spewpa",
            80,
            Grass,
            Fire,
            3,
            Stage::Stage1,
            Some("Scatterbug"),
            vec![grass],
        ),
        (
            "POR",
            "9",
            "Vivillon",
            120,
            Grass,
            Fire,
            1,
            Stage::Stage2,
            Some("Spewpa"),
            vec![grass],
        ),
        (
            "TWM",
            "59",
            "Finizen",
            70,
            Water,
            Lightning,
            1,
            Stage::Basic,
            None,
            vec![water],
        ),
        (
            "CRI",
            "27",
            "Mareep",
            70,
            Lightning,
            Fighting,
            2,
            Stage::Basic,
            None,
            vec![lc],
        ),
        (
            "CRI",
            "28",
            "Flaaffy",
            90,
            Lightning,
            Fighting,
            2,
            Stage::Stage1,
            Some("Mareep"),
            vec![lc],
        ),
        (
            "DLR",
            "4",
            "Cacnea",
            70,
            Grass,
            Fire,
            2,
            Stage::Basic,
            None,
            vec![cost_c(1)],
        ),
    ];
    assert_eq!(entries().len(), cases.len());
    for (set, number, name, hp, element, weakness, retreat, stage, base, costs) in cases {
        let index = resolve_printing(&PrintingId::new(set, number)).unwrap();
        let entry = entries()
            .iter()
            .find(|e| (e.canonical_set, e.canonical_number) == (set, number))
            .unwrap();
        assert_eq!(entry.canonical_name, name);
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!("https://limitlesstcg.com/cards/{set}/{number}")
        );
        let def = &pool.card_defs[index];
        assert_eq!(
            (
                def.hp,
                def.element,
                def.weakness,
                def.resistance,
                def.retreat_cost
            ),
            (hp, element, Some(weakness), None, retreat)
        );
        assert_eq!(
            (def.stage, def.evolves_from_species),
            (
                Some(stage),
                base.map(|n| pool.card_defs[id(n).0 as usize].species_id)
            )
        );
        assert_eq!(
            (
                def.prize_value,
                def.has_rule_box,
                def.trait_mask,
                def.is_tera
            ),
            (1, false, 0, false)
        );
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| a.cost)
                .collect::<Vec<_>>(),
            costs
        );
        assert_eq!(def.ability.is_some(), name == "Vivillon");
    }
}

#[test]
fn draw_and_plain_attacks_use_the_printed_attack_slots() {
    let mut game = new_game(["Rowlet", TANK], [&[WATER], &[]], [&[]; 2]);
    assert!(!game.legal(Action::Attack { attack_idx: 1 }));
    game.act(Action::Attack { attack_idx: 0 });
    assert_eq!(game.view().own_hand, vec![id("Psychic Energy")]);
    assert_eq!(game.damage(OPP), 0);
    for (name, index, damage) in [("Rowlet", 1, 10), ("Dartrix", 0, 20), ("Scatterbug", 0, 20)] {
        let mut game = new_game([name, TANK], [&[GRASS], &[]], [&[]; 2]);
        game.act(Action::Attack { attack_idx: index });
        assert_eq!(game.damage(OPP), damage, "{name}");
    }
}

#[test]
fn feather_shot_hits_one_target_before_discarding_all_attached_energy() {
    for (defender, target, expected) in [
        ("Cornerstone Mask Ogerpon ex", OPP, 180),
        ("Cornerstone Mask Ogerpon ex", OPP + 1, 0),
        (TANK, OPP + 1, 90),
    ] {
        let mut game = new_game(
            ["Dartrix", defender],
            [&[GRASS, WATER, "Neo Upper Energy"], &[]],
            [&[]; 2],
        );
        game.act(Action::Attack { attack_idx: 1 });
        assert!(game.view().own_discard.is_empty());
        game.act(Action::ChooseSlot { slot: target as u8 });
        assert_eq!(game.damage(target), expected);
        assert_eq!(game.damage(if target == OPP { OPP + 1 } else { OPP }), 0);
        assert!(
            game.view().board[0]
                .as_ref()
                .unwrap()
                .attached_energy
                .is_empty()
        );
        assert_eq!(game.view().own_discard.len(), 3);
    }
}

#[test]
fn hide_blocks_both_attack_damage_and_paralysis_only_on_heads() {
    for heads in [false, true] {
        let mut game = new_game(
            ["Spewpa", "Mareep"],
            [&[GRASS], &[LIGHTNING, WATER]],
            [&[]; 2],
        );
        game.act(Action::Attack { attack_idx: 0 });
        game.chance(u16::from(heads));
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(0), if heads { 0 } else { 20 });
        game.chance(1);
        let view = game.view();
        assert_eq!(
            view.board[0].as_ref().unwrap().special_conditions & COND_PARALYZED != 0,
            !heads
        );
    }
}

#[test]
fn grand_wing_requires_a_hand_and_each_copy_may_use_it_once() {
    let use_active = Action::UseAbility { slot: 0 };
    let use_bench = Action::UseAbility { slot: 1 };
    let empty = new_game(["Vivillon", TANK], [&[]; 2], [&[]; 2]);
    assert!(!empty.legal(use_active));
    let mut game = new_game(["Vivillon", TANK], [&[]; 2], [&[], &["Switch", GRASS]]);
    game.act(use_active);
    game.chance(0);
    let opponent = game.state.player_view(&game.spec, Seat::P1);
    assert_eq!(opponent.own_hand, vec![id("Psychic Energy"); 4]);
    let mut bottom = vec![id("Switch"), id(GRASS)];
    bottom.sort();
    assert!(
        opponent
            .own_deck_known_bottom_groups
            .iter()
            .any(|(_, len, defs)| *len == 2 && defs == &bottom)
    );
    assert!(!game.legal(use_active));
    assert!(game.legal(use_bench));
}

#[test]
fn blow_through_checks_the_stadium_and_knock_away_flips_for_one_hit() {
    for stadium in [false, true] {
        let mut game = new_game(
            ["Vivillon", TANK],
            [&[GRASS], &[]],
            [&["Forest of Vitality"], &[]],
        );
        if stadium {
            game.act(Action::PlayTrainer {
                def_id: id("Forest of Vitality"),
            });
        }
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), if stadium { 120 } else { 60 });
    }
    for (outcome, damage) in [(0, 10), (1, 20)] {
        let mut game = new_game(["Cacnea", TANK], [&[WATER], &[]], [&[]; 2]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), 0);
        game.chance(outcome);
        assert_eq!(game.damage(OPP), damage);
    }
}

#[test]
fn thunder_wave_flips_after_damage_and_only_heads_paralyzes() {
    for (outcome, condition) in [(0, 0), (1, COND_PARALYZED)] {
        let mut game = new_game(["Mareep", TANK], [&[LIGHTNING, WATER], &[]], [&[]; 2]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), 20);
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions,
            0
        );
        game.chance(outcome);
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions,
            condition
        );
    }
}

#[test]
fn aqua_slash_and_disconnect_expire_on_the_printed_turns() {
    let attack = Action::Attack { attack_idx: 0 };
    let mut game = new_game(["Finizen", TANK], [&[WATER], &[]], [&[]; 2]);
    game.act(attack);
    assert_eq!(game.damage(OPP), 30);
    game.act(Action::EndTurn);
    assert!(!game.legal(attack));
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(game.legal(attack));

    let mut game = new_game(
        ["Flaaffy", TANK],
        [&[LIGHTNING, GRASS], &[]],
        [&[], &["Switch", WATER]],
    );
    game.act(attack);
    assert_eq!(game.damage(OPP), 40);
    let item = Action::PlayTrainer {
        def_id: id("Switch"),
    };
    assert!(!game.legal(item));
    assert!(game.legal(Action::AttachEnergy {
        def_id: id(WATER),
        slot: OPP as u8
    }));
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(game.legal(item));
}
