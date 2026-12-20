//! `PRE` card behavior tests.

use crate::test_harness::*;

#[test]
fn pre_1_exeggcute_ram_deals_thirty() {
    let mut g = Position::vs(
        pmon("PRE 1", &["Grass Energy", "Psychic Energy"]),
        pmon("DLR 53", &[]).dmg(0),
    )
    .game();
    g.act(ATTACK_0);
    // Groudon (DLR 53) is weak to Grass: 30 * 2 = 60.
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pre_2_exeggutor_mega_drain_heals_thirty_and_solar_beam_deals_one_thirty() {
    let mut g = Position::vs(
        pmon("PRE 2", &["Grass Energy", "Grass Energy", "Psychic Energy"])
            .under_card(printed("PRE 1"))
            .dmg(50),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 20);

    let mut g = Position::vs(
        pmon("PRE 2", &["Grass Energy", "Grass Energy", "Psychic Energy"])
            .under_card(printed("PRE 1")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
}

#[test]
fn pre_3_pinsir_slash_deals_sixty() {
    let mut g = Position::vs(
        pmon("PRE 3", &["Grass Energy", "Psychic Energy"]),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pre_5_leafeon_leaflet_blessings_attaches_and_heals_bench() {
    let mut pos = Position::vs(
        pmon("PRE 5", &["Psychic Energy"]).under_card(printed("DLR 78")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 53", &[]).dmg(100);
    pos.hand[0] = cards(&["Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    if g.legal(target(OWN_BENCH)) {
        g.act(target(OWN_BENCH));
    }
    if g.legal(choose("Grass Energy")) {
        g.act(choose("Grass Energy"));
    }
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.energy(OWN_BENCH), ids(&["Grass Energy"]));
    assert!(g.hand().is_empty());

    // No Basic Grass Energy in hand: safe no-op.
    let mut pos = Position::vs(
        pmon("PRE 5", &["Psychic Energy"]).under_card(printed("DLR 78")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 53", &[]).dmg(80);
    pos.hand[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OWN_BENCH), 80);
    assert!(g.energy(OWN_BENCH).is_empty());
}

#[test]
fn pre_7_cottonee_triple_spin_scales_by_heads() {
    for (coins, expected) in [
        (&[TAILS, TAILS, TAILS][..], 0),
        (&[HEADS, TAILS, HEADS][..], 20),
        (&[HEADS, HEADS, HEADS][..], 30),
    ] {
        let mut g = Position::vs(
            pmon("PRE 7", &["Grass Energy"]),
            pmon("MEG 22", &[]).under_printings(["MEG 21"]),
        )
        .game();
        g.act(ATTACK_0);
        g.resolve(coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn pre_8_whimsicott_wafting_heal_heals_and_discards_only_when_damaged_grass() {
    // Damaged Active Grass: accepting heals all damage and discards all Energy.
    let mut pos = Position::vs(
        pmon("PRE 3", &["Grass Energy", "Fire Energy"]).dmg(90),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("PRE 7", &[]);
    pos.hand[0] = vec![printed("PRE 8")];
    let mut g = pos.game();
    let mut declined = g.fork();
    g.act(Action::Evolve {
        def_id: pid("PRE", "8"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    if g.legal(target(0)) {
        g.act(target(0));
    }
    assert_eq!(g.damage(0), 0);
    assert!(g.energy(0).is_empty());
    assert_eq!(sorted(g.discard()), ids(&["Grass Energy", "Fire Energy"]));

    // Declining leaves damage and Energy intact.
    declined.act(Action::Evolve {
        def_id: pid("PRE", "8"),
        slot: OWN_BENCH as u8,
    });
    declined.act(count(0));
    assert_eq!(declined.damage(0), 90);
    assert_eq!(declined.energy(0), ids(&["Fire Energy", "Grass Energy"]));

    // Undamaged Active Grass: trigger must not offer a vacuous heal/discard.
    let mut pos = Position::vs(
        pmon("PRE 3", &["Grass Energy"]).dmg(0),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("PRE 7", &[]);
    pos.hand[0] = vec![printed("PRE 8")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("PRE", "8"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), ids(&["Grass Energy"]));

    // Damaged Active non-Grass: trigger must not fire.
    let mut pos = Position::vs(
        pmon("PRE 15", &["Fire Energy"]).dmg(30),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("PRE 7", &[]);
    pos.hand[0] = vec![printed("PRE 8")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("PRE", "8"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.damage(0), 30);
    assert_eq!(g.energy(0), ids(&["Fire Energy"]));
}

#[test]
fn pre_13_flareon_discards_on_heads_and_doubles_against_rule_box() {
    let flareon = || {
        pmon("PRE 13", &["Fire Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["DLR 78"])
    };
    let mut g = Position::vs(flareon(), pmon("DLR 53", &["Water Energy"])).game();
    let mut tails = g.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);
    assert!(g.energy(OPP).is_empty());

    tails.act(ATTACK_0);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 30);
    assert_eq!(tails.energy(OPP), ids(&["Water Energy"]));

    // Non-ex: 90.
    let mut g = Position::vs(flareon(), pmon("DLR 53", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);

    // ex: 180.
    let mut g = Position::vs(flareon(), pmon("ASC 142", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 180);
}

#[test]
fn pre_16_pyroar_flame_tackle_locks_attacker_next_turn() {
    let mut g = Position::vs(
        pmon("PRE 16", &["Fire Energy", "Fire Energy", "Psychic Energy"])
            .under_card(printed("PRE 15")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
    assert!(g.state.active_effects_view().iter().any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P0 && e.subject_slot == Some(0)));
}

#[test]
fn pre_17_hearthflame_ogerpon_ex_scales_with_self_damage_and_discards_vs_evolution() {
    let ogerpon = || pmon("PRE 17", &["Fire Energy", "Fire Energy", "Fire Energy"]);
    let mut g = Position::vs(
        ogerpon().dmg(60),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_0);
    // 6 damage counters * 20 = 120.
    assert_eq!(g.damage(OPP), 120);

    // Against Evolution (MEG 22 Mega Camerupt ex): 280 and discard all Energy.
    let mut g = Position::vs(
        ogerpon(),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.discard(), ids(&["Fire Energy", "Fire Energy", "Fire Energy"]));

    // Against Basic (DLR 53 Groudon): 140 and keep all Energy.
    let mut g = Position::vs(ogerpon(), pmon("DLR 53", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.energy(0).len(), 3);
}

#[test]
fn pre_18_slowpoke_water_gun_and_tail_whap_are_distinct_from_scr_57() {
    let mut g = Position::vs(
        pmon("PRE 18", &["Water Energy", "Psychic Energy"]),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    assert_ne!(pid("PRE", "18"), pid("SCR", "57"));
    g.act(ATTACK_0);
    // Mega Camerupt ex is weak to Water: 10 * 2 = 20.
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn pre_22_vaporeon_spiral_drain_and_fighting_whirlpool() {
    let vaporeon = || {
        pmon("PRE 22", &["Water Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DLR 78"))
            .dmg(40)
    };
    let mut g = Position::vs(vaporeon(), pmon("DLR 53", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);

    let mut g = Position::vs(vaporeon(), pmon("ASC 142", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 180);
}

#[test]
fn pre_23_vaporeon_ex_severe_squall_hits_each_opp_ex_ignoring_wr_and_respects_tera_bench() {
    let mut pos = Position::vs(
        pmon("PRE 23", &["Water Energy", "Psychic Energy"]).under_card(printed("DLR 78")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]), // Fire ex (weak Water) -> must still take 60, NOT 120.
    );
    pos.board[OPP_BENCH] = pmon("ASC 142", &[]); // Darkness ex -> 60.
    pos.board[OPP_BENCH + 1] = pmon("PRE 6", &[]).under_printings(["DLR 78"]); // Tera ex on bench -> 0.
    pos.board[OPP_BENCH + 2] = pmon("DLR 53", &[]); // Non-ex -> 0.
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(OPP_BENCH), 60);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
    assert_eq!(g.damage(OPP_BENCH + 2), 0);
    assert_eq!(pid("PRE", "23"), pid("PRE", "149"));

    // Aquamarine deals 280 and applies CantAttack.
    let mut g = Position::vs(
        pmon("PRE 23", &["Fire Energy", "Water Energy", "Lightning Energy"])
            .under_card(printed("DLR 78")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280);
    assert!(g.state.active_effects_view().iter().any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P0 && e.subject_slot == Some(0)));
}

#[test]
fn pre_24_suicune_overrun_hits_active_and_one_bench() {
    let mut pos = Position::vs(
        pmon("PRE 24", &["Psychic Energy", "Psychic Energy"]),
        pmon("DLR 53", &[]),
    );
    pos.board[OPP_BENCH] = pmon("ASC 142", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    if g.legal(target(OPP_BENCH)) {
        g.act(target(OPP_BENCH));
    }
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 30);
}

#[test]
fn pre_28_pikachu_ex_thunder_deals_recoil() {
    let mut g = Position::vs(
        pmon("PRE 28", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 220);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn pre_29_jolteon_linear_attack_and_fighting_lightning() {
    let mut pos = Position::vs(
        pmon("PRE 29", &["Lightning Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DLR 78")),
        pmon("DLR 53", &[]),
    );
    pos.board[OPP_BENCH] = pmon("ASC 142", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH), 30);

    let mut g = Position::vs(
        pmon("PRE 29", &["Lightning Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DLR 78")),
        pmon("ASC 142", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 180);
}

#[test]
fn pre_30_jolteon_ex_flashing_spear_scales_with_bench_basic_energy_discards() {
    let mut pos = Position::vs(
        pmon("PRE 30", &["Lightning Energy", "Psychic Energy"]).under_card(printed("DLR 78")),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 53", &["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    let mut skip = g.fork();

    // Discard 0: base 60.
    skip.act(ATTACK_0);
    if skip.legal(Action::Done) {
        skip.act(Action::Done);
    }
    assert_eq!(skip.damage(OPP), 60);
    assert_eq!(skip.energy(OWN_BENCH).len(), 2);

    // Discard 2: 60 + 2 * 90 = 240.
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 240);
    assert!(g.energy(OWN_BENCH).is_empty());
    assert_eq!(pid("PRE", "30"), pid("PRE", "153"));
}

#[test]
fn pre_33_espeon_psychic_assault_and_psy_bolt() {
    let espeon = || {
        pmon("PRE 33", &["Psychic Energy", "Psychic Energy"]).under_card(printed("DLR 78"))
    };
    let mut g = Position::vs(
        espeon(),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]).dmg(40),
    )
    .game();
    g.act(ATTACK_0);
    // 40 pre-existing + 30 + (4 * 10) = 110.
    assert_eq!(g.damage(OPP), 110);

    let mut g = Position::vs(
        espeon(),
        pmon("MEG 22", &[]).under_printings(["MEG 21"]),
    )
    .game();
    let mut tails = g.fork();
    g.act(ATTACK_1);
    g.resolve(&[HEADS]);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.conditions(OPP) & COND_PARALYZED, COND_PARALYZED);

    tails.act(ATTACK_1);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 60);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn pre_38_39_spritzee_and_aromatisse_confuse() {
    let mut board = empty_board();
    board[0] = pmon("PRE 38", &["Psychic Energy"]);
    board[OPP] = pmon("PRE 47", &[]); // Larvitar 70 HP, neutral to Psychic
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    let mut board = empty_board();
    board[0] = pmon("PRE 39", &["Psychic Energy", "Fire Energy"]).under_card(printed("PRE 38"));
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]); // Hippowdon 150 HP, neutral to Psychic
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.conditions(OPP), COND_CONFUSED);
}

#[test]
fn pre_40_sylveon_safeguard_blocks_ex_but_not_single_prizer() {
    // Opposing ex attack deals 0 damage.
    let mut board = empty_board();
    board[0] = pmon("PRE 56", &["Fighting Energy", "Fighting Energy", "Psychic Energy"]); // 200 dmg ex
    board[OPP] = pmon("PRE 40", &[]).under(&["Eevee"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);

    // Opposing non-ex attack still deals damage normally (90 dmg vs 120 HP Sylveon).
    let mut board = empty_board();
    board[0] = pmon("PRE 53", &["Fighting Energy", "Fire Energy", "Fire Energy"]).under_printings(["PRE 52"]);
    board[OPP] = pmon("PRE 40", &[]).under(&["Eevee"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn pre_42_scream_tail_roaring_scream_wr_on_active_not_bench() {
    // Active weak to Psychic (Fighting-weak): 3 counters * 20 = 60 -> 120 with Weakness.
    let mut board = empty_board();
    board[0] = pmon("PRE 42", &["Psychic Energy", "Fire Energy"]).dmg(30);
    board[OPP] = pmon("PRE 55", &[]); // Great Tusk 140 HP, weak Psychic
    board[OPP_BENCH] = pmon("PRE 55", &[]); // same Pokemon on Bench: no Weakness
    let mut g = Position::on(board).game();

    let mut active_hit = g.fork();
    active_hit.act(ATTACK_1);
    active_hit.act(target(OPP));
    assert_eq!(active_hit.damage(OPP), 120);

    g.act(ATTACK_1);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 60);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn pre_45_fezandipiti_adrena_pheromone_and_energy_feather() {
    // Energy Feather: 30 per Energy attached.
    let mut board = empty_board();
    board[0] = pmon("PRE 45", &["Psychic Energy", "Darkness Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]); // 150 HP, neutral to Psychic
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);

    // Adrena-Pheromone with Darkness Energy: heads prevents damage, tails takes damage.
    let mut board = empty_board();
    board[0] = pmon("PRE 52", &["Fire Energy", "Fire Energy", "Fire Energy"]); // Tackle 70
    board[OPP] = pmon("PRE 45", &["Darkness Energy"]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 0);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 70);

    // Without Darkness Energy: no coin flip, takes 70 immediately.
    let mut board = empty_board();
    board[0] = pmon("PRE 52", &["Fire Energy", "Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 45", &["Psychic Energy"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn pre_46_iron_boulder_adjusted_horn_requires_equal_hand_sizes() {
    let mut board = empty_board();
    board[0] = pmon("PRE 46", &["Psychic Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 56", &[]); // Sandy Shocks ex 220 HP, neutral to Psychic
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    pos.hand[1] = cards(&["Fire Energy", "Water Energy"]);
    let mut equal = pos.game();
    equal.act(ATTACK_0);
    assert_eq!(equal.damage(OPP), 170);

    pos.hand[1] = cards(&["Fire Energy"]);
    let mut unequal = pos.game();
    unequal.act(ATTACK_0);
    assert_eq!(unequal.damage(OPP), 0);
}

#[test]
fn pre_47_48_larvitar_and_pupitar_plain_attacks() {
    let mut board = empty_board();
    board[0] = pmon("PRE 47", &["Fire Energy"]);
    board[OPP] = pmon("PRE 48", &[]).under_card(printed("PRE 47"));
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut board = empty_board();
    board[0] = pmon("PRE 48", &["Fire Energy", "Fire Energy", "Fire Energy"]).under_card(printed("PRE 47"));
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pre_49_groudon_swelling_power_and_magma_purge() {
    // Swelling Power attaches 1 Basic Fighting Energy from hand to any own Pokemon.
    let mut board = empty_board();
    board[0] = pmon("PRE 49", &["Fire Energy"]);
    board[OWN_BENCH] = pmon("PRE 47", &[]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fighting Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fighting Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fighting Energy"]));

    // Swelling Power with no Basic Fighting Energy in hand is a clean no-op.
    let mut board = empty_board();
    board[0] = pmon("PRE 49", &["Fire Energy"]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.energy(0), ids(&["Fire Energy"]));

    // Magma Purge discards up to 4 Energy cards across own board for 60 each.
    let mut board = empty_board();
    board[0] = pmon("PRE 49", &["Fighting Energy", "Fighting Energy", "Fire Energy"]);
    board[OWN_BENCH] = pmon("PRE 47", &["Water Energy"]);
    board[OPP] = pmon("PRE 56", &[]); // 220 HP, neutral to Fighting
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    g.act(target(0));
    g.act(choose("Fighting Energy"));
    g.act(target(0));
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.discard().len(), 3);
}

#[test]
fn pre_52_53_hippopotas_and_hippowdon_plain_attacks() {
    let mut board = empty_board();
    board[0] = pmon("PRE 52", &["Fire Energy", "Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 53", &[]).under_card(printed("PRE 52"));
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);

    let mut board = empty_board();
    board[0] = pmon("PRE 53", &["Fighting Energy", "Fire Energy", "Fire Energy", "Fire Energy"]).under_card(printed("PRE 52"));
    board[OPP] = pmon("PRE 56", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
}

#[test]
fn pre_55_great_tusk_land_collapse_mills_1_or_4_with_ancient_supporter() {
    let mut board = empty_board();
    board[0] = pmon("PRE 55", &["Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut pos = Position::on(board);
    pos.deck[1] = cards(&["Fire Energy", "Water Energy", "Grass Energy", "Psychic Energy", "Darkness Energy"]);
    let mut base = pos.game();
    base.act(ATTACK_0);
    assert_eq!(base.opp_view().own_discard.len(), 1);

    // Actually play Ancient Supporter PRE/120 (Professor Sada's Vitality) so trait propagation is verified live.
    let mut live_board = empty_board();
    live_board[0] = pmon("PRE 55", &["Fire Energy", "Fire Energy"]);
    live_board[OWN_BENCH] = pmon("PRE 42", &[]);
    live_board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut live = Position::on(live_board);
    live.hand[0] = vec![printed("PRE 120")];
    live.discard[0] = cards(&["Fighting Energy"]);
    live.deck[1] = cards(&["Fire Energy", "Water Energy", "Grass Energy", "Psychic Energy", "Darkness Energy", "Metal Energy"]);
    live.pad = Pad::Lost;
    live.deck[0] = cards(&["Fire Energy"; 4]);
    let mut ancient = live.game();
    ancient.act(play_card(printed("PRE 120")));
    ancient.act(target(OWN_BENCH));
    ancient.act(choose("Fighting Energy"));
    ancient.act(ATTACK_0);
    assert_eq!(ancient.opp_view().own_discard.len(), 4);
    assert_eq!(ancient.opp_view().own_deck_len, 1); // 6 - 4 milled - 1 P1 turn-start draw
}

#[test]
fn pre_56_sandy_shocks_ex_magnetic_absorption_and_earthen_spike_lock() {
    // Blocked while opponent has 5 Prizes.
    let mut board = empty_board();
    board[0] = pmon("PRE 56", &["Fighting Energy", "Fighting Energy", "Fire Energy"]);
    board[OPP] = pmon("PRE 56", &[]); // 220 HP, survives 200
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Fighting Energy"]);
    pos.prizes[1] = cards(&["Psychic Energy"; 5]);
    assert!(!pos.game().legal(ability(0)));

    // Usable at 4 Prizes; Earthen Spike deals 200 and locks next own turn attack.
    pos.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Fighting Energy"));
    assert_eq!(g.energy(0).len(), 4);
    assert!(g.discard().is_empty());

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 200);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
}

#[test]
fn pre_59_umbreon_feint_attack_ignores_effects_and_wr() {
    // Sylveon (PRE 40) Safeguard or Tera bench shield: Feint Attack ignores effects and W/R.
    let mut board = empty_board();
    board[0] = pmon("PRE 59", &["Darkness Energy"]).under(&["Eevee"]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    board[OPP_BENCH] = pmon("PRE 6", &[]).under(&["Eevee"]); // Tera Leafeon ex on Bench
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 50);

    // Also ignores Weakness on Active (PRE 42 Scream Tail is weak Darkness).
    let mut board = empty_board();
    board[0] = pmon("PRE 59", &["Darkness Energy"]).under(&["Eevee"]);
    board[OPP] = pmon("PRE 42", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn pre_61_62_sneasel_and_houndour_plain_attacks() {
    let mut board = empty_board();
    board[0] = pmon("PRE 61", &["Darkness Energy"]);
    board[OPP] = pmon("PRE 62", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    let mut board = empty_board();
    board[0] = pmon("PRE 62", &["Darkness Energy"]);
    board[OPP] = pmon("PRE 61", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn pre_63_houndoom_call_to_muster_searches_and_splits_two_basic_energy() {
    let mut board = empty_board();
    board[0] = pmon("PRE 63", &["Darkness Energy"]).under_card(printed("PRE 62"));
    board[OWN_BENCH] = pmon("PRE 61", &[]);
    board[OPP] = pmon("PRE 53", &[]).under_printings(["PRE 52"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(target(0));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));
    g.settle();
    assert_eq!(g.energy(0), ids(&["Darkness Energy", "Fire Energy"]));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Water Energy"]));
}

#[test]
fn pre_64_tyranitar_ex_grind_and_tyrannical_crush() {
    let mut g = Position::vs(
        pmon("PRE 64", &["Darkness Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["PRE 48", "PRE 47"]),
        pmon("PRE 76", &[]),
    )
    .game();
    g.act(ATTACK_0);
    // 3 Energy units * 50 = 150 (Snorlax ex PRE 76 has 260 HP, weak Fighting).
    assert_eq!(g.damage(OPP), 150);

    let mut pos = Position::vs(
        pmon("PRE 64", &["Darkness Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["PRE 48", "PRE 47"]),
        pmon("PRE 76", &[]),
    );
    pos.hand[1] = cards(&["Psychic Energy", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    g.settle();
    assert_eq!(g.opp_view().own_hand.len(), 2); // 2 - 1 discarded + 1 turn-start draw
    assert_eq!(g.opp_view().own_discard.len(), 1);
}

#[test]
fn pre_65_roaring_moon_vengeance_fletching_counts_ancient_in_discard() {
    let mut pos = Position::vs(
        pmon("PRE 65", &["Darkness Energy", "Darkness Energy"]),
        pmon("PRE 76", &[]),
    );
    pos.discard[0] = vec![printed("PRE 65"), printed("TEF 78"), card("Psychic Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    // 70 + 10 * 2 Ancient cards = 90 (Snorlax ex PRE 76 has Fighting weakness, not Grass).
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn pre_66_bronzor_distinct_from_tef_68() {
    assert_ne!(pid("PRE", "66"), pid("TEF", "68"));
    let mut g = Position::vs(
        pmon("PRE 66", &["Metal Energy", "Psychic Energy"]),
        pmon("PRE 76", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn pre_68_heatran_iron_buster_locks_own_next_turn_attack() {
    assert_ne!(pid("PRE", "68"), pid("TWM", "123"));
    let mut g = Position::vs(
        pmon("PRE 68", &["Metal Energy", "Metal Energy", "Psychic Energy"]),
        pmon("PRE 76", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn pre_76_snorlax_ex_toss_and_turn_press() {
    let base = Position::vs(
        pmon(
            "PRE 76",
            &[
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        ),
        pmon("PRE 64", &[]).under_printings(["PRE 48", "PRE 47"]),
    )
    .game();

    let mut all_tails = base.fork();
    all_tails.act(ATTACK_1);
    all_tails.resolve(&[TAILS, TAILS, TAILS]);
    assert_eq!(all_tails.damage(OPP), 0);

    let mut two_heads = base.fork();
    two_heads.act(ATTACK_1);
    two_heads.resolve(&[HEADS, TAILS, HEADS]);
    assert_eq!(two_heads.damage(OPP), 240);
}

#[test]
fn pre_83_84_buneary_and_lopunny_basic_and_evolve() {
    assert_ne!(pid("PRE", "83"), pid("MEG", "107"));
    assert_ne!(pid("PRE", "83"), pid("PFL", "83"));
    let mut g = Position::vs(
        pmon("PRE 84", &["Psychic Energy", "Psychic Energy"]).under_card(printed("PRE 83")),
        pmon("PRE 76", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn pre_87_shaymin_reflect_energy_moves_energy_to_bench() {
    assert_ne!(pid("PRE", "87"), pid("DRI", "10"));
    let mut board = empty_board();
    board[0] = pmon("PRE 87", &["Psychic Energy", "Darkness Energy"]);
    board[OWN_BENCH] = pmon("PRE 90", &[]);
    board[OPP] = pmon("PRE 76", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    g.act(choose("Darkness Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Darkness Energy"]));
}

#[test]
fn pre_88_furfrou_fur_coat_reduces_attack_damage_after_wr() {
    let mut g = Position::vs(
        pmon("PRE 88", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("PRE 76", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);

    // Opponent Snorlax ex uses Strength (80) into Furfrou's Fur Coat (-20) => 60.
    let mut def = Position::vs(
        pmon("PRE 76", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("PRE 88", &[]),
    )
    .game();
    def.act(ATTACK_0);
    assert_eq!(def.damage(OPP), 60);
}

#[test]
fn pre_89_hawlucha_rising_tackle_boosts_against_ex() {
    let mut vs_non_ex = Position::vs(
        pmon("PRE 89", &["Psychic Energy"]),
        pmon("PRE 66", &[]),
    )
    .game();
    vs_non_ex.act(ATTACK_0);
    assert_eq!(vs_non_ex.damage(OPP), 10);

    let mut vs_ex = Position::vs(
        pmon("PRE 89", &["Psychic Energy"]),
        pmon("PRE 76", &[]),
    )
    .game();
    vs_ex.act(ATTACK_0);
    assert_eq!(vs_ex.damage(OPP), 60);
}

#[test]
fn pre_90_91_noivern_ex_strafe_optional_switch_and_sonic_blast_recoil() {
    let mut board = empty_board();
    board[0] = pmon("PRE 91", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
        .under_card(printed("PRE 90"));
    board[OWN_BENCH] = pmon("PRE 66", &[]);
    board[OPP] = pmon("PRE 76", &[]);
    let base = Position::on(board).game();

    // Strafe: choose to stay (mode 0).
    let mut stay = base.fork();
    stay.act(ATTACK_0);
    stay.act(count(0));
    assert_eq!(stay.damage(OPP), 50);
    assert_eq!(stay.slot_def(0), Some(pid("PRE", "91")));

    // Strafe: choose to swap (mode 1).
    let mut swap = base.fork();
    swap.act(ATTACK_0);
    swap.act(count(1));
    swap.act(target(OWN_BENCH));
    assert_eq!(swap.damage(OPP), 50);
    assert_eq!(swap.slot_def(0), Some(pid("PRE", "66")));
    assert_eq!(swap.slot_def(OWN_BENCH), Some(pid("PRE", "91")));

    // Sonic Blast: 220 to opp Active, 30 recoil to self.
    let mut recoil = base.fork();
    recoil.act(ATTACK_1);
    assert_eq!(recoil.damage(OPP), 220);
    assert_eq!(recoil.damage(0), 30);
}

// Requires `use crate::test_harness::*;`.

#[test]
fn pre_106_earthen_vessel_discards_one_and_fetches_up_to_two_basic_energy() {
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Passimian");
    let vessel = printed("PRE 106");
    pos.hand[0] = vec![vessel];
    pos.deck[0] = cards(&["Fire Energy", "Grass Energy", "Enriching Energy"]);
    // Needs another card in hand to discard.
    assert!(!pos.game().legal(play_card(vessel)));

    pos.hand[0].push(card("Boss's Orders"));
    let mut empty = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    empty.hand[0] = vec![vessel, card("Boss's Orders")];
    empty.deck[0].clear();
    empty.pad = Pad::Discard;
    assert!(!empty.game().legal(play_card(vessel)));

    let mut g = pos.game();
    g.act(play_card(vessel));
    g.act(choose("Boss's Orders"));
    assert_eq!(g.choices(), ids(&["Fire Energy", "Grass Energy"]));
    assert!(g.legal(Action::Done));
    g.act(choose("Fire Energy"));
    g.act(choose("Grass Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Grass Energy"]));
    assert_eq!(sorted(g.discard()), sorted(vec![vessel.0, id("Boss's Orders")]));
}

#[test]
fn pre_109_friends_in_paldea_draws_three_and_aliases_137() {
    assert_eq!(pid("PRE", "109"), pid("PRE", "137"));
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    let friends = printed("PRE 109");
    pos.hand[0] = vec![friends];
    pos.deck[0] = cards(&["Fire Energy", "Grass Energy", "Psychic Energy"]);
    let mut empty = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    empty.hand[0] = vec![friends];
    empty.deck[0].clear();
    empty.pad = Pad::Discard;
    assert!(!empty.game().legal(play_card(friends)));

    let mut g = pos.game();
    g.act(play_card(friends));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Fire Energy", "Grass Energy", "Psychic Energy"])
    );
    assert_eq!(g.discard(), [friends.0]);
}

#[test]
fn pre_114_lacey_shuffles_and_draws_four_or_eight_and_aliases_175() {
    assert_eq!(pid("PRE", "114"), pid("PRE", "175"));
    let lacey = printed("PRE 114");

    // Opponent has 4 Prizes left: draw 4.
    let mut pos4 = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos4.filler = card("Psychic Energy");
    pos4.hand[0] = vec![lacey, card("Boss's Orders")];
    pos4.prizes[1] = vec![card("Psychic Energy"); 4];
    let mut g4 = pos4.game();
    let deck4 = g4.deck_len();
    g4.act(play_card(lacey));
    assert_eq!(g4.settle(), 1);
    assert_eq!(g4.view().phase, Phase::Main);
    assert_eq!(g4.hand().len(), 4);
    assert_eq!(g4.deck_len(), deck4 + 1 - 4);

    // Opponent has 3 Prizes left: draw 8.
    let mut pos3 = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos3.filler = card("Psychic Energy");
    pos3.hand[0] = vec![lacey, card("Boss's Orders")];
    pos3.prizes[1] = vec![card("Psychic Energy"); 3];
    let mut g3 = pos3.game();
    let deck3 = g3.deck_len();
    g3.act(play_card(lacey));
    assert_eq!(g3.settle(), 1);
    assert_eq!(g3.hand().len(), 8);
    assert_eq!(g3.deck_len(), deck3 + 1 - 8);

    // Empty other hand + nonempty deck: draws without shuffling.
    let mut solo = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    solo.filler = card("Psychic Energy");
    solo.hand[0] = vec![lacey];
    solo.prizes[1] = vec![card("Psychic Energy"); 4];
    let mut gs = solo.game();
    gs.act(play_card(lacey));
    assert_eq!(gs.settle(), 0);
    assert_eq!(gs.hand().len(), 4);
}

#[test]
fn pre_120_professor_sadas_vitality_attaches_to_distinct_ancient_and_draws_three() {
    let sada = printed("PRE 120");
    // Unplayable without an Ancient Pokémon in play.
    let mut no_ancient = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    no_ancient.hand[0] = vec![sada];
    no_ancient.discard[0] = cards(&["Fire Energy"]);
    assert!(!no_ancient.game().legal(play_card(sada)));

    // Unplayable without Basic Energy in discard (Special Energy does not count).
    let mut no_basic = Position::vs(mon("Brute Bonnet", &[]), mon("Passimian", &[]));
    no_basic.hand[0] = vec![sada];
    no_basic.discard[0] = cards(&["Enriching Energy"]);
    assert!(!no_basic.game().legal(play_card(sada)));

    let mut pos = Position::vs(mon("Brute Bonnet", &[]), mon("Passimian", &[]));
    pos.filler = card("Psychic Energy");
    pos.board[1] = mon("Flutter Mane", &[]);
    pos.board[2] = mon("Dunsparce", &[]);
    pos.hand[0] = vec![sada];
    pos.discard[0] = cards(&["Fire Energy", "Grass Energy", "Enriching Energy"]);
    let mut g = pos.game();
    g.act(play_card(sada));
    // Only Ancient slots (0 and 1); at least one must be picked.
    assert_eq!(g.legal_actions(), [target(0), target(1)]);
    g.act(target(0));
    assert_eq!(g.choices(), ids(&["Fire Energy", "Grass Energy"]));
    g.act(choose("Fire Energy"));
    // First host cannot be picked again; Done is now legal.
    assert_eq!((g.slot_choices(), g.legal(Action::Done)), (vec![1], true));
    g.act(target(1));
    g.act(choose("Grass Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(0), [id("Fire Energy")]);
    assert_eq!(g.energy(1), [id("Grass Energy")]);
    assert!(g.energy(2).is_empty());
    assert_eq!(g.hand().len(), 3);
}

#[test]
fn pre_122_professors_research_discards_hand_draws_seven_and_aliases_reprints() {
    let research = pid("PRE", "122");
    assert_eq!(research, pid("PRE", "123"));
    assert_eq!(research, pid("PRE", "124"));
    assert_eq!(research, pid("PRE", "125"));

    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Psychic Energy");
    pos.hand[0] = vec![printed("PRE 122"), card("Boss's Orders"), card("Fire Energy")];
    // Not playable on turn 1 going first.
    let mut t1 = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    t1.turn = 1;
    t1.first_seat = Seat::P0;
    t1.hand[0] = vec![printed("PRE 122")];
    assert!(!t1.game().legal(play_card(printed("PRE 122"))));

    let mut g = pos.game();
    g.act(play_card(printed("PRE 122")));
    g.act(choose("Boss's Orders"));
    g.act(choose("Fire Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand().len(), 7);
    assert_eq!(
        sorted(g.discard()),
        sorted(vec![research, id("Boss's Orders"), id("Fire Energy")])
    );
}

#[test]
fn pre_130_techno_radar_discards_one_and_fetches_up_to_two_future_pokemon() {
    let radar = printed("PRE 130");
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Passimian");
    pos.hand[0] = vec![radar];
    pos.deck[0] = cards(&["Iron Crown ex", "Iron Leaves ex", "Brute Bonnet"]);
    assert!(!pos.game().legal(play_card(radar)));

    pos.hand[0].push(card("Fire Energy"));
    let mut g = pos.game();
    g.act(play_card(radar));
    g.act(choose("Fire Energy"));
    assert_eq!(g.choices(), ids(&["Iron Crown ex", "Iron Leaves ex"]));
    assert!(g.legal(Action::Done));
    g.act(choose("Iron Crown ex"));
    g.act(choose("Iron Leaves ex"));
    assert_eq!(g.settle(), 1);
    assert_eq!(sorted(g.hand()), ids(&["Iron Crown ex", "Iron Leaves ex"]));
    assert_eq!(sorted(g.discard()), sorted(vec![radar.0, id("Fire Energy")]));
}

#[test]
fn pre_131_treasure_tracker_is_ace_spec_and_fetches_up_to_five_tools() {
    let entry = lookup_card(&PrintingId::new("PRE", "131")).unwrap();
    assert!(entry.is_ace_spec);
    let tracker = printed("PRE 131");
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Passimian");
    pos.hand[0] = vec![tracker];
    pos.deck[0] = cards(&[
        "Rescue Board",
        "Binding Mochi",
        "Lucky Helmet",
        "Handheld Fan",
        "Hero's Cape",
        "Boss's Orders",
    ]);
    let mut g = pos.game();
    g.act(play_card(tracker));
    assert_eq!(
        g.choices(),
        ids(&[
            "Binding Mochi",
            "Handheld Fan",
            "Hero's Cape",
            "Lucky Helmet",
            "Rescue Board",
        ])
    );
    assert!(g.legal(Action::Done));
    for name in [
        "Rescue Board",
        "Binding Mochi",
        "Lucky Helmet",
        "Handheld Fan",
        "Hero's Cape",
    ] {
        g.act(choose(name));
    }
    assert_eq!(g.settle(), 1);
    assert_eq!(g.hand().len(), 5);
    assert_eq!(g.discard(), [tracker.0]);
}

#[test]
fn pre_135_brassius_shuffles_hand_and_draws_count_plus_one() {
    let brassius = printed("PRE 135");
    // With 3 other cards in hand: shuffles 3, draws 4.
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Psychic Energy");
    pos.hand[0] = vec![
        brassius,
        card("Fire Energy"),
        card("Grass Energy"),
        card("Fighting Energy"),
    ];
    let mut g = pos.game();
    let deck_len = g.deck_len();
    g.act(play_card(brassius));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand().len(), 4);
    assert_eq!(g.deck_len(), deck_len + 3 - 4);

    // With 0 other cards in hand: draws 1 without shuffling.
    let mut solo = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    solo.filler = card("Psychic Energy");
    solo.hand[0] = vec![brassius];
    let mut gs = solo.game();
    gs.act(play_card(brassius));
    assert_eq!(gs.settle(), 0);
    assert_eq!(gs.hand().len(), 1);
}

#[test]
fn pre_140_mela_requires_ko_and_basic_fire_then_draws_to_six() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let mela = printed("PRE 140");

    let mut no_ko = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    no_ko.hand[0] = vec![mela];
    no_ko.discard[0] = cards(&["Fire Energy"]);
    assert!(!no_ko.game().legal(play_card(mela)));

    let mut no_fire = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    no_fire.flags[0] = KO;
    no_fire.hand[0] = vec![mela];
    no_fire.discard[0] = cards(&["Grass Energy"]);
    assert!(!no_fire.game().legal(play_card(mela)));

    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Passimian", &[]));
    pos.filler = card("Psychic Energy");
    pos.flags[0] = KO;
    pos.board[1] = mon("Passimian", &[]);
    pos.hand[0] = vec![mela, card("Grass Energy")];
    pos.discard[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(play_card(mela));
    g.act(choose("Fire Energy"));
    g.act(target(1));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.energy(1), [id("Fire Energy")]);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.hand().len(), 6);
    assert_eq!(sorted(g.discard()), sorted(vec![mela.0, id("Water Energy")]));
}

// Uses `crate::test_harness::*`. All test names are prefixed with `pre_<num>_`.
// `compile_standard_card_pool()` can include PRE 164.

#[test]
fn pre_157_iron_valiant_ex_metadata_and_future_trait() {
    let entry = lookup_card(&PrintingId::new("PRE", "157")).expect("PRE 157 registered");
    assert_eq!(entry.canonical_name, "Iron Valiant ex");
    assert_eq!(entry.hp, 220);
    assert_eq!(entry.prize_value, 2);
    assert!(entry.has_rule_box);
    assert_ne!(entry.trait_mask & crate::traits::TRAIT_FUTURE, 0);
}

#[test]
fn pre_157_iron_valiant_ex_tachyon_bits_accept_decline_and_once_per_copy() {
    let mut board = empty_board();
    board[0] = mon("Mega Kangaskhan ex", &[]);
    board[OWN_BENCH] = pmon("PRE 157", &[]);
    board[OWN_BENCH + 1] = mon("Latias ex", &[]); // Grants free retreat to Basic creatures.
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    board[OPP_BENCH] = pmon("PRE 6", &[]).under_printings(["DLR 78"]); // Tera Leafeon ex: shielded from Bench attack damage, NOT counters.
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Switch", "Switch"]);
    let mut g = pos.game();

    // Decline branch leaves all opposing HP untouched.
    let mut declined = g.fork();
    declined.act(retreat(OWN_BENCH));
    assert_eq!(declined.view().prompt_kind, PromptKind::VmConfirmTrigger);
    declined.act(count(0));
    assert_eq!(declined.damage(OPP), 0);
    assert_eq!(declined.damage(OPP_BENCH), 0);

    // Accept branch places 2 damage counters (20 dmg) even on a Benched Tera creature.
    g.act(retreat(OWN_BENCH));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);
    assert_eq!(g.damage(OPP), 0);

    // Moving the same copy back to Bench and back to Active in the same turn does not re-trigger.
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    assert_ne!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    assert_eq!(g.damage(OPP_BENCH), 20);
}

#[test]
fn pre_157_iron_valiant_ex_tachyon_bits_two_copies_and_iron_thorns_immunity() {
    let mut board = empty_board();
    board[0] = mon("Mega Kangaskhan ex", &["Psychic Energy"; 3]);
    board[OWN_BENCH] = pmon("PRE 157", &[]);
    board[OWN_BENCH + 1] = pmon("PRE 157", &[]);
    // Opponent Active Iron Thorns ex locks non-Future Rule Box abilities; Future Iron Valiant ex stays unlocked.
    board[OPP] = mon("Iron Thorns ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Switch"]);
    let mut g = pos.game();

    g.act(retreat(OWN_BENCH));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 20);

    g.act(play("Switch"));
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn pre_157_iron_valiant_ex_laser_blade_damage_and_next_turn_lock() {
    let mut board = empty_board();
    board[0] = pmon("PRE 157", &["Psychic Energy", "Psychic Energy", "Fire Energy"]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]); // 300 HP, neutral to Psychic.
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 200);
    assert_eq!(g.state.active_seat(), Seat::P1);
    g.act(Action::EndTurn);
    assert_eq!(g.state.active_seat(), Seat::P0);
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn pre_164_gholdengo_ex_metadata_and_coin_bonus() {
    let entry = lookup_card(&PrintingId::new("PRE", "164")).expect("PRE 164 registered");
    assert_eq!(entry.canonical_name, "Gholdengo ex");
    assert_eq!(entry.hp, 260);
    assert_eq!(entry.prize_value, 2);
    assert!(entry.has_rule_box);

    // Active draws 2; Bench draws 1; each copy usable once per turn.
    let mut board = empty_board();
    board[0] = pmon("PRE 164", &[]).under(&["Gimmighoul"]);
    board[OWN_BENCH] = pmon("PRE 164", &[]).under(&["Gimmighoul"]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    let mut g = pos.game();

    g.act(ability(0));
    assert_eq!(g.hand().len(), 2);
    assert!(!g.legal(ability(0)));

    g.act(ability(OWN_BENCH));
    assert_eq!(g.hand().len(), 3);
    assert!(!g.legal(ability(OWN_BENCH)));

    // Empty deck prevents activating Coin Bonus.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("PRE 164", &[]).under(&["Gimmighoul"]);
        b[OPP] = mon("Mega Kangaskhan ex", &[]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let eg = empty.game();
    assert!(!eg.legal(ability(0)));
}

#[test]
fn pre_164_gholdengo_ex_make_it_rain_discards_basic_energy_only() {
    let mut board = empty_board();
    board[0] = pmon("PRE 164", &["Metal Energy"]).under(&["Gimmighoul"]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]); // 300 HP, neutral to Metal.
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&[
        "Metal Energy",
        "Fire Energy",
        "Psychic Energy",
        "Mist Energy", // Special Energy: must not be offered.
        "Switch",      // Trainer: must not be offered.
    ]);
    let mut g = pos.game();

    // Discarding 0 via Done deals 0 damage and keeps hand intact.
    let mut zero = g.fork();
    zero.act(ATTACK_0);
    assert_eq!(
        zero.choices(),
        ids(&["Fire Energy", "Metal Energy", "Psychic Energy"])
    );
    zero.act(Action::Done);
    assert_eq!(zero.damage(OPP), 0);
    assert_eq!(zero.hand().len(), 5);

    // Discarding 3 Basic Energy deals 150 damage.
    g.act(ATTACK_0);
    g.act(choose("Metal Energy"));
    g.act(choose("Fire Energy"));
    g.act(choose("Psychic Energy"));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(sorted(g.hand()), ids(&["Mist Energy", "Switch"]));
    assert_eq!(
        sorted(g.discard()),
        ids(&["Fire Energy", "Metal Energy", "Psychic Energy"])
    );
    assert_eq!(g.state.active_seat(), Seat::P1);

    // Empty hand skips prompt and deals 0 damage.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("PRE 164", &["Metal Energy"]).under(&["Gimmighoul"]);
        b[OPP] = mon("Mega Kangaskhan ex", &[]);
        b
    });
    empty.hand[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.damage(OPP), 0);
    assert_eq!(eg.state.active_seat(), Seat::P1);
}
