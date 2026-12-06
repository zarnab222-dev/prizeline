//! Card behavior tests for the `misc_basics_and_evos` card family (printings span several sets).

use crate::author::cost_c;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, card as named, slot_card as slot, *};
use crate::traits::TRAIT_TERA;
use crate::{CardVerificationStatus, StandardCardEntry};
use prizeline_core::{Action, ChanceSpec, Seat, Stage, StepOutcome};
use prizeline_core::{COND_BURNED, COND_PARALYZED, COND_POISONED, Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("POR", "18"),
    ("JTG", "31"),
    ("SFA", "36"),
    ("TEF", "3"),
    ("MEG", "14"),
    ("PRE", "86"),
    ("MEP", "38"),
    ("PRE", "54"),
    ("ASC", "48"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

fn board(active: Card, energy: &[Card]) -> Board<'_> {
    let mut slots = empty_board();
    slots[0] = slot(active, energy);
    slots[OPP] = slot(named("Mega Audino ex"), &[]);
    slots
}

/// Turn-3 P0 Main with `deck` on top and the rest of each list in the discard. Filling
/// the opponent's extra Bench slots also puts our Area Zero Underdepths in play.
fn new_game(board: &Board<'_>, hand: &[Card], deck: &[Card]) -> Game {
    let wide_bench = board[OPP + 6..].iter().any(|slot| slot.root.is_some());
    let mut pos = Position::on(*board);
    pos.pad = Pad::Discard;
    pos.hand[0] = hand.to_vec();
    pos.deck = [deck.to_vec(), vec![pos.filler; 6]];
    pos.stadium = wide_bench.then(|| (named("Area Zero Underdepths"), Seat::P0));
    pos.bench_limit = [5, if wide_bench { 8 } else { 5 }];
    pos.game()
}

fn pick(game: &mut Game, card: Card) -> StepOutcome {
    game.act(Action::ChooseCardDef { def_id: card.0 })
}

#[test]
fn printed_profiles_costs_and_sources_survive_pool_compilation() {
    use Element::*;
    let single = EnergyCost::single;
    let profiles = [
        (
            "PRE",
            "86",
            "Regigigas",
            Colorless,
            160,
            Fighting,
            4,
            1,
            vec![cost_c(4)],
        ),
        (
            "POR",
            "18",
            "Seel",
            Water,
            80,
            Lightning,
            2,
            1,
            vec![single(Water, 1, 0), single(Water, 2, 0)],
        ),
        (
            "JTG",
            "31",
            "Volcanion ex",
            Fire,
            220,
            Water,
            3,
            2,
            vec![single(Fire, 2, 1)],
        ),
        (
            "SFA",
            "36",
            "Okidogi ex",
            Darkness,
            250,
            Fighting,
            3,
            2,
            vec![cost_c(1), single(Darkness, 2, 1)],
        ),
        (
            "TEF",
            "3",
            "Seedot",
            Grass,
            60,
            Fire,
            1,
            1,
            vec![single(Grass, 1, 0), cost_c(2)],
        ),
        (
            "MEG",
            "14",
            "Nuzleaf",
            Grass,
            100,
            Fire,
            2,
            1,
            vec![single(Grass, 1, 0), single(Grass, 1, 1)],
        ),
        (
            "MEP",
            "38",
            "Charmander",
            Fire,
            80,
            Water,
            2,
            1,
            vec![single(Fire, 1, 0)],
        ),
        (
            "PRE",
            "54",
            "Bloodmoon Ursaluna",
            Fighting,
            150,
            Grass,
            4,
            1,
            vec![single(Fighting, 2, 1)],
        ),
        (
            "ASC",
            "48",
            "Regice ex",
            Water,
            230,
            Metal,
            3,
            2,
            vec![cost_c(1), single(Water, 1, 3)],
        ),
    ];
    let pool = compile_standard_card_pool().unwrap();
    assert_eq!(profiles.len(), entries().len());
    for (set, num, name, element, hp, weakness, retreat, prizes, costs) in profiles {
        let idx = usize::from(printing(set, num).0.0);
        let entry = &crate::all_standard_cards()[idx];
        let def = &pool.card_defs[idx];
        assert_eq!(entry.canonical_name, name);
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!("https://limitlesstcg.com/cards/{set}/{num}")
        );
        prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
        assert_eq!(
            (
                def.element,
                def.hp,
                def.weakness,
                def.resistance,
                def.retreat_cost
            ),
            (element, hp, Some(weakness), None, retreat)
        );
        assert_eq!(
            (def.prize_value, def.has_rule_box, def.is_tera),
            (prizes, prizes == 2, false)
        );
        assert_eq!(def.ability.is_some(), name == "Volcanion ex");
        assert_eq!(
            def.stage,
            Some(if name == "Nuzleaf" {
                Stage::Stage1
            } else {
                Stage::Basic
            })
        );
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| a.cost)
                .collect::<Vec<_>>(),
            costs
        );
    }
    assert_ne!(printing("ASC", "20").0, printing("MEP", "38").0);
    assert_eq!(
        pool.card_defs[usize::from(printing("ASC", "20").0.0)].species_id,
        pool.card_defs[usize::from(printing("MEP", "38").0.0)].species_id
    );
}

#[test]
fn jewel_breaker_only_counts_the_active_even_with_eight_tera_benched() {
    for entry in crate::all_standard_cards() {
        assert_eq!(
            entry.trait_mask & TRAIT_TERA != 0,
            entry.is_tera,
            "{}",
            entry.canonical_name
        );
    }
    let tera = named("Dragapult ex");
    let evolutions = [named("Dreepy"), named("Drakloak")];
    let bench_species = [
        named("Teal Mask Ogerpon ex"),
        named("Cornerstone Mask Ogerpon ex"),
    ];
    let cape = [named("Hero's Cape")];
    let energy = [named("Psychic Energy"); 4];
    for bench_count in 0..OPP {
        for (defender, damage) in [(tera, 330), (named("Mega Audino ex"), 100)] {
            let mut slots = board(printing("PRE", "86"), &energy);
            slots[OPP] = slot(defender, &[]);
            if defender == tera {
                slots[OPP].under_evolutions = &evolutions;
            }
            slots[OPP].attached_tools = &cape;
            for (n, benched) in slots[OPP + 1..].iter_mut().take(bench_count).enumerate() {
                *benched = slot(bench_species[n % 2], &[]);
            }
            let mut g = new_game(&slots, &[], &[]);
            g.act(ATTACK_0);
            assert_eq!(g.slot(OPP).damage, damage, "{bench_count} benched");
            assert!(g.state.active_effects_view().is_empty());
        }
    }
}

#[test]
fn seel_and_nuzleaf_deal_printed_damage_and_nuzleaf_evolves_from_seedot() {
    let water = named("Water Energy");
    let grass = named("Grass Energy");
    for (action, damage) in [(ATTACK_0, 10), (ATTACK_1, 30)] {
        let mut g = new_game(&board(printing("POR", "18"), &[water; 2]), &[], &[]);
        g.act(action);
        assert_eq!(g.slot(OPP).damage, damage);
    }
    let seedot = printing("TEF", "3");
    let nuzleaf = printing("MEG", "14");
    for (action, damage) in [(ATTACK_0, 30), (ATTACK_1, 50)] {
        let mut g = new_game(&board(seedot, &[grass, water]), &[nuzleaf], &[]);
        g.act(Action::Evolve {
            def_id: nuzleaf.0,
            slot: 0,
        });
        assert_eq!(g.slot(0).under_evolutions, [seedot.0]);
        g.act(action);
        assert_eq!(g.slot(OPP).damage, damage);
    }
    let mut g = new_game(&board(seedot, &[water; 2]), &[], &[]);
    assert!(!g.legal(ATTACK_0));
    g.act(ATTACK_1);
    assert_eq!(g.slot(OPP).damage, 20);
}

#[test]
fn rigidify_reduces_ember_after_weakness_then_ember_discards_the_chosen_energy() {
    let grass = named("Grass Energy");
    let fire = named("Fire Energy");
    let water = named("Water Energy");
    let energy = [fire, water];
    let seed_energy = [grass];
    let mut slots = board(printing("TEF", "3"), &seed_energy);
    slots[OPP] = slot(printing("MEP", "38"), &energy);
    let mut g = new_game(&slots, &[], &[grass; 2]);
    g.act(ATTACK_0);
    g.act(ATTACK_0);
    assert_eq!(g.slot(0).damage, 30); // 30 x 2 - 30
    assert_eq!(g.slot(OPP).attached_energy.len(), 2);
    assert!(!g.legal(Action::Done));
    pick(&mut g, water);
    assert_eq!(g.slot(OPP).attached_energy, [fire.0]);
    assert!(
        g.state
            .player_view(&g.spec, Seat::P1)
            .own_discard
            .contains(&water.0)
    );
    assert!(g.state.active_effects_view().is_empty());
}

#[test]
fn scalding_steam_is_per_active_copy_and_cyclone_moves_energy_after_damage() {
    let volc = printing("JTG", "31");
    let fire = named("Fire Energy");
    let other = named("Enriching Energy");
    let energy = [fire, fire, other];
    let mut slots = board(volc, &energy);
    slots[1] = slot(volc, &[]);
    let mut g = new_game(&slots, &[], &[]);
    assert!(!g.legal(Action::UseAbility { slot: 1 }));
    g.act(Action::UseAbility { slot: 0 });
    assert_eq!(g.slot(OPP).special_conditions, COND_BURNED);
    assert!(!g.legal(Action::UseAbility { slot: 0 }));
    g.act(ATTACK_0);
    assert_eq!(g.slot(OPP).damage, 160);
    assert!(!g.legal(Action::Done));
    pick(&mut g, other);
    g.act(Action::ChooseSlot { slot: 1 });
    assert_eq!(g.slot(0).attached_energy, [fire.0; 2]);
    assert_eq!(g.slot(1).attached_energy, [other.0]);

    let mut g = new_game(&board(volc, &energy), &[], &[]);
    g.act(ATTACK_0);
    assert_eq!(g.slot(OPP).damage, 160);
    assert_eq!(g.slot(0).attached_energy.len(), 3);
}

#[test]
fn poisonous_musculature_shuffles_searched_deck_and_poisons_only_after_attachment() {
    let dark = named("Darkness Energy");
    let fire = named("Fire Energy");
    let okidogi = printing("SFA", "36");
    let energy = [fire];
    let slots = board(okidogi, &energy);
    for count in 0..=2 {
        let mut g = new_game(&slots, &[], &[dark, dark, fire]);
        let mut step = g.act(ATTACK_0);
        assert!(!g.legal(Action::ChooseCardDef { def_id: fire.0 }));
        for _ in 0..count {
            step = pick(&mut g, dark);
        }
        if count < 2 {
            step = g.act(Action::Done);
        }
        assert_eq!(
            step,
            StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle {
                    seat: Seat::P0,
                    pile_len: 3 - count
                },
                outcomes: 1
            }
        );
        assert_eq!(g.slot(0).special_conditions, 0);
        g.state.apply_chance(&g.spec, 0).unwrap();
        g.state.verify_invariants().unwrap();
        assert_eq!(
            g.slot(0)
                .attached_energy
                .iter()
                .filter(|&&id| id == dark.0)
                .count(),
            usize::from(count)
        );
        assert_eq!(
            g.slot(0).special_conditions,
            if count == 0 { 0 } else { COND_POISONED }
        );
    }
    let mut g = new_game(&slots, &[], &[]);
    assert_eq!(g.act(ATTACK_0), StepOutcome::Decision { chooser: Seat::P1 });
    assert_eq!(g.slot(0).special_conditions, 0);
}

#[test]
fn chain_crazed_checks_only_its_attackers_poison() {
    let energy = [named("Darkness Energy"); 3];
    let okidogi = printing("SFA", "36");
    for (ours, theirs, damage) in [
        (0, 0, 130),
        (0, COND_POISONED, 130),
        (COND_POISONED, 0, 260),
    ] {
        let mut slots = board(okidogi, &energy);
        slots[0].special_conditions = ours;
        slots[OPP].special_conditions = theirs;
        let mut g = new_game(&slots, &[], &[]);
        g.act(ATTACK_1);
        assert_eq!(
            g.slot(OPP).damage,
            damage + if theirs == COND_POISONED { 10 } else { 0 }
        );
    }
}

#[test]
fn bloodmoon_ursaluna_trigger_is_noninterfering_and_mad_bite_scales() {
    let bear = printing("PRE", "54");
    let fighting = named("Fighting Energy");
    let water = named("Water Energy");
    let slots = board(named("Mega Audino ex"), &[]);
    let mut with_f = new_game(&slots, &[bear, fighting, water], &[water]);
    let mut without_f = new_game(&slots, &[bear, water, water], &[fighting]);
    assert_eq!(
        with_f.state.player_view(&with_f.spec, Seat::P1),
        without_f.state.player_view(&without_f.spec, Seat::P1)
    );
    for g in [&mut with_f, &mut without_f] {
        g.act(Action::PlayBasicToBench { def_id: bear.0 });
    }
    assert_eq!(
        with_f.state.player_view(&with_f.spec, Seat::P1),
        without_f.state.player_view(&without_f.spec, Seat::P1),
        "trigger offer must not reveal hidden Fighting Energy in hand"
    );
    with_f.act(Action::ChooseCount { count: 1 });
    pick(&mut with_f, fighting);
    with_f.act(Action::Done);
    assert_eq!(with_f.slot(1).attached_energy, [fighting.0]);
    without_f.act(Action::ChooseCount { count: 0 });
    assert!(without_f.slot(1).attached_energy.is_empty());

    let atk_energy = [fighting, fighting, water];
    let mut atk_slots = board(bear, &atk_energy);
    atk_slots[OPP] = slot(printing("ASC", "48"), &[]);
    atk_slots[OPP].damage = 20;
    let mut g = new_game(&atk_slots, &[], &[]);
    g.act(ATTACK_0);
    assert_eq!(g.slot(OPP).damage, 20 + 100 + 30 * 2);
}

#[test]
fn regice_ex_ice_prison_counts_energy_units_with_wild_growth() {
    let regice = printing("ASC", "48");
    let water = named("Water Energy");
    let grass = named("Grass Energy");
    let psychic = named("Psychic Energy");
    let energy = [water, grass, psychic];
    let mut slots = board(regice, &energy);
    slots[1] = slot(named("Meganium"), &[]);
    let mut g = new_game(&slots, &[], &[]);
    g.act(ATTACK_1);
    assert_eq!(g.slot(OPP).damage, 140);
    // Wild Growth doubles Grass Energy to 2 units, satisfying the 2-unit discard alone.
    pick(&mut g, grass);
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    let mut expected = vec![water.0, psychic.0];
    expected.sort_unstable();
    assert_eq!(g.slot(0).attached_energy, expected);
    assert_eq!(
        g.slot(OPP).special_conditions & COND_PARALYZED,
        COND_PARALYZED
    );
}
