//! Card behavior tests for the `crustle_water_festival` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, card as named, *};
use crate::traits::{TRAIT_FESTIVAL, TRAIT_MEGA, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::COND_ASLEEP;
use prizeline_core::{Action, COND_CONFUSED, COND_POISONED, Seat};
use prizeline_dsl::CardSupertype;
use prizeline_dsl::{verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("TWM", "112"),
    ("TWM", "149"),
    ("TWM", "14"),
    ("PBL", "13"),
    ("PRE", "21"),
    ("ASC", "46"),
    ("POR", "20"),
    ("TWM", "56"),
    ("CRI", "20"),
    ("CRI", "21"),
    ("CRI", "22"),
    ("ASC", "47"),
    ("POR", "21"),
    ("TWM", "106"),
    ("MEG", "129"),
    ("MEG", "34"),
    ("SCR", "32"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "58", "TWM", "112"),
    alias("PRE", "108", "TWM", "149"),
];

fn board<'a>(ours: Card, energy: &'a [Card], theirs: Card) -> Board<'a> {
    let mut slots = empty_board();
    slots[0] = slot_card(ours, energy);
    slots[OPP] = slot_card(theirs, &[]);
    slots
}

fn new_game(board: &Board<'_>, hand: &[Card], top: &[Card]) -> Game {
    game_with_piles(board, [hand, &[]], &[], top)
}

/// Turn-3 P0 Main with a Snorunt on top of each seat's prizes; P0's deck is padded with
/// Psychic Energy below `top`.
fn game_with_piles(board: &Board<'_>, hands: [&[Card]; 2], discard: &[Card], top: &[Card]) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 19;
    pos.hand = hands.map(<[Card]>::to_vec);
    pos.discard[0] = discard.to_vec();
    pos.deck[0] = top.to_vec();
    for prizes in &mut pos.prizes {
        prizes[0] = named("Snorunt");
    }
    pos.game()
}

#[test]
fn verified_pool_resolves_printings_evolutions_and_renders_every_program() {
    let pool = compile_standard_card_pool().unwrap();
    for entry in entries() {
        let index = printing(entry.canonical_set, entry.canonical_number).0.0 as usize;
        let def = &pool.card_defs[index];
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        let rendered = &pool.card_text[index];
        assert!(!rendered.is_empty());
        let mut programs = def
            .attacks
            .iter()
            .flatten()
            .map(|attack| attack.program)
            .chain(
                def.ability
                    .iter()
                    .chain(&def.stadium_ability)
                    .map(|ability| ability.program),
            );
        assert!(
            programs.all(|pid| verify_program(&pool.programs[pid.unwrap().0 as usize]).is_ok())
        );
        if entry.supertype == CardSupertype::Creature {
            assert!(rendered.contains(&format!("{} HP", entry.hp)));
            assert_eq!(
                rendered.matches("Attack [").count(),
                def.attacks.iter().flatten().count()
            );
        }
    }
    assert_eq!(printing("PRE", "58"), printing("TWM", "112"));
    assert_eq!(printing("PRE", "108"), printing("TWM", "149"));
    assert!(
        !PRINTING_ALIASES
            .iter()
            .any(|alias| (alias.set, alias.number) == ("PRE", "7"))
    );
    let def = |set, number| &pool.card_defs[printing(set, number).0.0 as usize];
    assert_ne!(printing("TWM", "56"), printing("CRI", "20"));
    for (evo, base) in [
        (("ASC", "47"), ("ASC", "46")),
        (("POR", "21"), ("POR", "20")),
        (("TWM", "106"), ("CRI", "21")),
        (("CRI", "21"), ("TWM", "56")),
        (("CRI", "21"), ("CRI", "20")),
        (("CRI", "22"), ("CRI", "21")),
        (("PRE", "21"), ("PBL", "13")),
    ] {
        assert_eq!(
            def(evo.0, evo.1).evolves_from_species,
            Some(def(base.0, base.1).species_id)
        );
    }
    let mega = def("CRI", "22");
    assert!(mega.has_rule_box && !mega.is_tera);
    assert_eq!(
        (mega.hp, mega.trait_mask, mega.prize_value),
        (350, TRAIT_MEGA, 3)
    );
    assert_eq!(mega.ability.unwrap().named_group_bit, None);
    let tera = def("TWM", "112");
    assert!(tera.is_tera && tera.has_rule_box);
    assert_eq!(
        (tera.hp, tera.trait_mask, tera.prize_value),
        (210, TRAIT_TERA, 2)
    );
    assert_eq!(def("PRE", "21").trait_mask, TRAIT_FESTIVAL);
}

#[test]
fn plain_attacks_and_collect_resolve_from_the_printed_slot() {
    let target = named("Mega Greninja ex");
    for (set, number, energy, count, index, expected) in [
        ("TWM", "14", "Grass Energy", 1, 0, 10),
        ("TWM", "14", "Grass Energy", 2, 1, 30),
        ("PBL", "13", "Psychic Energy", 2, 0, 30),
        ("ASC", "46", "Water Energy", 1, 0, 10),
        ("POR", "20", "Water Energy", 1, 0, 20),
        ("TWM", "56", "Water Energy", 1, 1, 10),
        ("CRI", "20", "Water Energy", 1, 1, 10),
        ("CRI", "21", "Water Energy", 2, 1, 50),
    ] {
        let attached = vec![named(energy); count];
        let mut game = new_game(&board(printing(set, number), &attached, target), &[], &[]);
        game.act(Action::Attack { attack_idx: index });
        assert_eq!(game.damage(OPP), expected, "{set}-{number} attack {index}");
    }
    let mut game = new_game(
        &board(printing("CRI", "20"), &[named("Psychic Energy")], target),
        &[],
        &[named("Staryu")],
    );
    assert!(
        !game
            .view()
            .legal_actions
            .contains(&Action::Attack { attack_idx: 1 })
    );
    game.act(ATTACK_0);
    assert_eq!(game.view().own_hand, vec![named("Staryu").0]);
    assert_eq!(game.damage(OPP), 0);
}

#[test]
fn cornerstone_checks_the_attacker_and_demolish_bypasses_defenses_and_typing() {
    let cornerstone = named("Cornerstone Mask Ogerpon ex");
    let fighting = [named("Fighting Energy"); 3];
    for defender in [cornerstone, named("Mega Kangaskhan ex")] {
        let mut game = new_game(&board(cornerstone, &fighting, defender), &[], &[]);
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), 140);
    }
    let mut game = new_game(&board(named("Seaking"), &fighting, cornerstone), &[], &[]);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 0);
    assert_eq!(game.view().own_hand.len(), 2);
    let mut game = new_game(
        &board(named("Grookey"), &[named("Grass Energy")], cornerstone),
        &[],
        &[],
    );
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 20);
}

#[test]
fn festival_clears_conditions_and_seaking_draws_on_both_attacks() {
    let water = [named("Water Energy")];
    let grounds = named("Festival Grounds");
    let mut slots = board(printing("PBL", "13"), &water, named("Mega Greninja ex"));
    slots[OPP].special_conditions = COND_POISONED;
    slots[OPP].attached_energy = &water;
    slots[0].special_conditions = COND_CONFUSED;
    let mut game = new_game(&slots, &[grounds, named("Seaking")], &[]);
    game.act(Action::PlayTrainer { def_id: grounds.0 });
    for host in [0, OPP] {
        assert_eq!(
            game.view().board[host].as_ref().unwrap().special_conditions,
            0
        );
    }
    game.act(Action::Evolve {
        def_id: named("Seaking").0,
        slot: 0,
    });
    game.act(ATTACK_0);
    let view = game.view();
    assert!(view.second_attack_only && view.legal_actions.contains(&Action::EndTurn));
    assert_eq!(view.own_hand.len(), 2);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 120);
    assert_eq!(game.view().own_hand.len(), 4);
    assert_eq!(game.view().active_seat, Seat::P1);
}

#[test]
fn seaking_can_attack_the_promoted_defender_or_pass_after_a_knockout() {
    let water = [named("Water Energy")];
    let grounds = named("Festival Grounds");
    let mut slots = board(named("Seaking"), &water, printing("TWM", "56"));
    slots[OPP + 1] = slot_card(named("Staryu"), &[]);
    for pass in [false, true] {
        let mut game = new_game(&slots, &[grounds], &[]);
        game.act(Action::PlayTrainer { def_id: grounds.0 });
        game.act(ATTACK_0);
        assert_eq!(game.view().own_prizes_len, 5);
        game.act(Action::ChooseSlot {
            slot: (OPP + 1) as u8,
        });
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().root_def,
            Some(named("Staryu").0)
        );
        assert_eq!(
            game.view().legal_actions,
            vec![Action::Attack { attack_idx: 0 }, Action::EndTurn]
        );
        if pass {
            game.act(Action::EndTurn);
        } else {
            game.act(ATTACK_0);
        }
        assert_eq!(game.damage(OPP), if pass { 0 } else { 60 });
        assert_eq!(game.view().active_seat, Seat::P1);
    }
}

#[test]
fn festival_shield_requires_energy_on_the_affected_creature() {
    let psychic = [named("Psychic Energy"); 2];
    let grounds = named("Festival Grounds");
    for energized in [false, true] {
        let mut slots = board(named("Munkidori"), &psychic, named("Mega Greninja ex"));
        slots[OPP].special_conditions = COND_POISONED;
        if energized {
            slots[OPP].attached_energy = &psychic[..1];
        }
        let mut game = new_game(&slots, &[grounds], &[]);
        game.act(Action::PlayTrainer { def_id: grounds.0 });
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions,
            if energized { 0 } else { COND_POISONED }
        );
        game.act(ATTACK_0);
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions & COND_CONFUSED != 0,
            !energized
        );
    }
}

#[test]
fn flock_accepts_either_froakie_and_respects_bench_capacity() {
    let older = printing("TWM", "56");
    let newer = printing("CRI", "20");
    let water = [named("Water Energy")];
    for spaces in [1, 2] {
        let mut slots = board(older, &water, named("Grookey"));
        slots[1..(6 - spaces)].fill(slot_card(named("Snorunt"), &[]));
        let mut game = new_game(&slots, &[], &[older, newer, named("Frogadier")]);
        game.act(ATTACK_0);
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 3);
        assert!(legal.contains(&Action::Done));
        assert!(legal.contains(&Action::ChooseCardDef { def_id: older.0 }));
        game.act(choose_card(newer));
        if spaces == 2 {
            game.act(choose_card(older));
        }
        game.shuffle();
        assert_eq!(
            game.view().board[6 - spaces].as_ref().unwrap().root_def,
            Some(newer.0)
        );
        if spaces == 2 {
            assert_eq!(
                game.view().board[5].as_ref().unwrap().root_def,
                Some(older.0)
            );
        }
    }
}

#[test]
fn summoning_jutsu_takes_zero_to_three_creatures_and_shuffles() {
    let frogadier = named("Frogadier");
    let water = [named("Water Energy")];
    let top = [
        named("Grookey"),
        named("Seaking"),
        named("Mega Greninja ex"),
    ];
    for take in [0, 1, 3] {
        let mut game = new_game(&board(frogadier, &water, top[2]), &[], &top);
        game.act(ATTACK_0);
        assert!(!game.view().legal_actions.contains(&Action::ChooseCardDef {
            def_id: named("Psychic Energy").0
        }));
        for &card in &top[..take] {
            game.act(choose_card(card));
        }
        if take < 3 {
            game.act(Action::Done);
        }
        game.shuffle();
        let view = game.view();
        assert_eq!(view.own_hand.len(), take);
        assert!(
            top[..take]
                .iter()
                .all(|card| view.own_hand.contains(&card.0))
        );
    }
}

#[test]
fn mortal_shuriken_pays_basic_water_once_per_active_copy_and_can_target_bench() {
    let mega = named("Mega Greninja ex");
    let water = named("Water Energy");
    let retreat_payment = [named("Psychic Energy")];
    let mut slots = board(mega, &retreat_payment, named("Staryu"));
    slots[1] = slot_card(mega, &[]);
    slots[OPP + 1] = slot_card(named("Cornerstone Mask Ogerpon ex"), &[]);
    let use_active = Action::UseAbility { slot: 0 };
    let use_bench = Action::UseAbility { slot: 1 };
    let mut game = new_game(
        &slots,
        &[named("Neo Upper Energy"), named("Psychic Energy")],
        &[],
    );
    assert!(!game.view().legal_actions.contains(&use_active));
    game = new_game(&slots, &[water, water, named("Psychic Energy")], &[]);
    assert!(!game.view().legal_actions.contains(&use_bench));
    game.act(use_active);
    assert_eq!(
        game.view().legal_actions,
        vec![Action::ChooseCardDef { def_id: water.0 }]
    );
    game.act(choose_card(water));
    game.act(Action::ChooseSlot {
        slot: (OPP + 1) as u8,
    });
    assert_eq!(game.damage(OPP + 1), 60);
    assert_eq!(game.damage(OPP), 0);
    assert_eq!(game.view().own_discard, vec![water.0]);
    assert!(!game.view().legal_actions.contains(&use_active));
    game.act(Action::Retreat { bench_slot: 1 });
    assert!(game.view().legal_actions.contains(&use_active));
    game.act(use_active);
    game.act(choose_card(water));
    game.act(Action::ChooseSlot { slot: OPP as u8 });
    assert_eq!(game.damage(OPP), 60);
}

#[test]
fn froslass_counts_only_the_opposing_hand_and_sleep_reaches_checkup() {
    let water = named("Water Energy");
    let energy = [water; 3];
    let slots = board(printing("ASC", "47"), &energy, named("Mega Greninja ex"));
    for n in [0, 3] {
        let mut game = game_with_piles(&slots, [&energy[..1], &energy[..n]], &[], &[]);
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), n as u16 * 50);
    }
    for flip in [0, 1] {
        let mut game = new_game(&slots, &[], &[]);
        game.act(ATTACK_1);
        assert_eq!(game.damage(OPP), 150);
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions,
            COND_ASLEEP
        );
        game.state.apply_chance(&game.spec, flip).unwrap();
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().special_conditions,
            if flip == 0 { COND_ASLEEP } else { 0 }
        );
    }
}

#[test]
fn starmie_targets_only_the_bench_and_its_beam_bypasses_weakness_and_reduction() {
    let starmie = printing("POR", "21");
    let energy = [named("Water Energy"); 3];
    let mut slots = board(starmie, &energy, starmie);
    let mut alone = new_game(&slots, &[], &[]);
    alone.act(ATTACK_0);
    assert_eq!(alone.damage(OPP), 120);
    assert_eq!(alone.view().active_seat, Seat::P1);

    slots[OPP + 1] = slot_card(named("Volcanion ex"), &[]);
    slots[OPP + 2] = slot_card(printing("SCR", "32"), &[]);
    for (benched, expected) in [(OPP + 1, 50), (OPP + 2, 0)] {
        let mut game = new_game(&slots, &[], &[]);
        game.act(ATTACK_0);
        assert_eq!(game.view().legal_actions.len(), 2);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::ChooseSlot { slot: OPP as u8 })
        );
        game.act(target(benched));
        assert_eq!(game.damage(OPP), 120);
        assert_eq!(game.damage(benched), expected);
    }
    let lab = printing("TEF", "148");
    for target in [named("Volcanion ex"), named("Genesect ex")] {
        let mut game = new_game(&board(starmie, &energy, target), &[lab], &[]);
        game.act(Action::PlayTrainer { def_id: lab.0 });
        game.act(ATTACK_1);
        assert_eq!(game.damage(OPP), 210);
    }
}

#[test]
fn greninja_commits_to_a_private_search_before_seeing_the_deck() {
    let water = [named("Water Energy")];
    let slots = board(printing("TWM", "106"), &water, named("Mega Greninja ex"));
    let fetch = named("Surfing Beach");
    for search in [false, true] {
        let mut game = new_game(&slots, &[], &[fetch]);
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), 170);
        assert!(game.view().own_deck_known_multiset.is_empty());
        game.act(Action::ChooseCount {
            count: u8::from(search),
        });
        if search {
            assert!(!game.view().legal_actions.contains(&Action::Done));
            game.act(choose_card(fetch));
            game.shuffle();
            assert_eq!(game.view().own_hand, [fetch.0]);
            assert!(
                game.state
                    .player_view(&game.spec, Seat::P1)
                    .opp_revealed_hand
                    .is_empty()
            );
        } else {
            assert!(game.view().own_hand.is_empty());
            assert!(game.view().own_deck_known_multiset.is_empty());
        }
        assert_eq!(game.view().active_seat, Seat::P1);
    }
}

#[test]
fn barrage_pays_two_units_and_hits_distinct_available_targets() {
    let greninja = printing("TWM", "106");
    let double = named("Neo Upper Energy");
    let energy = [named("Water Energy"), double];
    for bench in [None, Some(named("Mega Kangaskhan ex")), Some(greninja)] {
        let mut slots = board(greninja, &energy, named("Mega Kangaskhan ex"));
        if let Some(card) = bench {
            slots[OPP + 1] = slot_card(card, &[]);
        }
        let mut game = new_game(&slots, &[], &[]);
        game.act(ATTACK_1);
        game.act(target(OPP));
        if let Some(card) = bench {
            assert_eq!(
                game.view().legal_actions,
                [Action::ChooseSlot {
                    slot: (OPP + 1) as u8
                }]
            );
            game.act(target(OPP + 1));
            assert_eq!(game.damage(OPP + 1), if card == greninja { 0 } else { 120 });
        }
        assert_eq!(game.damage(OPP), 240);
        assert!(game.view().own_discard.is_empty());
        game.act(choose_card(double));
        game.act(Action::Done);
        assert_eq!(game.view().own_discard, [double.0]);
        assert_eq!(game.view().active_seat, Seat::P1);
    }
}

#[test]
fn surfing_beach_requires_two_water_creatures_and_allows_each_player_one_switch() {
    let beach = printing("MEG", "129");
    let water = named("Staryu");
    let other = named("Grookey");
    let activate = Action::USE_STADIUM_ABILITY;
    for (active, reserve) in [(other, water), (water, other), (water, water)] {
        let mut slots = board(active, &[], named("Snorunt"));
        slots[1] = slot_card(reserve, &[]);
        slots[2] = slot_card(other, &[]);
        slots[OPP + 1] = slot_card(water, &[]);
        let mut game = new_game(&slots, &[beach], &[]);
        game.act(Action::PlayTrainer { def_id: beach.0 });
        let usable = active == water && reserve == water;
        assert_eq!(game.view().legal_actions.contains(&activate), usable);
        if usable {
            game.act(activate);
            assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 1 }]);
            game.act(target(1));
            assert!(!game.view().legal_actions.contains(&activate));
            game.act(Action::EndTurn);
            game.act(activate);
            game.act(target(OPP + 1));
            assert_eq!(
                game.view().board[OPP].as_ref().unwrap().root_def,
                Some(water.0)
            );
            assert!(
                !game
                    .state
                    .legal_actions(&game.spec)
                    .as_slice()
                    .contains(&activate)
            );
        }
    }
}

#[test]
fn kyogre_recovers_every_basic_water_and_discards_two_host_energy() {
    let water = named("Water Energy");
    let special = named("Neo Upper Energy");
    let psychic = named("Psychic Energy");
    let energy = [water, water, psychic];
    let slots = board(printing("MEG", "34"), &energy, named("Mega Greninja ex"));
    for n in [0, 3] {
        let mut discard = vec![special, psychic];
        discard.extend(vec![water; n]);
        let mut game = game_with_piles(&slots, [&[]; 2], &discard, &[]);
        let deck_len = game.view().own_deck_len;
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), n as u16 * 20);
        for _ in 0..n {
            assert_eq!(
                game.view().legal_actions,
                [Action::ChooseCardDef { def_id: water.0 }]
            );
            game.act(choose_card(water));
        }
        if n > 0 {
            game.shuffle();
        }
        assert_eq!(game.view().active_seat, Seat::P1);
        assert_eq!(game.view().own_deck_len, deck_len + n as u8);
        let mut remaining = [special.0, psychic.0];
        remaining.sort();
        assert_eq!(game.view().own_discard, remaining);
    }
    let mut game = new_game(&slots, &[], &[]);
    game.act(ATTACK_1);
    game.act(choose_card(psychic));
    assert!(!game.view().legal_actions.contains(&Action::Done));
    game.act(choose_card(water));
    assert_eq!(game.damage(OPP), 130);
    assert_eq!(
        game.view().board[0].as_ref().unwrap().attached_energy,
        [water.0]
    );
}

#[test]
fn lapras_counts_units_and_distributes_any_energy_from_only_the_first_twenty() {
    let lapras = printing("SCR", "32");
    let water = named("Water Energy");
    let metal = named("Metal Energy");
    let psychic = named("Psychic Energy");
    let special = named("Mist Energy");
    let grass = named("Grass Energy");
    let energy = [water, psychic, metal];
    let mut slots = board(lapras, &energy, named("Mega Greninja ex"));
    slots[1] = slot_card(named("Meganium"), &[]);
    let doubled = [water, grass];
    slots[0].attached_energy = &doubled;
    let mut game = new_game(&slots, &[], &[]);
    assert!(
        !game
            .view()
            .legal_actions
            .contains(&Action::Attack { attack_idx: 1 })
    );
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 120);

    slots[0].attached_energy = &energy;
    let mon = named("Snorunt");
    let mut top = [mon; 21];
    top[0] = special;
    top[19] = metal;
    top[20] = grass;
    for distribute in [false, true] {
        let mut game = new_game(&slots, &[], &top);
        let len = game.view().own_deck_len;
        game.act(ATTACK_1);
        assert_eq!(game.view().own_revealed.len(), 20);
        for ineligible in [mon, grass] {
            assert!(!game.view().legal_actions.contains(&Action::ChooseCardDef {
                def_id: ineligible.0
            }));
        }
        if distribute {
            game.act(choose_card(special));
            game.act(target(1));
            game.act(choose_card(metal));
            game.act(target(0));
            assert_eq!(
                game.view().board[1].as_ref().unwrap().attached_energy,
                [special.0]
            );
            assert_eq!(
                game.view().board[0].as_ref().unwrap().attached_energy.len(),
                4
            );
        }
        game.act(Action::Done);
        game.shuffle();
        assert_eq!(
            game.view().own_deck_len,
            len - if distribute { 2 } else { 0 }
        );
        assert!(game.view().own_discard.is_empty());
    }
}

#[test]
fn ninja_spinner_adds_damage_only_for_one_returned_water_providing_energy() {
    let mega = named("Mega Greninja ex");
    let water = named("Water Energy");
    let wildcard = named("Neo Upper Energy");
    let psychic = named("Psychic Energy");
    let attached = [water, wildcard, psychic];
    let slots = board(mega, &attached, mega);
    for returned in [None, Some(water), Some(wildcard)] {
        let mut game = new_game(&slots, &[], &[]);
        game.act(ATTACK_0);
        assert!(
            !game
                .view()
                .legal_actions
                .contains(&Action::ChooseCardDef { def_id: psychic.0 })
        );
        if let Some(card) = returned {
            game.act(choose_card(card));
            assert_eq!(game.view().own_hand, vec![card.0]);
            assert_eq!(
                game.view().board[0].as_ref().unwrap().attached_energy.len(),
                2
            );
            assert_eq!(game.damage(OPP), 200);
        } else {
            game.act(Action::Done);
            assert!(game.view().own_hand.is_empty());
            assert_eq!(game.damage(OPP), 120);
        }
    }
}
