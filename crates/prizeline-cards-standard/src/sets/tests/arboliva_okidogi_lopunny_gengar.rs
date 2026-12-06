//! Card behavior tests for the `arboliva_okidogi_lopunny_gengar` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::StandardCardEntry;
use crate::author::cost_c;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, card as named, *};
use prizeline_core::{Action, Seat, SettledBoardSlot, Stage};
use prizeline_core::{Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("DRI", "21"),
    ("POR", "42"),
    ("POR", "43"),
    ("POR", "85"),
    ("PFL", "83"),
    ("POR", "48"),
    ("POR", "49"),
    ("PFL", "55"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

fn slot<'a>(root: Card, under: &'a [Card], energy: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        root: Some(root),
        under_evolutions: under,
        attached_energy: energy,
        turn_entered: 1,
        ..Default::default()
    }
}

/// Turn-3 P0 Main against a bare Latias ex; decks are padded with Psychic Energy.
fn new_game(own: &[SettledBoardSlot<'_>], hand: &[Card], discard: &[Card]) -> Game {
    let mut board = empty_board();
    board[..own.len()].copy_from_slice(own);
    board[OPP] = slot(named("Latias ex"), &[], &[]);
    let mut pos = Position::on(board);
    pos.run_seed = 4;
    pos.hand[0] = hand.to_vec();
    pos.discard[0] = discard.to_vec();
    pos.game()
}

#[test]
fn compiled_printings_match_printed_stats_costs_species_and_sources() {
    use Element::{Colorless, Darkness, Fighting, Fire, Grass};
    use Stage::{Basic, Stage1};
    let pool = compile_standard_card_pool().unwrap();
    let f = |n, extra| EnergyCost::single(Fighting, n, extra);
    let d = EnergyCost::single(Darkness, 1, 0);
    let rows: &[(_, _, _, _, _, _, _, _, &[_])] = &[
        (
            "DRI",
            "21",
            Basic,
            Grass,
            60,
            Fire,
            1,
            None,
            &[(cost_c(1), 10)],
        ),
        (
            "POR",
            "42",
            Basic,
            Fighting,
            80,
            Grass,
            2,
            None,
            &[(f(1, 0), 0), (f(2, 0), 30)],
        ),
        (
            "POR",
            "43",
            Stage1,
            Fighting,
            130,
            Grass,
            2,
            Some("Binacle"),
            &[(f(2, 1), 80)],
        ),
        (
            "PFL",
            "83",
            Basic,
            Colorless,
            70,
            Fighting,
            1,
            None,
            &[(cost_c(1), 0), (cost_c(2), 20)],
        ),
        (
            "POR",
            "48",
            Basic,
            Darkness,
            70,
            Fighting,
            1,
            None,
            &[(d, 30)],
        ),
        (
            "POR",
            "49",
            Stage1,
            Darkness,
            100,
            Fighting,
            1,
            Some("Gastly"),
            &[(d, 0)],
        ),
        (
            "PFL",
            "55",
            Stage1,
            Darkness,
            100,
            Fighting,
            1,
            Some("Gastly"),
            &[(d, 40)],
        ),
    ];
    for &(set, num, stage, element, hp, weak, retreat, base, attacks) in rows {
        let def = &pool.card_defs[printing(set, num).0.0 as usize];
        assert_eq!((def.stage, def.element, def.hp), (Some(stage), element, hp));
        assert_eq!(
            (def.weakness, def.resistance, def.retreat_cost),
            (Some(weak), None, retreat)
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|name| pool.card_defs[named(name).0.0 as usize].species_id)
        );
        assert_eq!(def.prize_value, 1);
        assert!(!def.has_rule_box && !def.is_tera && !def.is_ace_spec);
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect::<Vec<_>>(),
            attacks
        );
    }
    assert_eq!(
        pool.card_defs[printing("POR", "85").0.0 as usize].trainer_kind,
        Some(prizeline_core::TrainerKind::Supporter)
    );
    let haunt = &pool.card_defs[printing("POR", "49").0.0 as usize];
    let shot = &pool.card_defs[printing("PFL", "55").0.0 as usize];
    assert_ne!(haunt.id, shot.id);
    assert_eq!(haunt.species_id, shot.species_id);
    for entry in entries() {
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
    }
}

#[test]
fn attacks_apply_weakness_and_resistance_only_to_damage() {
    let dark = [named("Darkness Energy")];
    let fighting = [named("Fighting Energy"); 3];
    let binacle = [printing("POR", "42")];
    let gastly = [printing("POR", "48")];
    // The defender is weak to Darkness and resists Fighting by 30.
    for (source, attack_idx, expected) in [
        (slot(printing("DRI", "21"), &[], &dark), 0, 10),
        (slot(binacle[0], &[], &fighting), 1, 0),
        (slot(printing("POR", "43"), &binacle, &fighting), 0, 50),
        (slot(printing("PFL", "83"), &[], &fighting), 1, 20),
        (slot(printing("POR", "49"), &gastly, &dark), 0, 30),
        (slot(printing("PFL", "55"), &gastly, &dark), 0, 80),
    ] {
        let mut g = new_game(&[source], &[], &[]);
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected);
    }
    for (coin, expected) in [(0, 0), (1, 60)] {
        let mut g = new_game(&[slot(gastly[0], &[], &dark)], &[], &[]);
        g.act(ATTACK_0);
        g.state.apply_chance(&g.spec, coin).unwrap();
        g.state.verify_invariants().unwrap();
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn binacle_draws_two_and_buneary_switches_only_when_it_has_a_bench() {
    let energy = [named("Fighting Energy")];
    let binacle = slot(printing("POR", "42"), &[], &energy);
    let buneary = slot(printing("PFL", "83"), &[], &energy);
    let mut draw = new_game(&[binacle], &[], &[]);
    let before = draw.view().own_deck_len;
    draw.act(ATTACK_0);
    assert_eq!(draw.view().own_deck_len, before - 2);
    assert_eq!(draw.view().own_hand, [named("Psychic Energy").0; 2]);
    let mut switch = new_game(&[buneary, binacle], &[], &[]);
    switch.act(ATTACK_0);
    switch.act(Action::ChooseSlot { slot: 1 });
    assert_eq!(
        switch.view().board[0].as_ref().unwrap().root_def,
        Some(printing("POR", "42").0)
    );
    let mut alone = new_game(&[buneary], &[], &[]);
    alone.act(ATTACK_0);
    assert_eq!(
        alone.view().board[0].as_ref().unwrap().root_def,
        Some(printing("PFL", "83").0)
    );
    assert_eq!(alone.view().active_seat, Seat::P1);
}

#[test]
fn stone_arms_is_per_copy_and_filters_both_hand_and_board() {
    let binacle = [printing("POR", "42")];
    let barbaracle = slot(printing("POR", "43"), &binacle, &[]);
    let board = [
        barbaracle,
        slot(printing("POR", "48"), &[], &[]),
        barbaracle,
    ];
    let use_at = |slot| Action::UseAbility { slot };
    let fight = named("Fighting Energy");
    let other = named("Darkness Energy");
    let missing = new_game(&board, &[other], &[]);
    assert!(!missing.legal(use_at(0)));
    let mut g = new_game(&board, &[fight, fight, other], &[]);
    for source in [0, 2] {
        g.act(use_at(source));
        assert!(!g.legal(Action::ChooseCardDef { def_id: other.0 }));
        g.act(Action::ChooseCardDef { def_id: fight.0 });
        assert!(g.legal(Action::ChooseSlot { slot: 0 }));
        assert!(!g.legal(Action::ChooseSlot { slot: 1 }));
        g.act(Action::ChooseSlot { slot: 2 });
        assert!(!g.legal(use_at(source)));
    }
    assert_eq!(g.view().own_hand, [other.0]);
    assert_eq!(
        g.view().board[2].as_ref().unwrap().attached_energy,
        [fight.0; 2]
    );
}

#[test]
fn tarragon_requires_a_match_and_recovers_one_to_four_in_any_mix() {
    let board = [slot(printing("POR", "42"), &[], &[])];
    let supporter = printing("POR", "85");
    let wrong = named("Darkness Energy");
    let fight = named("Fighting Energy");
    let play = Action::PlayTrainer {
        def_id: supporter.0,
    };
    assert!(!new_game(&board, &[supporter], &[wrong]).legal(play));
    let choices = [
        printing("POR", "43"),
        fight,
        printing("POR", "42"),
        fight,
        fight,
    ];
    for count in 1..=4 {
        let mut discard = choices.to_vec();
        discard.push(wrong);
        let mut g = new_game(&board, &[supporter], &discard);
        g.act(play);
        assert!(!g.legal(Action::Done));
        assert!(!g.legal(Action::ChooseCardDef { def_id: wrong.0 }));
        for card in &choices[..count] {
            g.act(Action::ChooseCardDef { def_id: card.0 });
        }
        if count < 4 {
            g.act(Action::Done);
        }
        let mut expected: Vec<_> = choices[..count].iter().map(|c| c.0).collect();
        expected.sort_unstable();
        assert_eq!(g.view().own_hand, expected);
        assert_eq!(g.view().own_discard.len(), discard.len() + 1 - count);
        assert!(g.view().own_discard.contains(&supporter.0));
    }
}
