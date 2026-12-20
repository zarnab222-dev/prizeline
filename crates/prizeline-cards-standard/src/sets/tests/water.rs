//! Water Pokemon behavior.

use crate::test_harness::*;

fn chien_pao_bench_game(stadium: Option<Seat>) -> Game {
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Lillie's Clefairy ex", &[]));
    pos.hand[0] = cards(&["Chien-Pao"]);
    pos.stadium = stadium.map(|s| (card("Forest of Vitality"), s));
    pos.game()
}

#[test]
fn snow_sink_discards_either_players_stadium_only_when_accepted() {
    let forest = id("Forest of Vitality");
    for owner in [Seat::P0, Seat::P1] {
        let mut g = chien_pao_bench_game(Some(owner));
        g.act(bench("Chien-Pao"));
        assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
        let mut declined = g.fork();
        declined.act(count(0));
        assert_eq!(declined.view().stadium, Some((forest, owner)));
        g.act(count(1));
        let view = g.view();
        assert_eq!((view.phase, view.stadium), (Phase::Main, None));
        let discard = if owner == Seat::P0 {
            &view.own_discard
        } else {
            &view.opp_discard
        };
        assert_eq!(discard, &[forest], "{owner:?}'s Stadium goes to its owner");
    }
}

#[test]
fn snow_sink_is_not_offered_without_a_stadium() {
    let mut g = chien_pao_bench_game(None);
    g.act(bench("Chien-Pao"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(1), Some(id("Chien-Pao")));
}

#[test]
fn icicle_loop_hits_120_then_returns_one_chosen_energy_to_hand() {
    let energy = ["Water Energy", "Water Energy", "Grass Energy"];
    let mut g = Position::vs(mon("Chien-Pao", &energy), mon("Lillie's Clefairy ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
    // Mandatory: exactly one Energy card, no early `Done`.
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), ids(&["Water Energy", "Grass Energy"]));
    g.act(choose("Grass Energy"));
    assert_eq!(g.view().active_seat, Seat::P1, "only one Energy returns");
    assert_eq!(g.hand(), [id("Grass Energy")]);
    assert_eq!(g.energy(0), [id("Water Energy"); 2]);
}

#[test]
fn sob_hits_20_and_pins_the_defender_through_the_opponents_next_turn_only() {
    let mut pos = Position::vs(
        mon("Wellspring Mask Ogerpon ex", &["Water Energy"]),
        mon("Chien-Pao", &["Water Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(g.legal(retreat(OPP_BENCH)));
}

fn pump_game() -> Game {
    let energy = [
        "Water Energy",
        "Water Energy",
        "Psychic Energy",
        "Grass Energy",
    ];
    let mut pos = Position::vs(
        mon("Wellspring Mask Ogerpon ex", &energy),
        mon("Lillie's Clefairy ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Iron Leaves ex", &[]);
    pos.board[OPP_BENCH + 1] = mon("Teal Mask Ogerpon ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCount);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    g
}

/// Accept the shuffle, return Water + Psychic + Grass, then report the Bench choices.
fn pump_accept(g: &mut Game) -> Vec<usize> {
    g.act(count(1));
    for name in ["Water Energy", "Psychic Energy", "Grass Energy"] {
        assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
        assert!(!g.legal(Action::Done), "exactly 3 must go");
        g.act(choose(name));
        g.settle();
    }
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseSlot);
    assert_eq!(g.legal_actions().len(), g.slot_choices().len());
    g.slot_choices()
}

#[test]
fn torrential_pump_declined_keeps_energy_and_skips_the_bench_hit() {
    let mut g = pump_game();
    let deck_before = g.deck_len();
    g.act(count(0));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.energy(0).len(), 4);
    assert_eq!(g.deck_len(), deck_before);
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)), (0, 0));
}

#[test]
fn torrential_pump_shuffles_exactly_three_then_hits_one_benched_creature_for_120() {
    let mut g = pump_game();
    let deck_before = g.deck_len();
    // The opposing Active is never a legal Bench target.
    assert_eq!(pump_accept(&mut g), [OPP_BENCH, OPP_BENCH + 1]);
    assert_eq!(g.energy(0), [id("Water Energy")]);
    assert_eq!(g.deck_len(), deck_before + 3);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(
        (g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)),
        (100, 120, 0)
    );
}

#[test]
fn torrential_pump_bench_hit_is_prevented_on_a_benched_tera() {
    let mut g = pump_game();
    pump_accept(&mut g);
    g.act(target(OPP_BENCH + 1));
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)), (0, 0));
    assert_eq!(g.energy(0).len(), 1, "the cost is still paid");
}

#[test]
fn torrential_pump_may_still_shuffle_with_no_opposing_bench() {
    let energy = ["Water Energy"; 3];
    let mut g = Position::vs(
        mon("Wellspring Mask Ogerpon ex", &energy),
        mon("Lillie's Clefairy ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(count(1));
    while g.view().prompt_kind == PromptKind::VmChooseCardDef {
        g.act(choose("Water Energy"));
        g.settle();
    }
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.damage(OPP), 100);
}

/// Turn-3 P0 Main with a Snorunt on top of each seat's prizes.
fn snorunt_prized(
    active: SettledBoardSlot<'static>,
    opp: SettledBoardSlot<'static>,
) -> Position<'static> {
    let mut pos = Position::vs(active, opp);
    pos.run_seed = 19;
    for prizes in &mut pos.prizes {
        prizes[0] = card("Snorunt");
    }
    pos
}

#[test]
fn water_festival_evolution_lines_accept_every_base_printing() {
    for (evo, base) in [
        ("ASC 47", "ASC 46"),
        ("POR 21", "POR 20"),
        ("TWM 106", "CRI 21"),
        ("CRI 21", "TWM 56"),
        ("CRI 21", "CRI 20"),
        ("CRI 22", "CRI 21"),
        ("PRE 21", "PBL 13"),
    ] {
        let mut pos = snorunt_prized(pmon(base, &[]), mon("Grookey", &[]));
        pos.hand[0] = vec![printed(evo)];
        let def_id = printed(evo).0;
        assert!(
            pos.game().legal(Action::Evolve { def_id, slot: 0 }),
            "{evo} from {base}"
        );
    }
}

#[test]
fn plain_attacks_and_collect_resolve_from_the_printed_slot() {
    let greninja = mon("Mega Greninja ex", &[]);
    for (printing, energy, n, attack_idx, expected) in [
        ("TWM 14", "Grass Energy", 1, 0, 10),
        ("TWM 14", "Grass Energy", 2, 1, 30),
        ("PBL 13", "Psychic Energy", 2, 0, 30),
        ("ASC 46", "Water Energy", 1, 0, 10),
        ("POR 20", "Water Energy", 1, 0, 20),
        ("TWM 56", "Water Energy", 1, 1, 10),
        ("CRI 20", "Water Energy", 1, 1, 10),
        ("CRI 21", "Water Energy", 2, 1, 50),
    ] {
        let mut g = snorunt_prized(pmon(printing, &vec![energy; n]), greninja).game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected, "{printing} attack {attack_idx}");
    }
    let mut pos = snorunt_prized(pmon("CRI 20", &["Psychic Energy"]), greninja);
    pos.deck[0] = cards(&["Staryu"]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!(g.hand(), [id("Staryu")]);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn cornerstone_checks_the_attacker_and_demolish_bypasses_defenses_and_typing() {
    let cornerstone = "Cornerstone Mask Ogerpon ex";
    let fighting = ["Fighting Energy"; 3];
    for defender in [cornerstone, "Mega Kangaskhan ex"] {
        let mut g = snorunt_prized(mon(cornerstone, &fighting), mon(defender, &[])).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 140);
    }
    let mut g = snorunt_prized(pmon("PRE 21", &fighting), mon(cornerstone, &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.hand().len(), 2);
    let mut g = snorunt_prized(mon("Grookey", &["Grass Energy"]), mon(cornerstone, &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn festival_clears_conditions_and_seaking_draws_on_both_attacks() {
    let mut pos = snorunt_prized(
        pmon("PBL 13", &["Water Energy"]).cond(COND_CONFUSED),
        mon("Mega Greninja ex", &["Water Energy"]).cond(COND_POISONED),
    );
    pos.hand[0] = vec![card("Festival Grounds"), printed("PRE 21")];
    let mut g = pos.game();
    g.act(play("Festival Grounds"));
    assert_eq!((g.conditions(0), g.conditions(OPP)), (0, 0));
    g.act(evolve_def(pid("PRE", "21"), 0));
    g.act(ATTACK_0);
    assert!(g.view().second_attack_only && g.legal(Action::EndTurn));
    assert_eq!(g.hand().len(), 2);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.hand().len(), 4);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn seaking_can_attack_the_promoted_defender_or_pass_after_a_knockout() {
    let mut pos = snorunt_prized(pmon("PRE 21", &["Water Energy"]), pmon("TWM 56", &[]));
    pos.board[OPP_BENCH] = mon("Staryu", &[]);
    pos.hand[0] = cards(&["Festival Grounds"]);
    for pass in [false, true] {
        let mut g = pos.game();
        g.act(play("Festival Grounds"));
        g.act(ATTACK_0);
        assert_eq!(g.view().own_prizes_len, 5);
        g.act(target(OPP_BENCH));
        assert_eq!(g.slot_def(OPP), Some(id("Staryu")));
        assert_eq!(g.legal_actions(), [ATTACK_0, Action::EndTurn]);
        g.act(if pass { Action::EndTurn } else { ATTACK_0 });
        assert_eq!(g.damage(OPP), if pass { 0 } else { 60 });
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn festival_shield_requires_energy_on_the_affected_creature() {
    for energized in [false, true] {
        let opp_energy: &[&str] = if energized { &["Psychic Energy"] } else { &[] };
        let mut pos = snorunt_prized(
            mon("Munkidori", &["Psychic Energy"; 2]),
            mon("Mega Greninja ex", opp_energy).cond(COND_POISONED),
        );
        pos.hand[0] = cards(&["Festival Grounds"]);
        let mut g = pos.game();
        g.act(play("Festival Grounds"));
        assert_eq!(g.conditions(OPP), if energized { 0 } else { COND_POISONED });
        g.act(ATTACK_0);
        assert_eq!(g.conditions(OPP) & COND_CONFUSED != 0, !energized);
    }
}

#[test]
fn flock_accepts_either_froakie_and_respects_bench_capacity() {
    let (older, newer) = (printed("TWM 56"), printed("CRI 20"));
    for spaces in [1, 2] {
        let mut pos = snorunt_prized(pmon("TWM 56", &["Water Energy"]), mon("Grookey", &[]));
        pos.board[1..(6 - spaces)].fill(mon("Snorunt", &[]));
        pos.deck[0] = vec![older, newer, printed("CRI 21")];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.legal_actions().len(), 3);
        assert!(g.legal(Action::Done));
        assert_eq!(g.choices(), sorted(vec![older.0, newer.0]));
        g.act(choose_card(newer));
        if spaces == 2 {
            g.act(choose_card(older));
        }
        g.shuffle();
        assert_eq!(g.slot_def(6 - spaces), Some(newer.0));
        if spaces == 2 {
            assert_eq!(g.slot_def(5), Some(older.0));
        }
    }
}

#[test]
fn summoning_jutsu_takes_zero_to_three_creatures_and_shuffles() {
    let top = ["Grookey", "Seaking", "Mega Greninja ex"];
    for take in [0, 1, 3] {
        let mut pos = snorunt_prized(pmon("CRI 21", &["Water Energy"]), mon(top[2], &[]));
        pos.deck[0] = cards(&top);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(!g.legal(choose("Psychic Energy")));
        for name in &top[..take] {
            g.act(choose(name));
        }
        if take < 3 {
            g.act(Action::Done);
        }
        g.shuffle();
        assert_eq!(sorted(g.hand()), ids(&top[..take]));
    }
}

#[test]
fn mortal_shuriken_pays_basic_water_once_per_active_copy_and_can_target_bench() {
    let mut pos = snorunt_prized(
        mon("Mega Greninja ex", &["Psychic Energy"]),
        mon("Staryu", &[]),
    );
    pos.board[1] = mon("Mega Greninja ex", &[]);
    pos.board[OPP_BENCH] = mon("Cornerstone Mask Ogerpon ex", &[]);
    pos.hand[0] = cards(&["Neo Upper Energy", "Psychic Energy"]);
    assert!(!pos.game().legal(ability(0)));
    pos.hand[0] = cards(&["Water Energy", "Water Energy", "Psychic Energy"]);
    let mut g = pos.game();
    assert!(!g.legal(ability(1)));
    g.act(ability(0));
    assert_eq!(g.legal_actions(), [choose("Water Energy")]);
    g.act(choose("Water Energy"));
    g.act(target(OPP_BENCH));
    assert_eq!((g.damage(OPP_BENCH), g.damage(OPP)), (60, 0));
    assert_eq!(g.discard(), [id("Water Energy")]);
    assert!(!g.legal(ability(0)));
    g.act(retreat(1));
    g.act(ability(0));
    g.act(choose("Water Energy"));
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn froslass_counts_only_the_opposing_hand_and_sleep_reaches_checkup() {
    let froslass = || pmon("ASC 47", &["Water Energy"; 3]);
    for n in [0, 3] {
        let mut pos = snorunt_prized(froslass(), mon("Mega Greninja ex", &[]));
        pos.hand = [cards(&["Water Energy"]), vec![card("Water Energy"); n]];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), n as u16 * 50);
    }
    for heads in [false, true] {
        let mut g = snorunt_prized(froslass(), mon("Mega Greninja ex", &[])).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 150);
        assert_eq!(g.conditions(OPP), COND_ASLEEP);
        g.flip(heads);
        assert_eq!(g.conditions(OPP), if heads { 0 } else { COND_ASLEEP });
    }
}

#[test]
fn starmie_targets_only_the_bench_and_its_beam_bypasses_weakness_and_reduction() {
    let starmie = || pmon("POR 21", &["Water Energy"; 3]);
    let mut pos = snorunt_prized(starmie(), pmon("POR 21", &[]));
    let mut alone = pos.game();
    alone.act(ATTACK_0);
    assert_eq!(alone.damage(OPP), 120);
    assert_eq!(alone.view().active_seat, Seat::P1);
    pos.board[OPP_BENCH] = mon("Volcanion ex", &[]);
    pos.board[OPP_BENCH + 1] = pmon("SCR 32", &[]);
    for (benched, expected) in [(OPP_BENCH, 50), (OPP_BENCH + 1, 0)] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(
            g.legal_actions(),
            [target(OPP_BENCH), target(OPP_BENCH + 1)]
        );
        g.act(target(benched));
        assert_eq!((g.damage(OPP), g.damage(benched)), (120, expected));
    }
    for defender in ["Volcanion ex", "Genesect ex"] {
        let mut pos = snorunt_prized(starmie(), mon(defender, &[]));
        pos.hand[0] = vec![printed("TEF 148")];
        let mut g = pos.game();
        g.act(play_card(printed("TEF 148")));
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 210);
    }
}

#[test]
fn greninja_commits_to_a_private_search_before_seeing_the_deck() {
    for search in [false, true] {
        let mut pos = snorunt_prized(
            pmon("TWM 106", &["Water Energy"]),
            mon("Mega Greninja ex", &[]),
        );
        pos.deck[0] = cards(&["Surfing Beach"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 170);
        assert!(g.view().own_deck_known_multiset.is_empty());
        g.act(count(u8::from(search)));
        if search {
            assert!(!g.legal(Action::Done));
            g.act(choose("Surfing Beach"));
            g.shuffle();
            assert_eq!(g.hand(), [id("Surfing Beach")]);
            assert!(g.opp_view().opp_revealed_hand.is_empty());
        } else {
            assert!(g.hand().is_empty() && g.view().own_deck_known_multiset.is_empty());
        }
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn barrage_pays_two_units_and_hits_distinct_available_targets() {
    for bench in [
        None,
        Some(mon("Mega Kangaskhan ex", &[])),
        Some(pmon("TWM 106", &[])),
    ] {
        let greninja = pmon("TWM 106", &["Water Energy", "Neo Upper Energy"]);
        let mut pos = snorunt_prized(greninja, mon("Mega Kangaskhan ex", &[]));
        if let Some(benched) = bench {
            pos.board[OPP_BENCH] = benched;
        }
        let mut g = pos.game();
        g.act(ATTACK_1);
        g.act(target(OPP));
        if let Some(benched) = bench {
            assert_eq!(g.legal_actions(), [target(OPP_BENCH)]);
            g.act(target(OPP_BENCH));
            let tera = benched.root == Some(printed("TWM 106"));
            assert_eq!(g.damage(OPP_BENCH), if tera { 0 } else { 120 });
        }
        assert_eq!(g.damage(OPP), 240);
        assert!(g.discard().is_empty());
        g.act(choose("Neo Upper Energy"));
        g.act(Action::Done);
        assert_eq!(g.discard(), [id("Neo Upper Energy")]);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn kyogre_recovers_every_basic_water_and_discards_two_host_energy() {
    let kyogre = || {
        mon(
            "Kyogre",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
    };
    for n in [0, 3] {
        let mut pos = snorunt_prized(kyogre(), mon("Mega Greninja ex", &[]));
        pos.discard[0] = cards(&["Neo Upper Energy", "Psychic Energy"]);
        pos.discard[0].extend(vec![card("Water Energy"); n]);
        let mut g = pos.game();
        let deck_len = g.deck_len();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), n as u16 * 20);
        for _ in 0..n {
            assert_eq!(g.legal_actions(), [choose("Water Energy")]);
            g.act(choose("Water Energy"));
        }
        if n > 0 {
            g.shuffle();
        }
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.deck_len(), deck_len + n as u8);
        assert_eq!(g.discard(), ids(&["Neo Upper Energy", "Psychic Energy"]));
    }
    let mut g = snorunt_prized(kyogre(), mon("Mega Greninja ex", &[])).game();
    g.act(ATTACK_1);
    g.act(choose("Psychic Energy"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.energy(0), [id("Water Energy")]);
}

#[test]
fn lapras_counts_units_and_distributes_any_energy_from_only_the_first_twenty() {
    let mut pos = snorunt_prized(
        pmon("SCR 32", &["Water Energy", "Grass Energy"]),
        mon("Mega Greninja ex", &[]),
    );
    pos.board[1] = mon("Meganium", &[]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    pos.board[0] = pmon(
        "SCR 32",
        &["Water Energy", "Psychic Energy", "Metal Energy"],
    );
    let mut top = vec![card("Snorunt"); 21];
    top[0] = card("Mist Energy");
    top[19] = card("Metal Energy");
    top[20] = card("Grass Energy");
    pos.deck[0] = top;
    for distribute in [false, true] {
        let mut g = pos.game();
        let len = g.deck_len();
        g.act(ATTACK_1);
        assert_eq!(g.view().own_revealed.len(), 20);
        assert!(!g.legal(choose("Snorunt")) && !g.legal(choose("Grass Energy")));
        if distribute {
            g.act(choose("Mist Energy"));
            g.act(target(1));
            g.act(choose("Metal Energy"));
            g.act(target(0));
            assert_eq!(g.energy(1), [id("Mist Energy")]);
            assert_eq!(g.energy(0).len(), 4);
        }
        g.act(Action::Done);
        g.shuffle();
        assert_eq!(g.deck_len(), len - if distribute { 2 } else { 0 });
        assert!(g.discard().is_empty());
    }
}

#[test]
fn ninja_spinner_adds_damage_only_for_one_returned_water_providing_energy() {
    let energy = ["Water Energy", "Neo Upper Energy", "Psychic Energy"];
    let pos = snorunt_prized(
        mon("Mega Greninja ex", &energy),
        mon("Mega Greninja ex", &[]),
    );
    for returned in [None, Some("Water Energy"), Some("Neo Upper Energy")] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(!g.legal(choose("Psychic Energy")));
        if let Some(name) = returned {
            g.act(choose(name));
            assert_eq!(g.hand(), [id(name)]);
            assert_eq!(g.energy(0).len(), 2);
            assert_eq!(g.damage(OPP), 200);
        } else {
            g.act(Action::Done);
            assert!(g.hand().is_empty());
            assert_eq!(g.damage(OPP), 120);
        }
    }
}

#[test]
fn finizen_aqua_slash_locks_itself_for_the_next_own_turn_only() {
    let mut pos = Position::vs(
        pmon("TWM 59", &["Water Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("TWM 59", &[]);
    pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    g.act(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

fn goldeen(energy: &[&str]) -> SettledBoardSlot<'static> {
    pmon("TWM 44", energy)
}

#[test]
fn seaking_evolves_from_either_goldeen_printing() {
    assert_ne!(pid("PBL", "13"), pid("TWM", "44"));
    for printing in ["PBL 13", "TWM 44"] {
        let mut pos = Position::vs(pmon(printing, &[]), mon("Mega Kangaskhan ex", &[]));
        pos.hand[0] = vec![printed("PRE 21")];
        pos.game().act(evolve_def(pid("PRE", "21"), 0));
    }
}

/// Goldeen (TWM 44) Whirlpool: 10, then heads discards a chosen Energy from the Active.
#[test]
fn goldeen_whirlpool_hits_for_ten_then_heads_discards_one_energy_from_the_defender() {
    for heads in [false, true] {
        let mut pos = Position::vs(
            goldeen(&["Water Energy"; 2]),
            mon("Mega Kangaskhan ex", &["Lightning Energy", "Water Energy"]),
        );
        pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &["Lightning Energy", "Water Energy"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 10);
        g.flip(heads);
        if heads {
            assert!(g.legal(choose("Lightning Energy")) && g.legal(choose("Water Energy")));
            g.act(choose("Lightning Energy"));
        }
        assert_eq!(
            g.energy(OPP),
            if heads {
                ids(&["Water Energy"])
            } else {
                ids(&["Lightning Energy", "Water Energy"])
            }
        );
        assert_eq!(g.energy(OPP_BENCH).len(), 2, "bench untouched");
    }
}

#[test]
fn goldeen_festival_lead_attacks_twice_only_with_festival_grounds() {
    for stadium in [false, true] {
        let mut pos = Position::vs(
            goldeen(&["Water Energy"; 2]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.hand[0] = cards(&["Festival Grounds"]);
        let mut g = pos.game();
        if stadium {
            g.act(play("Festival Grounds"));
        }
        g.act(ATTACK_0);
        g.flip(false);
        if stadium {
            assert!(g.view().second_attack_only);
            g.act(ATTACK_0);
            g.flip(false);
        }
        assert_eq!(g.damage(OPP), if stadium { 20 } else { 10 });
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

fn palafin_position(energy: &[&str], hand: &[&str]) -> Position<'static> {
    let mut pos = Position::vs(
        pmon("TWM 60", energy).under_printings(["TWM 59"]).dmg(30),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("WHT 35", &[]);
    pos.hand[0] = cards(hand);
    pos.deck[0] = cards(&["Palafin ex"]);
    pos
}

/// Palafin's Zero to Hero: when it moves Active → Bench (Switch or retreat), its owner may
/// swap in Palafin ex from the deck, keeping damage, evolution stack and attachments.
#[test]
fn palafin_zero_to_hero_swaps_in_palafin_ex_keeping_the_slot_on_switch_and_retreat() {
    for by_retreat in [false, true] {
        let hand: &[&str] = if by_retreat { &[] } else { &["Switch"] };
        let mut g = palafin_position(&["Water Energy"; 2], hand).game();
        let deck_len = g.deck_len();
        if by_retreat {
            g.act(retreat(1));
        } else {
            g.act(play("Switch"));
            g.act(target(1));
        }
        assert_eq!(
            (g.slot_def(0), g.slot_def(1)),
            (Some(pid("WHT", "35")), Some(pid("TWM", "60")))
        );
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(1));
        g.act(choose("Palafin ex"));
        g.settle();
        let bench = g.slot(1);
        assert_eq!((bench.root_def, bench.damage), (Some(id("Palafin ex")), 30));
        assert_eq!(bench.under_evolutions, [pid("TWM", "59")]);
        assert_eq!(bench.attached_energy.len(), if by_retreat { 1 } else { 2 });
        assert_eq!(g.deck_len(), deck_len);
        assert!(!g.discard().contains(&pid("TWM", "60")));
    }
}

#[test]
fn palafin_zero_to_hero_is_optional_and_palafin_ex_never_enters_from_hand() {
    let mut g = palafin_position(&["Water Energy"], &["Switch"]).game();
    g.act(play("Switch"));
    g.act(target(1));
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    g.act(count(0));
    assert_eq!(g.slot_def(1), Some(pid("TWM", "60")));
    assert_eq!(g.view().phase, Phase::Main);
    let mut pos = Position::vs(pmon("TWM 59", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.hand[0] = vec![card("Palafin ex"), printed("TWM 60")];
    let g = pos.game();
    let ex = id("Palafin ex");
    assert!(g.legal(evolve_def(pid("TWM", "60"), 0)));
    assert!(!g.legal_actions().iter().any(|a| matches!(
        a,
        Action::Evolve { def_id, .. } | Action::PlayBasicToBench { def_id } if *def_id == ex
    )));
}

#[test]
fn palafin_ex_giga_impact_hits_for_250_and_skips_the_next_own_attack() {
    let mut g = Position::vs(
        mon("Palafin ex", &["Water Energy"]).under(&["Finizen"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 250);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn seel_deals_printed_damage() {
    for (attack, damage) in [(ATTACK_0, 10), (ATTACK_1, 30)] {
        let mut g = Position::vs(
            pmon("POR 18", &["Water Energy"; 2]),
            mon("Mega Audino ex", &[]),
        )
        .game();
        g.act(attack);
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn regice_ex_ice_prison_counts_energy_units_with_wild_growth() {
    let mut pos = Position::vs(
        pmon(
            "ASC 48",
            &["Water Energy", "Grass Energy", "Psychic Energy"],
        ),
        mon("Mega Audino ex", &[]),
    );
    pos.board[1] = mon("Meganium", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.act(choose("Grass Energy"));
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.energy(0), ids(&["Water Energy", "Psychic Energy"]));
    assert_eq!(g.conditions(OPP) & COND_PARALYZED, COND_PARALYZED);
}

fn froslass(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Froslass", energy).under(&["Snorunt"])
}

#[test]
fn froslass_checkup_counters_hit_every_ability_holder_except_froslass() {
    let mut pos = Position::vs(froslass(&[]), mon("Fezandipiti ex", &[]));
    pos.run_seed = 23;
    pos.board[OWN_BENCH] = mon("Munkidori", &[]); // activated Ability
    pos.board[OWN_BENCH + 1] = mon("Psyduck", &[]); // passive Ability
    pos.board[OWN_BENCH + 2] = mon("Rellor", &[]); // no Ability
    pos.board[OPP_BENCH] = pmon("MEG 54", &[]); // Abra without an Ability
    pos.board[OPP_BENCH + 1] = pmon("TWM 80", &[]); // Abra with an Ability
    pos.board[OPP_BENCH + 2] = mon("Snorunt", &[]);
    let expect = |g: &Game, per: u16| {
        assert_eq!(g.damage(0), 0, "Froslass never counts itself");
        for (slot, has_ability) in [
            (OWN_BENCH, true),
            (OWN_BENCH + 1, true),
            (OWN_BENCH + 2, false),
            (OPP, true),
            (OPP_BENCH, false),
            (OPP_BENCH + 1, true),
            (OPP_BENCH + 2, false),
        ] {
            assert_eq!(
                g.damage(slot),
                if has_ability { 10 * per } else { 0 },
                "slot {slot}"
            );
        }
    };
    let mut g = pos.game();
    g.act(Action::EndTurn);
    expect(&g, 1);
    pos.board[OWN_BENCH + 3] = froslass(&[]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    expect(&g, 2);
    assert_eq!(g.damage(OWN_BENCH + 3), 0);
}

#[test]
fn froslass_evolves_from_snorunt_and_needs_water_plus_one_for_60() {
    let mut pos = Position::vs(mon("Snorunt", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["Froslass"]);
    let mut g = pos.game();
    g.act(evolve("Froslass", 0));
    assert_eq!(g.slot(0).under_evolutions, [id("Snorunt")]);
    assert!(
        !Position::vs(froslass(&["Water Energy"]), pmon("JTG 70", &[]))
            .game()
            .legal(ATTACK_0)
    );
    let mut g = Position::vs(
        froslass(&["Water Energy", "Psychic Energy"]),
        pmon("JTG 70", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}
