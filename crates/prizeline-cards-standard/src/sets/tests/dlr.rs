//! Delta Reign (`DLR`) card behavior tests.

use crate::test_harness::*;


// --- DLR_01_1_26 ---

// Focused tests for slice DLR_01_1_26.
// Uses crate::test_harness::*. All test names are prefixed with `dlr_<num>_`.
// NOTE: `dlr_7_vespiquen_*` requires DLR/6 Combee (blocked on needs_engine_primitives) before
// DLR/7 Vespiquen can compile into 2026-dlr.rs.

#[test]
fn dlr_1_heracross_spike_draw_and_high_horsepower_recoil() {
    let mut board = empty_board();
    board[0] = pmon("DLR 1", &["Grass Energy", "Grass Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP, neutral to Grass
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    let mut spike = g.fork();
    spike.act(ATTACK_0);
    assert_eq!(spike.damage(OPP), 20);
    assert_eq!(spike.hand().len(), 2);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn dlr_2_surskit_multiply_searches_same_species_and_respects_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("DLR 2", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![printed("DLR 2"), printed("DLR 2")];
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert!(g.choices().contains(&pid("DLR", "2")));
    g.act(choose_def(pid("DLR", "2")));
    g.act(choose_def(pid("DLR", "2")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("DLR", "2")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("DLR", "2")));

    // Empty deck: attack succeeds without opening a search prompt or shuffling.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DLR 2", &["Psychic Energy"]);
        b[OPP] = pmon("DLR 9", &[]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

// dlr_7_vespiquen deferred until DLR/6 Combee lands.

#[test]
fn dlr_8_shaymin_overrun_hits_active_and_bench_without_wr() {
    let mut board = empty_board();
    board[0] = pmon("DLR 8", &["Grass Energy"]);
    board[OPP] = pmon("DLR 15", &[]); // Smoliv (60 HP)
    board[OPP_BENCH] = pmon("DLR 15", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(OPP_BENCH), 20);
}

#[test]
fn dlr_9_virizion_double_draw() {
    let mut board = empty_board();
    board[0] = pmon("DLR 9", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 15", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 2);
}

#[test]
fn dlr_10_wimpod_punk_out_free_retreat_only_vs_opp_ex() {
    let mut board = empty_board();
    board[0] = pmon("DLR 10", &[]);
    board[OWN_BENCH] = pmon("DLR 9", &[]);
    board[OPP] = pmon("DLR 23", &[]); // Heat Rotom ex
    let g = Position::on(board).game();
    assert!(g.legal(retreat(OWN_BENCH)));

    let mut no_ex_board = empty_board();
    no_ex_board[0] = pmon("DLR 10", &[]);
    no_ex_board[OWN_BENCH] = pmon("DLR 9", &[]);
    no_ex_board[OPP] = pmon("DLR 9", &[]);
    let ng = Position::on(no_ex_board).game();
    assert!(!ng.legal(retreat(OWN_BENCH)));
}

#[test]
fn dlr_11_mega_golisopod_ex_finishing_blow_and_quadruple_hold() {
    let mut board = empty_board();
    board[0] = pmon("DLR 11", &["Grass Energy", "Psychic Energy", "Psychic Energy"]).under(&["Wimpod"]);
    board[OPP] = pmon("DLR 11", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]).under(&["Wimpod"]).dmg(10);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    let mut g = Position::on(board).game();

    let mut fb = g.fork();
    fb.act(ATTACK_0);
    assert_eq!(fb.damage(OPP), 230); // 10 + 60 + 160

    let mut clean = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DLR 11", &["Grass Energy"]).under(&["Wimpod"]);
        b[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
        b
    })
    .game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 60);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 170); // 10 + 160
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn dlr_12_sprigatito_play_rough_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("DLR 12", &["Grass Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut heads = Position::on(board).game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn dlr_14_meowscarada_ex_evolves_from_floragato_and_snipes_damaged_bench() {
    assert_eq!(
        def_of("Meowscarada ex").evolves_from_species,
        Some(def_of("Floragato").species_id)
    );
    let mut board = empty_board();
    board[0] = pmon("DLR 14", &["Grass Energy", "Grass Energy"]).under(&["Sprigatito"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP
    board[OPP_BENCH] = pmon("DLR 11", &[]).under(&["Wimpod"]); // undamaged
    board[OPP_BENCH + 1] = pmon("DLR 11", &[]).under(&["Wimpod"]).dmg(10); // damaged
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH + 1]);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.damage(OPP_BENCH), 0);
    assert_eq!(g.damage(OPP_BENCH + 1), 130);
}

#[test]
fn dlr_17_arboliva_evolves_from_dolliv_ability_and_mega_drain() {
    assert_eq!(
        def_of("Arboliva").evolves_from_species,
        Some(def_of("Dolliv").species_id)
    );
    let mut board = empty_board();
    board[0] = pmon("DLR 17", &["Grass Energy", "Psychic Energy"]).under(&["Smoliv"]).dmg(50);
    board[OPP] = pmon("DLR 9", &[]);
    board[OPP_BENCH] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP
    let mut g = Position::on(board).game();

    g.act(ability(0));
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "11")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("DLR", "9")));
    assert!(!g.legal(ability(0)));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn dlr_18_growlithe_roar_opponent_chooses_switch() {
    let mut board = empty_board();
    board[0] = pmon("DLR 18", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    board[OPP_BENCH] = pmon("DLR 15", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "15")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("DLR", "9")));
}

#[test]
fn dlr_19_arcanine_fervent_fang_and_heat_tackle() {
    let mut board = empty_board();
    board[0] = pmon(
        "DLR 19",
        &["Fire Energy", "Fire Energy", "Psychic Energy", "Psychic Energy"],
    )
    .under(&["Growlithe"]);
    board[OPP] = pmon("DLR 84", &[]); // Mega Rayquaza ex (280 HP, neutral to Fire)
    let mut pos = Position::on(board);
    pos.prizes[1] = vec![card("Psychic Energy"); 4];
    let mut g = pos.game();

    let mut fang = g.fork();
    fang.act(ATTACK_0);
    assert_eq!(fang.damage(OPP), 180);

    let mut high_prizes = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DLR 19", &["Fire Energy", "Psychic Energy", "Psychic Energy"]).under(&["Growlithe"]);
        b[OPP] = pmon("DLR 84", &[]);
        b
    });
    high_prizes.prizes[1] = vec![card("Psychic Energy"); 5];
    let mut hg = high_prizes.game();
    hg.act(ATTACK_0);
    assert_eq!(hg.damage(OPP), 90);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 200);
    assert_eq!(g.damage(0), 50);
}

#[test]
fn dlr_22_torkoal_searing_flame_burns_and_combustion_blast_locks_self() {
    let mut board = empty_board();
    board[0] = pmon("DLR 22", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 84", &[]); // 280 HP, neutral to Fire
    let mut g = Position::on(board).game();

    let mut burn = g.fork();
    burn.act(ATTACK_0);
    burn.flip(false);
    assert_eq!(burn.damage(OPP), 50);
    assert_ne!(burn.conditions(OPP) & COND_BURNED, 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(Action::EndTurn);
    assert_eq!(g.state.chooser(), Seat::P0);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn dlr_23_heat_rotom_ex_rewarm_and_strong_flare() {
    let mut board = empty_board();
    board[0] = pmon("DLR 23", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 84", &[]); // 280 HP, neutral to Fire
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Fire Energy", "Fire Energy", "Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    let mut rewarm = g.fork();
    rewarm.act(ATTACK_0);
    for _ in 0..3 {
        rewarm.act(choose("Fire Energy"));
    }
    rewarm.settle();
    assert_eq!(rewarm.damage(OPP), 90);
    assert_eq!(
        rewarm
            .discard()
            .iter()
            .filter(|&&d| d == id("Fire Energy"))
            .count(),
        0
    );

    g.act(ATTACK_1);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 170);
    assert_eq!(g.energy(0).len(), 1);
}

#[test]
fn dlr_24_heatmor_destructive_flame_discards_only_opp_active_energy() {
    let mut board = empty_board();
    board[0] = pmon("DLR 24", &["Fire Energy"]);
    board[OPP] = pmon("DLR 84", &["Psychic Energy"]); // 280 HP, neutral to Fire
    board[OPP_BENCH] = pmon("DLR 9", &["Water Energy"]);
    let mut heads = Position::on(board).game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);
    assert!(heads.energy(OPP).is_empty());
    assert_eq!(heads.energy(OPP_BENCH).len(), 1);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 30);
    assert_eq!(tails.energy(OPP).len(), 1);
}

#[test]
fn dlr_25_mantine_make_waves_and_bubble_drain() {
    let mut board = empty_board();
    board[0] = pmon("DLR 25", &["Water Energy", "Psychic Energy"]).dmg(50);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Fire Energy"]);
    pos.hand[1] = cards(&["Water Energy"]);
    let mut g = pos.game();

    let mut waves = g.fork();
    waves.act(ATTACK_0);
    waves.settle();
    assert_eq!(waves.hand().len(), 4);
    assert_eq!(waves.opp_view().own_hand.len(), 5);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn dlr_26_kyogre_brutal_whirlpool_requires_legendary_stadium() {
    let mut board = empty_board();
    board[0] = pmon("DLR 26", &["Water Energy", "Water Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    board[OPP_BENCH + 1] = pmon("DLR 15", &[]);

    let mut no_stad = Position::on(board).game();
    no_stad.act(ATTACK_1);
    assert_eq!(no_stad.damage(OPP), 100);
    assert_eq!(no_stad.damage(OPP_BENCH), 0);
    assert_eq!(no_stad.damage(OPP_BENCH + 1), 0);

    let mut with_stad = Position::on(board);
    with_stad.hand[0] = vec![printed("DLR 94"), printed("DLR 95")];
    let mut sg = with_stad.game();
    sg.act(Action::PlayTrainer {
        def_id: pid("DLR", "94"),
    });
    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 100);
    assert_eq!(sg.damage(OPP_BENCH), 50);
    assert_eq!(sg.damage(OPP_BENCH + 1), 50);
}

// --- DLR_02_27_50 ---

// Focused tests for slice DLR_02_27_50 (use inside sets/tests/* with `use crate::test_harness::*;`).

#[test]
fn dlr_27_frillish_hook_deals_10_and_is_distinct_from_wht_44() {
    let mut g = Position::vs(pmon("DLR 27", &["Water Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(pid("DLR", "27"), pid("WHT", "44"));
    assert_eq!(
        g.spec.def(pid("DLR", "27")).element,
        Element::Water
    );
}

#[test]
fn dlr_29_wishiwashi_ex_oceanic_gain_heals_only_active_damaged_and_hydro_splash() {
    let mut pos = Position::vs(
        pmon("DLR 29", &["Water Energy"; 4]).dmg(70),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 29", &[]).dmg(50);
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    assert!(!g.legal(ability(OWN_BENCH)));
    g.act(ability(0));
    assert_eq!(g.damage(0), 20);
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 220);
    assert_eq!(g.spec.def(pid("DLR", "29")).prize_value, 2);
    assert_eq!(pid("DLR", "29"), pid("DLR", "120"));

    let clean = Position::vs(pmon("DLR 29", &[]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    assert!(!clean.legal(ability(0)));
}

#[test]
fn dlr_32_jolteon_tackle_and_thunderbolt_discards_all_energy() {
    let mut g = Position::vs(
        pmon("DLR 32", &["Lightning Energy"; 3]).under(&["Eevee"]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    let mut g2 = Position::vs(
        pmon("DLR 32", &["Lightning Energy", "Lightning Energy", "Lightning Energy", "Psychic Energy"]).under(&["Eevee"]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 220);
    assert!(g2.energy(0).is_empty());
    assert_eq!(g2.discard().len(), 4);
}

#[test]
fn dlr_33_raikou_ex_thunder_clad_turn_one_first_and_power_rush_tails_lock() {
    let mut pos = Position::vs(pmon("DLR 33", &["Lightning Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"]));
    pos.turn = 1;
    pos.first_seat = Seat::P0;
    pos.deck[0] = cards(&["Lightning Energy", "Psychic Energy"]);
    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g.act(choose("Psychic Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(0), ids(&["Lightning Energy", "Psychic Energy"]));
    assert_eq!(pid("DLR", "33"), pid("DLR", "121"));
    assert_eq!(pid("DLR", "33"), pid("DLR", "136"));

    // Empty deck: attack resolves without shuffle.
    let mut empty = Position::vs(pmon("DLR 33", &["Lightning Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"]));
    empty.turn = 1;
    empty.first_seat = Seat::P0;
    empty.pad = Pad::Discard;
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
    assert_eq!(eg.energy(0), ids(&["Lightning Energy"]));

    // Power Rush tails locks attacks on next own turn.
    let mut rush = Position::vs(
        pmon("DLR 33", &["Lightning Energy"; 3]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    rush.act(ATTACK_1);
    rush.flip(false);
    assert_eq!(rush.damage(OPP), 200);
    rush.act_p1(Action::EndTurn);
    assert!(!rush.legal(ATTACK_0));
    assert!(!rush.legal(ATTACK_1));
    assert!(
        rush.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
}

#[test]
fn dlr_34_rotom_thunder_shock_paralyzes_on_heads_only() {
    let base = Position::vs(
        pmon("DLR 34", &["Lightning Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 50);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 50);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn dlr_36_pincurchin_energy_crush_scales_across_all_opp_pokemon() {
    let mut pos = Position::vs(
        pmon("DLR 36", &["Psychic Energy"; 2]),
        mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Dreepy"]),
    );
    pos.board[OPP_BENCH] = pmon("DLR 43", &["Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(pid("DLR", "36"), pid("DLR", "109"));
}

#[test]
fn dlr_37_pawmi_quick_attack_coin_flip_and_dlr_38_pawmo_electro_ball() {
    let base = Position::vs(pmon("DLR 37", &["Lightning Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);

    let mut pawmo = Position::vs(pmon("DLR 38", &["Lightning Energy"]).under(&["Pawmi"]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    pawmo.act(ATTACK_0);
    assert_eq!(pawmo.damage(OPP), 40);
    assert_eq!(
        pawmo.spec.def(pid("DLR", "38")).evolves_from_species,
        Some(pawmo.spec.def(pid("DLR", "37")).species_id)
    );
}

#[test]
fn dlr_39_pawmot_evolves_from_pawmo_and_attaches_discarded_basic_lightning() {
    let mut pos = Position::vs(
        pmon("DLR 39", &["Lightning Energy", "Psychic Energy"]).under(&["Pawmi"]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 37", &[]);
    pos.discard[0] = cards(&["Lightning Energy", "Psychic Energy"]);
    let mut g = pos.game();
    assert_eq!(
        g.spec.def(pid("DLR", "39")).evolves_from_species,
        Some(g.spec.def(pid("DLR", "38")).species_id)
    );
    g.act(ability(0));
    assert_eq!(g.choices(), vec![id("Lightning Energy")]);
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Lightning Energy"]));
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn dlr_40_wattrel_agility_shields_damage_and_effects_on_heads() {
    let mut g = Position::vs(
        pmon("DLR 40", &["Lightning Energy"]),
        mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn dlr_42_miraidon_flashing_bolt_locks_only_slot_1() {
    let mut g = Position::vs(
        pmon("DLR 42", &["Lightning Energy"; 3]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantUseAttackSlot)
    );
}

#[test]
fn dlr_43_drowzee_pound_and_dlr_44_hypno_mind_ruler_and_hypnoblast() {
    let mut d = Position::vs(pmon("DLR 43", &["Psychic Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    d.act(ATTACK_0);
    assert_eq!(d.damage(OPP), 20);

    let mut pos = Position::vs(
        pmon("DLR 44", &["Psychic Energy"; 2]).under(&["Drowzee"]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    );
    pos.hand[1] = cards(&["Psychic Energy"; 4]);
    let mut g = pos.game();
    let mut sleep = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);

    sleep.act(ATTACK_1);
    assert_eq!(sleep.damage(OPP), 50);
    assert_ne!(sleep.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn dlr_46_golett_light_punch() {
    let mut g = Position::vs(pmon("DLR 46", &["Psychic Energy"; 2]), mon("Dragapult ex", &[]).under(&["Dreepy"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn dlr_49_sandshrew_ascension_evolves_from_deck_and_shuffles() {
    let mut pos = Position::vs(pmon("DLR 49", &["Fighting Energy"]), mon("Dragapult ex", &[]).under(&["Dreepy"]));
    pos.turn = 2;
    pos.first_seat = Seat::P1;
    pos.deck[0] = vec![printed("DLR 50"), card("Psychic Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![pid("DLR", "50")]);
    g.act(choose_def(pid("DLR", "50")));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.slot_def(0), Some(pid("DLR", "50")));
}

#[test]
fn dlr_50_sandslash_counterattack_quills_even_on_ko_and_digging_claw_mills() {
    // Non-KO hit from Dragapult ex ATTACK_0 (70 dmg) -> 3 counters (30) on attacker.
    let mut pos = Position::vs(
        pmon("DLR 50", &["Fighting Energy"]).under(&["Sandshrew"]),
        mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Dreepy"]),
    );
    pos.board[OWN_BENCH] = pmon("DLR 49", &[]);
    pos.deck[1] = cards(&["Fire Energy", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.view().opp_discard, vec![id("Fire Energy")]);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 70);
    assert_eq!(g.damage(OPP), 90);

    // KO hit from Dragapult ex ATTACK_0 (70 dmg onto 50-damaged 110 HP Sandslash) -> still places 3 counters (30).
    let mut ko_pos = Position::vs(
        pmon("DLR 50", &["Fighting Energy"]).under(&["Sandshrew"]).dmg(50),
        mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Dreepy"]),
    );
    ko_pos.board[OWN_BENCH] = pmon("DLR 49", &[]);
    let mut ko_g = ko_pos.game();
    ko_g.act(Action::EndTurn);
    ko_g.act_p1(ATTACK_0);
    assert_eq!(ko_g.damage(OPP), 30);
}

// --- DLR_03_51_73 ---

// Focused behavior tests for slice DLR_03_51_73 (uses `crate::test_harness::*`).

#[test]
fn dlr_51_onix_guard_press_reduces_opp_attack_after_wr() {
    let mut g = Position::vs(
        pmon("DLR 51", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("DLR 63", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    g.act_p1(ATTACK_1); // Darkrai Dark Cutter 110
    assert_eq!(g.damage(0), 80); // 110 - 30 from Guard Press
}

#[test]
fn dlr_52_steelix_high_density_armor_and_tough_swing() {
    // Steelix hits Mega Rayquaza ex (DLR 84, Fighting resistance) for full 150 (ignores Resistance).
    let mut g = Position::vs(
        pmon(
            "DLR 52",
            &[
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
            ],
        )
        .under(&["Onix"]),
        pmon("DLR 84", &["Fire Energy", "Lightning Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);

    // At full HP, High Density Armor reduces 100 incoming (2 units * 50) to 40.
    // Wait: Mega Rayquaza ex's attack costs [R][L][C], so attach 1 Fighting Energy as [C]
    // (not counted by OwnBoardEnergyOfTwoElements(Fire, Lightning)) to keep base hit at 100.
    let mut g2 = Position::vs(
        pmon("DLR 52", &[]).under(&["Onix"]),
        pmon("DLR 84", &["Fire Energy", "Lightning Energy", "Fighting Energy"]),
    )
    .game();
    g2.act(Action::EndTurn);
    g2.act_p1(ATTACK_0);
    assert_eq!(g2.damage(0), 40); // 100 - 60 while undamaged

    // Once damaged (40 > 0), High Density Armor is off and the next hit takes full 100.
    g2.act(Action::EndTurn);
    g2.act_p1(ATTACK_0);
    assert_eq!(g2.damage(0), 140);
}

#[test]
fn dlr_55_nidoran_f_find_a_friend_and_empty_deck() {
    let mut p = Position::vs(
        pmon("DLR 55", &["Darkness Energy"]),
        pmon("DLR 66", &[]),
    );
    p.deck[0] = vec![printed("DLR 56")];
    let mut g = p.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![pid("DLR", "56")]);
    g.act(choose_def(pid("DLR", "56")));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.hand(), vec![pid("DLR", "56")]);
    assert_eq!(g.revealed(), vec![pid("DLR", "56")]);

    let mut empty = Position::vs(
        pmon("DLR 55", &["Darkness Energy"]),
        pmon("DLR 66", &[]),
    );
    empty.pad = Pad::Discard;
    empty.deck[0].clear();
    let mut g_empty = empty.game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.settle(), 0);
    assert!(g_empty.hand().is_empty());
}

#[test]
fn dlr_57_nidoqueen_maternal_call_and_giga_impact_lock() {
    let mut board = empty_board();
    board[0] = pmon("DLR 57", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]).under(&["Nidoran♀"]);
    board[OPP] = pmon("DLR 63", &[]);
    board[OPP_BENCH] = pmon("DLR 84", &[]);
    let mut g = Position::on(board).game();

    // Heads on Maternal Call switches opponent's benched Mega Rayquaza ex into Active.
    g.act(ability(0));
    g.flip(true);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "84")));

    // Giga Impact hits Active for 150 (survives on 280 HP) and locks attacks next turn.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn dlr_57_nidoqueen_maternal_call_requires_opp_bench() {
    let g = Position::vs(
        pmon("DLR 57", &[]).under(&["Nidoran♀"]),
        pmon("DLR 66", &[]),
    )
    .game();
    assert!(!g.legal(ability(0)));
}

#[test]
fn dlr_60_sableye_lure_out_and_ominous_eyes() {
    let mut p = Position::vs(
        pmon("DLR 60", &["Darkness Energy"]),
        pmon("DLR 66", &[]),
    );
    p.deck[1] = vec![printed("DLR 64"), printed("DLR 65"), printed("DLR 68")];
    let mut g = p.game();
    g.act(ATTACK_0);
    // Only Basic Pokemon (Purrloin, Inkay) are offered; Liepard (Stage 1) is excluded.
    assert_eq!(g.choices(), sorted(vec![pid("DLR", "64"), pid("DLR", "68")]));
    g.act(choose_def(pid("DLR", "64")));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("DLR", "64")));

    // Ominous Eyes places 5 damage counters (50 damage) on chosen opposing creature.
    let mut board = empty_board();
    board[0] = pmon("DLR 60", &["Darkness Energy", "Darkness Energy"]);
    board[OPP] = pmon("DLR 63", &[]);
    board[OPP_BENCH] = pmon("DLR 66", &[]);
    let mut g2 = Position::on(board).game();
    g2.act(ATTACK_1);
    g2.act(target(OPP_BENCH));
    assert_eq!(g2.damage(OPP_BENCH), 50);
}

#[test]
fn dlr_61_carvanha_ambush_coin_flip() {
    let base = Position::vs(
        pmon("DLR 61", &["Darkness Energy", "Darkness Energy"]),
        pmon("DLR 63", &[]),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    let mut tails = base;
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
}

#[test]
fn dlr_62_sharpedo_crunch_discards_only_opp_active_energy() {
    let mut board = empty_board();
    board[0] = pmon("DLR 62", &["Darkness Energy", "Darkness Energy"]).under(&["Carvanha"]);
    board[OPP] = pmon("DLR 63", &["Darkness Energy"]);
    board[OPP_BENCH] = pmon("DLR 66", &["Water Energy"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 60);
    assert!(g.energy(OPP).is_empty());
    assert_eq!(g.energy(OPP_BENCH), vec![id("Water Energy")]);
}

#[test]
fn dlr_63_darkrai_shadow_clad_attaches_up_to_two_darkness() {
    let mut p = Position::vs(
        pmon("DLR 63", &["Darkness Energy"]),
        pmon("DLR 66", &[]),
    );
    p.deck[0] = vec![card("Darkness Energy"), card("Darkness Energy"), card("Fire Energy")];
    let mut g = p.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Darkness Energy")]);
    g.act(choose("Darkness Energy"));
    g.act(choose("Darkness Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(0).len(), 3);
}

#[test]
fn dlr_65_liepard_follow_up_claw_scales_with_opp_counters() {
    let mut g = Position::vs(
        pmon("DLR 65", &["Darkness Energy"]).under(&["Purrloin"]),
        pmon("DLR 84", &[]).dmg(40),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120); // 40 existing + 4 * 20
}

#[test]
fn dlr_67_zoroark_ex_riotous_beating_and_slashing_strike_lock() {
    let mut board = empty_board();
    board[0] = pmon("DLR 67", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]);
    board[OWN_BENCH] = pmon("DLR 66", &[]);
    board[OWN_BENCH + 1] = pmon("DLR 64", &[]);
    board[OPP] = pmon("DLR 84", &[]);
    let mut g = Position::on(board).game();

    let mut riot = g.fork();
    riot.act(ATTACK_0);
    assert_eq!(riot.damage(OPP), 60); // 3 friendly creatures * 20

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 210);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn dlr_68_inkay_knock_off_discards_random_opp_card() {
    let mut p = Position::vs(
        pmon("DLR 68", &["Darkness Energy"]),
        pmon("DLR 63", &[]),
    );
    p.hand[1] = vec![card("Fire Energy"), card("Water Energy")];
    let mut g = p.game();
    g.act(ATTACK_0);
    g.chance(0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.opp_view().own_hand.len(), 2);
}

#[test]
fn dlr_69_mega_malamar_ex_marionette_and_eerie_wave() {
    let mut board = empty_board();
    board[0] = pmon("DLR 69", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]).under(&["Inkay"]);
    board[OPP] = pmon("DLR 84", &[]);
    board[OPP_BENCH] = pmon("DLR 66", &[]);
    board[OPP_BENCH + 1] = pmon("DLR 64", &[]);
    let mut g = Position::on(board).game();

    let mut mar = g.fork();
    mar.act(ATTACK_0);
    assert_eq!(mar.damage(OPP), 140); // 2 opposing Benched * 70

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 200);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn dlr_70_morpeko_call_for_family() {
    let mut p = Position::vs(
        pmon("DLR 70", &["Darkness Energy"]),
        pmon("DLR 66", &[]),
    );
    p.deck[0] = vec![printed("DLR 64"), printed("DLR 68"), printed("DLR 65")];
    let mut g = p.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), sorted(vec![pid("DLR", "64"), pid("DLR", "68")]));
    g.act(choose_def(pid("DLR", "64")));
    g.act(choose_def(pid("DLR", "68")));
    assert_eq!(g.settle(), 1);
    assert!(g.slot_def(OWN_BENCH).is_some());
    assert!(g.slot_def(OWN_BENCH + 1).is_some());
}

#[test]
fn dlr_71_zarude_deadly_whip_requires_both_heads() {
    let base = Position::vs(
        pmon("DLR 71", &["Darkness Energy", "Darkness Energy"]),
        pmon("DLR 84", &[]),
    )
    .game();

    for (c1, c2, expected) in [
        (HEADS, HEADS, 200),
        (HEADS, TAILS, 50),
        (TAILS, HEADS, 50),
        (TAILS, TAILS, 50),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_1);
        assert_eq!(g.resolve(&[c1, c2]), 0);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn dlr_72_druddigon_drag_off_switches_and_damages_new_active() {
    let mut board = empty_board();
    board[0] = pmon("DLR 72", &["Fire Energy", "Water Energy"]);
    board[OPP] = pmon("DLR 63", &[]);
    board[OPP_BENCH] = pmon("DLR 66", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "66")));
    assert_eq!(g.damage(OPP), 40);

    // Without an opposing Bench, Drag Off does nothing (no damage to current Active).
    let mut empty = Position::vs(
        pmon("DLR 72", &["Fire Energy", "Water Energy"]),
        pmon("DLR 63", &[]),
    )
    .game();
    empty.act(ATTACK_0);
    assert_eq!(empty.damage(OPP), 0);
}

#[test]
fn dlr_73_jangmo_o_hard_head_reduces_damage_next_turn() {
    let mut g = Position::vs(
        pmon("DLR 73", &["Lightning Energy", "Fighting Energy"]),
        pmon("DLR 65", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]).under(&["Purrloin"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    g.act_p1(ATTACK_1); // Liepard Slash 90
    assert_eq!(g.damage(0), 60); // 90 - 30 from Hard Head
}

// --- DLR_04_74_134 ---

// Tests for slice DLR_04_74_134 (use inside a module with `use crate::test_harness::*;`).

#[test]
fn dlr_74_double_smash_flips_two_coins() {
    let mut board = empty_board();
    board[0] = pmon("DLR 74", &["Lightning Energy", "Fighting Energy"]).under(&["Jangmo-o"]);
    board[OPP] = pmon("DLR 84", &[]);

    let mut both_heads = Position::on(board).game();
    both_heads.act(ATTACK_0);
    both_heads.flip(true);
    both_heads.flip(true);
    assert_eq!(both_heads.damage(OPP), 140);

    let mut one_head = Position::on(board).game();
    one_head.act(ATTACK_0);
    one_head.flip(true);
    one_head.flip(false);
    assert_eq!(one_head.damage(OPP), 70);

    let mut both_tails = Position::on(board).game();
    both_tails.act(ATTACK_0);
    both_tails.flip(false);
    both_tails.flip(false);
    assert_eq!(both_tails.damage(OPP), 0);
}

#[test]
fn dlr_76_break_through_hits_active_and_bench_without_wr() {
    let mut board = empty_board();
    board[0] = pmon("DLR 76", &["Grass Energy", "Darkness Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 84", &[]);
    // Tauros is weak to Fighting and neutral to Dragon, and bench hits ignore W/R anyway.
    board[OPP_BENCH] = pmon("DLR 77", &[]);

    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 110);
    assert_eq!(g.damage(OPP_BENCH), 30);

    // No opponent bench: still hits Active cleanly with no bench prompt.
    let mut no_bench = empty_board();
    no_bench[0] = pmon("DLR 76", &["Grass Energy", "Darkness Energy", "Psychic Energy"]);
    no_bench[OPP] = pmon("DLR 77", &[]);
    let mut g2 = Position::on(no_bench).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 110);
}

#[test]
fn dlr_77_raging_horns_scales_with_self_damage() {
    let mut clean_board = empty_board();
    clean_board[0] = pmon("DLR 77", &["Psychic Energy", "Psychic Energy"]);
    clean_board[OPP] = pmon("DLR 76", &[]);
    let mut g0 = Position::on(clean_board).game();
    g0.act(ATTACK_0);
    assert_eq!(g0.damage(OPP), 50);

    let mut dmg_board = empty_board();
    dmg_board[0] = pmon("DLR 77", &["Psychic Energy", "Psychic Energy"]).dmg(40);
    dmg_board[OPP] = pmon("DLR 76", &[]);
    let mut g1 = Position::on(dmg_board).game();
    g1.act(ATTACK_0);
    assert_eq!(g1.damage(OPP), 90);
}

#[test]
fn dlr_78_eevee_nap_heals_and_reprint_alias() {
    assert_eq!(
        resolve_printing(&PrintingId::new("DLR", "114")),
        resolve_printing(&PrintingId::new("DLR", "78"))
    );
    let mut board = empty_board();
    board[0] = pmon("DLR 78", &["Psychic Energy"]).dmg(50);
    board[OPP] = pmon("DLR 84", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 30);

    let mut g2 = Position::on(board).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 10);
}

#[test]
fn dlr_79_delibird_energizing_present_active_only_and_shuffle_bottom() {
    // Unusable from Bench.
    let mut bench_board = empty_board();
    bench_board[0] = pmon("DLR 77", &[]);
    bench_board[OWN_BENCH] = pmon("DLR 79", &[]);
    bench_board[OPP] = pmon("DLR 77", &[]);
    assert!(!Position::on(bench_board).game().legal(ability(OWN_BENCH)));

    // Usable from Active: looks at top 6, reveals Energy to hand, shuffles rest to bottom.
    let mut active_board = empty_board();
    active_board[0] = pmon("DLR 79", &[]);
    active_board[OPP] = pmon("DLR 77", &[]);
    let mut pos = Position::on(active_board);
    pos.deck[0] = vec![
        card("Psychic Energy"),
        card("Psychic Energy"),
        card("Fire Energy"),
        printed("DLR 77"),
        printed("DLR 77"),
        printed("DLR 77"),
        printed("DLR 76"),
    ];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert!(g.choices().contains(&id("Fire Energy")));
    assert!(g.legal(Action::Done));
    g.act(choose("Fire Energy"));
    assert_eq!(g.settle(), 1); // ShuffleHandToBottom chance node
    assert!(g.hand().contains(&id("Fire Energy")));
    assert!(g.revealed().contains(&id("Fire Energy")));
    assert_eq!(g.deck_len(), deck_before - 1);

    // Unusable with empty deck.
    let mut empty_deck = Position::on(active_board);
    empty_deck.pad = Pad::Discard;
    empty_deck.deck[0] = vec![];
    assert!(!empty_deck.game().legal(ability(0)));
}

#[test]
fn dlr_81_swablu_run_around_switches_self() {
    let mut board = empty_board();
    board[0] = pmon("DLR 81", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("DLR 77", &[]);
    board[OPP] = pmon("DLR 84", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("DLR", "77")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("DLR", "81")));

    // Empty bench: Run Around is a no-op.
    let mut solo = empty_board();
    solo[0] = pmon("DLR 81", &["Psychic Energy"]);
    solo[OPP] = pmon("DLR 77", &[]);
    let mut g2 = Position::on(solo).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.slot_def(0), Some(pid("DLR", "81")));
}

#[test]
fn dlr_82_altaria_cottony_carrier_zero_retreat_basics_only() {
    assert_eq!(
        resolve_printing(&PrintingId::new("DLR", "116")),
        resolve_printing(&PrintingId::new("DLR", "82"))
    );
    // Own Basic (Tauros, printed retreat 2) retreats for 0 Energy with Altaria on Bench.
    let mut basic_board = empty_board();
    basic_board[0] = pmon("DLR 77", &[]);
    basic_board[OWN_BENCH] = pmon("DLR 82", &[]).under_card(printed("DLR 81"));
    basic_board[OPP] = pmon("DLR 77", &[]);
    assert!(Position::on(basic_board).game().legal(retreat(OWN_BENCH)));

    // Own Stage 1 (Altaria, printed retreat 1) still needs Energy to retreat.
    let mut evo_board = empty_board();
    evo_board[0] = pmon("DLR 82", &[]).under_card(printed("DLR 81"));
    evo_board[OWN_BENCH] = pmon("DLR 82", &[]).under_card(printed("DLR 81"));
    evo_board[OPP] = pmon("DLR 77", &[]);
    assert!(!Position::on(evo_board).game().legal(retreat(OWN_BENCH)));
}

#[test]
fn dlr_83_kecleon_colorful_whip_distinct_types_only() {
    assert_eq!(
        resolve_printing(&PrintingId::new("DLR", "117")),
        resolve_printing(&PrintingId::new("DLR", "83"))
    );
    let mut board = empty_board();
    board[0] = pmon("DLR 83", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 84", &[]);
    let mut pos = Position::on(board);
    // Three Colorless creatures (Tauros, Eevee, Fletchling) and one Dragon (Cyclizar) -> 2 distinct types.
    pos.hand[0] = vec![
        printed("DLR 77"),
        printed("DLR 78"),
        printed("DLR 86"),
        printed("DLR 76"),
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_card(printed("DLR 77")));
    // Duplicate Colorless cards must no longer be selectable.
    assert_eq!(g.choices(), vec![pid("DLR", "76")]);
    g.act(choose_card(printed("DLR 76")));
    assert!(g.choices().is_empty());
    g.act(Action::Done);
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 60);

    // Declining to reveal any deals 0 damage.
    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    for _ in 0..4 {
        g2.act(Action::Done);
    }
    assert_eq!(g2.damage(OPP), 0);
}

#[test]
fn dlr_86_fletchling_surprise_attack_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("DLR 86", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 84", &[]);

    let mut heads = Position::on(board).game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    let mut tails = Position::on(board).game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 0);
}

#[test]
fn dlr_87_fletchinder_clutch_locks_defender_retreat() {
    let mut board = empty_board();
    board[0] = pmon("DLR 87", &["Psychic Energy", "Psychic Energy"])
        .under_card(printed("DLR 86"));
    board[OPP] = pmon("DLR 81", &["Psychic Energy"]);
    board[OPP_BENCH] = pmon("DLR 77", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    // Opponent's turn: Defending Swablu cannot retreat even with Energy attached.
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn dlr_92_emcees_hype_draws_two_or_four() {
    assert_eq!(
        resolve_printing(&PrintingId::new("DLR", "128")),
        resolve_printing(&PrintingId::new("DLR", "92"))
    );
    let mut board = empty_board();
    board[0] = pmon("DLR 77", &[]);
    board[OPP] = pmon("DLR 84", &[]);

    // Opponent has 6 Prizes -> draw 2.
    let mut pos6 = Position::on(board);
    pos6.hand[0] = vec![printed("DLR 92")];
    let mut g6 = pos6.game();
    let deck6 = g6.deck_len();
    g6.act(play_card(printed("DLR 92")));
    assert_eq!(g6.hand().len(), 2);
    assert_eq!(g6.deck_len(), deck6 - 2);

    // Opponent has 3 Prizes -> draw 4.
    let mut pos3 = Position::on(board);
    pos3.hand[0] = vec![printed("DLR 92")];
    pos3.prizes[1] = vec![card("Psychic Energy"); 3];
    let mut g3 = pos3.game();
    let deck3 = g3.deck_len();
    g3.act(play_card(printed("DLR 92")));
    assert_eq!(g3.hand().len(), 4);
    assert_eq!(g3.deck_len(), deck3 - 4);

    // Empty deck -> illegal.
    let mut empty = Position::on(board);
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    empty.hand[0] = vec![printed("DLR 92")];
    assert!(!empty.game().legal(play_card(printed("DLR 92"))));
}

#[test]
fn dlr_93_grisham_heals_both_boards() {
    let mut clean = empty_board();
    clean[0] = pmon("DLR 77", &[]);
    clean[OPP] = pmon("DLR 77", &[]);
    let mut pos_clean = Position::on(clean);
    pos_clean.hand[0] = vec![printed("DLR 93")];
    assert!(!pos_clean.game().legal(play_card(printed("DLR 93"))));

    // Heals 50 across every creature on both boards.
    let mut board = empty_board();
    board[0] = pmon("DLR 77", &[]).dmg(70);
    board[OWN_BENCH] = pmon("DLR 76", &[]).dmg(30);
    board[OPP] = pmon("DLR 77", &[]).dmg(80);
    board[OPP_BENCH] = pmon("DLR 76", &[]).dmg(50);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("DLR 93")];
    let mut g = pos.game();
    g.act(play_card(printed("DLR 93")));
    assert_eq!(g.damage(0), 20);
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // Legal when only an opposing creature is damaged.
    let mut opp_only = empty_board();
    opp_only[0] = pmon("DLR 77", &[]);
    opp_only[OPP] = pmon("DLR 77", &[]).dmg(40);
    let mut pos_opp = Position::on(opp_only);
    pos_opp.hand[0] = vec![printed("DLR 93")];
    let mut g_opp = pos_opp.game();
    g_opp.act(play_card(printed("DLR 93")));
    assert_eq!(g_opp.damage(OPP), 0);
}
