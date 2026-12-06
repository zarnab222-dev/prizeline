//! Card behavior tests for the `remaining_trainers` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::sets::tef::MAX_BENCH;
use crate::test_harness::*;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
    worlds_2026::{render_card_text, resolved_deck_def_ids},
};
use prizeline_core::RelSeat::Actor;
use prizeline_core::{
    Action, CardDefId, FormatConfig, Instr, MatchSpec, Phase, Supertype,
    TrainerKind as CoreTrainerKind,
};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[("SSP", "187"), ("TEF", "155"), ("CRI", "78")];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SSP", "235", "SSP", "187"),
    alias("ASC", "200", "SSP", "187"),
    alias("ASC", "293", "SSP", "187"),
    alias("TEF", "201", "TEF", "155"),
    alias("TEF", "211", "TEF", "155"),
];

fn ids(names: &[&str]) -> Vec<CardDefId> {
    sorted(names.iter().map(|n| id(n)).collect())
}

#[derive(Default)]
struct Zones<'a> {
    deck_top: &'a [&'a str],
    hand: &'a [&'a str],
    discard: &'a [&'a str],
}

/// Settled turn-3 Main phase for P0 with explicit board and zones; decks are padded
/// with Psychic Energy below the listed top cards.
fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 17;
    pos.deck[0] = cards(zones.deck_top);
    pos.hand[0] = cards(zones.hand);
    pos.discard[0] = cards(zones.discard);
    pos.game()
}

/// Resolve every pending single-outcome chance node (deck shuffles); returns how many.
fn resolve_shuffles(game: &mut Game) -> usize {
    let mut n = 0;
    while game.state.phase() == Phase::AwaitChance {
        game.chance(0);
        n += 1;
    }
    n
}

fn active_root(game: &Game, slot: usize) -> Option<CardDefId> {
    game.view().board[slot].as_ref().and_then(|s| s.root_def)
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
    assert_eq!(entries().len(), 3);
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
        let pid = def.trainer_program.expect("trainer program");
        verify_program(spec.program(pid)).unwrap();
        assert!(!render_program_text(spec.program(pid)).trim().is_empty());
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
        "4 Rellor TEF 23\n1 Surfer SSP 187\n1 Surfer SSP 235\n1 Surfer ASC 200\n1 Surfer ASC 293\n1 Morty's Conviction TEF 155\n1 Morty's Conviction TEF 201\n1 Morty's Conviction TEF 211\n1 Great Haul Net CRI 78\n48 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    assert!(deck[4..8].iter().all(|&d| d == id("Surfer")));
    assert!(deck[8..11].iter().all(|&d| d == id("Morty's Conviction")));
    assert_eq!(deck[11], id("Great Haul Net"));
}

#[test]
fn compiled_faces_match_the_printings() {
    let pool = compile_standard_card_pool().unwrap();
    for (name, kind) in [
        ("Surfer", CoreTrainerKind::Supporter),
        ("Morty's Conviction", CoreTrainerKind::Supporter),
        ("Great Haul Net", CoreTrainerKind::Item),
    ] {
        let def = &pool.card_defs[id(name).0 as usize];
        assert_eq!(def.supertype, Supertype::Trainer, "{name}");
        assert_eq!(def.trainer_kind, Some(kind), "{name}");
        assert!(!def.is_ace_spec && !def.has_rule_box, "{name}");
        assert!(def.trainer_program.is_some(), "{name}");
    }
    // Morty's Conviction draws once, sized to the opposing Bench, never one card at a time.
    let morty = &pool.programs[pool.card_defs[id("Morty's Conviction").0 as usize]
        .trainer_program
        .unwrap()
        .0 as usize];
    let draws = morty
        .instrs
        .iter()
        .filter_map(|i| match i {
            Instr::Draw { seat: Actor, count } => Some(*count),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(draws, (1..=MAX_BENCH).rev().collect::<Vec<_>>());
}

#[test]
fn surfer_needs_a_bench_switches_then_draws_up_to_five() {
    let board = board_with("Rellor", "Dhelmise");
    let zones = Zones {
        hand: &["Surfer", "Hassel"],
        deck_top: &[
            "Lucian",
            "Rellor",
            "Grass Energy",
            "Mega Signal",
            "Ultra Ball",
        ],
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones).legal(play("Surfer")));

    let mut board = board;
    board[OWN_BENCH] = basic("Chien-Pao");
    board[OWN_BENCH + 1] = basic("Yveltal");
    let mut g = new_game(&board, &zones);
    let deck_before = g.view().own_deck_len;
    g.act(play("Surfer"));
    assert_eq!(
        g.view().legal_actions,
        [
            Action::ChooseSlot {
                slot: OWN_BENCH as u8
            },
            Action::ChooseSlot {
                slot: OWN_BENCH as u8 + 1
            },
        ]
    );
    g.act(Action::ChooseSlot {
        slot: OWN_BENCH as u8 + 1,
    });
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(active_root(&g, 0), Some(id("Yveltal")));
    assert_eq!(active_root(&g, OWN_BENCH + 1), Some(id("Rellor")));
    assert_eq!(v.own_hand.len(), 5);
    assert_eq!(
        sorted(v.own_hand.clone()),
        ids(&["Hassel", "Lucian", "Rellor", "Grass Energy", "Mega Signal"])
    );
    assert_eq!(v.own_deck_len, deck_before - 4);
    assert_eq!(v.own_discard, [id("Surfer")]);

    // Already holding five or more other cards: the switch still happens, nothing is drawn.
    let full = [
        "Surfer",
        "Hassel",
        "Lucian",
        "Rellor",
        "Grass Energy",
        "Mega Signal",
    ];
    let mut g = new_game(
        &board,
        &Zones {
            hand: &full,
            ..Zones::default()
        },
    );
    let deck_before = g.view().own_deck_len;
    g.act(play("Surfer"));
    g.act(Action::ChooseSlot {
        slot: OWN_BENCH as u8,
    });
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(active_root(&g, 0), Some(id("Chien-Pao")));
    assert_eq!(v.own_hand.len(), 5);
    assert_eq!(v.own_deck_len, deck_before);
}

#[test]
fn mortys_conviction_discards_one_then_draws_per_opposing_bench_creature() {
    let mut board = board_with("Rellor", "Dhelmise");
    let top = ["Lucian", "Rellor", "Grass Energy", "Mega Signal"];
    let zones = Zones {
        hand: &["Morty's Conviction", "Hassel", "Ultra Ball"],
        deck_top: &top,
        ..Zones::default()
    };
    // No opposing Bench: zero cards would be drawn.
    assert!(!new_game(&board, &zones).legal(play("Morty's Conviction")));

    board[OPP_BENCH] = basic("Yveltal");
    board[OPP_BENCH + 1] = basic("Rellor");
    board[OPP_BENCH + 2] = basic("Chien-Pao");
    // No other hand card to pay the discard cost.
    let alone = Zones {
        hand: &["Morty's Conviction"],
        ..Zones::default()
    };
    assert!(!new_game(&board, &alone).legal(play("Morty's Conviction")));

    let mut g = new_game(&board, &zones);
    let deck_before = g.view().own_deck_len;
    g.act(play("Morty's Conviction"));
    assert!(!g.legal(Action::Done), "the discard cost is mandatory");
    assert!(!g.legal(choose("Morty's Conviction")));
    g.act(choose("Ultra Ball"));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(
        sorted(v.own_hand.clone()),
        ids(&["Hassel", "Lucian", "Rellor", "Grass Energy"])
    );
    assert_eq!(v.own_deck_len, deck_before - 3);
    assert_eq!(
        sorted(v.own_discard.clone()),
        ids(&["Morty's Conviction", "Ultra Ball"])
    );
    assert!(g.opp_view().opp_discard.contains(&id("Ultra Ball")));
}

#[test]
fn mortys_conviction_draws_one_for_a_single_benched_creature() {
    let mut board = board_with("Rellor", "Dhelmise");
    board[OPP_BENCH] = basic("Yveltal");
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Morty's Conviction", "Hassel"],
            deck_top: &["Lucian", "Rellor"],
            ..Zones::default()
        },
    );
    g.act(play("Morty's Conviction"));
    g.act(choose("Hassel"));
    assert_eq!(g.view().own_hand, [id("Lucian")]);
}

#[test]
fn great_haul_net_needs_a_water_target_in_the_discard() {
    let board = board_with("Rellor", "Dhelmise");
    let g = new_game(
        &board,
        &Zones {
            hand: &["Great Haul Net"],
            discard: &["Rellor", "Grass Energy", "Psychic Energy", "Hassel"],
            ..Zones::default()
        },
    );
    assert!(!g.legal(play("Great Haul Net")));
}

#[test]
fn great_haul_net_returns_up_to_three_of_each_water_kind_then_shuffles() {
    let board = board_with("Rellor", "Dhelmise");
    let discard = [
        "Chien-Pao",
        "Chien-Pao",
        "Chien-Pao",
        "Chien-Pao",
        "Water Energy",
        "Water Energy",
        "Water Energy",
        "Water Energy",
        "Rellor",
        "Grass Energy",
    ];
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Great Haul Net"],
            discard: &discard,
            ..Zones::default()
        },
    );
    let deck_before = g.view().own_deck_len;
    g.act(play("Great Haul Net"));
    assert!(!g.legal(choose("Rellor")) && !g.legal(choose("Water Energy")));
    for _ in 0..3 {
        g.act(choose("Chien-Pao"));
    }
    // Creature cap reached; the energy step may now be declined.
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Grass Energy")) && !g.legal(choose("Chien-Pao")));
    for _ in 0..3 {
        g.act(choose("Water Energy"));
    }
    assert_eq!(resolve_shuffles(&mut g), 1);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(v.own_deck_len, deck_before + 6);
    assert_eq!(
        sorted(v.own_discard.clone()),
        ids(&[
            "Chien-Pao",
            "Water Energy",
            "Rellor",
            "Grass Energy",
            "Great Haul Net"
        ])
    );
}

#[test]
fn great_haul_net_energy_only_mode_requires_at_least_one_card() {
    let board = board_with("Rellor", "Dhelmise");
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Great Haul Net"],
            discard: &["Chien-Pao", "Water Energy", "Water Energy"],
            ..Zones::default()
        },
    );
    let deck_before = g.view().own_deck_len;
    g.act(play("Great Haul Net"));
    // Declining creatures is fine, but then at least one Energy must go back.
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert_eq!(resolve_shuffles(&mut g), 1);
    let v = g.view();
    assert_eq!(v.own_deck_len, deck_before + 1);
    assert_eq!(
        sorted(v.own_discard.clone()),
        ids(&["Chien-Pao", "Water Energy", "Great Haul Net"])
    );
}

#[test]
fn great_haul_net_with_only_one_kind_present_forces_that_kind() {
    let board = board_with("Rellor", "Dhelmise");
    // Only Water creatures: at least one creature must be chosen.
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Great Haul Net"],
            discard: &["Chien-Pao", "Grass Energy"],
            ..Zones::default()
        },
    );
    g.act(play("Great Haul Net"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Chien-Pao"));
    assert_eq!(resolve_shuffles(&mut g), 1);
    assert_eq!(
        sorted(g.view().own_discard.clone()),
        ids(&["Grass Energy", "Great Haul Net"])
    );

    // Only Basic Water Energy: the empty creature step is skipped and one Energy is forced.
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Great Haul Net"],
            discard: &["Water Energy", "Rellor"],
            ..Zones::default()
        },
    );
    g.act(play("Great Haul Net"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(resolve_shuffles(&mut g), 1);
    assert_eq!(
        sorted(g.view().own_discard.clone()),
        ids(&["Rellor", "Great Haul Net"])
    );
}
