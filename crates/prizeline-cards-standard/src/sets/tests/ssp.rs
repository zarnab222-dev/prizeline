//! `SSP` card behavior tests.

use crate::test_harness::*;

#[test]
fn ssp_1_exeggcute_precocious_evolution_works_turn_one_going_first() {
    let mut pos = Position::vs(
        pmon("SSP 1", &["Grass Energy"]).entered(1),
        pmon("SSP 12", &[]),
    );
    pos.turn = 1;
    pos.first_seat = Seat::P0;
    pos.deck[0] = vec![printed("30C 2")]; // Alolan Exeggutor evolves from Exeggcute
    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![pid("30C", "2")]);
    g.act(choose_def(pid("30C", "2")));
    g.settle();
    assert_eq!(g.slot_def(0), Some(pid("30C", "2")));
    assert_eq!(g.state.turn(), 2);
}

#[test]
fn ssp_2_exeggcute_absorb_deals_10_and_heals_10() {
    let mut g = Position::vs(
        pmon("SSP 2", &["Grass Energy"]).dmg(20),
        pmon("SSP 12", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn ssp_4_durant_ex_sudden_shearing_and_vengeful_crush() {
    let mut pos = Position::vs(pmon("SSP 12", &[]), pmon("SSP 12", &[]));
    pos.hand[0] = vec![printed("SSP 4")];
    pos.deck[1] = vec![card("Fire Energy"), card("Grass Energy")];
    let mut g = pos.game();
    let opp_deck_before = g.view().opp_deck_len;
    g.act(Action::PlayBasicToBench {
        def_id: pid("SSP", "4"),
    });
    assert!(g.legal(count(0)));
    assert!(g.legal(count(1)));
    g.act(count(1));
    assert_eq!(g.view().opp_deck_len, opp_deck_before - 1);
    assert_eq!(g.view().opp_discard, vec![id("Fire Energy")]);

    // Vengeful Crush: 120 + 30 * opp_prizes_taken (2 prizes taken => 4 left => 180)
    let mut pos2 = Position::vs(
        pmon("SSP 4", &["Grass Energy", "Grass Energy", "Grass Energy"]),
        pmon("SSP 4", &[]), // 190 HP so no KO
    );
    pos2.prizes[1] = vec![card("Psychic Energy"); 4];
    let mut g2 = pos2.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 180);
}

#[test]
fn ssp_4_durant_ex_reprints_resolve_to_canonical() {
    assert_eq!(resolve_printing(&PrintingId::new("SSP", "215")), resolve_printing(&PrintingId::new("SSP", "4")));
    assert_eq!(resolve_printing(&PrintingId::new("SSP", "236")), resolve_printing(&PrintingId::new("SSP", "4")));
}

#[test]
fn ssp_5_scatterbug_call_for_family_benches_basic_and_noops_on_full_bench() {
    let mut pos = Position::vs(pmon("SSP 5", &["Grass Energy"]), pmon("SSP 12", &[]));
    pos.deck[0] = vec![printed("SSP 8")]; // Morelull (Basic)
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&pid("SSP", "8")));
    g.act(choose_def(pid("SSP", "8")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "8")));

    // Full bench => no search, no shuffle
    let mut board = empty_board();
    board[0] = pmon("SSP 5", &["Grass Energy"]);
    for i in 0..5 {
        board[OWN_BENCH + i] = pmon("SSP 8", &[]);
    }
    board[OPP] = pmon("SSP 12", &[]);
    let mut pos_full = Position::on(board);
    pos_full.deck[0] = vec![printed("SSP 12")];
    let mut g_full = pos_full.game();
    g_full.act(ATTACK_0);
    assert_eq!(g_full.state.phase(), Phase::Main);
    assert_eq!(g_full.state.turn(), 4);
}

#[test]
fn ssp_6_spewpa_wander_about_switches_with_bench_and_noops_alone() {
    let mut board = empty_board();
    board[0] = pmon("SSP 6", &["Grass Energy"]).under(&["Scatterbug"]);
    board[OWN_BENCH] = pmon("SSP 8", &[]);
    board[OPP] = pmon("SSP 12", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("SSP", "8")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "6")));

    // Alone: Wander About is a no-op
    let mut g_alone = Position::vs(
        pmon("SSP 6", &["Grass Energy"]).under(&["Scatterbug"]),
        pmon("SSP 12", &[]),
    )
    .game();
    g_alone.act(ATTACK_0);
    assert_eq!(g_alone.slot_def(0), Some(pid("SSP", "6")));
    assert_eq!(g_alone.state.turn(), 4);
}

#[test]
fn ssp_9_shiinotic_calming_light_requires_active_and_spiral_rush_flips() {
    // Bench Shiinotic cannot use Calming Light
    let mut board = empty_board();
    board[0] = pmon("SSP 8", &[]);
    board[OWN_BENCH] = pmon("SSP 9", &["Grass Energy"]).under(&["Morelull"]);
    board[OPP] = pmon("SSP 12", &[]);
    let g_bench = Position::on(board).game();
    assert!(!g_bench.legal(ability(OWN_BENCH)));

    // Active Shiinotic sleeps opponent Active, then Spiral Rush flips H, H, T => 60 + 60 = 120
    let mut g = Position::vs(
        pmon("SSP 9", &["Grass Energy", "Grass Energy"]).under(&["Morelull"]),
        pmon("SSP 4", &[]), // 190 HP
    )
    .game();
    g.act(ability(0));
    assert_ne!(g.conditions(OPP) & COND_ASLEEP, 0);
    assert!(!g.legal(ability(0))); // once per turn

    g.act(ATTACK_0);
    g.flip(true);
    g.flip(true);
    g.flip(false);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn ssp_10_dhelmise_rescue_kedge_and_annihilating_anchor() {
    let mut pos = Position::vs(
        pmon("SSP 10", &["Grass Energy", "Grass Energy", "Grass Energy"]),
        pmon("SSP 4", &[]).tools(&["Counter Gain"]),
    );
    pos.discard[0] = vec![printed("SSP 8"), printed("SSP 12"), card("Grass Energy")];
    let mut g_pick = pos.game();
    g_pick.act(ATTACK_0);
    let ch = g_pick.choices();
    assert_eq!(ch, sorted(vec![pid("SSP", "8"), pid("SSP", "12")]));
    g_pick.act(choose_def(pid("SSP", "8")));
    g_pick.act(choose_def(pid("SSP", "12")));
    assert_eq!(sorted(g_pick.hand()), sorted(vec![pid("SSP", "8"), pid("SSP", "12")]));

    // Annihilating Anchor discards opp Active's Tool before dealing 80
    let mut g_atk = pos.game();
    g_atk.act(ATTACK_1);
    assert!(g_atk.tools(OPP).is_empty());
    assert_eq!(g_atk.damage(OPP), 80);
}

#[test]
fn ssp_11_zarude_leaf_drain_and_jungle_whip_modes() {
    let mut g_drain = Position::vs(
        pmon("SSP 11", &["Grass Energy"]).dmg(30),
        pmon("SSP 12", &[]),
    )
    .game();
    g_drain.act(ATTACK_0);
    assert_eq!(g_drain.damage(OPP), 20);
    assert_eq!(g_drain.damage(0), 10);

    // Keep Energy => 80 damage, Energy stays attached
    let mut g_keep = Position::vs(
        pmon("SSP 11", &["Grass Energy", "Grass Energy", "Grass Energy"]),
        pmon("SSP 4", &[]), // 190 HP
    )
    .game();
    g_keep.act(ATTACK_1);
    assert!(g_keep.legal(count(0)));
    assert!(g_keep.legal(count(1)));
    g_keep.act(count(0));
    assert_eq!(g_keep.damage(OPP), 80);
    assert_eq!(g_keep.energy(0).len(), 3);

    // Return all Energy to hand => 160 damage, hand gets 3 Grass Energy
    let mut g_bounce = Position::vs(
        pmon("SSP 11", &["Grass Energy", "Grass Energy", "Grass Energy"]),
        pmon("SSP 4", &[]), // 190 HP
    )
    .game();
    g_bounce.act(ATTACK_1);
    g_bounce.act(count(1));
    assert_eq!(g_bounce.damage(OPP), 160);
    assert!(g_bounce.energy(0).is_empty());
    assert_eq!(sorted(g_bounce.hand()), ids(&["Grass Energy", "Grass Energy", "Grass Energy"]));
}

#[test]
fn ssp_16_vulpix_take_down_deals_recoil() {
    let mut g = Position::vs(
        pmon("SSP 16", &["Fire Energy"]),
        pmon("SSP 12", &[]), // Grass, weak to Fire => 30 * 2 = 60
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn ssp_17_ninetales_fire_soul_snipes_bench_without_wr() {
    let mut board = empty_board();
    board[0] = pmon("SSP 17", &["Fire Energy"]).under(&["Vulpix"]);
    board[OPP] = pmon("SSP 10", &[]); // Grass, weak Fire => 50 * 2 = 100
    board[OPP_BENCH] = pmon("SSP 10", &[]); // Grass on bench => flat 30 (no W/R)
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(OPP_BENCH), 30);
}

#[test]
fn ssp_18_paldean_tauros_spirited_tackle_doubles_vs_stage1() {
    // vs Basic => 90 (use non-Fire-weak defender)
    let mut g_basic = Position::vs(
        pmon("SSP 18", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("SSP 19", &[]), // Ho-Oh 130 HP, weak Lightning
    )
    .game();
    g_basic.act(ATTACK_1);
    assert_eq!(g_basic.damage(OPP), 90);

    // vs Stage 1 => 180 (KO a 120 HP Stage 1)
    let mut g_stage1 = Position::vs(
        pmon("SSP 18", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("SSP 17", &[]).under(&["Vulpix"]), // Ninetales Stage 1, 120 HP, weak Water
    )
    .game();
    g_stage1.act(ATTACK_1);
    assert_eq!(g_stage1.slot_def(OPP), None);
}

#[test]
fn ssp_19_ho_oh_shining_blaze_checks_tera_on_bench() {
    // No Tera on Bench => 100
    let mut g_no_tera = Position::vs(
        pmon("SSP 19", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("SSP 36", &[]).under(&["Charcadet"]), // 270 HP, weak Water, not weak Fire
    )
    .game();
    g_no_tera.act(ATTACK_1);
    assert_eq!(g_no_tera.damage(OPP), 100);

    // With Tera on Bench => 200
    let mut board = empty_board();
    board[0] = pmon("SSP 19", &["Fire Energy", "Fire Energy", "Fire Energy"]);
    board[OWN_BENCH] = pmon("SSP 36", &[]).under(&["Charcadet"]); // Ceruledge ex is Tera
    board[OPP] = pmon("SSP 36", &[]).under(&["Charcadet"]); // 270 HP, weak Water
    let mut g_tera = Position::on(board).game();
    g_tera.act(ATTACK_1);
    assert_eq!(g_tera.damage(OPP), 200);
}

#[test]
fn ssp_23_simisear_double_smash_flips_two_coins() {
    // HH => 140
    let mut g_hh = Position::vs(
        pmon("SSP 23", &["Fire Energy"]).under(&["Pansear"]),
        pmon("SSP 36", &[]).under(&["Charcadet"]),
    )
    .game();
    g_hh.act(ATTACK_0);
    g_hh.flip(true);
    g_hh.flip(true);
    assert_eq!(g_hh.damage(OPP), 140);

    // HT => 70
    let mut g_ht = Position::vs(
        pmon("SSP 23", &["Fire Energy"]).under(&["Pansear"]),
        pmon("SSP 36", &[]).under(&["Charcadet"]),
    )
    .game();
    g_ht.act(ATTACK_0);
    g_ht.flip(true);
    g_ht.flip(false);
    assert_eq!(g_ht.damage(OPP), 70);

    // TT => 0
    let mut g_tt = Position::vs(
        pmon("SSP 23", &["Fire Energy"]).under(&["Pansear"]),
        pmon("SSP 36", &[]).under(&["Charcadet"]),
    )
    .game();
    g_tt.act(ATTACK_0);
    g_tt.flip(false);
    g_tt.flip(false);
    assert_eq!(g_tt.damage(OPP), 0);
}

#[test]
fn ssp_26_oricorio_energy_assist_and_fireworks() {
    let mut b = empty_board();
    b[0] = pmon("SSP 26", &["Fire Energy"]);
    b[OWN_BENCH] = pmon("SSP 27", &[]);
    b[OPP] = pmon("SSP 46", &[]);
    let mut pos = Position::on(b);
    pos.discard[0] = cards(&["Fire Energy", "Water Energy", "Lightning Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(g.discard(), ids(&["Lightning Energy"]));

    // No Basic Energy in discard -> no-op.
    let mut b2 = empty_board();
    b2[0] = pmon("SSP 26", &["Fire Energy"]);
    b2[OWN_BENCH] = pmon("SSP 27", &[]);
    b2[OPP] = pmon("SSP 46", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.energy(OWN_BENCH), vec![]);

    // No Bench -> no-op even with Basic Energy in discard.
    let mut pos3 = Position::vs(pmon("SSP 26", &["Fire Energy"]), pmon("SSP 46", &[]));
    pos3.discard[0] = cards(&["Fire Energy"]);
    let mut g3 = pos3.game();
    g3.act(ATTACK_0);
    assert_eq!(g3.discard(), ids(&["Fire Energy"]));

    // Fireworks: 30 damage and discard 1 Energy from self.
    let mut g4 = Position::vs(pmon("SSP 26", &["Fire Energy"]), pmon("SSP 46", &[])).game();
    g4.act(ATTACK_1);
    g4.act(choose("Fire Energy"));
    assert_eq!(g4.damage(OPP), 30);
    assert_eq!(g4.energy(0), vec![]);
    assert_eq!(g4.discard(), ids(&["Fire Energy"]));
}

#[test]
fn ssp_28_centiskorch_billowing_heat_wave_hits_own_bench_without_wr() {
    let mut b = empty_board();
    b[0] = pmon("SSP 28", &["Fire Energy"]).under(&["Sizzlipede"]);
    b[OWN_BENCH] = pmon("DLR 1", &[]); // Heracross: Grass, 130 HP, weak Fire
    b[OWN_BENCH + 1] = pmon("SSP 27", &[]);
    b[OPP] = pmon("SSP 40", &[]); // Mantine: Water, 110 HP
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OWN_BENCH), 30); // no Weakness on own Bench
    assert_eq!(g.damage(OWN_BENCH + 1), 30);
    assert!(g.slot_def(OPP).is_none()); // 130 KOs 110 HP Mantine
}

#[test]
fn ssp_29_fuecoco_heat_burn_and_ssp_30_crocalor_heat_breath() {
    let mut g = Position::vs(
        pmon("SSP 29", &["Fire Energy", "Psychic Energy"]),
        pmon("SSP 40", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_BURNED);
    g.flip(false); // stays Burned; Burn deals +20 Checkup damage
    assert_eq!(g.damage(OPP), 40);

    let g_base = Position::vs(
        pmon("SSP 30", &["Fire Energy", "Psychic Energy"]).under(&["Fuecoco"]),
        pmon("SSP 40", &[]),
    )
    .game();
    let mut g_h = g_base.fork();
    g_h.act(ATTACK_0);
    g_h.flip(true);
    assert_eq!(g_h.damage(OPP), 80);

    let mut g_t = g_base.fork();
    g_t.act(ATTACK_0);
    g_t.flip(false);
    assert_eq!(g_t.damage(OPP), 30);
}

#[test]
fn ssp_31_skeledirge_unaware_blocks_attack_effects_and_torcherto_scales() {
    // Unaware: opposing attack damage still lands, opposing attack effect (Burn) is blocked.
    let mut g = Position::vs(
        pmon("SSP 29", &["Fire Energy", "Psychic Energy"]),
        pmon("SSP 31", &[])
            .under(&["Fuecoco", "Crocalor"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.conditions(OPP), 0);

    // Torcherto: 60 + 20 per Benched creature on both sides (2 + 1 = 3 -> 120).
    let mut b = empty_board();
    b[0] = pmon("SSP 31", &["Fire Energy", "Psychic Energy"]).under(&["Fuecoco", "Crocalor"]);
    b[OWN_BENCH] = pmon("SSP 29", &[]);
    b[OWN_BENCH + 1] = pmon("SSP 27", &[]);
    b[OPP] = pmon("SSP 48", &[]); // Black Kyurem ex: Water, 230 HP
    b[OPP_BENCH] = pmon("SSP 46", &[]);
    let mut g2 = Position::on(b).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 120);
}

#[test]
fn ssp_33_charcadet_distinct_and_flamethrower() {
    assert_ne!(pid("SSP", "33"), pid("SSP", "32"));
    assert_ne!(pid("SSP", "33"), pid("PBL", "11"));
    let mut g = Position::vs(
        pmon("SSP 33", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        pmon("SSP 40", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn ssp_34_armarouge_crimson_blaster_discards_fire_and_snipes_bench_no_wr() {
    let mut b = empty_board();
    b[0] = pmon("SSP 34", &["Fire Energy", "Fire Energy", "Psychic Energy"])
        .under(&["Charcadet"]);
    b[OPP] = pmon("SSP 40", &[]);
    b[OPP_BENCH] = pmon("DLR 11", &[]).under(&["Wimpod"]); // Grass, 340 HP, weak Fire
    let mut g = Position::on(b).game();
    g.act(ATTACK_1);
    g.act(target(OPP_BENCH));
    assert_eq!(g.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(g.discard(), ids(&["Fire Energy", "Fire Energy"]));
    assert_eq!(g.damage(OPP_BENCH), 180); // no Weakness on Bench
    assert_eq!(g.damage(OPP), 0);

    // With 0 opposing Bench, still discards all Fire Energy.
    let mut g2 = Position::vs(
        pmon("SSP 34", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Charcadet"]),
        pmon("SSP 40", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(g2.discard(), ids(&["Fire Energy", "Fire Energy"]));
}

#[test]
fn ssp_35_ceruledge_reprint_cursed_edge_and_black_blaze_slash() {
    assert_eq!(pid("SSP", "197"), pid("SSP", "35"));
    let mut b = empty_board();
    b[0] = pmon("SSP 35", &["Fire Energy", "Fire Energy", "Psychic Energy"])
        .under(&["Charcadet"]);
    b[OPP] = pmon("SSP 48", &["Enriching Energy", "Psychic Energy"]);
    b[OPP_BENCH] = pmon("SSP 40", &["Prism Energy", "Water Energy"]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.energy(OPP), ids(&["Psychic Energy"]));
    assert_eq!(g.energy(OPP_BENCH), ids(&["Water Energy"]));

    // Black Blaze Slash: 160 damage + CantAttack lasting effect on self.
    let mut g2 = Position::vs(
        pmon("SSP 35", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Charcadet"]),
        pmon("SSP 48", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 160);
    assert!(
        g2.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P0)
    );
    g2.act_p1(Action::EndTurn);
    assert!(!g2.legal(ATTACK_0));
    assert!(!g2.legal(ATTACK_1));
}

#[test]
fn ssp_38_gouging_fire_ancient_and_blazing_charge() {
    let pool = crate::compile_standard_card_pool().unwrap();
    let def = pool.card_defs[pid("SSP", "38").0 as usize];
    assert_ne!(def.trait_mask & crate::traits::TRAIT_ANCIENT, 0);

    let mut pos_5 = Position::vs(
        pmon("SSP 38", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        pmon("SSP 48", &[]),
    );
    pos_5.prizes[1].pop(); // 5 prizes remaining -> base 100
    let mut g5 = pos_5.game();
    g5.act(ATTACK_1);
    assert_eq!(g5.damage(OPP), 100);

    let mut pos_4 = Position::vs(
        pmon("SSP 38", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        pmon("SSP 48", &[]),
    );
    pos_4.prizes[1].truncate(4); // 4 prizes remaining -> 170
    let mut g4 = pos_4.game();
    g4.act(ATTACK_1);
    assert_eq!(g4.damage(OPP), 170);
}

#[test]
fn ssp_40_mantine_distinct_and_aqua_dive() {
    assert_ne!(pid("SSP", "40"), pid("DLR", "25"));
    let mut b = empty_board();
    b[0] = pmon("SSP 40", &["Water Energy", "Psychic Energy"]);
    b[OPP] = pmon("SSP 38", &[]); // Fire, weak Water
    b[OPP_BENCH] = pmon("SSP 38", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    let mut g_bench = g.fork();
    g_bench.act(target(OPP_BENCH));
    assert_eq!(g_bench.damage(OPP_BENCH), 50); // no Weakness on Bench
    let mut g_active = g.fork();
    g_active.act(target(OPP));
    assert_eq!(g_active.damage(OPP), 100); // Weakness x2 on Active
}

#[test]
fn ssp_41_feebas_leap_out_and_reprint() {
    assert_eq!(pid("SSP", "198"), pid("SSP", "41"));
    let mut b = empty_board();
    b[0] = pmon("SSP 41", &["Psychic Energy"]);
    b[OWN_BENCH] = pmon("SSP 46", &[]);
    b[OPP] = pmon("SSP 40", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("SSP", "46")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "41")));

    // Empty bench -> no-op.
    let mut g2 = Position::vs(pmon("SSP 41", &["Psychic Energy"]), pmon("SSP 40", &[])).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.slot_def(0), Some(pid("SSP", "41")));
}

#[test]
fn ssp_43_spheal_powder_snow_and_ssp_44_sealeo_and_ssp_46_shellos() {
    assert_eq!(pid("SSP", "199"), pid("SSP", "43"));
    let mut g = Position::vs(pmon("SSP 43", &["Water Energy"]), pmon("SSP 46", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.conditions(OPP), COND_ASLEEP);

    let mut g_s = Position::vs(
        pmon("SSP 44", &["Water Energy", "Water Energy"]).under(&["Spheal"]),
        pmon("SSP 46", &[]),
    )
    .game();
    g_s.act(ATTACK_0);
    assert_eq!(g_s.damage(OPP), 30);

    let mut g_sh = Position::vs(
        pmon("SSP 46", &["Psychic Energy", "Psychic Energy"]),
        pmon("SSP 40", &[]),
    )
    .game();
    g_sh.act(ATTACK_0);
    assert_eq!(g_sh.damage(OPP), 30);
}

#[test]
fn ssp_47_cryogonal_call_sign_and_ice_beam() {
    let mut pos = Position::vs(pmon("SSP 47", &["Water Energy"]), pmon("SSP 46", &[]));
    pos.deck[0] = cards(&["Shellos"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Shellos"));
    g.shuffle();
    assert_eq!(g.hand(), ids(&["Shellos"]));
    assert_eq!(g.revealed(), ids(&["Shellos"]));

    // Ice Beam coin flip.
    let g_base = Position::vs(pmon("SSP 47", &["Water Energy"]), pmon("SSP 46", &[])).game();
    let mut g_h = g_base.fork();
    g_h.act(ATTACK_1);
    g_h.flip(true);
    assert_eq!(g_h.damage(OPP), 30);
    assert_eq!(g_h.conditions(OPP), COND_PARALYZED);

    let mut g_t = g_base.fork();
    g_t.act(ATTACK_1);
    g_t.flip(false);
    assert_eq!(g_t.damage(OPP), 30);
    assert_eq!(g_t.conditions(OPP), 0);
}

#[test]
fn ssp_48_black_kyurem_ex_ice_age_and_black_frost() {
    assert_eq!(pid("SSP", "218"), pid("SSP", "48"));
    let mut g_dragon = Position::vs(
        pmon("SSP 48", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("SFA 47", &[]), // Kyurem: Dragon, 130 HP
    )
    .game();
    g_dragon.act(ATTACK_0);
    assert_eq!(g_dragon.damage(OPP), 90);
    assert_eq!(g_dragon.conditions(OPP), COND_PARALYZED);

    let mut g_other = Position::vs(
        pmon("SSP 48", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("SSP 40", &[]), // Water, not Dragon
    )
    .game();
    g_other.act(ATTACK_0);
    assert_eq!(g_other.damage(OPP), 90);
    assert_eq!(g_other.conditions(OPP), 0);

    let mut g_frost = Position::vs(
        pmon(
            "SSP 48",
            &["Water Energy", "Water Energy", "Psychic Energy", "Psychic Energy"],
        ),
        pmon("DLR 11", &[]).under(&["Wimpod"]), // 340 HP
    )
    .game();
    g_frost.act(ATTACK_1);
    assert_eq!(g_frost.damage(OPP), 250);
    assert_eq!(g_frost.damage(0), 30);
}

#[test]
fn ssp_49_bruxish_counterattack_and_big_bite() {
    let mut g = Position::vs(
        pmon("SSP 49", &["Water Energy", "Psychic Energy"]),
        pmon("SSP 65", &["Lightning Energy"]),
    )
    .game();

    // P0 uses Big Bite (50) and locks P1 Active's retreat.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat)
    );

    // Non-KO Counterattack: Magnemite deals 40 (Lightning weakness), takes 30 (3 counters).
    let mut g1 = Position::vs(
        pmon("SSP 58", &["Lightning Energy"]),
        pmon("SSP 49", &[]),
    )
    .game();
    g1.act(ATTACK_0);
    assert_eq!(g1.damage(OPP), 40);
    assert_eq!(g1.damage(0), 30);

    // KO Counterattack: Bruxish at 90 dmg is KO'd by 40, Magnemite still takes 30.
    let mut g2 = Position::vs(
        pmon("SSP 58", &["Lightning Energy"]),
        pmon("SSP 49", &[]).dmg(90),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(0), 30);
    assert_eq!(g2.slot_def(OPP), None);
}

#[test]
fn ssp_50_quaxly_and_51_quaxwell_basics() {
    let mut g = Position::vs(pmon("SSP 50", &["Water Energy"]), pmon("SSP 58", &[])).game();
    let mut tails = g.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);

    let mut q = Position::vs(
        pmon("SSP 51", &["Water Energy"]).under(&["Quaxly"]),
        pmon("SSP 65", &[]),
    )
    .game();
    q.act(ATTACK_0);
    assert_eq!(q.damage(OPP), 40);
}

#[test]
fn ssp_52_quaquaval_up_tempo_bounds_and_bottom_deck() {
    let quaq = || pmon("SSP 52", &[]).under(&["Quaxly", "Quaxwell"]);

    // 0 cards in hand: illegal.
    let g0 = Position::vs(quaq(), pmon("SSP 58", &[])).game();
    assert!(!g0.legal(ability(0)));

    // 6 cards in hand: illegal (after putting 1 on bottom, 5 remain, drawing 0).
    let mut p6 = Position::vs(quaq(), pmon("SSP 58", &[]));
    p6.hand[0] = cards(&[
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
    ]);
    assert!(!p6.game().legal(ability(0)));

    // 5 cards in hand: puts 1 on bottom (leaves 4) and draws 1 (back to 5).
    let mut p5 = Position::vs(quaq(), pmon("SSP 58", &[]));
    p5.hand[0] = cards(&[
        "Water Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
    ]);
    p5.deck[0] = cards(&["Lightning Energy"]);
    let mut g5 = p5.game();
    assert!(g5.legal(ability(0)));
    g5.act(ability(0));
    g5.act(choose("Water Energy"));
    assert_eq!(g5.hand().len(), 5);
    assert!(g5.hand().contains(&id("Lightning Energy")));
    assert!(!g5.hand().contains(&id("Water Energy")));

    // 2 cards in hand with empty deck: bottom-decked card is drawn right back.
    let mut pe = Position::vs(quaq(), pmon("SSP 58", &[]));
    pe.pad = Pad::Discard;
    pe.hand[0] = cards(&["Water Energy", "Lightning Energy"]);
    pe.deck[0] = vec![];
    let mut ge = pe.game();
    ge.act(ability(0));
    ge.act(choose("Water Energy"));
    assert_eq!(sorted(ge.hand()), ids(&["Lightning Energy", "Water Energy"]));
    assert_eq!(ge.deck_len(), 0);
}

#[test]
fn ssp_53_cetoddle_and_54_cetitan_solid_body() {
    let mut g = Position::vs(
        pmon("SSP 53", &["Water Energy", "Psychic Energy"]).dmg(30),
        pmon("SSP 65", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 10);

    // Cetitan takes 30 less damage from attacks after Weakness and Resistance.
    let mut gc = Position::vs(
        pmon("SSP 58", &["Lightning Energy"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    )
    .game();
    // 20 damage - 30 Solid Body = 0 damage.
    gc.act(ATTACK_0);
    assert_eq!(gc.damage(OPP), 0);

    // 120 damage (Zebstrika) - 30 Solid Body = 90 damage.
    let mut gc2 = Position::vs(
        pmon("SSP 63", &["Lightning Energy", "Lightning Energy", "Psychic Energy"])
            .under(&["Blitzle"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    )
    .game();
    gc2.act(ATTACK_1);
    assert_eq!(gc2.damage(OPP), 90);
}

#[test]
fn ssp_59_magneton_overvolt_discharge_and_self_ko() {
    // Illegal with no Basic Energy in discard.
    let g_empty = Position::vs(
        pmon("SSP 59", &[]).under(&["Magnemite"]),
        pmon("SSP 58", &[]),
    )
    .game();
    assert!(!g_empty.legal(ability(0)));

    // Attaches 1..=3 Basic Energy (any element) from discard to Lightning Pokemon, then KOs self.
    let mut board = empty_board();
    board[0] = pmon("SSP 59", &[]).under(&["Magnemite"]);
    board[OWN_BENCH] = pmon("SSP 58", &[]);
    board[OPP] = pmon("SSP 65", &[]);
    let mut p = Position::on(board);
    p.discard[0] = cards(&["Lightning Energy", "Water Energy"]);
    let mut g = p.game();
    g.act(ability(0));
    // Min is 1: Done is not offered before picking at least one Energy.
    assert!(!g.legal(Action::Done));
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    assert!(g.legal(Action::Done));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));
    // Promote the sole Benched Magnemite after Magneton Knocks itself Out.
    assert_eq!(g.state.prompt_kind(), PromptKind::PromoteBenched);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("SSP", "58")));
    assert_eq!(g.energy(0), ids(&["Lightning Energy", "Water Energy"]));
    assert_eq!(g.view().opp_prizes_len, 5);
}

#[test]
fn ssp_60_magnezone_mighty_magnetism_and_zap_cannon() {
    let mut g = Position::vs(
        pmon(
            "SSP 60",
            &[
                "Lightning Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under(&["Magnemite", "Magneton"]),
        pmon("SSP 65", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    assert_ne!(g.opp_view().board[OPP].as_ref().unwrap().special_conditions & COND_CONFUSED, 0);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat)
    );

    // Zap Cannon locks slot 1 during the owner's next turn only.
    let mut gz = Position::vs(
        pmon(
            "SSP 60",
            &[
                "Lightning Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under(&["Magnemite", "Magneton"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    )
    .game();
    gz.act(ATTACK_1);
    assert_eq!(gz.damage(OPP), 150); // 180 - 30 Solid Body
    // P1 ends turn -> back to P0's next turn.
    gz.act_p1(Action::EndTurn);
    assert!(!gz.legal(ATTACK_1));
    assert!(gz.legal(ATTACK_0));
}

#[test]
fn ssp_61_rotom_crushing_pulse_and_energy_short() {
    let mut p = Position::vs(pmon("SSP 61", &["Lightning Energy"]), pmon("SSP 65", &[]));
    p.hand[1] = cards(&["Ultra Ball", "Counter Gain", "Boss's Orders", "Psychic Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    // Must discard both Ultra Ball (Item) and Counter Gain (Tool); cannot press Done early.
    assert!(!g.legal(Action::Done));
    assert_eq!(g.choices(), ids(&["Counter Gain", "Ultra Ball"]));
    g.act(choose("Ultra Ball"));
    assert!(!g.legal(Action::Done));
    g.act(choose("Counter Gain"));
    assert_eq!(sorted(g.opp_view().own_discard), ids(&["Counter Gain", "Ultra Ball"]));
    // P1 also draws 1 padding Psychic Energy at start of P1's turn.
    assert_eq!(
        sorted(g.opp_view().own_hand),
        ids(&["Boss's Orders", "Psychic Energy", "Psychic Energy"])
    );

    // No Items/Tools in opponent's hand: actor observes revealed hand and finishes with Done.
    let mut pn = Position::vs(pmon("SSP 61", &["Lightning Energy"]), pmon("SSP 65", &[]));
    pn.hand[1] = cards(&["Boss's Orders"]);
    let mut gn = pn.game();
    gn.act(ATTACK_0);
    assert_eq!(gn.legal_actions(), vec![Action::Done]);
    gn.act(Action::Done);
    assert!(gn.opp_view().own_discard.is_empty());

    // Energy Short: 20 per Energy attached to opponent's Active.
    let mut ge = Position::vs(
        pmon("SSP 61", &["Lightning Energy"]),
        pmon("SSP 65", &["Lightning Energy", "Psychic Energy", "Water Energy"]),
    )
    .game();
    ge.act(ATTACK_1);
    assert_eq!(ge.damage(OPP), 60);
}

#[test]
fn ssp_64_stunfisk_paralyzing_crackle() {
    let p = Position::vs(
        pmon("SSP 64", &["Lightning Energy", "Psychic Energy"]),
        pmon("SSP 65", &["Water Energy"]),
    );
    let mut heads = p.game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 50);
    assert_ne!(
        heads.opp_view().board[OPP].as_ref().unwrap().special_conditions & COND_PARALYZED,
        0
    );
    assert!(heads.opp_view().board[OPP].as_ref().unwrap().attached_energy.is_empty());

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 50);
    assert_eq!(
        tails.opp_view().board[OPP].as_ref().unwrap().special_conditions & COND_PARALYZED,
        0
    );
    assert_eq!(
        tails.opp_view().board[OPP].as_ref().unwrap().attached_energy,
        ids(&["Water Energy"])
    );
}

#[test]
fn ssp_65_tapu_koko_summon_lightning_and_prize_count() {
    let mut p = Position::vs(
        pmon("SSP 65", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    );
    p.deck[0] = vec![printed("SSP 58"), printed("SSP 50"), printed("SSP 60")];
    let mut g = p.game();
    g.act(ATTACK_0);
    // Only Lightning Pokemon offered (Magnemite & Magnezone, not Quaxly).
    assert!(g.choices().contains(&pid("SSP", "58")));
    assert!(g.choices().contains(&pid("SSP", "60")));
    assert!(!g.choices().contains(&pid("SSP", "50")));
    g.act(choose_def(pid("SSP", "58")));
    g.act(choose_def(pid("SSP", "60")));
    g.shuffle();
    assert_eq!(sorted(g.hand()), sorted(vec![pid("SSP", "58"), pid("SSP", "60")]));

    // Prize Count: equal prizes -> 90 (minus 30 Solid Body = 60).
    let mut g_eq = Position::vs(
        pmon("SSP 65", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    )
    .game();
    g_eq.act(ATTACK_1);
    assert_eq!(g_eq.damage(OPP), 60);

    // More prizes remaining than opponent -> 180 (minus 30 Solid Body = 150).
    let mut p_behind = Position::vs(
        pmon("SSP 65", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("SSP 54", &[]).under(&["Cetoddle"]),
    );
    p_behind.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g_behind = p_behind.game();
    g_behind.act(ATTACK_1);
    assert_eq!(g_behind.damage(OPP), 150);
}

#[test]
fn ssp_68_kilowattrel_ex_return_charge_and_thunder_lance() {
    let mut board = empty_board();
    board[0] = pmon("SSP 68", &["Lightning Energy"]).under_card(printed("SSP 66"));
    board[OWN_BENCH] = pmon("SSP 58", &[]);
    board[OPP] = pmon("SSP 54", &[]).under(&["Cetoddle"]);
    let mut p = Position::on(board);
    p.hand[0] = cards(&["Lightning Energy", "Lightning Energy", "Psychic Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    // Now Magnemite is Active and Kilowattrel ex is on the Bench; attach 2 [L] Energy to Kilowattrel ex.
    assert_eq!(g.slot_def(0), Some(pid("SSP", "58")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "68")));
    g.act(choose("Lightning Energy"));
    g.act(choose("Lightning Energy"));
    assert_eq!(
        g.energy(OWN_BENCH),
        ids(&["Lightning Energy", "Lightning Energy", "Lightning Energy"])
    );
    assert!(g.energy(0).is_empty());

    // Thunder Lance: 40 + 40 per [L] Energy attached (2 [L] = 120; 0 [L] + 2 [P] = 40).
    let mut g_l = Position::vs(
        pmon("SSP 68", &["Lightning Energy", "Lightning Energy"]).under_card(printed("SSP 66")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_l.act(ATTACK_1);
    assert_eq!(g_l.damage(OPP), 120);

    let mut g_p = Position::vs(
        pmon("SSP 68", &["Psychic Energy", "Psychic Energy"]).under_card(printed("SSP 66")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_p.act(ATTACK_1);
    assert_eq!(g_p.damage(OPP), 40);
}


#[test]
fn ssp_73_marill_rolling_tackle() {
    let mut g = Position::vs(
        pmon("SSP 73", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn ssp_74_azumarill_glistening_bubbles_and_double_edge() {
    // Without a Tera in play, [P] cannot pay for Double-Edge ([PPPP]).
    let no_tera = Position::vs(
        pmon("SSP 74", &["Psychic Energy"]).under(&["Marill"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    assert!(!no_tera.legal(ATTACK_0));

    // With a Tera creature on the actor's Bench, Double-Edge costs [P], deals 230, and 50 recoil.
    let mut board = empty_board();
    board[0] = pmon("SSP 74", &["Psychic Energy"]).under(&["Marill"]);
    board[OWN_BENCH] = pmon("SSP 36", &[]).under(&["Charcadet"]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut g = Position::on(board).game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(g.damage(0), 50);

    // Without Tera, four Psychic Energy pay the printed cost.
    let mut full = Position::vs(
        pmon("SSP 74", &["Psychic Energy"; 4]).under(&["Marill"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    assert!(full.legal(ATTACK_0));
    full.act(ATTACK_0);
    assert_eq!(full.damage(OPP), 230);
    assert_eq!(full.damage(0), 50);
}

#[test]
fn ssp_77_latios_skill_dive_and_jet_headbutt() {
    let mut board = empty_board();
    board[0] = pmon("SSP 77", &["Psychic Energy", "Psychic Energy", "Fire Energy"]);
    board[OPP] = pmon("SSP 111", &[]); // Passimian (Fighting, weak Psychic)
    board[OPP_BENCH] = pmon("SSP 111", &[]);
    board[OPP_BENCH + 1] = pmon("SSP 36", &[]).under(&["Charcadet"]); // Tera bench shield
    let g = Position::on(board).game();

    // Skill Dive on Active applies Weakness (50 * 2 = 100).
    let mut hit_active = g.fork();
    hit_active.act(ATTACK_0);
    hit_active.act(target(OPP));
    assert_eq!(hit_active.damage(OPP), 100);

    // Skill Dive on Bench skips Weakness (50 flat).
    let mut hit_bench = g.fork();
    hit_bench.act(ATTACK_0);
    hit_bench.act(target(OPP_BENCH));
    assert_eq!(hit_bench.damage(OPP_BENCH), 50);

    // Skill Dive on Tera Bench is blocked by Tera damage shield.
    let mut hit_tera = g.fork();
    hit_tera.act(ATTACK_0);
    hit_tera.act(target(OPP_BENCH + 1));
    assert_eq!(hit_tera.damage(OPP_BENCH + 1), 0);

    // Jet Headbutt hits Active for 110 (220 on weak Passimian -> KO).
    assert!(g.legal(ATTACK_1));
    assert_eq!(resolve_printing(&PrintingId::new("SSP", "203")), resolve_printing(&PrintingId::new("SSP", "77")));
}

#[test]
fn ssp_78_uxie_painful_memories_places_counters_on_all_opp_slots() {
    let mut board = empty_board();
    board[0] = pmon("SSP 78", &["Psychic Energy"]);
    board[OPP] = pmon("SSP 111", &[]); // weak Psychic, ignored by counters
    board[OPP_BENCH] = pmon("SSP 36", &[]).under(&["Charcadet"]); // Tera blocks damage, not counters
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(OPP_BENCH), 20);
}

#[test]
fn ssp_79_mesprit_full_heart_and_guardian_burst() {
    let mut board = empty_board();
    board[0] = pmon("SSP 79", &["Psychic Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("SSP 78", &[]); // Uxie
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Psychic Energy", "Psychic Energy", "Fire Energy"]);
    let g = pos.game();

    // Without Azelf on Bench, Guardian Burst deals 0.
    let mut missing = g.fork();
    missing.act(ATTACK_1);
    assert_eq!(missing.damage(OPP), 0);

    // Full Heart attaches up to 2 Basic Psychic Energy from hand to any own creatures.
    let mut attach_two = g.fork();
    attach_two.act(ATTACK_0);
    assert_eq!(attach_two.choices(), vec![id("Psychic Energy")]);
    attach_two.act(choose("Psychic Energy"));
    attach_two.act(target(0));
    attach_two.act(choose("Psychic Energy"));
    attach_two.act(target(OWN_BENCH));
    assert_eq!(attach_two.energy(0).len(), 3);
    assert_eq!(attach_two.energy(OWN_BENCH), vec![id("Psychic Energy")]);
    assert_eq!(attach_two.hand(), vec![id("Fire Energy")]);

    // Declining Full Heart is legal.
    let mut decline = g.fork();
    decline.act(ATTACK_0);
    decline.act(Action::Done);
    assert_eq!(decline.hand().len(), 3);

    // With both Uxie and Azelf on Bench, Guardian Burst deals 160.
    let mut b2 = empty_board();
    b2[0] = pmon("SSP 79", &["Psychic Energy", "Psychic Energy"]);
    b2[OWN_BENCH] = pmon("SSP 78", &[]);
    b2[OWN_BENCH + 1] = pmon("SSP 80", &[]);
    b2[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 160);
    assert_eq!(resolve_printing(&PrintingId::new("SSP", "204")), resolve_printing(&PrintingId::new("SSP", "79")));
}

#[test]
fn ssp_80_azelf_neurokinesis_scales_with_all_opp_counters() {
    let mut board = empty_board();
    board[0] = pmon("SSP 80", &["Psychic Energy", "Fire Energy"]);
    board[OPP] = mon("Mega Kangaskhan ex", &[]).dmg(20); // 2 counters
    board[OPP_BENCH] = pmon("SSP 88", &[]).dmg(30); // 3 counters
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20 + 10 + 5 * 10);
}

#[test]
fn ssp_81_sigilyph_double_draw_and_psy_bolt() {
    let mut pos = Position::vs(
        pmon("SSP 81", &["Psychic Energy", "Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = cards(&["Water Energy", "Grass Energy"]);
    let mut g = pos.game();

    let mut draw = g.fork();
    draw.act(ATTACK_0);
    assert_eq!(draw.hand().len(), 2);

    let mut tails = g.fork();
    tails.act(ATTACK_1);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 60);
    assert_eq!(tails.conditions(OPP), 0);

    g.act(ATTACK_1);
    g.flip(true);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.conditions(OPP), COND_PARALYZED);
}

#[test]
fn ssp_82_yamask_attacks() {
    let g = Position::vs(
        pmon("SSP 82", &["Psychic Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();

    let mut a0 = g.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);

    let mut a1 = g.fork();
    a1.act(ATTACK_1);
    assert_eq!(a1.damage(OPP), 20);
}

#[test]
fn ssp_88_xerneas_aurora_gain_and_giga_impact_lock() {
    let mut g = Position::vs(
        pmon("SSP 88", &["Psychic Energy", "Psychic Energy", "Fire Energy"]).dmg(50),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();

    let mut aurora = g.fork();
    aurora.act(ATTACK_0);
    assert_eq!(aurora.damage(OPP), 30);
    assert_eq!(aurora.damage(0), 20);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.state.active_seat(), Seat::P1);
    g.act_p1(Action::EndTurn);
    assert_eq!(g.state.active_seat(), Seat::P0);
    assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
}

#[test]
fn ssp_90_sandygast_sand_spray() {
    let mut g = Position::vs(
        pmon("SSP 90", &["Fire Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn ssp_92_tapu_lele_perplex_and_mental_crush() {
    let g = Position::vs(
        pmon("SSP 92", &["Psychic Energy", "Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();

    let mut perplex = g.fork();
    perplex.act(ATTACK_0);
    assert_eq!(perplex.damage(OPP), 20);
    assert_eq!(perplex.conditions(OPP), COND_CONFUSED);

    let mut plain = g.fork();
    plain.act(ATTACK_1);
    assert_eq!(plain.damage(OPP), 90);

    let mut poisoned = Position::vs(
        pmon("SSP 92", &["Psychic Energy", "Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]).cond(COND_POISONED),
    )
    .game();
    poisoned.act(ATTACK_1);
    assert_eq!(poisoned.damage(OPP), 100); // 90 attack + 10 Poison Checkup

    let mut confused = Position::vs(
        pmon("SSP 92", &["Psychic Energy", "Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]).cond(COND_CONFUSED),
    )
    .game();
    confused.act(ATTACK_1);
    assert_eq!(confused.damage(OPP), 180);
}

#[test]
fn ssp_94_flittle_splashing_dodge() {
    for heads in [false, true] {
        let mut g = Position::vs(
            pmon("SSP 94", &["Fire Energy"]),
            pmon("SSP 92", &["Psychic Energy", "Fire Energy"]),
        )
        .game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 10);
        g.act_p1(ATTACK_0); // Perplex 20 + Confuse
        assert_eq!(
            (g.damage(0), g.conditions(0)),
            if heads { (0, 0) } else { (20, COND_CONFUSED) }
        );
    }
}

#[test]
fn ssp_96_flutter_mane_perplexing_transfer_and_moonblast() {
    let mut board = empty_board();
    board[0] = pmon("SSP 96", &["Psychic Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("SSP 96", &[]).dmg(40); // Ancient
    board[OWN_BENCH + 1] = pmon("SSP 82", &[]).dmg(50); // non-Ancient
    board[OPP] = pmon("SSP 88", &["Psychic Energy", "Fire Energy"]);
    let mut g = Position::on(board).game();

    let mut transfer = g.fork();
    transfer.act(ATTACK_0);
    assert_eq!(transfer.slot_choices(), vec![OWN_BENCH]);
    transfer.act(target(OWN_BENCH));
    assert_eq!(transfer.damage(OWN_BENCH), 0);
    assert_eq!(transfer.damage(OPP), 40);

    // Attack-effect shield on opp Active blocks the counter transfer.
    let mut shielded = Position::on(board);
    shielded.effects.push(effect(
        EffectKind::PreventDamageAndEffectsHost,
        Seat::P1,
        Some(OPP),
        0,
    ));
    let mut sg = shielded.game();
    sg.act(ATTACK_0);
    sg.act(target(OWN_BENCH));
    assert_eq!(sg.damage(OWN_BENCH), 40);
    assert_eq!(sg.damage(OPP), 0);

    // Moonblast deals 70 and lowers Xerneas's Aurora Gain (30) by 30 to 0.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 70);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn ssp_97_gimmighoul_minor_errand_running_and_tackle() {
    let mut pos = Position::vs(
        pmon("SSP 97", &["Fire Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = cards(&["Psychic Energy", "Water Energy", "Marill"]);
    let mut g = pos.game();

    let mut search = g.fork();
    search.act(ATTACK_0);
    assert_eq!(search.choices(), ids(&["Psychic Energy", "Water Energy"]));
    search.act(choose("Psychic Energy"));
    search.act(choose("Water Energy"));
    search.settle();
    assert_eq!(sorted(search.hand()), ids(&["Psychic Energy", "Water Energy"]));
    assert_eq!(sorted(search.revealed()), ids(&["Psychic Energy", "Water Energy"]));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);

    // Empty deck: no-op without shuffle.
    let mut empty = Position::vs(
        pmon("SSP 97", &["Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn ssp_98_mankey_dual_chop_flips_two_coins_single_hit() {
    let base = Position::vs(
        pmon("SSP 98", &["Fighting Energy"]),
        mon("Fezandipiti ex", &[]), // Darkness, weak Fighting -> 20*2=40 on HH, 10*2=20 on HT/TH, 0 on TT
    )
    .game();

    // Two heads: single hit of 20 doubled by Fighting weakness = 40.
    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(true);
    assert_eq!(g.damage(OPP), 40);

    // One heads, one tails: single hit of 10 doubled = 20.
    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(false);
    assert_eq!(g.damage(OPP), 20);

    // Tails then heads: 20.
    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(false);
    g.flip(true);
    assert_eq!(g.damage(OPP), 20);

    // Two tails: 0.
    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(false);
    g.flip(false);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn ssp_99_primeape_sweep_the_leg_discards_energy_on_heads() {
    let base = Position::vs(
        pmon("SSP 99", &["Fighting Energy"]).under_card(printed("SSP 98")),
        mon("Duraludon", &["Metal Energy"]),
    )
    .game();

    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);
    assert!(g.energy(OPP).is_empty());

    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.energy(OPP), vec![id("Metal Energy")]);
}

#[test]
fn ssp_101_paldean_tauros_blocking_stomp_locks_basic_only() {
    // Against Basic opponent: deals 90 and locks attacking on opponent's next turn.
    let mut g = Position::vs(
        pmon(
            "SSP 101",
            &["Fighting Energy", "Fighting Energy", "Fighting Energy"],
        ),
        mon("Duraludon", &["Metal Energy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P1)
    );
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn ssp_101_paldean_tauros_blocking_stomp_allows_evolution_to_attack() {
    let mut g = Position::vs(
        pmon(
            "SSP 101",
            &["Fighting Energy", "Fighting Energy", "Fighting Energy"],
        ),
        pmon("SSP 99", &["Fighting Energy"]).under_card(printed("SSP 98")),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert!(
        !g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
    assert!(g.legal(ATTACK_0));
}

#[test]
fn ssp_103_donphan_knock_flat_ignores_defender_effects() {
    let mut pos = Position::vs(
        pmon("SSP 103", &["Fighting Energy"]).under(&["Phanpy"]),
        mon("Duraludon", &[]),
    );
    pos.effects
        .push(effect(EffectKind::ReduceDamageTakenHost, Seat::P1, Some(OPP), 30));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn ssp_103_donphan_guarded_rolling_discards_two_energy_and_reduces_damage() {
    let mut g = Position::vs(
        pmon(
            "SSP 103",
            &["Fighting Energy", "Fighting Energy", "Fighting Energy"],
        )
        .under(&["Phanpy"]),
        mon("Duraludon", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(choose("Fighting Energy"));
    g.act(choose("Fighting Energy"));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.energy(0), vec![id("Fighting Energy")]);
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::ReduceDamageTakenHost && e.subject_seat == Seat::P0 && e.param == 100
    }));
}

#[test]
fn ssp_104_trapinch_call_for_family_benches_up_to_two_basics() {
    let mut pos = Position::vs(pmon("SSP 104", &["Fighting Energy"]), mon("Duraludon", &[]));
    pos.deck[0] = vec![printed("SSP 102"), printed("SSP 108")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("SSP", "102")));
    g.act(choose_def(pid("SSP", "108")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "102")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("SSP", "108")));
}

#[test]
fn ssp_105_vibrava_screech_adds_50_after_wr_on_next_own_turn() {
    let mut g = Position::vs(
        pmon("SSP 105", &["Fighting Energy", "Fighting Energy"]).under(&["Trapinch"]),
        mon("Fezandipiti ex", &[]), // 210 HP, Darkness, weak Fighting
    )
    .game();
    g.act(ATTACK_0); // Screech
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::IncreaseDamageTaken && e.subject_seat == Seat::P1 && e.param == 50
    }));
    g.act(Action::EndTurn); // P1 passes
    // P0 turn 5: Cutting Wind (50) * 2 (weakness) + 50 (Screech) = 150
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn ssp_106_flygon_ex_reversing_storm_optional_switch() {
    let mut board = empty_board();
    board[0] = pmon("SSP 106", &["Fighting Energy"]).under(&["Trapinch", "Vibrava"]);
    board[OWN_BENCH] = pmon("SSP 104", &[]);
    board[OPP] = mon("Latias ex", &[]); // 210 HP, resists Fighting -> takes 130 - 30 = 100 and stays alive
    let base = Position::on(board).game();

    // Choose to stay (mode 0).
    let mut g = base.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
    g.act(count(0));
    assert_eq!(g.slot_def(0), Some(pid("SSP", "106")));

    // Choose to switch (mode 1).
    let mut g = base.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
    g.act(count(1));
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("SSP", "104")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SSP", "106")));
}

#[test]
fn ssp_106_flygon_ex_sonic_peridot_hits_ex_without_wr_and_respects_tera() {
    let mut board = empty_board();
    board[0] = pmon(
        "SSP 106",
        &["Water Energy", "Fighting Energy", "Metal Energy"],
    )
    .under(&["Trapinch", "Vibrava"]);
    board[OPP] = mon("Fezandipiti ex", &[]); // Active ex, weak Fighting -> 100 (no weakness)
    board[OPP_BENCH] = mon("Latias ex", &[]); // Benched non-Tera ex, resists Fighting -> 100 (no resist)
    board[OPP_BENCH + 1] = mon("Ceruledge ex", &[]).under(&["Charcadet"]); // Benched Tera ex -> shielded (0)
    board[OPP_BENCH + 2] = mon("Duraludon", &[]); // Non-ex -> 0
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(OPP_BENCH), 100);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
    assert_eq!(g.damage(OPP_BENCH + 2), 0);
}

#[test]
fn ssp_108_drilbur_and_109_excadrill_mill_and_metal_bench_bonus() {
    // Drilbur Burrow mills 1 card from opponent's deck (plus P1's auto-draw at start of P1's turn = -2).
    let mut g = Position::vs(pmon("SSP 108", &["Fighting Energy"]), mon("Duraludon", &[])).game();
    let before = g.opp_view().own_deck_len;
    let discard_before = g.opp_view().own_discard.len();
    g.act(ATTACK_0);
    assert_eq!(g.opp_view().own_deck_len, before - 2);
    assert_eq!(g.opp_view().own_discard.len(), discard_before + 1);

    // Excadrill Drill Smash without Metal bench: 60.
    let mut g = Position::vs(
        pmon("SSP 109", &["Fighting Energy", "Fighting Energy"]).under_card(printed("SSP 108")),
        mon("Duraludon", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);

    // Excadrill Drill Smash with Metal bench: 60 + 80 = 140 (KO on 130 HP Duraludon -> slot cleared).
    let mut board = empty_board();
    board[0] = pmon("SSP 109", &["Fighting Energy", "Fighting Energy"]).under_card(printed("SSP 108"));
    board[OWN_BENCH] = mon("Beldum", &[]);
    board[OPP] = mon("Latias ex", &[]); // 210 HP, resists Fighting -> 140 - 30 = 110
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 110);
}

#[test]
fn ssp_110_landorus_fist_of_focus_attaches_and_buster_swing_ignores_resist() {
    let mut pos = Position::vs(
        pmon("SSP 110", &["Fighting Energy"]),
        mon("Latias ex", &[]), // Psychic, resists Fighting
    );
    pos.discard[0] = vec![card("Fighting Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fighting Energy"));
    // 30 - 30 (resistance) = 0 damage; Energy attached from discard.
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.energy(0).len(), 2);

    // Buster Swing ignores Fighting resistance -> 130 damage.
    let mut g = Position::vs(
        pmon(
            "SSP 110",
            &[
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
            ],
        ),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
}

#[test]
fn ssp_112_clobbopus_and_113_grapploct_damaged_cost_override() {
    let mut g = Position::vs(pmon("SSP 112", &["Fighting Energy"]), mon("Duraludon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);

    // Undamaged Grapploct with 1 [F] cannot use Raging Tentacles.
    let g = Position::vs(
        pmon("SSP 113", &["Fighting Energy"]).under_card(printed("SSP 112")),
        mon("Latias ex", &[]),
    )
    .game();
    assert!(!g.legal(ATTACK_1));

    // Damaged Grapploct with 1 [F] CAN use Raging Tentacles (130 - 30 resist = 100).
    let mut g = Position::vs(
        pmon("SSP 113", &["Fighting Energy"])
            .under_card(printed("SSP 112"))
            .dmg(10),
        mon("Latias ex", &[]),
    )
    .game();
    assert!(g.legal(ATTACK_1));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn ssp_114_glimmet_rock_hurl_ignores_resistance() {
    let mut g = Position::vs(
        pmon("SSP 114", &["Fighting Energy"]),
        mon("Latias ex", &[]), // resists Fighting
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn ssp_122_alolan_diglett_and_123_alolan_dugtrio_free_attacks() {
    let base = Position::vs(pmon("SSP 122", &[]), mon("Duraludon", &[])).game();
    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);

    let mut g = base.fork();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 0);

    // Alolan Dugtrio with exactly 3 cards in hand -> 120.
    let mut pos = Position::vs(
        pmon("SSP 123", &[]).under_card(printed("SSP 122")),
        mon("Duraludon", &[]),
    );
    pos.hand[0] = vec![card("Metal Energy"); 3];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    // Alolan Dugtrio with 2 cards in hand -> 0.
    let mut pos = Position::vs(
        pmon("SSP 123", &[]).under_card(printed("SSP 122")),
        mon("Duraludon", &[]),
    );
    pos.hand[0] = vec![card("Metal Energy"); 2];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn ssp_124_skarmory_steel_wing_reduces_damage() {
    let mut g = Position::vs(
        pmon("SSP 124", &["Metal Energy", "Metal Energy"]),
        mon("Duraludon", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::ReduceDamageTakenHost && e.subject_seat == Seat::P0 && e.param == 30
    }));
}


#[test]
fn ssp_125_registeel_raging_hammer_scales_with_own_damage() {
    let mut g = Position::vs(
        pmon("SSP 125", &["Metal Energy", "Metal Energy"]).dmg(40),
        pmon("SSP 144", &[]),
    )
    .game();
    g.act(ATTACK_0);
    // 60 + 4 * 10 = 100
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn ssp_126_bronzor_shield_attack_coin_flip() {
    let mut heads = Position::vs(
        pmon("SSP 126", &["Metal Energy", "Metal Energy"]),
        pmon("SSP 144", &[]),
    )
    .game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
}

#[test]
fn ssp_127_bronzong_double_impact_flips_two_coins() {
    let mut base = Position::vs(
        pmon("SSP 127", &["Metal Energy", "Metal Energy", "Metal Energy"]).under(&["Bronzor"]),
        pmon("SSP 144", &[]),
    )
    .game();
    // 2 heads -> 200 (KOs 150 HP Snorlax)
    let mut hh = base.fork();
    hh.act(ATTACK_1);
    hh.resolve(&[HEADS, HEADS]);
    assert_eq!(hh.view().own_prizes_len, 5);

    // 1 head -> 100
    let mut ht = base.fork();
    ht.act(ATTACK_1);
    ht.resolve(&[HEADS, TAILS]);
    assert_eq!(ht.damage(OPP), 100);

    let mut th = base.fork();
    th.act(ATTACK_1);
    th.resolve(&[TAILS, HEADS]);
    assert_eq!(th.damage(OPP), 100);

    // 0 heads -> 0
    base.act(ATTACK_1);
    base.resolve(&[TAILS, TAILS]);
    assert_eq!(base.damage(OPP), 0);
}

#[test]
fn ssp_128_klefki_stick_n_draw_requires_discard() {
    // Empty hand -> no discard, no draw.
    let mut empty = Position::vs(pmon("SSP 128", &["Metal Energy"]), pmon("SSP 144", &[])).game();
    let deck_before = empty.deck_len();
    empty.act(ATTACK_0);
    assert_eq!(empty.hand().len(), 0);
    assert_eq!(empty.deck_len(), deck_before);

    // Non-empty hand -> discard 1, draw 2.
    let mut pos = Position::vs(pmon("SSP 128", &["Metal Energy"]), pmon("SSP 144", &[]));
    pos.hand[0] = vec![card("Fire Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.discard(), vec![id("Fire Energy")]);
    assert_eq!(g.hand().len(), 2);
}

#[test]
fn ssp_129_duraludon_duralubeam_discards_two_energy() {
    let mut g = Position::vs(
        pmon("SSP 129", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("SSP 144", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(choose("Metal Energy"));
    g.act(choose("Metal Energy"));
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.energy(0), vec![id("Metal Energy")]);
    assert_eq!(g.discard().len(), 2);
}

#[test]
fn ssp_132_iron_crown_deleting_slash_and_future_trait() {
    assert_ne!(
        crate::lookup_card(&PrintingId::new("SSP", "132"))
            .unwrap()
            .trait_mask
            & crate::traits::TRAIT_FUTURE,
        0
    );

    // 2 opposing bench -> 40.
    let mut board2 = empty_board();
    board2[0] = pmon("SSP 132", &["Metal Energy", "Metal Energy"]);
    board2[OPP] = pmon("SSP 144", &[]);
    board2[OPP_BENCH] = pmon("SSP 152", &[]);
    board2[OPP_BENCH + 1] = pmon("SSP 152", &[]);
    let mut g2 = Position::on(board2).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 40);

    // 3 opposing bench -> 120.
    let mut board3 = empty_board();
    board3[0] = pmon("SSP 132", &["Metal Energy", "Metal Energy"]);
    board3[OPP] = pmon("SSP 144", &[]);
    board3[OPP_BENCH] = pmon("SSP 152", &[]);
    board3[OPP_BENCH + 1] = pmon("SSP 152", &[]);
    board3[OPP_BENCH + 2] = pmon("SSP 152", &[]);
    let mut g3 = Position::on(board3).game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 120);
}

#[test]
fn ssp_135_dialga_time_manipulation_orders_top_two_after_shuffle() {
    let mut pos = Position::vs(pmon("SSP 135", &["Psychic Energy"]), pmon("SSP 144", &[]));
    pos.deck[0] = vec![card("Fire Energy"), card("Metal Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Pick Fire Energy first (top), then Metal Energy (second).
    g.act(choose("Fire Energy"));
    g.act(choose("Metal Energy"));
    g.shuffle();
    // Next turn P0 auto-draws Fire Energy, then checking deck top isn't exposed directly;
    // end P1's turn to draw top card and verify it is Fire Energy.
    g.act_p1(Action::EndTurn);
    assert_eq!(g.hand(), vec![id("Fire Energy")]);
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert_eq!(g.hand(), vec![id("Fire Energy"), id("Metal Energy")]);
}

#[test]
fn ssp_137_turtonator_fully_singe_only_discards_from_ex() {
    // Non-ex opposing Active -> no Energy discarded.
    let mut non_ex = Position::vs(
        pmon("SSP 137", &["Fire Energy"]),
        pmon("SSP 144", &["Fire Energy"]),
    )
    .game();
    non_ex.act(ATTACK_0);
    assert_eq!(non_ex.energy(OPP), vec![id("Fire Energy")]);

    // ex opposing Active -> discards 1 Energy (choose when distinct).
    let mut vs_ex = Position::vs(
        pmon("SSP 137", &["Fire Energy"]),
        pmon("SSP 130", &["Metal Energy", "Fire Energy"]).under(&["Duraludon"]),
    )
    .game();
    vs_ex.act(ATTACK_0);
    vs_ex.act(choose("Metal Energy"));
    assert_eq!(vs_ex.energy(OPP), vec![id("Fire Energy")]);
}

#[test]
fn ssp_138_applin_nutrients_and_trip_over() {
    // No damaged friendly creature -> no-op.
    let mut clean = Position::vs(pmon("SSP 138", &["Grass Energy"]), pmon("SSP 144", &[])).game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(0), 0);

    // Damaged bench creature -> actor chooses it and heals 30.
    let mut board = empty_board();
    board[0] = pmon("SSP 138", &["Grass Energy"]);
    board[OWN_BENCH] = pmon("SSP 144", &[]).dmg(50);
    board[OPP] = pmon("SSP 144", &[]);
    let mut heal = Position::on(board).game();
    heal.act(ATTACK_0);
    heal.act(target(OWN_BENCH));
    assert_eq!(heal.damage(OWN_BENCH), 20);

    // Trip Over coin flip.
    let mut heads = Position::vs(
        pmon("SSP 138", &["Grass Energy", "Fire Energy"]),
        pmon("SSP 144", &[]),
    )
    .game();
    let mut tails = heads.fork();
    heads.act(ATTACK_1);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 50);
    tails.act(ATTACK_1);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
}

#[test]
fn ssp_139_flapple_acidic_spit_scales_with_opp_counters() {
    let mut g = Position::vs(
        pmon("SSP 139", &["Grass Energy"]).under(&["Applin"]),
        pmon("SSP 144", &[]).dmg(40),
    )
    .game();
    g.act(ATTACK_0);
    // 40 (existing) + 4 * 20 = 120
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn ssp_140_appletun_melting_sweetness_locks_defender_and_wild_tackle_recoils() {
    // Melting Sweetness deals 50 and prevents defending Active from attacking next turn.
    let mut lock = Position::vs(
        pmon("SSP 140", &["Grass Energy", "Grass Energy"]).under(&["Applin"]),
        pmon("SSP 144", &["Fire Energy"]),
    )
    .game();
    lock.act(ATTACK_0);
    assert_eq!(lock.damage(OPP), 50);
    assert_eq!(lock.state.chooser(), Seat::P1);
    assert!(!lock.legal(ATTACK_0));
    assert!(lock
        .state
        .active_effects_view()
        .iter()
        .any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P1));

    // Wild Tackle deals 130 and 20 self recoil.
    let mut recoil = Position::vs(
        pmon("SSP 140", &["Grass Energy", "Fire Energy"]).under(&["Applin"]),
        pmon("SSP 144", &[]),
    )
    .game();
    recoil.act(ATTACK_1);
    assert_eq!(recoil.damage(OPP), 130);
    assert_eq!(recoil.damage(0), 20);
}

#[test]
fn ssp_141_eternatus_dyna_blast_and_world_ender() {
    // Dyna-Blast vs non-ex -> 10.
    let mut non_ex = Position::vs(pmon("SSP 141", &["Darkness Energy"]), pmon("SSP 144", &[])).game();
    non_ex.act(ATTACK_0);
    assert_eq!(non_ex.damage(OPP), 10);

    // Dyna-Blast vs ex -> 90.
    let mut vs_ex = Position::vs(
        pmon("SSP 141", &["Darkness Energy"]),
        pmon("SSP 130", &[]).under(&["Duraludon"]),
    )
    .game();
    vs_ex.act(ATTACK_0);
    assert_eq!(vs_ex.damage(OPP), 90);

    // World Ender with no Stadium -> does nothing.
    let mut no_stad = Position::vs(
        pmon("SSP 141", &["Fire Energy", "Darkness Energy", "Darkness Energy"]),
        pmon("SSP 144", &[]),
    )
    .game();
    no_stad.act(ATTACK_1);
    assert_eq!(no_stad.damage(OPP), 0);

    // World Ender with Stadium -> discards Stadium and deals 230 (KOs 150 HP Snorlax).
    let mut with_stad = Position::vs(
        pmon("SSP 141", &["Fire Energy", "Darkness Energy", "Darkness Energy"]),
        pmon("SSP 144", &[]),
    );
    with_stad.stadium = Some((printed("SSP 180"), Seat::P0));
    let mut gs = with_stad.game();
    gs.act(ATTACK_1);
    assert!(gs.view().stadium.is_none());
    assert_eq!(gs.view().own_prizes_len, 5);
}

#[test]
fn ssp_144_snorlax_spike_draw() {
    let mut g = Position::vs(pmon("SSP 144", &["Fire Energy"]), pmon("SSP 144", &[])).game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.hand().len(), 1);
    assert_eq!(g.deck_len(), deck_before - 1);
}

#[test]
fn ssp_148_swablu_disarming_voice_confuses() {
    let mut g = Position::vs(pmon("SSP 148", &["Fire Energy"]), pmon("SSP 144", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn ssp_149_zangoose_fury_cutter_all_head_counts() {
    let base = Position::vs(pmon("SSP 149", &["Fire Energy"]), pmon("SSP 144", &[])).game();
    for (coins, expected) in [
        ([TAILS, TAILS, TAILS], 10),
        ([HEADS, TAILS, TAILS], 30),
        ([HEADS, HEADS, TAILS], 60),
        ([HEADS, HEADS, HEADS], 90),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "coins={coins:?}");
    }
}

#[test]
fn ssp_150_kecleon_expert_hider_and_lick_whip() {
    // Expert Hider prevents incoming attack damage on heads, takes full damage on tails.
    let mut base = Position::vs(
        pmon("SSP 152", &["Fire Energy", "Fire Energy"]),
        pmon("SSP 150", &[]),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 0);

    base.act(ATTACK_0);
    base.flip(false);
    assert_eq!(base.damage(OPP), 30);

    // Lick Whip hits chosen Benched target for 30 (no W/R on Bench).
    let mut board = empty_board();
    board[0] = pmon("SSP 150", &["Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("SSP 144", &[]);
    board[OPP_BENCH] = pmon("SSP 144", &[]);
    let mut snipe = Position::on(board).game();
    snipe.act(ATTACK_0);
    snipe.act(target(OPP_BENCH));
    assert_eq!(snipe.damage(OPP_BENCH), 30);
    assert_eq!(snipe.damage(OPP), 0);
}

#[test]
fn ssp_152_rufflet_flap_hits_for_30() {
    let mut g = Position::vs(
        pmon("SSP 152", &["Fire Energy", "Fire Energy"]),
        pmon("SSP 144", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}


#[test]
fn ssp_153_braviary_drag_off_switches_and_damages_new_active() {
    let mut board = empty_board();
    board[0] = pmon("SSP 153", &["Psychic Energy", "Psychic Energy"]).under(&["Rufflet"]);
    board[OPP] = pmon("SSP 151", &[]); // Bouffalant (130 HP)
    board[OPP_BENCH] = pmon("SSP 151", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // Without an opposing Benched creature, Drag Off neither switches nor deals damage.
    let mut alone = empty_board();
    alone[0] = pmon("SSP 153", &["Psychic Energy", "Psychic Energy"]).under(&["Rufflet"]);
    alone[OPP] = pmon("SSP 151", &[]);
    let mut ag = Position::on(alone).game();
    ag.act(ATTACK_0);
    assert_eq!(ag.damage(OPP), 0);
}

#[test]
fn ssp_153_braviary_blasting_wind_damage() {
    let mut board = empty_board();
    board[0] = pmon(
        "SSP 153",
        &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
    )
    .under(&["Rufflet"]);
    board[OPP] = pmon("SSP 151", &[]); // 130 HP
    let mut g = Position::on(board).game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn ssp_154_helioptile_tiny_bolt_and_reckless_charge_recoil() {
    let mut board = empty_board();
    board[0] = pmon(
        "SSP 154",
        &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
    );
    board[OPP] = pmon("SSP 151", &[]);
    let mut g = Position::on(board).game();

    let mut bolt = g.fork();
    bolt.act(ATTACK_0);
    assert_eq!(bolt.damage(OPP), 10);
    assert_eq!(bolt.damage(0), 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn ssp_155_heliolisk_parabolic_charge_fetches_any_energy_and_respects_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("SSP 155", &["Psychic Energy"]).under_card(printed("SSP 154"));
    board[OPP] = pmon("SSP 151", &[]);
    let mut pos = Position::on(board);
    pos.pad = Pad::Discard;
    pos.deck[0] = vec![
        card("Fire Energy"),
        card("Water Energy"),
        card("Boomerang Energy"),
        card("Psychic Energy"),
        card("Grass Energy"),
        printed("SSP 151"),
    ];
    let mut g = pos.game();

    g.act(ATTACK_0);
    let offered = g.choices();
    assert!(offered.contains(&id("Boomerang Energy")));
    assert!(offered.contains(&id("Fire Energy")));
    assert!(!offered.contains(&pid("SSP", "151")));

    g.act(choose("Fire Energy"));
    g.act(choose("Boomerang Energy"));
    g.act(Action::Done);
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        ids(&["Fire Energy", "Boomerang Energy"])
    );
    assert_eq!(
        sorted(g.revealed()),
        ids(&["Fire Energy", "Boomerang Energy"])
    );

    // Empty deck: no prompt or shuffle.
    let mut empty_board_pos = Position::on({
        let mut b = empty_board();
        b[0] = pmon("SSP 155", &["Psychic Energy"]).under_card(printed("SSP 154"));
        b[OPP] = pmon("SSP 151", &[]);
        b
    });
    empty_board_pos.pad = Pad::Discard;
    empty_board_pos.deck[0] = vec![];
    let mut eg = empty_board_pos.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn ssp_157_tandemaus_play_rough_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("SSP 157", &["Psychic Energy"]);
    board[OPP] = pmon("SSP 151", &[]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn ssp_159_cyclizar_ex_tera_shield_break_through_and_optional_draw() {
    let mut board = empty_board();
    board[0] = pmon(
        "SSP 159",
        &["Grass Energy", "Fire Energy", "Psychic Energy"],
    );
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP, neutral to Colorless
    board[OPP_BENCH] = pmon("SSP 151", &[]); // weak Fighting, still takes 30 on Bench
    board[OPP_BENCH + 1] = pmon("SSP 159", &[]); // Tera ex on Bench: takes 0
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Water Energy",
        "Grass Energy",
        "Lightning Energy",
        "Metal Energy",
    ]);
    let mut g = pos.game();

    // Break Through hits Active for 130 and chosen unshielded Bench for 30; Tera Bench takes 0.
    let mut bt = g.fork();
    bt.act(ATTACK_0);
    bt.act(target(OPP_BENCH + 1));
    assert_eq!(bt.damage(OPP), 130);
    assert_eq!(bt.damage(OPP_BENCH + 1), 0);

    let mut bt2 = g.fork();
    bt2.act(ATTACK_0);
    bt2.act(target(OPP_BENCH));
    assert_eq!(bt2.damage(OPP), 130);
    assert_eq!(bt2.damage(OPP_BENCH), 30);

    // Zircon Road: choose to skip drawing.
    let mut skip = g.fork();
    skip.act(ATTACK_1);
    skip.act(count(0));
    assert_eq!(skip.damage(OPP), 180);
    assert_eq!(skip.hand().len(), 0);

    // Zircon Road: choose to draw 5 cards.
    g.act(ATTACK_1);
    g.act(count(1));
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.hand().len(), 5);

    // Zircon Road with empty deck: deals 180 and skips draw prompt.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon(
            "SSP 159",
            &["Grass Energy", "Fire Energy", "Psychic Energy"],
        );
        b[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_1);
    assert_eq!(eg.damage(OPP), 180);
    assert_eq!(eg.hand().len(), 0);
}

#[test]
fn ssp_172_dragon_elixir_heals_only_damaged_active_dragon() {
    let elixir = printed("SSP 172");

    // Damaged Active Dragon: legal and heals 60.
    let mut pos = Position::vs(mon("Raging Bolt", &[]).dmg(80), mon("Raging Bolt", &[]));
    pos.hand[0] = vec![elixir];
    let mut g = pos.game();
    assert!(g.legal(play_card(elixir)));
    g.act(play_card(elixir));
    assert_eq!(g.damage(0), 20);

    // Undamaged Active Dragon: illegal.
    let mut healthy = Position::vs(mon("Raging Bolt", &[]), mon("Raging Bolt", &[]));
    healthy.hand[0] = vec![elixir];
    let hg = healthy.game();
    assert!(!hg.legal(play_card(elixir)));

    // Damaged non-Dragon Active: illegal.
    let mut wrong_type = Position::vs(pmon("SSP 151", &[]).dmg(40), mon("Raging Bolt", &[]));
    wrong_type.hand[0] = vec![elixir];
    let wg = wrong_type.game();
    assert!(!wg.legal(play_card(elixir)));
}

#[test]
fn ssp_173_drasna_shuffles_hand_and_draws_8_or_3() {
    let drasna = printed("SSP 173");

    let mut pos = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    pos.hand[0] = vec![drasna, card("Fire Energy"), card("Water Energy")];
    let mut g = pos.game();

    let mut heads = g.fork();
    heads.act(play_card(drasna));
    heads.shuffle();
    heads.flip(true);
    assert_eq!(heads.hand().len(), 8);

    g.act(play_card(drasna));
    g.shuffle();
    g.flip(false);
    assert_eq!(g.hand().len(), 3);

    // Empty remaining hand with non-empty deck is still legal.
    let mut empty_hand = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    empty_hand.hand[0] = vec![drasna];
    let ehg = empty_hand.game();
    assert!(ehg.legal(play_card(drasna)));

    // Empty remaining hand AND empty deck is illegal.
    let mut both_empty = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    both_empty.pad = Pad::Discard;
    both_empty.deck[0] = vec![];
    both_empty.hand[0] = vec![drasna];
    let beg = both_empty.game();
    assert!(!beg.legal(play_card(drasna)));
}

#[test]
fn ssp_176_energy_search_pro_ace_spec_picks_distinct_basic_energy_types() {
    let esp = printed("SSP 176");
    let def = lookup_card(&PrintingId::new("SSP", "176")).unwrap();
    assert!(def.is_ace_spec);

    let mut pos = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    pos.pad = Pad::Discard;
    pos.hand[0] = vec![esp];
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Fire Energy",
        "Water Energy",
        "Grass Energy",
        "Boomerang Energy",
    ]);
    let mut g = pos.game();

    g.act(play_card(esp));
    let first = g.choices();
    assert_eq!(
        first,
        ids(&["Fire Energy", "Grass Energy", "Water Energy"])
    );
    g.act(choose("Fire Energy"));
    let second = g.choices();
    assert_eq!(second, ids(&["Grass Energy", "Water Energy"]));
    g.act(choose("Water Energy"));
    g.act(Action::Done);
    g.settle();
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(sorted(g.revealed()), ids(&["Fire Energy", "Water Energy"]));

    // Empty deck: illegal.
    let mut empty = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    empty.hand[0] = vec![esp];
    assert!(!empty.game().legal(play_card(esp)));
}

#[test]
fn ssp_182_megaton_blower_ace_spec_discards_opp_tools_special_energy_and_stadium() {
    let blower = printed("SSP 182");
    let def = lookup_card(&PrintingId::new("SSP", "182")).unwrap();
    assert!(def.is_ace_spec);

    // No Tools, no Special Energy, no Stadium: illegal.
    let mut none_pos = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &["Psychic Energy"]));
    none_pos.hand[0] = vec![blower];
    assert!(!none_pos.game().legal(play_card(blower)));

    // Stadium only: legal and discards Stadium.
    let mut stad_pos = Position::vs(pmon("SSP 151", &[]), pmon("SSP 151", &[]));
    stad_pos.hand[0] = vec![blower];
    stad_pos.stadium = Some((card("Lively Stadium"), Seat::P1));
    let mut sg = stad_pos.game();
    assert!(sg.legal(play_card(blower)));
    sg.act(play_card(blower));
    assert_eq!(sg.view().stadium, None);

    // Full clear: discards all opp Tools, opp Special Energy, and Stadium while preserving
    // opp Basic Energy and own Tools/Special Energy.
    let mut board = empty_board();
    board[0] = pmon("SSP 151", &["Boomerang Energy"]).tools(&["Counter Gain"]);
    board[OPP] = pmon("SSP 151", &["Boomerang Energy", "Psychic Energy"])
        .tools(&["Counter Gain"]);
    board[OPP_BENCH] = pmon("SSP 151", &["Psychic Energy"]).tools(&["Rescue Board"]);
    let mut full = Position::on(board);
    full.hand[0] = vec![blower];
    full.stadium = Some((card("Lively Stadium"), Seat::P1));
    let mut fg = full.game();

    fg.act(play_card(blower));
    assert_eq!(fg.view().stadium, None);
    assert!(fg.tools(OPP).is_empty());
    assert!(fg.tools(OPP_BENCH).is_empty());
    assert_eq!(fg.energy(OPP), ids(&["Psychic Energy"]));
    assert_eq!(fg.energy(OPP_BENCH), ids(&["Psychic Energy"]));
    assert_eq!(fg.tools(0), ids(&["Counter Gain"]));
    assert_eq!(fg.energy(0), ids(&["Boomerang Energy"]));
}
