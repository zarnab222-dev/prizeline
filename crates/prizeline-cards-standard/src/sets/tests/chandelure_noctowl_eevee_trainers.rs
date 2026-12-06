//! Card behavior tests for the `chandelure_noctowl_eevee_trainers` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::author::{cost_c, cost_p};
use crate::test_harness::*;
use crate::traits::{TRAIT_LILLIE, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, all_standard_cards, compile_standard_card_pool, parse_and_validate_standard_deck,
    resolve_printing,
    worlds_2026::{render_card_text, resolved_deck_def_ids},
};
use prizeline_core::{
    Action, CardDefId, EnergyCost, FormatConfig, Instr, MatchSpec, Phase, PromptKind, PublicEvent,
    Seat, SettledBoardSlot, Stage, Supertype, TrainerKind as CoreTrainerKind,
};
use prizeline_core::{Element, TriggerKind};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SCR", "114"),
    ("SCR", "115"),
    ("SSP", "189"),
    ("SFA", "50"),
    ("JTG", "66"),
    ("PBL", "36"),
    ("SCR", "63"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "78", "SCR", "115"),
    alias("SVP", "141", "SCR", "115"),
];

const ACCEPT: Action = Action::ChooseCount { count: 1 };

#[derive(Default)]
struct Zones<'a> {
    deck_top: &'a [&'a str],
    hand: &'a [&'a str],
    discard: &'a [&'a str],
    opp_hand: &'a [&'a str],
}

/// Settled turn-3 Main phase for P0; decks are padded with Psychic Energy below the
/// listed top cards.
fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 17;
    pos.hand = [cards(zones.hand), cards(zones.opp_hand)];
    pos.discard[0] = cards(zones.discard);
    pos.deck[0] = cards(zones.deck_top);
    pos.game()
}

/// Resolve every pending chance node: single-outcome nodes take outcome 0, coin flips
/// consume `coins` in order (`1` = heads, `0` = tails). Returns how many shuffles ran.
fn resolve(game: &mut Game, coins: &[u16]) -> usize {
    let mut coins = coins.iter().copied();
    let mut shuffles = 0;
    while game.state.phase() == Phase::AwaitChance {
        let is_coin = game.state.snapshot().apply_chance(&game.spec, 1).is_ok();
        let outcome = if is_coin {
            coins.next().expect("unexpected coin flip")
        } else {
            shuffles += 1;
            0
        };
        game.chance(outcome);
    }
    assert_eq!(coins.next(), None, "unused coin outcomes");
    shuffles
}

#[test]
fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
    let pool = compile_standard_card_pool().unwrap();
    let fillers = [id("Litwick"); 60];
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs.clone(),
        pool.programs.clone(),
        pool.predicates.clone(),
        &fillers,
        &fillers,
    )
    .unwrap();
    assert_eq!(entries().len(), 7);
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
        "4 Hoothoot SCR 114\n2 Noctowl SCR 115\n1 Noctowl PRE 78\n1 Noctowl SVP 141\n4 Tera Orb SSP 189\n4 Eevee SFA 50\n4 Lillie's Cutiefly JTG 66\n4 Litwick PBL 36\n4 Comfey SCR 63\n32 Psychic Energy MEE 13",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    assert_eq!(deck.len(), 60);
    assert_eq!(deck.iter().filter(|&&d| d == id("Noctowl")).count(), 4);
}

#[test]
fn compiled_faces_match_the_printings() {
    use Element::{Colorless, Darkness, Fighting, Lightning, Metal, Psychic};
    let pool = compile_standard_card_pool().unwrap();
    let def = |name: &str| &pool.card_defs[id(name).0 as usize];
    #[allow(clippy::type_complexity)]
    let faces: [(
        &str,
        Stage,
        Element,
        u16,
        Option<Element>,
        Option<Element>,
        u8,
        &[(EnergyCost, u16)],
    ); 6] = [
        (
            "Hoothoot",
            Stage::Basic,
            Colorless,
            70,
            Some(Lightning),
            Some(Fighting),
            1,
            &[(cost_c(1), 0)],
        ),
        (
            "Noctowl",
            Stage::Stage1,
            Colorless,
            100,
            Some(Lightning),
            Some(Fighting),
            1,
            &[(cost_c(2), 60)],
        ),
        (
            "Eevee",
            Stage::Basic,
            Colorless,
            70,
            Some(Fighting),
            None,
            1,
            &[(cost_c(1), 0), (cost_c(2), 20)],
        ),
        (
            "Lillie's Cutiefly",
            Stage::Basic,
            Psychic,
            30,
            Some(Metal),
            None,
            0,
            &[(cost_p(), 0)],
        ),
        (
            "Litwick",
            Stage::Basic,
            Psychic,
            70,
            Some(Darkness),
            Some(Fighting),
            1,
            &[(cost_p(), 20)],
        ),
        (
            "Comfey",
            Stage::Basic,
            Psychic,
            70,
            Some(Metal),
            None,
            1,
            &[(cost_p(), 0), (cost_p(), 20)],
        ),
    ];
    for (name, stage, element, hp, weakness, resistance, retreat, attacks) in faces {
        let d = def(name);
        assert_eq!(d.supertype, Supertype::Creature, "{name}");
        assert_eq!(d.stage, Some(stage), "{name}");
        assert_eq!(d.element, element, "{name}");
        assert_eq!(
            (d.hp, d.weakness, d.resistance, d.retreat_cost),
            (hp, weakness, resistance, retreat),
            "{name}"
        );
        assert_eq!(d.prize_value, 1, "{name}");
        assert!(!d.has_rule_box && !d.is_tera && !d.is_ace_spec, "{name}");
        assert!(d.ability.is_none(), "{name}");
        let got = d
            .attacks
            .iter()
            .flatten()
            .map(|a| (a.cost, a.base_damage))
            .collect::<Vec<_>>();
        assert_eq!(got, attacks, "{name}");
    }
    assert_eq!(def("Lillie's Cutiefly").trait_mask, TRAIT_LILLIE);
    assert_eq!(
        def("Noctowl").evolves_from_species,
        Some(def("Hoothoot").species_id)
    );
    let jewel = def("Noctowl").trigger.unwrap();
    assert_eq!(
        (jewel.kind, jewel.optional, jewel.named_group_bit),
        (TriggerKind::OnEvolveFromHand, true, None)
    );
    for name in [
        "Hoothoot",
        "Eevee",
        "Lillie's Cutiefly",
        "Litwick",
        "Comfey",
    ] {
        assert!(def(name).trigger.is_none(), "{name}");
    }

    let orb = def("Tera Orb");
    assert_eq!(orb.supertype, Supertype::Trainer);
    assert_eq!(orb.trainer_kind, Some(CoreTrainerKind::Item));
    assert!(!orb.is_ace_spec && orb.trainer_program.is_some());
}

#[test]
fn tera_orb_filter_covers_every_tera_printing_in_the_pool() {
    // Tera Orb filters on the Tera trait bit; every `is_tera` printing must carry it.
    for entry in all_standard_cards() {
        assert_eq!(
            entry.is_tera,
            entry.trait_mask & TRAIT_TERA != 0,
            "{} {}/{}",
            entry.canonical_name,
            entry.canonical_set,
            entry.canonical_number
        );
    }
}

#[test]
fn hoothoot_deals_ten_per_heads_over_three_coins() {
    let energy = [card("Psychic Energy")];
    let mut board = board_with("Hoothoot", "Dhelmise");
    board[0].attached_energy = &energy;
    for (coins, expected) in [
        ([1, 1, 1], 30),
        ([1, 0, 1], 20),
        ([0, 0, 1], 10),
        ([0, 0, 0], 0),
    ] {
        let mut g = new_game(&board, &Zones::default());
        g.act(ATTACK_0);
        resolve(&mut g, &coins);
        assert_eq!(g.damage(OPP), expected, "{coins:?}");
    }
}

fn noctowl_game(tera_on_bench: bool, top: &[&str]) -> Game {
    let mut board = board_with("Hoothoot", "Dhelmise");
    if tera_on_bench {
        board[1] = basic("Cornerstone Mask Ogerpon ex");
    }
    new_game(
        &board,
        &Zones {
            hand: &["Noctowl"],
            deck_top: top,
            ..Zones::default()
        },
    )
}

const EVOLVE_NOCTOWL: fn() -> Action = || Action::Evolve {
    def_id: id("Noctowl"),
    slot: 0,
};

#[test]
fn noctowl_searches_two_trainers_only_with_a_tera_creature_in_play() {
    let top = ["Tera Orb", "Litwick", "Ultra Ball", "Fire Energy", "Hassel"];

    // No friendly Tera creature: the trigger never offers itself.
    let mut g = noctowl_game(false, &top);
    g.act(EVOLVE_NOCTOWL());
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        g.view().board[0].as_ref().unwrap().root_def,
        Some(id("Noctowl"))
    );

    // An opposing Tera creature does not satisfy "your" Tera condition.
    let mut board = board_with("Hoothoot", "Cornerstone Mask Ogerpon ex");
    board[1] = basic("Litwick");
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Noctowl"],
            deck_top: &top,
            ..Zones::default()
        },
    );
    g.act(EVOLVE_NOCTOWL());
    assert_eq!(g.view().phase, Phase::Main);

    // Declining keeps the deck untouched.
    let mut g = noctowl_game(true, &top);
    let deck_before = g.view().own_deck_len;
    g.act(EVOLVE_NOCTOWL());
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(Action::ChooseCount { count: 0 });
    assert_eq!(resolve(&mut g, &[]), 0);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.view().own_deck_len, deck_before);

    // Accepting: restricted search (Done allowed at once), Trainers only, at most two.
    let mut g = noctowl_game(true, &top);
    g.act(EVOLVE_NOCTOWL());
    g.act(ACCEPT);
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Litwick")));
    assert!(!g.legal(choose("Fire Energy")));
    g.act(choose("Tera Orb"));
    g.act(choose("Hassel"));
    assert_eq!(resolve(&mut g, &[]), 1);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    let mut hand = v.own_hand.clone();
    hand.sort();
    let mut expected = vec![id("Tera Orb"), id("Hassel")];
    expected.sort();
    assert_eq!(hand, expected);
    assert_eq!(v.own_deck_len, deck_before - 2);
    for name in ["Tera Orb", "Hassel"] {
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id(name),
        }));
    }

    // Finding nothing still shuffles: the deck was searched.
    let mut g = noctowl_game(true, &top);
    g.act(EVOLVE_NOCTOWL());
    g.act(ACCEPT);
    g.act(Action::Done);
    assert_eq!(resolve(&mut g, &[]), 1);
    assert!(g.view().own_hand.is_empty());
}

#[test]
fn noctowl_trigger_is_skipped_on_an_empty_deck_and_speed_wing_hits_for_sixty() {
    let mut board = board_with("Hoothoot", "Dhelmise");
    board[1] = basic("Cornerstone Mask Ogerpon ex");
    // 2 in play + 6 Prizes + 1 in hand + 51 discarded = 60: the deck is empty.
    let discard = vec!["Psychic Energy"; 51];
    let mut g = new_game(
        &board,
        &Zones {
            hand: &["Noctowl"],
            discard: &discard,
            ..Zones::default()
        },
    );
    assert_eq!(g.view().own_deck_len, 0);
    g.act(EVOLVE_NOCTOWL());
    assert_eq!(g.view().phase, Phase::Main);

    let energy = cards(&["Psychic Energy", "Psychic Energy"]);
    let under = [card("Hoothoot")];
    let mut board = board_with("Hoothoot", "Dhelmise");
    board[0] = SettledBoardSlot {
        root: Some(card("Noctowl")),
        under_evolutions: &under,
        attached_energy: &energy,
        turn_entered: 1,
        ..SettledBoardSlot::default()
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn tera_orb_finds_at_most_one_tera_creature_and_reveals_it() {
    let board = board_with("Litwick", "Dhelmise");
    let top = [
        "Fezandipiti ex",
        "Litwick",
        "Cornerstone Mask Ogerpon ex",
        "Tera Orb",
    ];
    let zones = Zones {
        hand: &["Tera Orb"],
        deck_top: &top,
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck_before = g.view().own_deck_len;
    g.act(Action::PlayTrainer {
        def_id: id("Tera Orb"),
    });
    assert!(g.legal(Action::Done), "restricted search may find nothing");
    assert!(!g.legal(choose("Fezandipiti ex")), "rule box but not Tera");
    assert!(!g.legal(choose("Litwick")));
    assert!(!g.legal(choose("Tera Orb")));
    g.act(choose("Cornerstone Mask Ogerpon ex"));
    assert_eq!(resolve(&mut g, &[]), 1);
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!(v.own_hand, [id("Cornerstone Mask Ogerpon ex")]);
    assert_eq!(v.own_deck_len, deck_before - 1);
    assert_eq!(v.own_discard, [id("Tera Orb")]);
    assert!(v.public_events.contains(&PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Cornerstone Mask Ogerpon ex"),
    }));

    // Empty deck: unplayable for zero effect.
    let discard = vec!["Psychic Energy"; 52];
    let g = new_game(
        &board,
        &Zones {
            hand: &["Tera Orb"],
            discard: &discard,
            ..Zones::default()
        },
    );
    assert_eq!(g.view().own_deck_len, 0);
    assert!(!g.legal(Action::PlayTrainer {
        def_id: id("Tera Orb")
    }));
}

#[test]
fn eevee_takes_up_to_three_basic_energy_of_distinct_types() {
    let energy = [card("Psychic Energy")];
    let mut board = board_with("Eevee", "Dhelmise");
    board[0].attached_energy = &energy;
    let top = [
        "Fire Energy",
        "Fire Energy",
        "Water Energy",
        "Enriching Energy",
        "Grass Energy",
        "Lightning Energy",
        "Litwick",
    ];
    let zones = Zones {
        deck_top: &top,
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck_before = g.view().own_deck_len;
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done), "restricted search may find nothing");
    assert!(!g.legal(choose("Enriching Energy")), "Special Energy");
    assert!(!g.legal(choose("Litwick")));
    g.act(choose("Fire Energy"));
    assert!(!g.legal(choose("Fire Energy")), "types must differ");
    g.act(choose("Water Energy"));
    g.act(choose("Grass Energy"));
    assert_eq!(resolve(&mut g, &[]), 1);
    let v = g.view();
    let mut hand = v.own_hand.clone();
    hand.sort();
    let mut expected = vec![id("Fire Energy"), id("Water Energy"), id("Grass Energy")];
    expected.sort();
    assert_eq!(hand, expected);
    assert_eq!(v.own_deck_len, deck_before - 3);
    for name in ["Fire Energy", "Water Energy", "Grass Energy"] {
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id(name),
        }));
    }
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn eevee_search_on_an_empty_deck_neither_prompts_nor_shuffles_and_headbutt_hits() {
    let energy = cards(&["Psychic Energy", "Psychic Energy"]);
    let mut board = board_with("Eevee", "Dhelmise");
    board[0].attached_energy = &energy;
    // 1 in play + 2 attached + 6 Prizes + 51 discarded = 60: the deck is empty.
    let discard = vec!["Psychic Energy"; 51];
    let mut g = new_game(
        &board,
        &Zones {
            discard: &discard,
            ..Zones::default()
        },
    );
    assert_eq!(g.view().own_deck_len, 0);
    let program = g.spec.def(id("Eevee")).attacks[0].unwrap().program.unwrap();
    assert!(g.spec.program(program).preconditions.is_empty());
    g.act(ATTACK_0);
    assert_eq!(resolve(&mut g, &[]), 0);
    assert_eq!(g.damage(OPP), 0);
    assert_ne!(
        g.view().active_seat,
        Seat::P0,
        "turn passed without a prompt"
    );

    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn lillies_cutiefly_heals_ten_from_itself() {
    let energy = [card("Psychic Energy")];
    let mut board = board_with("Lillie's Cutiefly", "Dhelmise");
    board[0].attached_energy = &energy;
    board[0].damage = 20;
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 10);
    assert_eq!(g.damage(OPP), 0);
    let program = g.spec.def(id("Lillie's Cutiefly")).attacks[0]
        .unwrap()
        .program
        .unwrap();
    assert_eq!(
        g.spec.program(program).instrs,
        [Instr::HealActive { amount: 10 }, Instr::Halt]
    );
}

#[test]
fn litwick_hits_for_twenty() {
    let energy = [card("Psychic Energy")];
    let mut board = board_with("Litwick", "Dhelmise");
    board[0].attached_energy = &energy;
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn comfey_makes_both_seats_draw_three_and_play_rough_adds_twenty_on_heads() {
    let energy = [card("Psychic Energy")];
    let mut board = board_with("Comfey", "Dhelmise");
    board[0].attached_energy = &energy;
    let zones = Zones {
        hand: &["Litwick"],
        opp_hand: &["Litwick", "Comfey"],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let (own_deck, opp_deck) = (g.view().own_deck_len, g.view().opp_deck_len);
    g.act(ATTACK_0);
    resolve(&mut g, &[]);
    let v = g.view();
    assert_eq!(v.own_hand.len(), 1 + 3);
    assert_eq!(v.own_deck_len, own_deck - 3);
    // The opponent drew three from the attack, then one for its new turn.
    let opp = g.opp_view();
    assert_eq!((opp.active_seat, opp.turn), (Seat::P1, 4));
    assert_eq!(opp.own_deck_len, opp_deck - 3 - 1);
    assert_eq!(opp.own_hand.len(), 2 + 3 + 1);
    assert_eq!(g.damage(OPP), 0);

    for (coin, expected) in [(1, 40), (0, 20)] {
        let mut g = new_game(&board, &zones);
        g.act(ATTACK_1);
        resolve(&mut g, &[coin]);
        assert_eq!(g.damage(OPP), expected);
    }
}
