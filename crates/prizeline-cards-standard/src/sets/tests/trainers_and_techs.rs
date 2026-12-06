//! Card behavior tests for the `trainers_and_techs` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::test_harness::*;
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
    worlds_2026::{render_card_text, resolved_deck_def_ids},
};
use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
use prizeline_core::{
    Action, CardDefId, FormatConfig, MatchSpec, Phase, PublicEvent, Seat, Stage, Supertype,
    TrainerKind as CoreTrainerKind,
};
use prizeline_core::{Element, EnergyCost};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SSP", "183"),
    ("TEF", "23"),
    ("SSP", "164"),
    ("POR", "82"),
    ("TWM", "151"),
    ("TWM", "157"),
    ("MEG", "121"),
    ("PRE", "127"),
    ("MEG", "126"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVI", "187", "POR", "82"),
    alias("TWM", "205", "TWM", "151"),
    alias("TWM", "208", "TWM", "157"),
    alias("ASC", "193", "MEG", "121"),
    alias("MEG", "171", "MEG", "121"),
];

#[derive(Default)]
struct Zones<'a> {
    deck_top: &'a [&'a str],
    hand: &'a [&'a str],
    discard: &'a [&'a str],
    opp_hand: &'a [&'a str],
    flags: [u8; 2],
}

/// Settled turn-3 Main phase for P0 with explicit board and zones; decks are padded
/// with Psychic Energy below the listed top cards.
fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 17;
    pos.deck[0] = cards(zones.deck_top);
    pos.hand = [cards(zones.hand), cards(zones.opp_hand)];
    pos.discard[0] = cards(zones.discard);
    pos.flags = zones.flags;
    pos.game()
}

#[test]
fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
    let pool = compile_standard_card_pool().unwrap();
    let rellors = [id("Rellor"); 60];
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs.clone(),
        pool.programs.clone(),
        pool.predicates.clone(),
        &rellors,
        &rellors,
    )
    .unwrap();
    assert_eq!(entries().len(), 9);
    for entry in entries() {
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap();
        assert_eq!(id(entry.canonical_name).0 as usize, idx);
        let def = spec.def(CardDefId(idx as u16));
        let text = render_card_text(entry, def, spec.programs());
        assert_eq!(text, pool.card_text[idx]);
        assert!(
            !text.trim().is_empty() && !text.contains("No effect."),
            "{text}"
        );
        let programs = def
            .attacks
            .iter()
            .flatten()
            .map(|a| a.program.unwrap())
            .chain(def.trainer_program)
            .chain(def.trigger.map(|t| t.program))
            .collect::<Vec<_>>();
        assert!(!programs.is_empty(), "{}", entry.canonical_name);
        for pid in programs {
            verify_program(spec.program(pid)).unwrap();
            assert!(!render_program_text(spec.program(pid)).trim().is_empty());
        }
    }
    for a in PRINTING_ALIASES {
        let canonical =
            resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
        assert_eq!(
            resolve_printing(&PrintingId::new(a.set, a.number)),
            Some(canonical)
        );
    }
    let deck = parse_and_validate_standard_deck(
        "2 Rellor TEF 23\n1 Pokémon Catcher POR 82\n1 Pokémon Catcher SVI 187\n1 Hassel TWM 205\n1 Lucian TWM 208\n1 Mega Signal ASC 193\n1 Mega Signal MEG 171\n1 Miracle Headset SSP 183\n51 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    assert_eq!(deck[2], deck[3]);
    assert_eq!(deck[6], id("Mega Signal"));
    assert_eq!(deck[7], id("Mega Signal"));
}

#[test]
fn compiled_faces_match_the_printings() {
    let pool = compile_standard_card_pool().unwrap();
    let rellor = &pool.card_defs[id("Rellor").0 as usize];
    assert_eq!(rellor.supertype, Supertype::Creature);
    assert_eq!(rellor.stage, Some(Stage::Basic));
    assert_eq!(rellor.element, Element::Grass);
    assert_eq!(
        (
            rellor.hp,
            rellor.weakness,
            rellor.resistance,
            rellor.retreat_cost
        ),
        (50, Some(Element::Fire), None, 1)
    );
    let atk = rellor.attacks[0].unwrap();
    assert_eq!((atk.cost, atk.base_damage), (EnergyCost::colorless(1), 30));
    assert!(rellor.attacks[1].is_none() && rellor.ability.is_none());

    for (name, kind, ace) in [
        ("Miracle Headset", CoreTrainerKind::Item, true),
        ("Brilliant Blender", CoreTrainerKind::Item, true),
        ("Pokémon Catcher", CoreTrainerKind::Item, false),
        ("Hassel", CoreTrainerKind::Supporter, false),
        ("Lucian", CoreTrainerKind::Supporter, false),
        ("Mega Signal", CoreTrainerKind::Item, false),
        ("Roto-Stick", CoreTrainerKind::Item, false),
        ("Repel", CoreTrainerKind::Item, false),
    ] {
        let def = &pool.card_defs[id(name).0 as usize];
        assert_eq!(def.supertype, Supertype::Trainer, "{name}");
        assert_eq!(def.trainer_kind, Some(kind), "{name}");
        assert_eq!(def.is_ace_spec, ace, "{name}");
        assert!(def.trainer_program.is_some());
    }
}

#[test]
fn rellor_hits_for_thirty_and_takes_ten_recoil() {
    let energy = [card("Grass Energy")];
    let mut board = board_with("Rellor", "Dhelmise");
    board[0].attached_energy = &energy;
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn miracle_headset_needs_a_discarded_supporter_and_returns_at_most_two() {
    let board = board_with("Rellor", "Dhelmise");
    let no_target = new_game(
        &board,
        &Zones {
            hand: &["Miracle Headset"],
            discard: &["Mega Signal", "Grass Energy"],
            ..Zones::default()
        },
    );
    assert!(!no_target.legal(play("Miracle Headset")));

    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Miracle Headset"],
            discard: &["Hassel", "Lucian", "Hassel", "Mega Signal"],
            ..Zones::default()
        },
    );
    g.act(play("Miracle Headset"));
    assert!(!g.legal(Action::Done));
    assert!(!g.legal(choose("Mega Signal")));
    g.act(choose("Hassel"));
    assert!(g.legal(Action::Done));
    g.act(choose("Lucian"));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(v.own_hand.len(), 2);
    assert!(v.own_hand.contains(&id("Hassel")) && v.own_hand.contains(&id("Lucian")));
    let mut discard = v.own_discard.clone();
    discard.sort();
    let mut expected = vec![id("Hassel"), id("Mega Signal"), id("Miracle Headset")];
    expected.sort();
    assert_eq!(discard, expected);
}

#[test]
fn brilliant_blender_discards_one_to_five_searched_cards_then_shuffles() {
    let board = board_with("Rellor", "Dhelmise");
    let top = [
        "Hassel",
        "Lucian",
        "Rellor",
        "Pokémon Catcher",
        "Grass Energy",
        "Mega Signal",
    ];
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Brilliant Blender"],
            deck_top: &top,
            ..Zones::default()
        },
    );
    let deck_before = g.view().own_deck_len;
    g.act(play("Brilliant Blender"));
    assert!(
        !g.legal(Action::Done),
        "unrestricted search requires at least 1 discard"
    );
    for name in &top[..5] {
        g.act(choose(name));
    }
    g.resolve(&[]);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(v.own_deck_len, deck_before - 5);
    assert_eq!(v.own_discard.len(), 6);
    for name in top[..5].iter().chain(&["Brilliant Blender"]) {
        assert!(v.own_discard.contains(&id(name)), "{name}");
        assert!(g.opp_view().opp_discard.contains(&id(name)), "{name}");
    }
    assert!(!v.own_discard.contains(&id("Mega Signal")));
}

#[test]
fn pokemon_catcher_needs_an_opposing_bench_and_switches_only_on_heads() {
    let board = board_with("Rellor", "Dhelmise");
    let zones = Zones {
        hand: &["Pokémon Catcher"],
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones).legal(play("Pokémon Catcher")));

    let mut board = board;
    board[OPP_BENCH] = basic("Yveltal");
    board[OPP_BENCH + 1] = basic("Rellor");
    for (coin, expected_active) in [(1, "Rellor"), (0, "Dhelmise")] {
        let mut g = new_game(&board, &zones);
        g.act(play("Pokémon Catcher"));
        g.resolve(&[coin]);
        if coin == 1 {
            assert_eq!(
                g.view().legal_actions,
                [
                    Action::ChooseSlot {
                        slot: OPP_BENCH as u8
                    },
                    Action::ChooseSlot {
                        slot: OPP_BENCH as u8 + 1
                    },
                ]
            );
            g.act(Action::ChooseSlot {
                slot: OPP_BENCH as u8 + 1,
            });
        }
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(
            v.board[OPP].as_ref().unwrap().root_def,
            Some(id(expected_active))
        );
        assert_eq!(v.own_discard, [id("Pokémon Catcher")]);
    }
}

#[test]
fn hassel_requires_a_knock_out_last_turn_and_keeps_up_to_three_of_eight() {
    let board = board_with("Rellor", "Dhelmise");
    let top = [
        "Lucian",
        "Rellor",
        "Pokémon Catcher",
        "Mega Signal",
        "Grass Energy",
        "Hassel",
        "Ultra Ball",
        "Brilliant Blender",
        "Miracle Headset",
    ];
    let zones = |flags| Zones {
        hand: &["Hassel"],
        deck_top: &top,
        flags,
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones([0, 0])).legal(play("Hassel")));
    assert!(
        !new_game(&board, &zones([0, SEAT_FLAG_KO_DURING_OPP_LAST_TURN])).legal(play("Hassel"))
    );

    let mut g = new_game(&board, &zones([SEAT_FLAG_KO_DURING_OPP_LAST_TURN, 0]));
    let deck_before = g.view().own_deck_len;
    g.act(play("Hassel"));
    assert_eq!(g.view().own_revealed.len(), 8);
    assert!(
        !g.legal(Action::Done),
        "unrestricted top-8 pick requires at least 1"
    );
    assert!(!g.legal(choose("Miracle Headset")));
    for name in ["Brilliant Blender", "Rellor", "Ultra Ball"] {
        g.act(choose(name));
    }
    g.resolve(&[]);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(v.own_hand.len(), 3);
    for name in ["Brilliant Blender", "Rellor", "Ultra Ball"] {
        assert!(v.own_hand.contains(&id(name)));
    }
    assert_eq!(v.own_deck_len, deck_before - 3);
    assert!(v.public_events.is_empty());
    assert_eq!(g.opp_view().opp_hand_len, 3);
}

#[test]
fn lucian_bottoms_both_hands_and_draws_by_each_coin() {
    let board = board_with("Rellor", "Dhelmise");
    // Both hands non-empty: P0 heads draws six, P1 tails draws three.
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Lucian", "Hassel", "Rellor"],
            opp_hand: &["Grass Energy", "Pokémon Catcher", "Hassel", "Rellor"],
            ..Zones::default()
        },
    );
    let (own_deck, opp_deck) = (g.view().own_deck_len, g.view().opp_deck_len);
    g.act(play("Lucian"));
    g.resolve(&[1, 0]);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (6, 3));
    assert_eq!(v.own_deck_len, own_deck + 2 - 6);
    assert_eq!(v.opp_deck_len, opp_deck + 4 - 3);
    assert_eq!(v.own_discard, [id("Lucian")]);

    // Only the opponent had cards: both seats still flip (P0 tails, P1 heads).
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Lucian"],
            opp_hand: &["Grass Energy"],
            ..Zones::default()
        },
    );
    g.act(play("Lucian"));
    g.resolve(&[0, 1]);
    let v = g.view();
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (3, 6));

    // Neither hand held another card: Lucian cannot be played for zero effect.
    let g = new_game(
        &board,
        &Zones {
            hand: &["Lucian"],
            ..Zones::default()
        },
    );
    assert!(!g.legal(play("Lucian")));
}

#[test]
fn mega_signal_finds_only_a_mega_ex_and_reveals_it() {
    let board = board_with("Rellor", "Dhelmise");
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Mega Signal"],
            deck_top: &["Rellor", "Mega Lucario ex", "Hassel"],
            ..Zones::default()
        },
    );
    g.act(play("Mega Signal"));
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Rellor")));
    assert!(!g.legal(choose("Hassel")));
    g.act(choose("Mega Lucario ex"));
    g.resolve(&[]);
    let v = g.view();
    assert_eq!(v.own_hand, [id("Mega Lucario ex")]);
    assert!(v.public_events.contains(&PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Mega Lucario ex")
    }));
    assert!(g.spec.def(id("Mega Lucario ex")).trait_mask & TRAIT_MEGA != 0);
}

#[test]
fn roto_stick_exposes_only_selected_supporters_and_shuffles_once() {
    let board = board_with("Rellor", "Dhelmise");
    for take in 0..=4 {
        let mut g = new_game(
            &board,
            &Zones {
                hand: &["Roto-Stick"],
                deck_top: &["Hassel", "Lucian", "Hassel", "Lucian", "Boss's Orders"],
                ..Zones::default()
            },
        );
        let before = g.view().own_deck_len;
        g.act(play("Roto-Stick"));
        let window = ["Hassel", "Lucian", "Hassel", "Lucian"];
        let mut inspected = window.map(id);
        inspected.sort_unstable();
        assert_eq!(g.view().own_revealed, inspected);
        assert!(!g.legal(choose("Boss's Orders")));
        assert!(g.opp_view().public_events.is_empty());
        for name in &window[..take] {
            g.act(choose(name));
        }
        if take < 4 {
            g.act(Action::Done);
        }
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        g.state.apply_chance(&g.spec, 0).unwrap();
        g.state.verify_invariants().unwrap();
        let v = g.view();
        assert_eq!(v.phase, Phase::Main);
        assert_eq!(v.own_deck_len, before - take as u8);
        let mut picked: Vec<_> = window[..take].iter().map(|name| id(name)).collect();
        let reveals: Vec<_> = picked
            .iter()
            .map(|&def_id| PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id,
            })
            .collect();
        picked.sort_unstable();
        assert_eq!(v.own_hand, picked);
        assert_eq!(g.opp_view().opp_revealed_hand, picked);
        assert_eq!(g.opp_view().public_events, reveals);
    }
}

#[test]
fn roto_stick_handles_short_decks_and_filters_non_supporters() {
    let board = board_with("Rellor", "Dhelmise");
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Roto-Stick"],
            deck_top: &["Repel", "Lucian"],
            discard: &["Psychic Energy"; 50],
            ..Zones::default()
        },
    );
    g.act(play("Roto-Stick"));
    let mut inspected = [id("Repel"), id("Lucian")];
    inspected.sort_unstable();
    assert_eq!(g.view().own_revealed, inspected);
    assert!(!g.legal(choose("Repel")));
    g.act(choose("Lucian"));
    g.act(Action::Done);
    g.resolve(&[]);
    assert_eq!(g.view().own_hand, [id("Lucian")]);
    assert_eq!(g.view().own_deck_len, 1);
}

#[test]
fn repel_requires_an_opposing_bench_and_gives_that_player_the_choice() {
    let mut board = board_with("Rellor", "Dhelmise");
    board[1] = basic("Yveltal");
    let zones = Zones {
        hand: &["Repel"],
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones).legal(play("Repel")));
    board[OPP_BENCH] = basic("Yveltal");
    board[OPP_BENCH + 1] = basic("Rellor");
    let mut g = new_game(&board, &zones);
    g.act(play("Repel"));
    let slots = [OPP_BENCH, OPP_BENCH + 1].map(|slot| Action::ChooseSlot { slot: slot as u8 });
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(g.view().legal_actions.is_empty());
    assert_eq!(g.opp_view().legal_actions, slots);
    g.act(slots[1]);
    let v = g.view();
    assert_eq!((v.phase, v.chooser), (Phase::Main, Seat::P0));
    for (slot, name) in [
        (OPP, "Rellor"),
        (OPP_BENCH, "Yveltal"),
        (OPP_BENCH + 1, "Dhelmise"),
    ] {
        assert_eq!(v.board[slot].as_ref().unwrap().root_def, Some(id(name)));
    }
    assert_eq!(v.own_discard, [id("Repel")]);
}

#[test]
fn deck_dependent_trainers_are_unplayable_on_an_empty_deck() {
    let board = board_with("Rellor", "Dhelmise");
    let hand = ["Brilliant Blender", "Mega Signal", "Hassel", "Roto-Stick"];
    let discard = vec!["Psychic Energy"; 60 - 1 - 6 - hand.len()];
    let g = new_game(
        &board,
        &Zones {
            hand: &hand,
            discard: &discard,
            flags: [SEAT_FLAG_KO_DURING_OPP_LAST_TURN, 0],
            ..Zones::default()
        },
    );
    assert_eq!(g.view().own_deck_len, 0);
    for name in hand {
        assert!(!g.legal(play(name)), "{name}");
    }
}
