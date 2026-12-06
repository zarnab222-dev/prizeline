//! Card behavior tests for the `azumarill_slaking_slowking` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::author::cost_c;
use crate::test_harness::*;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck, resolve_printing,
};
use prizeline_core::{
    Action, COND_CONFUSED, Phase, Seat, Supertype, TrainerKind as CoreTrainerKind,
};
use prizeline_core::{Element, EnergyCost};
use prizeline_dsl::{verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[("ASC", "83"), ("SCR", "57"), ("SFA", "54")];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[alias("ASC", "232", "ASC", "83")];

fn board<'a>(name: &str, energy: &'a [Card]) -> Board<'a> {
    let mut slots = empty_board();
    slots[0] = slot(name, energy);
    slots[OPP] = slot("Mega Kangaskhan ex", &[]);
    slots
}

fn new_game(
    slots: &Board<'_>,
    hand: &[Card],
    discard: &[Card],
    stadium: Option<(&str, Seat)>,
) -> Game {
    let mut pos = Position::on(*slots);
    pos.hand[0] = hand.to_vec();
    pos.discard[0] = discard.to_vec();
    pos.stadium = stadium.map(|(name, owner)| (card(name), owner));
    pos.game()
}

#[test]
fn printings_compile_verify_and_render_with_their_printed_stats() {
    use Element::{Colorless, Darkness, Fighting, Metal, Psychic};
    let pool = compile_standard_card_pool().unwrap();
    let creatures = [
        (
            "Marill",
            70,
            Metal,
            None,
            1,
            [cost_c(1), EnergyCost::single(Psychic, 1, 1)],
            [0, 20],
        ),
        (
            "Slowpoke",
            80,
            Darkness,
            Some(Fighting),
            2,
            [cost_c(1), EnergyCost::single(Psychic, 1, 1)],
            [0, 30],
        ),
    ];
    assert_eq!(entries().len(), creatures.len() + 1);
    for entry in entries() {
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
        assert_eq!((def.prize_value, def.has_rule_box), (1, false));
        assert!(!def.is_ace_spec && !def.is_tera && def.trait_mask == 0);
        for pid in def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .chain(def.stadium_ability.and_then(|a| a.program))
        {
            verify_program(&pool.programs[pid.0 as usize]).unwrap();
        }
    }
    for (entry, (name, hp, weakness, resistance, retreat, costs, damage)) in
        entries().iter().zip(creatures)
    {
        assert_eq!(entry.canonical_name, name);
        let def = &pool.card_defs[card(name).0.0 as usize];
        assert_eq!(def.supertype, Supertype::Creature);
        assert_eq!(def.stage, Some(prizeline_core::Stage::Basic));
        assert_eq!(def.evolves_from_species, None);
        assert_eq!(
            (
                def.hp,
                def.element,
                def.weakness,
                def.resistance,
                def.retreat_cost
            ),
            (hp, Psychic, Some(weakness), resistance, retreat)
        );
        assert!(def.ability.is_none() && def.trigger.is_none());
        for (atk, (cost, dmg)) in def.attacks.iter().zip(costs.into_iter().zip(damage)) {
            let atk = atk.unwrap();
            assert_eq!((atk.cost, atk.base_damage), (cost, dmg));
            assert!(atk.program.is_some());
        }
        let text = &pool.card_text[card(name).0.0 as usize];
        assert!(text.contains(&format!("{hp} HP.")) && text.contains("Attack ["));
    }
    let academy = &pool.card_defs[id("Academy at Night").0 as usize];
    assert_eq!(academy.supertype, Supertype::Trainer);
    assert_eq!(academy.trainer_kind, Some(CoreTrainerKind::Stadium));
    assert_eq!(academy.element, Colorless);
    assert!(academy.trainer_program.is_none() && academy.attacks == [None, None]);
    let gym = academy.stadium_ability.unwrap();
    assert_eq!(gym.named_group_bit, None);
    assert!(gym.program.is_some() && !gym.requires_opp_ko_last_turn);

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
fn printings_and_alias_enter_a_legal_deck_under_one_name_limit() {
    let deck = parse_and_validate_standard_deck(
        "2 Marill ASC 83\n2 Marill ASC 232\n4 Slowpoke SCR 57\n\
         2 Academy at Night SFA 54\n50 Psychic Energy MEE 5",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let over = parse_and_validate_standard_deck(
        "3 Marill ASC 83\n2 Marill ASC 232\n55 Psychic Energy MEE 5",
    );
    assert!(over.is_err());
}

#[test]
fn marill_hide_shields_damage_and_effects_only_on_heads_for_one_opposing_turn() {
    let energy = [card("Psychic Energy"); 2];
    let mut slots = board("Marill", &energy[..1]);
    slots[OPP] = slot("Munkidori", &energy);
    for heads in [false, true] {
        let mut game = new_game(&slots, &[], &[], None);
        game.act(ATTACK_0);
        game.chance(u16::from(heads));
        assert_eq!(game.damage(OPP), 0);
        assert_eq!(game.state.active_seat(), Seat::P1);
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
fn marill_flop_needs_psychic_and_hits_for_twenty() {
    let mixed = [card("Psychic Energy"), card("Fire Energy")];
    let fires = [card("Fire Energy"); 2];
    let off_type = new_game(&board("Marill", &fires), &[], &[], None);
    let legal = off_type.view().legal_actions;
    assert!(legal.contains(&ATTACK_0) && !legal.contains(&ATTACK_1));
    let mut game = new_game(&board("Marill", &mixed), &[], &[], None);
    game.act(ATTACK_1);
    assert_eq!(game.damage(OPP), 20);
    assert_eq!(game.state.active_seat(), Seat::P1);
}

#[test]
fn slowpoke_dangle_tail_returns_exactly_one_discarded_pokemon() {
    let energy = [card("Psychic Energy")];
    let slots = board("Slowpoke", &energy);
    let discard = [card("Fire Energy"), card("Marill"), card("Slowpoke")];
    let mut game = new_game(&slots, &[], &discard, None);
    game.act(ATTACK_0);
    let mut legal = game.view().legal_actions;
    legal.sort_by_key(|a| format!("{a:?}"));
    let mut expected = vec![
        Action::ChooseCardDef {
            def_id: id("Marill"),
        },
        Action::ChooseCardDef {
            def_id: id("Slowpoke"),
        },
    ];
    expected.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(legal, expected);
    game.act(Action::ChooseCardDef {
        def_id: id("Marill"),
    });
    assert_eq!(game.damage(OPP), 0);
    assert_eq!(game.state.active_seat(), Seat::P1);
    let view = game.view();
    assert_eq!(view.own_hand, [id("Marill")]);
    let mut left = view.own_discard.clone();
    left.sort();
    let mut want = vec![id("Fire Energy"), id("Slowpoke")];
    want.sort();
    assert_eq!(left, want);

    let mut empty = new_game(&slots, &[], &discard[..1], None);
    empty.act(ATTACK_0);
    assert_eq!(empty.state.active_seat(), Seat::P1);
    assert!(empty.view().own_hand.is_empty());
    assert_eq!(empty.view().own_discard, [id("Fire Energy")]);
}

#[test]
fn slowpoke_tackle_hits_for_thirty() {
    let energy = [card("Psychic Energy"), card("Fire Energy")];
    let mut game = new_game(&board("Slowpoke", &energy), &[], &[], None);
    game.act(ATTACK_1);
    assert_eq!(game.damage(OPP), 30);
}

#[test]
fn academy_at_night_tops_one_hand_card_once_per_turn_for_each_player() {
    let energy = [card("Psychic Energy")];
    let slots = board("Slowpoke", &energy);
    let use_it = Action::USE_STADIUM_ABILITY;

    let no_hand = new_game(&slots, &[], &[], Some(("Academy at Night", Seat::P1)));
    assert!(!no_hand.view().legal_actions.contains(&use_it));

    let hand = [card("Marill"), card("Fire Energy")];
    let mut game = new_game(&slots, &hand, &[], Some(("Academy at Night", Seat::P1)));
    let deck_before = game.view().own_deck_len;
    assert!(game.view().legal_actions.contains(&use_it));
    game.act(use_it);
    let mut legal = game.view().legal_actions;
    legal.sort_by_key(|a| format!("{a:?}"));
    let mut expected = vec![
        Action::ChooseCardDef {
            def_id: id("Marill"),
        },
        Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        },
    ];
    expected.sort_by_key(|a| format!("{a:?}"));
    assert_eq!(legal, expected);
    game.act(Action::ChooseCardDef {
        def_id: id("Marill"),
    });
    let view = game.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_hand, [id("Fire Energy")]);
    assert_eq!(view.own_deck_len, deck_before + 1);
    assert_eq!(view.own_deck_known_top, [id("Marill")]);
    assert!(!view.legal_actions.contains(&use_it));
    // The opponent cannot see which card went on top.
    assert!(game.opp_view().opp_deck_known_top.is_empty());

    // The opponent may use it once during their own turn as well.
    game.act(Action::EndTurn);
    assert_eq!(game.state.active_seat(), Seat::P1);
    let opp = game.opp_view();
    assert_eq!(opp.own_hand.len(), 1);
    assert!(opp.legal_actions.contains(&use_it));
    game.act(use_it);
    let opp_card = game.opp_view().own_hand[0];
    game.act(Action::ChooseCardDef { def_id: opp_card });
    let opp = game.opp_view();
    assert!(opp.own_hand.is_empty());
    assert_eq!(opp.own_deck_known_top, [opp_card]);
    assert!(!opp.legal_actions.contains(&use_it));

    // Back on our turn the topped card is the one drawn.
    game.act(Action::EndTurn);
    assert_eq!(game.state.active_seat(), Seat::P0);
    let mut hand_now = game.view().own_hand;
    hand_now.sort();
    let mut want = vec![id("Fire Energy"), id("Marill")];
    want.sort();
    assert_eq!(hand_now, want);
    assert!(game.view().legal_actions.contains(&use_it));
}
