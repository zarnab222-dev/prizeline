//! Grass Pokemon behavior.

use crate::test_harness::*;

/// Turn-3 P0 Main against a bare Latias ex (weak to Darkness, resists Fighting by 30).
fn vs_latias(own: &[SettledBoardSlot<'static>]) -> Position<'static> {
    let mut pos = Position::vs(own[0], mon("Latias ex", &[]));
    pos.board[1..own.len()].copy_from_slice(&own[1..]);
    pos.run_seed = 4;
    pos
}

#[test]
fn smoliv_binacle_buneary_haunter_apply_weakness_and_resistance_only_to_damage() {
    let f3 = ["Fighting Energy"; 3];
    let dark = ["Darkness Energy"];
    for (source, attack_idx, expected) in [
        (pmon("DRI 21", &dark), 0, 10),
        (pmon("POR 42", &f3), 1, 0),
        (pmon("POR 43", &f3).under(&["Binacle"]), 0, 50),
        (pmon("PFL 83", &f3), 1, 20),
        (pmon("POR 49", &dark).under(&["Gastly"]), 0, 30),
        (pmon("PFL 55", &dark).under(&["Gastly"]), 0, 80),
    ] {
        let mut g = vs_latias(&[source]).game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected);
    }
    for (heads, expected) in [(false, 0), (true, 60)] {
        let mut g = vs_latias(&[pmon("POR 48", &dark)]).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn binacle_draws_two_and_buneary_switches_only_when_it_has_a_bench() {
    let binacle = pmon("POR 42", &["Fighting Energy"]);
    let buneary = pmon("PFL 83", &["Fighting Energy"]);
    let mut draw = vs_latias(&[binacle]).game();
    let before = draw.deck_len();
    draw.act(ATTACK_0);
    assert_eq!(draw.deck_len(), before - 2);
    assert_eq!(draw.hand(), [id("Psychic Energy"); 2]);
    let mut switch = vs_latias(&[buneary, binacle]).game();
    switch.act(ATTACK_0);
    switch.act(target(1));
    assert_eq!(switch.slot_def(0), Some(pid("POR", "42")));
    let mut alone = vs_latias(&[buneary]).game();
    alone.act(ATTACK_0);
    assert_eq!(alone.slot_def(0), Some(pid("PFL", "83")));
    assert_eq!(alone.view().active_seat, Seat::P1);
}

#[test]
fn barbaracle_stone_arms_is_per_copy_and_filters_both_hand_and_board() {
    let barbaracle = pmon("POR 43", &[]).under(&["Binacle"]);
    let mut pos = vs_latias(&[barbaracle, pmon("POR 48", &[]), barbaracle]);
    pos.hand[0] = cards(&["Darkness Energy"]);
    assert!(!pos.game().legal(ability(0)));
    pos.hand[0] = cards(&["Fighting Energy", "Fighting Energy", "Darkness Energy"]);
    let mut g = pos.game();
    for source in [0, 2] {
        g.act(ability(source));
        assert!(!g.legal(choose("Darkness Energy")));
        g.act(choose("Fighting Energy"));
        assert!(g.legal(target(0)) && !g.legal(target(1)));
        g.act(target(2));
        assert!(!g.legal(ability(source)));
    }
    assert_eq!(g.hand(), [id("Darkness Energy")]);
    assert_eq!(g.energy(2), [id("Fighting Energy"); 2]);
}

fn iron_leaves_position(active: &[&str], bench: &[&str]) -> Position<'static> {
    let mut pos = Position::vs(mon("Dunsparce", active), mon("Lillie's Clefairy ex", &[]));
    pos.board[1] = mon("Chien-Pao", bench);
    pos.hand[0] = cards(&["Iron Leaves ex"]);
    pos
}

#[test]
fn iron_leaves_switches_in_and_pulls_chosen_energy_from_other_creatures() {
    let leaves = id("Iron Leaves ex");
    let mut g = iron_leaves_position(&["Grass Energy", "Water Energy"], &["Psychic Energy"]).game();
    g.act(bench("Iron Leaves ex"));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);

    // Declining leaves the board untouched.
    let mut declined = g.fork();
    declined.act(count(0));
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.slot_def(0), Some(id("Dunsparce")));
    assert_eq!(declined.slot_def(2), Some(leaves));
    assert!(declined.energy(2).is_empty());

    // Accepting swaps it into the Active Spot, then offers the other creatures'
    // Energy (the old Active now sits on the Bench) plus `Done`.
    g.act(count(1));
    assert_eq!(g.slot_def(0), Some(leaves));
    assert_eq!(g.slot_def(2), Some(id("Dunsparce")));
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseSlot);
    assert_eq!(g.legal_actions().len(), 3);
    assert_eq!(g.slot_choices(), [1, 2]);
    // Two distinct Energy on the old Active: choose which one to move.
    g.act(target(2));
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
    g.act(choose("Water Energy"));
    g.act(target(1));
    // Stop early: the Grass Energy stays behind.
    g.act(Action::Done);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), ids(&["Water Energy", "Psychic Energy"]));
    assert_eq!(g.energy(2), [id("Grass Energy")]);
    assert!(g.energy(1).is_empty());
}

#[test]
fn iron_leaves_switch_happens_even_with_no_energy_to_move() {
    let mut g = iron_leaves_position(&[], &[]).game();
    g.act(bench("Iron Leaves ex"));
    g.act(count(1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(id("Iron Leaves ex")));
    assert_eq!(g.slot_def(2), Some(id("Dunsparce")));
}

#[test]
fn prism_edge_hits_180_then_cannot_attack_next_turn_only() {
    let energy = ["Grass Energy", "Grass Energy", "Water Energy"];
    let mut pos = Position::vs(
        mon("Iron Leaves ex", &energy),
        mon("Lillie's Clefairy ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 180);
    // Opponent's turn passes; on the attacker's next turn it cannot attack.
    assert_eq!(g.view().active_seat, Seat::P1);
    g.act(Action::EndTurn);
    assert_eq!(
        (g.view().active_seat, g.view().phase),
        (Seat::P0, Phase::Main)
    );
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert_eq!(g.view().active_seat, Seat::P0);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn teal_dance_attaches_to_its_own_host_per_copy_and_myriad_leaf_shower_counts_both_actives() {
    let ogerpon = "Teal Mask Ogerpon ex";
    let mut pos = Position::vs(
        mon(ogerpon, &["Grass Energy"; 2]),
        mon("Raging Bolt ex", &["Lightning Energy", "Fighting Energy"]),
    );
    pos.board[1] = mon(ogerpon, &[]);
    pos.filler = card("Fighting Energy");
    pos.hand[0] = cards(&["Grass Energy"; 2]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(choose("Grass Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        g.energy(1),
        [id("Grass Energy")],
        "attached to the ability's own host"
    );
    assert_eq!(
        sorted(g.hand()),
        ids(&["Grass Energy", "Fighting Energy"]),
        "drew one"
    );
    assert!(!g.legal(ability(1)), "once per turn");
    // The other copy keeps its own use, and Teal Dance is not the turn's attachment.
    assert!(g.legal(ability(0)) && g.legal(attach("Grass Energy", 0)));
    g.act(ability(0));
    g.act(choose("Grass Energy"));
    assert_eq!(g.energy(0), [id("Grass Energy"); 3]);
    assert_eq!(g.hand(), [id("Fighting Energy"); 2]);
    assert!(!g.legal(ability(0)));
    // 30 + 30 x (3 on own Active + 2 on the defender); the Benched copy's Energy
    // does not count, and the Dragon defender has no Weakness.
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 180);

    // No Basic Grass Energy in hand: Teal Dance is not offered.
    pos.board[1] = SettledBoardSlot::default();
    pos.board[0] = mon(ogerpon, &[]);
    pos.hand[0] = cards(&["Fighting Energy", "Lightning Energy"]);
    assert!(!pos.game().legal(ability(0)));

    // Empty deck: the attach still happens, the draw finds nothing, play continues.
    pos.hand[0] = cards(&["Grass Energy"]);
    pos.deck[0].clear();
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ability(0));
    g.act(choose("Grass Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), [id("Grass Energy")]);
    assert!(g.hand().is_empty());
}

#[test]
fn hide_n_sneak_blocks_opposing_attack_effects_but_not_damage() {
    // Furtive Drop's counter is an attack effect: blocked on Shuppet only.
    for (defender, expected) in [(pmon("PBL 33", &[]), 0), (mon("Passimian", &[]), 10)] {
        let mut g = Position::vs(pmon("PBL 5", &["Fighting Energy"]), defender).game();
        g.act(ATTACK_0);
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.damage(OPP), expected);
    }
    // Damage is not an effect: Hang Down still hits a Hide 'n' Sneak defender.
    let mut g = Position::vs(pmon("PBL 33", &["Psychic Energy"]), pmon("PBL 5", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn matcha_spin_needs_six_hide_n_sneak_in_discard_and_skips_shielded_targets() {
    let (polt, shuppet) = (printed("PBL 5"), printed("PBL 33"));
    let six = [
        shuppet,
        shuppet,
        card("Banette"),
        polt,
        polt,
        printed("PBL 6"),
    ];
    for (n, expected) in [(5, 0), (6, 40)] {
        let mut pos = Position::vs(pmon("PBL 6", &["Fighting Energy"]), mon("Passimian", &[]));
        pos.board[OPP_BENCH] = mon("Banette", &[]).under(&["Shuppet"]);
        pos.board[OPP_BENCH + 1] = mon("Tapu Koko ex", &[]);
        // Non-Hide 'n' Sneak discards never count toward the six.
        pos.discard[0] = six[..n].to_vec();
        pos.discard[0].extend(cards(&["Passimian"; 2]));
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.damage(OPP), expected, "Active");
        assert_eq!(g.damage(OPP_BENCH + 1), expected, "Benched");
        assert_eq!(g.damage(OPP_BENCH), 0, "Hide 'n' Sneak blocks the counters");
    }
}

/// Turn-3 P0 Main; prizes and P0's deck filler are Darkness Energy.
fn dark_filled(active: SettledBoardSlot<'static>, opp: &str) -> Position<'static> {
    let mut pos = Position::vs(active, mon(opp, &[]));
    pos.run_seed = 23;
    pos.filler = card("Darkness Energy");
    pos.prizes = [vec![pos.filler; 6], vec![pos.filler; 6]];
    pos
}

#[test]
fn weedle_deals_thirty_only_on_heads() {
    for (heads, expected) in [(true, 30), (false, 0)] {
        let mut g = dark_filled(mon("Weedle", &["Grass Energy"]), "Bulbasaur").game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn bulbasaur_locks_the_defending_active_out_of_retreat_for_one_opponent_turn() {
    let mut pos = dark_filled(mon("Bulbasaur", &["Grass Energy"]), "Marnie's Impidimp");
    pos.board[1] = mon("Weedle", &[]);
    pos.board[OPP] = mon("Marnie's Impidimp", &["Darkness Energy"]);
    pos.board[OPP_BENCH] = mon("Weedle", &[]);
    let mut control = pos.game();
    control.act(Action::EndTurn);
    assert!(control.legal(retreat(OPP_BENCH)));

    let mut g = pos.game();
    g.act(ATTACK_0);
    // Grass Weakness doubles Bind Down's 10.
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(
        (g.view().active_seat, g.view().phase),
        (Seat::P1, Phase::Main)
    );
    assert!(!g.legal(retreat(OPP_BENCH)) && g.legal(Action::EndTurn));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));
}

#[test]
fn ivysaur_evolves_only_from_bulbasaur_and_hits_for_sixty() {
    let mut pos = dark_filled(mon("Bulbasaur", &["Grass Energy"; 2]), "Bulbasaur");
    pos.board[1] = mon("Weedle", &[]);
    pos.hand[0] = cards(&["Ivysaur"]);
    let mut g = pos.game();
    assert!(!g.legal(evolve("Ivysaur", 1)));
    g.act(evolve("Ivysaur", 0));
    assert_eq!(g.slot_def(0), Some(id("Ivysaur")));
    assert_eq!(g.slot(0).under_evolutions, [id("Bulbasaur")]);
    g.act(ATTACK_0);
    // Fire-weak Grass defender: no Weakness or Resistance applies.
    assert_eq!(g.damage(OPP), 60);
}

/// Turn-3 P0 Main against Mega Charizard Y ex with Firebreather filler in the discard.
fn yanma_vs_mega_y(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, pmon("ASC 22", &[]));
    let opp_filler = card("Psychic Energy");
    pos.run_seed = 7;
    pos.pad = Pad::Discard;
    pos.filler = printed("PFL 89");
    pos.opp_filler = Some(opp_filler);
    pos.prizes = [vec![pos.filler; 6], vec![opp_filler; 6]];
    pos.deck[1] = vec![opp_filler; 20];
    pos.discard[1] = vec![printed("ASC 20")];
    pos
}

#[test]
fn yanma_whirlwind_lets_the_opponent_pick_the_replacement() {
    let mut pos = yanma_vs_mega_y(mon("Yanma", &["Grass Energy"]));
    pos.board[OPP_BENCH] = pmon("PFL 11", &[]);
    pos.board[OPP_BENCH + 1] = mon("Yanma", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().chooser, Seat::P1);
    assert!(g.view().legal_actions.is_empty());
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 1)]
    );
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(id("Yanma")));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("ASC", "22")));
    assert_eq!(g.damage(OPP_BENCH + 1), 0);

    // No opposing Bench: the switch fizzles.
    let mut g = yanma_vs_mega_y(mon("Yanma", &["Grass Energy"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OPP), Some(pid("ASC", "22")));

    assert!(
        !yanma_vs_mega_y(mon("Yanma", &["Grass Energy"]))
            .game()
            .legal(ATTACK_1)
    );
    let mut g = yanma_vs_mega_y(mon("Yanma", &["Grass Energy", "Psychic Energy"])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn yanmega_boost_fires_once_on_bench_to_active_then_jet_cyclone_moves_three_units() {
    let (grass, psychic) = (id("Grass Energy"), id("Psychic Energy"));
    let setup = |hand: &[&str]| {
        let mut pos = yanma_vs_mega_y(pmon("PFL 11", &[]));
        pos.board[1] = mon("Yanmega ex", &["Psychic Energy"]).under(&["Yanma"]);
        pos.hand[0] = cards(hand);
        pos.deck[0] = cards(&[
            "Grass Energy",
            "Grass Energy",
            "Grass Energy",
            "Grass Energy",
            "Psychic Energy",
        ]);
        pos.game()
    };
    // Retreating the free-retreat Charmander promotes Yanmega ex and offers the boost.
    let mut g = setup(&["Switch", "Switch"]);
    g.act(retreat(1));
    assert_eq!(g.slot_def(0), Some(id("Yanmega ex")));
    g.act(count(1));
    let mut outcome = None;
    for _ in 0..3 {
        assert_eq!(g.legal_actions().len(), 2);
        assert!(g.legal(Action::Done) && g.legal(choose_def(grass)));
        outcome = Some(g.act(choose_def(grass)));
    }
    assert!(matches!(
        outcome,
        Some(StepOutcome::Chance {
            spec: prizeline_core::ChanceSpec::MacroShuffle { seat: Seat::P0, .. },
            ..
        })
    ));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), sorted(vec![psychic, grass, grass, grass]));
    assert_eq!(g.deck_len(), 2);

    // Switching out and back in during the same turn does not offer it again.
    for expected in [pid("PFL", "11"), id("Yanmega ex")] {
        g.act(play("Switch"));
        g.act(target(1));
        assert_eq!(g.slot_def(0), Some(expected));
        assert_eq!(g.view().phase, Phase::Main, "{:?}", g.legal_actions());
    }

    // Jet Cyclone: 210, then three Energy units go to the chosen Benched ally.
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [target(1)]);
    g.act(target(1));
    assert_eq!(g.view().remaining_energy_units, Some(3));
    for e in [grass, grass, psychic] {
        g.act(choose_def(e));
    }
    assert_eq!(g.view().phase, Phase::Main, "{:?}", g.legal_actions());
    assert_eq!(g.damage(OPP), 210);
    assert_eq!(g.energy(0), [grass]);
    assert_eq!(g.energy(1), sorted(vec![psychic, grass, grass]));

    // Declining leaves the deck untouched.
    let mut g = setup(&[]);
    g.act(retreat(1));
    g.act(count(0));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), [psychic]);
    assert_eq!(g.deck_len(), 5);
}

#[test]
fn yanmega_boost_ignores_evolving_in_the_active_spot_and_an_empty_deck() {
    let mut pos = yanma_vs_mega_y(mon("Yanma", &[]));
    pos.hand[0] = cards(&["Yanmega ex"]);
    pos.deck[0] = cards(&["Grass Energy"]);
    let mut g = pos.game();
    g.act(evolve("Yanmega ex", 0));
    assert_eq!(g.view().phase, Phase::Main);
    assert!(g.energy(0).is_empty());

    let mut pos = yanma_vs_mega_y(pmon("PFL 11", &[]));
    pos.board[1] = mon("Yanmega ex", &[]).under(&["Yanma"]);
    let mut g = pos.game();
    g.act(retreat(1));
    assert_eq!(g.slot_def(0), Some(id("Yanmega ex")));
    assert_eq!(g.view().phase, Phase::Main, "{:?}", g.legal_actions());
}

/// Each side has a second, unattached copy of its Active on the Bench.
fn mirrored(own: SettledBoardSlot<'static>, opp: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(own, opp);
    pos.board[1] = SettledBoardSlot {
        attached_energy: &[],
        ..own
    };
    pos.board[OPP_BENCH] = SettledBoardSlot {
        attached_energy: &[],
        ..opp
    };
    pos.run_seed = 1;
    pos
}

fn tank() -> SettledBoardSlot<'static> {
    mon("Mega Kangaskhan ex", &[])
}

#[test]
fn rowlet_dartrix_scatterbug_use_the_printed_attack_slots() {
    let mut g = mirrored(mon("Rowlet", &["Water Energy"]), tank()).game();
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!(g.hand(), [id("Psychic Energy")]);
    assert_eq!(g.damage(OPP), 0);
    for (active, attack_idx, damage) in [
        (mon("Rowlet", &["Grass Energy"]), 1, 10),
        (mon("Dartrix", &["Grass Energy"]).under(&["Rowlet"]), 0, 20),
        (mon("Scatterbug", &["Grass Energy"]), 0, 20),
    ] {
        let mut g = mirrored(active, tank()).game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn dartrix_feather_shot_hits_one_target_before_discarding_all_attached_energy() {
    for (defender, dest, expected) in [
        ("Cornerstone Mask Ogerpon ex", OPP, 180),
        ("Cornerstone Mask Ogerpon ex", OPP_BENCH, 0),
        ("Mega Kangaskhan ex", OPP_BENCH, 90),
    ] {
        let energy = ["Grass Energy", "Water Energy", "Neo Upper Energy"];
        let dartrix = mon("Dartrix", &energy).under(&["Rowlet"]);
        let mut g = mirrored(dartrix, mon(defender, &[])).game();
        g.act(ATTACK_1);
        assert!(g.discard().is_empty());
        g.act(target(dest));
        assert_eq!(g.damage(dest), expected);
        assert_eq!(g.damage(if dest == OPP { OPP_BENCH } else { OPP }), 0);
        assert!(g.energy(0).is_empty());
        assert_eq!(g.discard().len(), 3);
    }
}

#[test]
fn spewpa_hide_blocks_both_attack_damage_and_paralysis_only_on_heads() {
    for heads in [false, true] {
        let spewpa = mon("Spewpa", &["Grass Energy"]).under(&["Scatterbug"]);
        let mut g = mirrored(spewpa, mon("Mareep", &["Lightning Energy", "Water Energy"])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        g.act(ATTACK_0);
        assert_eq!(g.damage(0), if heads { 0 } else { 20 });
        g.flip(true);
        assert_eq!(g.conditions(0) & COND_PARALYZED != 0, !heads);
    }
}

#[test]
fn vivillon_grand_wing_requires_a_hand_and_each_copy_may_use_it_once() {
    let vivillon = mon("Vivillon", &[]).under(&["Spewpa", "Scatterbug"]);
    assert!(!mirrored(vivillon, tank()).game().legal(ability(0)));
    let mut pos = mirrored(vivillon, tank());
    pos.hand[1] = cards(&["Switch", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ability(0));
    g.shuffle();
    let opponent = g.opp_view();
    assert_eq!(opponent.own_hand, [id("Psychic Energy"); 4]);
    let bottom = ids(&["Switch", "Grass Energy"]);
    assert!(
        opponent
            .own_deck_known_bottom_groups
            .iter()
            .any(|(_, len, defs)| *len == 2 && defs == &bottom)
    );
    assert!(!g.legal(ability(0)) && g.legal(ability(1)));
}

#[test]
fn vivillon_blow_through_checks_the_stadium_and_cacnea_knock_away_flips_for_one_hit() {
    for stadium in [false, true] {
        let vivillon = mon("Vivillon", &["Grass Energy"]).under(&["Spewpa", "Scatterbug"]);
        let mut pos = mirrored(vivillon, tank());
        pos.hand[0] = cards(&["Forest of Vitality"]);
        let mut g = pos.game();
        if stadium {
            g.act(play("Forest of Vitality"));
        }
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), if stadium { 120 } else { 60 });
    }
    for (heads, damage) in [(false, 10), (true, 20)] {
        let mut g = mirrored(mon("Cacnea", &["Water Energy"]), tank()).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn cynthias_roselia_spike_sting_needs_one_energy_and_hits_for_20() {
    assert!(
        !Position::vs(
            mon("Cynthia's Roselia", &[]),
            mon("Mega Kangaskhan ex", &[])
        )
        .game()
        .legal(ATTACK_0)
    );
    let mut g = Position::vs(
        mon("Cynthia's Roselia", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

fn roserade(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Cynthia's Roserade", energy).under(&["Cynthia's Roselia"])
}

/// Each Cynthia's Roserade adds 30 to Cynthia's Pokemon attacks, before Weakness; other
/// attackers are unaffected.
#[test]
fn cynthias_roserade_boosts_each_cynthia_attacker_per_copy_before_weakness() {
    for (copies, expected) in [(0, 20), (1, 50), (2, 80)] {
        let mut pos = Position::vs(
            mon("Cynthia's Roselia", &["Psychic Energy"]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.board[1..=copies].fill(roserade(&[]));
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{copies} Roserade");
    }
    let mut pos = Position::vs(
        mon("Cynthia's Roselia", &["Psychic Energy"]),
        mon("Mega Sharpedo ex", &[]),
    );
    pos.board[1] = roserade(&[]);
    pos.board[OPP_BENCH] = mon("Carvanha", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), (20 + 30) * 2);
    let mut pos = Position::vs(
        mon("Ethan's Cyndaquil", &["Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = roserade(&[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 30);
}

/// Roserade evolves only from Cynthia's Roselia, boosts itself, needs its Grass Energy, and
/// its boost KO's a 90-HP Flutter Mane only with a second Roserade (Flutter Mane's ability
/// lock does not reach the Bench copy).
#[test]
fn cynthias_roserade_evolves_from_roselia_boosts_itself_and_yields_to_ability_lock() {
    let energy = ["Grass Energy", "Psychic Energy", "Psychic Energy"];
    let mut pos = Position::vs(
        mon("Cynthia's Roselia", &energy),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Ethan's Cyndaquil", &[]);
    pos.hand[0] = cards(&["Cynthia's Roserade"]);
    let mut g = pos.game();
    assert!(!g.legal(evolve("Cynthia's Roserade", 1)));
    g.act(evolve("Cynthia's Roserade", 0));
    assert_eq!(g.slot(0).under_evolutions, [id("Cynthia's Roselia")]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80 + 30);

    assert!(
        !Position::vs(
            roserade(&["Psychic Energy"; 3]),
            mon("Mega Kangaskhan ex", &[])
        )
        .game()
        .legal(ATTACK_0)
    );

    let mut pos = Position::vs(roserade(&energy), mon("Flutter Mane", &[]));
    pos.board[1] = mon("Ethan's Cyndaquil", &[]);
    pos.board[OPP_BENCH] = mon("Carvanha", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    pos.board[1] = roserade(&[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().own_prizes_len, 5);
    assert!(g.view().opp_discard.contains(&id("Flutter Mane")));
}

/// Dwebble's Ascension evolves it from the deck (optional) and shuffles.
#[test]
fn dwebble_ascension_evolves_itself_from_the_deck_then_shuffles() {
    let mut pos = Position::vs(mon("Dwebble", &["Psychic Energy"]), mon("Genesect ex", &[]));
    pos.board[1] = pmon("TEF 113", &[]);
    pos.deck[0] = cards(&["Riolu", "Crustle", "Metal Energy"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [Action::Done, choose("Crustle")]);
    assert!(g.opp_view().legal_actions.is_empty());
    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.slot_def(0), Some(id("Dwebble")));
    assert_eq!(declined.deck_len(), deck);
    assert_eq!(declined.view().active_seat, Seat::P1);
    g.act(choose("Crustle"));
    g.shuffle();
    assert_eq!(g.slot_def(0), Some(id("Crustle")));
    assert_eq!(g.slot(0).under_evolutions, [id("Dwebble")]);
    assert_eq!(g.deck_len(), deck - 1);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 0);
}

/// Crustle takes no damage from opposing Rule Box Pokemon (a non-ex Riolu still hits it);
/// its attack then lands for 120 minus Genesect ex's 30-point Protect Charge.
#[test]
fn crustle_shrugs_off_ex_attacks_and_superb_scissors_hits_the_shielded_genesect() {
    let crustle = || {
        mon(
            "Crustle",
            &["Grass Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under(&["Dwebble"])
    };
    let mut g = Position::vs(
        crustle(),
        mon(
            "Genesect ex",
            &["Metal Energy", "Metal Energy", "Psychic Energy"],
        ),
    )
    .game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
    assert_eq!(g.view().active_seat, Seat::P0);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120 - 30);
    let mut g = Position::vs(
        crustle(),
        pmon("SCR 81", &["Fighting Energy", "Psychic Energy"]),
    )
    .game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 30);
}

// Grass Megas, Arboliva, Sinistcha, Cacturne, Shiftry vs Latias ex (a Buneary in the deck
// keeps every P0 list legal).

fn grass_vs_latias(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Latias ex", &[]));
    pos.deck = [vec![printed("PFL 83")], vec![printed("PFL 83")]];
    pos
}

#[test]
fn grass_evolutions_evolve_through_their_species_only_from_the_matching_base() {
    for (printing, parent) in [
        ("MEG 9", "MEG 8"),
        ("ASC 9", "MEG 8"),
        ("MEG 10", "ASC 9"),
        ("ASC 10", "MEG 9"),
        ("DRI 22", "DRI 21"),
        ("DRI 23", "DRI 22"),
        ("MEG 3", "MEG 2"),
        ("TWM 22", "TWM 20"),
        ("TWM 23", "TWM 20"),
        ("DLR 5", "DLR 4"),
        ("TEF 5", "MEG 14"),
        ("TWM 18", "SCR 12"),
        ("TWM 18", "TWM 17"),
        ("SCR 14", "TWM 18"),
        ("CRI 2", "CRI 1"),
        ("CRI 3", "CRI 2"),
        ("TEF 24", "TEF 23"),
    ] {
        let root = printed(printing);
        let mut pos = grass_vs_latias(pmon(parent, &[]));
        pos.board[1] = pmon("PFL 83", &[]);
        pos.hand[0] = vec![root];
        let mut g = pos.game();
        assert!(
            !g.legal(Action::Evolve {
                def_id: root.0,
                slot: 1
            }),
            "{printing}"
        );
        g.act(Action::Evolve {
            def_id: root.0,
            slot: 0,
        });
        assert_eq!(
            g.slot(0).under_evolutions,
            [printed(parent).0],
            "{printing}"
        );
    }
}

/// Chikorita (ASC 8): Growl reduces only the Defending Pokemon's next-turn damage; Seed Bomb
/// needs two Grass.
#[test]
fn chikorita_growl_reduces_only_the_defenders_next_turn_and_seed_bomb_requires_two_grass() {
    let mut g = Position::vs(
        pmon("ASC 8", &["Grass Energy"; 2]),
        pmon("ASC 8", &["Grass Energy"; 2]),
    )
    .game();
    g.act(ATTACK_0);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 10);
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 40);
    let g = grass_vs_latias(pmon("ASC 8", &["Grass Energy", "Psychic Energy"])).game();
    assert!(g.legal(ATTACK_0) && !g.legal(ATTACK_1));
}

/// Bayleef (MEG 9) Push Down: after damage, the opponent chooses the Pokemon to switch in.
#[test]
fn bayleef_push_down_has_the_opponent_choose_after_damage() {
    let pos = grass_vs_latias(pmon("MEG 9", &["Grass Energy", "Water Energy"]));
    let mut solo = pos.game();
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 50);
    let mut pos = pos;
    pos.board[OPP_BENCH] = mon("Smoliv", &[]);
    pos.board[OPP_BENCH + 1] = pmon("TWM 20", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(pid("TWM", "20")));
    assert_eq!(g.damage(OPP_BENCH + 1), 50);
}

#[test]
fn dolliv_nutrients_heals_one_friendly_target_and_tackle_deals_damage() {
    let mut pos = grass_vs_latias(mon("Dolliv", &["Grass Energy"; 2]).dmg(60));
    pos.board[1] = mon("Smoliv", &[]).dmg(20);
    for (healed, expected) in [(0, (20, 20)), (1, (60, 0))] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert!(!g.legal(target(OPP)));
        g.act(target(healed));
        assert_eq!((g.damage(0), g.damage(1)), expected);
    }
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

/// Arboliva ex's Oil Salvo (6 × 20) and Sinistcha's Cursed Drop (4 × 10) commit every pick
/// before any damage lands; a Benched Poltchageist (TWM 171) takes none. Poltchageist's own
/// attack hits for 10.
#[test]
fn oil_salvo_and_cursed_drop_commit_all_picks_and_respect_bench_protection() {
    for (attacker, picks, per_pick) in [("DRI 207", 6, 20), ("TWM 22", 4, 10)] {
        let mut pos = grass_vs_latias(pmon(attacker, &["Grass Energy"]));
        pos.board[OPP] = mon("Binacle", &[]);
        pos.board[OPP_BENCH] = pmon("TWM 171", &[]);
        pos.board[OPP_BENCH + 1] = mon("Latias ex", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        for i in 0..picks {
            assert!(!g.legal(Action::Done));
            assert_eq!(g.damage(OPP), 0);
            g.act(target([OPP, OPP_BENCH, OPP_BENCH + 1][i % 3]));
        }
        assert_eq!(g.damage(OPP), 2 * per_pick, "Binacle is weak to Grass");
        assert_eq!(g.damage(OPP_BENCH), 0);
        assert_eq!(g.damage(OPP_BENCH + 1), (picks / 3) as u16 * per_pick);
    }
    let mut pos = grass_vs_latias(pmon("TWM 20", &["Grass Energy"]));
    pos.board[OPP] = pmon("TWM 20", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn arboliva_ex_aroma_shot_clears_the_attackers_poison_before_checkup() {
    let mut g =
        grass_vs_latias(mon("Arboliva ex", &["Psychic Energy"; 3]).cond(COND_POISONED)).game();
    g.act(ATTACK_1);
    assert_eq!((g.damage(OPP), g.damage(0), g.conditions(0)), (160, 0, 0));
}

/// Mega Venusaur ex's Solar Transfer moves a Basic Grass Energy from one friendly Pokemon to
/// another (Prism Energy does not count), once per distinct recipient per use.
#[test]
fn mega_venusaur_solar_transfer_requires_a_basic_grass_and_a_distinct_recipient_on_each_use() {
    let pos = grass_vs_latias(pmon("MEP 13", &["Grass Energy"]));
    assert!(!pos.game().legal(ability(0)), "no second friendly host");
    let mut pos = grass_vs_latias(pmon("MEP 13", &[]));
    pos.board[1] = mon("Smoliv", &["Prism Energy", "Water Energy"]);
    assert!(
        !pos.game().legal(ability(0)),
        "Prism supplies Grass on a Basic but is not Basic Grass"
    );
    pos.board[1] = mon("Smoliv", &["Prism Energy", "Grass Energy", "Water Energy"]);
    pos.board[2] = pmon("PFL 83", &[]);
    let mut g = pos.game();
    for (from, to) in [(1, 2), (2, 0)] {
        g.act(ability(0));
        assert_eq!(g.legal_actions(), [target(from)]);
        g.act(target(from));
        assert_eq!(g.legal_actions(), [choose("Grass Energy")]);
        g.act(choose("Grass Energy"));
        assert!(!g.legal(target(from)) && !g.legal(target(OPP)));
        g.act(target(to));
        assert!(g.energy(to).contains(&id("Grass Energy")));
    }
    assert_eq!(g.energy(1), ids(&["Prism Energy", "Water Energy"]));
    assert_eq!(g.energy(0), [id("Grass Energy")]);
    pos.board.swap(0, 2);
    assert!(pos.game().legal(ability(2)));
}

#[test]
fn mega_venusaur_jungle_dump_heals_only_the_mega_and_needs_four_grass() {
    let mut pos = grass_vs_latias(pmon("MEG 155", &["Grass Energy"; 4]).dmg(50));
    pos.board[1] = mon("Smoliv", &[]).dmg(20);
    pos.board[OPP] = mon("Arboliva ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0), g.damage(1)), (240, 20, 20));
    pos.board[0] = pmon("MEG 155", &["Grass Energy"; 3]).dmg(50);
    assert!(!pos.game().legal(ATTACK_0));
}

/// Sinistcha's Spill the Tea discards chosen Grass-providing Energy from any friendly Pokemon
/// (70 each); Prism counts only on a Basic.
#[test]
fn sinistcha_spill_the_tea_counts_chosen_grass_providing_cards_across_hosts() {
    let mut pos = grass_vs_latias(pmon(
        "TWM 22",
        &["Grass Energy", "Water Energy", "Prism Energy"],
    ));
    pos.board[1] = mon("Smoliv", &["Grass Energy", "Prism Energy"]);
    pos.board[2] = pmon("PFL 83", &[]);
    pos.board[OPP] = mon("Arboliva ex", &[]);
    for n in 0..=3 {
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert!(!g.legal(target(2)));
        if n >= 1 {
            g.act(target(1));
            g.act(choose("Prism Energy"));
        }
        if n >= 2 {
            g.act(target(0));
        }
        g.act(if n == 3 { target(1) } else { Action::Done });
        assert_eq!(g.damage(OPP), n * 70);
        assert_eq!(g.discard().len(), usize::from(n));
        assert!(
            g.energy(0).contains(&id("Water Energy")) && g.energy(0).contains(&id("Prism Energy"))
        );
    }
}

/// Sinistcha ex's Re-Brew counts Basic Grass Energy in the discard (40 each, 0 into
/// Poltchageist's protected Bench) and shuffles them back regardless.
#[test]
fn sinistcha_ex_re_brew_counts_only_basic_grass_and_recycles_it_even_if_target_is_protected() {
    let mut pos = grass_vs_latias(pmon("TWM 189", &["Water Energy"]));
    pos.board[OPP_BENCH] = pmon("TWM 20", &[]);
    for (tgt, damage) in [(OPP, 40), (OPP_BENCH, 0)] {
        pos.discard[0] = cards(&[
            "Grass Energy",
            "Prism Energy",
            "Water Energy",
            "Grass Energy",
        ]);
        let mut g = pos.game();
        let deck = g.deck_len();
        g.act(ATTACK_0);
        g.act(target(tgt));
        for _ in 0..2 {
            assert_eq!(g.legal_actions(), [choose("Grass Energy")]);
            g.act(choose("Grass Energy"));
        }
        g.shuffle();
        assert_eq!(g.damage(tgt), damage);
        assert_eq!(g.deck_len(), deck + 2);
        assert_eq!(sorted(g.discard()), ids(&["Prism Energy", "Water Energy"]));
    }
    pos.discard[0] = cards(&["Prism Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn sinistcha_ex_matcha_splash_heals_every_friendly_creature() {
    let mut pos = grass_vs_latias(pmon("TWM 210", &["Grass Energy", "Water Energy"]).dmg(50));
    pos.board[1] = mon("Smoliv", &[]).dmg(10);
    pos.board[OPP] = mon("Latias ex", &[]).dmg(10);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!((g.damage(0), g.damage(1), g.damage(OPP)), (20, 0, 130));
}

/// Cacturne: the first attack snipes any target (Weakness only on the Active); the second
/// counts the opponent's Pokemon with live Abilities (Team Rocket's Watchtower turns
/// Colorless Abilities off).
#[test]
fn cacturne_snipes_with_active_weakness_and_counts_live_opposing_abilities() {
    let mut pos = grass_vs_latias(mon("Cacturne", &["Grass Energy"]));
    pos.board[OPP] = mon("Binacle", &[]);
    pos.board[OPP_BENCH] = mon("Binacle", &[]);
    for (tgt, damage) in [(OPP, 60), (OPP_BENCH, 30)] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(tgt));
        assert_eq!(g.damage(tgt), damage);
    }
    pos.board[OPP] = mon("Arboliva ex", &[]);
    pos.board[1] = mon("Latias ex", &[]);
    pos.board[OPP_BENCH] = mon("Latias ex", &[]);
    pos.board[OPP_BENCH + 1] = mon("Noctowl", &[]);
    for (watchtower, damage) in [(false, 110), (true, 60)] {
        pos.stadium = watchtower.then(|| (card("Team Rocket's Watchtower"), Seat::P0));
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), damage);
    }
}

/// Shiftry (TEF 163 reprint): Expelling Tornado keeps three chosen
/// Benched Pokemon and shuffles every other Benched stack into the deck.
#[test]
fn shiftry_expelling_tornado_preserves_three_and_shuffles_the_other_stacks() {
    let mut pos = grass_vs_latias(pmon("TEF 163", &["Grass Energy"]));
    pos.board[OPP_BENCH..OPP_BENCH + 3].fill(pmon("PFL 83", &[]));
    let mut three = pos.game();
    three.act(ATTACK_0);
    assert_eq!(three.view().active_seat, Seat::P1);
    let bounced = OPP_BENCH + 3;
    pos.board[bounced] = mon("Dolliv", &["Grass Energy"])
        .under(&["Smoliv"])
        .tools(&["Air Balloon"]);
    let mut g = pos.game();
    let deck = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    for s in OPP_BENCH..OPP_BENCH + 3 {
        assert!(!g.legal(target(OPP)));
        g.act(target(s));
    }
    g.shuffle();
    assert_eq!(g.slot_def(bounced), None);
    assert_eq!(
        g.opp_view().own_deck_len,
        deck + 3,
        "four cards returned, then P1 drew"
    );
    for s in OPP_BENCH..OPP_BENCH + 3 {
        assert_eq!(g.slot_def(s), Some(pid("PFL", "83")));
    }
}

#[test]
fn shiftry_energy_loop_returns_the_chosen_attachment_to_hand() {
    let mut g = grass_vs_latias(mon("Shiftry", &["Grass Energy", "Water Energy"])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(0), [id("Grass Energy")]);
    assert_eq!(g.hand(), [id("Water Energy")]);
}

/// Latias ex's Skyliner gives its owner's Basics (itself included) no Retreat Cost; the
/// opponent's Basics still pay.
#[test]
fn latias_ex_frees_retreat_for_its_owners_basics_only() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), pmon("MEG 8", &[]));
    pos.board[1] = mon("Latias ex", &[]);
    pos.board[OPP_BENCH] = pmon("MEG 8", &[]);
    pos.hand[1] = cards(&["Grass Energy"]);
    let mut g = pos.game();
    g.act(retreat(1));
    assert_eq!(
        (g.slot_def(0), g.slot_def(1)),
        (Some(id("Latias ex")), Some(pid("MEG", "8")))
    );
    g.act(Action::EndTurn);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act_p1(attach("Grass Energy", OPP));
    assert!(g.legal(retreat(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    assert!(
        g.energy(0).is_empty() && g.legal(retreat(1)),
        "Latias ex itself (cost 2) retreats free"
    );
}

/// Latias ex's attack (200) needs three Energy and cannot be used during its next own turn.
#[test]
fn latias_ex_attack_locks_exactly_its_next_own_turn() {
    let mut pos = Position::vs(mon("Latias ex", &["Psychic Energy"; 2]), pmon("MEG 8", &[]));
    pos.board[OPP_BENCH] = pmon("MEG 8", &[]);
    pos.hand[0] = cards(&["Psychic Energy"]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_0));
    g.act(attach("Psychic Energy", 0));
    g.act(ATTACK_0);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.view().own_prizes_len, 5);
    assert_eq!(g.view().opp_discard, [pid("MEG", "8")]);
    g.act_p1(Action::EndTurn);
    assert_eq!(g.slot_def(0), Some(id("Latias ex")));
    assert_eq!(g.energy(0), ids(&["Psychic Energy"; 3]));
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn applin_twm17_deals_30_on_heads_and_10_on_tails() {
    for (heads, expected) in [(true, 30), (false, 10)] {
        let mut g = Position::vs(pmon("TWM 17", &["Grass Energy"]), pmon("MEG 8", &[])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected, "heads = {heads}");
    }
}

/// Applin (TWM 126) searches any Pokemon (never Energy); its second attack needs [G][R].
#[test]
fn applin_twm126_searches_any_creature_and_needs_both_types_for_its_second_attack() {
    let mut pos = Position::vs(pmon("TWM 126", &["Grass Energy"]), pmon("MEG 8", &[]));
    pos.deck[0] = vec![printed("TWM 126"), printed("MEG 8"), card("Grass Energy")];
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_1));
    g.act(ATTACK_0);
    assert_eq!(
        sorted(g.legal_actions()),
        sorted(vec![
            Action::Done,
            choose_card(printed("TWM 126")),
            choose_card(printed("MEG 8"))
        ])
    );
    g.act(choose_card(printed("MEG 8")));
    g.settle();
    assert_eq!(g.view().active_seat, Seat::P1, "attacking ends the turn");
    assert_eq!(g.hand(), [pid("MEG", "8")]);
    assert_eq!(g.damage(OPP), 0);
}

/// `attacker` vs Hydrapple ex; both decks end in a Latias ex.
fn vs_hydrapple(attacker: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(attacker, mon("Hydrapple ex", &[]));
    pos.run_seed = 71;
    pos.deck = [cards(&["Latias ex"]), cards(&["Latias ex"])];
    pos
}

fn assert_shuffle(g: &mut Game, out: StepOutcome, pile_len: u8) {
    let spec = prizeline_core::ChanceSpec::MacroShuffle {
        seat: Seat::P0,
        pile_len,
    };
    assert_eq!(out, StepOutcome::Chance { spec, outcomes: 1 });
    g.shuffle();
}

#[test]
fn giant_bouquet_counts_only_grass_units_on_the_attacker() {
    let mut pos = vs_hydrapple(mon("Mega Meganium ex", &[]));
    pos.board[1] = mon("Meganium", &["Grass Energy"; 2]);
    pos.board[OPP] = mon("Hydrapple ex", &["Grass Energy"; 2]);
    for (attached, expected) in [
        (&["Water Energy"; 3][..], 70),
        (&["Grass Energy", "Water Energy"], 170),
        (&["Legacy Energy", "Water Energy", "Water Energy"], 120),
    ] {
        pos.board[0] = mon("Mega Meganium ex", attached);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    pos.board[1] = mon("Tapu Bulu", &["Grass Energy"; 2]);
    pos.board[0] = mon("Mega Meganium ex", &["Grass Energy", "Water Energy"]);
    assert!(!pos.game().legal(ATTACK_0));
}

#[test]
fn exoskeleton_reduces_damage_after_weakness_and_floors_at_zero() {
    let mut pos = vs_hydrapple(pmon("MEP 38", &["Fire Energy"]));
    pos.board[OPP] = mon("Kakuna", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(
        g.damage(OPP),
        40,
        "30 doubled for Fire weakness, then reduced by 20"
    );
    pos.board[0] = mon("Kakuna", &["Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    pos.board[OPP] = mon("Hydrapple ex", &[]);
    pos.board[OPP_BENCH] = mon("Kakuna", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn rumbling_bees_counts_friendly_matching_roots_including_the_attacker() {
    let mut pos = vs_hydrapple(mon("Beedrill ex", &["Grass Energy"]));
    pos.board[OPP_BENCH] = mon("Beedrill ex", &[]);
    pos.board[1] = mon("Kakuna", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 110);
    pos.board[2] = mon("Beedrill ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 220);
    // Species filters key on species ids, so none may be the zero sentinel.
    assert!(g.spec.card_defs.iter().all(|def| def.species_id != 0));
}

#[test]
fn rabsca_psychic_counts_units_on_the_defending_active_only() {
    let mut pos = vs_hydrapple(mon("Rabsca", &["Grass Energy"]));
    pos.board[OPP_BENCH] = mon("Meganium", &["Grass Energy"]);
    let rows: [(&[&str], u16); 2] = [(&[], 10), (&["Grass Energy", "Psychic Energy"], 100)];
    for (attached, expected) in rows {
        pos.board[OPP] = mon("Hydrapple ex", attached);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn spherical_shield_covers_bench_attack_damage_and_effects_including_rule_boxes() {
    let energy = ["Fire Energy", "Psychic Energy", "Grass Energy"];
    let mut pos = vs_hydrapple(mon("Dartrix", &energy));
    pos.board[OPP_BENCH] = mon("Beedrill ex", &[]);
    for (provider, snipe, counters) in [("Kakuna", 90, 60), ("Rabsca", 0, 0)] {
        pos.board[OPP + 2] = mon(provider, &[]);
        pos.board[0] = mon("Dartrix", &energy);
        let mut g = pos.game();
        g.act(ATTACK_1);
        g.act(target(OPP_BENCH));
        assert_eq!(g.damage(OPP_BENCH), snipe);
        pos.board[0] = mon("Dragapult ex", &energy);
        let mut g = pos.game();
        g.act(ATTACK_1);
        for _ in 0..6 {
            g.act(target(OPP_BENCH));
        }
        assert_eq!((g.damage(OPP), g.damage(OPP_BENCH)), (200, counters));
    }
    pos.board[1] = mon("Dusclops", &[]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 50);
}

#[test]
fn plain_grass_attacks_require_printed_grass_costs_and_deal_printed_damage() {
    for (printing, cost, attack, damage) in [
        ("ASC 9", 2, ATTACK_0, 60),
        ("SCR 12", 1, ATTACK_0, 20),
        ("MEG 12", 1, ATTACK_1, 30),
    ] {
        let grass = vec!["Grass Energy"; cost];
        assert!(
            !vs_hydrapple(pmon(printing, &vec!["Water Energy"; cost]))
                .game()
                .legal(attack)
        );
        assert!(
            !vs_hydrapple(pmon(printing, &grass[..cost - 1]))
                .game()
                .legal(attack)
        );
        let mut g = vs_hydrapple(pmon(printing, &grass)).game();
        g.act(attack);
        assert_eq!(g.damage(OPP), damage, "{printing}");
    }
}

#[test]
fn wild_growth_supplies_two_units_per_basic_grass_only_on_its_own_side() {
    let mut pos = vs_hydrapple(mon("Meganium", &["Grass Energy"]));
    pos.board[1] = mon("Meganium", &["Grass Energy", "Water Energy"]);
    pos.board[OPP] = mon("Hydrapple ex", &["Grass Energy"; 2]);
    let g = pos.game();
    let pool = |slot| g.state.attached_energy_pool(&g.spec, slot);
    assert_eq!(pool(0)[Element::Grass as usize], 2);
    assert_eq!(pool(1)[Element::Grass as usize], 2);
    assert_eq!(pool(1)[Element::Water as usize], 1);
    assert_eq!(pool(OPP)[Element::Grass as usize], 2);
    assert!(!g.legal(ATTACK_0));
    pos.board[0] = mon("Meganium", &["Grass Energy"; 2]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);
}

#[test]
fn ripening_charge_is_per_copy_heals_the_recipient_and_feeds_syrup_storm() {
    let mut pos = vs_hydrapple(mon("Hydrapple ex", &["Water Energy"; 2]).dmg(40));
    pos.board[1] = mon("Hydrapple ex", &[]);
    pos.board[2] = mon("Meganium", &[]).dmg(50);
    pos.board[OPP] = mon("Hydrapple ex", &["Grass Energy"]);
    assert!(!pos.game().legal(ability(0)));
    pos.hand[0] = cards(&["Grass Energy", "Grass Energy", "Water Energy"]);
    let mut g = pos.game();
    for (source, dest, remaining) in [(0, 2, 20), (1, 2, 0)] {
        g.act(ability(source));
        g.act(target(dest));
        assert_eq!(g.legal_actions(), [choose("Grass Energy")]);
        g.act(choose("Grass Energy"));
        assert!(!g.legal(ability(source)));
        assert_eq!(g.damage(dest), remaining);
        assert_eq!(g.damage(0), 40);
    }
    assert_eq!(g.energy(2), ids(&["Grass Energy"; 2]));
    g.act(ATTACK_0);
    assert_eq!(
        g.damage(OPP),
        150,
        "30 + four friendly Grass units times 30"
    );
}

#[test]
fn dipplin_festival_lead_allows_exactly_one_more_attack_after_promotion() {
    let mut pos = vs_hydrapple(mon("Dipplin", &["Grass Energy"]));
    pos.board[1] = mon("Celebi", &[]);
    pos.board[2] = mon("Tapu Bulu", &[]);
    pos.board[OPP_BENCH] = mon("Meganium", &[]);
    let mut control = pos.game();
    control.act(ATTACK_0);
    assert_eq!(control.damage(OPP), 40);
    assert_eq!(control.view().active_seat, Seat::P1);
    pos.stadium = Some((card("Festival Grounds"), Seat::P0));
    pos.board[OPP] = pmon("SCR 12", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().own_prizes_len, 5);
    g.act(target(OPP_BENCH));
    let view = g.view();
    assert!(view.second_attack_only);
    assert_eq!(view.legal_actions, [ATTACK_0, Action::EndTurn]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn wood_hammer_deals_attack_damage_and_recoil() {
    let energy = [
        "Grass Energy",
        "Grass Energy",
        "Water Energy",
        "Water Energy",
    ];
    assert!(
        !vs_hydrapple(mon("Tapu Bulu", &energy[..3]))
            .game()
            .legal(ATTACK_0)
    );
    let mut g = vs_hydrapple(mon("Tapu Bulu", &energy)).game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (220, 30));
}

#[test]
fn traverse_time_reveals_any_mix_of_up_to_three_creatures_and_stadiums() {
    let top = vec![
        printed("ASC 9"),
        card("Forest of Vitality"),
        card("Meganium"),
        card("Grass Energy"),
        card("Latias ex"),
    ];
    let mut pos = vs_hydrapple(mon("Celebi", &["Grass Energy"]));
    pos.deck[0] = [top.clone(), cards(&["Latias ex"])].concat();
    for picks in [0, 3] {
        let mut g = pos.game();
        let before = g.deck_len();
        g.act(ATTACK_0);
        let options = g.legal_actions();
        assert_eq!(options.len(), 4);
        for &c in &top[..3] {
            assert!(options.contains(&choose_card(c)));
        }
        assert!(options.contains(&Action::Done));
        let mut out = None;
        for &c in &top[..picks] {
            out = Some(g.act(choose_card(c)));
        }
        let out = out.unwrap_or_else(|| g.act(Action::Done));
        assert_shuffle(&mut g, out, before - picks as u8);
        for &(def_id, _) in &top[..picks] {
            assert!(g.hand().contains(&def_id));
            let reveal = prizeline_core::PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id,
            };
            assert!(g.view().public_events.contains(&reveal));
        }
    }
}

#[test]
fn bug_catching_set_privately_inspects_seven_reveals_picks_and_shuffles_the_whole_deck() {
    let top = vec![
        printed("ASC 9"),
        card("Water Energy"),
        card("Latias ex"),
        card("Forest of Vitality"),
        card("Psychic Energy"),
        card("Legacy Energy"),
        card("Grass Energy"),
        card("Celebi"),
    ];
    let mut pos = vs_hydrapple(mon("Tapu Bulu", &[]));
    pos.hand[0] = cards(&["Bug Catching Set"]);
    pos.deck[0] = [top.clone(), cards(&["Latias ex"])].concat();
    let selected = [top[0], top[6]];
    for picks in [0, 1, 2] {
        let mut g = pos.game();
        let before = g.deck_len();
        g.act(play("Bug Catching Set"));
        assert_eq!(g.view().own_revealed.len(), 7);
        let opp = g.opp_view();
        assert!(opp.own_revealed.is_empty() && opp.public_events.is_empty());
        let legal = g.legal_actions();
        assert_eq!(legal.len(), 3);
        for action in [choose_card(top[0]), choose_card(top[6]), Action::Done] {
            assert!(legal.contains(&action));
        }
        let mut out = None;
        for &c in &selected[..picks] {
            out = Some(g.act(choose_card(c)));
        }
        let out = if picks < 2 {
            g.act(Action::Done)
        } else {
            out.unwrap()
        };
        assert_shuffle(&mut g, out, before - picks as u8);
        assert_eq!(g.hand().len(), picks);
        let events = g.opp_view().public_events;
        assert_eq!(events.len(), picks);
        for &(def_id, _) in &selected[..picks] {
            assert!(g.hand().contains(&def_id));
            assert!(events.contains(&prizeline_core::PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id
            }));
        }
    }
}

#[test]
fn briar_requires_exactly_two_opposing_prizes_and_a_tera_damage_ko_for_the_bonus() {
    fn opp_prizes_left(pos: &mut Position<'_>, n: usize) {
        pos.prizes[1] = vec![pos.filler; n];
        pos.hand[1] = vec![pos.filler; 6 - n];
    }
    let grass = ["Grass Energy"; 3];
    let mut pos = vs_hydrapple(mon("Teal Mask Ogerpon ex", &grass));
    pos.hand[0] = cards(&["Briar"]);
    pos.board[OPP] = pmon("SCR 12", &[]);
    pos.board[OPP_BENCH] = mon("Tapu Bulu", &[]);
    for n in [1, 3] {
        opp_prizes_left(&mut pos, n);
        assert!(!pos.game().legal(play("Briar")));
    }
    opp_prizes_left(&mut pos, 2);
    for (attacker, earned) in [
        (mon("Teal Mask Ogerpon ex", &grass), 2),
        (pmon("ASC 9", &grass), 1),
    ] {
        pos.board[0] = attacker;
        let mut g = pos.game();
        g.act(play("Briar"));
        g.act(ATTACK_0);
        assert_eq!(g.view().own_prizes_len, 6 - earned);
        assert!(g.legal(target(OPP_BENCH)));
    }
}

#[test]
fn seedot_and_nuzleaf_deal_printed_damage_and_nuzleaf_evolves_from_seedot() {
    for (attack, damage) in [(ATTACK_0, 30), (ATTACK_1, 50)] {
        let mut pos = Position::vs(
            pmon("TEF 3", &["Grass Energy", "Water Energy"]),
            mon("Mega Audino ex", &[]),
        );
        pos.hand[0] = vec![printed("MEG 14")];
        let mut g = pos.game();
        g.act(Action::Evolve {
            def_id: pid("MEG", "14"),
            slot: 0,
        });
        assert_eq!(g.slot(0).under_evolutions, [pid("TEF", "3")]);
        g.act(attack);
        assert_eq!(g.damage(OPP), damage);
    }
    let mut g = Position::vs(
        pmon("TEF 3", &["Water Energy"; 2]),
        mon("Mega Audino ex", &[]),
    )
    .game();
    assert!(!g.legal(ATTACK_0));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn rigidify_reduces_ember_after_weakness_then_ember_discards_the_chosen_energy() {
    let mut pos = Position::vs(
        pmon("TEF 3", &["Grass Energy"]),
        pmon("MEP 38", &["Fire Energy", "Water Energy"]),
    );
    pos.deck[0] = cards(&["Grass Energy"; 2]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act_p1(ATTACK_0);
    assert_eq!(g.energy(OPP).len(), 2);
    assert!(!g.legal(Action::Done));
    g.act_p1(choose("Water Energy"));
    assert_eq!(g.damage(0), 30, "30 x 2 - 30");
    assert_eq!(g.energy(OPP), [id("Fire Energy")]);
    assert!(g.opp_view().own_discard.contains(&id("Water Energy")));
    assert!(g.state.active_effects_view().is_empty());
}

#[test]
fn rellor_hits_for_thirty_and_takes_ten_recoil() {
    let mut g = Position::vs(mon("Rellor", &["Grass Energy"]), mon("Dhelmise", &[])).game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (30, 10));
}
