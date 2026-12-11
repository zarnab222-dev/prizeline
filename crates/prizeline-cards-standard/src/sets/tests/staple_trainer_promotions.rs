//! Behavior that gates promoting six staple Trainer printings from `Draft` to `Verified`:
//! MEG 114, MEG 130, MEG 131, TWM 148, ASC 181, ASC 196. Each test pins a printed filter,
//! count, chooser, or amount that a plausible mis-authoring would get wrong.

use crate::test_harness::*;
use crate::{CardVerificationStatus, all_standard_cards, compile_standard_card_pool};
use prizeline_core::{PublicEvent, Supertype, TrainerKind};

const PROMOTED: [(&str, &str); 6] = [
    ("MEG", "114"),
    ("MEG", "130"),
    ("MEG", "131"),
    ("TWM", "148"),
    ("ASC", "181"),
    ("ASC", "196"),
];

#[test]
fn promoted_staple_trainers_stay_verified_and_cite_the_rulebook() {
    for (set, number) in PROMOTED {
        let entry = all_standard_cards()
            .iter()
            .find(|e| e.canonical_set == set && e.canonical_number == number)
            .unwrap_or_else(|| panic!("{set} {number} registered"));
        assert_eq!(
            entry.provenance.status,
            CardVerificationStatus::Verified,
            "{set} {number}"
        );
        let source = entry.provenance.ruling.source;
        assert!(
            source.contains(&format!("limitlesstcg.com/cards/{set}/{number}"))
                && source.contains("official-rulebook-2026-02"),
            "{set} {number}: {source}"
        );
    }
}

#[test]
fn staple_trainers_have_their_printed_card_types() {
    let pool = compile_standard_card_pool().unwrap();
    for (printing, kind) in [
        ("MEG 114", TrainerKind::Supporter),
        ("MEG 130", TrainerKind::Item),
        ("MEG 131", TrainerKind::Item),
        ("TWM 148", TrainerKind::Item),
        ("ASC 181", TrainerKind::Tool),
        ("ASC 196", TrainerKind::Item),
    ] {
        let def = pool.card_defs[printed(printing).0.0 as usize];
        assert_eq!(
            (
                def.supertype,
                def.trainer_kind,
                def.is_ace_spec,
                def.has_rule_box
            ),
            (Supertype::Trainer, Some(kind), false, false),
            "{printing}"
        );
    }
}

#[test]
fn boss_orders_lets_its_player_pick_which_opposing_benched_creature_is_switched_in() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.board[OWN_BENCH] = pmon("TWM 128", &[]);
    pos.hand[0] = cards(&["Boss's Orders"]);
    assert!(
        !pos.game().legal(play("Boss's Orders")),
        "no opposing Bench"
    );
    pos.board[OPP_BENCH] = pmon("TWM 126", &[]);
    pos.board[OPP_BENCH + 1] = pmon("TWM 128", &[]);
    let mut g = pos.game();
    g.act(play("Boss's Orders"));
    assert_eq!(g.view().chooser, Seat::P0, "the player chooses");
    assert_eq!(g.slot_choices(), [OPP_BENCH, OPP_BENCH + 1]);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        [OPP, OPP_BENCH, OPP_BENCH + 1].map(|s| g.slot_def(s)),
        [
            Some(pid("TWM", "128")),
            Some(pid("TWM", "126")),
            Some(pid("MEG", "8"))
        ]
    );
    assert_eq!(g.slot_def(0), Some(pid("MEG", "8")), "own Active untouched");
    assert_eq!(g.discard(), [id("Boss's Orders")]);
}

#[test]
fn switch_offers_only_its_players_bench_even_when_the_opponent_has_one() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.board[OWN_BENCH] = pmon("TWM 126", &[]);
    pos.board[OPP_BENCH] = pmon("TWM 128", &[]);
    pos.hand[0] = cards(&["Switch"]);
    let mut g = pos.game();
    g.act(play("Switch"));
    assert_eq!(g.slot_choices(), [OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("TWM", "126")));
    assert_eq!(g.slot_def(OPP), Some(pid("MEG", "8")), "opponent untouched");
}

#[test]
fn ultra_ball_discards_exactly_two_other_cards_then_reveals_any_creature() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), mon("Weedle", &[]));
    pos.filler = card("Darkness Energy");
    pos.deck[0] = cards(&["Dragapult ex", "Weedle", "Switch"]);
    pos.hand[0] = cards(&["Ultra Ball", "Grass Energy"]);
    assert!(
        !pos.game().legal(play("Ultra Ball")),
        "only one other card in hand"
    );
    pos.hand[0] = cards(&["Ultra Ball", "Grass Energy", "Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Ultra Ball"));
    assert!(
        !g.legal(choose("Ultra Ball")),
        "the played card is not a cost"
    );
    g.act(choose("Grass Energy"));
    assert!(!g.legal(Action::Done), "the cost is exactly two cards");
    g.act(choose("Fire Energy"));
    assert_eq!(g.choices(), sorted(ids(&["Dragapult ex", "Weedle"])));
    g.act(choose("Dragapult ex"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        sorted(ids(&["Water Energy", "Dragapult ex"]))
    );
    assert_eq!(
        sorted(g.discard()),
        sorted(ids(&["Grass Energy", "Fire Energy", "Ultra Ball"]))
    );
    assert_eq!(g.deck_len(), deck - 1);
    let reveal = PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Dragapult ex"),
    };
    assert!(g.opp_view().public_events.contains(&reveal));
}

#[test]
fn enhanced_hammer_targets_only_special_energy_on_opposing_creatures() {
    let mut pos = Position::vs(
        pmon("MEG 8", &["Enriching Energy"]),
        mon("Weedle", &["Grass Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Weedle", &["Grass Energy"]);
    pos.hand[0] = cards(&["Enhanced Hammer"]);
    assert!(
        !pos.game().legal(play("Enhanced Hammer")),
        "basic Energy on the opponent and Special Energy on the player are not targets"
    );
    pos.board[OPP_BENCH + 1] = mon("Weedle", &["Grass Energy", "Mist Energy"]);
    let mut g = pos.game();
    g.act(play("Enhanced Hammer"));
    assert_eq!(g.slot_choices(), [OPP_BENCH + 1]);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(OPP_BENCH + 1), [id("Grass Energy")]);
    assert_eq!(g.energy(0), [id("Enriching Energy")]);
    assert_eq!(g.view().opp_discard, [id("Mist Energy")]);
    assert_eq!(g.discard(), [id("Enhanced Hammer")]);
}

#[test]
fn air_balloon_reduces_a_three_cost_retreat_by_exactly_two() {
    let pool = compile_standard_card_pool().unwrap();
    assert_eq!(
        pool.card_defs[printed("SFA 6").0.0 as usize].retreat_cost,
        3
    );
    let retreat_legal = |energy: &'static [&'static str], balloon: bool| {
        let mut active = pmon("SFA 6", energy);
        if balloon {
            active = active.tools(&["Air Balloon"]);
        }
        let mut pos = Position::vs(active, mon("Weedle", &[]));
        pos.board[OWN_BENCH] = pmon("MEG 8", &[]);
        pos.game().legal(retreat(OWN_BENCH))
    };
    assert!(!retreat_legal(&["Grass Energy"], false));
    assert!(retreat_legal(&["Grass Energy"], true), "3 - 2 = 1");
    assert!(!retreat_legal(&[], true), "not reduced to zero");
}

#[test]
fn night_stretcher_recovers_one_creature_or_basic_energy_never_special_energy() {
    for printing in ["ASC 196", "SFA 61"] {
        let stretcher = printed(printing);
        let mut pos = Position::vs(pmon("MEG 8", &[]), mon("Weedle", &[]));
        pos.hand[0] = vec![stretcher];
        pos.discard[0] = cards(&["Enriching Energy", "Switch"]);
        assert!(
            !pos.game().legal(play_card(stretcher)),
            "{printing}: Special Energy and Items are not targets"
        );
        pos.discard[0] = cards(&["Dragapult ex", "Grass Energy", "Enriching Energy", "Switch"]);
        let mut g = pos.game();
        g.act(play_card(stretcher));
        assert_eq!(
            g.choices(),
            sorted(ids(&["Dragapult ex", "Grass Energy"])),
            "{printing}"
        );
        g.act(choose("Grass Energy"));
        assert_eq!(g.view().phase, Phase::Main, "{printing}: one card only");
        assert_eq!(g.hand(), [id("Grass Energy")], "{printing}");
        assert_eq!(
            sorted(g.discard()),
            sorted(vec![
                id("Dragapult ex"),
                id("Enriching Energy"),
                id("Switch"),
                stretcher.0
            ]),
            "{printing}"
        );
    }
}

#[test]
fn in_format_reprints_of_promoted_staples_resolve_to_their_canonical_printing() {
    for (canonical, reprints) in [
        ("MEG 114", &["ASC 183", "ASC 256"][..]),
        ("MEG 131", &["30C 128", "ASC 213", "ASC 264"][..]),
        ("TWM 148", &["TWM 224"][..]),
        ("ASC 181", &["BLK 79", "MEG 166"][..]),
        ("ASC 196", &["MEG 173", "SFA 61", "SSP 251"][..]),
    ] {
        for reprint in reprints {
            assert_eq!(printed(reprint).0, printed(canonical).0, "{reprint}");
        }
    }
    let list = "4 Boss's Orders ASC 256\n4 Ultra Ball 30C 128\n4 Air Balloon BLK 79\n\
                4 Night Stretcher SSP 251\n4 Enhanced Hammer TWM 224\n4 Chikorita MEG 8\n36 Grass Energy MEE 9\n";
    assert_eq!(parse_and_validate_standard_deck(list).err(), None);
    let five = list.replace(
        "4 Boss's Orders ASC 256",
        "4 Boss's Orders ASC 256\n1 Boss's Orders MEG 114",
    );
    assert!(
        parse_and_validate_standard_deck(&five.replace("36 Grass", "35 Grass")).is_err(),
        "reprints share the four-copy limit"
    );
}
