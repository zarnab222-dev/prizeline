//! Item behavior.

use crate::test_harness::*;

fn trumpet_position(active: &str, discard: &[&str]) -> Position<'static> {
    let mut pos = Position::vs(mon(active, &[]), mon("Teal Mask Ogerpon ex", &[]));
    pos.board[1] = mon("Dunsparce", &[]);
    pos.board[2] = mon("Meowth ex", &[]);
    pos.board[3] = mon("Chien-Pao", &[]);
    pos.hand[0] = cards(&["Glass Trumpet"]);
    pos.discard[0] = cards(discard);
    pos
}

const TRUMPET_DISCARD: [&str; 3] = ["Grass Energy", "Water Energy", "Enriching Energy"];

#[test]
fn glass_trumpet_needs_own_tera_a_benched_colorless_and_basic_energy_in_discard() {
    let trumpet = play("Glass Trumpet");
    // Own Tera Active: playable.
    assert!(
        trumpet_position("Teal Mask Ogerpon ex", &TRUMPET_DISCARD)
            .game()
            .legal(trumpet)
    );
    // Only the opponent has a Tera creature: not playable.
    assert!(
        !trumpet_position("Iron Leaves ex", &TRUMPET_DISCARD)
            .game()
            .legal(trumpet)
    );
    // No Basic Energy in the discard pile (Special Energy does not count).
    assert!(
        !trumpet_position("Teal Mask Ogerpon ex", &["Enriching Energy"])
            .game()
            .legal(trumpet)
    );
    // No Benched Colorless creature (the Colorless Active does not count).
    let mut pos = trumpet_position("Teal Mask Ogerpon ex", &TRUMPET_DISCARD);
    pos.board[1] = SettledBoardSlot::default();
    pos.board[2] = SettledBoardSlot::default();
    assert!(!pos.game().legal(trumpet));
    let mut pos = trumpet_position("Dunsparce", &TRUMPET_DISCARD);
    pos.board[1] = mon("Teal Mask Ogerpon ex", &[]);
    pos.board[2] = SettledBoardSlot::default();
    assert!(!pos.game().legal(trumpet));
}

#[test]
fn glass_trumpet_attaches_one_discarded_basic_energy_to_each_of_two_distinct_colorless() {
    let mut g = trumpet_position("Teal Mask Ogerpon ex", &TRUMPET_DISCARD).game();
    g.act(play("Glass Trumpet"));
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseSlot);
    // Only Benched Colorless creatures; at least one must be chosen.
    assert_eq!(g.legal_actions(), [target(1), target(2)]);
    g.act(target(1));
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), ids(&["Grass Energy", "Water Energy"]));
    g.act(choose("Water Energy"));
    // The first host cannot be chosen twice.
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!((g.slot_choices(), g.legal(Action::Done)), (vec![2], true));
    g.act(target(2));
    g.act(choose("Grass Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(1), [id("Water Energy")]);
    assert_eq!(g.energy(2), [id("Grass Energy")]);
    assert!(g.energy(3).is_empty() && g.energy(0).is_empty());
    assert_eq!(
        sorted(g.discard()),
        ids(&["Enriching Energy", "Glass Trumpet"])
    );
}

#[test]
fn glass_trumpet_may_stop_after_one_target() {
    let mut g = trumpet_position("Teal Mask Ogerpon ex", &["Grass Energy"; 2]).game();
    g.act(play("Glass Trumpet"));
    g.act(target(2));
    g.act(choose("Grass Energy"));
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(2), [id("Grass Energy")]);
    assert!(g.energy(1).is_empty());
    assert_eq!(sorted(g.discard()), ids(&["Glass Trumpet", "Grass Energy"]));
}

#[test]
fn pokegear_reveals_only_the_chosen_supporter_and_keeps_the_other_six_private() {
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Passimian", &[]));
    pos.filler = card("Fighting Energy");
    pos.hand[0] = vec![printed("SVI 186")];
    let gear = play_card(printed("SVI 186"));
    // Two Supporters inside the top 7; Crispin is 8th and must stay out of reach.
    pos.deck[0] = cards(&[
        "Fighting Energy",
        "Boss's Orders",
        "Fighting Energy",
        "Naveen",
        "Passimian",
        "Fighting Energy",
        "Fighting Energy",
        "Crispin",
    ]);
    for take in [true, false] {
        let mut g = pos.game();
        let deck_before = g.deck_len();
        g.act(gear);
        assert_eq!(g.choices(), ids(&["Boss's Orders", "Naveen"]));
        assert!(g.legal(Action::Done), "taking a Supporter is optional");
        // While the 7 are looked at, none is public.
        assert!(g.opp_view().opp_revealed_hand.is_empty());
        g.act(if take {
            choose("Boss's Orders")
        } else {
            Action::Done
        });
        assert_eq!(g.settle(), 1);
        assert_eq!(
            (g.view().phase, g.view().active_seat),
            (Phase::Main, Seat::P0)
        );
        assert_eq!(g.discard(), [pid("SVI", "186")]);
        let p1_view = g.opp_view();
        if take {
            assert_eq!(g.hand(), [id("Boss's Orders")]);
            assert_eq!(
                p1_view.opp_revealed_hand,
                [id("Boss's Orders")],
                "Supporter is revealed"
            );
            assert_eq!(g.deck_len(), deck_before - 1);
        } else {
            assert!(g.hand().is_empty() && p1_view.opp_revealed_hand.is_empty());
            assert_eq!(g.deck_len(), deck_before);
        }
        // The other six went back unrevealed: P1's view is invariant under any
        // permutation of P0's hidden cards.
        for perm_seed in 0..8 {
            let perm = g
                .state
                .clone_with_permuted_hidden(&g.spec, Seat::P1, perm_seed);
            assert_eq!(
                perm.player_view(&g.spec, Seat::P1),
                p1_view,
                "seed {perm_seed}"
            );
        }
        assert!(p1_view.opp_deck_known_top.is_empty());
    }
    // An empty deck makes Pokégear unplayable.
    pos.deck[0].clear();
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(gear));
}

#[test]
fn max_rod_returns_one_to_five_pokemon_or_basic_energy_from_discard() {
    let mut pos = Position::vs(mon("Weedle", &[]), pmon("MEG 1", &[]));
    pos.filler = card("Darkness Energy");
    pos.hand[0] = cards(&["Max Rod"]);
    pos.discard[0] = cards(&["Energy Search", "Ignition Energy"]);
    assert!(!pos.game().legal(play("Max Rod")));
    pos.discard[0].extend(cards(&[
        "Weedle",
        "Marnie's Morgrem",
        "Grass Energy",
        "Grass Energy",
        "Bulbasaur",
        "Ivysaur",
    ]));
    let mut g = pos.game();
    g.act(play("Max Rod"));
    assert!(!g.legal(Action::Done));
    let eligible = [
        "Weedle",
        "Marnie's Morgrem",
        "Grass Energy",
        "Bulbasaur",
        "Ivysaur",
    ];
    assert_eq!(g.choices(), ids(&eligible));

    let mut stop_after_one = g.fork();
    stop_after_one.act(choose("Grass Energy"));
    stop_after_one.act(Action::Done);
    assert_eq!(stop_after_one.view().phase, Phase::Main);
    assert_eq!(stop_after_one.hand(), [id("Grass Energy")]);

    for name in [
        "Weedle",
        "Grass Energy",
        "Grass Energy",
        "Bulbasaur",
        "Ivysaur",
    ] {
        g.act(choose(name));
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand().len(), 5);
    let left = [
        "Energy Search",
        "Ignition Energy",
        "Marnie's Morgrem",
        "Max Rod",
    ];
    assert_eq!(sorted(g.discard()), ids(&left));
    assert_eq!(g.opp_view().opp_revealed_hand.len(), 5);
}

#[test]
fn energy_search_finds_only_a_basic_energy_and_reveals_it() {
    let mut pos = Position::vs(mon("Weedle", &[]), pmon("MEG 1", &[]));
    pos.filler = card("Darkness Energy");
    pos.hand[0] = cards(&["Energy Search"]);
    pos.deck[0] = cards(&["Ignition Energy", "Weedle", "Grass Energy"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Energy Search"));
    assert!(g.legal(Action::Done));
    assert_eq!(g.choices(), ids(&["Grass Energy", "Darkness Energy"]));

    let mut miss = g.fork();
    miss.act(Action::Done);
    miss.shuffle();
    assert!(miss.hand().is_empty());
    assert_eq!(miss.deck_len(), deck);

    g.act(choose("Grass Energy"));
    g.shuffle();
    assert_eq!(g.hand(), [id("Grass Energy")]);
    assert_eq!(g.deck_len(), deck - 1);
    let reveal = prizeline_core::PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Grass Energy"),
    };
    assert_eq!(g.opp_view().public_events, [reveal]);
}

#[test]
fn tera_orb_finds_at_most_one_tera_creature_and_reveals_it() {
    let mut pos = Position::vs(pmon("PBL 36", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["Tera Orb"]);
    pos.deck[0] = cards(&[
        "Fezandipiti ex",
        "Litwick",
        "Cornerstone Mask Ogerpon ex",
        "Tera Orb",
    ]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play("Tera Orb"));
    assert!(g.legal(Action::Done), "restricted search may find nothing");
    // Fezandipiti ex has a rule box but is not Tera.
    assert_eq!(g.choices(), ids(&["Cornerstone Mask Ogerpon ex"]));
    g.act(choose("Cornerstone Mask Ogerpon ex"));
    assert_eq!(g.resolve(&[]), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), [id("Cornerstone Mask Ogerpon ex")]);
    assert_eq!(g.deck_len(), deck_before - 1);
    assert_eq!(g.discard(), [id("Tera Orb")]);
    assert_eq!(g.revealed(), [id("Cornerstone Mask Ogerpon ex")]);
    // Empty deck: unplayable for zero effect.
    pos.deck[0].clear();
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(play("Tera Orb")));
}

/// P0 Main vs N's Zekrom (with a benched Dhelmise when `opp_bench`).
fn vs_zekrom(active: &str, hand: &[&str], opp_bench: bool) -> Position<'static> {
    let mut pos = Position::vs(mon(active, &[]), mon("N's Zekrom", &[]));
    if opp_bench {
        pos.board[OPP_BENCH] = pmon("JTG 70", &[]);
    }
    pos.hand[0] = cards(hand);
    pos
}

#[test]
fn prime_catcher_requires_only_the_opposing_bench_and_switches_in_order() {
    let pos = vs_zekrom("N's Zorua", &["Prime Catcher"], true);
    let mut alone = pos.game();
    alone.act(play("Prime Catcher"));
    alone.act(target(OPP_BENCH));
    assert_eq!(alone.view().phase, Phase::Main);
    let mut pos = pos;
    pos.board[1] = pmon("MEG 88", &[]);
    let mut g = pos.game();
    g.act(play("Prime Catcher"));
    assert_eq!(g.legal_actions(), [target(OPP_BENCH)]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("JTG", "70")));
    g.act(target(1));
    assert_eq!(g.slot_def(0), Some(pid("MEG", "88")));
    assert!(
        !vs_zekrom("N's Zorua", &["Prime Catcher"], false)
            .game()
            .legal(play("Prime Catcher"))
    );
}

#[test]
fn trolley_offers_only_basics_and_stops_at_bench_capacity() {
    let mut pos = vs_zekrom("Dhelmise", &["Precious Trolley", "Precious Trolley"], false);
    let basics = [
        "N's Zorua",
        "N's Zorua",
        "Yveltal",
        "N's Zekrom",
        "Dhelmise",
    ];
    pos.deck[0] = cards(&basics);
    pos.deck[0].extend(cards(&["N's Zorua", "Drakloak"]));
    let mut g = pos.game();
    g.act(play("Precious Trolley"));
    assert!(g.legal(Action::Done) && !g.legal(choose("Drakloak")));
    for name in basics {
        g.act(choose(name));
    }
    g.shuffle();
    assert!((1..=5).all(|s| g.slot_def(s).is_some()));
    assert!(!g.legal(play("Precious Trolley")));
}

#[test]
fn prism_tower_pays_twice_and_patch_attaches_only_to_a_psychic_bench() {
    let hand = [
        "Prism Tower",
        "Wondrous Patch",
        "Fire Energy",
        "Psychic Energy",
    ];
    let mut pos = vs_zekrom("Dhelmise", &hand, false);
    pos.board[0] = pmon("JTG 70", &[]);
    pos.hand[0].push(printed("JTG 70"));
    pos.board[1] = pmon("MEG 88", &[]);
    let mut g = pos.game();
    g.act(play("Prism Tower"));
    g.act(Action::USE_STADIUM_ABILITY);
    g.act(choose("Psychic Energy"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Fire Energy"));
    assert!(!g.legal(Action::USE_STADIUM_ABILITY) && !g.legal(play("Wondrous Patch")));
    g.act(Action::PlayBasicToBench { def_id: pid("JTG", "70") });
    g.act(play("Wondrous Patch"));
    assert_eq!(g.legal_actions(), [choose("Psychic Energy")]);
    g.act(choose("Psychic Energy"));
    assert_eq!(g.legal_actions(), [target(2)]);
    g.act(target(2));
    assert_eq!(g.energy(2), [id("Psychic Energy")]);
    assert_eq!(g.discard().len(), 2);
}

#[test]
fn recycler_requires_an_energy_and_returns_at_most_five() {
    let mut pos = vs_zekrom("Dhelmise", &["Energy Recycler"], false);
    pos.discard[0] = cards(&["Explorer's Guidance"]);
    assert!(!pos.game().legal(play("Energy Recycler")));
    pos.discard[0].extend(vec![card("Psychic Energy"); 6]);
    let mut g = pos.game();
    let before = g.deck_len();
    g.act(play("Energy Recycler"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    assert!(g.legal(Action::Done));
    for _ in 1..5 {
        g.act(choose("Psychic Energy"));
    }
    g.shuffle();
    assert_eq!(g.deck_len(), before + 5);
    assert_eq!(
        g.discard()
            .iter()
            .filter(|&&d| d == id("Psychic Energy"))
            .count(),
        1
    );
}

/// Jumbo Ice Cream needs a damaged Active with at least three Energy; heals 80 from it only.
#[test]
fn jumbo_ice_cream_needs_a_damaged_active_with_three_energy_and_heals_eighty() {
    let three = ["Metal Energy", "Psychic Energy", "Fighting Energy"];
    let position = |energy: &[&str], damage| {
        let mut pos = Position::vs(
            mon("Genesect ex", energy).dmg(damage),
            mon("Genesect ex", &[]),
        );
        pos.board[1] = mon("Genesect ex", &three).dmg(100);
        pos.hand[0] = cards(&["Jumbo Ice Cream"]);
        pos
    };
    for (energy, damage, playable) in [
        (&three[..2], 100, false),
        (&three[..], 0, false),
        (&three[..], 100, true),
    ] {
        assert_eq!(
            position(energy, damage)
                .game()
                .legal(play("Jumbo Ice Cream")),
            playable
        );
    }
    for (damage, after) in [(100, 20), (50, 0)] {
        let mut g = position(&three, damage).game();
        g.act(play("Jumbo Ice Cream"));
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!((g.damage(0), g.damage(1)), (after, 100));
        assert_eq!(g.discard(), [id("Jumbo Ice Cream")]);
    }
}

/// Strange Timepiece devolves one evolved Psychic Pokemon by one or two stages (cards back
/// to hand, damage kept) and that Pokemon cannot evolve again this turn.
#[test]
fn strange_timepiece_devolves_only_evolved_psychic_creatures_and_blocks_reevolving() {
    let (abra, kadabra, alakazam) = (id("Abra"), pid("MEG", "55"), id("Alakazam"));
    let mut pos = Position::vs(
        mon("Metang", &[]).under_card(printed("TEF 113")),
        mon("Genesect ex", &[]),
    );
    pos.board[1] = mon("Abra", &[]);
    pos.hand[0] = cards(&["Strange Timepiece", "Kadabra"]);
    assert!(!pos.game().legal(play("Strange Timepiece")));
    pos.board[2] = mon("Alakazam", &[]).under(&["Kadabra", "Abra"]).dmg(30);
    pos.board[3] = pmon("MEG 55", &[]).under(&["Abra"]);
    let mut g = pos.game();
    g.act(play("Strange Timepiece"));
    assert_eq!(g.legal_actions(), [target(2), target(3)]);
    let mut single = g.fork();
    single.act(target(3));
    assert_eq!(single.view().phase, Phase::Main);
    assert_eq!(single.slot_def(3), Some(abra));
    assert_eq!(single.hand().iter().filter(|&&d| d == kadabra).count(), 2);
    g.act(target(2));
    assert_eq!(g.legal_actions(), [count(1), count(2)]);
    let mut one_step = g.fork();
    one_step.act(count(1));
    assert_eq!(one_step.slot_def(2), Some(kadabra));
    assert_eq!(one_step.slot(2).under_evolutions, [abra]);
    assert!(one_step.hand().contains(&alakazam));
    g.act(count(2));
    let body = g.slot(2);
    assert_eq!(body.root_def, Some(abra));
    assert!(body.under_evolutions.is_empty());
    assert_eq!(body.damage, 30);
    assert!(body.cant_evolve_this_turn);
    assert!(g.hand().contains(&alakazam));
    assert_eq!(g.hand().iter().filter(|&&d| d == kadabra).count(), 2);
    assert!(g.discard().contains(&id("Strange Timepiece")));
    assert!(!g.legal(evolve_def(pid("MEG", "55"), 2)));
    assert!(g.legal(evolve_def(pid("MEG", "55"), 1)));
}

#[test]
fn switch_exchanges_active_with_a_chosen_benched_creature() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.hand[0] = cards(&["Switch"]);
    assert!(!pos.game().legal(play("Switch")), "no Bench");
    pos.board[1] = pmon("TWM 17", &[]);
    pos.board[2] = pmon("TWM 17", &[]);
    let mut g = pos.game();
    g.act(play("Switch"));
    assert_eq!(g.legal_actions(), [target(1), target(2)]);
    g.act(target(2));
    assert_eq!(
        [0, 1, 2].map(|s| g.slot_def(s)),
        [
            Some(pid("TWM", "17")),
            Some(pid("TWM", "17")),
            Some(pid("MEG", "8"))
        ]
    );
    assert_eq!(g.discard(), [id("Switch")]);
}

#[test]
fn energy_switch_moves_one_basic_energy_between_own_creatures() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.hand[0] = cards(&["Energy Switch", "Grass Energy"]);
    let mut lone = pos.game();
    lone.act(attach("Grass Energy", 0));
    assert!(
        !lone.legal(play("Energy Switch")),
        "no second Pokemon to receive"
    );
    pos.board[1] = pmon("MEG 8", &[]);
    let mut g = pos.game();
    assert!(
        !g.legal(play("Energy Switch")),
        "nothing attached, nothing to move"
    );
    g.act(attach("Grass Energy", 0));
    g.act(play("Energy Switch"));
    assert_eq!(g.legal_actions(), [target(0)]);
    g.act(target(0));
    assert_eq!(g.legal_actions(), [choose("Grass Energy")]);
    g.act(choose("Grass Energy"));
    assert_eq!(g.legal_actions(), [target(1)]);
    g.act(target(1));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.energy(1), [id("Grass Energy")]);
    assert_eq!(g.discard(), [id("Energy Switch")]);
}

/// Energy Retrieval returns one or two Basic Energy (never Trainers) from the discard.
#[test]
fn energy_retrieval_returns_up_to_two_basic_energy_from_discard() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.hand[0] = cards(&["Energy Retrieval"]);
    pos.discard[0] = cards(&["Ultra Ball"]);
    assert!(
        !pos.game().legal(play("Energy Retrieval")),
        "no Basic Energy in the discard"
    );
    pos.discard[0] = cards(&["Grass Energy", "Grass Energy", "Ultra Ball"]);
    let mut g = pos.game();
    g.act(play("Energy Retrieval"));
    assert_eq!(g.legal_actions(), [choose("Grass Energy")]);
    g.act(choose("Grass Energy"));
    assert!(g.legal(Action::Done), "taking only one is allowed");
    g.act(choose("Grass Energy"));
    if g.legal(Action::Done) {
        g.act(Action::Done);
    }
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), ids(&["Grass Energy"; 2]));
    assert_eq!(
        sorted(g.discard()),
        ids(&["Ultra Ball", "Energy Retrieval"])
    );
}

#[test]
fn adventure_lantern_fetches_one_fire_and_one_lightning_basic_energy() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.deck[0] = vec![
        card("Fire Energy"),
        card("Lightning Energy"),
        card("Grass Energy"),
        printed("MEG 8"),
    ];
    pos.hand[0] = cards(&["Adventure Lantern"]);
    let mut g = pos.game();
    g.act(play("Adventure Lantern"));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Fire Energy")]);
    g.act(choose("Fire Energy"));
    assert_eq!(
        g.legal_actions(),
        [Action::Done, choose("Lightning Energy")]
    );
    g.act(choose("Lightning Energy"));
    g.settle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Lightning Energy"]));
}

use super::supporters::rellor;

#[test]
fn great_haul_net_needs_a_water_target_in_the_discard() {
    let pos = rellor(
        &["Great Haul Net"],
        &[],
        &["Rellor", "Grass Energy", "Psychic Energy", "Hassel"],
    );
    assert!(!pos.game().legal(play("Great Haul Net")));
}

#[test]
fn great_haul_net_returns_up_to_three_of_each_water_kind_then_shuffles() {
    let discard = [
        vec!["Chien-Pao"; 4],
        vec!["Water Energy"; 4],
        vec!["Rellor", "Grass Energy"],
    ]
    .concat();
    let mut g = rellor(&["Great Haul Net"], &[], &discard).game();
    let deck_before = g.deck_len();
    g.act(play("Great Haul Net"));
    assert!(!g.legal(choose("Rellor")) && !g.legal(choose("Water Energy")));
    for _ in 0..3 {
        g.act(choose("Chien-Pao"));
    }
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Grass Energy")) && !g.legal(choose("Chien-Pao")));
    for _ in 0..3 {
        g.act(choose("Water Energy"));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck_before + 6);
    assert_eq!(
        sorted(g.discard()),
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
    let mut g = rellor(
        &["Great Haul Net"],
        &[],
        &["Chien-Pao", "Water Energy", "Water Energy"],
    )
    .game();
    let deck_before = g.deck_len();
    g.act(play("Great Haul Net"));
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.deck_len(), deck_before + 1);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Chien-Pao", "Water Energy", "Great Haul Net"])
    );
}

#[test]
fn great_haul_net_with_only_one_kind_present_forces_that_kind() {
    for (discard, kind, left) in [
        (["Chien-Pao", "Grass Energy"], "Chien-Pao", "Grass Energy"),
        (["Water Energy", "Rellor"], "Water Energy", "Rellor"),
    ] {
        let mut g = rellor(&["Great Haul Net"], &[], &discard).game();
        g.act(play("Great Haul Net"));
        assert!(!g.legal(Action::Done));
        g.act(choose(kind));
        assert_eq!(g.settle(), 1);
        assert_eq!(sorted(g.discard()), ids(&[left, "Great Haul Net"]));
    }
}

#[test]
fn scoop_up_cyclone_returns_a_creature_and_everything_attached() {
    let mut pos = Position::vs(pmon("JTG 70", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["Scoop Up Cyclone"]);
    pos.board[OWN_BENCH] = pmon("ASC 9", &["Grass Energy"; 2])
        .under(&["Chikorita"])
        .dmg(30)
        .tools(&["Rescue Board"]);
    pos.board[OWN_BENCH + 1] = mon("Rellor", &[]);
    let mut g = pos.game();
    g.act(play("Scoop Up Cyclone"));
    assert_eq!(
        g.legal_actions(),
        [target(0), target(OWN_BENCH), target(OWN_BENCH + 1)]
    );
    g.act(target(OWN_BENCH));
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.view().board[OWN_BENCH].is_none());
    let mut expected = ids(&["Chikorita", "Grass Energy", "Grass Energy", "Rescue Board"]);
    expected.push(pid("ASC", "9"));
    assert_eq!(sorted(g.hand()), sorted(expected));
    assert_eq!(g.discard(), [id("Scoop Up Cyclone")]);
}

#[test]
fn scoop_up_cyclone_on_the_active_promotes_and_on_the_last_creature_loses() {
    let mut pos = Position::vs(pmon("JTG 70", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["Scoop Up Cyclone"]);
    let mut lone = pos.game();
    lone.act(play("Scoop Up Cyclone"));
    let outcome = prizeline_core::MatchOutcome::Winner(Seat::P1);
    assert_eq!(lone.act(target(0)), StepOutcome::Terminal { outcome });
    pos.board[OWN_BENCH] = mon("Rellor", &[]);
    let mut g = pos.game();
    g.act(play("Scoop Up Cyclone"));
    g.act(target(0));
    assert_eq!(g.view().prompt_kind, PromptKind::PromoteBenched);
    let promote = g.legal_actions()[0];
    g.act(promote);
    assert_eq!(g.slot_def(0), Some(id("Rellor")));
    assert!(g.hand().contains(&pid("JTG", "70")));
}

#[test]
fn accompanying_flute_benches_revealed_opposing_basics_then_shuffles_the_rest() {
    let mut pos = rellor(&["Accompanying Flute"], &[], &[]);
    pos.deck[1] = vec![
        printed("MEG 88"),
        card("Marnie's Morgrem"),
        card("Rellor"),
        card("Lucian"),
        printed("PFL 60"),
        card("Chikorita"),
    ];
    let mut g = pos.game();
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(play("Accompanying Flute"));
    assert_eq!(
        g.state.chooser(),
        Seat::P0,
        "the user chooses what to bench"
    );
    assert!(g.legal(choose_def(pid("MEG", "88"))) && g.legal(choose("Rellor")) && g.legal(choose_def(pid("PFL", "60"))));
    assert!(!g.legal(choose("Marnie's Morgrem")) && !g.legal(choose("Lucian")));
    assert!(
        !g.legal(choose("Chikorita")),
        "only the top five are revealed"
    );
    g.act(choose_def(pid("MEG", "88")));
    g.act(choose_def(pid("PFL", "60")));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("MEG", "88")));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("PFL", "60")));
    assert!(g.view().board[OPP_BENCH + 2].is_none());
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before - 2);
    assert!(g.hand().is_empty());
}

#[test]
fn accompanying_flute_needs_an_opposing_deck() {
    let mut pos = rellor(&["Accompanying Flute"], &["Rellor"; 5], &[]);
    pos.pad = Pad::Discard;
    let g = pos.game();
    assert_eq!(g.opp_view().own_deck_len, 0);
    assert!(!g.legal(play("Accompanying Flute")));
}

const FIVE: [&str; 5] = ["Rellor", "Ultra Ball", "Hassel", "Lucian", "Hoothoot"];

fn trimmer(own_extra: &[&str], opp: &[&str]) -> Game {
    let mut pos = rellor(&[&["Hand Trimmer"][..], own_extra].concat(), &[], &[]);
    pos.hand[1] = cards(opp);
    pos.game()
}

#[test]
fn hand_trimmer_needs_a_hand_above_five() {
    let six = [&FIVE[..], &["Noctowl"]].concat();
    assert!(!trimmer(&FIVE, &FIVE).legal(play("Hand Trimmer")));
    assert!(trimmer(&six, &FIVE).legal(play("Hand Trimmer")));
    assert!(trimmer(&FIVE, &six).legal(play("Hand Trimmer")));
    assert!(trimmer(&[], &six).legal(play("Hand Trimmer")));
}

#[test]
fn hand_trimmer_trims_the_opponent_first_then_the_user_to_five() {
    let seven = [&FIVE[..], &["Noctowl", "Tyme"]].concat();
    let mut g = trimmer(&[&FIVE[..], &["Fan Rotom"]].concat(), &seven);
    g.act(play("Hand Trimmer"));
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(Action::Done));
    g.act_p1(choose("Noctowl"));
    g.act_p1(choose("Tyme"));
    assert_eq!(g.state.chooser(), Seat::P0);
    g.act(choose("Fan Rotom"));
    let v = g.view();
    assert_eq!(v.phase, Phase::Main);
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (5, 5));
    assert_eq!(sorted(g.discard()), ids(&["Hand Trimmer", "Fan Rotom"]));
    assert_eq!(sorted(g.opp_view().own_discard), ids(&["Noctowl", "Tyme"]));
}

#[test]
fn hand_trimmer_leaves_a_hand_of_five_or_fewer_alone() {
    let seven = [&FIVE[..], &["Noctowl", "Tyme"]].concat();
    let mut g = trimmer(&["Rellor"], &seven);
    g.act(play("Hand Trimmer"));
    g.act_p1(choose("Noctowl"));
    g.act_p1(choose("Tyme"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), [id("Rellor")]);
    assert_eq!(g.view().opp_hand_len, 5);
    let mut g = trimmer(&seven, &["Rellor"]);
    g.act(play("Hand Trimmer"));
    assert_eq!(g.state.chooser(), Seat::P0);
    g.act(choose("Noctowl"));
    g.act(choose("Tyme"));
    assert_eq!((g.hand().len(), g.view().opp_hand_len), (5, 1));
}

#[test]
fn dark_bell_confuses_every_non_darkness_active() {
    for (own, opp, own_conf, opp_conf) in [
        ("Rellor", "Dhelmise", true, true),
        ("Yveltal", "Dhelmise", false, true),
        ("Rellor", "Yveltal", true, false),
    ] {
        let mut pos = Position::vs(mon(own, &[]), mon(opp, &[]));
        pos.hand[0] = cards(&["Dark Bell"]);
        let mut g = pos.game();
        g.act(play("Dark Bell"));
        assert_eq!(g.view().phase, Phase::Main);
        let confused = |slot| g.conditions(slot) & COND_CONFUSED != 0;
        assert_eq!(
            (confused(0), confused(OPP)),
            (own_conf, opp_conf),
            "{own} {opp}"
        );
        assert_eq!(g.discard(), [id("Dark Bell")]);
    }
}

#[test]
fn dark_bell_is_unplayable_when_both_actives_are_darkness() {
    let mut pos = Position::vs(pmon("MEG 88", &[]), mon("N's Zorua", &[]));
    pos.hand[0] = cards(&["Dark Bell"]);
    assert!(!pos.game().legal(play("Dark Bell")));
}

#[test]
fn miracle_headset_needs_a_discarded_supporter_and_returns_at_most_two() {
    let no_target = rellor(&["Miracle Headset"], &[], &["Mega Signal", "Grass Energy"]);
    assert!(!no_target.game().legal(play("Miracle Headset")));
    let mut g = rellor(
        &["Miracle Headset"],
        &[],
        &["Hassel", "Lucian", "Hassel", "Mega Signal"],
    )
    .game();
    g.act(play("Miracle Headset"));
    assert!(!g.legal(Action::Done));
    assert!(!g.legal(choose("Mega Signal")));
    g.act(choose("Hassel"));
    assert!(g.legal(Action::Done));
    g.act(choose("Lucian"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Hassel", "Lucian"]));
    assert_eq!(
        sorted(g.discard()),
        ids(&["Hassel", "Mega Signal", "Miracle Headset"])
    );
}

#[test]
fn brilliant_blender_discards_one_to_five_searched_cards_then_shuffles() {
    let top = [
        "Hassel",
        "Lucian",
        "Rellor",
        "Pokémon Catcher",
        "Grass Energy",
        "Mega Signal",
    ];
    let mut g = rellor(&["Brilliant Blender"], &top, &[]).game();
    let deck_before = g.deck_len();
    g.act(play("Brilliant Blender"));
    assert!(
        !g.legal(Action::Done),
        "unrestricted search requires at least 1 discard"
    );
    for name in &top[..5] {
        g.act(choose(name));
    }
    g.resolve(&[]);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck_before - 5);
    assert_eq!(g.discard().len(), 6);
    for name in top[..5].iter().chain(&["Brilliant Blender"]) {
        assert!(g.discard().contains(&id(name)), "{name}");
        assert!(g.opp_view().opp_discard.contains(&id(name)), "{name}");
    }
    assert!(!g.discard().contains(&id("Mega Signal")));
}

#[test]
fn pokemon_catcher_needs_an_opposing_bench_and_switches_only_on_heads() {
    let mut pos = rellor(&["Pokémon Catcher"], &[], &[]);
    assert!(!pos.game().legal(play("Pokémon Catcher")));
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]);
    pos.board[OPP_BENCH + 1] = mon("Rellor", &[]);
    for (coin, expected_active) in [(HEADS, id("Rellor")), (TAILS, pid("JTG", "70"))] {
        let mut g = pos.game();
        g.act(play("Pokémon Catcher"));
        g.resolve(&[coin]);
        if coin == HEADS {
            assert_eq!(
                g.legal_actions(),
                [target(OPP_BENCH), target(OPP_BENCH + 1)]
            );
            g.act(target(OPP_BENCH + 1));
        }
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.slot_def(OPP), Some(expected_active));
        assert_eq!(g.discard(), [id("Pokémon Catcher")]);
    }
}

#[test]
fn mega_signal_finds_only_a_mega_ex_and_reveals_it() {
    let mut g = rellor(
        &["Mega Signal"],
        &["Rellor", "Mega Lucario ex", "Hassel"],
        &[],
    )
    .game();
    g.act(play("Mega Signal"));
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Rellor")) && !g.legal(choose("Hassel")));
    g.act(choose("Mega Lucario ex"));
    g.resolve(&[]);
    assert_eq!(g.hand(), [id("Mega Lucario ex")]);
    let reveal = prizeline_core::PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Mega Lucario ex"),
    };
    assert!(g.view().public_events.contains(&reveal));
}

#[test]
fn roto_stick_exposes_only_selected_supporters_and_shuffles_once() {
    let window = ["Hassel", "Lucian", "Hassel", "Lucian"];
    for take in 0..=4 {
        let mut g = rellor(
            &["Roto-Stick"],
            &[&window[..], &["Boss's Orders"]].concat(),
            &[],
        )
        .game();
        let before = g.deck_len();
        g.act(play("Roto-Stick"));
        assert_eq!(g.view().own_revealed, ids(&window));
        assert!(
            !g.legal(choose("Boss's Orders")),
            "outside the four-card window"
        );
        assert!(g.opp_view().public_events.is_empty());
        for name in &window[..take] {
            g.act(choose(name));
        }
        if take < 4 {
            g.act(Action::Done);
        }
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        g.shuffle();
        assert_eq!(g.view().phase, Phase::Main);
        assert_eq!(g.deck_len(), before - take as u8);
        let reveals: Vec<_> = window[..take]
            .iter()
            .map(|name| prizeline_core::PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: id(name),
            })
            .collect();
        let picked = ids(&window[..take]);
        assert_eq!(g.hand(), picked);
        assert_eq!(g.opp_view().opp_revealed_hand, picked);
        assert_eq!(g.opp_view().public_events, reveals);
    }
}

#[test]
fn roto_stick_handles_short_decks_and_filters_non_supporters() {
    let mut g = rellor(
        &["Roto-Stick"],
        &["Repel", "Lucian"],
        &["Psychic Energy"; 50],
    )
    .game();
    g.act(play("Roto-Stick"));
    assert_eq!(g.view().own_revealed, ids(&["Repel", "Lucian"]));
    assert!(!g.legal(choose("Repel")));
    g.act(choose("Lucian"));
    g.act(Action::Done);
    g.resolve(&[]);
    assert_eq!(g.hand(), [id("Lucian")]);
    assert_eq!(g.deck_len(), 1);
}

#[test]
fn repel_requires_an_opposing_bench_and_gives_that_player_the_choice() {
    let mut pos = rellor(&["Repel"], &[], &[]);
    pos.board[1] = pmon("MEG 88", &[]);
    assert!(!pos.game().legal(play("Repel")), "only P0 has a bench");
    pos.board[OPP_BENCH] = pmon("MEG 88", &[]);
    pos.board[OPP_BENCH + 1] = mon("Rellor", &[]);
    let mut g = pos.game();
    g.act(play("Repel"));
    let slots = [target(OPP_BENCH), target(OPP_BENCH + 1)];
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(g.view().legal_actions.is_empty());
    assert_eq!(g.opp_view().legal_actions, slots);
    g.act_p1(slots[1]);
    assert_eq!((g.view().phase, g.view().chooser), (Phase::Main, Seat::P0));
    for (slot, want) in [
        (OPP, id("Rellor")),
        (OPP_BENCH, pid("MEG", "88")),
        (OPP_BENCH + 1, pid("JTG", "70")),
    ] {
        assert_eq!(g.slot_def(slot), Some(want));
    }
    assert_eq!(g.discard(), [id("Repel")]);
}

#[test]
fn deck_dependent_trainers_are_unplayable_on_an_empty_deck() {
    let hand = ["Brilliant Blender", "Mega Signal", "Hassel", "Roto-Stick"];
    let mut pos = rellor(&hand, &[], &[]);
    pos.pad = Pad::Discard;
    pos.flags[0] = prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
    let g = pos.game();
    assert_eq!(g.deck_len(), 0);
    for name in hand {
        assert!(!g.legal(play(name)), "{name}");
    }
}

#[test]
fn pp_up_requires_discarded_basic_energy_and_only_attaches_to_own_benched_n_pokemon() {
    let mut pos = Position::vs(mon("N's Zorua", &[]), mon("Toxel", &[]));
    pos.board[1] = pmon("PFL 60", &[]);
    pos.board[OPP_BENCH] = mon("N's Reshiram", &[]);
    pos.hand[0] = cards(&["N's PP Up"]);
    pos.discard[0] = cards(&["Ignition Energy", "Darkness Energy", "Fire Energy"]);
    assert!(
        !pos.game().legal(play("N's PP Up")),
        "no own Benched N's creature"
    );
    pos.board[2] = mon("N's Reshiram", &[]);
    let discard = std::mem::replace(&mut pos.discard[0], cards(&["Ignition Energy"]));
    assert!(
        !pos.game().legal(play("N's PP Up")),
        "no Basic Energy in the discard"
    );
    pos.discard[0] = discard;
    let mut g = pos.game();
    g.act(play("N's PP Up"));
    assert_eq!(
        sorted(g.legal_actions()),
        sorted(vec![choose("Darkness Energy"), choose("Fire Energy")])
    );
    g.act(choose("Fire Energy"));
    assert_eq!(g.legal_actions(), [target(2)]);
    g.act(target(2));
    assert_eq!(g.energy(2), [id("Fire Energy")]);
    assert!(!g.discard().contains(&id("Fire Energy")));
    for name in ["Ignition Energy", "Darkness Energy", "N's PP Up"] {
        assert!(g.discard().contains(&id(name)));
    }
}

#[test]
fn tool_scrapper_requires_a_target_and_discards_one_or_two_tools_across_both_boards() {
    let mut pos = Position::vs(pmon("PFL 60", &[]), mon("Toxel", &[]));
    pos.board[1] = mon("Tatsugiri", &[]);
    pos.hand[0] = cards(&["Tool Scrapper"]);
    assert!(!pos.game().legal(play("Tool Scrapper")), "no Tools in play");
    for slot in [0, OPP] {
        let mut lone = Position::vs(pmon("PFL 60", &[]), mon("Toxel", &[]));
        lone.board[1] = mon("Tatsugiri", &[]);
        lone.board[slot] = lone.board[slot].tools(&["Binding Mochi"]);
        lone.hand[0] = cards(&["Tool Scrapper"]);
        let mut g = lone.game();
        g.act(play("Tool Scrapper"));
        assert_eq!(g.legal_actions(), [target(slot)]);
        g.act(target(slot));
        assert_eq!(g.view().phase, Phase::Main);
        assert!(g.tools(slot).is_empty());
    }
    pos.board[0] = pos.board[0].tools(&["Binding Mochi"]);
    pos.board[1] = pos.board[1].tools(&["Air Balloon"]);
    pos.board[OPP] = pos.board[OPP].tools(&["Air Balloon"]);
    let mut g = pos.game();
    g.act(play("Tool Scrapper"));
    let legal = g.legal_actions();
    assert_eq!(legal.len(), 3);
    assert!(legal.contains(&target(0)) && legal.contains(&target(OPP)));
    assert!(!legal.contains(&Action::Done));
    assert!(
        g.state.apply_action(&g.spec, Action::Done).is_err(),
        "at least one Tool"
    );
    g.act(target(OPP));
    assert!(g.legal(Action::Done));
    let mut stop_after_one = g.fork();
    stop_after_one.act(Action::Done);
    assert_eq!(stop_after_one.tools(0), [id("Binding Mochi")]);
    assert_eq!(stop_after_one.view().opp_discard, [id("Air Balloon")]);
    g.act(target(0));
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.tools(0).is_empty() && g.tools(OPP).is_empty());
    assert_eq!(g.tools(1), [id("Air Balloon")]);
    assert_eq!(g.view().opp_discard, [id("Air Balloon")]);
    assert!(
        g.discard().contains(&id("Binding Mochi")) && g.discard().contains(&id("Tool Scrapper"))
    );
}

#[test]
fn dusk_ball_offers_only_creatures_from_the_bottom_and_reveals_the_pick() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    pos.pad = Pad::Discard;
    pos.hand[0] = vec![printed("SSP 175")];
    pos.deck[0] = cards(&["Abra", "Switch", "Metal Energy", "Piplup", "Rare Candy"]);
    let mut g = pos.game();
    g.act(play_card(printed("SSP 175")));
    assert_eq!(sorted(g.choices()), ids(&["Abra", "Piplup"]));
    g.act(choose("Piplup"));
    g.settle();
    assert_eq!(g.hand(), [id("Piplup")]);
    assert_eq!(g.opp_view().opp_revealed_hand, [id("Piplup")]);
    assert_eq!(g.deck_len(), 4);
}

#[test]
fn secret_box_discards_three_and_fetches_one_item_tool_supporter_and_stadium() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    pos.hand[0] = cards(&["Secret Box", "Piplup", "Metal Energy", "Rare Candy"]);
    pos.deck[0] = cards(&[
        "Switch",
        "Air Balloon",
        "Ciphermaniac's Codebreaking",
        "Gravity Mountain",
        "Abra",
    ]);
    let mut g = pos.game();
    let mut short = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    short.hand[0] = cards(&["Secret Box", "Piplup", "Metal Energy"]);
    assert!(
        !short.game().legal(play("Secret Box")),
        "needs three other cards to discard"
    );
    g.act(play("Secret Box"));
    for name in ["Piplup", "Metal Energy", "Rare Candy"] {
        assert!(!g.legal(Action::Done), "three discards are mandatory");
        g.act(choose(name));
    }
    assert_eq!(
        sorted(g.discard()),
        ids(&["Metal Energy", "Piplup", "Rare Candy", "Secret Box"])
    );
    for name in [
        "Switch",
        "Air Balloon",
        "Ciphermaniac's Codebreaking",
        "Gravity Mountain",
    ] {
        assert!(!g.choices().contains(&id("Abra")));
        g.act(choose(name));
    }
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        ids(&[
            "Air Balloon",
            "Ciphermaniac's Codebreaking",
            "Gravity Mountain",
            "Switch"
        ])
    );
}
