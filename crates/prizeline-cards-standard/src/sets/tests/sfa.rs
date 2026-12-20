//! `SFA` card behavior tests.

use crate::test_harness::*;

#[test]
fn sfa_1_joltik_splashing_dodge_flips_for_shield() {
    let mut g_heads = Position::vs(pmon("SFA 1", &["Grass Energy"]), mon("Mew ex", &[])).game();
    g_heads.act(ATTACK_0);
    g_heads.flip(true);
    assert_eq!(g_heads.damage(OPP), 10);
    assert!(
        g_heads
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0))
    );

    let mut g_tails = Position::vs(pmon("SFA 1", &["Grass Energy"]), mon("Mew ex", &[])).game();
    g_tails.act(ATTACK_0);
    g_tails.flip(false);
    assert_eq!(g_tails.damage(OPP), 10);
    assert!(
        !g_tails
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0))
    );
}

#[test]
fn sfa_2_galvantula_compound_eyes_and_shocking_web() {
    // Against an Active with a functioning Ability, no Lightning: 50 + 50 = 100.
    let mut g = Position::vs(
        pmon("SFA 2", &["Grass Energy", "Psychic Energy"]).under(&["Joltik"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);

    // Against an Active with a functioning Ability, with Lightning: 130 + 50 = 180.
    let mut g_lit = Position::vs(
        pmon("SFA 2", &["Grass Energy", "Lightning Energy"]).under(&["Joltik"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g_lit.act(ATTACK_0);
    assert_eq!(g_lit.damage(OPP), 180);

    // Against an Active without an Ability, no Lightning: flat 50.
    let mut g_no_ab = Position::vs(
        pmon("SFA 2", &["Grass Energy", "Psychic Energy"]).under(&["Joltik"]),
        pmon("SFA 7", &[]),
    )
    .game();
    g_no_ab.act(ATTACK_0);
    assert_eq!(g_no_ab.damage(OPP), 50);
}

#[test]
fn sfa_5_decidueye_draw_to_seven_and_power_shot() {
    let mut pos = Position::vs(
        pmon("SFA 5", &["Grass Energy"]).under(&["Rowlet", "Dartrix"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    );
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 7);

    // Power Shot with Basic Grass Energy in hand discards it and deals 170.
    let mut pos_hit = Position::vs(
        pmon("SFA 5", &["Grass Energy"]).under(&["Rowlet", "Dartrix"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    );
    pos_hit.hand[0] = cards(&["Grass Energy", "Fire Energy"]);
    let mut g_hit = pos_hit.game();
    g_hit.act(ATTACK_1);
    g_hit.act(choose("Grass Energy"));
    assert_eq!(g_hit.damage(OPP), 170);
    assert_eq!(g_hit.discard(), vec![id("Grass Energy")]);
    assert_eq!(g_hit.hand(), vec![id("Fire Energy")]);

    // Power Shot without Basic Grass Energy in hand does nothing.
    let mut pos_miss = Position::vs(
        pmon("SFA 5", &["Grass Energy"]).under(&["Rowlet", "Dartrix"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    );
    pos_miss.hand[0] = cards(&["Fire Energy"]);
    let mut g_miss = pos_miss.game();
    g_miss.act(ATTACK_1);
    assert_eq!(g_miss.damage(OPP), 0);
    assert!(g_miss.discard().is_empty());
    assert_eq!(g_miss.hand(), vec![id("Fire Energy")]);
}

#[test]
fn sfa_7_houndour_vanilla_attacks() {
    let mut g0 = Position::vs(
        pmon("SFA 7", &["Fire Energy", "Psychic Energy"]),
        mon("Mew ex", &[]),
    )
    .game();
    g0.act(ATTACK_0);
    assert_eq!(g0.damage(OPP), 20);

    let mut g1 = Position::vs(
        pmon("SFA 7", &["Fire Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Mew ex", &[]),
    )
    .game();
    g1.act(ATTACK_1);
    assert_eq!(g1.damage(OPP), 50);
}

#[test]
fn sfa_8_houndoom_snarl_reduces_opp_damage() {
    let mut g = Position::vs(
        pmon("SFA 8", &["Fire Energy", "Psychic Energy", "Psychic Energy"]).under(&["Houndour"]),
        mon("Mew ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::OutgoingDamagePenalty
                && e.subject_slot == Some(OPP as u8)
                && e.param == 100)
    );
}

#[test]
fn sfa_10_horsea_hold_still_and_razor_fin() {
    let mut g = Position::vs(
        pmon("SFA 10", &["Water Energy"]).dmg(40),
        mon("Mew ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 10);

    let mut g1 = Position::vs(
        pmon("SFA 10", &["Water Energy", "Psychic Energy"]),
        mon("Mew ex", &[]),
    )
    .game();
    g1.act(ATTACK_1);
    assert_eq!(g1.damage(OPP), 20);
}

#[test]
fn sfa_11_seadra_call_for_backup_searches_creatures() {
    let mut pos = Position::vs(
        pmon("SFA 11", &["Water Energy"]).under(&["Horsea"]),
        mon("Mew ex", &[]),
    );
    pos.deck[0] = vec![printed("SFA 10"), printed("SFA 12"), card("Boss's Orders")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.choices(),
        sorted(vec![pid("SFA", "10"), pid("SFA", "12")])
    );
    g.act(choose_def(pid("SFA", "10")));
    g.act(choose_def(pid("SFA", "12")));
    g.act(Action::Done);
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("SFA", "10"), pid("SFA", "12")])
    );
}

#[test]
fn sfa_12_kingdra_ex_kings_order_and_hydro_pump() {
    let mut pos = Position::vs(
        pmon("SFA 12", &["Water Energy"]).under(&["Horsea", "Seadra"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    );
    pos.discard[0] = vec![printed("SFA 12"), printed("SFA 10"), printed("SFA 7")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.choices(),
        sorted(vec![pid("SFA", "10"), pid("SFA", "12")])
    );
    g.act(choose_def(pid("SFA", "12")));
    g.act(choose_def(pid("SFA", "10")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SFA", "12")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("SFA", "10")));

    // Hydro Pump with 2 Water Energy + 1 Psychic Energy: 50 + 2*50 = 150.
    let mut g_hp = Position::vs(
        pmon("SFA 12", &["Water Energy", "Water Energy", "Psychic Energy"])
            .under(&["Horsea", "Seadra"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g_hp.act(ATTACK_1);
    assert_eq!(g_hp.damage(OPP), 150);
}

#[test]
fn sfa_22_sylveon_mystical_return_and_disarming_voice() {
    let mut pos = Position::vs(
        pmon("SFA 22", &["Psychic Energy"]).under(&["Eevee"]),
        mon("Mew ex", &[]),
    );
    pos.board[OPP_BENCH] = pmon("SFA 7", &["Fire Energy"]);
    let mut g = pos.game();
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    g.settle();
    assert_eq!(g.slot_def(OPP_BENCH), None);
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before + 1); // +2 bounced - 1 P1 turn-start draw

    // Tails leaves bench untouched.
    let mut g_tails = pos.game();
    g_tails.act(ATTACK_0);
    g_tails.flip(false);
    assert_eq!(g_tails.slot_def(OPP_BENCH), Some(pid("SFA", "7")));

    // Disarming Voice deals 90 and Confuses opp Active.
    let mut g_dv = Position::vs(
        pmon("SFA 22", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]).under(&["Eevee"]),
        mon("Mew ex", &[]),
    )
    .game();
    g_dv.act(ATTACK_1);
    assert_eq!(g_dv.damage(OPP), 90);
    assert_ne!(g_dv.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn sfa_23_croagunk_frog_hop_coin_flip() {
    let mut g_h = Position::vs(
        pmon("SFA 23", &["Fighting Energy", "Water Energy"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    )
    .game();
    g_h.act(ATTACK_1);
    g_h.flip(true);
    assert_eq!(g_h.damage(OPP), 40);

    let mut g_t = Position::vs(
        pmon("SFA 23", &["Fighting Energy", "Water Energy"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    )
    .game();
    g_t.act(ATTACK_1);
    g_t.flip(false);
    assert_eq!(g_t.damage(OPP), 20);
}

#[test]
fn sfa_24_toxicroak_clean_hit_vs_evolution_and_basic() {
    let mut g_evo = Position::vs(
        pmon("SFA 24", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Croagunk"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    )
    .game();
    g_evo.act(ATTACK_1);
    assert_eq!(g_evo.damage(OPP), 180);

    let mut g_basic = Position::vs(
        pmon("SFA 24", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Croagunk"]),
        mon("Mew ex", &[]), // Psychic resists Fighting (-30)
    )
    .game();
    g_basic.act(ATTACK_1);
    assert_eq!(g_basic.damage(OPP), 60);
}

#[test]
fn sfa_26_slither_wing_iron_smasher_and_smashing_wing() {
    // Future Pokémon on opponent's bench boosts Iron Smasher from 20 to 140 (neutral target).
    let mut pos = Position::vs(
        pmon("SFA 26", &["Fighting Energy", "Psychic Energy"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    );
    pos.board[OPP_BENCH] = mon("Iron Crown ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);

    // No Future Pokémon -> 20.
    let mut g_no = Position::vs(
        pmon("SFA 26", &["Fighting Energy", "Psychic Energy"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    )
    .game();
    g_no.act(ATTACK_0);
    assert_eq!(g_no.damage(OPP), 20);

    // Smashing Wing deals 130 and discards 2 Energy units.
    let mut g_sw = Position::vs(
        pmon("SFA 26", &["Fighting Energy", "Fighting Energy", "Psychic Energy"]),
        pmon("SFA 12", &[]).under(&["Horsea", "Seadra"]),
    )
    .game();
    g_sw.act(ATTACK_1);
    g_sw.act(choose("Fighting Energy"));
    g_sw.act(choose("Fighting Energy"));
    assert_eq!(g_sw.damage(OPP), 130);
    assert_eq!(g_sw.energy(0), vec![id("Psychic Energy")]);
}

#[test]
fn sfa_27_zubat_lead_searches_supporter() {
    let mut pos = Position::vs(pmon("SFA 27", &["Darkness Energy"]), mon("Mew ex", &[]));
    pos.deck[0] = cards(&["Boss's Orders", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Boss's Orders")]);
    g.act(choose("Boss's Orders"));
    g.settle();
    assert_eq!(g.hand(), vec![id("Boss's Orders")]);
    assert_eq!(g.revealed(), vec![id("Boss's Orders")]);
}

// Note: `sfa_46_haxorus_*` assumes `Fraxure` (SFA 45, blocked in `needs_engine_primitives`) is

#[test]
fn sfa_28_golbat_pitch_black_blade_locks_attacks_next_turn() {
    let mut g = Position::vs(
        pmon("SFA 28", &["Darkness Energy", "Psychic Energy"]).under(&["Zubat"]),
        mon("Heracross", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 80);
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P0 && e.subject_slot == Some(0)
    }));
    // Attack ended P0's turn; pass P1's turn back to P0.
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn sfa_31_zorua_double_scratch_and_reprint_alias() {
    assert_eq!(pid("SFA", "75"), pid("SFA", "31"));

    let mut g = Position::vs(
        pmon("SFA 31", &["Darkness Energy", "Psychic Energy"]),
        mon("Heracross", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.flip(true);
    g.flip(false);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn sfa_32_zoroark_illusory_hijacking_scales_with_opp_ex() {
    let mut b = empty_board();
    b[0] = pmon("SFA 32", &["Psychic Energy", "Psychic Energy"]).under(&["Zorua"]);
    b[OPP] = pmon("SFA 39", &[]); // Pecharunt ex (190 HP, Rule Box)
    b[OPP_BENCH] = pmon("SFA 36", &[]); // Okidogi ex (Rule Box)
    b[OPP_BENCH + 1] = mon("Heracross", &[]); // non-Rule-Box
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    // 2 Rule Box Pokémon (ex) * 60 = 120 damage; non-Rule-Box Heracross excluded.
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn sfa_35_yveltal_corrosive_winds_and_destructive_beam() {
    let mut b = empty_board();
    b[0] = pmon("SFA 35", &["Darkness Energy"]);
    b[OPP] = mon("Heracross", &[]).dmg(10);
    b[OPP_BENCH] = mon("Stufful", &[]).dmg(20);
    b[OPP_BENCH + 1] = mon("Axew", &[]); // undamaged
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 40);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);

    let mut g2 = Position::vs(
        pmon("SFA 35", &["Darkness Energy", "Darkness Energy", "Psychic Energy"]),
        mon("Heracross", &["Grass Energy"]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.flip(true);
    assert_eq!(g2.damage(OPP), 100);
    assert!(g2.energy(OPP).is_empty());
}

#[test]
fn sfa_41_cufant_reprint_and_plain_attack() {
    assert_eq!(pid("SFA", "76"), pid("SFA", "41"));

    let mut g = Position::vs(
        pmon("SFA 41", &["Metal Energy", "Psychic Energy"]),
        mon("Heracross", &[]),
    )
    .game();
    // Heracross resists Grass (not Metal); Cufant deals 30.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn sfa_43_varoom_rigidify_reduces_next_opp_attack_damage() {
    let mut g = Position::vs(
        pmon("SFA 43", &["Metal Energy"]),
        mon("Heracross", &["Grass Energy", "Grass Energy", "Psychic Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::ReduceDamageTakenHost
            && e.subject_seat == Seat::P0
            && e.subject_slot == Some(0)
            && e.param == 30
    }));
}

#[test]
fn sfa_44_axew_sharp_fang_deals_30() {
    let mut g = Position::vs(
        pmon("SFA 44", &["Fighting Energy", "Metal Energy"]),
        mon("Heracross", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn sfa_46_haxorus_bring_down_the_axe_kos_only_with_special_energy() {
    let mut b1 = empty_board();
    b1[0] = pmon("SFA 46", &["Fighting Energy"]).under(&["Axew"]);
    b1[OPP] = mon("Heracross", &["Psychic Energy"]);
    b1[OPP_BENCH] = mon("Stufful", &[]);
    let mut g = Position::on(b1).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.view().own_prizes_len, 6);

    let mut b2 = empty_board();
    b2[0] = pmon("SFA 46", &["Fighting Energy"]).under(&["Axew"]);
    b2[OPP] = mon("Heracross", &["Prism Energy"]);
    b2[OPP_BENCH] = mon("Stufful", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.view().own_prizes_len, 5);
}

#[test]
fn sfa_46_haxorus_dragon_pulse_discards_top_three_cards() {
    let mut pos = Position::vs(
        pmon("SFA 46", &["Fighting Energy", "Metal Energy"]).under(&["Axew"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]), // 340 HP so 230 does not KO
    );
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Fire Energy", "Water Energy", "Grass Energy"])
    );
}

#[test]
fn sfa_48_meowth_and_49_persian_fury_swipes_and_reprint() {
    assert_eq!(pid("SFA", "78"), pid("SFA", "49"));

    let mut g = Position::vs(
        pmon("SFA 48", &["Psychic Energy", "Psychic Energy"]),
        mon("Heracross", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(false);
    g.flip(true);
    assert_eq!(g.damage(OPP), 40);

    let mut g2 = Position::vs(
        pmon("SFA 49", &["Psychic Energy", "Psychic Energy"]).under(&["Meowth"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    g2.flip(true);
    g2.flip(true);
    g2.flip(true);
    assert_eq!(g2.damage(OPP), 150);
}

#[test]
fn sfa_51_furfrou_energy_assist_attaches_basic_energy_from_discard_to_bench() {
    let mut b = empty_board();
    b[0] = pmon("SFA 51", &["Psychic Energy"]);
    b[OWN_BENCH] = mon("Stufful", &[]);
    b[OPP] = mon("Heracross", &[]);
    let mut pos = Position::on(b);
    pos.discard[0] = cards(&["Darkness Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Darkness Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.energy(OWN_BENCH), ids(&["Darkness Energy"]));
    assert!(g.discard().is_empty());
}

#[test]
fn sfa_52_stufful_take_down_deals_recoil() {
    let mut g = Position::vs(
        pmon("SFA 52", &["Psychic Energy"]),
        mon("Heracross", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn sfa_53_bewear_power_charger_and_reprint() {
    assert_eq!(pid("SFA", "79"), pid("SFA", "53"));

    let mut pos = Position::vs(
        pmon("SFA 53", &["Psychic Energy"]).under(&["Stufful"]),
        mon("Heracross", &[]),
    );
    pos.deck[0] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Metal Energy"));
    g.shuffle();
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.energy(0), ids(&["Metal Energy", "Psychic Energy"]));
}

#[test]
fn sfa_56_cassiopeia_requires_last_card_and_searches_two_cards() {
    assert_eq!(pid("SFA", "86"), pid("SFA", "56"));
    assert_eq!(pid("SFA", "94"), pid("SFA", "56"));

    let mut blocked = Position::vs(mon("Heracross", &[]), mon("Heracross", &[]));
    blocked.hand[0] = vec![printed("SFA 56"), card("Psychic Energy")];
    assert!(!blocked.game().legal(play_card(printed("SFA 56"))));

    let mut pos = Position::vs(mon("Heracross", &[]), mon("Heracross", &[]));
    pos.hand[0] = vec![printed("SFA 56")];
    pos.deck[0] = cards(&["Darkness Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(play_card(printed("SFA 56")));
    g.act(choose("Darkness Energy"));
    g.act(choose("Fire Energy"));
    g.shuffle();
    assert_eq!(sorted(g.hand()), ids(&["Darkness Energy", "Fire Energy"]));
}

#[test]
fn sfa_58_dangerous_laser_burns_and_confuses_and_blocks_noop() {
    let mut blocked = Position::vs(
        mon("Heracross", &[]),
        mon("Heracross", &[]).cond(COND_BURNED | COND_CONFUSED),
    );
    blocked.hand[0] = vec![printed("SFA 58")];
    assert!(!blocked.game().legal(play_card(printed("SFA 58"))));

    // Still playable when only Burned (adds Confused).
    let mut pos = Position::vs(mon("Heracross", &[]), mon("Heracross", &[]).cond(COND_BURNED));
    pos.hand[0] = vec![printed("SFA 58")];
    let mut g = pos.game();
    g.act(play_card(printed("SFA 58")));
    let cond = g.conditions(OPP);
    assert_ne!(cond & COND_BURNED, 0);
    assert_ne!(cond & COND_CONFUSED, 0);
}

#[test]
fn sfa_73_fezandipiti_adrena_pheromone_and_reprint_alias() {
    assert_eq!(pid("TWM", "96"), pid("SFA", "73"));

    // With Darkness Energy attached, incoming attack damage triggers a coin flip:
    // heads prevents all damage, tails takes full damage.
    let mut g = Position::vs(
        pmon("SFA 3", &["Grass Energy"]),
        pmon("SFA 73", &["Darkness Energy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.state.phase(), Phase::AwaitChance);

    let mut heads = g.fork();
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 0);

    let mut tails = g.fork();
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);

    // Without Darkness Energy attached, no coin flip occurs and damage applies directly.
    let mut plain = Position::vs(
        pmon("SFA 3", &["Grass Energy"]),
        pmon("SFA 73", &["Psychic Energy"]),
    )
    .game();
    plain.act(ATTACK_1);
    assert_ne!(plain.state.phase(), Phase::AwaitChance);
    assert_eq!(plain.damage(OPP), 10);
}

#[test]
fn sfa_73_fezandipiti_energy_feather_scales_by_attached_energy() {
    let mut one = Position::vs(
        pmon("SFA 73", &["Psychic Energy"]),
        pmon("SFA 6", &[]),
    )
    .game();
    one.act(ATTACK_0);
    assert_eq!(one.damage(OPP), 30);

    let mut three = Position::vs(
        pmon("SFA 73", &["Psychic Energy", "Darkness Energy", "Fire Energy"]),
        pmon("SFA 6", &[]),
    )
    .game();
    three.act(ATTACK_0);
    assert_eq!(three.damage(OPP), 90);
}

#[test]
fn sfa_96_earthen_vessel_discards_one_and_searches_basic_energy() {
    assert_eq!(pid("PAR", "163"), pid("SFA", "96"));
    assert_eq!(pid("PRE", "106"), pid("SFA", "96"));

    // Requires another card in hand to discard.
    let mut no_discard = Position::vs(pmon("SFA 3", &[]), pmon("SFA 3", &[]));
    no_discard.hand[0] = vec![printed("SFA 96")];
    assert!(!no_discard.game().legal(play_card(printed("SFA 96"))));

    // Requires a non-empty deck.
    let mut empty_deck = Position::vs(pmon("SFA 3", &[]), pmon("SFA 3", &[]));
    empty_deck.hand[0] = vec![printed("SFA 96"), card("Switch")];
    empty_deck.pad = Pad::Lost;
    assert!(!empty_deck.game().legal(play_card(printed("SFA 96"))));

    // Discards exactly one other hand card, then searches 0..=2 Basic Energy and reveals them.
    let mut pos = Position::vs(pmon("SFA 3", &[]), pmon("SFA 3", &[]));
    pos.hand[0] = vec![printed("SFA 96"), card("Switch")];
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Abra"]);
    pos.pad = Pad::Lost;
    let mut g = pos.game();

    g.act(play_card(printed("SFA 96")));
    assert!(!g.legal(Action::Done), "discarding one other card is mandatory");
    g.act(choose("Switch"));
    assert_eq!(
        sorted(g.discard()),
        sorted(vec![pid("SFA", "96"), id("Switch")])
    );
    assert_eq!(g.choices(), ids(&["Fire Energy", "Water Energy"]));

    // Declining all searches is legal and shuffles remaining deck.
    let mut take_zero = g.fork();
    take_zero.act(Action::Done);
    assert_eq!(take_zero.settle(), 1);
    assert!(take_zero.hand().is_empty());
    assert!(take_zero.revealed().is_empty());

    // Taking both Basic Energy reveals them into hand and shuffles remaining deck.
    let mut take_two = g.fork();
    take_two.act(choose("Fire Energy"));
    take_two.act(choose("Water Energy"));
    assert_eq!(take_two.settle(), 1);
    assert_eq!(sorted(take_two.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(
        sorted(take_two.revealed()),
        ids(&["Fire Energy", "Water Energy"])
    );
    assert_eq!(take_two.deck_len(), 1);

    // Taking the sole remaining card leaves an empty deck without emitting a shuffle chance node.
    let mut last_pos = Position::vs(pmon("SFA 3", &[]), pmon("SFA 3", &[]));
    last_pos.hand[0] = vec![printed("SFA 96"), card("Switch")];
    last_pos.deck[0] = cards(&["Fire Energy"]);
    last_pos.pad = Pad::Lost;
    let mut last = last_pos.game();
    last.act(play_card(printed("SFA 96")));
    last.act(choose("Switch"));
    last.act(choose("Fire Energy"));
    assert_eq!(last.settle(), 0);
    assert_eq!(last.hand(), ids(&["Fire Energy"]));
    assert_eq!(last.deck_len(), 0);
}
