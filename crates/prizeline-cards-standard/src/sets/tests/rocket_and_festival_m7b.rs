//! Card behavior tests for the `rocket_and_festival_m7b` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::StandardCardEntry;
use crate::author::cost_c;
use crate::test_harness::*;
use crate::{PrintingId, compile_standard_card_pool, resolve_printing};
use prizeline_core::{Action, Seat, SettledBoardSlot};
use prizeline_core::{Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("DRI", "182"),
    ("TWM", "15"),
    ("POR", "77"),
    ("DLR", "101"),
    ("SCR", "136"),
    ("JTG", "156"),
    ("WHT", "45"),
    ("PFL", "25"),
    ("DRI", "178"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Turn-3 P0 Main with a three-card deck and two shared non-filler prizes; the
/// opponent's Stadium (if any) is set as `Some((card, Seat::P1))`.
fn position(active: &str, opponent: &str) -> Position<'static> {
    let mut pos = Position::new(card(active), card(opponent));
    pos.deck[0] = vec![
        card("Water Energy"),
        card("Grass Energy"),
        card("Psychic Energy"),
    ];
    pos.prizes = [0, 1].map(|_| vec![card("Grookey"), card("Smoliv")]);
    pos
}

#[test]
fn printings_are_verified_and_resolve_to_the_existing_evolution_bases() {
    let pool = compile_standard_card_pool().unwrap();
    for entry in entries() {
        let id = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap();
        assert_eq!(card(entry.canonical_name).0, pool.card_defs[id].id);
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
    }
    let def = |name| &pool.card_defs[usize::from(card(name).0.0)];
    for (evolved, base) in [
        ("Thwackey", "Grookey"),
        ("Mamoswine", "Piloswine"),
        ("Jellicent ex", "Frillish"),
    ] {
        assert_eq!(
            def(evolved).evolves_from_species,
            Some(def(base).species_id)
        );
    }
    assert!(def("Grand Tree").is_ace_spec);
    assert!(def("Jellicent ex").has_rule_box);
    assert_eq!(def("Jellicent ex").prize_value, 2);
}

#[test]
fn rocket_energy_restricts_attachment_and_shares_two_units() {
    use Element::{Darkness, Psychic, Water};
    let mut pos = position("Team Rocket's Chingling", "Grookey");
    pos.board[1] = slot("Frillish", &[]);
    let energy = card("Team Rocket's Energy");
    pos.hand[0].push(energy);
    let attach = |slot| Action::AttachEnergy {
        def_id: energy.0,
        slot,
    };
    let mut game = pos.game();
    assert!(!game.legal(attach(1)));
    game.act(attach(0));
    let pool = game.state.attached_energy_pool(&game.spec, 0);
    for cost in [
        EnergyCost::dual(Psychic, 1, Darkness, 1, 0),
        EnergyCost::single(Darkness, 2, 0),
        EnergyCost::single(Psychic, 2, 0),
        cost_c(2),
    ] {
        assert!(cost.is_satisfied_by_pool(&pool));
    }
    for cost in [
        cost_c(3),
        EnergyCost::single(Water, 1, 0),
        EnergyCost::dual(Darkness, 1, Psychic, 1, 1),
    ] {
        assert!(!cost.is_satisfied_by_pool(&pool));
    }
}

#[test]
fn thwackey_tutor_requires_a_working_festival_active_and_is_once_per_copy() {
    let mut pos = position("Grookey", "Grookey");
    pos.board[1] = slot("Thwackey", &[]);
    pos.board[2] = slot("Thwackey", &[]);
    pos.board[3] = slot("Dipplin", &[]);
    let first = Action::UseAbility { slot: 1 };
    let second = Action::UseAbility { slot: 2 };
    assert!(!pos.game().legal(first));
    pos.board[0] = slot("Seaking", &[]);
    pos.board[OPP] = slot("Flutter Mane", &[]);
    assert!(!pos.game().legal(first));
    pos.board[OPP] = slot("Grookey", &[]);
    let mut game = pos.game();
    game.act(first);
    assert!(!game.legal(Action::Done));
    game.act(choose("Psychic Energy"));
    game.shuffle();
    assert_eq!(game.view().own_hand, [card("Psychic Energy").0]);
    assert!(
        game.state
            .player_view(&game.spec, Seat::P1)
            .opp_revealed_hand
            .is_empty()
    );
    assert!(!game.legal(first));
    assert!(game.legal(second));
    pos.deck[0].clear();
    assert!(!pos.game().legal(first));
}

#[test]
fn lumiose_benches_only_a_basic_and_ends_the_searchers_turn_even_on_a_miss() {
    let mut pos = position("Grookey", "Frillish");
    pos.stadium = Some((card("Lumiose City"), Seat::P1));
    pos.deck[0] = vec![card("Smoliv"), card("Thwackey")];
    for recruit in [false, true] {
        let mut game = pos.game();
        game.act(STADIUM_ACTION);
        assert!(!game.legal(choose("Thwackey")));
        game.act(if recruit {
            choose("Smoliv")
        } else {
            Action::Done
        });
        game.shuffle();
        let view = game.view();
        assert_eq!(view.active_seat, Seat::P1);
        assert_eq!(
            view.board[1].as_ref().and_then(|s| s.root_def),
            recruit.then(|| card("Smoliv").0)
        );
        assert_eq!(view.own_deck_len, 2 - u8::from(recruit));
        assert!(game.legal(STADIUM_ACTION));
    }
    pos.board[1..=5].fill(slot("Smoliv", &[]));
    assert!(!pos.game().legal(STADIUM_ACTION));
}

#[test]
fn rice_ball_counts_only_prior_copies_and_never_heals_the_bench() {
    let rice = card("Tasty Rice Ball");
    let mut pos = position("Mamoswine", "Grookey");
    pos.board[1] = slot("Thwackey", &[]);
    pos.board[1].damage = 40;
    pos.hand[0] = vec![rice; 2];
    assert!(!pos.game().legal(play("Tasty Rice Ball")));
    pos.board[0].damage = 100;
    for (prior, remaining) in [(0, 70), (1, 40), (2, 10), (3, 0)] {
        pos.discard[0] = vec![rice; prior];
        pos.hand[0] = vec![rice; (4 - prior).min(2)];
        let mut game = pos.game();
        game.act(play("Tasty Rice Ball"));
        assert_eq!(game.damage(0), remaining);
        assert_eq!(game.damage(1), 40);
        assert_eq!(
            game.view()
                .own_discard
                .iter()
                .filter(|&&d| d == rice.0)
                .count(),
            prior + 1
        );
    }
}

#[test]
fn grand_tree_searches_one_eligible_lineage_and_allows_stopping_at_either_stage() {
    let mut pos = position("Swinub", "Grookey");
    pos.board[1] = slot("Swinub", &[]);
    pos.board[1].turn_entered = 3;
    pos.stadium = Some((card("Grand Tree"), Seat::P1));
    pos.deck[0] = vec![card("Piloswine"), card("Mamoswine"), card("Thwackey")];
    for depth in 0..=2 {
        let mut game = pos.game();
        game.act(STADIUM_ACTION);
        assert!(!game.legal(choose("Thwackey")));
        assert!(!game.legal(choose("Mamoswine")));
        if depth > 0 {
            game.act(choose("Piloswine"));
            assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 0 }]);
            game.act(Action::ChooseSlot { slot: 0 });
        }
        game.act(if depth == 2 {
            choose("Mamoswine")
        } else {
            Action::Done
        });
        game.shuffle();
        let view = game.view();
        assert_eq!(
            view.board[0].as_ref().unwrap().root_def,
            Some(card(["Swinub", "Piloswine", "Mamoswine"][depth]).0)
        );
        assert_eq!(
            view.board[0].as_ref().unwrap().under_evolutions.len(),
            depth
        );
        assert_eq!(
            view.board[1].as_ref().unwrap().root_def,
            Some(card("Swinub").0)
        );
        assert!(!game.legal(STADIUM_ACTION));
    }
    pos.board[0].turn_entered = 3;
    assert!(!pos.game().legal(STADIUM_ACTION));
    pos.turn = 1;
    pos.board[0].turn_entered = 0;
    pos.board[1] = SettledBoardSlot::default();
    assert!(!pos.game().legal(STADIUM_ACTION));
}

#[test]
fn ticket_splits_known_old_prizes_between_short_deck_and_new_prizes_privately() {
    let mut pos = position("Seaking", "Grookey");
    pos.board[1] = slot("Thwackey", &[]);
    pos.deck[0] = vec![card("Redeemable Ticket"), card("Water Energy")];
    let mut game = pos.game();
    game.act(Action::UseAbility { slot: 1 });
    game.act(choose("Redeemable Ticket"));
    game.shuffle();
    assert_eq!(
        game.view().own_deck_known_multiset,
        [card("Water Energy").0]
    );
    game.act(play("Redeemable Ticket"));
    game.shuffle();
    let view = game.view();
    assert_eq!((view.own_deck_len, view.own_prizes_len), (1, 2));
    assert_eq!(view.active_seat, Seat::P0);
    // Under B', cross-pile split groups are dissolved symmetrically while single-pile
    // prize knowledge for the formerly-known short deck remains intact.
    assert_eq!(
        view.known_prize_groups[0],
        vec![(0, 1, vec![card("Water Energy").0])]
    );
    assert!(view.own_deck_known_multiset.is_empty());
    let opponent = game.state.player_view(&game.spec, Seat::P1);
    assert!(opponent.known_prizes[0].is_empty() && opponent.known_prize_groups[0].is_empty());
}

#[test]
fn jellicent_lock_follows_the_active_and_power_press_counts_surplus_units() {
    let mut pos = position("Grookey", "Jellicent ex");
    pos.hand[0] = vec![
        card("Redeemable Ticket"),
        card("Hero's Cape"),
        card("Grand Tree"),
    ];
    let tool = Action::AttachTool {
        def_id: card("Hero's Cape").0,
        slot: 0,
    };
    let game = pos.game();
    assert!(!game.legal(play("Redeemable Ticket")));
    assert!(!game.legal(tool));
    assert!(game.legal(play("Grand Tree")));
    pos.board.swap(OPP, OPP + 1);
    pos.board[OPP] = slot("Mamoswine", &[]);
    let game = pos.game();
    assert!(game.legal(play("Redeemable Ticket")) && game.legal(tool));
    let psychic = card("Psychic Energy");
    for (energy, damage) in [
        (vec![psychic; 2], 80),
        (vec![psychic; 3], 80),
        (vec![psychic, card("Ignition Energy")], 160),
    ] {
        let mut pos = position("Jellicent ex", "Mamoswine");
        pos.board[0].attached_energy = &energy;
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), damage);
    }
}

#[test]
fn mamoswine_wreck_checks_the_stadium_before_discarding_it() {
    let energy = [card("Ignition Energy")];
    let mut pos = position("Mamoswine", "Jellicent ex");
    pos.board[0].attached_energy = &energy;
    for stadium in [None, Some(card("Grand Tree"))] {
        pos.stadium = stadium.map(|c| (c, Seat::P1));
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), if stadium.is_some() { 240 } else { 120 });
        assert!(game.view().stadium.is_none());
        assert_eq!(
            game.view().opp_discard.contains(&card("Grand Tree").0),
            stadium.is_some()
        );
    }
}

#[test]
fn blizzard_edge_spends_two_units_with_one_multi_unit_card_or_two_singles() {
    let water = card("Water Energy");
    let ignition = card("Ignition Energy");
    for (energy, payment, left) in [
        (vec![water, ignition], vec![ignition], vec![water.0]),
        (vec![water; 4], vec![water; 2], vec![water.0; 2]),
    ] {
        let mut pos = position("Mamoswine", "Jellicent ex");
        pos.board[0].attached_energy = &energy;
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 1 });
        assert_eq!(game.damage(OPP), 200);
        for (i, energy) in payment.iter().enumerate() {
            assert_eq!(game.view().remaining_energy_units, Some(2 - i as u8));
            assert!(!game.legal(Action::Done));
            game.act(Action::ChooseCardDef { def_id: energy.0 });
        }
        if payment == [ignition] {
            assert_eq!(game.view().remaining_energy_units, Some(0));
            game.act(Action::Done);
        }
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.view().board[0].as_ref().unwrap().attached_energy, left);
    }
}

#[test]
fn rocket_transceiver_fetches_rocket_supporters_and_skips_others() {
    let transceiver = card("Team Rocket's Transceiver");
    let petrel = card("Team Rocket's Petrel");
    let boss = card("Boss's Orders");
    let mut pos = position("Grookey", "Grookey");
    pos.hand[0] = vec![transceiver];
    pos.deck[0] = vec![petrel, boss];
    let mut game = pos.game();
    game.act(Action::PlayTrainer {
        def_id: transceiver.0,
    });
    assert!(game.legal(Action::ChooseCardDef { def_id: petrel.0 }));
    assert!(!game.legal(Action::ChooseCardDef { def_id: boss.0 }));
    assert!(game.legal(Action::Done));
    game.act(Action::ChooseCardDef { def_id: petrel.0 });
    assert_eq!(game.view().own_hand, vec![petrel.0]);
}
