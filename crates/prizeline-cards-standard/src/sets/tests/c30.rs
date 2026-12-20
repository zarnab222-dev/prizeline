//! `30C` card behavior tests.
use crate::test_harness::*;

#[test]
fn c30_1_exeggcute_hypnosis_puts_opp_active_asleep() {
    let mut g = Position::vs(pmon("30C 1", &["Grass Energy"]), mon("Mew ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_ASLEEP);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn c30_2_alolan_exeggutor_scale_up_and_mega_drain() {
    let five_grass = ["Grass Energy"; 5];
    let g5 = Position::vs(
        pmon("30C 2", &five_grass).under_card(printed("30C 1")),
        mon("Mew ex", &[]),
    )
    .game();
    assert_eq!(g5.state.effective_hp(&g5.spec, 0), 150);

    let six_grass = ["Grass Energy"; 6];
    let mut g6 = Position::vs(
        pmon("30C 2", &six_grass)
            .under_card(printed("30C 1"))
            .dmg(80),
        mon("Mew ex", &[]),
    )
    .game();
    assert_eq!(g6.state.effective_hp(&g6.spec, 0), 400);
    g6.act(ATTACK_0);
    assert_eq!(g6.damage(OPP), 150);
    assert_eq!(g6.damage(0), 30);
    assert_eq!(pid("30C", "129"), pid("30C", "2"));
}

#[test]
fn c30_3_volbeat_luring_glow_and_bug_buzz() {
    let mut pos = Position::vs(pmon("30C 3", &["Grass Energy"; 3]), mon("Mew ex", &[]));
    pos.board[OPP_BENCH] = pmon("30C 1", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("30C", "1")));

    let mut g2 = Position::vs(pmon("30C 3", &["Grass Energy"; 3]), mon("Mew ex", &[])).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 90);
}

#[test]
fn c30_5_tropius_rally_back_checks_opp_attack_ko_last_turn() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let none = SettledMainHistory::default();
    let by_attack = SettledMainHistory {
        ko_by_attack: [true, false],
        ..none
    };
    for (flags, history, expected) in [
        ([0, 0], none, 30),
        ([KO, 0], none, 30),
        ([KO, 0], by_attack, 120),
    ] {
        let mut pos = Position::vs(
            pmon("30C 5", &["Grass Energy", "Grass Energy"]),
            mon("Mew ex", &[]),
        );
        pos.flags = flags;
        pos.history = history;
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn c30_6_cherubi_hide_flips_for_shield() {
    let mut g_heads = Position::vs(pmon("30C 6", &["Grass Energy"]), mon("Mew ex", &[])).game();
    g_heads.act(ATTACK_0);
    g_heads.flip(true);
    let effects = g_heads.state.active_effects_view();
    assert!(
        effects
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0))
    );

    let mut g_tails = Position::vs(pmon("30C 6", &["Grass Energy"]), mon("Mew ex", &[])).game();
    g_tails.act(ATTACK_0);
    g_tails.flip(false);
    let effects_t = g_tails.state.active_effects_view();
    assert!(
        !effects_t
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0))
    );
}

#[test]
fn c30_7_cherrim_energy_gift_attaches_and_shuffles() {
    let mut pos = Position::vs(
        pmon("30C 7", &["Grass Energy"]).under_card(printed("30C 6")),
        mon("Mew ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("30C 1", &[]);
    pos.deck[0] = cards(&["Grass Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Grass Energy"));
    g.act(target(0));
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    g.shuffle();
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Grass Energy"]));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy"]));
}

#[test]
fn c30_8_vivillon_guiding_dance_and_poison_powder() {
    let mut pos = Position::vs(
        pmon("30C 8", &["Grass Energy", "Grass Energy"]).under(&["Spewpa"]),
        mon("Mew ex", &[]),
    );
    pos.deck[0] = vec![printed("30C 1")];
    let mut g = pos.game();
    g.act(ability(0));
    g.flip(true);
    g.act(choose_card(printed("30C 1")));
    g.shuffle();
    assert!(g.hand().contains(&pid("30C", "1")));
    assert!(g.revealed().contains(&pid("30C", "1")));

    g.act(ATTACK_0);
    // 60 attack damage + 10 Poison checkup damage.
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.conditions(OPP), COND_POISONED);
}

#[test]
fn c30_9_vulpix_wild_kick_coin_flip() {
    let mut g_heads = Position::vs(pmon("30C 9", &["Fire Energy"]), mon("Mew ex", &[])).game();
    g_heads.act(ATTACK_0);
    g_heads.flip(true);
    assert_eq!(g_heads.damage(OPP), 30);

    let mut g_tails = Position::vs(pmon("30C 9", &["Fire Energy"]), mon("Mew ex", &[])).game();
    g_tails.act(ATTACK_0);
    g_tails.flip(false);
    assert_eq!(g_tails.damage(OPP), 0);
}

#[test]
fn c30_10_ninetales_flame_tail_deals_60() {
    let mut g = Position::vs(
        pmon("30C 10", &["Fire Energy"]).under_card(printed("30C 9")),
        mon("Mew ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn c30_11_moltres_fiery_flapping_and_fire_spin() {
    let mut pos = Position::vs(
        pmon("30C 11", &["Fire Energy", "Fire Energy"]),
        mon("Mew ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("30C 18", &[]);
    pos.hand[0] = cards(&["Fire Energy"]);
    let g_missing_zapdos = pos.game();
    assert!(!g_missing_zapdos.legal(ability(0)));

    let mut pos2 = Position::vs(
        pmon("30C 11", &["Fire Energy", "Fire Energy"]),
        mon("Mew ex", &[]),
    );
    pos2.board[OWN_BENCH] = pmon("30C 18", &[]);
    pos2.board[OWN_BENCH + 1] = mon("Zapdos", &[]);
    pos2.hand[0] = cards(&["Fire Energy"]);
    let mut g = pos2.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    assert_eq!(g.energy(0), ids(&["Fire Energy"; 3]));

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.energy(0), ids(&["Fire Energy"]));
    assert_eq!(pid("30C", "130"), pid("30C", "11"));
}

#[test]
fn c30_12_ho_oh_sacred_breath_discards_all_and_heals_bench() {
    let mut pos = Position::vs(
        pmon("30C 12", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        mon("Mew ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("30C 1", &[]).dmg(50);
    pos.board[OWN_BENCH + 1] = pmon("30C 3", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.damage(OWN_BENCH), 0);
}

#[test]
fn c30_13_victini_call_for_family_respects_bench_and_deck() {
    let mut pos = Position::vs(pmon("30C 13", &["Fire Energy"]), mon("Mew ex", &[]));
    pos.deck[0] = vec![printed("30C 1"), printed("30C 3")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_card(printed("30C 1")));
    g.act(choose_card(printed("30C 3")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("30C", "1")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("30C", "3")));
}

#[test]
fn c30_14_reshiram_laser_flame_bonus_with_lightning() {
    let mut g_base = Position::vs(
        pmon("30C 14", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        mon("Mew ex", &[]),
    )
    .game();
    g_base.act(ATTACK_1);
    assert_eq!(g_base.damage(OPP), 80);

    let mut g_boost = Position::vs(
        pmon(
            "30C 14",
            &["Fire Energy", "Fire Energy", "Lightning Energy"],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    g_boost.act(ATTACK_1);
    assert_eq!(g_boost.damage(OPP), 160);
}

#[test]
fn c30_16_slowpoke_well_hidden_flips_for_shield() {
    let mut g = Position::vs(pmon("30C 16", &["Water Energy"]), mon("Mew ex", &[])).game();
    g.act(ATTACK_0);
    g.flip(true);
    let effects = g.state.active_effects_view();
    assert!(
        effects
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0))
    );
}

#[test]
fn c30_17_lapras_ferry_across_and_ice_beam() {
    let mut pos = Position::vs(pmon("30C 17", &["Water Energy"]), mon("Mew ex", &[]));
    pos.deck[0] = cards(&["Boss's Orders"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Boss's Orders"));
    g.shuffle();
    assert!(g.hand().contains(&id("Boss's Orders")));
    assert!(g.revealed().contains(&id("Boss's Orders")));

    let mut g2 = Position::vs(pmon("30C 17", &["Water Energy"; 3]), mon("Mew ex", &[])).game();
    g2.act(ATTACK_1);
    g2.flip(true);
    assert_eq!(g2.damage(OPP), 80);
    assert_eq!(g2.conditions(OPP), COND_PARALYZED);
    assert_eq!(pid("30C", "131"), pid("30C", "17"));
}

#[test]
fn c30_18_articuno_frosty_flapping_and_hail() {
    let mut pos = Position::vs(
        pmon("30C 18", &["Water Energy", "Water Energy"]),
        pmon("30C 9", &[]),
    );
    pos.board[OPP_BENCH] = pmon("30C 9", &[]);
    pos.board[OWN_BENCH] = pmon("30C 11", &[]);
    pos.board[OWN_BENCH + 1] = mon("Zapdos", &[]);
    pos.hand[0] = cards(&["Water Energy"]);
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(0), ids(&["Water Energy"; 3]));

    g.act(ATTACK_0);
    // Active Vulpix is weak to Water (30 * 2 = 60); Benched Vulpix takes 30 with no W/R.
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(OPP_BENCH), 30);
    assert_eq!(pid("30C", "132"), pid("30C", "18"));
}

#[test]
fn c30_19_kyogre_hydro_pump_scales_with_water_energy() {
    let mut g = Position::vs(
        pmon(
            "30C 19",
            &[
                "Water Energy",
                "Water Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        ),
        mon("Mew ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn c30_20_palkia_wormhole_switches_self_then_opp_chooses() {
    let mut pos = Position::vs(pmon("30C 20", &["Water Energy"; 3]), mon("Mew ex", &[]));
    pos.board[OWN_BENCH] = pmon("30C 1", &[]);
    pos.board[OPP_BENCH] = pmon("30C 3", &[]);
    pos.board[OPP_BENCH + 1] = pmon("30C 5", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("30C", "1")));
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(pid("30C", "5")));
}

#[test]
fn c30_23_thunder_shock_paralyzes_only_on_heads() {
    let mut g = Position::vs(
        pmon("30C 23", &["Lightning Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    let mut tails = g.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.conditions(OPP) & COND_PARALYZED, COND_PARALYZED);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn c30_24_volt_tackle_deals_80_and_30_self_recoil() {
    let mut g = Position::vs(
        pmon(
            "30C 24",
            &["Lightning Energy", "Psychic Energy", "Psychic Energy"],
        ),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn c30_25_spark_hits_active_and_bench_without_bench_weakness() {
    let mut pos = Position::vs(
        pmon("30C 25", &["Lightning Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Froakie", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), [OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(OPP_BENCH), 20);

    // No opponent Bench: deals 20 to Active and ends turn without prompting.
    let mut solo = Position::vs(
        pmon("30C 25", &["Lightning Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 20);
    assert_eq!(solo.view().active_seat, Seat::P1);
}

#[test]
fn c30_27_nap_heals_30() {
    let mut g = Position::vs(
        pmon("30C 27", &["Psychic Energy"]).dmg(50),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn c30_29_find_a_friend_searches_reveals_and_shuffles() {
    let mut pos = Position::vs(
        pmon("30C 29", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.deck[0] = vec![card("Froakie"), card("Lightning Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&id("Froakie")));
    assert!(!g.choices().contains(&id("Lightning Energy")));
    g.act(choose("Froakie"));
    assert_eq!(g.settle(), 1);
    assert!(g.hand().contains(&id("Froakie")));
    assert!(g.revealed().contains(&id("Froakie")));

    // Empty deck: no search or shuffle occurs.
    let mut empty = Position::vs(
        pmon("30C 29", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    empty.pad = Pad::Discard;
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.view().active_seat, Seat::P1);
}

#[test]
fn c30_30_31_35_41_plain_attacks_match_printed_damage() {
    let mut g30 = Position::vs(
        pmon("30C 30", &["Lightning Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g30.act(ATTACK_0);
    assert_eq!(g30.damage(OPP), 30);

    let mut g31 = Position::vs(
        pmon("30C 31", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g31.act(ATTACK_0);
    assert_eq!(g31.damage(OPP), 10);

    let mut g35 = Position::vs(
        pmon("30C 35", &["Psychic Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g35.act(ATTACK_0);
    assert_eq!(g35.damage(OPP), 30);

    let mut g41 = Position::vs(
        pmon(
            "30C 41",
            &["Lightning Energy", "Psychic Energy", "Psychic Energy"],
        ),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    let mut g41_b = g41.fork();
    g41.act(ATTACK_0);
    assert_eq!(g41.damage(OPP), 10);
    g41_b.act(ATTACK_1);
    assert_eq!(g41_b.damage(OPP), 40);
}

#[test]
fn c30_32_scurry_about_switches_only_with_bench() {
    let mut pos = Position::vs(
        pmon("30C 32", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("30C 31", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), [OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("30C", "31")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("30C", "32")));

    let mut solo = Position::vs(
        pmon("30C 32", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    solo.act(ATTACK_0);
    assert_eq!(solo.slot_def(0), Some(pid("30C", "32")));
    assert_eq!(solo.view().active_seat, Seat::P1);
}

#[test]
fn c30_33_keep_hidden_blocks_bench_attack_damage_and_active_attack_works() {
    let mut pos = Position::vs(
        pmon("30C 38", &["Lightning Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.board[OPP_BENCH] = pmon("30C 33", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 0);

    let mut act_g = Position::vs(
        pmon("30C 33", &["Lightning Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    act_g.act(ATTACK_0);
    assert_eq!(act_g.damage(OPP), 10);
}

#[test]
fn c30_34_pika_chain_scales_with_own_pikachu_in_play() {
    let mut pos = Position::vs(
        pmon(
            "30C 34",
            &["Lightning Energy", "Lightning Energy", "Lightning Energy"],
        ),
        mon("Iron Leaves ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("30C 30", &[]);
    pos.board[OWN_BENCH + 1] = pmon("30C 31", &[]);
    // Opponent Pikachu must not count toward actor's Pika Chain.
    pos.board[OPP_BENCH] = pmon("30C 30", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn c30_36_slight_intrusion_deals_40_and_10_self_recoil() {
    let mut g = Position::vs(
        pmon("30C 36", &["Lightning Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn c30_37_energized_tail_and_pika_punch() {
    let mut pos = Position::vs(
        pmon("30C 37", &["Lightning Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.deck[0] = vec![card("Lightning Energy"), card("Froakie")];
    let mut g = pos.game();
    let mut punch = g.fork();

    g.act(ATTACK_0);
    assert!(g.choices().contains(&id("Lightning Energy")));
    assert!(!g.choices().contains(&id("Froakie")));
    g.act(choose("Lightning Energy"));
    assert_eq!(g.settle(), 1);
    assert!(g.hand().contains(&id("Lightning Energy")));
    assert!(g.revealed().contains(&id("Lightning Energy")));

    punch.act(ATTACK_1);
    assert_eq!(punch.damage(OPP), 30);
}

#[test]
fn c30_38_targeted_spark_applies_wr_only_on_active() {
    let mut pos = Position::vs(pmon("30C 38", &["Lightning Energy"]), mon("Froakie", &[]));
    pos.board[OPP_BENCH] = mon("Froakie", &[]);
    let mut g = pos.game();
    let mut active_hit = g.fork();

    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);

    active_hit.act(ATTACK_0);
    active_hit.act(target(OPP));
    assert_eq!(active_hit.damage(OPP), 40);
}

#[test]
fn c30_39_iron_tail_flips_until_tails() {
    let mut g = Position::vs(
        pmon("30C 39", &["Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    let mut zero = g.fork();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(g.damage(OPP), 40);

    zero.act(ATTACK_0);
    zero.resolve(&[TAILS]);
    assert_eq!(zero.damage(OPP), 0);
}

#[test]
fn c30_43_tropical_vibes_puts_self_asleep_and_draws_to_six() {
    let mut pos = Position::vs(
        pmon("30C 43", &["Psychic Energy", "Psychic Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.hand[0] = vec![card("Lightning Energy"), card("Lightning Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Between-turn Checkup flips for Asleep; tails leaves Pikachu Asleep.
    g.flip(false);
    assert_eq!(g.conditions(0) & COND_ASLEEP, COND_ASLEEP);
    assert_eq!(g.hand().len(), 6);
}

#[test]
fn c30_44_agility_prevents_damage_on_heads() {
    let mut g = Position::vs(
        pmon("30C 44", &["Psychic Energy"]),
        pmon("30C 30", &["Lightning Energy"]),
    )
    .game();
    let mut tails = g.fork();

    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
    tails.act_p1(ATTACK_0);
    assert_eq!(tails.damage(0), 30);
}

#[test]
fn c30_45_pikachu_draws_and_hits_20() {
    let mut pos = Position::vs(
        pmon("30C 45", &["Lightning Energy", "Psychic Energy"]),
        pmon("30C 50", &[]),
    );
    pos.deck[0] = vec![card("Water Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand(), [id("Water Energy")]);
    assert_eq!(g.damage(OPP), 0);

    let mut g = Position::vs(
        pmon("30C 45", &["Lightning Energy", "Psychic Energy"]),
        pmon("30C 50", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn c30_46_pikachu_clears_special_conditions() {
    let mut g = Position::vs(
        pmon("30C 46", &["Lightning Energy"]).cond(COND_POISONED | COND_BURNED),
        pmon("30C 50", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(0), 0);
}

#[test]
fn c30_47_pikachu_play_rough_coin_flip() {
    let mut heads = Position::vs(pmon("30C 47", &["Lightning Energy"]), pmon("30C 50", &[])).game();
    let mut tails = heads.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn c30_48_pikachu_store_up_recovers_up_to_two_basic_energy() {
    let mut pos = Position::vs(pmon("30C 48", &["Lightning Energy"]), pmon("30C 50", &[]));
    pos.discard[0] = cards(&["Lightning Energy", "Water Energy", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Lightning Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(sorted(g.hand()), ids(&["Lightning Energy", "Water Energy"]));
    assert_eq!(g.discard(), [id("Psychic Energy")]);

    // Empty discard does nothing cleanly.
    let mut empty = Position::vs(pmon("30C 48", &["Lightning Energy"]), pmon("30C 50", &[])).game();
    empty.act(ATTACK_0);
    assert!(empty.hand().is_empty());
    assert_eq!(empty.view().active_seat, Seat::P1);
}

#[test]
fn c30_49_pikachu_fighting_lightning_bonus_only_vs_ex() {
    let mut vs_basic = Position::vs(
        pmon(
            "30C 49",
            &["Lightning Energy", "Water Energy", "Water Energy"],
        ),
        pmon("30C 50", &[]),
    )
    .game();
    vs_basic.act(ATTACK_0);
    assert_eq!(vs_basic.damage(OPP), 20);

    let mut vs_ex = Position::vs(
        pmon(
            "30C 49",
            &["Lightning Energy", "Water Energy", "Water Energy"],
        ),
        pmon("30C 53", &[]),
    )
    .game();
    vs_ex.act(ATTACK_0);
    assert_eq!(vs_ex.damage(OPP), 100);
}

#[test]
fn c30_51_pikachu_lightning_crash_discards_only_lightning_providers_and_snipes() {
    // PBL/84 still modifies damage when it will be discarded (Compendium 2002).
    // Both defenders are weak to Lightning. Only the Active gets the bonus and Weakness.
    let providers = [
        "Lightning Energy",
        "Voltaic Lightning Energy",
        "Legacy Energy",
    ];
    let energy = [providers.as_slice(), &["Water Energy"]].concat();
    let mut pos = Position::vs(pmon("30C 51", &energy), pmon("DLR 84", &[]));
    pos.board[OPP_BENCH] = pmon("DRI 51", &[]);
    for (slot, active, bench) in [(OPP, 220, 0), (OPP_BENCH, 0, 90)] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.energy(0).len(), 4);
        g.act(target(slot));
        assert_eq!((g.damage(OPP), g.damage(OPP_BENCH)), (active, bench));
        assert_eq!(g.energy(0), [id("Water Energy")]);
        assert_eq!(sorted(g.discard()), ids(&providers));
    }
}

#[test]
fn c30_52_pikachu_angry_bolt_scales_with_self_counters() {
    let mut g = Position::vs(
        pmon("30C 52", &["Lightning Energy"]).dmg(40),
        pmon("30C 50", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn c30_53_pikachu_ex_parade_and_thunderbolt() {
    let mut pos = Position::vs(pmon("30C 53", &["Lightning Energy"]), pmon("30C 50", &[]));
    pos.deck[0] = cards(&["Passimian", "Passimian", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Passimian"));
    g.act(choose("Passimian"));
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Passimian")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Passimian")));

    // Full bench skips search and shuffle.
    let mut full = Position::vs(pmon("30C 53", &["Lightning Energy"]), pmon("30C 50", &[]));
    full.board[1] = mon("Passimian", &[]);
    full.board[2] = mon("Moltres", &[]);
    full.board[3] = mon("Shaymin", &[]);
    full.board[4] = mon("Piplup", &[]);
    full.board[5] = mon("Zekrom", &[]);
    full.deck[0] = cards(&["Passimian"]);
    let mut full_g = full.game();
    full_g.act(ATTACK_0);
    assert_eq!(full_g.view().active_seat, Seat::P1);

    // Thunderbolt deals 200 and discards all attached Energy (including non-Lightning).
    let mut tb = Position::vs(
        pmon(
            "30C 53",
            &["Lightning Energy", "Lightning Energy", "Water Energy"],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    tb.act(ATTACK_1);
    assert_eq!(tb.damage(OPP), 200);
    assert!(tb.energy(0).is_empty());
}

#[test]
fn c30_54_pikachu_ex_zip_zap_and_thunder_recoil() {
    let mut pos = Position::vs(pmon("30C 54", &["Lightning Energy"]), pmon("30C 64", &[]));
    pos.board[OWN_BENCH] = pmon("30C 45", &[]);
    pos.hand[0] = cards(&["Lightning Energy", "Water Energy", "Legacy Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.choices().contains(&id("Legacy Energy")));
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    g.act(choose("Water Energy"));
    g.act(target(0));
    g.act(Action::Done);
    assert_eq!(g.energy(OWN_BENCH), [id("Lightning Energy")]);
    assert_eq!(g.energy(0), ids(&["Lightning Energy", "Water Energy"]));
    assert_eq!(g.hand(), [id("Legacy Energy")]);

    let mut th = Position::vs(
        pmon(
            "30C 54",
            &["Lightning Energy", "Lightning Energy", "Water Energy"],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    th.act(ATTACK_1);
    assert_eq!((th.damage(OPP), th.damage(0)), (200, 30));
}

#[test]
fn c30_55_zapdos_ability_requires_exact_moltres_and_articuno_and_thunder_recoil() {
    // Team Rocket's Articuno must NOT satisfy the Articuno requirement.
    let mut wrong = Position::vs(pmon("30C 55", &[]), pmon("30C 50", &[]));
    wrong.board[OWN_BENCH] = mon("Moltres", &[]);
    wrong.board[OWN_BENCH + 1] = mon("Team Rocket's Articuno", &[]);
    wrong.hand[0] = cards(&["Lightning Energy"]);
    let wrong_g = wrong.game();
    assert!(!wrong_g.legal(ability(0)));

    let mut pos = Position::vs(pmon("30C 55", &[]), pmon("30C 64", &[]));
    pos.board[OWN_BENCH] = mon("Moltres", &[]);
    pos.board[OWN_BENCH + 1] = mon("Articuno", &[]);
    pos.hand[0] = cards(&["Lightning Energy", "Lightning Energy"]);
    let mut g = pos.game();
    g.act(ability(0));
    g.act(choose("Lightning Energy"));
    assert_eq!(g.energy(0), [id("Lightning Energy")]);
    assert!(!g.legal(ability(0)), "once per turn per copy");

    let mut atk = Position::vs(
        pmon(
            "30C 55",
            &[
                "Lightning Energy",
                "Lightning Energy",
                "Lightning Energy",
                "Water Energy",
            ],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    atk.act(ATTACK_0);
    assert_eq!((atk.damage(OPP), atk.damage(0)), (210, 60));
}

#[test]
fn c30_57_zeraora_rapid_draw_and_electrobullet() {
    let mut pos = Position::vs(
        pmon("30C 57", &["Lightning Energy", "Water Energy"]),
        pmon("30C 64", &[]),
    );
    pos.deck[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.hand(), [id("Fire Energy")]);

    let mut pos2 = Position::vs(
        pmon("30C 57", &["Lightning Energy", "Water Energy"]),
        pmon("30C 64", &[]),
    );
    pos2.board[OPP_BENCH] = pmon("30C 50", &[]);
    let mut g2 = pos2.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 50);
    assert_eq!(g2.slot_choices(), [OPP_BENCH]);
    g2.act(target(OPP_BENCH));
    assert_eq!(g2.damage(OPP_BENCH), 20);
}

#[test]
fn c30_59_60_toxtricity_evolves_from_toxel_and_cant_attack_next_turn() {
    assert_eq!(
        def_of_printing("30C", "59").evolves_from_species,
        Some(def_of_printing("30C", "58").species_id)
    );
    assert_eq!(
        def_of_printing("30C", "60").evolves_from_species,
        Some(def_of_printing("30C", "58").species_id)
    );

    let mut g = Position::vs(
        pmon(
            "30C 60",
            &["Lightning Energy", "Water Energy", "Water Energy"],
        )
        .under_card(printed("30C 58")),
        pmon("30C 64", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    // Opponent passes turn back.
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn c30_61_morpeko_discards_publicly_then_recovers_only_from_that_group() {
    let mut pos = Position::vs(pmon("30C 61", &["Water Energy"]), pmon("30C 50", &[]));
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Metal Energy"]);
    pos.discard[0] = cards(&["Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        sorted(g.opp_view().opp_discard),
        ids(&["Grass Energy", "Fire Energy", "Metal Energy", "Water Energy"])
    );
    assert!(!g.legal(Action::Done));
    assert_eq!(
        g.choices(),
        ids(&["Fire Energy", "Metal Energy", "Water Energy"])
    );
    g.act(choose("Metal Energy"));
    assert_eq!(g.hand(), [id("Metal Energy")]);
    assert_eq!(g.revealed(), [id("Metal Energy")]);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Grass Energy", "Fire Energy", "Water Energy"])
    );
}

#[test]
fn c30_62_miraidon_electro_drift_discards_two_lightning_units() {
    let mut g = Position::vs(
        pmon(
            "30C 62",
            &["Lightning Energy", "Lightning Energy", "Water Energy"],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(choose("Lightning Energy"));
    g.act(choose("Lightning Energy"));
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.energy(0), [id("Water Energy")]);
}

#[test]
fn c30_63_mewtwo_empower_attaches_to_one_chosen_slot_and_psydrive_discards_one() {
    let mut pos = Position::vs(pmon("30C 63", &["Psychic Energy"]), pmon("30C 64", &[]));
    pos.board[OWN_BENCH] = pmon("30C 65", &[]);
    pos.discard[0] = cards(&["Psychic Energy", "Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(g.discard(), [id("Psychic Energy")]);

    let mut pd = Position::vs(
        pmon(
            "30C 63",
            &["Psychic Energy", "Psychic Energy", "Water Energy"],
        ),
        pmon("30C 64", &[]),
    )
    .game();
    pd.act(ATTACK_1);
    pd.act(choose("Water Energy"));
    assert_eq!(pd.damage(OPP), 120);
    assert_eq!(pd.energy(0), ids(&["Psychic Energy", "Psychic Energy"]));
}

#[test]
fn c30_64_mewtwo_ex_photon_bullets_hits_each_opp_ex_with_wr_on_active_only() {
    let mut pos = Position::vs(
        pmon(
            "30C 64",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
        ),
        pmon("ASC 121", &[]), // Psychic-weak Tera ex Active -> 100
    );
    pos.board[OPP_BENCH] = pmon("30C 53", &[]); // non-Tera ex Bench -> 50
    pos.board[OPP_BENCH + 1] = pmon("ASC 121", &[]); // Tera ex Bench -> 0 (shield)
    pos.board[OPP_BENCH + 2] = pmon("30C 56", &[]); // non-ex Bench -> 0
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        (
            g.damage(OPP),
            g.damage(OPP_BENCH),
            g.damage(OPP_BENCH + 1),
            g.damage(OPP_BENCH + 2),
        ),
        (100, 50, 0, 0)
    );

    // Psychic Powers locks out attacks during owner's next turn.
    let gengar = pmon("PFL 56", &[]).under_printings(["POR 49", "POR 48"]); // 350 HP Mega Gengar ex (not weak Psychic)
    let mut pp = Position::vs(
        pmon(
            "30C 64",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
        ),
        gengar,
    )
    .game();
    pp.act(ATTACK_1);
    assert_eq!(pp.damage(OPP), 230);
    pp.act_p1(Action::EndTurn);
    assert!(!pp.legal(ATTACK_0));
    assert!(!pp.legal(ATTACK_1));
}

#[test]
fn c30_65_mew_psychic_scales_with_opp_active_energy() {
    let mut g = Position::vs(
        pmon("30C 65", &["Psychic Energy", "Psychic Energy"]),
        pmon(
            "30C 53",
            &["Lightning Energy", "Water Energy", "Fire Energy"],
        ),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
}

#[test]
fn c30_68_azumarill_body_slam_paralyzes_on_heads() {
    let mut heads = Position::vs(
        pmon(
            "30C 68",
            &["Psychic Energy", "Psychic Energy", "Water Energy"],
        )
        .under_card(printed("30C 67")),
        pmon("30C 64", &[]),
    )
    .game();
    let mut tails = heads.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 90);
    assert_eq!(heads.conditions(OPP), COND_PARALYZED);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 90);
    assert_eq!(tails.conditions(OPP), 0);
}

#[test]
fn c30_70_espeon_ex_scales_with_own_board_count() {
    let mut board = empty_board();
    board[0] = pmon("30C 70", &["Psychic Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("30C 78", &[]);
    board[OWN_BENCH + 1] = pmon("30C 81", &[]);
    board[OPP] = pmon("30C 82", &[]); // 140 HP, no Psychic weakness/resistance
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    // 3 friendly Pokemon in play -> 3 * 30 = 90.
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn c30_73_drifloon_float_up_optional_shuffle_and_promote() {
    let mut board = empty_board();
    board[0] = pmon("30C 73", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("30C 78", &[]);
    board[OPP] = pmon("30C 82", &[]);

    // Mode 0: keep Drifloon Active.
    let mut keep = Position::on(board).game();
    keep.act(ATTACK_0);
    assert_eq!(keep.damage(OPP), 20);
    keep.act(count(0));
    assert_eq!(keep.slot_def(0), Some(pid("30C", "73")));

    // Mode 1: shuffle Drifloon + attached Psychic Energy into deck and promote bench.
    let mut shuffle = Position::on(board).game();
    let deck_before = shuffle.deck_len();
    shuffle.act(ATTACK_0);
    shuffle.act(count(1));
    assert_eq!(shuffle.state.prompt_kind(), PromptKind::PromoteBenched);
    shuffle.act(target(OWN_BENCH));
    shuffle.shuffle();
    assert_eq!(shuffle.slot_def(0), Some(pid("30C", "78")));
    assert_eq!(shuffle.deck_len(), deck_before + 2);
}

#[test]
fn c30_74_cresselia_aurora_gain_heals_self() {
    let mut board = empty_board();
    board[0] = pmon("30C 74", &["Psychic Energy", "Psychic Energy"]).dmg(50);
    board[OPP] = pmon("30C 82", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn c30_75_chandelure_eerie_glow_burns_and_confuses() {
    let mut board = empty_board();
    board[0] = pmon("30C 75", &["Psychic Energy", "Psychic Energy"]).under(&["Litwick", "Lampent"]);
    board[OPP] = pmon("30C 70", &[]).under_card(printed("30C 116")); // 260 HP, survives 130 + 20 Burn
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.conditions(OPP), COND_BURNED | COND_CONFUSED);
}

#[test]
fn c30_76_xerneas_geonavigation_fetches_up_to_two_stadiums_revealed() {
    let mut board = empty_board();
    board[0] = pmon("30C 76", &["Psychic Energy"]);
    board[OPP] = pmon("30C 82", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Festival Grounds", "Area Zero Underdepths"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.choices(),
        ids(&["Festival Grounds", "Area Zero Underdepths"])
    );
    g.act(choose("Festival Grounds"));
    g.act(choose("Area Zero Underdepths"));
    g.shuffle();
    assert_eq!(
        sorted(g.hand()),
        ids(&["Festival Grounds", "Area Zero Underdepths"])
    );
    assert_eq!(
        sorted(g.revealed()),
        ids(&["Festival Grounds", "Area Zero Underdepths"])
    );
}

#[test]
fn c30_76_xerneas_geonavigation_empty_deck_noop() {
    let mut board = empty_board();
    board[0] = pmon("30C 76", &["Psychic Energy"]);
    board[OPP] = pmon("30C 82", &[]);
    let mut pos = Position::on(board);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.deck_len(), 0);
    assert!(g.hand().is_empty());
}

#[test]
fn c30_77_comfey_comforting_aroma_heals_chosen_bench() {
    let mut board = empty_board();
    board[0] = pmon("30C 77", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("30C 82", &[]).dmg(100);
    board[OPP] = pmon("30C 82", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 20);
}

#[test]
fn c30_79_cosmoem_stiffen_reduces_damage_by_60_after_wr() {
    let mut board = empty_board();
    board[0] = pmon("30C 79", &["Psychic Energy", "Psychic Energy"]).under_card(printed("30C 78"));
    board[OPP] = pmon(
        "30C 86",
        &["Fighting Energy", "Fighting Energy", "Fighting Energy"],
    ); // Collision Course 140 - 30 (Fighting resist) - 60 (Stiffen) = 50.
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.settle();
    g.act_p1(ATTACK_1);
    while g.state.prompt_kind() == PromptKind::VmChooseCardDef {
        g.act_p1(choose("Fighting Energy"));
    }
    assert_eq!(g.damage(0), 50);
}

#[test]
fn c30_80_lunala_midnight_ray_counts_discard_energy() {
    let mut board = empty_board();
    board[0] = pmon("30C 80", &["Psychic Energy"]).under(&["Cosmog", "Cosmoem"]);
    board[OPP] = pmon("30C 70", &[]).under_card(printed("30C 116")); // 260 HP
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&[
        "Psychic Energy",
        "Fighting Energy",
        "Darkness Energy",
        "Festival Grounds",
    ]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Base 20 + 3 * 20 = 80 (Stadium not counted).
    assert_eq!(g.damage(OPP), 80);
}

#[test]
fn c30_81_gimmighoul_strolls_so_much_heads_searches_unrevealed_tails_nothing() {
    let mut board = empty_board();
    board[0] = pmon("30C 81", &["Psychic Energy"]);
    board[OPP] = pmon("30C 82", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Festival Grounds"]);

    let mut tails = pos.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert!(tails.hand().is_empty());

    let mut heads = pos.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    heads.act(choose("Festival Grounds"));
    heads.shuffle();
    assert_eq!(heads.hand(), ids(&["Festival Grounds"]));
    assert!(heads.revealed().is_empty());
}

#[test]
fn c30_82_groudon_break_ground_hits_active_and_own_bench_without_wr() {
    let mut board = empty_board();
    board[0] = pmon(
        "30C 82",
        &[
            "Fighting Energy",
            "Fighting Energy",
            "Fighting Energy",
            "Fighting Energy",
            "Fighting Energy",
        ],
    );
    // Own Bench has a Darkness creature weak to Fighting (should take 20, NOT 40).
    board[OWN_BENCH] = pmon("30C 87", &[]);
    board[OPP] = pmon("30C 70", &[]).under_card(printed("30C 116")); // 260 HP
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 220); // 250 - 30 Fighting resistance on Espeon ex
    assert_eq!(g.damage(OWN_BENCH), 20);
}

#[test]
fn c30_86_koraidon_collision_course_discards_two_fighting_energy() {
    let mut board = empty_board();
    board[0] = pmon(
        "30C 86",
        &["Fighting Energy", "Fighting Energy", "Psychic Energy"],
    );
    board[OPP] = pmon("30C 70", &[]).under_card(printed("30C 116")); // 260 HP
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    while g.state.prompt_kind() == PromptKind::VmChooseCardDef {
        g.act(choose("Fighting Energy"));
    }
    assert_eq!(g.damage(OPP), 110); // 140 - 30 Fighting resistance on Espeon ex
    assert_eq!(g.energy(0), ids(&["Psychic Energy"]));
}

#[test]
fn c30_87_nidoran_f_growl_reduces_defender_damage_by_30() {
    let mut board = empty_board();
    board[0] = pmon("30C 87", &["Darkness Energy"]);
    board[OPP] = pmon("30C 78", &["Psychic Energy"]); // Splash 10 -> 0 after -30
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.settle();
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn c30_88_nidorina_share_happiness_ability_heals_damaged_only() {
    let mut board = empty_board();
    board[0] = pmon("30C 88", &[]);
    board[OWN_BENCH] = pmon("30C 78", &[]).dmg(40);
    board[OPP] = pmon("30C 82", &[]);
    let mut g = Position::on(board).game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 10);
    // Once per turn per copy.
    assert!(!g.legal(ability(0)));
}

#[test]
fn c30_89_alolan_meowth_pay_day_free_attack_and_draw() {
    let mut board = empty_board();
    board[0] = pmon("30C 89", &[]);
    board[OPP] = pmon("30C 82", &[]);
    let mut g = Position::on(board).game();
    assert_eq!(g.hand().len(), 0);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.hand().len(), 1);
}

#[test]
fn c30_91_umbreon_retaliate_bonus_only_on_attack_ko_last_turn() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let none = SettledMainHistory::default();
    let by_attack = SettledMainHistory {
        ko_by_attack: [true, false],
        ..none
    };
    for (flags, history, expected) in [
        ([0, 0], none, 30),
        ([KO, 0], none, 30),
        ([KO, 0], by_attack, 130),
    ] {
        let mut board = empty_board();
        board[0] = pmon("30C 91", &["Darkness Energy"]).under_card(printed("30C 116"));
        board[OPP] = pmon("30C 82", &[]); // 140 HP, no Darkness weakness
        let mut pos = Position::on(board);
        pos.flags = flags;
        pos.history = history;
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{flags:?} {history:?}");
    }
}

#[test]
fn c30_92_umbreon_ex_lunatic_claw_bonus_if_defender_damaged() {
    let mut clean = empty_board();
    clean[0] =
        pmon("30C 92", &["Darkness Energy", "Psychic Energy"]).under_card(printed("30C 116"));
    clean[OPP] = pmon("30C 82", &[]);
    let mut g_clean = Position::on(clean).game();
    g_clean.act(ATTACK_0);
    assert_eq!(g_clean.damage(OPP), 100);

    let mut damaged = empty_board();
    damaged[0] =
        pmon("30C 92", &["Darkness Energy", "Psychic Energy"]).under_card(printed("30C 116"));
    damaged[OPP] = pmon("DLR 84", &[]).dmg(10); // Mega Rayquaza ex: 280 HP, no Darkness weakness -> 10 + 240 = 250.
    let mut g_dmg = Position::on(damaged).game();
    g_dmg.act(ATTACK_0);
    assert_eq!(g_dmg.damage(OPP), 250);
}

#[test]
fn c30_93_murkrow_heads_locks_retreat_tails_does_not() {
    let base = Position::vs(
        pmon("30C 93", &["Darkness Energy"]),
        pmon("30C 102", &["Metal Energy"]),
    );
    let mut opp_b = base.board;
    opp_b[OPP_BENCH] = pmon("30C 95", &[]);
    let base = Position::on(opp_b);

    let mut heads = base.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);
    assert_eq!(heads.state.turn(), 4);
    assert!(!heads.legal(retreat(OPP_BENCH)));

    let mut tails = base.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.state.turn(), 4);
    assert!(tails.legal(retreat(OPP_BENCH)));
}

#[test]
fn c30_94_scraggy_nitpick_shuffles_opp_hand_and_draws_four() {
    let mut pos = Position::vs(pmon("30C 94", &["Darkness Energy"]), pmon("30C 102", &[]));
    pos.hand[1] = cards(&[
        "Fire Energy",
        "Water Energy",
        "Metal Energy",
        "Grass Energy",
        "Lightning Energy",
    ]);
    pos.deck[1] = cards(&["Darkness Energy", "Fighting Energy"]);
    let mut g = pos.game();
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 1);
    // 4 drawn by Nitpick + 1 automatic start-of-turn draw for P1.
    assert_eq!(g.opp_view().own_hand.len(), 5);
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before + 5 - 4 - 1);
}

#[test]
fn c30_97_98_deino_and_zweilous_distinct_from_ssp() {
    let deino = pmon("30C 97", &["Darkness Energy", "Psychic Energy"]);
    let mut g = Position::vs(deino, pmon("30C 102", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("30C 98", &["Darkness Energy", "Psychic Energy"]).under_card(printed("30C 97")),
        pmon("30C 102", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 50);
    assert_ne!(pid("30C", "97"), pid("SSP", "117"));
    assert_ne!(pid("30C", "98"), pid("SSP", "118"));
}

#[test]
fn c30_99_hydreigon_flips_three_before_discarding_energy() {
    let hydreigon = pmon("30C 99", &["Darkness Energy"]).under_printings(["30C 98", "30C 97"]);
    let mut g = Position::vs(
        hydreigon,
        pmon("30C 102", &["Fire Energy", "Water Energy", "Metal Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    // H, T, H => all three coins resolve before choosing two energy cards to discard.
    g.flip(true);
    g.flip(false);
    g.flip(true);
    assert_eq!(
        g.choices(),
        ids(&["Fire Energy", "Metal Energy", "Water Energy"])
    );
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.slot(OPP).attached_energy, ids(&["Metal Energy"]));

    // T, T, T => discards nothing.
    let mut g0 = Position::vs(hydreigon, pmon("30C 102", &["Fire Energy"])).game();
    g0.act(ATTACK_0);
    g0.flip(false);
    g0.flip(false);
    g0.flip(false);
    assert_eq!(g0.slot(OPP).attached_energy, ids(&["Fire Energy"]));
}

#[test]
fn c30_101_galarian_meowth_pay_day_and_treasure_rush() {
    let mut pos = Position::vs(pmon("30C 101", &["Metal Energy"]), pmon("30C 102", &[]));
    pos.hand[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    pos.deck[0] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.hand().len(), 4);

    let mut g2 = pos.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn c30_103_dialga_reversed_clock_recovers_and_shuffles_only_if_moved() {
    let mut pos = Position::vs(pmon("30C 103", &["Metal Energy"]), pmon("30C 102", &[]));
    pos.discard[0] = cards(&[
        "Darkness Energy",
        "Ultra Ball",
        "Raging Bolt",
        "Mist Energy",
    ]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Darkness Energy", "Raging Bolt"]));
    g.act(choose("Raging Bolt"));
    g.act(choose("Darkness Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.deck_len(), deck_before + 2);
    assert_eq!(g.discard(), ids(&["Mist Energy", "Ultra Ball"]));

    let mut g_skip = pos.game();
    g_skip.act(ATTACK_0);
    g_skip.act(Action::Done);
    assert_eq!(g_skip.settle(), 0);
}

#[test]
fn c30_104_ferrothorn_kaboom_needles_wr_active_only_and_self_damage() {
    let mut board = empty_board();
    board[0] = pmon("30C 104", &["Metal Energy", "Metal Energy"]);
    board[OWN_BENCH] = pmon("30C 95", &[]);
    board[OPP] = mon("Mega Abomasnow ex", &[]); // 350 HP, weak Metal -> 100
    board[OPP_BENCH] = mon("Snover", &[]); // 90 HP, weak Metal, Bench ignores W/R -> 50
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(OPP_BENCH), 50);
    // Ferrothorn (130 HP) takes 130 self-damage -> KO'd.
    assert!(g.view().board[0].is_none() || g.slot_def(0) == Some(pid("30C", "95")));
}

#[test]
fn c30_105_solgaleo_sunrise_on_bench_and_sunsteel_discards_all_energy() {
    let mut board = empty_board();
    board[0] = pmon("30C 102", &[]);
    board[OWN_BENCH] = pmon("30C 105", &[]).under(&["Cosmog", "Cosmoem"]);
    board[OPP] = pmon("30C 102", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Metal Energy", "Metal Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ability(OWN_BENCH));
    assert_eq!(g.choices(), vec![id("Metal Energy")]);
    g.act(choose("Metal Energy"));
    g.act(choose("Metal Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(OWN_BENCH), ids(&["Metal Energy", "Metal Energy"]));

    // Sunsteel Strike discards both basic and special energy.
    let mut g_atk = Position::vs(
        pmon(
            "30C 105",
            &[
                "Metal Energy",
                "Metal Energy",
                "Spiky Energy",
                "Fire Energy",
            ],
        )
        .under(&["Cosmog", "Cosmoem"]),
        pmon("30C 64", &[]),
    )
    .game();
    g_atk.act(ATTACK_0);
    assert_eq!(g_atk.damage(OPP), 220);
    assert!(g_atk.energy(0).is_empty());
}

#[test]
fn c30_106_zacian_tool_bonus_and_attack_lock() {
    let mut g_no = Position::vs(pmon("30C 106", &["Metal Energy"]), pmon("30C 64", &[])).game();
    g_no.act(ATTACK_0);
    assert_eq!(g_no.damage(OPP), 20);

    let mut g_tool = Position::vs(
        pmon("30C 106", &["Metal Energy"]).tools(&["Air Balloon"]),
        pmon("30C 64", &[]),
    )
    .game();
    g_tool.act(ATTACK_0);
    assert_eq!(g_tool.damage(OPP), 60);

    let mut g_lock = Position::vs(
        pmon("30C 106", &["Metal Energy", "Metal Energy", "Fire Energy"]),
        pmon("30C 64", &[]),
    )
    .game();
    g_lock.act(ATTACK_1);
    assert_eq!(g_lock.damage(OPP), 120);
    g_lock.act(Action::EndTurn);
    assert!(g_lock.legal(ATTACK_0));
    assert!(!g_lock.legal(ATTACK_1));
}

#[test]
fn c30_107_zamazenta_fend_off_discards_tool_before_damage_and_shield_press() {
    // 90 HP Snover with 80 dmg and Hero's Cape (190 max HP): discarding Cape first KOs it before damage.
    let mut g = Position::vs(
        pmon("30C 107", &["Metal Energy"]),
        mon("Snover", &[]).dmg(80).tools(&["Hero's Cape"]),
    )
    .game();
    g.act(ATTACK_0);
    assert!(g.discard().is_empty());
    assert_eq!(
        sorted(g.opp_view().own_discard),
        ids(&["Hero's Cape", "Snover"])
    );

    // Shield Press reduces next opposing attack damage by 50 after W/R.
    let mut gs = Position::vs(
        pmon("30C 107", &["Metal Energy", "Metal Energy", "Fire Energy"]),
        pmon("30C 95", &["Darkness Energy", "Darkness Energy"]).tools(&["Hero's Cape"]),
    )
    .game();
    gs.act(ATTACK_1);
    assert_eq!(gs.damage(OPP), 100);
    gs.act_p1(ATTACK_0); // 40 dmg - 50 => 0
    assert_eq!(gs.damage(0), 0);
}

#[test]
fn c30_110_jangmoo_screech_adds_30_next_own_turn() {
    let mut g = Position::vs(
        pmon("30C 110", &["Lightning Energy", "Fighting Energy"]),
        pmon("30C 64", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    g.act(Action::EndTurn);
    g.act(ATTACK_1); // 40 + 30
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn c30_113_meowth_pay_day_and_c30_114_kangaskhan_rage() {
    let mut g = Position::vs(
        pmon("30C 113", &["Fire Energy", "Water Energy"]),
        pmon("30C 64", &[]),
    )
    .game();
    let h = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.hand().len(), h + 1);

    let mut gk = Position::vs(
        pmon("30C 114", &["Fire Energy", "Water Energy"]).dmg(40),
        pmon("30C 64", &[]),
    )
    .game();
    gk.act(ATTACK_0); // 20 + 4 * 10 = 60
    assert_eq!(gk.damage(OPP), 60);
}

#[test]
fn c30_116_eevee_fetch_and_hide_bottom_decks_item_and_tackle() {
    let mut g = Position {
        hand: [vec![], vec![card("Switch"), card("Psychic Energy")]],
        ..Position::vs(pmon("30C 116", &["Psychic Energy"]), pmon("30C 122", &[]))
    }
    .game();
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Switch")]);
    g.act(choose("Switch"));
    // Switch went to bottom of P1 deck (+1), then P1 drew 1 Psychic Energy on turn start (-1).
    assert_eq!(
        g.opp_view().own_hand,
        ids(&["Psychic Energy", "Psychic Energy"])
    );
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before + 1 - 1);

    // Tackle deals 10.
    let mut g2 = Position::vs(pmon("30C 116", &["Psychic Energy"]), pmon("30C 122", &[])).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 10);
}

#[test]
fn c30_116_eevee_fetch_and_hide_skips_when_opp_hand_empty() {
    let mut g = Position::vs(pmon("30C 116", &["Psychic Energy"]), pmon("30C 122", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.state.chooser(), Seat::P1);
}

#[test]
fn c30_117_eevee_quick_attack_coin_flip_and_alias() {
    assert_eq!(pid("30C", "117"), pid("30C", "118"));
    let base = Position::vs(
        pmon("30C 117", &["Psychic Energy", "Psychic Energy"]),
        pmon("30C 122", &[]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
}

#[test]
fn c30_122_hisuian_zorua_scratch_and_alias() {
    assert_eq!(pid("30C", "122"), pid("30C", "145"));
    let mut g = Position::vs(pmon("30C 122", &["Psychic Energy"]), pmon("30C 116", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn c30_124_minior_shoot_meteors_discards_all_energy_and_snipes_bench() {
    let mut board = empty_board();
    board[0] = pmon(
        "30C 124",
        &["Psychic Energy", "Psychic Energy", "Lightning Energy"],
    );
    board[OPP] = pmon("30C 116", &[]);
    board[OPP_BENCH] = pmon("30C 114", &[]); // 130 HP, weak Fighting, no W/R on bench
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.energy(0).len(), 3);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.discard().len(), 3);
    assert_eq!(g.damage(OPP_BENCH), 120);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn c30_cc1_pikachu_gnaw_and_thunder_jolt_recoil() {
    let base = Position::vs(
        pmon("30C CC1", &["Lightning Energy", "Psychic Energy"]),
        pmon("30C 122", &[]),
    )
    .game();

    let mut gnaw = base.fork();
    gnaw.act(ATTACK_0);
    assert_eq!(gnaw.damage(OPP), 10);
    assert_eq!(gnaw.damage(0), 0);

    let mut heads = base.fork();
    heads.act(ATTACK_1);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);
    assert_eq!(heads.damage(0), 0);

    let mut tails = base.fork();
    tails.act(ATTACK_1);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 30);
    assert_eq!(tails.damage(0), 10);
}

#[test]
fn c30_cc4_erikas_jigglypuff_group_therapy_and_pulled_punch() {
    let mut board = empty_board();
    board[0] = pmon("30C CC4", &["Psychic Energy", "Psychic Energy"]).dmg(20);
    board[OWN_BENCH] = pmon("30C 116", &[]).dmg(10);
    board[OPP] = pmon("30C 122", &[]).dmg(30);
    board[OPP_BENCH] = pmon("30C 116", &[]).dmg(10);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 10);
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // Pulled Punch: 40 against undamaged Active, 10 against damaged Active.
    let mut clean = Position::vs(
        pmon("30C CC4", &["Psychic Energy", "Psychic Energy"]),
        pmon("30C 122", &[]),
    )
    .game();
    clean.act(ATTACK_1);
    assert_eq!(clean.damage(OPP), 40);

    let mut hurt = Position::vs(
        pmon("30C CC4", &["Psychic Energy", "Psychic Energy"]),
        pmon("30C 122", &[]).dmg(10),
    )
    .game();
    hurt.act(ATTACK_1);
    assert_eq!(hurt.damage(OPP), 20);
}

// Focused behavior tests for authored `30C` entries (`CC27` Raikou, `CC30` Magikarp).

#[test]
fn c30_cc27_raikou_amazing_shot_hits_active_and_one_benched_without_bench_wr() {
    let mut pos = Position::vs(
        pmon(
            "30C CC27",
            &["Grass Energy", "Lightning Energy", "Metal Energy"],
        ),
        pmon("30C 56", &[]),
    );
    // Two Benched targets; verify Bench-only targeting and exact 120 snipe damage.
    pos.board[OPP_BENCH] = pmon("30C 56", &[]);
    pos.board[OPP_BENCH + 1] = pmon("30C CC30", &[]);

    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    // Active (Zekrom 130 HP, weak Fighting) takes 120; prompt offers Bench slots only.
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 120, "bench target takes 120");
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
}

#[test]
fn c30_cc27_raikou_amazing_shot_hits_active_even_with_empty_opp_bench() {
    let pos = Position::vs(
        pmon(
            "30C CC27",
            &["Grass Energy", "Lightning Energy", "Metal Energy"],
        ),
        pmon("30C 56", &[]),
    );
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.state.phase(), Phase::Main);
}

#[test]
fn c30_cc27_raikou_is_one_prize_without_rule_box() {
    let pool = crate::compile_standard_card_pool().unwrap();
    let raikou = &pool.card_defs[pid("30C", "CC27").0 as usize];
    assert_eq!(raikou.prize_value, 1);
    assert!(!raikou.has_rule_box);
}

#[test]
fn c30_cc30_magikarp_expert_splasher_flips_two_coins_and_adds_20_only_on_double_heads() {
    let cases = [
        ([HEADS, HEADS], 30),
        ([HEADS, TAILS], 10),
        ([TAILS, HEADS], 10),
        ([TAILS, TAILS], 10),
    ];
    for (coins, expected) in cases {
        let pos = Position::vs(pmon("30C CC30", &["Water Energy"]), pmon("30C 56", &[]));
        let mut g = pos.game();
        g.act(ATTACK_0);
        // `resolve` asserts every coin outcome in `coins` is consumed, proving both coins flip.
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "coins={coins:?}");
    }
}
