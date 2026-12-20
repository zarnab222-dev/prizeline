//! Dragon and Colorless Pokemon behavior.

use crate::test_harness::*;

#[test]
fn wooloo_may_discard_the_stadium_after_damage() {
    let pos = Position::vs(
        mon("Wooloo", &["Psychic Energy"; 2]),
        mon("Genesect ex", &[]),
    );
    // No Stadium: no choice is offered.
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().active_seat, Seat::P1);

    let mut pos = pos;
    pos.stadium = Some((card("Risky Ruins"), Seat::P0));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    let mut kept = g.fork();
    kept.act(count(0));
    assert_eq!(kept.view().stadium, Some((id("Risky Ruins"), Seat::P0)));
    assert_eq!(kept.view().active_seat, Seat::P1);

    g.act(count(1));
    assert_eq!(g.view().stadium, None);
    assert_eq!(g.discard(), [id("Risky Ruins")]);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn raging_bolt_ex_burst_roar_discards_whole_hand_then_draws_six() {
    let mut pos = Position::vs(
        mon("Raging Bolt ex", &["Lightning Energy"]),
        mon("Passimian", &[]),
    );
    pos.filler = card("Fighting Energy");
    let hand = ["Passimian", "Grass Energy", "Naveen"];
    pos.hand[0] = cards(&hand);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    // Every hand card must be discarded: `Done` is never offered mid-discard.
    while g.state.phase() == Phase::AwaitPrompt {
        assert!(!g.legal(Action::Done), "discarding the hand is mandatory");
        g.act(g.legal_actions()[0]);
    }
    assert_eq!(
        (g.view().phase, g.view().active_seat),
        (Phase::Main, Seat::P1)
    );
    assert_eq!(sorted(g.discard()), ids(&hand));
    assert_eq!(g.hand().len(), 6);
    assert_eq!(g.deck_len(), deck_before - 6);
    assert_eq!(g.damage(OPP), 0, "Burst Roar does no damage");

    // Empty-hand Burst Roar skips the discard prompt and still draws 6.
    pos.hand[0].clear();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        (g.view().phase, g.view().active_seat),
        (Phase::Main, Seat::P1)
    );
    assert_eq!(g.hand().len(), 6);
    assert!(g.discard().is_empty());
}

/// Two Basic Energy on the Active and one on the Bench: discarding all three does
/// 210; declining discards nothing and does no damage.
#[test]
fn raging_bolt_ex_bellowing_thunder_scales_with_board_energy_discarded() {
    let energy = ["Lightning Energy", "Fighting Energy"];
    let mut pos = Position::vs(mon("Raging Bolt ex", &energy), mon("Raging Bolt ex", &[]));
    pos.board[1] = mon("Passimian", &["Fighting Energy"]);
    for discard_all in [true, false] {
        let mut g = pos.game();
        g.act(ATTACK_1);
        while g.state.phase() == Phase::AwaitPrompt {
            let pick = g.legal_actions().into_iter().find(|&a| a != Action::Done);
            g.act(if discard_all {
                pick.unwrap()
            } else {
                Action::Done
            });
        }
        assert_eq!(g.view().active_seat, Seat::P1);
        if discard_all {
            assert_eq!(g.damage(OPP), 210);
            assert!(g.energy(0).is_empty() && g.energy(1).is_empty());
            assert_eq!(
                sorted(g.discard()),
                ids(&["Lightning Energy", "Fighting Energy", "Fighting Energy"])
            );
        } else {
            assert_eq!(g.damage(OPP), 0);
            assert_eq!(g.energy(0), ids(&energy));
            assert_eq!(g.energy(1), [id("Fighting Energy")]);
            assert!(g.discard().is_empty());
        }
    }
}

/// Turn-3 P0 Main with a benched Dratini against Mega Kangaskhan ex; each seat holds six
/// Water Energy prizes and its unlisted cards in the Lost Zone.
fn with_dratini(active: SettledBoardSlot<'static>, bench_energy: &[&str]) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Dratini", bench_energy);
    pos.filler = card("Water Energy");
    pos.pad = Pad::Lost;
    pos.prizes = [vec![pos.filler; 6], vec![pos.filler; 6]];
    pos
}

#[test]
fn tadbulb_dratini_zekrom_deino_snover_electrike_attacks_resolve_against_a_neutral_defender() {
    let lw = ["Lightning Energy", "Water Energy"];
    for (printing, base, energy, attack_idx, damage) in [
        ("JTG 52", None, &lw[..], 0, 30),
        ("ASC 150", None, &lw, 0, 30),
        ("ASC 151", Some("Dratini"), &lw, 0, 60),
        ("30C 56", None, &lw, 0, 50),
        (
            "30C 56",
            None,
            &["Lightning Energy", "Water Energy", "Water Energy"],
            1,
            80,
        ),
        (
            "30C 56",
            None,
            &["Lightning Energy", "Water Energy", "Fire Energy"],
            1,
            160,
        ),
        ("SSP 117", None, &["Darkness Energy", "Water Energy"], 1, 20),
        (
            "SSP 118",
            Some("Deino"),
            &["Darkness Energy", "Water Energy", "Water Energy"],
            1,
            60,
        ),
        ("MEG 35", None, &["Water Energy"], 0, 10),
        ("MEG 35", None, &["Water Energy"; 2], 1, 30),
        ("PBL 23", None, &["Lightning Energy"; 2], 1, 30),
    ] {
        let active = pmon(printing, energy).under(base.as_slice());
        let mut pos = with_dratini(active, &["Fire Energy"]);
        pos.deck[1] = cards(&["Water Energy"]);
        let mut g = pos.game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), damage, "{printing} attack {attack_idx}");
        assert_eq!(g.damage(0), 0);
    }
}

#[test]
fn collect_draws_one_and_stomp_off_discards_only_the_available_opposing_top_cards() {
    let top = ["Snover", "Dratini", "Zekrom", "Darkness Energy"];
    let mut pos = with_dratini(pmon("PBL 23", &["Lightning Energy"]), &[]);
    pos.deck = [cards(&top), cards(&top)];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand(), [id("Snover")]);
    assert_eq!(g.deck_len(), 3);

    for (name, base, mill) in [("Deino", None, 1), ("Zweilous", Some("Deino"), 2)] {
        for len in 0..=top.len() {
            let active = mon(name, &["Darkness Energy"]).under(base.as_slice());
            let mut pos = with_dratini(active, &[]);
            pos.deck = [cards(&top), cards(&top[..len])];
            let mut g = pos.game();
            g.act(ATTACK_0);
            assert_eq!(sorted(g.view().opp_discard), ids(&top[..len.min(mill)]));
            assert_eq!(g.deck_len(), 4);
            assert_eq!(g.damage(OPP), 0);
        }
    }
}

#[test]
fn evolutionary_guidance_requires_an_energized_host_and_a_nonempty_deck() {
    let deck = ["Zweilous", "Snover", "Water Energy"];
    let dragonair = |energy: &[&str]| mon("Dragonair", energy).under(&["Dratini"]);
    let mut empty_host = with_dratini(dragonair(&[]), &["Water Energy"]);
    empty_host.deck[0] = cards(&deck);
    assert!(!empty_host.game().legal(ability(0)));
    assert!(
        !with_dratini(dragonair(&["Water Energy"]), &["Water Energy"])
            .game()
            .legal(ability(0))
    );
    for take in [true, false] {
        let mut pos = with_dratini(dragonair(&["Water Energy"]), &[]);
        pos.deck[0] = cards(&deck);
        let mut g = pos.game();
        g.act(ability(0));
        assert_eq!(g.legal_actions().len(), 2);
        assert!(g.legal(Action::Done) && g.legal(choose("Zweilous")));
        g.act(if take {
            choose("Zweilous")
        } else {
            Action::Done
        });
        assert_eq!(g.state.phase(), Phase::AwaitChance);
        g.shuffle();
        assert_eq!(g.hand().len(), usize::from(take));
        if take {
            assert_eq!(g.opp_view().opp_revealed_hand, [id("Zweilous")]);
        }
        assert!(!g.legal(ability(0)));
    }
}

fn vs_dhelmise(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, pmon("JTG 70", &[]));
    pos.run_seed = 17;
    pos
}

#[test]
fn hoothoot_deals_ten_per_heads_over_three_coins() {
    for (coins, expected) in [
        ([1, 1, 1], 30),
        ([1, 0, 1], 20),
        ([0, 0, 1], 10),
        ([0, 0, 0], 0),
    ] {
        let mut g = vs_dhelmise(mon("Hoothoot", &["Psychic Energy"])).game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "{coins:?}");
    }
}

#[test]
fn noctowl_searches_two_trainers_only_with_a_tera_creature_in_play() {
    let noctowl = |tera_on_bench: bool| {
        let mut pos = vs_dhelmise(mon("Hoothoot", &[]));
        if tera_on_bench {
            pos.board[1] = mon("Cornerstone Mask Ogerpon ex", &[]);
        }
        pos.hand[0] = vec![printed("SCR 115")];
        pos.deck[0] = vec![
            card("Tera Orb"),
            printed("PBL 36"),
            card("Ultra Ball"),
            card("Fire Energy"),
            card("Hassel"),
        ];
        pos
    };
    // No friendly Tera creature: the trigger never offers itself.
    let mut g = noctowl(false).game();
    g.act(evolve_def(pid("SCR", "115"), 0));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(pid("SCR", "115")));

    // An opposing Tera creature does not satisfy "your" Tera condition.
    let mut pos = noctowl(false);
    pos.board[OPP] = mon("Cornerstone Mask Ogerpon ex", &[]);
    pos.board[1] = pmon("PBL 36", &[]);
    let mut g = pos.game();
    g.act(evolve_def(pid("SCR", "115"), 0));
    assert_eq!(g.view().phase, Phase::Main);

    // Declining keeps the deck untouched.
    let mut g = noctowl(true).game();
    let deck_before = g.deck_len();
    g.act(evolve_def(pid("SCR", "115"), 0));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(0));
    assert_eq!(g.resolve(&[]), 0);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck_before);

    // Accepting: restricted search (Done allowed at once), Trainers only, at most two.
    let mut g = noctowl(true).game();
    g.act(evolve_def(pid("SCR", "115"), 0));
    g.act(count(1));
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose_def(pid("PBL", "36"))) && !g.legal(choose("Fire Energy")));
    g.act(choose("Tera Orb"));
    g.act(choose("Hassel"));
    assert_eq!(g.resolve(&[]), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Tera Orb", "Hassel"]));
    assert_eq!(g.deck_len(), deck_before - 2);
    assert_eq!(sorted(g.revealed()), ids(&["Tera Orb", "Hassel"]));

    // Finding nothing still shuffles: the deck was searched.
    let mut g = noctowl(true).game();
    g.act(evolve_def(pid("SCR", "115"), 0));
    g.act(count(1));
    g.act(Action::Done);
    assert_eq!(g.resolve(&[]), 1);
    assert!(g.hand().is_empty());
}

#[test]
fn noctowl_trigger_is_skipped_on_an_empty_deck_and_speed_wing_hits_for_sixty() {
    let mut pos = vs_dhelmise(mon("Hoothoot", &[]));
    pos.board[1] = mon("Cornerstone Mask Ogerpon ex", &[]);
    pos.hand[0] = vec![printed("SCR 115")];
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    assert_eq!(g.deck_len(), 0);
    g.act(evolve_def(pid("SCR", "115"), 0));
    assert_eq!(g.view().phase, Phase::Main);

    let noctowl = pmon("SCR 115", &["Psychic Energy"; 2]).under(&["Hoothoot"]);
    let mut g = vs_dhelmise(noctowl).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn eevee_takes_up_to_three_basic_energy_of_distinct_types() {
    let mut pos = vs_dhelmise(pmon("SFA 50", &["Psychic Energy"]));
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Fire Energy",
        "Water Energy",
        "Enriching Energy",
        "Grass Energy",
        "Lightning Energy",
        "Litwick",
    ]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done), "restricted search may find nothing");
    assert!(!g.legal(choose("Enriching Energy")), "Special Energy");
    assert!(!g.legal(choose_def(pid("PBL", "36"))));
    g.act(choose("Fire Energy"));
    assert!(!g.legal(choose("Fire Energy")), "types must differ");
    g.act(choose("Water Energy"));
    g.act(choose("Grass Energy"));
    assert_eq!(g.resolve(&[]), 1);
    let found = ids(&["Fire Energy", "Water Energy", "Grass Energy"]);
    assert_eq!(sorted(g.hand()), found);
    assert_eq!(g.deck_len(), deck_before - 3);
    assert_eq!(sorted(g.revealed()), found);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn eevee_search_on_an_empty_deck_neither_prompts_nor_shuffles_and_headbutt_hits() {
    let mut pos = vs_dhelmise(pmon("SFA 50", &["Psychic Energy"; 2]));
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    assert_eq!(g.deck_len(), 0);
    g.act(ATTACK_0);
    assert_eq!(g.resolve(&[]), 0);
    assert_eq!(g.damage(OPP), 0);
    assert_ne!(
        g.view().active_seat,
        Seat::P0,
        "turn passed without a prompt"
    );
    let mut g = vs_dhelmise(pmon("SFA 50", &["Psychic Energy"; 2])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn cinccino_counts_energy_units_and_its_coin_prevents_only_damage() {
    let mut pos = Position::vs(
        pmon("JTG 125", &["Ignition Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.hand[0] = vec![printed("CRI 119")];
    let mut g = pos.game();
    g.act(evolve("Cinccino ex", 0));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    let cinccino = mon("Cinccino ex", &[]).under(&["Minccino"]);
    let pos = Position::vs(mon("Munkidori", &["Psychic Energy"; 2]), cinccino);
    for heads in [true, false] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), if heads { 0 } else { 60 });
        assert_eq!(g.conditions(OPP), COND_CONFUSED);
    }
}

#[test]
fn slakoth_heals_and_locks_its_own_retreat_until_after_the_next_own_turn() {
    for initial_damage in [0u16, 50, 80] {
        let slakoth = mon("Slakoth", &["Water Energy"; 2])
            .tools(&["Hero's Cape"])
            .dmg(initial_damage);
        let mut pos = Position::vs(slakoth, mon("Heatran", &[]));
        pos.board[1] = mon("Smoochum", &[]);
        pos.hand[0] = cards(&["Vigoroth", "Slaking ex"]);
        let mut g = pos.game();
        assert!(g.legal(retreat(1)));
        g.act(ATTACK_0);
        assert_eq!(g.damage(0), initial_damage.saturating_sub(60));
        assert_eq!(g.damage(OPP), 0);
        g.act(Action::EndTurn);
        assert!(!g.legal(retreat(1)));
        let mut evolved = g.fork();
        assert!(!evolved.legal(evolve("Slaking ex", 0)));
        evolved.act(evolve("Vigoroth", 0));
        assert!(evolved.legal(retreat(1)));
        g.act(Action::EndTurn);
        g.act(Action::EndTurn);
        assert!(g.legal(retreat(1)));
    }
}

#[test]
fn slaking_checks_the_opponents_entire_board_and_discards_one_chosen_energy() {
    let vigoroth = mon("Vigoroth", &["Metal Energy", "Water Energy"]).under(&["Slakoth"]);
    let mut pos = Position::vs(vigoroth, mon("Kyurem", &[]));
    pos.board[1] = mon("Cinccino ex", &[]);
    pos.hand[0] = vec![printed("SSP 227")];
    let evolved = |pos: &Position| {
        let mut g = pos.game();
        g.act(evolve("Slaking ex", 0));
        g
    };
    assert!(!evolved(&pos).legal(ATTACK_0));
    pos.stadium = Some((card("Team Rocket's Watchtower"), Seat::P1));
    assert!(
        evolved(&pos).legal(ATTACK_0),
        "suppressing Born to Slack lifts the restriction"
    );
    pos.stadium = None;
    pos.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
    assert!(evolved(&pos).legal(ATTACK_0));
    pos.board.swap(OPP, OPP_BENCH);
    let mut g = evolved(&pos);
    g.act(ATTACK_0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Metal Energy"));
    assert_eq!(g.damage(OPP), 280);
    assert_eq!(g.energy(0), [id("Water Energy")]);
    assert_eq!(g.discard(), [id("Metal Energy")]);
}

#[test]
fn kyurem_requires_the_right_discard_or_full_cost_and_hits_distinct_targets() {
    let full = [
        "Water Energy",
        "Water Energy",
        "Metal Energy",
        "Metal Energy",
        "Fire Energy",
    ];
    let mut pos = Position::vs(mon("Kyurem", &full[..1]), mon("Mega Kangaskhan ex", &[]));
    pos.discard[0] = cards(&["Colress's Tenacity"]);
    pos.hand[1] = cards(&["Colress's Tenacity"]);
    pos.discard[1] = cards(&["Boss's Orders"]);
    assert!(!pos.game().legal(ATTACK_0));
    pos.discard[1].push(printed("SFA 87"));
    pos.board[0] = mon("Kyurem", &[]);
    assert!(!pos.game().legal(ATTACK_0));
    pos.board[0] = mon("Kyurem", &full[..1]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 110);
    assert!(g.energy(0).is_empty());

    pos.discard[1].clear();
    pos.board[0] = mon("Kyurem", &full[..4]);
    assert!(!pos.game().legal(ATTACK_0));
    pos.board[0] = mon(
        "Kyurem",
        &[
            "Water Energy",
            "Water Energy",
            "Water Energy",
            "Water Energy",
            "Metal Energy",
        ],
    );
    assert!(!pos.game().legal(ATTACK_0));
    pos.board[0] = mon("Kyurem", &full);
    pos.board[OPP_BENCH] = mon("Heatran", &[]);
    pos.board[OPP_BENCH + 1] = mon("Dragapult ex", &[]);
    pos.board[OPP_BENCH + 2] = mon("Kyurem", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    for slot in [OPP_BENCH, OPP_BENCH + 1] {
        g.act(target(slot));
        assert!(!g.legal(target(slot)) && !g.legal(Action::Done));
    }
    g.act(target(OPP));
    assert_eq!((g.damage(OPP), g.damage(OPP_BENCH)), (110, 110));
    assert_eq!(g.damage(OPP_BENCH + 1), 0, "Tera Bench protection");
    assert_eq!(g.damage(OPP_BENCH + 2), 0, "unchosen");
    assert_eq!(g.damage(0), 0, "benched Heatran cannot burn the attacker");
    assert!(g.energy(0).is_empty());
    assert_eq!(g.discard().len(), 1 + full.len());
}

#[test]
fn dudunsparce_evolves_from_either_dunsparce_printing() {
    assert_ne!(pid("JTG", "120"), pid("TEF", "128"));
    for basic in ["JTG 120", "TEF 128"] {
        for evolution in ["Dudunsparce", "Dudunsparce ex"] {
            let mut pos = Position::vs(pmon(basic, &[]), mon("Munkidori", &[]));
            pos.hand[0] = cards(&[evolution]);
            let mut g = pos.game();
            g.act(evolve(evolution, 0));
            assert_eq!(
                g.slot_def(0),
                Some(id(evolution)),
                "{evolution} from {basic}"
            );
        }
    }
}

/// Dig (TEF 128): heads shields the attacker from damage for exactly one opposing turn.
#[test]
fn dunsparce_dig_heads_shields_for_one_opposing_turn_only() {
    let pos = Position::vs(
        pmon("TEF 128", &["Fire Energy"; 2]),
        pmon("TEF 128", &["Fire Energy"]),
    );
    for (heads, received) in [(false, 10), (true, 0)] {
        let mut g = pos.game();
        g.act(ATTACK_1);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 30);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), received);
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(0), received + 10);
    }
}

#[test]
fn dunsparce_dig_heads_also_prevents_the_attacks_special_condition() {
    let mut g = Position::vs(
        pmon("TEF 128", &["Psychic Energy"; 2]),
        mon("Munkidori", &["Psychic Energy"; 2]),
    )
    .game();
    g.act(ATTACK_1);
    g.flip(true);
    g.act_p1(ATTACK_0);
    assert_eq!(
        (g.slot_def(0), g.damage(0), g.conditions(0)),
        (Some(pid("TEF", "128")), 0, 0)
    );
}

/// Dudunsparce ex's first attack does 60 per opposing Rule Box Pokemon (Bench included);
/// Legacy Energy on the KO'd Pokemon takes one Prize off the award.
#[test]
fn dudunsparce_ex_counts_benched_ex_and_legacy_energy_cuts_the_prize() {
    for (benched, legacy, prizes_left) in [
        ("Munkidori", false, 6),
        ("Fezandipiti ex", false, 5),
        ("Fezandipiti ex", true, 6),
    ] {
        let energy: &[&str] = if legacy { &["Legacy Energy"] } else { &[] };
        let mut pos = Position::vs(
            mon("Dudunsparce ex", &["Fire Energy"]),
            pmon("TEF 128", energy),
        );
        pos.board[OPP + 1] = mon(benched, &[]);
        pos.deck[0] = cards(&["Munkidori"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        let v = g.view();
        assert_eq!(
            v.opp_discard.contains(&pid("TEF", "128")),
            benched != "Munkidori",
            "{benched} {legacy}"
        );
        assert_eq!(v.own_prizes_len, prizes_left, "{benched} {legacy}");
    }
}

#[test]
fn dudunsparce_ex_second_attack_ignores_defender_damage_reduction() {
    let mut pos = Position::vs(
        mon("Dudunsparce ex", &["Fire Energy"; 3]),
        mon("Fezandipiti ex", &[]),
    );
    pos.effects = vec![effect(
        EffectKind::ReduceDamageTakenHost,
        Seat::P1,
        Some(OPP),
        30,
    )];
    pos.deck[0] = cards(&["Munkidori"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn neo_upper_energy_recomputes_its_provision_when_the_host_evolves_to_stage_2() {
    let mut pos = Position::vs(
        mon("Drakloak", &["Neo Upper Energy"]).under(&["Dreepy"]),
        mon("Munkidori", &[]),
    );
    pos.hand[0] = cards(&["Dragapult ex"]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_0));
    g.act(evolve("Dragapult ex", 0));
    assert!(g.legal(ATTACK_1));
    assert_eq!(g.energy(0), [id("Neo Upper Energy")]);
}

// Eevee box and Mega Lopunny / Abomasnow / Zygarde, mostly against Mega Abomasnow ex.

fn abomasnow(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Abomasnow ex", energy).under(&["Snover"])
}

fn vs_abomasnow(active: SettledBoardSlot<'static>) -> Position<'static> {
    Position::vs(active, abomasnow(&[]))
}

fn eeveelution(name: &str, energy: &[&str]) -> SettledBoardSlot<'static> {
    mon(name, energy).under_card(printed("SSP 143"))
}

fn lopunny(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Lopunny ex", energy).under_card(printed("MEG 107"))
}

/// Boosted Evolution (SSP 143) lets an Active Eevee evolve on the first turn or the turn it
/// entered; Benched copies and the SFA 50 Eevee keep normal timing.
#[test]
fn eevee_boosted_evolution_ignores_timing_only_while_active() {
    let (new, old) = (printed("SSP 143"), printed("SFA 50"));
    for (turn, root, active, fresh, legal) in [
        (3, new, true, true, true),
        (3, new, false, true, false),
        (3, old, true, true, false),
        (1, new, true, true, true),
        (1, old, true, true, false),
        (3, new, false, false, true),
    ] {
        let body = slot_card(root, &[]).entered(if fresh { turn } else { 1 });
        let (mut pos, at) = if active {
            (vs_abomasnow(body), 0)
        } else {
            let mut pos = vs_abomasnow(pmon("MEG 107", &[]));
            pos.board[1] = body;
            (pos, 1)
        };
        pos.turn = turn;
        pos.hand[0] = cards(&["Flareon ex"]);
        assert_eq!(
            pos.game().legal(evolve("Flareon ex", at)),
            legal,
            "turn {turn}, {root:?}, active {active}"
        );
    }
}

#[test]
fn eevee_reckless_charge_hits_for_thirty_and_ten_to_itself() {
    let mut g = vs_abomasnow(pmon("SSP 143", &["Psychic Energy"; 2])).game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (30, 10));
}

fn haunter_from_eevee(defs: &mut [prizeline_core::CardDef]) {
    let eevee_species = defs[usize::from(printed("SFA 50").0.0)].species_id;
    defs[usize::from(printed("PFL 55").0.0)].evolves_from_species = Some(eevee_species);
}

/// Eevee ex's Rainbow DNA accepts every ex evolving from Eevee (normal timing), but no
/// non-ex one; plain Eevee accepts both (a synthetic Haunter-from-Eevee stands in).
#[test]
fn eevee_ex_rainbow_dna_admits_every_ex_from_eevee_with_normal_timing() {
    let non_ex = printed("PFL 55");
    let evolutions = [
        card("Flareon ex"),
        card("Leafeon ex"),
        card("Sylveon ex"),
        non_ex,
    ];
    for (turn, fresh) in [(3, false), (3, true), (1, false)] {
        let mut pos = vs_abomasnow(pmon("SFA 50", &[]));
        pos.board[1] = mon("Eevee ex", &[]).entered(if fresh { turn } else { 1 });
        pos.turn = turn;
        pos.hand[0] = evolutions.to_vec();
        pos.patch_defs = Some(haunter_from_eevee);
        let g = pos.game();
        let timing_ok = turn > 2 && !fresh;
        for evo in evolutions {
            let onto = |slot| Action::Evolve {
                def_id: evo.0,
                slot,
            };
            assert_eq!(g.legal(onto(0)), turn > 2, "{evo:?} onto Eevee");
            assert_eq!(
                g.legal(onto(1)),
                timing_ok && evo != non_ex,
                "{evo:?} onto Eevee ex, turn {turn}, fresh {fresh}"
            );
        }
        if timing_ok {
            let mut g = g;
            g.act(evolve("Sylveon ex", 1));
            assert_eq!(g.slot(1).root_def, Some(id("Sylveon ex")));
            assert_eq!(g.slot(1).under_evolutions, [id("Eevee ex")]);
        }
    }
}

#[test]
fn eevee_ex_coruscating_quartz_needs_fire_water_and_lightning() {
    for (third, legal) in [("Lightning Energy", true), ("Psychic Energy", false)] {
        let mut g = vs_abomasnow(mon("Eevee ex", &["Fire Energy", "Water Energy", third])).game();
        assert_eq!(g.legal(ATTACK_0), legal);
        if legal {
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), 200);
        }
    }
}

#[test]
fn flareon_ex_burning_charge_puts_up_to_two_basic_energy_on_one_chosen_creature() {
    let mut pos = vs_abomasnow(eeveelution(
        "Flareon ex",
        &["Fire Energy", "Psychic Energy"],
    ));
    pos.board[1] = pmon("SFA 50", &[]);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Buddy-Buddy Poffin"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert!(g.legal(target(0)) && g.legal(target(1)));
    g.act(target(1));
    g.settle();
    assert_eq!(g.energy(1), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Psychic Energy"]));
}

#[test]
fn flareon_ex_carnelian_locks_the_attacker_through_its_next_turn_only() {
    let mut g = vs_abomasnow(eeveelution(
        "Flareon ex",
        &["Fire Energy", "Water Energy", "Lightning Energy"],
    ))
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
}

#[test]
fn leafeon_ex_verdant_storm_counts_energy_across_the_whole_opposing_board() {
    for (active, benched, expected) in [(0, 0, 0), (2, 0, 120), (2, 1, 180), (0, 3, 180)] {
        let mut pos = Position::vs(
            eeveelution("Leafeon ex", &["Grass Energy", "Psychic Energy"]),
            abomasnow(&vec!["Water Energy"; active]),
        );
        pos.board[OPP_BENCH] = mon("Snover", &vec!["Water Energy"; benched]);
        // Friendly Energy never counts.
        pos.board[1] = pmon("SFA 50", &vec!["Water Energy"; active]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{active}+{benched}");
    }
}

#[test]
fn leafeon_ex_moss_agate_heals_each_friendly_bench_creature_but_not_the_active() {
    let mut pos = vs_abomasnow(
        eeveelution(
            "Leafeon ex",
            &["Grass Energy", "Fire Energy", "Water Energy"],
        )
        .dmg(100),
    );
    pos.board[1] = mon("Eevee ex", &[]).dmg(150);
    pos.board[2] = pmon("MEG 107", &[]).dmg(30);
    pos.board[OPP_BENCH] = mon("Snover", &[]).dmg(50);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(
        [
            g.damage(OPP),
            g.damage(0),
            g.damage(1),
            g.damage(2),
            g.damage(OPP_BENCH)
        ],
        [230, 100, 50, 0, 50]
    );
}

/// P0 attacks with `attack`; P1's Mega Abomasnow ex answers with Frost Barrier (200).
fn answered_by_frost_barrier(active: SettledBoardSlot<'static>, attack: Action) -> (Game, u16) {
    let mut g = Position::vs(active, abomasnow(&["Water Energy"; 3])).game();
    g.act(attack);
    let dealt = g.damage(OPP);
    g.act_p1(ATTACK_1);
    (g, dealt)
}

#[test]
fn sylveon_ex_magical_charm_cuts_the_defenders_next_attack_by_one_hundred() {
    let (g, dealt) =
        answered_by_frost_barrier(eeveelution("Sylveon ex", &["Psychic Energy"; 3]), ATTACK_0);
    assert_eq!((dealt, g.damage(0)), (160, 100));
}

#[test]
fn buneary_charm_cuts_the_defenders_next_attack_by_twenty_and_skip_hits_ten() {
    let pos = Position::vs(
        pmon("MEG 107", &["Psychic Energy"]),
        pmon("MEG 35", &["Water Energy"; 2]),
    );
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 10);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn buneary_charm_penalty_binds_to_the_defender_not_the_opposing_seat() {
    let mut pos = Position::vs(
        pmon("MEG 107", &["Psychic Energy"]),
        pmon("MEG 35", &["Water Energy"; 3]),
    );
    pos.board[OPP_BENCH] = pmon("MEG 35", &["Water Energy"; 2]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act_p1(retreat(OPP_BENCH));
    while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == Seat::P1 {
        g.act(g.legal_actions()[0]);
    }
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 30);
}

fn angelite(opp_bench: usize) -> Position<'static> {
    let mut pos = vs_abomasnow(eeveelution(
        "Sylveon ex",
        &["Water Energy", "Lightning Energy", "Psychic Energy"],
    ));
    let benched = [
        mon("Snover", &["Water Energy"]),
        pmon("MEG 107", &["Water Energy"]),
        mon("Eevee ex", &["Water Energy"]),
    ];
    for (i, body) in benched.into_iter().take(opp_bench).enumerate() {
        pos.board[OPP_BENCH + i] = body;
    }
    pos
}

#[test]
fn sylveon_ex_angelite_shuffles_two_chosen_benched_creatures_with_attachments_into_their_deck() {
    let mut g = angelite(3).game();
    let deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_1);
    assert!(!g.legal(target(OPP)));
    g.act(target(OPP_BENCH));
    assert!(!g.legal(target(OPP_BENCH)));
    g.act(target(OPP_BENCH + 2));
    g.settle();
    assert_eq!(
        (g.slot_def(OPP_BENCH), g.slot_def(OPP_BENCH + 2)),
        (None, None)
    );
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("MEG", "107")));
    assert_eq!(g.damage(OPP), 0);
    // Two creatures and their two Water Energy went back; P1 then drew one.
    assert_eq!(g.opp_view().own_deck_len, deck_before + 4 - 1);
}

#[test]
fn sylveon_ex_angelite_takes_a_lone_benched_creature_and_whiffs_on_an_empty_bench() {
    for bench in [0, 1] {
        let mut g = angelite(bench).game();
        g.act(ATTACK_1);
        if bench == 1 {
            g.act(target(OPP_BENCH));
            g.settle();
        }
        assert_eq!(g.slot_def(OPP_BENCH), None);
        assert_eq!(g.state.active_seat(), Seat::P1);
    }
}

#[test]
fn sylveon_ex_angelite_is_locked_the_turn_after_any_friendly_use_only() {
    let mut g = angelite(0).game();
    g.act(ATTACK_1);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && !g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
    // Magical Charm on the previous turn does not lock Angelite.
    let mut g = angelite(0).game();
    g.act(ATTACK_0);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
    // A seeded history entry from a different Sylveon ex copy locks it as well.
    let mut pos = angelite(0);
    let mut history = effect(
        EffectKind::AttackHistory,
        Seat::P0,
        None,
        id("Sylveon ex").0,
    );
    (history.expiry_turn, history.extra) = (4, 1);
    pos.effects = vec![history];
    assert!(!pos.game().legal(ATTACK_1));
}

#[test]
fn mega_lopunny_ex_gale_thrust_adds_170_only_after_moving_up_from_the_bench_this_turn() {
    for moved in [false, true] {
        let mut body = lopunny(&["Psychic Energy"]);
        body.moved_to_active_this_turn = moved;
        let mut g = vs_abomasnow(body).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), if moved { 230 } else { 60 });
    }
    // A real retreat sets the flag.
    let mut pos = vs_abomasnow(pmon("MEG 107", &["Psychic Energy"]));
    pos.board[1] = lopunny(&["Psychic Energy"]);
    let mut g = pos.game();
    g.act(retreat(1));
    assert_eq!(g.slot_def(0), Some(id("Mega Lopunny ex")));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
}

#[test]
fn mega_lopunny_ex_spiky_hopper_ignores_effects_on_the_opposing_active() {
    let reduction = effect(EffectKind::ReduceDamageTakenHost, Seat::P1, Some(OPP), 30);
    for (attack, reduced, expected) in [
        (ATTACK_1, false, 160),
        (ATTACK_1, true, 160),
        (ATTACK_0, true, 30),
    ] {
        let mut pos = vs_abomasnow(lopunny(&["Psychic Energy"; 2]));
        pos.effects = if reduced { vec![reduction] } else { vec![] };
        let mut g = pos.game();
        g.act(attack);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn mega_abomasnow_ex_hammer_lanche_mills_six_and_counts_only_basic_water_energy() {
    let w = "Water Energy";
    let p = "Psychic Energy";
    for (deck, expected) in [
        (vec![w, p, w, "Snover", w, p, w], 300),
        (vec![p; 7], 0),
        (vec![w, w], 200),
    ] {
        let mut pos = Position::vs(abomasnow(&[w; 2]), mon("Mega Zygarde ex", &[]));
        if deck.len() < 6 {
            pos.pad = Pad::Discard;
        }
        pos.deck[0] = cards(&deck);
        let mut g = pos.game();
        let (discard_before, deck_before) = (g.discard().len(), g.deck_len());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
        assert_eq!(
            g.discard().len(),
            discard_before + usize::from(deck_before.min(6))
        );
    }
}

#[test]
fn frost_barrier_and_gaia_wave_take_thirty_less_during_the_next_opposing_turn() {
    let (g, dealt) = answered_by_frost_barrier(abomasnow(&["Water Energy"; 3]), ATTACK_1);
    assert_eq!((dealt, g.damage(0)), (200, 170));
    let (g, dealt) =
        answered_by_frost_barrier(mon("Mega Zygarde ex", &["Fighting Energy"; 3]), ATTACK_0);
    assert_eq!((dealt, g.damage(0)), (200, 170));
}

/// Nullifying Zero flips once per opposing creature; Weakness only doubles the Active and
/// Benched Tera Pokemon take no attack damage.
#[test]
fn mega_zygarde_ex_nullifying_zero_flips_per_opposing_creature_with_weakness_only_on_the_active() {
    let mut pos = Position::vs(
        mon("Mega Zygarde ex", &["Fighting Energy"; 5]),
        lopunny(&[]),
    );
    pos.board[OPP_BENCH] = lopunny(&[]);
    pos.board[OPP_BENCH + 1] = mon("Eevee ex", &[]);
    pos.board[OPP_BENCH + 2] = abomasnow(&[]);
    pos.board[OPP_BENCH + 3] = abomasnow(&[]);
    let slots = [OPP, OPP_BENCH, OPP_BENCH + 1, OPP_BENCH + 2, OPP_BENCH + 3];
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.resolve(&[HEADS, HEADS, HEADS, TAILS, HEADS]);
    assert_eq!(slots.map(|s| g.damage(s)), [300, 150, 0, 0, 150]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.resolve(&[TAILS; 5]);
    assert_eq!(slots.map(|s| g.damage(s)), [0; 5]);
}

fn decidueye_game(opp_hand: usize, extra: usize, opp_energy: &[&str]) -> Game {
    let mut energy = vec!["Grass Energy"];
    energy.extend(vec!["Psychic Energy"; extra]);
    let mut pos = Position::vs(
        mon("Decidueye ex", &energy).under(&["Dartrix", "Rowlet"]),
        abomasnow(opp_energy),
    );
    pos.hand[1] = cards(&vec!["Psychic Energy"; opp_hand]);
    pos.game()
}

/// Sniper's Eye ignores Crushing Arrow's Colorless cost only against exactly four cards in hand.
#[test]
fn decidueye_ex_snipers_eye_ignores_colorless_only_against_exactly_four_cards() {
    for (hand, extra, legal) in [
        (4, 0, true),
        (3, 0, false),
        (5, 0, false),
        (3, 3, true),
        (4, 2, true),
    ] {
        assert_eq!(
            decidueye_game(hand, extra, &[]).legal(ATTACK_0),
            legal,
            "hand {hand}, extra {extra}"
        );
    }
}

#[test]
fn decidueye_ex_crushing_arrow_discards_one_energy_from_the_opposing_active() {
    let mut g = decidueye_game(4, 0, &["Water Energy"; 2]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.energy(OPP), [id("Water Energy")]);
    let mut g = decidueye_game(4, 0, &["Water Energy", "Psychic Energy"]);
    g.act(ATTACK_0);
    assert!(g.legal(choose("Water Energy")) && g.legal(choose("Psychic Energy")));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.energy(OPP), [id("Water Energy")]);
    let mut g = decidueye_game(4, 0, &[]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.state.active_seat(), Seat::P1);
}

/// Mega Audino ex + Benched Azurill vs Dhelmise with P0's deck topped by `top`.
fn audino(energy: &[&str], opp_energy: &[&str], top: &[Card]) -> Game {
    let mut pos = Position::vs(mon("Mega Audino ex", energy), pmon("JTG 70", opp_energy));
    pos.board[1] = mon("Azurill", &[]);
    pos.deck[0] = top.to_vec();
    pos.run_seed = 23;
    // Synthetic: a defender that survives Ear Force's largest hit.
    pos.patch_defs = Some(|defs| defs[pid("JTG", "70").0 as usize].hp = 400);
    pos.game()
}

#[test]
fn kaleidowaltz_flips_all_coins_before_one_search_capped_at_two_per_heads() {
    for coins in 0u8..8 {
        let flips = [4, 2, 1].map(|bit| if coins & bit != 0 { HEADS } else { TAILS });
        let heads = flips.iter().filter(|&&f| f == HEADS).count();
        let mut g = audino(&["Psychic Energy"], &[], &[card("Darkness Energy"); 8]);
        g.act(ATTACK_0);
        for flip in flips {
            g.chance(flip);
        }
        if heads == 0 {
            assert_eq!(g.state.phase(), Phase::Main, "0 heads skips the shuffle");
        } else {
            for n in 0..2 * heads {
                assert!(g.legal(Action::Done), "the search minimum is zero");
                assert!(!g.legal(choose("Mega Audino ex")));
                g.act(choose("Darkness Energy"));
                assert!(g.legal(target(1)));
                g.act(target(n % 2));
            }
            g.shuffle();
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
    let mut g = audino(&["Psychic Energy"], &[], &[card("Darkness Energy"); 6]);
    let deck = g.deck_len();
    g.act(ATTACK_0);
    g.resolve(&[HEADS; 3]);
    g.act(choose("Darkness Energy"));
    g.act(target(1));
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.deck_len(), deck - 1);
    assert_eq!(g.energy(1).len(), 1);
}

#[test]
fn ear_force_adds_eighty_per_energy_unit_on_the_opposing_active() {
    let opp: [&[&str]; 3] = [
        &[],
        &["Darkness Energy"],
        &["Darkness Energy", "Fire Energy"],
    ];
    for (energy, expected) in opp.into_iter().zip([20, 100, 180]) {
        let mut g = audino(&["Psychic Energy"; 3], energy, &[]);
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn azurill_attaches_one_energy_card_only_to_a_benched_creature() {
    let mut pos = Position::vs(mon("Azurill", &[]), pmon("JTG 70", &[]));
    pos.deck[0] = cards(&["Enriching Energy", "Ultra Ball", "Dhelmise"]);
    pos.run_seed = 23;
    let mut lone = pos.game();
    let deck = lone.deck_len();
    lone.act(ATTACK_0);
    assert_eq!(lone.state.phase(), Phase::Main);
    assert_eq!(lone.deck_len(), deck);
    assert!(lone.energy(0).is_empty());

    pos.board[1] = mon("Mega Audino ex", &[]);
    pos.board[2] = mon("Azurill", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done));
    for not_energy in ["Ultra Ball", "Dhelmise"] {
        assert!(!g.legal(choose(not_energy)));
    }
    g.act(choose("Enriching Energy"));
    assert_eq!(g.legal_actions(), [target(1), target(2)]);
    g.act(target(2));
    g.shuffle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.energy(2), [id("Enriching Energy")]);
    assert_eq!(g.deck_len(), deck - 1 - 2);
    assert!(g.hand().is_empty(), "a deck attach never draws");
}

fn dragonite(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Dragonite ex", energy).under(&["Dragonair", "Dratini"])
}

#[test]
fn dragonite_switches_once_per_copy_from_either_position() {
    let mut pos = Position::vs(dragonite(&[]), mon("Mega Audino ex", &[]));
    pos.run_seed = 23;
    assert!(!pos.game().legal(ability(0)));
    pos.board[1] = pos.board[0];
    pos.board[2] = mon("Azurill", &[]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(target(2));
    assert_eq!(g.slot_def(0), Some(id("Azurill")));
    assert!(!g.legal(ability(1)));
    g.act(ability(2));
    g.act(target(2));
    assert!(!g.legal(ability(0)));

    let mut g = pos.game();
    g.act(ability(0));
    g.act(target(1));
    assert!(g.legal(ability(0)));
    assert!(!g.legal(ability(1)));
}

#[test]
fn dragonite_discards_two_units_after_damage_including_a_single_double_energy() {
    for (energy, discard) in [
        (
            &["Water Energy", "Lightning Energy", "Lightning Energy"][..],
            &["Lightning Energy"; 2][..],
        ),
        (&["Water Energy", "Neo Upper Energy"], &["Neo Upper Energy"]),
    ] {
        let mut pos = Position::vs(dragonite(energy), dragonite(energy));
        pos.run_seed = 23;
        let mut g = pos.game();
        g.act(ATTACK_0);
        for &name in discard {
            assert_eq!(g.damage(OPP), 0);
            assert_eq!(g.energy(0).len(), energy.len());
            assert!(!g.legal(Action::Done));
            g.act(choose(name));
        }
        if discard.len() == 1 {
            g.act(Action::Done);
        }
        assert_eq!(g.damage(OPP), 330);
        assert_eq!(g.state.phase(), Phase::Main);
        assert_eq!(g.energy(0), [id("Water Energy")]);
        assert_eq!(g.discard().len(), discard.len());
    }
}

#[test]
fn jewel_breaker_only_counts_the_active_even_with_eight_tera_benched() {
    for bench_count in 0..OPP {
        for (tera, damage) in [(true, 330), (false, 100)] {
            let defender = if tera {
                mon("Dragapult ex", &[]).under(&["Dreepy", "Drakloak"])
            } else {
                mon("Mega Audino ex", &[])
            };
            let mut pos = Position::vs(
                pmon("PRE 86", &["Psychic Energy"; 4]),
                defender.tools(&["Hero's Cape"]),
            );
            for n in 0..bench_count {
                let ogerpon = ["Teal Mask Ogerpon ex", "Cornerstone Mask Ogerpon ex"][n % 2];
                pos.board[OPP_BENCH + n] = mon(ogerpon, &[]);
            }
            if bench_count > 5 {
                pos.stadium = Some((card("Area Zero Underdepths"), Seat::P0));
                pos.bench_limit = [5, 8];
            }
            let mut g = pos.game();
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), damage, "{bench_count} benched");
            assert!(g.state.active_effects_view().is_empty());
        }
    }
}

#[test]
fn rayquaza_roar_only_sees_four_cards_and_attaches_to_the_new_arrival() {
    let mut pos = super::darkness::lean_vs(mon("Toxel", &[]), mon("N's Zorua", &[]));
    pos.hand[0] = cards(&["Mega Rayquaza ex"]);
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Ignition Energy",
        "Blowtorch",
        "Darkness Energy",
        "Lightning Energy",
    ]);
    let mut g = pos.game();
    g.act(bench("Mega Rayquaza ex"));
    g.act(count(0));
    assert_eq!(g.deck_len(), 5);
    assert!(g.energy(1).is_empty());

    let mut g = pos.game();
    g.act(bench("Mega Rayquaza ex"));
    g.act(count(1));
    assert_eq!(g.view().own_revealed.len(), 4);
    assert!(g.legal(Action::Done));
    assert!(g.legal(choose("Darkness Energy")));
    assert!(!g.legal(choose("Ignition Energy")));
    assert!(
        !g.legal(choose("Lightning Energy")),
        "the fifth card is unseen"
    );
    g.act(choose("Fire Energy"));
    g.shuffle();
    assert_eq!(g.energy(1), [id("Fire Energy")]);
    assert_eq!(g.deck_len(), 4);
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.hand().contains(&id("Lightning Energy")));
}

#[test]
fn storm_emerald_counts_only_friendly_fire_and_lightning_and_checks_vest_host() {
    for (zoroark_defends, vest, expected) in
        [(true, false, 150), (true, true, 90), (false, true, 150)]
    {
        let defender = if zoroark_defends {
            mon("N's Zoroark ex", &["Fire Energy"]).under(&["N's Zorua"])
        } else {
            mon("Mega Rayquaza ex", &["Fire Energy"])
        };
        let defender = if vest {
            defender.tools(&["Custom Vest"])
        } else {
            defender
        };
        let ray = mon(
            "Mega Rayquaza ex",
            &["Fire Energy", "Lightning Energy", "Darkness Energy"],
        );
        let mut pos = super::darkness::lean_vs(ray, defender);
        pos.board[1] = mon("Toxel", &["Fire Energy"]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
}

fn rotom_position(turn: u16, first_seat: Seat) -> Position<'static> {
    let mut pos = Position::vs(mon("Fan Rotom", &[]).entered(turn), pmon("JTG 70", &[]));
    pos.run_seed = 23;
    pos.board[OWN_BENCH] = mon("Fan Rotom", &[]).entered(turn);
    pos.turn = turn;
    pos.first_seat = first_seat;
    pos.deck[0] = vec![
        printed("SCR 115"),
        card("Dudunsparce ex"),
        card("Hoothoot"),
        card("Rellor"),
        card("Fan Rotom"),
        card("Ultra Ball"),
        printed("SCR 115"),
    ];
    pos
}

#[test]
fn fan_call_works_only_on_the_owners_first_turn() {
    assert!(rotom_position(1, Seat::P0).game().legal(ability(0)));
    assert!(rotom_position(2, Seat::P1).game().legal(ability(0)));
    assert!(!rotom_position(3, Seat::P0).game().legal(ability(0)));
    assert!(!rotom_position(4, Seat::P1).game().legal(ability(OWN_BENCH)));
}

#[test]
fn fan_call_finds_up_to_three_colorless_creatures_with_at_most_100_hp() {
    let mut g = rotom_position(1, Seat::P0).game();
    let deck = g.deck_len();
    g.act(ability(0));
    assert!(
        g.legal(choose_def(pid("SCR", "115"))),
        "Stage 1 with exactly 100 HP qualifies"
    );
    assert!(g.legal(choose("Hoothoot")) && g.legal(choose("Fan Rotom")));
    assert!(!g.legal(choose("Dudunsparce ex")), "270 HP exceeds the cap");
    assert!(!g.legal(choose("Rellor")), "not Colorless");
    assert!(!g.legal(choose("Ultra Ball")));
    for def in [pid("SCR", "115"), pid("SCR", "115"), id("Hoothoot")] {
        g.act(choose_def(def));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 3);
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("SCR", "115"), pid("SCR", "115"), id("Hoothoot")])
    );
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        sorted(vec![pid("SCR", "115"), pid("SCR", "115"), id("Hoothoot")])
    );
}

#[test]
fn only_one_fan_call_per_turn_across_copies() {
    let mut g = rotom_position(1, Seat::P0).game();
    assert!(g.legal(ability(OWN_BENCH)));
    g.act(ability(0));
    g.act(Action::Done);
    g.settle();
    assert!(!g.legal(ability(0)));
    assert!(!g.legal(ability(OWN_BENCH)));
}

#[test]
fn fan_call_with_an_empty_deck_is_unusable() {
    let mut pos = rotom_position(1, Seat::P0);
    pos.deck[0].clear();
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(ability(0)));
}

#[test]
fn assault_landing_does_nothing_without_a_stadium() {
    for (stadium, damage) in [(None, 0), (Some("Community Center"), 70)] {
        let mut pos = Position::vs(mon("Fan Rotom", &["Psychic Energy"]), pmon("SCR 115", &[]));
        pos.run_seed = 23;
        pos.board[OPP_BENCH] = mon("Hoothoot", &[]);
        pos.stadium = stadium.map(|s| (card(s), Seat::P1));
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.settle();
        assert_eq!(g.damage(OPP), damage, "{stadium:?}");
    }
}

#[test]
fn reshiram_counts_only_the_attackers_damage_for_powerful_rage() {
    for (damage, expected) in [(0, 10), (20, 50), (50, 110)] {
        let mut pos = Position::vs(
            mon("N's Reshiram", &["Fire Energy", "Lightning Energy"]).dmg(damage),
            pmon("JTG 70", &[]).dmg(10),
        );
        pos.board[1] = mon("Toxel", &[]).dmg(30);
        let mut g = pos.game();
        assert!(!g.legal(ATTACK_1));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    let energy = [
        "Fire Energy",
        "Lightning Energy",
        "Fire Energy",
        "Darkness Energy",
    ];
    let mut g = Position::vs(mon("N's Reshiram", &energy), mon("Latias ex", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 170);
}

#[test]
fn tatsugiri_attract_customers_privately_looks_at_six_and_reveals_only_the_picked_supporter() {
    let mut pos = Position::vs(pmon("PFL 60", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.run_seed = 17;
    pos.board[1] = mon("Tatsugiri", &["Fire Energy", "Water Energy"]);
    pos.deck[0] = cards(&[
        "Darkness Energy",
        "Carvanha",
        "Tool Scrapper",
        "Fire Energy",
        "Psychic Energy",
        "Boss's Orders",
        "Lillie's Determination",
    ]);
    assert!(!pos.game().legal(ability(1)), "only from the Active Spot");
    pos.board.swap(0, 1);
    let mut g = pos.game();
    let deck_size = g.deck_len();
    g.act(ability(0));
    assert_eq!(g.view().own_revealed.len(), 6);
    assert_eq!(
        g.legal_actions(),
        [Action::Done, choose("Boss's Orders")],
        "the seventh card is unseen"
    );
    let opp = g.opp_view();
    assert!(opp.own_revealed.is_empty() && opp.opp_revealed_hand.is_empty());
    assert!(opp.legal_actions.is_empty() && opp.public_events.is_empty());
    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.deck_len(), deck_size);
    assert!(declined.view().public_events.is_empty());
    assert!(!declined.legal(ability(0)));
    g.act(choose("Boss's Orders"));
    g.shuffle();
    let boss = id("Boss's Orders");
    let opp = g.opp_view();
    assert_eq!(
        opp.public_events,
        [prizeline_core::PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: boss
        }]
    );
    assert_eq!(opp.opp_revealed_hand, [boss]);
    assert_eq!(g.hand(), [boss]);
    assert_eq!(g.deck_len(), deck_size - 1);
    assert!(g.view().own_deck_known_top.is_empty());
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn talonflame_ex_benches_from_hand_only_beside_a_colorless_mega_ex() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    pos.hand[0] = vec![printed("DLR 88")];
    assert!(!pos.game().legal(Action::PlayBasicToBench {
        def_id: pid("DLR", "88")
    }));
    pos.board[1] = pmon("MEG 104", &[]);
    let mut g = pos.game();
    g.act(Action::PlayBasicToBench {
        def_id: pid("DLR", "88"),
    });
    assert_eq!(g.slot_def(2), Some(pid("DLR", "88")));
}

#[test]
fn talonflame_ex_talon_hunt_hits_150_with_an_optional_search_for_two() {
    let talon_hunt = |decline: bool| {
        let mut pos = Position::vs(
            mon("Talonflame ex", &["Ignition Energy"]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.board[1] = mon("Mega Kangaskhan ex", &[]);
        pos.deck[0] = cards(&["Switch", "Piplup", "Metal Energy"]);
        let mut g = pos.game();
        let hand = g.hand().len();
        g.act(ATTACK_0);
        if decline {
            g.act(count(0));
        } else {
            g.act(count(1));
            assert!(
                !g.legal(Action::Done),
                "an accepted search takes at least one card"
            );
            g.act(choose("Switch"));
            g.act(choose("Piplup"));
        }
        g.settle();
        assert_eq!(g.damage(OPP), 150);
        assert_eq!(g.hand().len(), hand + if decline { 0 } else { 2 });
        assert!(
            g.energy(0).is_empty(),
            "Ignition Energy leaves at the end of its owner's turn"
        );
        assert!(g.discard().contains(&id("Ignition Energy")));
    };
    talon_hunt(true);
    talon_hunt(false);
}

#[test]
fn mega_kangaskhan_ex_run_errand_is_active_only_once_per_turn_across_copies() {
    let mut pos = Position::vs(
        mon("Mega Kangaskhan ex", &["Metal Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Mega Kangaskhan ex", &[]);
    pos.hand[0] = cards(&["Switch"]);
    pos.deck[0] = cards(&["Piplup", "Abra"]);
    let mut g = pos.game();
    assert!(!g.legal(ability(1)), "Benched copies cannot run errands");
    g.act(ability(0));
    assert_eq!(sorted(g.hand()), ids(&["Abra", "Piplup", "Switch"]));
    g.act(play("Switch"));
    g.act(target(1));
    g.settle();
    assert_eq!(g.slot_def(0), Some(id("Mega Kangaskhan ex")));
    assert!(
        !g.legal(ability(0)),
        "the named group is spent for the turn"
    );
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ability(0)));
    for (coins, expected) in [(&[TAILS][..], 200), (&[HEADS, TAILS], 250)] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.resolve(coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn bloodmoon_ursaluna_ex_costs_one_less_per_prize_taken_and_locks_its_next_turn() {
    for (energy, taken, legal) in [
        (5, 0, true),
        (4, 0, false),
        (4, 1, true),
        (2, 2, false),
        (2, 3, true),
    ] {
        let mut pos = Position::vs(
            mon("Bloodmoon Ursaluna ex", &["Metal Energy"; 5][..energy]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.prizes[1].truncate(6 - taken);
        pos.hand[1] = vec![pos.filler; taken];
        let mut g = pos.game();
        assert_eq!(
            g.legal(ATTACK_0),
            legal,
            "{energy} energy, {taken} prizes taken"
        );
        if legal {
            g.act(ATTACK_0);
            assert_eq!(g.damage(OPP), 240);
            g.act_p1(Action::EndTurn);
            assert!(!g.legal(ATTACK_0), "cannot attack on the next turn");
            g.act(Action::EndTurn);
            g.act_p1(Action::EndTurn);
            assert!(g.legal(ATTACK_0));
        }
    }
}
