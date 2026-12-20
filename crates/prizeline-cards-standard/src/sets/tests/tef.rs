//! `TEF` card behavior tests.

use crate::test_harness::*;


#[test]
fn tef_1_scyther_slashing_strike_locks_slot_only_next_own_turn() {
    let mut g = Position::vs(
        pmon("TEF 1", &["Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
    // P1's turn: end turn back to P0.
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    // Using Cut Up passes the turn; lock expires on P0's following turn.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
}

#[test]
fn tef_2_pineco_ram_deals_50() {
    let mut g = Position::vs(
        pmon("TEF 2", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn tef_4_nuzleaf_comet_slap_counts_three_coins() {
    for (coins, expected) in [
        ([false, false, false], 0),
        ([true, false, true], 60),
        ([true, true, true], 90),
    ] {
        let mut g = Position::vs(
            pmon("TEF 4", &["Psychic Energy", "Psychic Energy"]).under(&["Seedot"]),
            mon("Raging Bolt ex", &[]),
        )
        .game();

        g.act(ATTACK_1);
        for heads in coins {
            g.flip(heads);
        }
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn tef_6_shroomish_double_headbutt_counts_two_coins() {
    for (coins, expected) in [
        ([false, false], 0),
        ([true, false], 10),
        ([true, true], 20),
    ] {
        let mut g = Position::vs(
            pmon("TEF 6", &["Psychic Energy"]),
            mon("Raging Bolt ex", &[]),
        )
        .game();

        g.act(ATTACK_0);
        for heads in coins {
            g.flip(heads);
        }
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn tef_7_breloom_knuckle_impact_blocks_all_attacks_next_turn() {
    let mut g = Position::vs(
        pmon("TEF 7", &["Grass Energy", "Psychic Energy"]).under(&["Shroomish"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(g.legal(ATTACK_1));
}

#[test]
fn tef_8_roselia_poison_point_poisons_attacker_even_on_ko() {
    let mut board = empty_board();
    board[0] = pmon("TEF 2", &["Grass Energy", "Grass Energy", "Grass Energy"]);
    board[OPP] = pmon("TEF 8", &[]);
    board[OPP_BENCH] = pmon("TEF 2", &[]);
    let mut g = Position::on(board).game();

    // Pineco Ram 50 deals 50 (no KO yet): Roselia lives and poisons Pineco.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_ne!(g.conditions(0) & COND_POISONED, 0);
    // Checkup adds 10 Poison damage.
    assert_eq!(g.damage(0), 10);

    // KO case: Roselia starts with 50 damage, so 50 KOs it and still poisons attacker.
    let mut ko_board = empty_board();
    ko_board[0] = pmon("TEF 2", &["Grass Energy", "Grass Energy", "Grass Energy"]);
    ko_board[OPP] = pmon("TEF 8", &[]).dmg(50);
    ko_board[OPP_BENCH] = pmon("TEF 2", &[]);
    let mut g2 = Position::on(ko_board).game();
    g2.act(ATTACK_0);
    if g2.state.prompt_kind() == PromptKind::PromoteBenched {
        g2.act_p1(target(OPP_BENCH));
    }
    assert_ne!(g2.conditions(0) & COND_POISONED, 0);
    assert_eq!(g2.damage(0), 10);
}

#[test]
fn tef_9_roserade_bind_down_blocks_opp_retreat() {
    let mut board = empty_board();
    board[0] = pmon("TEF 9", &["Psychic Energy", "Psychic Energy"]).under(&["Roselia"]);
    board[OPP] = pmon("TEF 1", &["Psychic Energy"]);
    board[OPP_BENCH] = pmon("TEF 2", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn tef_9_roserade_poison_point_poisons_attacker() {
    let mut board = empty_board();
    board[0] = pmon("TEF 2", &["Grass Energy", "Grass Energy", "Grass Energy"]);
    board[OPP] = pmon("TEF 9", &[]).under(&["Roselia"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_ne!(g.conditions(0) & COND_POISONED, 0);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn tef_10_turtwig_solid_shell_reduces_attack_damage_by_20() {
    let mut g = Position::vs(
        pmon("TEF 1", &["Psychic Energy", "Psychic Energy"]),
        pmon("TEF 10", &[]),
    )
    .game();

    // Scyther Slashing Strike 60 reduced by 20 -> 40.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn tef_11_grotle_ramming_shell_reduces_next_opp_attack_by_20() {
    let mut g = Position::vs(
        pmon("TEF 11", &["Grass Energy", "Psychic Energy", "Psychic Energy"]).under(&["Turtwig"]),
        pmon("TEF 1", &["Psychic Energy", "Psychic Energy"]),
    )
    .game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
    // Opponent attacks back with Slashing Strike 60 -> reduced by 20 to 40.
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 40);
}

#[test]
fn tef_12_torterra_ex_forest_march_and_jungle_hammer() {
    let mut board = empty_board();
    board[0] = pmon("TEF 12", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
        .under(&["Turtwig", "Grotle"])
        .dmg(100);
    board[OWN_BENCH] = pmon("TEF 1", &[]);
    board[OWN_BENCH + 1] = pmon("TEF 26", &[]); // Fire: should NOT count
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut g = Position::on(board).game();

    // Two Grass in play (Torterra ex + Scyther) -> 60 damage.
    let mut fm = g.fork();
    fm.act(ATTACK_0);
    assert_eq!(fm.damage(OPP), 60);

    // Jungle Hammer deals 150 and heals 50 (100 -> 50).
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.damage(0), 50);
}

#[test]
fn tef_13_shaymin_pinpoint_dive_targets_only_benched_ex() {
    let mut board = empty_board();
    board[0] = pmon("TEF 13", &["Grass Energy"]);
    board[OPP] = pmon("TEF 19", &[]);
    board[OPP_BENCH] = mon("Raging Bolt ex", &[]);
    board[OPP_BENCH + 1] = pmon("TEF 2", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 60);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
}

#[test]
fn tef_14_cottonee_triple_spin_counts_three_coins() {
    for (coins, expected) in [
        ([false, false, false], 0),
        ([true, false, false], 10),
        ([true, true, true], 30),
    ] {
        let mut g = Position::vs(pmon("TEF 14", &["Grass Energy"]), mon("Raging Bolt ex", &[])).game();
        g.act(ATTACK_0);
        for heads in coins {
            g.flip(heads);
        }
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn tef_15_whimsicott_wafting_heal_heals_active_grass_and_discards_energy() {
    // Positive case: damaged Active Grass with 2 Energy.
    let mut board = empty_board();
    board[0] = pmon("TEF 10", &["Grass Energy", "Psychic Energy"]).dmg(50);
    board[OWN_BENCH] = pmon("TEF 14", &[]);
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0].push(printed("TEF 15"));
    let mut g = pos.game();

    g.act(Action::Evolve {
        def_id: pid("TEF", "15"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g.state.prompt_kind(), PromptKind::VmConfirmTrigger);
    g.act(count(1));
    g.act(target(0));
    assert_eq!(g.damage(0), 0);
    assert!(g.energy(0).is_empty());
    assert_eq!(sorted(g.discard()), ids(&["Grass Energy", "Psychic Energy"]));

    // Negative case 1: undamaged Active Grass -> no trigger prompt.
    let mut board_clean = empty_board();
    board_clean[0] = pmon("TEF 10", &["Grass Energy"]);
    board_clean[OWN_BENCH] = pmon("TEF 14", &[]);
    board_clean[OPP] = mon("Raging Bolt ex", &[]);
    let mut pos_clean = Position::on(board_clean);
    pos_clean.hand[0].push(printed("TEF 15"));
    let mut g_clean = pos_clean.game();
    g_clean.act(Action::Evolve {
        def_id: pid("TEF", "15"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g_clean.state.phase(), Phase::Main);
    assert_eq!(g_clean.energy(0), vec![id("Grass Energy")]);

    // Negative case 2: damaged non-Grass Active -> no trigger prompt.
    let mut board_fire = empty_board();
    board_fire[0] = pmon("TEF 26", &["Fire Energy"]).dmg(40);
    board_fire[OWN_BENCH] = pmon("TEF 14", &[]);
    board_fire[OPP] = mon("Raging Bolt ex", &[]);
    let mut pos_fire = Position::on(board_fire);
    pos_fire.hand[0].push(printed("TEF 15"));
    let mut g_fire = pos_fire.game();
    g_fire.act(Action::Evolve {
        def_id: pid("TEF", "15"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g_fire.state.phase(), Phase::Main);
    assert_eq!(g_fire.damage(0), 40);
    assert_eq!(g_fire.energy(0), vec![id("Fire Energy")]);
}

#[test]
fn tef_16_deerling_leaf_litter_tackle_discards_one_grass_energy() {
    let mut g = Position::vs(
        pmon("TEF 16", &["Grass Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_1);
    g.act(choose("Grass Energy"));
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.energy(0), ids(&["Psychic Energy", "Psychic Energy"]));
    assert_eq!(g.discard(), vec![id("Grass Energy")]);
}

#[test]
fn tef_17_sawsbuck_changing_seasons_searches_stadium() {
    let mut pos = Position::vs(
        pmon("TEF 17", &[]).under(&["Deerling"]),
        mon("Raging Bolt ex", &[]),
    );
    pos.deck[0].push(card("Full Metal Lab"));
    let mut g = pos.game();

    g.act(ability(0));
    assert_eq!(g.choices(), vec![id("Full Metal Lab")]);
    g.act(choose("Full Metal Lab"));
    g.settle();
    assert!(g.hand().contains(&id("Full Metal Lab")));
    assert_eq!(g.revealed(), vec![id("Full Metal Lab")]);
}

#[test]
fn tef_18_grubbin_flock_benches_up_to_two_same_species() {
    let mut pos = Position::vs(pmon("TEF 18", &["Psychic Energy"]), mon("Raging Bolt ex", &[]));
    pos.deck[0].push(printed("TEF 18"));
    pos.deck[0].push(printed("TEF 18"));
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose_def(pid("TEF", "18")));
    g.act(choose_def(pid("TEF", "18")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("TEF", "18")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("TEF", "18")));
}

#[test]
fn tef_19_dhelmise_steel_anchor_boosts_with_benched_metal() {
    let mut g_base = Position::vs(
        pmon("TEF 19", &["Grass Energy", "Grass Energy", "Psychic Energy"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g_base.act(ATTACK_1);
    assert_eq!(g_base.damage(OPP), 80);

    let mut board = empty_board();
    board[0] = pmon("TEF 19", &["Grass Energy", "Grass Energy", "Psychic Energy"]);
    board[OWN_BENCH] = mon("Beldum", &[]);
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut g_boost = Position::on(board).game();
    g_boost.act(ATTACK_1);
    assert_eq!(g_boost.damage(OPP), 160);
}

#[test]
fn tef_20_bramblin_spike_sting_deals_30() {
    let mut g = Position::vs(
        pmon("TEF 20", &["Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn tef_22_scovillain_ex_chili_snapper_bind_and_two_headed_crushing() {
    let mut board = empty_board();
    board[0] = pmon("TEF 22", &["Grass Energy", "Grass Energy"]).under(&["Capsakid"]);
    board[OPP] = mon("Raging Bolt ex", &[]);
    board[OPP_BENCH] = pmon("TEF 2", &[]);
    let mut pos = Position::on(board);
    pos.hand[1].push(card("Fire Energy"));
    let mut g = pos.game();

    let mut bind = g.fork();
    bind.act(ATTACK_0);
    // Tails keeps Burned and deals 20 Checkup damage.
    bind.flip(false);
    assert_ne!(bind.conditions(OPP) & COND_BURNED, 0);
    assert_eq!(bind.damage(OPP), 20);
    assert!(!bind.legal(retreat(OPP_BENCH)));

    g.act(ATTACK_1);
    g.settle();
    assert_eq!(g.damage(OPP), 140);
    assert!(g.opp_view().own_discard.contains(&id("Fire Energy")));
    assert_eq!(g.opp_view().own_discard.len(), 2);
}

#[test]
fn tef_26_ponyta_charge_energy_searches_basic_energy() {
    let mut pos = Position::vs(pmon("TEF 26", &["Psychic Energy"]), mon("Raging Bolt ex", &[]));
    pos.deck[0].push(card("Fire Energy"));
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.settle();
    assert!(g.hand().contains(&id("Fire Energy")));
    assert_eq!(g.revealed(), vec![id("Fire Energy")]);
}

#[test]
fn tef_27_rapidash_inferno_onrush_deals_120_and_30_recoil() {
    let mut g = Position::vs(
        pmon("TEF 27", &["Fire Energy", "Psychic Energy"]).under(&["Ponyta"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn tef_28_slugma_roasting_heat_checks_burn_specifically() {
    let mut g = Position::vs(
        pmon("TEF 28", &["Fire Energy"]),
        pmon("TEF 44", &[]), // Water Keldeo: 110 HP, neutral to Fire
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g_poison = Position::vs(
        pmon("TEF 28", &["Fire Energy"]),
        pmon("TEF 44", &[]).cond(COND_POISONED),
    )
    .game();
    g_poison.act(ATTACK_0);
    // 10 attack + 10 Checkup poison = 20 (NOT +40 from Roasting Heat).
    assert_eq!(g_poison.damage(OPP), 20);

    let mut g_burn = Position::vs(
        pmon("TEF 28", &["Fire Energy"]),
        pmon("TEF 44", &[]).cond(COND_BURNED),
    )
    .game();
    g_burn.act(ATTACK_0);
    g_burn.flip(false);
    // 50 attack + 20 Checkup burn = 70.
    assert_eq!(g_burn.damage(OPP), 70);
}

#[test]
fn tef_30_victini_flippity_flap_and_singe_off() {
    let mut p = Position::vs(
        pmon("TEF 30", &["Fire Energy"]),
        pmon("TEF 44", &["Neo Upper Energy", "Water Energy"]),
    );
    p.hand[0] = cards(&["Ultra Ball", "Switch"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.shuffle();
    assert_eq!(g.hand().len(), 6);

    let mut g2 = Position::vs(
        pmon("TEF 30", &["Fire Energy"]),
        pmon("TEF 44", &["Neo Upper Energy", "Water Energy"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
    assert_eq!(g2.energy(OPP), ids(&["Water Energy"]));
}

#[test]
fn tef_31_heatmor_licking_flames_discards_per_tails() {
    // 3 tails with 3 Energy attached -> discards all 3 without prompting.
    let mut g = Position::vs(
        pmon("TEF 31", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("TEF 49", &[]).under(&["Finizen"]), // Water, 150 HP, neutral to Fire
    )
    .game();
    g.act(ATTACK_1);
    g.flip(false);
    g.flip(false);
    g.flip(false);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 130);
    assert!(g.energy(0).is_empty());

    // 2 tails with 3 Energy attached -> prompts choice for 2 Energy cards.
    let mut g2 = Position::vs(
        pmon("TEF 31", &["Fire Energy", "Fire Energy", "Water Energy"]),
        pmon("TEF 49", &[]).under(&["Finizen"]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.flip(true);
    g2.flip(false);
    g2.flip(false);
    g2.act(choose("Fire Energy"));
    g2.act(choose("Water Energy"));
    assert_eq!(g2.energy(0), ids(&["Fire Energy"]));

    // 0 tails -> discards nothing.
    let mut g3 = Position::vs(
        pmon("TEF 31", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("TEF 49", &[]).under(&["Finizen"]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.flip(true);
    g3.flip(true);
    g3.flip(true);
    assert_eq!(g3.energy(0).len(), 3);
}

#[test]
fn tef_32_litten_fake_out_and_reprint_alias() {
    assert_eq!(
        resolve_printing(&PrintingId::new("TEF", "167")),
        resolve_printing(&PrintingId::new("TEF", "32"))
    );
    let mut g = Position::vs(pmon("TEF 32", &["Fire Energy"]), pmon("TEF 44", &[])).game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(g.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn tef_33_torracat_flare_strike_locks_slot_next_own_turn() {
    let mut g = Position::vs(
        pmon("TEF 33", &["Fire Energy", "Fire Energy", "Fire Energy"]).under(&["Litten"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.state.active_seat(), Seat::P1);
    g.act(Action::EndTurn);
    // Back on P0's next turn: Bite (ATTACK_0) is legal, Flare Strike (ATTACK_1) is blocked.
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn tef_35_turtonator_spit_out_shot_bench_only_no_wr() {
    let mut board = empty_board();
    board[0] = pmon("TEF 35", &["Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("TEF 44", &[]);
    board[OPP_BENCH] = mon("Rellor", &[]); // Grass, 50 HP, weak Fire (proves no W/R on Bench)
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH), 40);
}

#[test]
fn tef_36_sizzlipede_heat_dive_recoil() {
    let mut g = Position::vs(pmon("TEF 36", &["Fire Energy"]), pmon("TEF 44", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn tef_37_centiskorch_singe_and_charring_breath() {
    let mut g_miss = Position::vs(
        pmon("TEF 37", &["Fire Energy", "Fire Energy"]).under(&["Sizzlipede"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g_miss.act(ATTACK_1);
    assert_eq!(g_miss.damage(OPP), 0);

    let mut g_singe = Position::vs(
        pmon("TEF 37", &["Fire Energy"]).under(&["Sizzlipede"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g_singe.act(ATTACK_0);
    g_singe.flip(false);
    assert_ne!(g_singe.conditions(OPP) & COND_BURNED, 0);

    let mut g_hit = Position::vs(
        pmon("TEF 37", &["Fire Energy", "Fire Energy"]).under(&["Sizzlipede"]),
        pmon("TEF 44", &[]).cond(COND_BURNED),
    )
    .game();
    g_hit.act(ATTACK_1);
    // 180 KOs 110 HP Keldeo with no Bench, ending the game.
    assert_eq!(g_hit.view().own_prizes_len, 5);
    assert!(g_hit.view().outcome.is_some());
}

#[test]
fn tef_39_totodile_big_bite_prevents_retreat() {
    let mut board = empty_board();
    board[0] = pmon("TEF 39", &["Water Energy"]);
    board[OPP] = pmon("TEF 30", &["Fire Energy"]);
    board[OPP_BENCH] = pmon("TEF 44", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20); // Water x2 Weakness on Fire Victini
    assert!(!g.legal_actions().iter().any(|a| matches!(a, Action::Retreat { .. })));
}

#[test]
fn tef_40_croconaw_reverse_thrust_switches() {
    let mut board = empty_board();
    board[0] = pmon("TEF 40", &["Water Energy"]).under(&["Totodile"]);
    board[OWN_BENCH] = pmon("TEF 44", &[]);
    board[OPP] = pmon("TEF 44", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.slot_def(0), Some(pid("TEF", "44")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("TEF", "40")));
}

#[test]
fn tef_42_carvanha_wave_splash() {
    let mut g = Position::vs(
        pmon("TEF 42", &["Water Energy", "Fire Energy"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn tef_43_sharpedo_chew_off_discards_random_per_heads() {
    let mut p = Position::vs(
        pmon("TEF 43", &["Water Energy", "Water Energy"]).under(&["Carvanha"]),
        pmon("TEF 44", &[]),
    );
    p.hand[1] = cards(&["Switch", "Ultra Ball", "Psychic Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(false);
    g.flip(true);
    g.settle(); // resolve both VmRandomHandDiscard chance nodes
    // 3 -> 1 after 2 random discards, then +1 from P1's start-of-turn draw = 2.
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.view().opp_hand_len, 2);
}

#[test]
fn tef_44_keldeo_rapid_draw() {
    let mut g = Position::vs(pmon("TEF 44", &["Water Energy"]), pmon("TEF 48", &[])).game();
    let before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.hand().len(), before + 2);
}

#[test]
fn tef_45_snom_powder_snow_and_reprint_alias() {
    assert_eq!(
        resolve_printing(&PrintingId::new("TEF", "168")),
        resolve_printing(&PrintingId::new("TEF", "45"))
    );
    let mut g = Position::vs(pmon("TEF 45", &["Water Energy"]), pmon("TEF 44", &[])).game();
    g.act(ATTACK_0);
    g.flip(false); // Checkup sleep flip stays Asleep
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(g.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn tef_46_frosmoth_freezing_chill_prevents_opp_attack() {
    let mut g = Position::vs(
        pmon("TEF 46", &["Water Energy", "Water Energy"]).under(&["Snom"]),
        pmon("TEF 44", &["Water Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
    assert!(!g.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })));
}

#[test]
fn tef_47_wiglett_lucky_find_and_aqua_bomb() {
    let mut p = Position::vs(pmon("TEF 47", &["Water Energy"]), pmon("TEF 44", &[]));
    p.deck[0] = cards(&["Switch", "Psychic Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(choose("Switch"));
    g.shuffle();
    assert!(g.hand().contains(&id("Switch")));

    let mut g2 = Position::vs(
        pmon("TEF 47", &["Water Energy", "Water Energy"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 40);
    assert_eq!(g2.damage(0), 20);
}

#[test]
fn tef_49_palafin_vanguard_punch_and_double_hit() {
    let mut g0 = Position::vs(
        pmon("TEF 49", &["Water Energy"]).under(&["Finizen"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g0.act(ATTACK_0);
    assert_eq!(g0.damage(0), 0);

    let mut g5 = Position::vs(
        pmon("TEF 49", &["Water Energy"]).under(&["Finizen"]).dmg(50),
        pmon("TEF 44", &[]),
    )
    .game();
    g5.act(ATTACK_0);
    assert_eq!(g5.damage(0), 100);

    let mut g_dh = Position::vs(
        pmon("TEF 49", &["Water Energy", "Water Energy", "Water Energy"]).under(&["Finizen"]),
        pmon("TEF 44", &[]),
    )
    .game();
    g_dh.act(ATTACK_1);
    g_dh.flip(true);
    g_dh.flip(false);
    assert_eq!(g_dh.damage(OPP), 90);
}

#[test]
fn tef_51_pikachu_random_spark_wr_active_only_and_not_bench() {
    let mut board = empty_board();
    board[0] = pmon("TEF 51", &["Lightning Energy"]);
    board[OPP] = pmon("DLR 27", &[]); // Frillish (Water, weak Lightning)
    board[OPP_BENCH] = pmon("DLR 27", &[]);
    let g = Position::on(board).game();

    let mut hit_active = g.fork();
    hit_active.act(ATTACK_0);
    assert_eq!(hit_active.slot_choices(), vec![OPP, OPP_BENCH]);
    hit_active.act(target(OPP));
    assert_eq!(hit_active.damage(OPP), 20);

    let mut hit_bench = g.fork();
    hit_bench.act(ATTACK_0);
    hit_bench.act(target(OPP_BENCH));
    assert_eq!(hit_bench.damage(OPP_BENCH), 10);
}

#[test]
fn tef_53_electabuzz_chop_and_electric_punch() {
    let mut board = empty_board();
    board[0] = pmon(
        "TEF 53",
        &["Lightning Energy", "Psychic Energy", "Psychic Energy"],
    );
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let g = Position::on(board).game();

    let mut chop = g.fork();
    chop.act(ATTACK_0);
    assert_eq!(chop.damage(OPP), 20);

    let mut punch = g.fork();
    punch.act(ATTACK_1);
    assert_eq!(punch.damage(OPP), 50);
}

#[test]
fn tef_54_electivire_short_circuit_knuckle_checks_opp_water_in_play() {
    let mut base_board = empty_board();
    base_board[0] = pmon(
        "TEF 54",
        &[
            "Lightning Energy",
            "Lightning Energy",
            "Psychic Energy",
            "Psychic Energy",
        ],
    )
    .under(&["Electabuzz"]);
    base_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // neutral Grass

    let mut no_water = Position::on(base_board).game();
    no_water.act(ATTACK_0);
    assert_eq!(no_water.damage(OPP), 40);

    let mut water_bench = empty_board();
    water_bench[0] = base_board[0];
    water_bench[OPP] = base_board[OPP];
    water_bench[OPP_BENCH] = pmon("DLR 27", &[]); // Water on bench
    let mut with_water = Position::on(water_bench).game();
    let mut slug = with_water.fork();
    with_water.act(ATTACK_0);
    assert_eq!(with_water.damage(OPP), 160);

    slug.act(ATTACK_1);
    assert_eq!(slug.damage(OPP), 140);
}

#[test]
fn tef_55_charjabug_static_shock_and_reprint_alias() {
    assert_eq!(pid("TEF", "169"), pid("TEF", "55"));
    let mut board = empty_board();
    board[0] = pmon("TEF 55", &["Lightning Energy", "Lightning Energy"]).under(&["Grubbin"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn tef_56_vikavolt_circuit_cannon_counts_only_benched_charjabug() {
    let mut board = empty_board();
    board[0] = pmon("TEF 56", &["Lightning Energy", "Lightning Energy"])
        .under(&["Grubbin", "Charjabug"]);
    board[OWN_BENCH] = pmon("TEF 55", &[]).under(&["Grubbin"]);
    board[OWN_BENCH + 1] = pmon("ASC 65", &[]).under(&["Grubbin"]);
    board[OWN_BENCH + 2] = pmon("TEF 51", &[]); // non-Charjabug
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP, neutral to Lightning
    let g = Position::on(board).game();

    let mut mach = g.fork();
    mach.act(ATTACK_0);
    assert_eq!(mach.damage(OPP), 50);

    let mut cannon = g.fork();
    cannon.act(ATTACK_1);
    // 120 + 80 * 2 (counts both TEF 55 and ASC 65 Charjabug, ignores Pikachu) = 280.
    assert_eq!(cannon.damage(OPP), 280);
}

#[test]
fn tef_57_zeraora_shocking_knuckle_and_strong_volt() {
    let mut board = empty_board();
    board[0] = pmon(
        "TEF 57",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    );
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);

    let mut volt = g.fork();
    volt.act(ATTACK_1);
    volt.act(choose("Psychic Energy"));
    assert_eq!(volt.damage(OPP), 120);
    assert_eq!(volt.energy(0).len(), 2);
}

#[test]
fn tef_58_yamper_whimsy_tackle_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("TEF 58", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 0);
}

#[test]
fn tef_59_boltund_electrifying_dash_attaches_basic_lightning_to_bench() {
    let mut board = empty_board();
    board[0] = pmon("TEF 59", &["Psychic Energy"]).under(&["Yamper"]);
    board[OWN_BENCH] = pmon("TEF 51", &[]);
    board[OWN_BENCH + 1] = pmon("TEF 58", &[]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Lightning Energy", "Lightning Energy", "Water Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.choices(), ids(&["Lightning Energy"]));
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH + 1));
    g.settle();
    assert_eq!(g.energy(OWN_BENCH), ids(&["Lightning Energy"]));
    assert_eq!(g.energy(OWN_BENCH + 1), ids(&["Lightning Energy"]));

    // With an empty Bench, no search or shuffle runs.
    let mut no_bench = empty_board();
    no_bench[0] = pmon("TEF 59", &["Psychic Energy"]).under(&["Yamper"]);
    no_bench[OPP] = pmon("DLR 9", &[]);
    let mut nb_pos = Position::on(no_bench);
    nb_pos.deck[0] = cards(&["Lightning Energy"]);
    let mut nb = nb_pos.game();
    nb.act(ATTACK_0);
    assert_eq!(nb.damage(OPP), 50);
    assert_eq!(nb.settle(), 0);
}

#[test]
fn tef_60_wugtrio_ex_tricolor_pump_and_numbing_hold() {
    assert_eq!(pid("TEF", "190"), pid("TEF", "60"));
    let mut board = empty_board();
    board[0] = pmon("TEF 60", &["Water Energy", "Water Energy"]).under(&["Wiglett"]);
    board[OPP] = pmon("DLR 29", &[]); // Wishiwashi ex (Water, weak Lightning, 260 HP)
    board[OPP_BENCH] = pmon("DLR 27", &[]); // Frillish (Water, weak Lightning, 80 HP)
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    let g = pos.game();

    // Discard 0 -> skips target prompt, deals 0.
    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.act(Action::Done);
    assert_eq!(zero.damage(OPP), 0);
    assert_eq!(zero.damage(OPP_BENCH), 0);

    // Discard 2 -> hits Benched Frillish for 120 (no Weakness on Bench).
    let mut bench_hit = g.fork();
    bench_hit.act(ATTACK_0);
    bench_hit.act(choose("Fire Energy"));
    bench_hit.act(choose("Water Energy"));
    bench_hit.act(Action::Done);
    bench_hit.act(target(OPP_BENCH));
    assert_eq!(bench_hit.slot_def(OPP_BENCH), None); // 120 >= 80 HP KO

    // Discard 2 -> hits Active Wishiwashi ex for 120 * 2 (Lightning Weakness) = 240.
    let mut active_hit = g.fork();
    active_hit.act(ATTACK_0);
    active_hit.act(choose("Fire Energy"));
    active_hit.act(choose("Water Energy"));
    active_hit.act(Action::Done);
    active_hit.act(target(OPP));
    assert_eq!(active_hit.damage(OPP), 240);

    // Numbing Hold: 120 * 2 = 240 vs Water Active, locks retreat next turn.
    let mut hold = g.fork();
    hold.act(ATTACK_1);
    assert_eq!(hold.damage(OPP), 240);
    assert!(
        hold.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat)
    );
}

#[test]
fn tef_61_iron_hands_volt_wave_and_superalloy_hands() {
    let mut non_ex_board = empty_board();
    non_ex_board[0] = pmon(
        "TEF 61",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    );
    non_ex_board[OPP] = pmon("DLR 9", &[]); // Virizion (non-ex Grass, 120 HP)
    let mut non_ex = Position::on(non_ex_board).game();

    let mut wave = non_ex.fork();
    wave.act(ATTACK_0);
    wave.flip(true);
    assert_eq!(wave.damage(OPP), 30);
    assert_ne!(wave.conditions(OPP) & COND_PARALYZED, 0);

    non_ex.act(ATTACK_1);
    assert_eq!(non_ex.damage(OPP), 80);

    let mut ex_board = empty_board();
    ex_board[0] = non_ex_board[0];
    ex_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // ex Grass, neutral to Lightning
    let mut vs_ex = Position::on(ex_board).game();
    vs_ex.act(ATTACK_1);
    assert_eq!(vs_ex.damage(OPP), 160);
}

#[test]
fn tef_64_marill_ball_roll_and_magical_shot() {
    let mut board = empty_board();
    board[0] = pmon(
        "TEF 64",
        &["Psychic Energy", "Water Energy", "Water Energy"],
    );
    board[OPP] = pmon("DLR 9", &[]);
    let g = Position::on(board).game();

    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.flip(false);
    assert_eq!(zero.damage(OPP), 0);

    let mut three = g.fork();
    three.act(ATTACK_0);
    three.flip(true);
    three.flip(true);
    three.flip(true);
    three.flip(false);
    assert_eq!(three.damage(OPP), 30);

    let mut shot = g.fork();
    shot.act(ATTACK_1);
    assert_eq!(shot.damage(OPP), 40);
}

#[test]
fn tef_65_azumarill_play_rough_and_power_tackle_lock() {
    let mut board = empty_board();
    board[0] = pmon(
        "TEF 65",
        &["Psychic Energy", "Water Energy", "Water Energy"],
    )
    .under(&["Marill"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 60);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 30);

    let mut tackle = g.fork();
    tackle.act(ATTACK_1);
    assert_eq!(tackle.damage(OPP), 140);
    tackle.act_p1(Action::EndTurn);
    assert!(!tackle.legal(ATTACK_0));
    assert!(!tackle.legal(ATTACK_1));
    assert!(
        tackle
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
}

#[test]
fn tef_66_girafarig_psychic_assault_scales_with_opp_damage_counters() {
    let mut board = empty_board();
    board[0] = pmon("TEF 66", &["Psychic Energy", "Water Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]).dmg(40);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    // Existing 40 + (20 + 10 * 4) = 100.
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn tef_67_latias_allure_and_lagoon_flight() {
    let mut board = empty_board();
    board[0] = pmon("TEF 67", &["Psychic Energy", "Water Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let g = pos.game();

    let mut allure = g.fork();
    allure.act(ATTACK_0);
    assert_eq!(allure.hand().len(), 2);

    let mut flight = g.fork();
    flight.act(ATTACK_1);
    assert_eq!(flight.damage(OPP), 60);
}

#[test]
fn tef_70_solosis_surprise_attack_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("TEF 70", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 0);
}

#[test]
fn tef_71_duosion_double_trick_flips_two_coins() {
    let mut board = empty_board();
    board[0] = pmon("TEF 71", &["Psychic Energy"]).under(&["Solosis"]);
    board[OPP] = pmon("DLR 9", &[]);
    let g = Position::on(board).game();

    let mut tt = g.fork();
    tt.act(ATTACK_0);
    tt.resolve(&[TAILS, TAILS]);
    assert_eq!(tt.damage(OPP), 0);

    let mut ht = g.fork();
    ht.act(ATTACK_0);
    ht.resolve(&[HEADS, TAILS]);
    assert_eq!(ht.damage(OPP), 30);

    let mut hh = g.fork();
    hh.act(ATTACK_0);
    hh.resolve(&[HEADS, HEADS]);
    assert_eq!(hh.damage(OPP), 60);
}

#[test]
fn tef_73_elgyem_hide_prevents_damage_and_effects_on_heads() {
    let mut board = empty_board();
    board[0] = pmon("TEF 73", &["Psychic Energy"]);
    board[OPP] = pmon("TEF 66", &["Psychic Energy", "Water Energy"]);
    let g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert!(
        heads
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
    heads.act_p1(ATTACK_0);
    assert_eq!(heads.damage(0), 0);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    tails.act_p1(ATTACK_0);
    assert_eq!(tails.damage(0), 20);
}

#[test]
fn tef_74_beheeyem_scales_by_own_board_count() {
    let mut b = empty_board();
    b[0] = pmon("TEF 74", &["Psychic Energy"]).under(&["Elgyem"]);
    b[OWN_BENCH] = pmon("TEF 75", &[]);
    b[OWN_BENCH + 1] = pmon("TEF 89", &[]);
    b[OPP] = pmon("TEF 89", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    // 3 friendly creatures in play (Active + 2 Benched) => 60 damage.
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn tef_75_cutiefly_mini_drain_damages_and_heals() {
    let mut g = Position::vs(
        pmon("TEF 75", &["Psychic Energy"]).dmg(20),
        pmon("TEF 89", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.damage(0), 10);
    assert_eq!(pid("TEF", "172"), pid("TEF", "75"));
}

#[test]
fn tef_77_scream_tail_heals_only_benched_ancient() {
    let mut b = empty_board();
    b[0] = pmon("TEF 77", &["Psychic Energy"]).dmg(50);
    b[OWN_BENCH] = pmon("TEF 78", &[]).dmg(80); // Ancient
    b[OWN_BENCH + 1] = pmon("TEF 96", &[]).dmg(120); // Ancient
    b[OWN_BENCH + 2] = pmon("TEF 75", &[]).dmg(20); // non-Ancient
    b[OPP] = pmon("TEF 89", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH, OWN_BENCH + 1]);
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.damage(OWN_BENCH + 1), 20);
    assert_eq!(g.damage(0), 50);

    // No Benched Ancient => safe no-op.
    let mut empty = empty_board();
    empty[0] = pmon("TEF 77", &["Psychic Energy"]).dmg(50);
    empty[OWN_BENCH] = pmon("TEF 75", &[]).dmg(20);
    empty[OPP] = pmon("TEF 89", &[]);
    let mut g2 = Position::on(empty).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OWN_BENCH), 20);
    assert_eq!(g2.damage(0), 50);
}

#[test]
fn tef_79_iron_valiant_gemini_laser_and_zen_blade_lock() {
    let mut b = empty_board();
    b[0] = pmon("TEF 79", &["Psychic Energy", "Psychic Energy", "Fighting Energy"]);
    b[OPP] = pmon("TEF 82", &[]); // weak Psychic
    b[OPP_BENCH] = pmon("TEF 82", &[]); // Bench ignores Weakness
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    // Gemini Laser is Psychic damage: 20 * 2 = 40 on Psychic-weak Active, 20 on Bench (no W/R).
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(OPP_BENCH), 20);

    // Zen Blade locks only attack slot 1 during the owner's next turn.
    let mut g2 = Position::vs(
        pmon("TEF 79", &["Psychic Energy", "Psychic Energy", "Fighting Energy"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 120);
    g2.act(Action::EndTurn); // P1 turn
    assert!(g2.legal(ATTACK_0));
    assert!(!g2.legal(ATTACK_1));
    g2.act(ATTACK_0);
    g2.act(Action::EndTurn); // P1 turn
    assert!(g2.legal(ATTACK_1));
}

#[test]
fn tef_82_83_meditite_medicham_distinct_from_asc() {
    assert_ne!(pid("TEF", "82"), pid("ASC", "103"));
    assert_ne!(pid("TEF", "83"), pid("ASC", "104"));

    let mut g = Position::vs(
        pmon("TEF 82", &["Fighting Energy", "Fighting Energy"]),
        pmon("TEF 89", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("TEF 83", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]).under(&["Meditite"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 110);
}

#[test]
fn tef_86_excadrill_wild_tackle_recoil_and_reprint() {
    assert_eq!(pid("TEF", "174"), pid("TEF", "86"));
    let mut g = Position::vs(
        pmon("TEF 86", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]).under(&["Drilbur"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.damage(0), 50);
}

#[test]
fn tef_89_90_rockruff_lycanroc_turbo_edge_attaches_from_discard() {
    let mut b = empty_board();
    b[0] = pmon("TEF 90", &["Fighting Energy"]).under(&["Rockruff"]);
    b[OWN_BENCH] = pmon("TEF 89", &[]);
    b[OWN_BENCH + 1] = pmon("TEF 91", &[]);
    b[OPP] = pmon("TEF 99", &[]);
    let mut p = Position::on(b);
    p.discard[0] = cards(&["Fighting Energy", "Fighting Energy", "Psychic Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.choices(), vec![id("Fighting Energy")]);
    g.act(choose("Fighting Energy"));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH, OWN_BENCH + 1]);
    g.act(target(OWN_BENCH));
    g.act(choose("Fighting Energy"));
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.energy(OWN_BENCH), vec![id("Fighting Energy")]);
    assert_eq!(g.energy(OWN_BENCH + 1), vec![id("Fighting Energy")]);

    // Empty Bench => deals 50 without prompting.
    let mut p2 = Position::vs(
        pmon("TEF 90", &["Fighting Energy"]).under(&["Rockruff"]),
        pmon("TEF 99", &[]),
    );
    p2.discard[0] = cards(&["Fighting Energy"]);
    let mut g2 = p2.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 50);
    assert_eq!(g2.discard(), vec![id("Fighting Energy")]);
}

#[test]
fn tef_91_92_mudbray_mudsdale_mud_stock_and_high_horsepower() {
    assert_eq!(pid("TEF", "175"), pid("TEF", "92"));

    // 2 Benched creatures and 3 Basic Fighting Energy in discard: must attach to BOTH (no early Done).
    let mut b = empty_board();
    b[0] = pmon("TEF 92", &["Fighting Energy"]).under(&["Mudbray"]);
    b[OWN_BENCH] = pmon("TEF 91", &[]);
    b[OWN_BENCH + 1] = pmon("TEF 89", &[]);
    b[OPP] = pmon("TEF 99", &[]);
    let mut p = Position::on(b);
    p.discard[0] = cards(&["Fighting Energy", "Fighting Energy", "Fighting Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    assert!(!g.legal(Action::Done));
    g.act(target(OWN_BENCH));
    g.act(choose("Fighting Energy"));
    assert!(!g.legal(Action::Done));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Fighting Energy"));
    assert_eq!(g.energy(OWN_BENCH), vec![id("Fighting Energy")]);
    assert_eq!(g.energy(OWN_BENCH + 1), vec![id("Fighting Energy")]);
    assert_eq!(g.discard().len(), 1);

    // 2 Benched creatures and only 1 Basic Fighting Energy in discard: attaches 1 then ends.
    let mut b2 = empty_board();
    b2[0] = pmon("TEF 92", &["Fighting Energy"]).under(&["Mudbray"]);
    b2[OWN_BENCH] = pmon("TEF 91", &[]);
    b2[OWN_BENCH + 1] = pmon("TEF 89", &[]);
    b2[OPP] = pmon("TEF 99", &[]);
    let mut p2 = Position::on(b2);
    p2.discard[0] = cards(&["Fighting Energy"]);
    let mut g2 = p2.game();
    g2.act(ATTACK_0);
    g2.act(target(OWN_BENCH + 1));
    g2.act(choose("Fighting Energy"));
    assert_eq!(g2.energy(OWN_BENCH), vec![]);
    assert_eq!(g2.energy(OWN_BENCH + 1), vec![id("Fighting Energy")]);
    assert!(g2.discard().is_empty());

    // High Horsepower recoil.
    let mut g3 = Position::vs(
        pmon("TEF 92", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]).under(&["Mudbray"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    assert_eq!(g3.damage(OPP), 140);
    assert_eq!(g3.damage(0), 40);
}

#[test]
fn tef_93_94_95_coalossal_line() {
    assert_ne!(pid("TEF", "93"), pid("ASC", "118"));
    assert_ne!(pid("TEF", "94"), pid("ASC", "119"));
    assert_ne!(pid("TEF", "95"), pid("ASC", "120"));

    // Carkol Knock Away coin flip.
    let g_base = Position::vs(
        pmon("TEF 94", &["Fighting Energy"]).under(&["Rolycoly"]),
        pmon("TEF 99", &[]),
    )
    .game();
    let mut gh = g_base.fork();
    gh.act(ATTACK_0);
    gh.flip(true);
    assert_eq!(gh.damage(OPP), 60);

    let mut gt = g_base;
    gt.act(ATTACK_0);
    gt.flip(false);
    assert_eq!(gt.damage(OPP), 20);

    // Coalossal Gatling Tar scales with attached Fire Energy units (40 + 80 * 2 = 200).
    let mut g_tar = Position::vs(
        pmon("TEF 95", &["Fighting Energy", "Fire Energy", "Fire Energy"])
            .under(&["Rolycoly", "Carkol"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g_tar.act(ATTACK_0);
    assert_eq!(g_tar.damage(OPP), 200);

    // Coalossal Cragalanche deals 150 and mills 2 from opponent's deck.
    let p_crag = Position::vs(
        pmon("TEF 95", &["Fighting Energy", "Fighting Energy", "Fighting Energy", "Fighting Energy"])
            .under(&["Rolycoly", "Carkol"]),
        pmon("TEF 99", &[]),
    );
    let opp_deck_before = p_crag.game().opp_view().own_deck_len;
    let mut g_crag = p_crag.game();
    g_crag.act(ATTACK_1);
    assert_eq!(g_crag.damage(OPP), 150);
    assert_eq!(g_crag.opp_view().own_deck_len, opp_deck_before - 3); // 2 milled + 1 P1 turn-start draw
}

#[test]
fn tef_96_great_tusk_wrathful_charge_checks_benched_damage() {
    let mut b_clean = empty_board();
    b_clean[0] = pmon("TEF 96", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]).dmg(30);
    b_clean[OWN_BENCH] = pmon("TEF 89", &[]);
    b_clean[OPP] = pmon("TEF 99", &[]);
    let mut g_clean = Position::on(b_clean).game();
    g_clean.act(ATTACK_1);
    // Damage on the Active Great Tusk itself does NOT boost Wrathful Charge.
    assert_eq!(g_clean.damage(OPP), 80);

    let mut b_dmg = empty_board();
    b_dmg[0] = pmon("TEF 96", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]);
    b_dmg[OWN_BENCH] = pmon("TEF 89", &[]).dmg(10);
    b_dmg[OPP] = pmon("TEF 99", &[]);
    let mut g_dmg = Position::on(b_dmg).game();
    g_dmg.act(ATTACK_1);
    assert_eq!(g_dmg.damage(OPP), 160);
}

#[test]
fn tef_97_great_tusk_land_collapse_ancient_supporter_bonus() {
    // Without Ancient Supporter played this turn: mill 1.
    let mut g_no = Position::vs(
        pmon("TEF 97", &["Fighting Energy", "Fighting Energy"]),
        pmon("TEF 99", &[]),
    )
    .game();
    let before_no = g_no.opp_view().own_deck_len;
    g_no.act(ATTACK_0);
    assert_eq!(g_no.opp_view().own_deck_len, before_no - 2); // 1 milled + 1 P1 turn-start draw

    // With Ancient Supporter played this turn: mill 4.
    let mut p_yes = Position::vs(
        pmon("TEF 97", &["Fighting Energy", "Fighting Energy"]),
        pmon("TEF 99", &[]),
    );
    p_yes.flags = [prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED, 0];
    p_yes.history = SettledMainHistory {
        played_supporter_traits: crate::traits::TRAIT_ANCIENT,
        ..SettledMainHistory::default()
    };
    let mut g_yes = p_yes.game();
    let before_yes = g_yes.opp_view().own_deck_len;
    g_yes.act(ATTACK_0);
    assert_eq!(g_yes.opp_view().own_deck_len, before_yes - 5); // 4 milled + 1 P1 turn-start draw
}

#[test]
fn tef_99_iron_boulder_ex_retaliates_even_on_ko_and_discards_two_units() {
    assert_eq!(pid("TEF", "192"), pid("TEF", "99"));
    assert_eq!(pid("TEF", "207"), pid("TEF", "99"));
    assert_eq!(pid("TEF", "217"), pid("TEF", "99"));

    // Repulsor Axe: deals 60, then puts 8 damage counters (80) on attacking creature even on KO.
    let mut b = empty_board();
    b[0] = pmon("TEF 99", &["Fighting Energy", "Fighting Energy"]).dmg(100);
    b[OWN_BENCH] = pmon("TEF 89", &[]);
    b[OPP] = pmon("TEF 99", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    // P1 retaliates with Power Stomp (200 dmg), KO'ing P0's Iron Boulder ex (140 HP left).
    g.act_p1(ATTACK_1);
    g.act_p1(choose("Fighting Energy"));
    g.act_p1(choose("Fighting Energy"));
    assert_eq!(g.damage(OPP), 140);

    // Power Stomp discards 2 Energy units from Iron Boulder ex.
    let mut g2 = Position::vs(
        pmon("TEF 99", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("TEF 99", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.act(choose("Fighting Energy"));
    g2.act(choose("Fighting Energy"));
    assert_eq!(g2.damage(OPP), 200);
    assert_eq!(g2.energy(0), vec![id("Fighting Energy")]);
}


#[test]
fn tef_100_ekans_poison_blend_heads_and_tails() {
    let mut g = Position::vs(
        pmon("TEF 100", &["Darkness Energy"]),
        pmon("TEF 116", &[]),
    )
    .game();
    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.conditions(OPP), 0);

    g.act(ATTACK_0);
    g.flip(true);
    // Confused + Poisoned; Checkup ticks 10 Poison damage.
    assert_eq!(g.conditions(OPP), COND_CONFUSED | COND_POISONED);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn tef_101_arbok_panic_poison_applies_all_three_conditions() {
    let mut g = Position::vs(
        pmon("TEF 101", &["Darkness Energy"]).under(&["Ekans"]),
        pmon("TEF 116", &[]),
    )
    .game();
    g.act(ATTACK_0);
    // Burn flip tails keeps Burned active; Checkup deals 20 (Burn) + 10 (Poison) = 30.
    g.flip(false);
    assert_eq!(
        g.conditions(OPP),
        COND_BURNED | COND_CONFUSED | COND_POISONED
    );
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(pid("TEF", "176"), pid("TEF", "101"));
}

#[test]
fn tef_102_gastly_mysterious_beam_discards_on_heads() {
    let mut g = Position::vs(
        pmon("TEF 102", &["Darkness Energy"]),
        pmon("TEF 116", &["Metal Energy"]),
    )
    .game();
    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.energy(OPP), vec![id("Metal Energy")]);

    g.act(ATTACK_0);
    g.flip(true);
    assert!(g.energy(OPP).is_empty());
    assert_eq!(pid("TEF", "177"), pid("TEF", "102"));
}

#[test]
fn tef_103_haunter_super_poison_breath_deals_30_and_poisons() {
    let mut g = Position::vs(
        pmon("TEF 103", &["Darkness Energy", "Darkness Energy"]).under_card(printed("TEF 102")),
        pmon("TEF 116", &[]),
    )
    .game();
    g.act(ATTACK_0);
    // 30 attack damage + 10 Poison Checkup damage.
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.conditions(OPP), COND_POISONED);
}

#[test]
fn tef_108_farigiraf_ex_dirty_beam_and_armor_tail() {
    let mut board = empty_board();
    board[0] = pmon("TEF 108", &["Psychic Energy", "Metal Energy", "Metal Energy"])
        .under(&["Girafarig"]);
    board[OPP] = pmon("TEF 120", &["Fire Energy", "Fighting Energy", "Fighting Energy"]);
    board[OPP_BENCH] = pmon("TEF 116", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(g.damage(OPP_BENCH), 30);

    // On P1's turn, Basic ex (Koraidon ex) Kaiser Tackle is blocked by Armor Tail (still takes 60 recoil).
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 0);
    assert_eq!(g.damage(OPP), 220);

    // Non-ex Basic (TEF 119 Koraidon) bypasses Armor Tail.
    let mut g2 = Position::vs(
        pmon("TEF 119", &["Fire Energy", "Fighting Energy", "Metal Energy"]),
        pmon("TEF 108", &[]).under(&["Girafarig"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 130);

    // Stage 1 ex (TEF 111 Scizor ex) bypasses Armor Tail.
    let mut g3 = Position::vs(
        pmon("TEF 111", &["Metal Energy", "Metal Energy"]).under(&["Scyther"]),
        pmon("TEF 108", &[]).under(&["Girafarig"]),
    )
    .game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 70);

    // Tera bench shield blocks own/opposing Bench attack damage.
    let mut g4_board = empty_board();
    g4_board[0] = pmon("TEF 108", &["Psychic Energy", "Metal Energy", "Metal Energy"])
        .under(&["Girafarig"]);
    g4_board[OPP] = pmon("TEF 116", &[]);
    g4_board[OPP_BENCH] = pmon("TEF 108", &[]).under(&["Girafarig"]);
    let mut g4 = Position::on(g4_board).game();
    g4.act(ATTACK_0);
    g4.act(target(OPP_BENCH));
    assert_eq!(g4.damage(OPP_BENCH), 0);
    assert_eq!(pid("TEF", "194"), pid("TEF", "108"));
}

#[test]
fn tef_109_roaring_moon_vengeance_fletching_counts_ancient_discard() {
    let mut p = Position::vs(
        pmon("TEF 109", &["Darkness Energy", "Darkness Energy"]),
        pmon("TEF 120", &[]),
    );
    p.discard[0] = vec![
        printed("TEF 109"),
        printed("TEF 119"),
        printed("TEF 120"),
        card("Psychic Energy"),
    ];
    let mut g = p.game();
    g.act(ATTACK_0);
    // 70 + 10 * 3 Ancient cards = 100.
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn tef_110_forretress_spike_cannon_and_steel_tackle() {
    let mut g = Position::vs(
        pmon("TEF 110", &["Metal Energy", "Metal Energy", "Metal Energy"]).under(&["Pineco"]),
        pmon("TEF 120", &[]),
    )
    .game();
    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.flip(false);
    zero.flip(false);
    zero.flip(false);
    assert_eq!(zero.damage(OPP), 0);

    let mut three = g.fork();
    three.act(ATTACK_0);
    three.flip(true);
    three.flip(true);
    three.flip(true);
    assert_eq!(three.damage(OPP), 90);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.damage(0), 40);
}

#[test]
fn tef_111_scizor_ex_steel_wing_and_cross_breaker() {
    // On P1's turn, 50 damage is reduced by 50 -> 0.
    let mut g_red = Position::vs(
        pmon("TEF 111", &["Metal Energy", "Metal Energy"]).under(&["Scyther"]),
        pmon("TEF 116", &["Metal Energy", "Metal Energy"]),
    )
    .game();
    g_red.act(ATTACK_0);
    assert_eq!(g_red.damage(OPP), 70);
    g_red.act_p1(ATTACK_0);
    assert_eq!(g_red.damage(0), 0);

    // Cross Breaker discards up to 2 Energy providing Metal (including Legacy Energy TWM 167).
    let mut g2 = Position::vs(
        pmon("TEF 111", &["Metal Energy", "Legacy Energy"]).under(&["Scyther"]),
        pmon("TEF 108", &[]).under(&["Girafarig"]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.act(choose("Metal Energy"));
    g2.act(choose("Legacy Energy"));
    assert_eq!(g2.damage(OPP), 240);
    assert!(g2.energy(0).is_empty());

    // Discarding 0 deals 0.
    let mut g3 = Position::vs(
        pmon("TEF 111", &["Metal Energy", "Metal Energy"]).under(&["Scyther"]),
        pmon("TEF 120", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.act(Action::Done);
    assert_eq!(g3.damage(OPP), 0);
    assert_eq!(g3.energy(0).len(), 2);
    assert_eq!(pid("TEF", "195"), pid("TEF", "111"));
}

#[test]
fn tef_112_mawile_invite_and_strike_switches_and_hits_new_active() {
    let mut board = empty_board();
    board[0] = pmon("TEF 112", &["Metal Energy", "Metal Energy"]);
    board[OPP] = pmon("TEF 120", &[]);
    board[OPP_BENCH] = pmon("TEF 116", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("TEF", "116")));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // Without opposing Bench, Invite and Strike does nothing.
    let mut empty = Position::vs(
        pmon("TEF 112", &["Metal Energy", "Metal Energy"]),
        pmon("TEF 120", &[]),
    )
    .game();
    empty.act(ATTACK_0);
    assert_eq!(empty.damage(OPP), 0);
}

#[test]
fn tef_116_117_meltan_and_melmetal_attacks() {
    let mut g = Position::vs(
        pmon("TEF 116", &["Metal Energy", "Metal Energy"]),
        pmon("TEF 120", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(pid("TEF", "179"), pid("TEF", "116"));

    let mut g2 = Position::vs(
        pmon(
            "TEF 117",
            &[
                "Metal Energy",
                "Metal Energy",
                "Metal Energy",
                "Metal Energy",
                "Metal Energy",
            ],
        )
        .under_card(printed("TEF 116")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 230);
}

#[test]
fn tef_119_koraidon_primordial_beatdown_and_shred() {
    let mut board = empty_board();
    board[0] = pmon("TEF 119", &["Fire Energy", "Fighting Energy", "Metal Energy"]);
    board[OWN_BENCH] = pmon("TEF 109", &[]);
    board[OPP] = pmon("TEF 120", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    // 2 own Ancient Pokémon in play -> 60.
    assert_eq!(g.damage(OPP), 60);

    // Shred ignores PreventDamageAndEffectsHost on opponent's Active.
    let mut p = Position::vs(
        pmon("TEF 119", &["Fire Energy", "Fighting Energy", "Metal Energy"]),
        pmon("TEF 120", &[]),
    );
    p.effects
        .push(effect(EffectKind::PreventDamageAndEffectsHost, Seat::P1, Some(OPP), 0));
    let mut g2 = p.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 130);
}

#[test]
fn tef_120_koraidon_ex_retribution_strike_and_kaiser_tackle() {
    let mut g = Position::vs(
        pmon("TEF 120", &["Fire Energy", "Fighting Energy", "Fighting Energy"]).dmg(50),
        pmon("TEF 108", &[]).under(&["Girafarig"]),
    )
    .game();
    g.act(ATTACK_0);
    // 20 + 10 * 5 damage counters = 70 (blocked by Farigiraf ex? use non-Armor Tail opp below!).
    assert_eq!(g.damage(OPP), 0);

    let mut g2 = Position::vs(
        pmon("TEF 120", &["Fire Energy", "Fighting Energy", "Fighting Energy"]).dmg(50),
        pmon("TEF 119", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 70);

    let mut g4 = Position::vs(
        pmon("TEF 120", &["Fire Energy", "Fighting Energy", "Fighting Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g4.act(ATTACK_1);
    assert_eq!(g4.damage(OPP), 280);
    assert_eq!(g4.damage(0), 60);
}

#[test]
fn tef_121_miraidon_peak_acceleration_attaches_to_future_slots() {
    let mut board = empty_board();
    board[0] = pmon("TEF 121", &["Metal Energy"]);
    board[OWN_BENCH] = pmon("TEF 122", &[]);
    board[OPP] = pmon("TEF 120", &[]);
    let mut p = Position::on(board);
    p.deck[0] = vec![card("Lightning Energy"), card("Psychic Energy")];
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    g.act(choose("Psychic Energy"));
    g.act(target(OWN_BENCH));
    g.shuffle();
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(
        g.energy(OWN_BENCH),
        ids(&["Lightning Energy", "Psychic Energy"])
    );
}

#[test]
fn tef_122_miraidon_ex_repulsion_bolt_and_cyber_drive_lock() {
    let mut g_clean = Position::vs(
        pmon("TEF 122", &["Lightning Energy", "Psychic Energy", "Metal Energy"]),
        pmon("TEF 120", &[]),
    )
    .game();
    g_clean.act(ATTACK_0);
    assert_eq!(g_clean.damage(OPP), 60);

    let mut g_dmg = Position::vs(
        pmon("TEF 122", &["Lightning Energy", "Psychic Energy", "Metal Energy"]),
        pmon("TEF 120", &[]).dmg(10),
    )
    .game();
    g_dmg.act(ATTACK_0);
    assert_eq!(g_dmg.damage(OPP), 170);

    let mut g = Position::vs(
        pmon("TEF 122", &["Lightning Energy", "Psychic Energy", "Metal Energy"]),
        pmon("TEF 120", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 220);
    assert!(!g.state.active_effects_view().is_empty());
    g.act_p1(Action::EndTurn);
    // On P0's next turn, Cyber Drive (ATTACK_1) is locked while Repulsion Bolt (ATTACK_0) stays legal.
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn tef_124_lickitung_tongue_pull_reveals_and_benches_up_to_two() {
    let mut p = Position::vs(
        pmon("TEF 124", &["Metal Energy"]),
        pmon("TEF 120", &[]),
    );
    p.hand[1] = vec![
        printed("TEF 100"),
        printed("TEF 102"),
        printed("TEF 116"),
        card("Psychic Energy"),
    ];
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("TEF", "100")));
    g.act(choose_def(pid("TEF", "102")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("TEF", "100")));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("TEF", "102")));
    // Capped at 2: third Basic stays in opponent's hand (+1 auto-draw at start of P1's turn).
    assert_eq!(g.opp_view().own_hand.len(), 3);
    assert!(g.opp_view().own_hand.contains(&pid("TEF", "116")));
    assert_eq!(pid("TEF", "180"), pid("TEF", "124"));
}

// Note:
// - `tef_134_*` requires `Pidove` in the compiled pool (in `needs_engine_primitives` for TEF/133).

#[test]
fn tef_125_lickilicky_body_slam_and_tonguenado() {
    let defender = mon("Raging Bolt ex", &[]);
    let mut g = Position::vs(
        pmon("TEF 125", &["Psychic Energy", "Psychic Energy"]).under(&["Lickitung"]),
        defender,
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.conditions(OPP), COND_PARALYZED);

    let mut g_tails = Position::vs(
        pmon("TEF 125", &["Psychic Energy", "Psychic Energy"]).under(&["Lickitung"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g_tails.act(ATTACK_0);
    g_tails.flip(false);
    assert_eq!(g_tails.damage(OPP), 50);
    assert_eq!(g_tails.conditions(OPP), 0);

    let mut g_four = Position::vs(
        pmon(
            "TEF 125",
            &[
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under(&["Lickitung"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g_four.act(ATTACK_1);
    g_four.resolve(&[HEADS, TAILS, HEADS, HEADS]);
    assert_eq!(g_four.damage(OPP), 210);
}

#[test]
fn tef_127_noctowl_talon_hunt_searches_any_two_privately() {
    let mut pos = Position::vs(
        pmon("TEF 127", &["Psychic Energy", "Psychic Energy"]).under(&["Hoothoot"]),
        mon("Raging Bolt ex", &[]),
    );
    pos.deck[0] = cards(&["Master Ball", "Psychic Energy", "Raging Bolt ex"]);
    let mut g = pos.game();
    let mut decline = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    g.act(count(1));
    assert!(!g.legal(Action::Done));
    g.act(choose("Master Ball"));
    assert!(g.legal(Action::Done));
    g.act(choose("Raging Bolt ex"));
    g.settle();
    assert!(g.hand().contains(&pid("TEF", "153")));
    assert!(g.hand().contains(&id("Raging Bolt ex")));
    assert!(g.revealed().is_empty());

    // Declining skips viewing and shuffling.
    decline.act(ATTACK_0);
    decline.act(count(0));
    assert_eq!(decline.settle(), 0);
    assert_eq!(decline.hand().len(), 0);
}

#[test]
fn tef_130_skitty_call_for_family_and_empty_deck() {
    let mut pos = Position::vs(pmon("TEF 130", &["Psychic Energy"]), mon("Raging Bolt ex", &[]));
    pos.deck[0] = cards(&["Raging Bolt ex"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Raging Bolt ex"));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Raging Bolt ex")));

    let mut empty = Position::vs(pmon("TEF 130", &["Psychic Energy"]), mon("Raging Bolt ex", &[]));
    empty.pad = Pad::Discard;
    empty.deck[1] = cards(&["Psychic Energy"; 4]);
    let mut g_empty = empty.game();
    assert_eq!(g_empty.deck_len(), 0);
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.state.phase(), Phase::Main);
}

#[test]
fn tef_131_delcatty_tail_trickery_and_energy_blender() {
    let mut g = Position::vs(
        pmon("TEF 131", &["Psychic Energy"]).under(&["Skitty"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.conditions(OPP), COND_CONFUSED);

    let mut board = empty_board();
    board[0] = pmon(
        "TEF 131",
        &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
    )
    .under(&["Skitty"]);
    board[OWN_BENCH] = mon("Raging Bolt ex", &[]);
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut g_move = Position::on(board).game();
    g_move.act(ATTACK_1);
    assert_eq!(g_move.damage(OPP), 110);
    // Mode 1 moves energy; choose 1 card to move from Active to Bench, then finish with Done.
    g_move.act(count(1));
    g_move.act(target(0));
    g_move.act(choose("Psychic Energy"));
    g_move.act(target(OWN_BENCH));
    g_move.act(Action::Done);
    assert_eq!(g_move.energy(0).len(), 2);
    assert_eq!(g_move.energy(OWN_BENCH).len(), 1);
    assert_eq!(g_move.state.phase(), Phase::Main);
}

#[test]
fn tef_132_chatot_a_cappella_benches_up_to_three() {
    let mut pos = Position::vs(pmon("TEF 132", &["Psychic Energy"]), mon("Raging Bolt ex", &[]));
    pos.deck[0] = cards(&["Raging Bolt ex", "Flutter Mane", "Iron Crown ex"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Raging Bolt ex"));
    g.act(choose("Flutter Mane"));
    g.act(choose("Iron Crown ex"));
    g.settle();
    let benched: Vec<_> = (OWN_BENCH..OWN_BENCH + 3)
        .filter_map(|s| g.slot_def(s))
        .collect();
    assert_eq!(benched.len(), 3);
}


#[test]
fn tef_136_minccino_cleaning_up_discards_two_opp_tools() {
    let mut board = empty_board();
    board[0] = pmon("TEF 136", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = mon("Raging Bolt ex", &[]).tools(&["Hero's Cape"]);
    board[OPP_BENCH] = mon("Flutter Mane", &[]).tools(&["Maximum Belt"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    g.act(target(OPP));
    g.act(target(OPP_BENCH));
    assert!(g.tools(OPP).is_empty());
    assert!(g.tools(OPP_BENCH).is_empty());
}

#[test]
fn tef_137_cinccino_special_roll_counts_special_energy_cards_only() {
    let mut g = Position::vs(
        pmon("TEF 137", &["Mist Energy", "Neo Upper Energy", "Psychic Energy"])
            .under(&["Minccino"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    // 2 Special Energy cards (Mist + Neo Upper) = 140; Basic Psychic Energy does not count.
    assert_eq!(g.damage(OPP), 140);

    let mut g_none = Position::vs(
        pmon("TEF 137", &["Psychic Energy", "Psychic Energy"]).under(&["Minccino"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g_none.act(ATTACK_1);
    assert_eq!(g_none.damage(OPP), 0);
}

#[test]
fn tef_138_drampa_raging_cannon_bench_damage_gate() {
    // 0 bench -> base 100
    let mut g0 = Position::vs(
        pmon("TEF 138", &["Psychic Energy"; 3]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    g0.act(ATTACK_1);
    assert_eq!(g0.damage(OPP), 100);

    // 1 damaged + 1 undamaged bench -> base 100
    let mut b_mixed = empty_board();
    b_mixed[0] = pmon("TEF 138", &["Psychic Energy"; 3]);
    b_mixed[OWN_BENCH] = mon("Flutter Mane", &[]).dmg(10);
    b_mixed[OWN_BENCH + 1] = mon("Raging Bolt ex", &[]);
    b_mixed[OPP] = mon("Raging Bolt ex", &[]);
    let mut g_mixed = Position::on(b_mixed).game();
    g_mixed.act(ATTACK_1);
    assert_eq!(g_mixed.damage(OPP), 100);

    // All bench damaged -> 220
    let mut b_all = empty_board();
    b_all[0] = pmon("TEF 138", &["Psychic Energy"; 3]);
    b_all[OWN_BENCH] = mon("Flutter Mane", &[]).dmg(10);
    b_all[OWN_BENCH + 1] = mon("Raging Bolt ex", &[]).dmg(20);
    b_all[OPP] = mon("Raging Bolt ex", &[]);
    let mut g_all = Position::on(b_all).game();
    g_all.act(ATTACK_1);
    assert_eq!(g_all.damage(OPP), 220);
}

#[test]
fn tef_139_iron_jugulis_automated_combat_places_counters_even_on_ko() {
    let mut board = empty_board();
    board[0] = mon("Raging Bolt ex", &["Lightning Energy", "Fighting Energy"]);
    board[OPP] = pmon("TEF 139", &[]).dmg(100);
    board[OPP_BENCH] = mon("Flutter Mane", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    // Discard 1 Basic Energy from Raging Bolt ex for 70 damage -> KOs Iron Jugulis (30 HP left).
    g.act(target(0));
    g.act(choose("Lightning Energy"));
    g.act(Action::Done);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn tef_141_awakening_drum_draws_per_ancient_in_play() {
    let mut board = empty_board();
    board[0] = mon("Flutter Mane", &[]);
    board[OWN_BENCH] = mon("Raging Bolt ex", &[]);
    board[OWN_BENCH + 1] = mon("Iron Crown ex", &[]); // Future, must not count
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("TEF 141")];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play_card(printed("TEF 141")));
    assert_eq!(g.hand().len(), 2);
    assert_eq!(g.deck_len(), deck_before - 2);
    assert!(lookup_card(&PrintingId::new("TEF", "141")).unwrap().is_ace_spec);
}

#[test]
fn tef_143_boxed_order_searches_items_and_ends_turn() {
    let mut pos = Position::vs(mon("Raging Bolt ex", &[]), mon("Raging Bolt ex", &[]));
    pos.hand[0] = vec![printed("TEF 143")];
    pos.deck[0] = cards(&["Master Ball", "Buddy-Buddy Poffin"]);
    let mut g = pos.game();
    g.act(play_card(printed("TEF 143")));
    g.act(choose("Master Ball"));
    g.act(choose("Buddy-Buddy Poffin"));
    g.settle();
    assert!(g.hand().contains(&pid("TEF", "153")));
    assert!(g.hand().contains(&id("Buddy-Buddy Poffin")));
    assert_eq!(g.revealed().len(), 2);
    assert_eq!(g.state.active_seat(), Seat::P1);

    // Selecting 0 Items still ends the turn.
    let mut pos0 = Position::vs(mon("Raging Bolt ex", &[]), mon("Raging Bolt ex", &[]));
    pos0.hand[0] = vec![printed("TEF 143")];
    pos0.deck[0] = cards(&["Master Ball"]);
    let mut g0 = pos0.game();
    g0.act(play_card(printed("TEF 143")));
    g0.act(Action::Done);
    g0.settle();
    assert_eq!(g0.state.active_seat(), Seat::P1);

    // Unplayable when deck is empty.
    let mut empty = Position::vs(mon("Raging Bolt ex", &[]), mon("Raging Bolt ex", &[]));
    empty.hand[0] = vec![printed("TEF 143")];
    empty.pad = Pad::Discard;
    let g_empty = empty.game();
    assert!(!g_empty.legal(play_card(printed("TEF 143"))));
}

#[test]
fn tef_149_future_booster_energy_capsule_future_only() {
    let mut board = empty_board();
    board[0] = pmon("TEF 139", &["Psychic Energy"; 3]).tools(&["Future Booster Energy Capsule"]);
    board[OWN_BENCH] = mon("Raging Bolt ex", &[]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut g = Position::on(board).game();
    assert_eq!(g.state.effective_retreat_cost(&g.spec, 0), 0);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130); // 110 + 20

    // Non-Future host gets neither free retreat nor +20 damage.
    let mut g_non = Position::vs(
        mon("Flutter Mane", &["Psychic Energy"; 3]).tools(&["Future Booster Energy Capsule"]),
        mon("Raging Bolt ex", &[]),
    )
    .game();
    assert_eq!(g_non.state.effective_retreat_cost(&g_non.spec, 0), 1);
    g_non.act(ATTACK_0);
    assert_eq!(g_non.damage(OPP), 90);
}

#[test]
fn tef_153_master_ball_ace_spec_searches_any_pokemon() {
    let mut pos = Position::vs(mon("Raging Bolt ex", &[]), mon("Raging Bolt ex", &[]));
    pos.hand[0] = vec![printed("TEF 153")];
    pos.deck[0] = cards(&["Raging Bolt ex", "Master Ball"]);
    let mut g = pos.game();
    assert!(lookup_card(&PrintingId::new("TEF", "153")).unwrap().is_ace_spec);
    g.act(play_card(printed("TEF 153")));
    assert_eq!(g.choices(), vec![id("Raging Bolt ex")]);
    g.act(choose("Raging Bolt ex"));
    g.settle();
    assert_eq!(g.hand(), vec![id("Raging Bolt ex")]);
    assert_eq!(g.revealed(), vec![id("Raging Bolt ex")]);
}

#[test]
fn tef_158_reboot_pod_attaches_mandatory_basic_energy_to_future_slots() {
    let mut board = empty_board();
    board[0] = mon("Iron Crown ex", &[]);
    board[OWN_BENCH] = pmon("TEF 139", &[]);
    board[OWN_BENCH + 1] = mon("Raging Bolt ex", &[]); // Ancient, not eligible
    board[OPP] = mon("Raging Bolt ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("TEF 158")];
    pos.discard[0] = cards(&["Psychic Energy", "Lightning Energy"]);
    let mut g = pos.game();
    assert!(lookup_card(&PrintingId::new("TEF", "158")).unwrap().is_ace_spec);
    g.act(play_card(printed("TEF 158")));
    // Both Future slots must receive 1 Basic Energy; Raging Bolt ex is excluded; Done not offered early.
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    assert!(!g.legal(Action::Done));
    g.act(target(0));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    assert!(!g.legal(Action::Done));
    g.act(target(OWN_BENCH));
    g.act(choose("Lightning Energy"));
    assert_eq!(g.energy(0), vec![id("Psychic Energy")]);
    assert_eq!(g.energy(OWN_BENCH), vec![id("Lightning Energy")]);
    assert!(g.energy(OWN_BENCH + 1).is_empty());

    // Unplayable with no Basic Energy in discard.
    let mut no_energy = Position::vs(mon("Iron Crown ex", &[]), mon("Raging Bolt ex", &[]));
    no_energy.hand[0] = vec![printed("TEF 158")];
    let g_none = no_energy.game();
    assert!(!g_none.legal(play_card(printed("TEF 158"))));
}
