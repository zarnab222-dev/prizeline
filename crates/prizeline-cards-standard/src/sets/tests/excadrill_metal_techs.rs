//! Card behavior tests for the `excadrill_metal_techs` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::sets::author_card;
use crate::test_harness::*;
use crate::traits::{TRAIT_MARNIE, TRAIT_MEGA, TRAIT_TEAM_ROCKET};
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    compile_standard_card_pool, parse_and_validate_standard_deck,
    worlds_2026::resolved_deck_def_ids,
};
use prizeline_core::{
    Action, CardDefId, FormatConfig, MatchSpec, Phase, Seat, SettledBoardSlot, Stage, Supertype,
    TrainerKind as CoreTrainerKind,
};
use prizeline_core::{COND_POISONED, Element, EnergyCost, PassiveEffect, TriggerKind};
use prizeline_dsl::CardSupertype;
use prizeline_dsl::verify_ruling_ref;

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("TEF", "113"),
    ("TEF", "114"),
    ("BLK", "67"),
    ("POR", "55"),
    ("TEF", "85"),
    ("PBL", "65"),
    ("PFL", "91"),
    ("CRI", "79"),
    ("TEF", "148"),
    ("MEG", "128"),
    ("SCR", "81"),
    ("DRI", "85"),
    ("PFL", "28"),
    ("PFL", "70"),
    ("TEF", "84"),
    ("DRI", "11"),
    ("DRI", "12"),
    ("DRI", "136"),
    ("SFA", "57"),
    ("PRE", "112"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SVP", "90", "TEF", "114"),
    alias("BLK", "161", "BLK", "67"),
    alias("BLK", "169", "BLK", "67"),
    alias("POR", "106", "POR", "55"),
    alias("PBL", "103", "PBL", "65"),
    alias("CRI", "109", "PFL", "91"),
    alias("CRI", "110", "CRI", "79"),
    alias("PFL", "114", "PFL", "70"),
    alias("TEF", "173", "TEF", "84"),
    alias("DRI", "186", "DRI", "12"),
    alias("ASC", "287", "DRI", "136"),
    alias("SFA", "87", "SFA", "57"),
    alias("SFA", "59", "PRE", "112"),
    alias("SFA", "88", "PRE", "112"),
    alias("PRE", "173", "PRE", "112"),
];

fn c(def: CardDefId) -> Card {
    (def, 0)
}

fn slot(def: CardDefId) -> SettledBoardSlot<'static> {
    slot_card(c(def), &[])
}

fn choose(def: CardDefId) -> Action {
    Action::ChooseCardDef { def_id: def }
}

fn beldum() -> CardDefId {
    pid("TEF", "113")
}
fn metang() -> CardDefId {
    pid("TEF", "114")
}
fn genesect() -> CardDefId {
    pid("BLK", "67")
}
fn skarmory() -> CardDefId {
    pid("POR", "55")
}
fn drilbur() -> CardDefId {
    pid("TEF", "85")
}
fn excadrill() -> CardDefId {
    pid("PBL", "65")
}
fn ice_cream() -> CardDefId {
    pid("PFL", "91")
}
fn philippe() -> CardDefId {
    pid("CRI", "79")
}
fn lab() -> CardDefId {
    pid("TEF", "148")
}
fn timepiece() -> CardDefId {
    pid("MEG", "128")
}
fn riolu() -> CardDefId {
    pid("SCR", "81")
}
fn chingling() -> CardDefId {
    pid("DRI", "85")
}
fn metal() -> CardDefId {
    pid("MEE", "16")
}
fn fighting() -> CardDefId {
    pid("MEE", "14")
}
fn psychic() -> CardDefId {
    id("Psychic Energy")
}

#[derive(Default)]
struct Zones<'a> {
    deck_top: [&'a [Card]; 2],
    hand: [&'a [Card]; 2],
    discard: [&'a [Card]; 2],
    stadium: Option<CardDefId>,
}

/// Turn-3 P0 Main; decks are padded with Psychic Energy below `deck_top`, and the
/// Stadium (if any) is P0's.
fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 17;
    pos.deck = zones.deck_top.map(<[Card]>::to_vec);
    pos.hand = zones.hand.map(<[Card]>::to_vec);
    pos.discard = zones.discard.map(<[Card]>::to_vec);
    pos.stadium = zones.stadium.map(|def| (c(def), Seat::P0));
    pos.game()
}

#[test]
fn every_entry_is_verified_with_a_printing_specific_source_and_aliases_resolve() {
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
        assert!(author_card(entry).unwrap().is_ok());
    }
    for a in PRINTING_ALIASES {
        let canonical = pid(a.canonical_set, a.canonical_number);
        assert_eq!(pid(a.set, a.number), canonical);
        let entry = entries()
            .iter()
            .find(|e| {
                (e.canonical_set, e.canonical_number) == (a.canonical_set, a.canonical_number)
            })
            .unwrap();
        assert!(entry.provenance.ruling.note.contains(&format!(
            "https://limitlesstcg.com/cards/{}/{}",
            a.set, a.number
        )));
    }
    // Second printings share a species but keep their own definitions.
    for (name, other) in [("Drilbur", ("PBL", "46")), ("Riolu", ("MEG", "76"))] {
        let pool = compile_standard_card_pool().unwrap();
        let mine = entries().iter().find(|e| e.canonical_name == name).unwrap();
        let a = &pool.card_defs[pid(mine.canonical_set, mine.canonical_number).0 as usize];
        let b = &pool.card_defs[pid(other.0, other.1).0 as usize];
        assert_ne!(a.id, b.id);
        assert_eq!(a.species_id, b.species_id);
    }
}

#[test]
fn printings_and_aliases_enter_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "2 Beldum TEF 113\n1 Metang TEF 114\n1 Metang SVP 90\n1 Genesect ex BLK 67\n\
         1 Genesect ex BLK 161\n1 Genesect ex BLK 169\n1 Mega Skarmory ex POR 55\n\
         1 Mega Skarmory ex POR 106\n1 Drilbur TEF 85\n1 Drilbur PBL 46\n\
         1 Mega Excadrill ex PBL 65\n1 Mega Excadrill ex PBL 103\n1 Riolu SCR 81\n\
         1 Team Rocket's Chingling DRI 85\n2 Jumbo Ice Cream PFL 91\n2 Jumbo Ice Cream CRI 109\n\
         2 Philippe CRI 79\n2 Philippe CRI 110\n2 Full Metal Lab TEF 148\n\
         2 Strange Timepiece MEG 128\n20 Basic {M} Energy MEE 16\n13 Basic {F} Energy SVE 6",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = resolved_deck_def_ids(&deck);
    assert_eq!(ids.iter().filter(|&&d| d == genesect()).count(), 3);
    assert_eq!(ids.iter().filter(|&&d| d == metal()).count(), 20);
    assert_eq!(ids.iter().filter(|&&d| d == fighting()).count(), 13);
    let pool = compile_standard_card_pool().unwrap();
    MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &ids,
        &ids,
    )
    .unwrap();
}

#[test]
fn compiled_creature_stats_and_attack_costs_match_the_printings() {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
    let pool = compile_standard_card_pool().unwrap();
    let def = |d: CardDefId| &pool.card_defs[d.0 as usize];
    let m = |n, x| EnergyCost::single(Metal, n, x);
    let fc = EnergyCost::single(Fighting, 1, 1);
    #[allow(clippy::type_complexity)]
    let rows: [(
        CardDefId,
        Stage,
        Element,
        u16,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        u32,
        [Option<(EnergyCost, u16)>; 2],
    ); 8] = [
        (
            beldum(),
            Stage::Basic,
            Metal,
            70,
            Some(Fire),
            Some(Grass),
            1,
            1,
            0,
            [Some((m(1, 0), 10)), Some((m(1, 2), 50))],
        ),
        (
            metang(),
            Stage::Stage1,
            Metal,
            100,
            Some(Fire),
            Some(Grass),
            2,
            1,
            0,
            [Some((m(1, 2), 60)), None],
        ),
        (
            genesect(),
            Stage::Basic,
            Metal,
            220,
            Some(Fire),
            Some(Grass),
            2,
            2,
            0,
            [Some((m(2, 1), 150)), None],
        ),
        (
            skarmory(),
            Stage::Basic,
            Metal,
            260,
            Some(Lightning),
            Some(Fighting),
            0,
            3,
            TRAIT_MEGA,
            [Some((m(2, 1), 220)), None],
        ),
        (
            drilbur(),
            Stage::Basic,
            Fighting,
            70,
            Some(Grass),
            None,
            1,
            1,
            0,
            [Some((fc, 20)), None],
        ),
        (
            excadrill(),
            Stage::Stage1,
            Metal,
            340,
            Some(Fire),
            Some(Grass),
            4,
            3,
            TRAIT_MEGA,
            [Some((m(2, 0), 90)), Some((m(3, 0), 200))],
        ),
        (
            riolu(),
            Stage::Basic,
            Fighting,
            70,
            Some(Psychic),
            None,
            1,
            1,
            0,
            [Some((fc, 30)), None],
        ),
        (
            chingling(),
            Stage::Basic,
            Psychic,
            30,
            Some(Darkness),
            Some(Fighting),
            0,
            1,
            TRAIT_TEAM_ROCKET,
            [Some((EnergyCost::FREE, 0)), None],
        ),
    ];
    for (d, stage, element, hp, weak, resist, retreat, prizes, traits, attacks) in rows {
        let def = def(d);
        assert_eq!(def.supertype, Supertype::Creature);
        assert_eq!(def.stage, Some(stage), "{d:?}");
        assert_eq!(def.element, element);
        assert_eq!(def.hp, hp);
        assert_eq!(def.weakness, weak);
        assert_eq!(def.resistance, resist);
        assert_eq!(def.retreat_cost, retreat);
        assert_eq!(def.prize_value, prizes);
        assert_eq!(def.has_rule_box, prizes > 1);
        assert_eq!(def.trait_mask, traits);
        assert!(!def.is_tera && !def.is_ace_spec);
        assert_eq!(
            def.attacks.map(|a| a.map(|a| {
                assert!(a.program.is_some());
                (a.cost, a.base_damage)
            })),
            attacks
        );
    }
    assert_eq!(
        def(metang()).evolves_from_species,
        Some(def(beldum()).species_id)
    );
    assert_eq!(
        def(excadrill()).evolves_from_species,
        Some(def(drilbur()).species_id)
    );
    assert_eq!(
        def(excadrill()).evolves_from_species,
        Some(def(pid("PBL", "46")).species_id)
    );
    for d in [metang(), genesect()] {
        let ability = def(d).ability.unwrap();
        assert_eq!(ability.named_group_bit, None);
        assert!(ability.program.is_some());
    }
    let trig = def(drilbur()).trigger.unwrap();
    assert_eq!(
        (trig.kind, trig.optional, trig.named_group_bit),
        (TriggerKind::OnBenchFromHand, true, None)
    );
    for (d, kind, has_program) in [
        (ice_cream(), CoreTrainerKind::Item, true),
        (philippe(), CoreTrainerKind::Supporter, true),
        (lab(), CoreTrainerKind::Stadium, false),
        (timepiece(), CoreTrainerKind::Item, true),
    ] {
        let def = def(d);
        assert_eq!(def.supertype, Supertype::Trainer);
        assert_eq!(def.trainer_kind, Some(kind));
        assert_eq!(def.trainer_program.is_some(), has_program);
    }
    assert_eq!(
        def(lab()).passive,
        PassiveEffect::DamageReductionForElementStadium {
            element: Metal,
            amount: 30
        }
    );
    for d in [metal(), fighting()] {
        assert_eq!(def(d).supertype, Supertype::Energy);
    }
    assert_eq!(def(metal()).energy_provides, Metal);
    assert_eq!(def(fighting()).energy_provides, Fighting);
    let text = compile_standard_card_pool().unwrap().card_text;
    for d in [
        beldum(),
        metang(),
        genesect(),
        skarmory(),
        drilbur(),
        excadrill(),
        ice_cream(),
        philippe(),
        lab(),
        timepiece(),
        riolu(),
        chingling(),
    ] {
        assert!(!text[d.0 as usize].trim().is_empty());
    }
}

#[test]
fn beldum_iron_tackle_recoils_ten_and_dig_claws_is_flat() {
    let energy = [c(metal()), c(psychic()), c(psychic())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(beldum())
    };
    board[1] = slot(riolu());
    board[OPP] = slot(genesect());
    let mut g = new_game(&board, &Zones::default());
    let mut claws = g.fork();
    claws.act(Action::Attack { attack_idx: 0 });
    assert_eq!(claws.damage(OPP), 10);
    assert_eq!(claws.damage(0), 0);
    g.act(Action::Attack { attack_idx: 1 });
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn metang_attaches_seen_metal_energy_anywhere_and_bottoms_the_rest() {
    let top = [
        c(metal()),
        c(riolu()),
        c(metal()),
        c(fighting()),
        c(metal()),
    ];
    let mut board = empty_board();
    board[0] = slot(riolu());
    let under = [c(beldum())];
    board[1] = SettledBoardSlot {
        under_evolutions: &under,
        ..slot(metang())
    };
    board[2] = SettledBoardSlot {
        under_evolutions: &under,
        ..slot(metang())
    };
    board[OPP] = slot(genesect());
    let mut g = new_game(
        &board,
        &Zones {
            deck_top: [&top, &[]],
            ..Zones::default()
        },
    );
    let deck = g.view().own_deck_len;
    let use_first = Action::UseAbility { slot: 1 };
    let use_second = Action::UseAbility { slot: 2 };
    assert!(g.legal(use_first) && g.legal(use_second));
    g.act(use_first);
    // Only the basic Metal Energy among the top 4 is offered (the fifth card is unseen).
    assert_eq!(g.legal_actions(), [Action::Done, choose(metal())]);
    assert!(g.opp_view().legal_actions.is_empty());

    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.chance(0);
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.view().own_deck_len, deck);
    assert!(!declined.legal(use_first));
    assert!(declined.legal(use_second));

    g.act(choose(metal()));
    assert_eq!(g.legal_actions(), [target(0), target(1), target(2)]);
    g.act(target(0));
    g.act(choose(metal()));
    g.act(target(2));
    // Both seen Metal Energy are spent; finishing bottoms Riolu and Fighting Energy.
    while g.state.phase() == Phase::AwaitPrompt {
        assert_eq!(g.legal_actions(), [Action::Done]);
        g.act(Action::Done);
    }
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 2);
    assert_eq!(view.board[0].as_ref().unwrap().attached_energy, [metal()]);
    assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
    assert_eq!(view.board[2].as_ref().unwrap().attached_energy, [metal()]);
    assert!(view.own_hand.is_empty());
    assert!(!g.legal(use_first));
    assert!(g.legal(use_second));
}

#[test]
fn genesect_tutors_up_to_two_metal_evolutions_and_protect_charge_softens_the_next_hit() {
    let top = [
        c(beldum()),
        c(metang()),
        c(skarmory()),
        c(excadrill()),
        c(metang()),
    ];
    let energy = [c(metal()), c(metal()), c(psychic())];
    let opp_energy = [c(metal()), c(metal())];
    let drill_under = [c(drilbur())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(genesect())
    };
    board[OPP] = SettledBoardSlot {
        attached_energy: &opp_energy,
        under_evolutions: &drill_under,
        ..slot(excadrill())
    };
    let zones = Zones {
        deck_top: [&top, &[]],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck = g.view().own_deck_len;
    let signal = Action::UseAbility { slot: 0 };
    g.act(signal);
    assert_eq!(
        g.legal_actions(),
        [Action::Done, choose(metang()), choose(excadrill())]
    );
    g.act(choose(metang()));
    g.act(choose(excadrill()));
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 2);
    assert_eq!(view.own_hand.len(), 2);
    assert!(view.own_hand.contains(&metang()) && view.own_hand.contains(&excadrill()));
    let mut opp_seen = g.opp_view().opp_revealed_hand;
    opp_seen.sort();
    let mut expected = vec![metang(), excadrill()];
    expected.sort();
    assert_eq!(opp_seen, expected);
    assert!(!g.legal(signal));

    // Protect Charge: 150 now, and the next opposing Undermine lands for 90 - 30.
    let mut ended = g.fork();
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.view().active_seat, Seat::P1);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(0), 60);

    ended.act(Action::EndTurn);
    ended.act(Action::Attack { attack_idx: 0 });
    assert_eq!(ended.damage(0), 90);
    // Two tutored, two milled by Undermine, one drawn at the start of the next own turn.
    assert_eq!(ended.view().own_deck_len, deck - 2 - 2 - 1);
}

#[test]
fn full_metal_lab_shields_metal_creatures_on_both_sides_and_stacks_with_protect_charge() {
    let energy = [c(metal()), c(metal()), c(psychic())];
    let opp_energy = [c(metal()), c(metal())];
    let drill_under = [c(drilbur())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(genesect())
    };
    board[OPP] = SettledBoardSlot {
        attached_energy: &opp_energy,
        under_evolutions: &drill_under,
        ..slot(excadrill())
    };
    let hand = [c(lab())];
    let mut g = new_game(
        &board,
        &Zones {
            hand: [&hand, &[]],
            ..Zones::default()
        },
    );
    g.act(Action::PlayTrainer { def_id: lab() });
    assert_eq!(g.view().stadium, Some((lab(), Seat::P0)));
    // Metal attacker into a Metal defender: 150 - 30.
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 120);
    // Opponent's Undermine into the protected Genesect: 90 - 30 (Protect) - 30 (Lab).
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(0), 30);

    // A non-Metal defender is unaffected.
    let kanga = id("Mega Kangaskhan ex");
    board[OPP] = slot(kanga);
    let mut g = new_game(
        &board,
        &Zones {
            stadium: Some(lab()),
            ..Zones::default()
        },
    );
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn mega_skarmory_shuffles_its_energy_away_and_snipes_any_target_for_220() {
    let energy = [c(metal()), c(metal()), c(psychic())];
    let drill_under = [c(drilbur())];
    let kanga = id("Mega Kangaskhan ex");
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(skarmory())
    };
    board[OPP] = slot(kanga);
    board[OPP + 1] = SettledBoardSlot {
        under_evolutions: &drill_under,
        ..slot(excadrill())
    };
    for snipe in [OPP, OPP + 1] {
        let mut g = new_game(&board, &Zones::default());
        let deck = g.view().own_deck_len;
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.legal_actions(), [target(OPP), target(OPP + 1)]);
        g.act(target(snipe));
        g.chance(0);
        let view = g.view();
        assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
        assert_eq!(view.own_deck_len, deck + 3);
        assert_eq!(g.damage(snipe), 220);
        let other = if snipe == OPP { OPP + 1 } else { OPP };
        assert_eq!(g.damage(other), 0);
    }
}

#[test]
fn drilbur_optionally_discards_up_to_three_basic_fighting_energy_from_the_deck() {
    let top = [
        c(fighting()),
        c(metal()),
        c(fighting()),
        c(fighting()),
        c(fighting()),
    ];
    let hand = [c(drilbur())];
    let mut board = empty_board();
    board[0] = slot(riolu());
    board[OPP] = slot(genesect());
    let zones = Zones {
        deck_top: [&top, &[]],
        hand: [&hand, &[]],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck = g.view().own_deck_len;
    g.act(Action::PlayBasicToBench { def_id: drilbur() });
    assert_eq!(
        g.legal_actions(),
        [
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 }
        ]
    );
    let mut declined = g.fork();
    declined.act(Action::ChooseCount { count: 0 });
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.view().own_deck_len, deck);
    assert!(declined.view().own_discard.is_empty());

    g.act(Action::ChooseCount { count: 1 });
    assert_eq!(g.legal_actions(), [Action::Done, choose(fighting())]);
    for _ in 0..3 {
        g.act(choose(fighting()));
    }
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 3);
    assert_eq!(view.own_discard, [fighting(); 3]);
    assert_eq!(view.board[1].as_ref().unwrap().root_def, Some(drilbur()));

    // Sand Spray.
    let energy = [c(fighting()), c(psychic())];
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(drilbur())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn mega_excadrill_evolves_from_either_drilbur_mills_two_and_scales_with_extra_energy() {
    let hand = [c(excadrill())];
    let opp_top = [c(riolu()), c(beldum()), c(chingling())];
    let drill_under = [c(drilbur())];
    let three = [c(metal()); 3];
    let five = [
        c(metal()),
        c(metal()),
        c(metal()),
        c(psychic()),
        c(psychic()),
    ];
    for base in [drilbur(), pid("PBL", "46")] {
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: &three[..2],
            ..slot(base)
        };
        board[OPP] = SettledBoardSlot {
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        let mut g = new_game(
            &board,
            &Zones {
                deck_top: [&[], &opp_top],
                hand: [&hand, &[]],
                ..Zones::default()
            },
        );
        let opp_deck = g.view().opp_deck_len;
        g.act(Action::Evolve {
            def_id: excadrill(),
            slot: 0,
        });
        let active = g.view().board[0].clone().unwrap();
        assert_eq!(active.root_def, Some(excadrill()));
        assert_eq!(active.under_evolutions, [base]);
        assert!(!g.legal(Action::Attack { attack_idx: 1 }));
        g.act(Action::Attack { attack_idx: 0 });
        let view = g.view();
        assert_eq!(view.board[OPP].as_ref().unwrap().damage, 90);
        // Two milled, then the opponent draws one to start their turn.
        assert_eq!(view.opp_deck_len, opp_deck - 2 - 1);
        let mut milled = view.opp_discard.clone();
        milled.sort();
        let mut top_two = vec![riolu(), beldum()];
        top_two.sort();
        assert_eq!(milled, top_two);
    }

    for (energy, expected) in [(&three[..], 200), (&five[..4], 200), (&five[..], 330)] {
        let mut board = empty_board();
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        board[OPP] = SettledBoardSlot {
            under_evolutions: &drill_under,
            ..slot(excadrill())
        };
        let mut g = new_game(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn jumbo_ice_cream_needs_a_damaged_active_with_three_energy_and_heals_eighty() {
    let hand = [c(ice_cream())];
    let three = [c(metal()), c(psychic()), c(fighting())];
    let play = Action::PlayTrainer {
        def_id: ice_cream(),
    };
    let zones = Zones {
        hand: [&hand, &[]],
        ..Zones::default()
    };
    let mut board = empty_board();
    board[OPP] = slot(genesect());
    for (energy, damage, playable) in [
        (&three[..2], 100, false),
        (&three[..], 0, false),
        (&three[..], 100, true),
    ] {
        board[0] = SettledBoardSlot {
            attached_energy: energy,
            damage,
            ..slot(genesect())
        };
        // A damaged, well-powered Bench creature never enables the Item.
        board[1] = SettledBoardSlot {
            attached_energy: &three,
            damage: 100,
            ..slot(genesect())
        };
        let g = new_game(&board, &zones);
        assert_eq!(g.legal(play), playable);
    }
    for (damage, after) in [(100, 20), (50, 0)] {
        board[0].damage = damage;
        let mut g = new_game(&board, &zones);
        g.act(play);
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.damage(0), after);
        assert_eq!(g.damage(1), 100);
        assert_eq!(g.view().own_discard, [ice_cream()]);
    }
}

#[test]
fn philippe_attaches_up_to_two_discarded_basic_metal_energy_to_one_metal_creature() {
    let hand = [c(philippe())];
    let discard = [c(metal()), c(fighting()), c(metal()), c(metal())];
    let play = Action::PlayTrainer { def_id: philippe() };
    let mut board = empty_board();
    board[0] = slot(riolu());
    board[OPP] = slot(genesect());
    let zones = Zones {
        hand: [&hand, &[]],
        discard: [&discard, &[]],
        ..Zones::default()
    };
    // No own Metal creature (the opponent's does not count).
    assert!(!new_game(&board, &zones).legal(play));
    board[1] = slot(beldum());
    board[2] = slot(skarmory());
    // No basic Metal Energy in the discard pile.
    let no_metal = Zones {
        discard: [&discard[1..2], &[]],
        hand: [&hand, &[]],
        ..Zones::default()
    };
    assert!(!new_game(&board, &no_metal).legal(play));

    let mut g = new_game(&board, &zones);
    g.act(play);
    assert_eq!(g.legal_actions(), [target(1), target(2)]);
    g.act(target(2));
    assert_eq!(g.legal_actions(), [choose(metal())]);
    let mut one = g.fork();
    one.act(choose(metal()));
    one.act(Action::Done);
    assert_eq!(
        one.view().board[2].as_ref().unwrap().attached_energy,
        [metal()]
    );
    g.act(choose(metal()));
    g.act(choose(metal()));
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(
        view.board[2].as_ref().unwrap().attached_energy,
        [metal(), metal()]
    );
    assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
    let mut discard_now = view.own_discard.clone();
    discard_now.sort();
    let mut expected = vec![metal(), fighting(), philippe()];
    expected.sort();
    assert_eq!(discard_now, expected);
}

#[test]
fn strange_timepiece_devolves_only_evolved_psychic_creatures_and_blocks_reevolving() {
    let (abra, kadabra, alakazam) = (id("Abra"), id("Kadabra"), id("Alakazam"));
    let hand = [c(timepiece()), c(kadabra)];
    let play = Action::PlayTrainer {
        def_id: timepiece(),
    };
    let zones = Zones {
        hand: [&hand, &[]],
        ..Zones::default()
    };
    let beldum_under = [c(beldum())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        under_evolutions: &beldum_under,
        ..slot(metang())
    };
    board[1] = slot(abra);
    board[OPP] = slot(genesect());
    // Evolved Metal and unevolved Psychic creatures are not targets.
    assert!(!new_game(&board, &zones).legal(play));

    let stack = [c(kadabra), c(abra)];
    board[2] = SettledBoardSlot {
        under_evolutions: &stack,
        damage: 30,
        ..slot(alakazam)
    };
    let under_k = [c(abra)];
    board[3] = SettledBoardSlot {
        under_evolutions: &under_k,
        ..slot(kadabra)
    };
    let mut g = new_game(&board, &zones);
    g.act(play);
    assert_eq!(g.legal_actions(), [target(2), target(3)]);
    let mut single = g.fork();
    single.act(target(3));
    let view = single.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.board[3].as_ref().unwrap().root_def, Some(abra));
    assert_eq!(view.own_hand.iter().filter(|&&d| d == kadabra).count(), 2);

    g.act(target(2));
    assert_eq!(
        g.legal_actions(),
        [
            Action::ChooseCount { count: 1 },
            Action::ChooseCount { count: 2 }
        ]
    );
    let mut one_step = g.fork();
    one_step.act(Action::ChooseCount { count: 1 });
    let slot2 = one_step.view().board[2].clone().unwrap();
    assert_eq!(slot2.root_def, Some(kadabra));
    assert_eq!(slot2.under_evolutions, [abra]);
    assert!(one_step.view().own_hand.contains(&alakazam));

    g.act(Action::ChooseCount { count: 2 });
    let view = g.view();
    let slot2 = view.board[2].clone().unwrap();
    assert_eq!(slot2.root_def, Some(abra));
    assert!(slot2.under_evolutions.is_empty());
    assert_eq!(slot2.damage, 30);
    assert!(slot2.cant_evolve_this_turn);
    assert!(view.own_hand.contains(&alakazam));
    assert_eq!(view.own_hand.iter().filter(|&&d| d == kadabra).count(), 2);
    assert!(view.own_discard.contains(&timepiece()));
    // The devolved Abra cannot re-evolve this turn; the untouched Abra still can.
    assert!(!g.legal(Action::Evolve {
        def_id: kadabra,
        slot: 2
    }));
    assert!(g.legal(Action::Evolve {
        def_id: kadabra,
        slot: 1
    }));
}

#[test]
fn riolu_punches_for_thirty_and_chingling_discards_a_random_opposing_hand_card() {
    let energy = [c(fighting()), c(psychic())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(riolu())
    };
    board[OPP] = slot(id("Mega Kangaskhan ex"));
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 30 * 2);

    board[0] = slot(chingling());
    let opp_hand = [c(beldum()), c(metal()), c(riolu())];
    let mut g = new_game(
        &board,
        &Zones {
            hand: [&[], &opp_hand],
            ..Zones::default()
        },
    );
    assert!(g.legal(Action::Attack { attack_idx: 0 }));
    g.act(Action::Attack { attack_idx: 0 });
    g.chance(0);
    let view = g.view();
    assert_eq!(view.opp_hand_len, 3 - 1 + 1);
    assert_eq!(view.opp_discard.len(), 1);
    assert!(opp_hand.iter().any(|&(d, _)| d == view.opp_discard[0]));
    assert_eq!(view.board[OPP].as_ref().unwrap().damage, 0);

    // With an empty opposing hand the attack still resolves, doing nothing.
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.view().opp_discard.len(), 0);
}

fn prinplup() -> CardDefId {
    pid("PFL", "28")
}
fn empoleon() -> CardDefId {
    pid("PFL", "70")
}
fn relicanth() -> CardDefId {
    pid("TEF", "84")
}
fn dwebble() -> CardDefId {
    pid("DRI", "11")
}
fn crustle() -> CardDefId {
    pid("DRI", "12")
}
fn grimmsnarl() -> CardDefId {
    pid("DRI", "136")
}
fn colress() -> CardDefId {
    pid("SFA", "57")
}
fn janine() -> CardDefId {
    pid("PRE", "112")
}
fn piplup() -> CardDefId {
    pid("PFL", "27")
}
fn impidimp() -> CardDefId {
    pid("DRI", "134")
}
fn morgrem() -> CardDefId {
    pid("DRI", "135")
}
fn dark() -> CardDefId {
    id("Darkness Energy")
}

#[test]
fn wave5f_printings_and_aliases_enter_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "1 Piplup PFL 27\n1 Prinplup PFL 28\n1 Empoleon ex PFL 70\n1 Empoleon ex PFL 114\n\
         1 Relicanth TEF 84\n1 Relicanth TEF 173\n2 Dwebble DRI 11\n1 Crustle DRI 12\n\
         1 Crustle DRI 186\n2 Marnie's Impidimp DRI 134\n1 Marnie's Morgrem DRI 135\n\
         1 Marnie's Grimmsnarl ex DRI 136\n1 Marnie's Grimmsnarl ex ASC 287\n\
         2 Colress's Tenacity SFA 57\n2 Colress's Tenacity SFA 87\n\
         1 Janine's Secret Art PRE 112\n1 Janine's Secret Art SFA 59\n\
         1 Janine's Secret Art SFA 88\n1 Janine's Secret Art PRE 173\n\
         2 Full Metal Lab TEF 148\n20 Basic {M} Energy MEE 16\n15 Basic {D} Energy MEE 15",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = resolved_deck_def_ids(&deck);
    for (def, copies) in [
        (empoleon(), 2),
        (relicanth(), 2),
        (crustle(), 2),
        (grimmsnarl(), 2),
        (colress(), 4),
        (janine(), 4),
        (dark(), 15),
    ] {
        assert_eq!(ids.iter().filter(|&&d| d == def).count(), copies, "{def:?}");
    }
    let pool = compile_standard_card_pool().unwrap();
    MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &ids,
        &ids,
    )
    .unwrap();
}

#[test]
fn every_rule_box_creature_in_the_pool_is_an_ex_so_crustle_rule_box_shield_is_exact() {
    let mut rule_box = 0;
    for entry in crate::sets::SETS.iter().flat_map(|s| s.entries) {
        if entry.supertype == CardSupertype::Creature && entry.has_rule_box {
            rule_box += 1;
            assert!(
                entry.canonical_name.ends_with(" ex"),
                "{} is a non-ex rule-box creature",
                entry.canonical_name
            );
        }
    }
    assert!(rule_box > 0);
}

#[test]
fn wave5f_compiled_stats_costs_and_effect_hooks_match_the_printings() {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Water};
    let pool = compile_standard_card_pool().unwrap();
    let def = |d: CardDefId| &pool.card_defs[d.0 as usize];
    let c_ = EnergyCost::colorless;
    #[allow(clippy::type_complexity)]
    let rows: [(
        CardDefId,
        Stage,
        Element,
        u16,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        u32,
        [Option<(EnergyCost, u16)>; 2],
    ); 6] = [
        (
            prinplup(),
            Stage::Stage1,
            Water,
            100,
            Some(Lightning),
            None,
            2,
            1,
            0,
            [Some((c_(1), 20)), Some((c_(3), 0))],
        ),
        (
            empoleon(),
            Stage::Stage2,
            Metal,
            320,
            Some(Fire),
            Some(Grass),
            2,
            2,
            0,
            [Some((EnergyCost::single(Metal, 2, 1), 210)), None],
        ),
        (
            relicanth(),
            Stage::Basic,
            Fighting,
            100,
            Some(Grass),
            None,
            1,
            1,
            0,
            [Some((EnergyCost::single(Fighting, 1, 1), 30)), None],
        ),
        (
            dwebble(),
            Stage::Basic,
            Grass,
            70,
            Some(Fire),
            None,
            2,
            1,
            0,
            [Some((c_(1), 0)), None],
        ),
        (
            crustle(),
            Stage::Stage1,
            Grass,
            150,
            Some(Fire),
            None,
            3,
            1,
            0,
            [Some((EnergyCost::single(Grass, 1, 2), 120)), None],
        ),
        (
            grimmsnarl(),
            Stage::Stage2,
            Darkness,
            320,
            Some(Grass),
            None,
            2,
            2,
            TRAIT_MARNIE,
            [Some((EnergyCost::single(Darkness, 2, 0), 180)), None],
        ),
    ];
    for (d, stage, element, hp, weak, resist, retreat, prizes, traits, attacks) in rows {
        let def = def(d);
        assert_eq!(def.supertype, Supertype::Creature);
        assert_eq!(def.stage, Some(stage), "{d:?}");
        assert_eq!(def.element, element);
        assert_eq!(def.hp, hp);
        assert_eq!(def.weakness, weak);
        assert_eq!(def.resistance, resist);
        assert_eq!(def.retreat_cost, retreat);
        assert_eq!(def.prize_value, prizes);
        assert_eq!(def.has_rule_box, prizes > 1);
        assert_eq!(def.trait_mask, traits);
        assert!(!def.is_tera && !def.is_ace_spec);
        assert!(def.ability.is_none());
        assert_eq!(
            def.attacks.map(|a| a.map(|a| {
                assert!(a.program.is_some());
                (a.cost, a.base_damage)
            })),
            attacks
        );
    }
    for (evo, base) in [
        (prinplup(), piplup()),
        (empoleon(), prinplup()),
        (crustle(), dwebble()),
        (grimmsnarl(), morgrem()),
    ] {
        assert_eq!(def(evo).evolves_from_species, Some(def(base).species_id));
    }
    for (d, passive) in [
        (empoleon(), PassiveEffect::PreventOppAttackEffects),
        (relicanth(), PassiveEffect::CanUsePreEvolutionAttacks),
        (crustle(), PassiveEffect::PreventDamageFromOppRuleBox),
        (grimmsnarl(), PassiveEffect::None),
    ] {
        assert_eq!(def(d).passive, passive);
    }
    let trig = def(grimmsnarl()).trigger.unwrap();
    assert_eq!(
        (trig.kind, trig.optional, trig.named_group_bit),
        (TriggerKind::OnEvolveFromHand, true, None)
    );
    for d in [colress(), janine()] {
        let def = def(d);
        assert_eq!(def.supertype, Supertype::Trainer);
        assert_eq!(def.trainer_kind, Some(CoreTrainerKind::Supporter));
        assert!(def.trainer_program.is_some());
    }
    let text = &pool.card_text;
    for d in [
        prinplup(),
        empoleon(),
        relicanth(),
        dwebble(),
        crustle(),
        grimmsnarl(),
        colress(),
        janine(),
    ] {
        assert!(!text[d.0 as usize].trim().is_empty());
    }
}

#[test]
fn prinplup_pecks_for_twenty_and_targeted_dive_hits_only_the_bench_without_weakness() {
    let volcanion = pid("JTG", "31");
    let energy = [c(psychic()); 3];
    let under = [c(piplup())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &under,
        ..slot(prinplup())
    };
    board[OPP] = slot(genesect());
    let g = new_game(&board, &Zones::default());
    let mut peck = g.fork();
    peck.act(Action::Attack { attack_idx: 0 });
    assert_eq!(peck.damage(OPP), 20);
    // With no opposing Bench, Targeted Dive resolves without a prompt and does nothing.
    let mut empty = g.fork();
    empty.act(Action::Attack { attack_idx: 1 });
    assert_eq!(empty.view().phase, Phase::Main);
    assert_eq!(empty.view().active_seat, Seat::P1);
    assert_eq!(empty.damage(OPP), 0);

    board[OPP + 1] = slot(volcanion);
    board[OPP + 2] = slot(skarmory());
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 1 });
    assert_eq!(g.legal_actions(), [target(OPP + 1), target(OPP + 2)]);
    g.act(target(OPP + 1));
    // The Fire ex is weak to Water, but Weakness never applies on the Bench.
    assert_eq!(g.damage(OPP + 1), 70);
    assert_eq!(g.damage(OPP + 2), 0);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn empoleon_evolves_from_prinplup_and_iron_feathers_softens_the_next_hit_by_sixty() {
    let hand = [c(empoleon())];
    let pp_under = [c(piplup())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        under_evolutions: &pp_under,
        ..slot(prinplup())
    };
    board[OPP] = slot(genesect());
    let mut g = new_game(
        &board,
        &Zones {
            hand: [&hand, &[]],
            ..Zones::default()
        },
    );
    g.act(Action::Evolve {
        def_id: empoleon(),
        slot: 0,
    });
    let active = g.view().board[0].clone().unwrap();
    assert_eq!(active.root_def, Some(empoleon()));
    assert_eq!(active.under_evolutions, [prinplup(), piplup()]);

    let energy = [c(metal()), c(metal()), c(psychic())];
    let opp_energy = [c(metal()), c(metal()), c(psychic())];
    let under = [c(prinplup()), c(piplup())];
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &under,
        ..slot(empoleon())
    };
    board[OPP] = SettledBoardSlot {
        attached_energy: &opp_energy,
        ..slot(genesect())
    };
    let mut g = new_game(&board, &Zones::default());
    let mut ended = g.fork();
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 210);
    // Protect Charge (Metal, no Weakness/Resistance on Empoleon ex) lands for 150 - 60.
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(0), 90);

    ended.act(Action::EndTurn);
    ended.act(Action::Attack { attack_idx: 0 });
    assert_eq!(ended.damage(0), 150);
}

#[test]
fn emperors_stance_blocks_opposing_attack_effects_but_not_their_damage() {
    let mareep = pid("CRI", "27");
    let opp_energy = [c(id("Lightning Energy")), c(psychic())];
    let emp_under = [c(prinplup()), c(piplup())];
    let pp_under = [c(piplup())];
    let mut board = empty_board();
    board[OPP] = SettledBoardSlot {
        attached_energy: &opp_energy,
        ..slot(mareep)
    };
    for (defender, under, damage, paralyzed) in [
        (empoleon(), &emp_under[..], 20, false),
        // Control: Prinplup has no shield (and is weak to Lightning).
        (prinplup(), &pp_under[..], 40, true),
    ] {
        board[0] = SettledBoardSlot {
            under_evolutions: under,
            ..slot(defender)
        };
        let mut g = new_game(&board, &Zones::default());
        g.act(Action::EndTurn);
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        // Heads.
        g.state.apply_chance(&g.spec, 1).unwrap();
        g.state.verify_invariants().unwrap();
        let active = g.view().board[0].clone().unwrap();
        assert_eq!(active.damage, damage, "{defender:?}");
        assert_eq!(
            active.special_conditions & prizeline_core::COND_PARALYZED != 0,
            paralyzed,
            "{defender:?}"
        );
    }
}

#[test]
fn relicanth_lets_evolved_creatures_use_attacks_printed_beneath_them() {
    let energy = [c(metal()), c(psychic()), c(psychic())];
    let under = [c(beldum())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &under,
        ..slot(metang())
    };
    board[OPP] = slot(skarmory());
    let attack = |attack_idx| Action::Attack { attack_idx };
    let g = new_game(&board, &Zones::default());
    assert!(g.legal(attack(0)));
    assert!(!g.legal(attack(2)) && !g.legal(attack(3)));

    board[1] = slot(relicanth());
    let g = new_game(&board, &Zones::default());
    assert!(g.legal(attack(0)) && g.legal(attack(2)) && g.legal(attack(3)));
    let mut claws = g.fork();
    claws.act(attack(2));
    assert_eq!(claws.damage(OPP), 10);
    let mut g = g.fork();
    g.act(attack(3));
    // Beldum's recoil attack, used by Metang.
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 10);

    // Relicanth's own attack, and an unevolved creature gains nothing.
    let fc = [c(fighting()), c(psychic())];
    board[0] = SettledBoardSlot {
        attached_energy: &fc,
        ..slot(relicanth())
    };
    board[1] = slot(beldum());
    board[OPP] = slot(genesect());
    let mut g = new_game(&board, &Zones::default());
    assert!(!g.legal(attack(2)));
    g.act(attack(0));
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn dwebble_ascension_evolves_itself_from_the_deck_then_shuffles() {
    let top = [c(riolu()), c(crustle()), c(metal())];
    let energy = [c(psychic())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(dwebble())
    };
    board[1] = slot(beldum());
    board[OPP] = slot(genesect());
    let g = new_game(
        &board,
        &Zones {
            deck_top: [&top, &[]],
            ..Zones::default()
        },
    );
    let deck = g.view().own_deck_len;
    let mut g = g.fork();
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.legal_actions(), [Action::Done, choose(crustle())]);
    assert!(g.opp_view().legal_actions.is_empty());

    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.chance(0);
    let view = declined.view();
    assert_eq!(view.board[0].as_ref().unwrap().root_def, Some(dwebble()));
    assert_eq!(view.own_deck_len, deck);
    assert_eq!(view.active_seat, Seat::P1);

    g.act(choose(crustle()));
    g.chance(0);
    let view = g.view();
    let active = view.board[0].clone().unwrap();
    assert_eq!(active.root_def, Some(crustle()));
    assert_eq!(active.under_evolutions, [dwebble()]);
    assert_eq!(view.own_deck_len, deck - 1);
    assert_eq!(view.active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn crustle_shrugs_off_ex_attacks_and_superb_scissors_ignores_defender_effects() {
    let under = [c(dwebble())];
    let energy = [c(id("Grass Energy")), c(psychic()), c(psychic())];
    let opp_energy = [c(metal()), c(metal()), c(psychic())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &under,
        ..slot(crustle())
    };
    board[OPP] = SettledBoardSlot {
        attached_energy: &opp_energy,
        ..slot(genesect())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::EndTurn);
    // An ex attacker's damage is fully prevented.
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(0), 0);
    assert_eq!(g.view().active_seat, Seat::P0);
    // Protect Charge would cut this by 30; Superb Scissors ignores it, but Genesect ex still
    // resists Grass.
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 120 - 30);

    // A non-ex attacker damages Crustle normally.
    let fc = [c(fighting()), c(psychic())];
    board[OPP] = SettledBoardSlot {
        attached_energy: &fc,
        ..slot(riolu())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::EndTurn);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(0), 30);
}

#[test]
fn grimmsnarl_punk_up_attaches_up_to_five_dark_energy_among_marnie_creatures() {
    let top = [c(dark()); 6];
    let hand = [c(grimmsnarl())];
    let imp_under = [c(impidimp())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        under_evolutions: &imp_under,
        ..slot(morgrem())
    };
    board[1] = slot(impidimp());
    board[2] = slot(riolu());
    board[OPP] = slot(genesect());
    let mut g = new_game(
        &board,
        &Zones {
            deck_top: [&top, &[]],
            hand: [&hand, &[]],
            ..Zones::default()
        },
    );
    let deck = g.view().own_deck_len;
    g.act(Action::Evolve {
        def_id: grimmsnarl(),
        slot: 0,
    });
    assert_eq!(
        g.legal_actions(),
        [
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 }
        ]
    );
    let mut declined = g.fork();
    declined.act(Action::ChooseCount { count: 0 });
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.view().own_deck_len, deck);

    g.act(Action::ChooseCount { count: 1 });
    assert_eq!(g.legal_actions(), [Action::Done, choose(dark())]);
    // Only Marnie-trait creatures (including the freshly evolved Grimmsnarl ex) are hosts.
    for host in [0, 0, 0, 1, 1] {
        g.act(choose(dark()));
        assert_eq!(g.legal_actions(), [target(0), target(1)]);
        g.act(target(host));
    }
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 5);
    let active = view.board[0].clone().unwrap();
    assert_eq!(active.root_def, Some(grimmsnarl()));
    assert_eq!(active.under_evolutions, [morgrem(), impidimp()]);
    assert_eq!(active.attached_energy, [dark(); 3]);
    assert_eq!(view.board[1].as_ref().unwrap().attached_energy, [dark(); 2]);
    assert!(view.board[2].as_ref().unwrap().attached_energy.is_empty());
}

#[test]
fn shadow_bullet_hits_the_active_for_180_and_one_benched_creature_for_30() {
    let energy = [c(dark()); 2];
    let stack = [c(morgrem()), c(impidimp())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &stack,
        ..slot(grimmsnarl())
    };
    board[OPP] = slot(genesect());
    let mut lone = new_game(&board, &Zones::default());
    lone.act(Action::Attack { attack_idx: 0 });
    assert_eq!(lone.damage(OPP), 180);
    assert_eq!(lone.view().active_seat, Seat::P1);

    board[OPP + 1] = slot(skarmory());
    board[OPP + 2] = slot(genesect());
    let mut g = new_game(&board, &Zones::default());
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.legal_actions(), [target(OPP + 1), target(OPP + 2)]);
    g.act(target(OPP + 2));
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.damage(OPP + 1), 0);
    assert_eq!(g.damage(OPP + 2), 30);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn colress_tutors_one_stadium_and_one_energy_reveals_them_and_shuffles() {
    let top = [c(lab()), c(riolu()), c(dark()), c(metal())];
    let hand = [c(colress())];
    let play = Action::PlayTrainer { def_id: colress() };
    let mut board = empty_board();
    board[0] = slot(riolu());
    board[OPP] = slot(genesect());
    let mut g = new_game(
        &board,
        &Zones {
            deck_top: [&top, &[]],
            hand: [&hand, &[]],
            ..Zones::default()
        },
    );
    let deck = g.view().own_deck_len;
    g.act(play);
    assert_eq!(g.legal_actions(), [Action::Done, choose(lab())]);
    assert!(g.opp_view().legal_actions.is_empty());

    let energy_prompt = |g: &Game| {
        let legal = g.legal_actions();
        assert!(legal.contains(&Action::Done));
        for e in [dark(), metal(), psychic()] {
            assert!(legal.contains(&choose(e)));
        }
        assert!(!legal.contains(&choose(lab())) && !legal.contains(&choose(riolu())));
    };
    let mut energy_only = g.fork();
    energy_only.act(Action::Done);
    energy_prompt(&energy_only);
    energy_only.act(choose(metal()));
    energy_only.chance(0);
    let view = energy_only.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_hand, [metal()]);
    assert_eq!(view.own_deck_len, deck - 1);
    assert_eq!(energy_only.opp_view().opp_revealed_hand, [metal()]);

    g.act(choose(lab()));
    energy_prompt(&g);
    g.act(choose(dark()));
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(sorted(view.own_hand.clone()), sorted(vec![lab(), dark()]));
    assert_eq!(view.own_deck_len, deck - 2);
    assert_eq!(view.own_discard, [colress()]);
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        sorted(vec![lab(), dark()])
    );
}

#[test]
fn janines_secret_art_feeds_chosen_dark_creatures_and_poisons_a_fed_active() {
    let hand = [c(janine())];
    let top = [c(dark()), c(riolu()), c(dark()), c(dark())];
    let play = Action::PlayTrainer { def_id: janine() };
    let zones = Zones {
        deck_top: [&top, &[]],
        hand: [&hand, &[]],
        ..Zones::default()
    };
    let mut board = empty_board();
    board[0] = slot(riolu());
    board[1] = slot(beldum());
    // The opponent's Darkness creature does not count.
    board[OPP] = slot(impidimp());
    assert!(!new_game(&board, &zones).legal(play));

    board[0] = slot(impidimp());
    board[2] = slot(morgrem());
    let mut g = new_game(&board, &zones);
    let deck = g.view().own_deck_len;
    g.act(play);
    // Official ruling: Janine's Secret Art requires choosing at least 1 Darkness Pokémon (1 or 2).
    assert_eq!(g.legal_actions(), [target(0), target(2)]);
    assert!(g.opp_view().legal_actions.is_empty());
    let poisoned = |g: &Game, s: usize| {
        g.view().board[s].as_ref().unwrap().special_conditions & COND_POISONED != 0
    };

    // Bench only: no Poison.
    let mut bench_only = g.fork();
    bench_only.act(target(2));
    assert_eq!(bench_only.legal_actions(), [Action::Done, target(0)]);
    bench_only.act(Action::Done);
    assert_eq!(bench_only.legal_actions(), [Action::Done, choose(dark())]);
    bench_only.act(choose(dark()));
    bench_only.chance(0);
    let view = bench_only.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 1);
    assert_eq!(view.board[2].as_ref().unwrap().attached_energy, [dark()]);
    assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
    assert!(!poisoned(&bench_only, 0));

    // The Active is chosen but receives nothing: no Poison either.
    let mut empty_handed = g.fork();
    empty_handed.act(target(0));
    empty_handed.act(Action::Done);
    empty_handed.act(Action::Done);
    empty_handed.chance(0);
    assert_eq!(empty_handed.view().own_deck_len, deck);
    assert!(!poisoned(&empty_handed, 0));

    g.act(target(0));
    assert_eq!(g.legal_actions(), [Action::Done, target(2)]);
    g.act(target(2));
    g.act(choose(dark()));
    g.act(choose(dark()));
    g.chance(0);
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 2);
    assert_eq!(view.board[0].as_ref().unwrap().attached_energy, [dark()]);
    assert_eq!(view.board[2].as_ref().unwrap().attached_energy, [dark()]);
    assert!(view.board[1].as_ref().unwrap().attached_energy.is_empty());
    assert!(poisoned(&g, 0));
    assert!(!poisoned(&g, 2));
    assert_eq!(view.own_discard, [janine()]);
}
