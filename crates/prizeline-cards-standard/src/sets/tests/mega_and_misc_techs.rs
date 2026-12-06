//! Card behavior tests for the `mega_and_misc_techs` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::author::cost_c;
use crate::test_harness::*;
use crate::traits::{TRAIT_MEGA, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
    worlds_2026::{render_card_text, resolved_deck_def_ids},
};
use prizeline_core::{
    Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, PassiveEffect, Phase, PublicEvent,
    Seat, SettledBoardSlot, Stage, Supertype, TrainerKind as CoreTrainerKind,
};
use prizeline_core::{Element, EnergyCost};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("ASC", "172"),
    ("DLR", "80"),
    ("ASC", "185"),
    ("MEG", "86"),
    ("PBL", "48"),
    ("ASC", "152"),
    ("SSP", "119"),
    ("PBL", "42"),
    ("PBL", "43"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "253", "ASC", "172"),
    alias("DLR", "115", "DLR", "80"),
    alias("ASC", "257", "ASC", "185"),
    alias("ASC", "291", "ASC", "185"),
];

fn new_game(board: &Board<'_>, deck_top: &[Card], hand: &[Card]) -> Game {
    game_with_zones(board, [deck_top, &[]], [hand, &[]])
}

/// Turn-3 P0 Main; each deck is padded with Psychic Energy below its `deck_tops` entry.
fn game_with_zones(board: &Board<'_>, deck_tops: [&[Card]; 2], hands: [&[Card]; 2]) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 23;
    pos.deck = deck_tops.map(<[Card]>::to_vec);
    pos.hand = hands.map(<[Card]>::to_vec);
    pos.game()
}

#[test]
fn verified_printings_and_aliases_compile_verify_render_and_import() {
    let pool = compile_standard_card_pool().unwrap();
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
        let def = &pool.card_defs[idx];
        let text = render_card_text(entry, def, &pool.programs);
        assert_eq!(text, pool.card_text[idx]);
        assert!(
            !text.trim().is_empty() && !text.contains("No effect."),
            "{text}"
        );
        assert!(entries().iter().all(|e| !text.contains(e.canonical_name)));
        let programs = def
            .attacks
            .iter()
            .flatten()
            .map(|a| a.program.unwrap())
            .chain(def.ability.and_then(|a| a.program))
            .chain(def.trainer_program)
            .collect::<Vec<_>>();
        assert!(!programs.is_empty() && def.passive == PassiveEffect::None);
        for pid in programs {
            let program = &pool.programs[pid.0 as usize];
            verify_program(program).unwrap();
            assert!(!render_program_text(program).trim().is_empty());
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
        "2 Mega Audino ex ASC 172\n1 Mega Audino ex ASC 253\n2 Azurill DLR 80\n1 Azurill DLR 115\n2 Canari ASC 185\n1 Canari ASC 257\n1 Canari ASC 291\n50 Psychic Energy MEE 13",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    assert_eq!(deck.len(), 60);
    for (name, copies) in [("Mega Audino ex", 3), ("Azurill", 3), ("Canari", 4)] {
        assert_eq!(deck.iter().filter(|&&d| d == id(name)).count(), copies);
    }
    MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &deck,
        &deck,
    )
    .unwrap();
}

#[test]
fn compiled_stats_and_attack_costs_match_the_printings() {
    let pool = compile_standard_card_pool().unwrap();
    let def = |name: &str| &pool.card_defs[id(name).0 as usize];
    for (name, hp, retreat, prize, rule_box, traits, attacks) in [
        (
            "Mega Audino ex",
            270,
            1,
            3,
            true,
            TRAIT_MEGA,
            vec![(cost_c(1), 0), (cost_c(3), 20)],
        ),
        ("Azurill", 30, 0, 1, false, 0, vec![(EnergyCost::FREE, 0)]),
    ] {
        let d = def(name);
        assert_eq!(d.supertype, Supertype::Creature);
        assert_eq!(d.stage, Some(Stage::Basic));
        assert_eq!(d.element, Element::Colorless);
        assert_eq!(d.hp, hp);
        assert_eq!(d.weakness, Some(Element::Fighting));
        assert_eq!(d.resistance, None);
        assert_eq!(d.retreat_cost, retreat);
        assert_eq!(d.prize_value, prize);
        assert_eq!(d.has_rule_box, rule_box);
        assert_eq!(d.trait_mask, traits);
        assert!(!d.is_tera && !d.is_ace_spec);
        assert!(d.ability.is_none() && d.evolves_from_species.is_none());
        let compiled = d
            .attacks
            .iter()
            .flatten()
            .map(|a| {
                assert!(a.program.is_some());
                (a.cost, a.base_damage)
            })
            .collect::<Vec<_>>();
        assert_eq!(compiled, attacks);
    }
    let d = def("Canari");
    assert_eq!(d.supertype, Supertype::Trainer);
    assert_eq!(d.trainer_kind, Some(CoreTrainerKind::Supporter));
    assert!(d.trainer_program.is_some() && !d.is_ace_spec);
}

/// Board with an Audino carrying one Energy, one friendly Bench creature, and a sturdy
/// opposing Active.
fn audino_board<'a>(audino_energy: &'a [Card], opp_energy: &'a [Card]) -> Board<'a> {
    let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    board[0] = SettledBoardSlot {
        attached_energy: audino_energy,
        ..basic("Mega Audino ex")
    };
    board[1] = basic("Azurill");
    board[OPP] = SettledBoardSlot {
        attached_energy: opp_energy,
        ..basic("Dhelmise")
    };
    board
}

#[test]
fn kaleidowaltz_flips_all_coins_before_one_search_capped_at_two_per_heads() {
    let one: &[Card] = &[card("Psychic Energy")];
    let top = [card("Darkness Energy"); 8];
    for coins in 0u8..8 {
        let flips =
            [coins & 4, coins & 2, coins & 1].map(|bit| if bit != 0 { HEADS } else { TAILS });
        let heads = flips.iter().filter(|&&f| f == HEADS).count();
        let mut g = new_game(&audino_board(one, &[]), &top, &[]);
        g.act(Action::Attack { attack_idx: 0 });
        for flip in flips {
            g.chance(flip);
        }
        if heads == 0 {
            // No search and no shuffle on 0 heads.
            assert_eq!(g.state.phase(), Phase::Main, "0 heads skips shuffle");
        } else {
            for n in 0..2 * heads {
                assert!(g.legal(Action::Done), "the search minimum is zero");
                assert!(!g.legal(Action::ChooseCardDef {
                    def_id: id("Mega Audino ex")
                }));
                g.act(choose("Darkness Energy"));
                let slot = if n % 2 == 0 { 0 } else { 1 };
                assert!(g.legal(Action::ChooseSlot { slot: 1 }));
                g.act(Action::ChooseSlot { slot });
            }
            g.chance(0);
        }
        assert_eq!(g.state.phase(), Phase::Main, "{flips:?}");
        assert_eq!(
            g.energy(0).len() + g.energy(1).len(),
            1 + 2 * heads,
            "{flips:?}"
        );
        assert_eq!(g.energy(1).len(), heads, "{flips:?}");
    }
}

#[test]
fn kaleidowaltz_search_may_stop_early_and_still_randomizes_the_deck() {
    let one: &[Card] = &[card("Psychic Energy")];
    let mut g = new_game(&audino_board(one, &[]), &[card("Darkness Energy"); 6], &[]);
    let deck = g.view().own_deck_len;
    g.act(Action::Attack { attack_idx: 0 });
    for _ in 0..3 {
        g.chance(HEADS);
    }
    g.act(choose("Darkness Energy"));
    g.act(Action::ChooseSlot { slot: 1 });
    g.act(Action::Done);
    g.chance(0);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.view().own_deck_len, deck - 1);
    assert_eq!(g.energy(1).len(), 1);
}

#[test]
fn ear_force_adds_eighty_per_energy_unit_on_the_opposing_active() {
    let three: &[Card] = &[card("Psychic Energy"); 3];
    let dark = [card("Darkness Energy")];
    let dark_fire = [card("Darkness Energy"), card("Fire Energy")];
    let opp: [&[Card]; 3] = [&[], &dark, &dark_fire];
    for (energy, expected) in opp.into_iter().zip([20, 100, 180]) {
        let mut g = new_game(&audino_board(three, energy), &[], &[]);
        g.spec.card_defs[id("Dhelmise").0 as usize].hp = 400;
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, expected);
    }
}

#[test]
fn azurill_attaches_one_energy_card_only_to_a_benched_creature() {
    let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    board[0] = basic("Azurill");
    board[OPP] = basic("Dhelmise");
    let top = [
        card("Enriching Energy"),
        card("Ultra Ball"),
        card("Dhelmise"),
    ];

    // Without a Bench there is no destination: neither search nor shuffle occurs.
    let mut lone = new_game(&board, &top, &[]);
    let deck = lone.view().own_deck_len;
    lone.act(Action::Attack { attack_idx: 0 });
    assert_eq!(lone.state.phase(), Phase::Main);
    assert_eq!(lone.view().own_deck_len, deck);
    assert_eq!(lone.energy(0).len(), 0);

    board[1] = basic("Mega Audino ex");
    board[2] = basic("Azurill");
    let mut g = new_game(&board, &top, &[]);
    g.act(Action::Attack { attack_idx: 0 });
    assert!(g.legal(Action::Done));
    for not_energy in ["Ultra Ball", "Dhelmise"] {
        assert!(!g.legal(Action::ChooseCardDef {
            def_id: id(not_energy)
        }));
    }
    g.act(choose("Enriching Energy"));
    let slots = g.view().legal_actions;
    assert_eq!(
        slots,
        [
            Action::ChooseSlot { slot: 1 },
            Action::ChooseSlot { slot: 2 }
        ]
    );
    g.act(Action::ChooseSlot { slot: 2 });
    g.chance(0);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(
        g.view().board[2].as_ref().unwrap().attached_energy,
        [id("Enriching Energy")]
    );
    assert_eq!(g.view().own_deck_len, deck - 1 - 2);
    assert_eq!(g.view().own_hand.len(), 0, "a deck attach never draws");
}

fn trainer_board() -> [SettledBoardSlot<'static>; MAX_BOARD_SLOTS] {
    let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    board[0] = basic("Azurill");
    board[OPP] = basic("Dhelmise");
    board
}

fn attack_board<'a>(
    attacker: &str,
    energy: &'a [(CardDefId, i32)],
) -> [SettledBoardSlot<'a>; MAX_BOARD_SLOTS] {
    let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    board[0] = SettledBoardSlot {
        attached_energy: energy,
        ..basic(attacker)
    };
    board[OPP] = basic("Mega Audino ex");
    board
}

#[test]
fn mega_and_tera_printings_resolve_with_their_rule_boxes_and_evolution_species() {
    use Element::{Darkness, Dragon, Grass};
    let pool = compile_standard_card_pool().unwrap();
    for (set, num, name, element, hp, retreat, weakness, base) in [
        (
            "MEG",
            "86",
            "Mega Absol ex",
            Darkness,
            280,
            2,
            Some(Grass),
            None,
        ),
        (
            "PBL",
            "48",
            "Mega Darkrai ex",
            Darkness,
            280,
            2,
            Some(Grass),
            None,
        ),
        (
            "ASC",
            "152",
            "Mega Dragonite ex",
            Dragon,
            370,
            2,
            None,
            Some("Dragonair"),
        ),
        (
            "SSP",
            "119",
            "Hydreigon ex",
            Darkness,
            330,
            3,
            Some(Grass),
            Some("Zweilous"),
        ),
    ] {
        let idx = resolve_printing(&PrintingId::new(set, num)).unwrap();
        let def = &pool.card_defs[idx];
        assert_eq!(def.id, id(name));
        assert_eq!(
            (def.element, def.hp, def.retreat_cost),
            (element, hp, retreat)
        );
        assert_eq!((def.weakness, def.resistance), (weakness, None));
        assert_eq!(
            def.stage,
            Some(if base.is_some() {
                Stage::Stage2
            } else {
                Stage::Basic
            })
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|name| pool.card_defs[id(name).0 as usize].species_id)
        );
        let tera = name == "Hydreigon ex";
        assert!(def.has_rule_box);
        assert_eq!(def.is_tera, tera);
        assert_eq!(
            (def.trait_mask, def.prize_value),
            if tera {
                (TRAIT_TERA, 2)
            } else {
                (TRAIT_MEGA, 3)
            }
        );
    }
}

#[test]
fn absol_requires_exactly_six_counters_for_an_effect_ko() {
    let energy = [card("Darkness Energy"), card("Fire Energy")];
    for damage in [50, 60, 70] {
        let mut board = attack_board("Mega Absol ex", &energy);
        board[OPP].damage = damage;
        board[OPP + 1] = basic("Azurill");
        let mut g = new_game(&board, &[], &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(
            g.view().opp_discard.contains(&id("Mega Audino ex")),
            damage == 60
        );
        assert!(!g.state.settled_main_history().ko_by_attack[1]);
        if damage != 60 {
            assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, damage);
        }
    }
}

#[test]
fn absol_hits_even_with_an_empty_hand_and_must_discard_one_from_a_revealed_hand() {
    let energy = [card("Darkness Energy"); 3];
    let board = attack_board("Mega Absol ex", &energy);
    let hand = [card("Ultra Ball"), card("Fire Energy")];
    for len in 0..=2 {
        let mut g = game_with_zones(&board, [&[], &[]], [&[], &hand[..len]]);
        assert!(g.view().opp_revealed_hand.is_empty());
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 200);
        if len != 0 {
            let revealed = g.view().opp_revealed_hand;
            assert_eq!(revealed.len(), len);
            for &(def_id, _) in &hand[..len] {
                assert!(revealed.contains(&def_id) && g.legal(Action::ChooseCardDef { def_id }));
            }
            assert!(!g.legal(Action::Done));
            g.act(Action::ChooseCardDef {
                def_id: hand[len - 1].0,
            });
            assert_eq!(g.view().opp_discard, [hand[len - 1].0]);
        }
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.view().opp_hand_len as usize, len.saturating_sub(1) + 1);
    }
}

#[test]
fn darkrai_counts_only_friendly_bench_damage_and_applies_the_bonus_once() {
    let energy = [card("Darkness Energy"); 2];
    for active_damage in [0, 10] {
        for damaged_bench in 0..=2 {
            let mut board = attack_board("Mega Darkrai ex", &energy);
            board[0].damage = active_damage;
            for slot in &mut board[1..1 + damaged_bench] {
                *slot = SettledBoardSlot {
                    damage: 10,
                    ..basic("Azurill")
                };
            }
            board[OPP + 1] = SettledBoardSlot {
                damage: 10,
                ..basic("Azurill")
            };
            let mut g = new_game(&board, &[], &[]);
            g.act(Action::Attack { attack_idx: 0 });
            let expected = if damaged_bench > 0 { 220 } else { 110 };
            assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, expected);
        }
    }
}

#[test]
fn darkrai_checks_all_five_conditions_before_effect_ko() {
    use prizeline_core::{COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED};
    let energy = [card("Darkness Energy"); 3];
    for condition in [
        0,
        COND_ASLEEP,
        COND_BURNED,
        COND_CONFUSED,
        COND_PARALYZED,
        COND_POISONED,
    ] {
        let mut board = attack_board("Mega Darkrai ex", &energy);
        board[OPP].special_conditions = condition;
        board[OPP + 1] = basic("Azurill");
        let mut g = new_game(&board, &[], &[]);
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(
            g.view().opp_discard.contains(&id("Mega Audino ex")),
            condition != 0
        );
        assert!(!g.state.settled_main_history().ko_by_attack[1]);
    }
}

#[test]
fn dragonite_switches_once_per_copy_from_either_position() {
    let chain = [card("Dragonair"), card("Dratini")];
    let mut board = attack_board("Mega Dragonite ex", &[]);
    board[0].under_evolutions = &chain;
    let alone = new_game(&board, &[], &[]);
    assert!(!alone.legal(Action::UseAbility { slot: 0 }));
    board[1] = board[0];
    board[2] = basic("Azurill");
    let mut g = new_game(&board, &[], &[]);
    g.act(Action::UseAbility { slot: 1 });
    // The benched ability source may bring up a different creature.
    g.act(Action::ChooseSlot { slot: 2 });
    assert_eq!(
        g.view().board[0].as_ref().unwrap().root_def,
        Some(id("Azurill"))
    );
    assert!(!g.legal(Action::UseAbility { slot: 1 }));
    g.act(Action::UseAbility { slot: 2 });
    g.act(Action::ChooseSlot { slot: 2 });
    assert!(!g.legal(Action::UseAbility { slot: 0 }));

    let mut g = new_game(&board, &[], &[]);
    g.act(Action::UseAbility { slot: 0 });
    g.act(Action::ChooseSlot { slot: 1 });
    assert!(g.legal(Action::UseAbility { slot: 0 }));
    assert!(!g.legal(Action::UseAbility { slot: 1 }));
}

#[test]
fn dragonite_discards_two_units_after_damage_including_a_single_double_energy() {
    let chain = [card("Dragonair"), card("Dratini")];
    let water = card("Water Energy");
    let lightning = card("Lightning Energy");
    let double = card("Neo Upper Energy");
    for (energy, discard) in [
        (
            vec![water, lightning, lightning],
            vec![lightning, lightning],
        ),
        (vec![water, double], vec![double]),
    ] {
        let mut board = attack_board("Mega Dragonite ex", &energy);
        board[0].under_evolutions = &chain;
        board[OPP] = board[0];
        let mut g = new_game(&board, &[], &[]);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 330);
        for &(def_id, _) in &discard {
            assert!(!g.legal(Action::Done));
            g.act(Action::ChooseCardDef { def_id });
        }
        if discard.len() == 1 {
            g.act(Action::Done);
        }
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(
            g.view().board[0].as_ref().unwrap().attached_energy,
            [water.0]
        );
        assert_eq!(g.view().own_discard.len(), discard.len());
    }
}

#[test]
fn hydreigon_mills_the_opponents_top_three_after_damage() {
    let energy = [card("Darkness Energy"), card("Water Energy")];
    let chain = [card("Zweilous"), card("Deino")];
    let mut board = attack_board("Hydreigon ex", &energy);
    board[0].under_evolutions = &chain;
    let top = ["Ultra Ball", "Darkness Energy", "Azurill", "Fire Energy"].map(card);
    let mut g = game_with_zones(&board, [&[], &top], [&[], &[]]);
    g.act(Action::Attack { attack_idx: 0 });
    let v = g.view();
    assert_eq!(v.board[OPP].as_ref().unwrap().damage, 200);
    assert_eq!(v.opp_discard.len(), 3);
    for &(id, _) in &top[..3] {
        assert!(v.opp_discard.contains(&id));
    }
    assert_eq!(g.state.player_view(&g.spec, Seat::P1).own_hand, [top[3].0]);
}

#[test]
fn hydreigon_requires_three_distinct_types_and_hits_distinct_bench_targets() {
    let chain = [card("Zweilous"), card("Deino")];
    let energy = [
        "Psychic Energy",
        "Darkness Energy",
        "Metal Energy",
        "Water Energy",
    ]
    .map(card);
    for idx in 0..3 {
        let mut wrong = energy;
        wrong[idx] = card("Water Energy");
        let mut board = attack_board("Hydreigon ex", &wrong);
        board[0].under_evolutions = &chain;
        assert!(!new_game(&board, &[], &[]).legal(Action::Attack { attack_idx: 1 }));
    }
    for benches in 0..=3 {
        let mut board = attack_board("Hydreigon ex", &energy);
        board[0].under_evolutions = &chain;
        for slot in &mut board[OPP + 1..OPP + 1 + benches] {
            *slot = basic("Mega Audino ex");
        }
        if benches == 2 {
            board[OPP + 2] = board[0];
        }
        let mut g = new_game(&board, &[], &[]);
        g.act(Action::Attack { attack_idx: 1 });
        for i in 1..=benches.min(2) {
            assert!(!g.legal(Action::Done));
            assert!(!g.legal(Action::ChooseSlot {
                slot: (OPP + i - 1) as u8
            }));
            g.act(Action::ChooseSlot {
                slot: (OPP + i) as u8,
            });
        }
        let v = g.view();
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(v.board[OPP].as_ref().unwrap().damage, 130);
        for i in 1..=benches {
            let protected_or_unchosen = (benches == 2 && i == 2) || i == 3;
            assert_eq!(
                v.board[OPP + i].as_ref().unwrap().damage,
                if protected_or_unchosen { 0 } else { 130 }
            );
        }
    }
}

#[test]
fn canari_requires_and_pays_a_discard_before_fetching_lightning_creatures() {
    let top = [
        card("Iron Thorns ex"),
        card("Tapu Koko ex"),
        card("Dhelmise"),
        card("Lightning Energy"),
    ];
    let play = Action::PlayTrainer {
        def_id: id("Canari"),
    };
    let lone = new_game(&trainer_board(), &top, &[card("Canari")]);
    assert!(
        !lone.legal(play),
        "the discard cost needs another hand card"
    );

    let mut g = new_game(
        &trainer_board(),
        &top,
        &[card("Canari"), card("Ultra Ball")],
    );
    let deck = g.view().own_deck_len;
    g.act(play);
    assert_eq!(
        g.view().legal_actions,
        [Action::ChooseCardDef {
            def_id: id("Ultra Ball")
        }]
    );
    g.act(choose("Ultra Ball"));
    assert!(g.legal(Action::Done));
    for wrong in ["Dhelmise", "Lightning Energy"] {
        assert!(!g.legal(Action::ChooseCardDef { def_id: id(wrong) }));
    }
    g.act(choose("Iron Thorns ex"));
    g.act(choose("Tapu Koko ex"));
    g.act(Action::Done);
    g.chance(0);
    let v = g.view();
    assert_eq!(v.own_hand, [id("Iron Thorns ex"), id("Tapu Koko ex")]);
    assert!(v.own_discard.contains(&id("Ultra Ball")) && v.own_discard.contains(&id("Canari")));
    assert_eq!(v.own_deck_len, deck - 2);
    for name in ["Iron Thorns ex", "Tapu Koko ex"] {
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id(name)
        }));
    }
}

#[test]
fn canari_caps_the_search_at_four() {
    let top = [card("Iron Thorns ex"); 3]
        .into_iter()
        .chain([card("Tapu Koko ex"); 3])
        .collect::<Vec<_>>();
    let mut g = new_game(
        &trainer_board(),
        &top,
        &[card("Canari"), card("Ultra Ball")],
    );
    g.act(Action::PlayTrainer {
        def_id: id("Canari"),
    });
    g.act(choose("Ultra Ball"));
    for name in [
        "Iron Thorns ex",
        "Iron Thorns ex",
        "Tapu Koko ex",
        "Tapu Koko ex",
    ] {
        g.act(choose(name));
    }
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    g.chance(0);
    assert_eq!(g.view().own_hand.len(), 4);
}

#[test]
fn mankey_and_primeape_pre_evos_compile_and_deal_printed_damage() {
    let mankey = by_printing("PBL", "42");
    let primeape = by_printing("PBL", "43");
    let pool = compile_standard_card_pool().unwrap();
    let m_def = &pool.card_defs[mankey.0.0 as usize];
    let p_def = &pool.card_defs[primeape.0.0 as usize];
    assert_eq!((m_def.hp, m_def.retreat_cost), (50, 1));
    assert_eq!((p_def.hp, p_def.retreat_cost), (110, 2));
    assert_eq!(p_def.evolves_from_species, Some(m_def.species_id));

    let fe = card("Fighting Energy");
    let target = by_printing("TWM", "128");
    for (attacker, under, energies, dmg) in [
        (mankey, &[][..], &[fe][..], 20),
        (primeape, &[mankey][..], &[fe, fe][..], 50),
    ] {
        let mut pos = Position::new(attacker, target);
        pos.board[0] = slot_card(attacker, energies);
        pos.board[0].under_evolutions = under;
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.damage(OPP), dmg);
    }
}
