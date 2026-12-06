//! Card behavior tests for the `hop_iono_lightning` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::author::cost_c;
use crate::test_harness::*;
use crate::traits::{TRAIT_HOP, TRAIT_IONO, TRAIT_MEGA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{PrintingId, compile_standard_card_pool, resolve_printing};
use prizeline_core::{Action, COND_CONFUSED, Phase, Seat, SettledBoardSlot};
use prizeline_core::{BoardFilter, Element, EnergyCost, PassiveEffect};
use prizeline_dsl::{verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("JTG", "138"),
    ("JTG", "135"),
    ("JTG", "136"),
    ("ASC", "95"),
    ("JTG", "54"),
    ("JTG", "55"),
    ("ASC", "59"),
    ("ASC", "60"),
    ("MEG", "49"),
    ("JTG", "111"),
    ("JTG", "117"),
    ("JTG", "147"),
    ("JTG", "148"),
    ("JTG", "154"),
    ("ASC", "96"),
    ("MEG", "50"),
    ("PBL", "24"),
    ("JTG", "53"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "177", "JTG", "138"),
    alias("JTG", "170", "JTG", "135"),
    alias("ASC", "71", "JTG", "54"),
    alias("ASC", "231", "JTG", "54"),
    alias("SVP", "182", "JTG", "55"),
    alias("JTG", "163", "JTG", "55"),
    alias("ASC", "72", "JTG", "55"),
    alias("BLK", "30", "ASC", "59"),
    alias("BLK", "113", "ASC", "59"),
    alias("BLK", "31", "ASC", "60"),
    alias("BLK", "114", "ASC", "60"),
    alias("SVP", "193", "JTG", "111"),
    alias("JTG", "176", "JTG", "111"),
    alias("JTG", "186", "JTG", "111"),
    alias("SVP", "184", "JTG", "117"),
    alias("ASC", "237", "ASC", "96"),
    alias("MEG", "158", "MEG", "50"),
    alias("PBL", "89", "PBL", "24"),
    alias("SVP", "194", "JTG", "53"),
    alias("JTG", "172", "JTG", "53"),
    alias("JTG", "183", "JTG", "53"),
    alias("JTG", "188", "JTG", "53"),
    alias("ASC", "70", "JTG", "53"),
    alias("ASC", "279", "JTG", "53"),
];

fn board<'a>(name: &str, energy: &'a [Card]) -> Board<'a> {
    let mut slots = empty_board();
    slots[0] = slot(name, energy);
    slots[OPP] = slot("Mega Kangaskhan ex", &[]);
    slots
}

fn new_game(slots: &Board<'_>, hand: &[Card], discard: &[Card], opp_prizes: usize) -> Game {
    game_with_extras(slots, hand, discard, opp_prizes, &[], None)
}

/// Like `new_game`, with `deck_top` on top of the first player's deck and an optional
/// Stadium in play. Prizes the opponent already took sit in its hand; decks are padded
/// with Lightning Energy.
fn game_with_extras(
    slots: &Board<'_>,
    hand: &[Card],
    discard: &[Card],
    opp_prizes: usize,
    deck_top: &[Card],
    stadium: Option<(Card, Seat)>,
) -> Game {
    let mut pos = Position::on(*slots);
    pos.filler = card("Lightning Energy");
    pos.prizes = [vec![pos.filler; 6], vec![pos.filler; opp_prizes]];
    pos.hand = [hand.to_vec(), vec![pos.filler; 6 - opp_prizes]];
    pos.discard[0] = discard.to_vec();
    pos.deck[0] = deck_top.to_vec();
    pos.stadium = stadium;
    pos.game()
}

/// Resolve prize picks, promotions, and shuffles with the first legal choice.
fn settle_to_main(game: &mut Game) {
    game.settle();
    while game.state.phase() != Phase::Main && game.state.outcome().is_none() {
        let first = game.legal_actions()[0];
        game.act(first);
        game.settle();
    }
}

#[test]
fn printings_compile_verify_and_render_with_their_printed_stats() {
    use Element::{Colorless, Darkness, Fighting, Lightning, Psychic};
    let pool = compile_standard_card_pool().unwrap();
    let stats = [
        (
            "Hop's Cramorant",
            110,
            Colorless,
            Lightning,
            Some(Fighting),
            1,
            TRAIT_HOP,
            None,
            cost_c(1),
        ),
        (
            "Hop's Wooloo",
            70,
            Colorless,
            Fighting,
            None,
            1,
            TRAIT_HOP,
            None,
            cost_c(3),
        ),
        (
            "Hop's Dubwool",
            120,
            Colorless,
            Fighting,
            None,
            2,
            TRAIT_HOP,
            Some("Hop's Wooloo"),
            cost_c(3),
        ),
        (
            "Hop's Phantump",
            70,
            Psychic,
            Darkness,
            Some(Fighting),
            2,
            TRAIT_HOP,
            None,
            cost_c(1),
        ),
        (
            "Iono's Wattrel",
            60,
            Lightning,
            Lightning,
            Some(Fighting),
            1,
            TRAIT_IONO,
            None,
            EnergyCost::single(Lightning, 1, 0),
        ),
        (
            "Iono's Kilowattrel",
            120,
            Lightning,
            Lightning,
            Some(Fighting),
            1,
            TRAIT_IONO,
            Some("Iono's Wattrel"),
            EnergyCost::single(Lightning, 1, 2),
        ),
        (
            "Tynamo",
            40,
            Lightning,
            Fighting,
            None,
            0,
            0,
            None,
            cost_c(1),
        ),
        (
            "Eelektrik",
            90,
            Lightning,
            Fighting,
            None,
            2,
            0,
            Some("Tynamo"),
            EnergyCost::single(Lightning, 2, 1),
        ),
        (
            "Electrike",
            70,
            Lightning,
            Fighting,
            None,
            1,
            0,
            None,
            EnergyCost::single(Lightning, 1, 0),
        ),
    ];
    // The remaining printings carry rule boxes, Trainers, or two attacks and are
    // pinned by `m7b_printings_compile_with_their_printed_stats`.
    assert_eq!(entries().len(), stats.len() + M7B_PRINTINGS);
    for (entry, (name, hp, element, weakness, resistance, retreat, mask, base, cost)) in
        entries().iter().zip(stats)
    {
        assert_eq!(entry.canonical_name, name);
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        let url = format!(
            "https://limitlesstcg.com/cards/{}/{}",
            entry.canonical_set, entry.canonical_number
        );
        assert_eq!(entry.provenance.ruling.source, url);
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap();
        let def = &pool.card_defs[idx];
        assert_eq!(
            (
                def.hp,
                def.element,
                def.weakness,
                def.resistance,
                def.retreat_cost,
                def.trait_mask
            ),
            (hp, element, Some(weakness), resistance, retreat, mask)
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|n| pool.card_defs[card(n).0.0 as usize].species_id)
        );
        assert_eq!(
            def.stage,
            Some(if base.is_some() {
                prizeline_core::Stage::Stage1
            } else {
                prizeline_core::Stage::Basic
            })
        );
        assert_eq!(def.prize_value, 1);
        assert!(!def.has_rule_box);
        let attack = def.attacks[0].unwrap();
        assert_eq!(attack.cost, cost);
        assert!(def.attacks[1].is_none());
        for pid in attack
            .program
            .into_iter()
            .chain(def.ability.and_then(|a| a.program))
            .chain(def.trigger.map(|t| t.program))
        {
            verify_program(&pool.programs[pid.0 as usize]).unwrap();
        }
        let text = &pool.card_text[idx];
        assert!(text.contains(&format!("{hp} HP.")) && text.contains("Attack ["));
        assert_eq!(
            text.contains("Ability (once per turn)"),
            def.ability.is_some()
        );
        assert_eq!(text.contains("(optional)"), def.trigger.is_some());
    }
    for a in PRINTING_ALIASES {
        let canonical =
            resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
        assert_eq!(
            resolve_printing(&PrintingId::new(a.set, a.number)),
            Some(canonical)
        );
    }
}

#[test]
fn cramorant_attack_is_always_declarable_and_hits_only_at_three_or_four_opposing_prizes() {
    let energy = [card("Lightning Energy")];
    for prizes in 1..=6 {
        let mut game = new_game(&board("Hop's Cramorant", &energy), &[], &[], prizes);
        game.act(ATTACK_0);
        assert_eq!(
            game.damage(OPP),
            if matches!(prizes, 3 | 4) { 120 } else { 0 }
        );
        assert_eq!(game.state.active_seat(), Seat::P1);
    }
}

#[test]
fn wooloo_attacks_and_dubwool_offers_the_evolving_player_a_bench_choice() {
    let energy = [card("Lightning Energy"); 3];
    let hand = [card("Hop's Dubwool")];
    let mut slots = board("Hop's Wooloo", &energy);
    let evolve = Action::Evolve {
        def_id: hand[0].0,
        slot: 0,
    };
    let mut solo = new_game(&slots, &hand, &[], 6);
    solo.act(evolve);
    assert_eq!(solo.state.phase(), Phase::Main);
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 80);

    slots[OPP + 1] = slot("Tynamo", &[]);
    slots[OPP + 2] = slot("Electrike", &[]);
    let mut game = new_game(&slots, &hand, &[], 6);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 50);
    for accept in [false, true] {
        let mut game = new_game(&slots, &hand, &[], 6);
        game.act(evolve);
        game.act(Action::ChooseCount {
            count: u8::from(accept),
        });
        if accept {
            let targets = [
                Action::ChooseSlot {
                    slot: (OPP + 1) as u8,
                },
                Action::ChooseSlot {
                    slot: (OPP + 2) as u8,
                },
            ];
            assert_eq!(game.view().legal_actions, targets);
            game.act(targets[1]);
        }
        let expected = if accept {
            "Electrike"
        } else {
            "Mega Kangaskhan ex"
        };
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().root_def,
            Some(card(expected).0)
        );
    }
}

#[test]
fn phantump_coin_shields_damage_and_attack_effects_for_one_opposing_turn() {
    let energy = [card("Psychic Energy"); 2];
    let mut slots = board("Hop's Phantump", &energy[..1]);
    slots[OPP] = slot("Munkidori", &energy);
    for heads in [false, true] {
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(ATTACK_0);
        game.flip(heads);
        assert_eq!(game.damage(OPP), 10);
        game.act(ATTACK_0);
        assert_eq!(game.damage(0), if heads { 0 } else { 60 });
        assert_eq!(
            game.view().board[0].as_ref().unwrap().special_conditions,
            if heads { 0 } else { COND_CONFUSED }
        );
        if heads {
            game.act(Action::EndTurn);
            game.act(ATTACK_0);
            assert_eq!(game.damage(0), 60);
            assert_eq!(
                game.view().board[0].as_ref().unwrap().special_conditions,
                COND_CONFUSED
            );
        }
    }
}

#[test]
fn wattrel_applies_weakness_once_to_the_result_of_quick_attack() {
    let energy = [card("Lightning Energy")];
    let mut slots = board("Iono's Wattrel", &energy);
    slots[OPP] = slot("Hop's Cramorant", &[]);
    for (heads, damage) in [(false, 20), (true, 60)] {
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(ATTACK_0);
        game.flip(heads);
        assert_eq!(game.damage(OPP), damage);
    }
}

#[test]
fn flashing_draw_requires_drawable_cards_and_a_basic_lightning_on_the_user() {
    let energy = [card("Lightning Energy"); 3];
    let wrong = [card("Ignition Energy"), card("Fire Energy")];
    let base = [card("Iono's Wattrel")];
    let mut slots = board("Iono's Kilowattrel", &energy);
    slots[0].under_evolutions = &base;
    slots[1] = SettledBoardSlot {
        under_evolutions: &base,
        ..slot("Iono's Kilowattrel", &wrong)
    };
    let use_first = Action::UseAbility { slot: 0 };
    let use_second = Action::UseAbility { slot: 1 };
    let hand = [card("Fire Energy"); 6];
    let mut game = new_game(&slots, &hand[..2], &[], 6);
    assert!(!game.view().legal_actions.contains(&use_second));
    game.act(use_first);
    let pay = Action::ChooseCardDef {
        def_id: energy[0].0,
    };
    assert_eq!(game.view().legal_actions, [pay]);
    game.act(pay);
    let view = game.view();
    assert_eq!(view.own_hand.len(), 6);
    assert_eq!(view.own_discard, [energy[0].0]);
    assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 2);
    game.act(Action::AttachEnergy {
        def_id: energy[0].0,
        slot: 1,
    });
    let legal = game.view().legal_actions;
    assert!(!legal.contains(&use_first) && legal.contains(&use_second));
    game.act(use_second);
    assert_eq!(game.view().legal_actions, [pay]);
    game.act(pay);
    assert_eq!(game.view().own_hand.len(), 6);
    assert_eq!(
        game.view().board[1].as_ref().unwrap().attached_energy.len(),
        2
    );

    let full = new_game(&slots, &hand, &[], 6);
    assert!(!full.view().legal_actions.contains(&use_first));
    // Nine in play plus six prizes leaves 45 cards to put in discard.
    let empty = new_game(&slots, &[], &[card("Fire Energy"); 45], 6);
    assert!(!empty.view().legal_actions.contains(&use_first));
    let mut attack = new_game(&slots, &[], &[], 6);
    attack.act(ATTACK_0);
    assert_eq!(attack.damage(OPP), 70);
}

#[test]
fn dynamotor_filters_the_discard_and_attaches_only_to_a_friendly_bench() {
    let energy = [card("Lightning Energy"); 3];
    let base = [card("Tynamo")];
    let mut slots = board("Eelektrik", &energy);
    slots[0].under_evolutions = &base;
    slots[OPP + 1] = slot("Electrike", &[]);
    let discard = [
        card("Fire Energy"),
        card("Ignition Energy"),
        energy[0],
        energy[0],
    ];
    let activate = Action::UseAbility { slot: 0 };
    let no_bench = new_game(&slots, &[], &discard, 6);
    assert!(!no_bench.view().legal_actions.contains(&activate));
    slots[1] = SettledBoardSlot {
        under_evolutions: &base,
        ..slot("Eelektrik", &[])
    };
    slots[2] = slot("Electrike", &[]);
    let no_lightning = new_game(&slots, &[], &discard[..2], 6);
    assert!(!no_lightning.view().legal_actions.contains(&activate));
    let mut game = new_game(&slots, &[], &discard, 6);
    for (user, recipient) in [(0, 2), (1, 1)] {
        game.act(Action::UseAbility { slot: user });
        let pick = Action::ChooseCardDef {
            def_id: energy[0].0,
        };
        assert_eq!(game.view().legal_actions, [pick]);
        game.act(pick);
        let benches = [
            Action::ChooseSlot { slot: 1 },
            Action::ChooseSlot { slot: 2 },
        ];
        assert_eq!(game.view().legal_actions, benches);
        game.act(Action::ChooseSlot { slot: recipient });
        assert_eq!(
            game.view().board[recipient as usize]
                .as_ref()
                .unwrap()
                .attached_energy,
            [energy[0].0]
        );
        assert!(!game.view().legal_actions.contains(&activate));
    }
    assert_eq!(game.view().own_discard.len(), 2);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 50);
}

#[test]
fn tynamo_heals_one_counter_from_itself_and_electrike_takes_recoil() {
    let energy = [card("Lightning Energy")];
    let mut slots = board("Tynamo", &energy);
    slots[1] = slot("Electrike", &[]);
    slots[1].damage = 20;
    for (before, after) in [(0, 0), (10, 0), (30, 20)] {
        slots[0].damage = before;
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(ATTACK_0);
        assert_eq!(
            (game.damage(0), game.damage(1), game.damage(OPP)),
            (after, 20, 0)
        );
    }

    slots[0] = slot("Electrike", &energy);
    slots[OPP] = slot("Hop's Cramorant", &[]);
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_0);
    assert_eq!((game.damage(OPP), game.damage(0)), (60, 10));
}

// ---- M7b printings -------------------------------------------------------------

const M7B_PRINTINGS: usize = 9;

fn metal() -> Card {
    by_printing("MEE", "16")
}
fn evolved<'a>(name: &str, base: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        under_evolutions: base,
        ..slot(name, energy)
    }
}

#[allow(clippy::too_many_arguments)]
fn assert_creature(
    pool: &crate::worlds_2026::CompiledCardPool,
    name: &str,
    hp: u16,
    element: Element,
    weakness: Element,
    resistance: Option<Element>,
    retreat: u8,
    prizes: u8,
    mask: u32,
    base: Option<&str>,
    costs: &[EnergyCost],
) {
    let def = &pool.card_defs[card(name).0.0 as usize];
    assert_eq!(
        (
            def.hp,
            def.element,
            def.weakness,
            def.resistance,
            def.retreat_cost,
            def.prize_value,
            def.has_rule_box,
            def.trait_mask,
        ),
        (
            hp,
            element,
            Some(weakness),
            resistance,
            retreat,
            prizes,
            prizes > 1,
            mask
        ),
        "{name}"
    );
    assert_eq!(
        def.stage,
        Some(if base.is_some() {
            prizeline_core::Stage::Stage1
        } else {
            prizeline_core::Stage::Basic
        }),
        "{name}"
    );
    assert_eq!(
        def.evolves_from_species,
        base.map(|n| pool.card_defs[card(n).0.0 as usize].species_id),
        "{name}"
    );
    let printed: Vec<_> = def.attacks.iter().flatten().map(|a| a.cost).collect();
    assert_eq!(printed, costs, "{name}");
}

#[test]
fn m7b_printings_compile_with_their_printed_stats() {
    use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
    use prizeline_core::TrainerKind as Kind;
    let pool = compile_standard_card_pool().unwrap();
    let l = |n| EnergyCost::single(Lightning, n, 0);
    // (name, hp, element, weakness, resistance, retreat, prizes, traits, base, costs)
    type Row<'a> = (
        &'a str,
        u16,
        Element,
        Element,
        Option<Element>,
        u8,
        u8,
        u32,
        Option<&'a str>,
        Vec<EnergyCost>,
    );
    let rows: [Row<'_>; 7] = [
        (
            "Hop's Zacian ex",
            230,
            Metal,
            Fire,
            Some(Grass),
            2,
            2,
            TRAIT_HOP,
            None,
            vec![cost_c(1), EnergyCost::single(Metal, 3, 1)],
        ),
        (
            "Hop's Snorlax",
            150,
            Colorless,
            Fighting,
            None,
            4,
            1,
            TRAIT_HOP,
            None,
            vec![cost_c(3)],
        ),
        (
            "Hop's Trevenant",
            140,
            Psychic,
            Darkness,
            Some(Fighting),
            2,
            1,
            TRAIT_HOP,
            Some("Hop's Phantump"),
            vec![cost_c(1), EnergyCost::single(Psychic, 1, 2)],
        ),
        (
            "Mega Manectric ex",
            330,
            Lightning,
            Fighting,
            None,
            0,
            3,
            TRAIT_MEGA,
            Some("Electrike"),
            vec![l(2), l(3)],
        ),
        (
            "Manectric",
            120,
            Lightning,
            Fighting,
            None,
            1,
            1,
            0,
            Some("Electrike"),
            vec![l(2), l(3)],
        ),
        (
            "Iono's Bellibolt ex",
            280,
            Lightning,
            Fighting,
            None,
            2,
            2,
            TRAIT_IONO,
            Some("Iono's Tadbulb"),
            vec![EnergyCost::single(Lightning, 3, 1)],
        ),
        (
            "Hop's Phantump",
            70,
            Psychic,
            Darkness,
            Some(Fighting),
            2,
            1,
            TRAIT_HOP,
            None,
            vec![cost_c(1)],
        ),
    ];
    for (name, hp, element, weakness, resistance, retreat, prizes, mask, base, costs) in rows {
        assert_creature(
            &pool, name, hp, element, weakness, resistance, retreat, prizes, mask, base, &costs,
        );
    }
    let def = |name: &str| pool.card_defs[card(name).0.0 as usize];
    let hop_boost = |both_players: bool| PassiveEffect::DamageBoostForBoardFilter {
        filter: BoardFilter::HasTrait(TRAIT_HOP),
        amount: 30,
        non_stacking: !both_players,
        both_players,
    };
    assert_eq!(def("Hop's Snorlax").passive, hop_boost(false));
    assert_eq!(def("Postwick").passive, hop_boost(true));
    assert_eq!(
        def("Hop's Choice Band").passive,
        PassiveEffect::HostAttackModifiersForTrait {
            trait_mask: TRAIT_HOP,
            colorless: 1,
            damage: 30
        }
    );
    let streamer = def("Iono's Bellibolt ex").ability.unwrap();
    assert!(streamer.unlimited_per_turn && streamer.named_group_bit.is_none());
    for (name, kind) in [
        ("Hop's Bag", Kind::Item),
        ("Hop's Choice Band", Kind::Tool),
        ("Postwick", Kind::Stadium),
    ] {
        let d = def(name);
        assert_eq!(d.trainer_kind, Some(kind));
        assert_eq!(d.trainer_program.is_some(), kind == Kind::Item);
        assert!(d.attacks.iter().all(Option::is_none) && d.ability.is_none());
    }

    let fresh = &entries()[entries().len() - M7B_PRINTINGS..];
    assert_eq!(fresh[0].canonical_name, "Hop's Zacian ex");
    for entry in fresh {
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        let url = format!(
            "https://limitlesstcg.com/cards/{}/{}",
            entry.canonical_set, entry.canonical_number
        );
        assert_eq!(entry.provenance.ruling.source, url);
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap();
        assert_eq!(card(entry.canonical_name).0.0 as usize, idx);
        let def = &pool.card_defs[idx];
        for pid in def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .chain(def.ability.and_then(|a| a.program))
            .chain(def.trainer_program)
        {
            verify_program(&pool.programs[pid.0 as usize]).unwrap();
        }
        assert!(!pool.card_text[idx].is_empty());
    }
}

#[test]
fn zacian_insta_strike_snipes_one_reserve_and_brave_slash_locks_only_itself() {
    let energy = [metal(), metal(), metal(), card("Lightning Energy")];
    let mut slots = board("Hop's Zacian ex", &energy);
    let mut lone = new_game(&slots, &[], &[], 6);
    lone.act(ATTACK_0);
    assert_eq!(lone.damage(OPP), 30);
    assert_eq!(lone.state.active_seat(), Seat::P1);

    slots[OPP + 1] = slot("Tynamo", &[]);
    slots[OPP + 2] = slot("Electrike", &[]);
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_0);
    let targets = [target(OPP + 1), target(OPP + 2)];
    assert_eq!(game.legal_actions(), targets);
    game.act(targets[1]);
    assert_eq!(
        (game.damage(OPP), game.damage(OPP + 1), game.damage(OPP + 2)),
        (30, 0, 30)
    );
    assert_eq!(game.state.active_seat(), Seat::P1);

    let mut slash = new_game(&slots, &[], &[], 6);
    slash.act(ATTACK_1);
    assert_eq!(slash.damage(OPP), 240);
    slash.act(Action::EndTurn);
    let legal = slash.legal_actions();
    assert!(legal.contains(&ATTACK_0) && !legal.contains(&ATTACK_1));
    slash.act(Action::EndTurn);
    slash.act(Action::EndTurn);
    assert!(slash.legal_actions().contains(&ATTACK_1));

    // The band waives Insta-Strike's lone Colorless and boosts only the Active hit.
    let band = [card("Hop's Choice Band")];
    slots[0] = SettledBoardSlot {
        attached_tools: &band,
        ..slot("Hop's Zacian ex", &[])
    };
    let mut banded = new_game(&slots, &[], &[], 6);
    assert!(banded.legal_actions().contains(&ATTACK_0));
    banded.act(ATTACK_0);
    banded.act(targets[0]);
    assert_eq!((banded.damage(OPP), banded.damage(OPP + 1)), (60, 30));
    let metals = [metal(); 3];
    slots[0].attached_energy = &metals;
    assert!(
        new_game(&slots, &[], &[], 6)
            .legal_actions()
            .contains(&ATTACK_1)
    );
    slots[0].attached_tools = &[];
    assert!(
        !new_game(&slots, &[], &[], 6)
            .legal_actions()
            .contains(&ATTACK_1)
    );
}

#[test]
fn snorlax_adds_thirty_once_to_its_owners_hop_attacks_on_the_active() {
    let energy = [card("Lightning Energy"); 3];
    let snorlax = || slot("Hop's Snorlax", &[]);
    let mut slots = board("Hop's Wooloo", &energy);
    let hit = |slots: &Board<'_>| {
        let mut game = new_game(slots, &[], &[], 6);
        game.act(ATTACK_0);
        game.damage(OPP)
    };
    assert_eq!(hit(&slots), 50);
    slots[OPP + 1] = snorlax();
    assert_eq!(hit(&slots), 50, "an opposing copy does not help");
    slots[1] = snorlax();
    assert_eq!(hit(&slots), 80);
    slots[2] = snorlax();
    assert_eq!(hit(&slots), 80, "a second copy does not stack");
    slots[0] = slot("Electrike", &energy[..1]);
    assert_eq!(hit(&slots), 30, "non-Hop attackers gain nothing");

    slots[0] = slot("Hop's Snorlax", &energy);
    let mut press = new_game(&slots, &[], &[], 6);
    press.act(ATTACK_0);
    assert_eq!((press.damage(OPP), press.damage(0)), (170, 80));
}

#[test]
fn postwick_boosts_hop_attackers_on_both_sides_and_stacks_with_snorlax() {
    let energy = [card("Lightning Energy"); 3];
    let postwick = card("Postwick");
    let mut slots = board("Hop's Wooloo", &energy);
    let hit = |slots: &Board<'_>, owner| {
        let mut game = game_with_extras(slots, &[], &[], 6, &[], Some((postwick, owner)));
        game.act(ATTACK_0);
        game.damage(OPP)
    };
    assert_eq!(hit(&slots, Seat::P1), 80);
    slots[1] = slot("Hop's Snorlax", &[]);
    assert_eq!(hit(&slots, Seat::P0), 110);
    slots[0] = slot("Electrike", &energy[..1]);
    assert_eq!(hit(&slots, Seat::P0), 30);

    let mut played = new_game(&board("Hop's Wooloo", &energy), &[postwick], &[], 6);
    played.act(Action::PlayTrainer { def_id: postwick.0 });
    assert_eq!(played.view().stadium, Some((postwick.0, Seat::P0)));
    played.act(ATTACK_0);
    assert_eq!(played.damage(OPP), 80);

    let mut slots = board("Mega Kangaskhan ex", &[]);
    slots[OPP] = slot("Hop's Wooloo", &energy);
    for (stadium, expected) in [(None, 50), (Some((postwick, Seat::P0)), 80)] {
        let mut game = game_with_extras(&slots, &[], &[], 6, &[], stadium);
        game.act(Action::EndTurn);
        game.act(ATTACK_0);
        assert_eq!(game.damage(0), expected);
    }
}

#[test]
fn choice_band_discounts_and_boosts_only_hop_hosts() {
    let energy = [card("Lightning Energy"); 2];
    let band = card("Hop's Choice Band");
    let mut game = new_game(&board("Hop's Wooloo", &energy), &[band], &[], 6);
    assert!(!game.legal_actions().contains(&ATTACK_0));
    game.act(Action::AttachTool {
        def_id: band.0,
        slot: 0,
    });
    assert!(game.legal_actions().contains(&ATTACK_0));
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 80);

    let tools = [band];
    let mut slots = board("Electrike", &[]);
    slots[0].attached_tools = &tools;
    assert!(
        !new_game(&slots, &[], &[], 6)
            .legal_actions()
            .contains(&ATTACK_0)
    );
    slots[0].attached_energy = &energy[..1];
    let mut plain = new_game(&slots, &[], &[], 6);
    plain.act(ATTACK_0);
    assert_eq!(plain.damage(OPP), 30);

    slots[0] = SettledBoardSlot {
        attached_tools: &tools,
        ..slot("Hop's Wooloo", &energy)
    };
    slots[1] = slot("Hop's Snorlax", &[]);
    let mut stacked =
        game_with_extras(&slots, &[], &[], 6, &[], Some((card("Postwick"), Seat::P1)));
    stacked.act(ATTACK_0);
    assert_eq!(stacked.damage(OPP), 140);
}

#[test]
fn hops_bag_benches_up_to_two_basic_hop_creatures_from_the_deck() {
    let bag = card("Hop's Bag");
    let play = Action::PlayTrainer { def_id: bag.0 };
    let deck = [
        card("Hop's Dubwool"),
        card("Tynamo"),
        card("Hop's Wooloo"),
        card("Hop's Cramorant"),
        card("Hop's Snorlax"),
    ];
    let mut slots = board("Hop's Wooloo", &[]);
    let mut game = game_with_extras(&slots, &[bag], &[], 6, &deck, None);
    game.act(play);
    let legal = game.legal_actions();
    for name in ["Hop's Wooloo", "Hop's Cramorant", "Hop's Snorlax"] {
        assert!(legal.contains(&choose(name)), "{name}");
    }
    for name in ["Hop's Dubwool", "Tynamo"] {
        assert!(!legal.contains(&choose(name)), "{name}");
    }
    game.act(choose("Hop's Cramorant"));
    game.act(choose("Hop's Snorlax"));
    settle_to_main(&mut game);
    let mut benched = [game.slot_def(1), game.slot_def(2)];
    benched.sort();
    let mut expected = [
        Some(card("Hop's Cramorant").0),
        Some(card("Hop's Snorlax").0),
    ];
    expected.sort();
    assert_eq!(benched, expected);
    assert_eq!(game.view().own_discard, [bag.0]);

    let mut none = game_with_extras(&slots, &[bag], &[], 6, &deck, None);
    none.act(play);
    none.act(Action::Done);
    settle_to_main(&mut none);
    assert_eq!(none.slot_def(1), None);

    slots[1..=4].fill(slot("Tynamo", &[]));
    let mut last = game_with_extras(&slots, &[bag], &[], 6, &deck, None);
    last.act(play);
    last.act(choose("Hop's Wooloo"));
    settle_to_main(&mut last);
    assert_eq!(last.slot_def(5), Some(card("Hop's Wooloo").0));
    slots[5] = slot("Tynamo", &[]);
    let full = game_with_extras(&slots, &[bag], &[], 6, &deck, None);
    assert!(!full.legal_actions().contains(&play));
}

#[test]
fn trevenant_revenge_needs_a_hop_creature_knocked_out_by_attack_damage() {
    let phantump = [card("Hop's Phantump")];
    let electrike = [card("Electrike")];
    let one = [card("Lightning Energy")];
    let two = [card("Lightning Energy"); 2];
    for (fallen, revenge) in [("Hop's Wooloo", 130), ("Tynamo", 30)] {
        let mut slots = board(fallen, &[]);
        slots[1] = evolved("Hop's Trevenant", &phantump, &one);
        slots[OPP] = evolved("Mega Manectric ex", &electrike, &two);
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(Action::EndTurn);
        game.act(ATTACK_0);
        settle_to_main(&mut game);
        assert_eq!(game.state.active_seat(), Seat::P0);
        assert_eq!(game.slot_def(0), Some(card("Hop's Trevenant").0));
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), revenge, "{fallen}");
        // The bonus only looks back at the immediately preceding opposing turn.
        game.act(Action::EndTurn);
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), revenge + 30, "{fallen}");
    }

    let corner = [card("Psychic Energy"), one[0], one[0]];
    let three = [card("Lightning Energy"); 3];
    let mut slots = board("Hop's Trevenant", &corner);
    slots[0].under_evolutions = &phantump;
    slots[OPP] = slot("Mega Kangaskhan ex", &three);
    slots[OPP + 1] = slot("Tynamo", &[]);
    let retreat = Action::Retreat {
        bench_slot: (OPP + 1) as u8,
    };
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 30);
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_1);
    assert_eq!(game.damage(OPP), 90);
    assert!(!game.legal_actions().contains(&retreat));
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(game.legal_actions().contains(&retreat));
}

#[test]
fn mega_manectric_flash_ray_blocks_basic_attackers_and_blasting_discard_is_optional() {
    let electrike = [card("Electrike")];
    let phantump = [card("Hop's Phantump")];
    let three = [card("Lightning Energy"); 3];
    let mut slots = board("Mega Manectric ex", &three);
    slots[0].under_evolutions = &electrike;
    slots[OPP] = slot("Mega Kangaskhan ex", &three);
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 120);
    game.act(ATTACK_0);
    game.flip(false);
    assert_eq!(game.damage(0), 0, "basic attacker blocked");
    game.act(Action::EndTurn);
    game.act(ATTACK_0);
    game.flip(false);
    assert_eq!(game.damage(0), 200, "shield lapses after one opposing turn");

    slots[OPP] = evolved("Hop's Trevenant", &phantump, &three[..1]);
    let mut game = new_game(&slots, &[], &[], 6);
    game.act(ATTACK_0);
    game.act(ATTACK_0);
    assert_eq!(game.damage(0), 30, "evolution attacker unaffected");

    slots[OPP] = slot("Mega Kangaskhan ex", &[]);
    for discard in [false, true] {
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(ATTACK_1);
        let modes = [
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 },
        ];
        assert_eq!(game.legal_actions(), modes);
        game.act(modes[usize::from(discard)]);
        let view = game.view();
        if discard {
            assert_eq!(view.own_discard, [three[0].0; 3]);
            assert!(view.board[0].as_ref().unwrap().attached_energy.is_empty());
            assert_eq!(
                view.opp_discard.first(),
                Some(&card("Mega Kangaskhan ex").0)
            );
        } else {
            assert_eq!(game.damage(OPP), 200);
            assert_eq!(view.board[0].as_ref().unwrap().attached_energy.len(), 3);
            assert!(view.own_discard.is_empty());
        }
    }
}

#[test]
fn manectric_barrier_blocks_evolution_attackers_and_sonic_edge_ignores_defender_effects() {
    let electrike = [card("Electrike")];
    let phantump = [card("Hop's Phantump")];
    let three = [card("Lightning Energy"); 3];
    let mut slots = board("Manectric", &three);
    slots[0].under_evolutions = &electrike;
    for (attacker, expected) in [
        (evolved("Hop's Trevenant", &phantump, &three[..1]), 0),
        (slot("Electrike", &three[..1]), 30),
    ] {
        slots[OPP] = attacker;
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), 50);
        game.act(ATTACK_0);
        assert_eq!(game.damage(0), expected);
    }

    slots[OPP] = evolved("Manectric", &electrike, &three);
    for (attack, expected) in [(ATTACK_0, 0), (ATTACK_1, 110)] {
        let mut game = new_game(&slots, &[], &[], 6);
        game.act(Action::EndTurn);
        game.act(ATTACK_0);
        assert_eq!(game.damage(0), 50);
        game.act(attack);
        assert_eq!(game.damage(OPP), expected);
    }
}

#[test]
fn bellibolt_streamer_attaches_basic_lightning_to_iono_creatures_without_a_turn_cap() {
    let lightning = card("Lightning Energy");
    let fire = card("Fire Energy");
    let tadbulb = [card("Iono's Tadbulb")];
    let mut slots = board("Iono's Bellibolt ex", &[]);
    slots[0].under_evolutions = &tadbulb;
    slots[1] = slot("Iono's Wattrel", &[]);
    slots[2] = slot("Tynamo", &[]);
    let stream = Action::UseAbility { slot: 0 };
    let pick = Action::ChooseCardDef {
        def_id: lightning.0,
    };
    let mut game = new_game(&slots, &[lightning, lightning, lightning, fire], &[], 6);
    for host in [1, 0, 1] {
        assert!(game.legal_actions().contains(&stream));
        game.act(stream);
        assert_eq!(game.legal_actions(), [pick]);
        game.act(pick);
        assert_eq!(game.legal_actions(), [target(0), target(1)]);
        game.act(target(host));
    }
    let view = game.view();
    assert_eq!(view.own_hand, [fire.0]);
    let attached = |at: usize| view.board[at].as_ref().unwrap().attached_energy.len();
    assert_eq!((attached(0), attached(1), attached(2)), (1, 2, 0));
    let legal = game.legal_actions();
    assert!(!legal.contains(&stream));
    assert!(legal.contains(&Action::AttachEnergy {
        def_id: fire.0,
        slot: 2
    }));

    let four = [lightning; 4];
    slots[0].attached_energy = &four;
    let mut bolt = new_game(&slots, &[], &[], 6);
    bolt.act(ATTACK_0);
    assert_eq!(bolt.damage(OPP), 230);
    bolt.act(Action::EndTurn);
    assert!(!bolt.legal_actions().contains(&ATTACK_0));
    bolt.act(Action::EndTurn);
    bolt.act(Action::EndTurn);
    assert!(bolt.legal_actions().contains(&ATTACK_0));
}
