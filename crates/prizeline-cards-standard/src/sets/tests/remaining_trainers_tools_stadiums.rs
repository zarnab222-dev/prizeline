//! Card behavior tests for the `remaining_trainers_tools_stadiums` card family (printings span several sets).

use crate::test_harness::*;
use crate::{
    DecklistError, compile_standard_card_pool, parse_and_validate_standard_deck,
    worlds_2026::resolved_deck_def_ids,
};
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::{
    Action, CardDefId, MatchOutcome, Phase, PromptKind, Seat, SettledBoardSlot, StepOutcome,
    Supertype, TrainerKind as CoreTrainerKind,
};
use prizeline_dsl::{render_program_text, verify_program_with_predicates};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SSP", "179"),
    ("JTG", "157"),
    ("PFL", "92"),
    ("PRE", "115"),
    ("TEF", "159"),
    ("TWM", "162"),
    ("TWM", "142"),
    ("BLK", "83"),
    ("SCR", "142"),
    ("TEF", "160"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SSP", "234", "SSP", "179"),
    alias("SSP", "246", "SSP", "179"),
    alias("JTG", "181", "JTG", "157"),
    alias("PFL", "121", "PFL", "92"),
    alias("PRE", "139", "PRE", "115"),
    alias("TWM", "225", "TEF", "159"),
    alias("PRE", "126", "TEF", "159"),
    alias("PLB", "95", "TWM", "162"),
    alias("PRE", "128", "TWM", "162"),
    alias("BLK", "163", "BLK", "83"),
    alias("BLK", "170", "BLK", "83"),
    alias("PRE", "129", "SCR", "142"),
    alias("TEF", "202", "TEF", "160"),
    alias("TEF", "212", "TEF", "160"),
];

const TOOL_DISABLER: (&str, &str) = ("TWM", "153");

fn ids(names: &[&str]) -> Vec<CardDefId> {
    sorted(names.iter().map(|n| id(n)).collect())
}

#[derive(Default)]
struct Zones<'a> {
    deck_top: &'a [&'a str],
    opp_deck_top: &'a [&'a str],
    hand: &'a [&'a str],
}

/// Settled turn-3 Main phase for P0; decks are padded with Psychic Energy below the listed
/// top cards.
fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 23;
    pos.deck = [cards(zones.deck_top), cards(zones.opp_deck_top)];
    pos.hand[0] = cards(zones.hand);
    pos.game()
}

fn with_tools<'a>(name: &str, energy: &'a [Card], tools: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        attached_tools: tools,
        ..slot(name, energy)
    }
}

fn tool_disabler_in_play(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.deck = [cards(zones.deck_top), cards(zones.opp_deck_top)];
    pos.hand[0] = cards(zones.hand);
    pos.stadium = Some((by_printing(TOOL_DISABLER.0, TOOL_DISABLER.1), Seat::P1));
    pos.game()
}

#[test]
fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
    assert_eq!(entries().len(), 10);
    assert_shard_verified(entries(), PRINTING_ALIASES);
    let pool = compile_standard_card_pool().unwrap();
    for entry in entries() {
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        let def = &pool.card_defs[pid(entry.canonical_set, entry.canonical_number).0 as usize];
        let text = &pool.card_text[def.id.0 as usize];
        assert!(
            !text.contains("No effect."),
            "{}: {text}",
            entry.canonical_name
        );
        for program in def
            .trainer_program
            .iter()
            .chain(def.trigger.as_ref().map(|t| &t.program))
        {
            let program = &pool.programs[program.0 as usize];
            verify_program_with_predicates(program, &pool.predicates).unwrap();
            assert!(!render_program_text(program).trim().is_empty());
        }
    }
    // Every reprint resolves to its canonical printing through deck import.
    let deck = parse_and_validate_standard_deck(
        "4 Rellor TEF 23\n\
         1 Lisia's Appeal SSP 179\n1 Lisia's Appeal SSP 234\n1 Lisia's Appeal SSP 246\n\
         1 Ruffian JTG 157\n1 Ruffian JTG 181\n\
         1 Punk Helmet PFL 92\n1 Punk Helmet PFL 121\n\
         1 Larry's Skill PRE 115\n1 Larry's Skill PRE 139\n\
         1 Rescue Board TEF 159\n1 Rescue Board TWM 225\n1 Rescue Board PRE 126\n\
         1 Scoop Up Cyclone PRE 128\n\
         1 Accompanying Flute TWM 142\n\
         1 N's Plan BLK 83\n1 N's Plan BLK 163\n1 N's Plan BLK 170\n\
         39 Grass Energy MEE 9",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    let expect = |range: std::ops::Range<usize>, name: &str| {
        assert!(deck[range].iter().all(|&d| d == id(name)), "{name}");
    };
    expect(4..7, "Lisia's Appeal");
    expect(7..9, "Ruffian");
    expect(9..11, "Punk Helmet");
    expect(11..13, "Larry's Skill");
    expect(13..16, "Rescue Board");
    expect(16..17, "Scoop Up Cyclone");
    expect(17..18, "Accompanying Flute");
    expect(18..21, "N's Plan");
    assert_eq!(pid("PRE", "129"), id("Sparkling Crystal"));
}

#[test]
fn compiled_faces_and_ace_spec_flags_match_the_printings() {
    let pool = compile_standard_card_pool().unwrap();
    for (name, kind, ace_spec) in [
        ("Lisia's Appeal", CoreTrainerKind::Supporter, false),
        ("Ruffian", CoreTrainerKind::Supporter, false),
        ("Punk Helmet", CoreTrainerKind::Tool, false),
        ("Larry's Skill", CoreTrainerKind::Supporter, false),
        ("Rescue Board", CoreTrainerKind::Tool, false),
        ("Scoop Up Cyclone", CoreTrainerKind::Item, true),
        ("Accompanying Flute", CoreTrainerKind::Item, false),
        ("N's Plan", CoreTrainerKind::Supporter, false),
        ("Sparkling Crystal", CoreTrainerKind::Tool, true),
        ("Salvatore", CoreTrainerKind::Supporter, false),
    ] {
        let def = &pool.card_defs[id(name).0 as usize];
        assert_eq!(def.supertype, Supertype::Trainer, "{name}");
        assert_eq!(def.trainer_kind, Some(kind), "{name}");
        assert_eq!(def.is_ace_spec, ace_spec, "{name}");
        assert!(!def.has_rule_box, "{name}");
        assert_eq!(
            def.trainer_program.is_some(),
            !matches!(kind, CoreTrainerKind::Tool),
            "{name}"
        );
    }
    // Two ACE SPEC cards never share a deck.
    assert_eq!(
        parse_and_validate_standard_deck(
            "4 Rellor TEF 23\n1 Scoop Up Cyclone TWM 162\n1 Sparkling Crystal SCR 142\n54 Grass Energy MEE 9"
        ),
        Err(DecklistError::TooManyAceSpecs { count: 2 })
    );
    assert_eq!(pid("PLB", "95"), id("Scoop Up Cyclone"));
    assert_eq!(pid("TEF", "202"), id("Salvatore"));
    assert_eq!(pid("TEF", "212"), id("Salvatore"));
}

// --- Lisia's Appeal ---

#[test]
fn lisias_appeal_needs_a_benched_basic_and_confuses_the_new_active() {
    let mut board = board_with("Rellor", "Dhelmise");
    let zones = Zones {
        hand: &["Lisia's Appeal"],
        ..Zones::default()
    };
    // An opposing Basic in the Active spot alone does not count.
    assert!(!new_game(&board, &zones).legal(play("Lisia's Appeal")));
    board[OPP_BENCH] = basic("Marnie's Morgrem");
    assert!(!new_game(&board, &zones).legal(play("Lisia's Appeal")));

    board[OPP_BENCH + 1] = basic("Yveltal");
    let mut g = new_game(&board, &zones);
    g.act(play("Lisia's Appeal"));
    assert_eq!(
        g.state.chooser(),
        Seat::P0,
        "the user picks the replacement"
    );
    assert_eq!(g.legal_actions(), [target(OPP_BENCH + 1)]);
    g.act(target(OPP_BENCH + 1));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(g.slot_def(OPP), Some(id("Yveltal")));
    assert_eq!(
        g.slot(OPP).special_conditions,
        prizeline_core::COND_CONFUSED
    );
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(id("Dhelmise")));
    assert_eq!(g.slot(OPP_BENCH + 1).special_conditions, 0);
    assert_eq!(v.own_discard, [id("Lisia's Appeal")]);
}

// --- Ruffian ---

#[test]
fn ruffian_needs_an_opposing_tool_or_special_energy() {
    let mut board = board_with("Rellor", "Dhelmise");
    let basic_energy = [card("Psychic Energy")];
    board[OPP] = slot("Dhelmise", &basic_energy);
    board[OPP_BENCH] = basic("Yveltal");
    let zones = Zones {
        hand: &["Ruffian"],
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones).legal(play("Ruffian")));
}

#[test]
fn ruffian_discards_one_tool_and_one_special_energy_from_one_creature() {
    let mut board = board_with("Rellor", "Dhelmise");
    let active_energy = [card("Prism Energy"), card("Psychic Energy")];
    let helmet = [card("Punk Helmet")];
    let bench_energy = [card("Boomerang Energy")];
    board[OPP] = with_tools("Dhelmise", &active_energy, &helmet);
    board[OPP_BENCH] = slot("Yveltal", &bench_energy);
    board[OPP_BENCH + 1] = basic("Rellor");
    let zones = Zones {
        hand: &["Ruffian"],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    g.act(play("Ruffian"));
    // Mode 0: creatures with a Tool; mode 1: Special Energy but no Tool.
    assert_eq!(
        g.legal_actions(),
        [
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 }
        ]
    );
    let mut tool_side = g.fork();
    tool_side.act(Action::ChooseCount { count: 0 });
    assert_eq!(tool_side.legal_actions(), [target(OPP)]);
    tool_side.act(target(OPP));
    assert_eq!(tool_side.view().phase, Phase::Main);
    let active = tool_side.slot(OPP);
    assert!(active.attached_tools.is_empty());
    assert_eq!(active.attached_energy, [id("Psychic Energy")]);
    assert_eq!(tool_side.energy(OPP_BENCH), [id("Boomerang Energy")]);
    assert_eq!(
        sorted(tool_side.opp_view().own_discard.clone()),
        ids(&["Punk Helmet", "Prism Energy"])
    );

    g.act(Action::ChooseCount { count: 1 });
    assert_eq!(g.legal_actions(), [target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert!(g.energy(OPP_BENCH).is_empty());
    assert_eq!(g.slot(OPP).attached_tools, [id("Punk Helmet")]);
    assert_eq!(g.opp_view().own_discard, [id("Boomerang Energy")]);
}

#[test]
fn ruffian_with_only_tools_skips_the_mode_prompt_and_discards_what_is_there() {
    let mut board = board_with("Rellor", "Dhelmise");
    let helmet = [card("Punk Helmet")];
    let board_tool = [card("Rescue Board")];
    board[OPP] = with_tools("Dhelmise", &[], &helmet);
    board[OPP_BENCH] = with_tools("Yveltal", &[], &board_tool);
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Ruffian"],
            ..Zones::default()
        },
    );
    g.act(play("Ruffian"));
    assert_eq!(g.legal_actions(), [target(OPP), target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.slot(OPP_BENCH).attached_tools.is_empty());
    assert_eq!(g.slot(OPP).attached_tools, [id("Punk Helmet")]);
    assert_eq!(g.opp_view().own_discard, [id("Rescue Board")]);
}

// --- Punk Helmet ---

fn helmet_duel(defender: &str, defender_damage: u16, tool_disabler: bool) -> Game {
    let mut board = empty_board();
    let psychic = [card("Psychic Energy")];
    let helmet = [card("Punk Helmet")];
    board[0] = slot("Dhelmise", &psychic);
    board[OWN_BENCH] = basic("Rellor");
    board[OPP] = SettledBoardSlot {
        damage: defender_damage,
        ..with_tools(defender, &[], &helmet)
    };
    board[OPP_BENCH] = basic("Yveltal");
    let mut g = if tool_disabler {
        tool_disabler_in_play(&board, &Zones::default())
    } else {
        new_game(&board, &Zones::default())
    };
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g
}

#[test]
fn punk_helmet_puts_four_counters_on_the_attacker_of_a_darkness_host() {
    let g = helmet_duel("Carvanha", 0, false);
    assert!(g.damage(OPP) > 0);
    assert_eq!(g.damage(0), 40);
    // Non-Darkness host: no counters.
    let g = helmet_duel("Chikorita", 0, false);
    assert!(g.damage(OPP) > 0);
    assert_eq!(g.damage(0), 0);
    // Attached Tools have no effect under the Tool-disabling Stadium.
    let g = helmet_duel("Carvanha", 0, true);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn punk_helmet_still_fires_when_its_darkness_host_is_knocked_out() {
    // 70 HP Carvanha with 60 damage falls to the 30-damage attack.
    let mut g = helmet_duel("Carvanha", 60, false);
    assert_eq!(g.damage(0), 40);
    assert!(g.view().board[OPP].is_none());
    assert!(g.opp_view().own_discard.contains(&id("Punk Helmet")));
    assert_eq!(g.view().prompt_kind, PromptKind::PromoteBenched);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(id("Yveltal")));
    assert_eq!(g.damage(0), 40);
}

// --- Larry's Skill ---

#[test]
fn larrys_skill_discards_the_hand_then_takes_one_of_each_kind() {
    let zones = Zones {
        hand: &["Larry's Skill", "Ultra Ball", "Rellor"],
        deck_top: &[
            "Yveltal",
            "Lucian",
            "Grass Energy",
            "Ultra Ball",
            "Prism Energy",
        ],
        ..Zones::default()
    };
    let mut g = new_game(&board_with("Rellor", "Dhelmise"), &zones);
    let deck_before = g.view().own_deck_len;
    g.act(play("Larry's Skill"));
    // The whole hand goes, one card at a time and with no way to stop early.
    assert!(!g.legal(Action::Done));
    g.act(choose("Ultra Ball"));
    assert_eq!(g.legal_actions(), [choose("Rellor")]);
    g.act(choose("Rellor"));
    assert!(g.view().own_hand.is_empty());
    // Creature, then Supporter, then Basic Energy; Items and Special Energy never qualify.
    assert!(!g.legal(choose("Ultra Ball")));
    g.act(choose("Yveltal"));
    assert!(!g.legal(choose("Grass Energy")));
    g.act(choose("Lucian"));
    assert!(!g.legal(choose("Prism Energy")));
    g.act(choose("Grass Energy"));
    assert_eq!(g.settle(), 1);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(
        sorted(v.own_hand.clone()),
        ids(&["Yveltal", "Lucian", "Grass Energy"])
    );
    assert_eq!(v.own_deck_len, deck_before - 3);
    assert_eq!(
        sorted(v.own_discard.clone()),
        ids(&["Larry's Skill", "Ultra Ball", "Rellor"])
    );
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand.clone()),
        ids(&["Yveltal", "Lucian", "Grass Energy"])
    );
}

#[test]
fn larrys_skill_may_find_nothing_but_still_shuffles() {
    let zones = Zones {
        hand: &["Larry's Skill"],
        deck_top: &["Ultra Ball"],
        ..Zones::default()
    };
    let mut g = new_game(&board_with("Rellor", "Dhelmise"), &zones);
    let deck_before = g.view().own_deck_len;
    g.act(play("Larry's Skill"));
    for _ in 0..3 {
        g.act(Action::Done);
    }
    assert_eq!(g.settle(), 1);
    let v = g.view();
    assert!(v.own_hand.is_empty());
    assert_eq!(v.own_deck_len, deck_before);
}

// --- Rescue Board ---

#[test]
fn rescue_board_cuts_one_and_waives_retreat_at_thirty_hp_or_less() {
    let board_tool = [card("Rescue Board")];
    let retreat = |damage: u16, disabled: bool| {
        let mut board = board_with("Rellor", "Dhelmise");
        board[0] = SettledBoardSlot {
            damage,
            ..with_tools("Dhelmise", &[], &board_tool)
        };
        board[OWN_BENCH] = basic("Yveltal");
        let g = if disabled {
            tool_disabler_in_play(&board, &Zones::default())
        } else {
            new_game(&board, &Zones::default())
        };
        g.state.effective_retreat_cost(&g.spec, 0)
    };
    // Printed Retreat Cost 3 and 140 HP.
    assert_eq!(retreat(0, false), 2);
    assert_eq!(retreat(100, false), 2, "40 HP remaining");
    assert_eq!(retreat(110, false), 0, "exactly 30 HP remaining");
    assert_eq!(retreat(130, false), 0);
    assert_eq!(retreat(110, true), 3, "disabled Tools grant nothing");

    let mut board = board_with("Rellor", "Dhelmise");
    board[0] = SettledBoardSlot {
        damage: 120,
        ..with_tools("Dhelmise", &[], &board_tool)
    };
    board[OWN_BENCH] = basic("Yveltal");
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Retreat { bench_slot: 1 });
    assert_eq!(g.slot_def(0), Some(id("Yveltal")));
    assert_eq!(g.slot(OWN_BENCH).attached_tools, [id("Rescue Board")]);
}

// --- Scoop Up Cyclone ---

#[test]
fn scoop_up_cyclone_returns_a_creature_and_everything_attached() {
    let mut board = board_with("Dhelmise", "Dhelmise");
    let energy = [card("Grass Energy"), card("Grass Energy")];
    // The ASC 9 printing; the name alone is ambiguous across sets.
    let bayleef = by_printing("ASC", "9");
    let tool = [card("Rescue Board")];
    let under = [card("Chikorita")];
    board[OWN_BENCH] = SettledBoardSlot {
        under_evolutions: &under,
        damage: 30,
        attached_tools: &tool,
        ..slot_card(bayleef, &energy)
    };
    board[OWN_BENCH + 1] = basic("Rellor");
    let zones = Zones {
        hand: &["Scoop Up Cyclone"],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    g.act(play("Scoop Up Cyclone"));
    assert_eq!(
        g.legal_actions(),
        [target(0), target(OWN_BENCH), target(OWN_BENCH + 1)]
    );
    g.act(target(OWN_BENCH));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert!(g.view().board[OWN_BENCH].is_none());
    assert_eq!(
        sorted(v.own_hand.clone()),
        sorted(vec![
            bayleef.0,
            id("Chikorita"),
            id("Grass Energy"),
            id("Grass Energy"),
            id("Rescue Board"),
        ])
    );
    assert_eq!(v.own_discard, [id("Scoop Up Cyclone")]);
}

#[test]
fn scoop_up_cyclone_on_the_active_promotes_and_on_the_last_creature_loses() {
    let mut board = board_with("Dhelmise", "Dhelmise");
    board[OWN_BENCH] = basic("Rellor");
    let zones = Zones {
        hand: &["Scoop Up Cyclone"],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    g.act(play("Scoop Up Cyclone"));
    g.act(target(0));
    assert_eq!(g.view().prompt_kind, PromptKind::PromoteBenched);
    let promote = g.legal_actions()[0];
    g.act(promote);
    assert_eq!(g.slot_def(0), Some(id("Rellor")));
    assert!(g.view().own_hand.contains(&id("Dhelmise")));

    let mut g = new_game(&board_with("Dhelmise", "Dhelmise"), &zones);
    g.act(play("Scoop Up Cyclone"));
    assert_eq!(
        g.act(target(0)),
        StepOutcome::Terminal {
            outcome: MatchOutcome::Winner(Seat::P1)
        }
    );
}

// --- Accompanying Flute ---

#[test]
fn accompanying_flute_benches_revealed_opposing_basics_then_shuffles_the_rest() {
    let zones = Zones {
        hand: &["Accompanying Flute"],
        opp_deck_top: &[
            "Yveltal",
            "Marnie's Morgrem",
            "Rellor",
            "Lucian",
            "Carvanha",
            "Chikorita",
        ],
        ..Zones::default()
    };
    let mut g = new_game(&board_with("Rellor", "Dhelmise"), &zones);
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(play("Accompanying Flute"));
    assert_eq!(
        g.state.chooser(),
        Seat::P0,
        "the user chooses what to bench"
    );
    // Only Basics among the top five; the sixth card is never revealed.
    assert!(g.legal(choose("Yveltal")) && g.legal(choose("Rellor")) && g.legal(choose("Carvanha")));
    assert!(!g.legal(choose("Marnie's Morgrem")) && !g.legal(choose("Lucian")));
    assert!(!g.legal(choose("Chikorita")));
    g.act(choose("Yveltal"));
    g.act(choose("Carvanha"));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(g.slot_def(OPP_BENCH), Some(id("Yveltal")));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(id("Carvanha")));
    assert!(v.board[OPP_BENCH + 2].is_none());
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before - 2);
    assert!(v.own_hand.is_empty());
}

#[test]
fn accompanying_flute_needs_an_opposing_deck() {
    let mut pos = Position::on(board_with("Rellor", "Dhelmise"));
    pos.hand[0] = cards(&["Accompanying Flute"]);
    pos.deck = [cards(&["Rellor"; 5]), vec![]];
    pos.pad = Pad::Discard;
    let g = pos.game();
    assert_eq!(g.opp_view().own_deck_len, 0);
    assert!(!g.legal(play("Accompanying Flute")));
}

// --- N's Plan ---

#[test]
fn ns_plan_needs_energy_on_the_bench() {
    let mut board = board_with("Dhelmise", "Dhelmise");
    let active_energy = [card("Psychic Energy")];
    board[0] = slot("Dhelmise", &active_energy);
    board[OWN_BENCH] = basic("Rellor");
    let zones = Zones {
        hand: &["N's Plan"],
        ..Zones::default()
    };
    assert!(!new_game(&board, &zones).legal(play("N's Plan")));
}

#[test]
fn ns_plan_moves_up_to_two_energy_from_the_bench_to_the_active() {
    let mut board = board_with("Dhelmise", "Dhelmise");
    let rellor_energy = [card("Grass Energy"), card("Grass Energy")];
    let yveltal_energy = [card("Psychic Energy")];
    board[OWN_BENCH] = slot("Rellor", &rellor_energy);
    board[OWN_BENCH + 1] = slot("Yveltal", &yveltal_energy);
    let zones = Zones {
        hand: &["N's Plan"],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    g.act(play("N's Plan"));
    // At least one Energy must move once played; the Active is never a source.
    assert!(!g.legal(Action::Done));
    assert!(!g.legal(target(0)));
    g.act(target(OWN_BENCH));
    g.act(choose("Grass Energy"));
    assert_eq!(g.legal_actions(), [target(0)]);
    g.act(target(0));
    assert!(g.legal(Action::Done));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Psychic Energy"));
    g.act(target(0));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main, "the second move ends the effect");
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Psychic Energy"]));
    assert_eq!(g.energy(OWN_BENCH), [id("Grass Energy")]);
    assert!(g.energy(OWN_BENCH + 1).is_empty());

    // Stopping after one move.
    let mut g = new_game(&board, &zones);
    g.act(play("N's Plan"));
    g.act(target(OWN_BENCH));
    g.act(choose("Grass Energy"));
    g.act(target(0));
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), [id("Grass Energy")]);
}

// --- Sparkling Crystal ---

#[test]
fn sparkling_crystal_waives_one_energy_for_tera_hosts_only() {
    let crystal = [card("Sparkling Crystal")];
    let attack_legal = |host: &str, tool: bool, disabled: bool| {
        let mut board = board_with("Rellor", "Dhelmise");
        board[0] = with_tools(host, &[], if tool { &crystal } else { &[] });
        let g = if disabled {
            tool_disabler_in_play(&board, &Zones::default())
        } else {
            new_game(&board, &Zones::default())
        };
        g.legal(ATTACK_0)
    };
    // Both first attacks cost exactly one Energy.
    assert!(!attack_legal("Wellspring Mask Ogerpon ex", false, false));
    assert!(attack_legal("Wellspring Mask Ogerpon ex", true, false));
    assert!(!attack_legal("Wellspring Mask Ogerpon ex", true, true));
    assert!(!attack_legal("Dhelmise", true, false));
}
