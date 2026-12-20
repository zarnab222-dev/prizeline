//! `WHT` card behavior tests.

use crate::test_harness::*;

// Uses `crate::test_harness::*`. All test names are prefixed with `wht_<num>_`.
// `WHT-9` Accelgor can compile into `2025-wht.rs`.

#[test]
fn wht_1_sewaddle_bug_bite() {
    let mut board = empty_board();
    board[0] = pmon("WHT 1", &["Grass Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]); // Jellicent ex, 270 HP, neutral to Grass
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn wht_2_swadloon_healing_leaves_requires_damaged_active_and_is_once_per_turn() {
    // Undamaged Active: Healing Leaves is not legal.
    let mut clean = empty_board();
    clean[0] = pmon("WHT 2", &["Grass Energy", "Psychic Energy"]).under_printings(["WHT 1"]);
    clean[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let cg = Position::on(clean).game();
    assert!(!cg.legal(ability(0)));

    // Damaged Active: heals 20 once per turn per copy; Bug Buzz hits for 40.
    let mut board = empty_board();
    board[0] = pmon("WHT 2", &["Grass Energy", "Psychic Energy"])
        .under_printings(["WHT 1"])
        .dmg(50);
    board[OWN_BENCH] = pmon("WHT 2", &[]).under_printings(["WHT 1"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ability(0));
    assert_eq!(g.damage(0), 30);
    assert!(!g.legal(ability(0)));

    // Second Swadloon copy has its own per-turn use.
    g.act(ability(OWN_BENCH));
    assert_eq!(g.damage(0), 10);

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn wht_3_leavanny_healing_wrapping_and_x_scissor() {
    // Healing Wrapping heals 100 from own Basics only, not Evolutions or opponent Basics.
    let mut board = empty_board();
    board[0] = pmon("WHT 3", &["Grass Energy", "Psychic Energy"])
        .under_printings(["WHT 2", "WHT 1"])
        .dmg(100);
    board[OWN_BENCH] = pmon("WHT 1", &[]).dmg(40); // Basic
    board[OWN_BENCH + 1] = pmon("WHT 2", &[]).under_printings(["WHT 1"]).dmg(60); // Stage 1
    board[OWN_BENCH + 2] = pmon("WHT 20", &[]).dmg(130); // Basic ex
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]).dmg(100);
    board[OPP_BENCH] = pmon("WHT 1", &[]).dmg(40);
    let mut g = Position::on(board).game();

    let mut heal = g.fork();
    heal.act(ATTACK_0);
    assert_eq!(heal.damage(0), 100);
    assert_eq!(heal.damage(OWN_BENCH), 0);
    assert_eq!(heal.damage(OWN_BENCH + 1), 60);
    assert_eq!(heal.damage(OWN_BENCH + 2), 30);
    assert_eq!(heal.damage(OPP), 100);
    assert_eq!(heal.damage(OPP_BENCH), 40);

    // X-Scissor: 130 on heads, 90 on tails.
    let mut heads = g.fork();
    heads.act(ATTACK_1);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 230);

    g.act(ATTACK_1);
    g.flip(false);
    assert_eq!(g.damage(OPP), 190);
}

#[test]
fn wht_4_cottonee_absorb_deals_10_and_heals_10() {
    let mut board = empty_board();
    board[0] = pmon("WHT 4", &["Grass Energy"]).dmg(30);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn wht_6_deerling_rear_kick() {
    let mut board = empty_board();
    board[0] = pmon("WHT 6", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn wht_7_sawsbuck_push_down_opponent_chooses_switch_and_solar_beam() {
    let mut board = empty_board();
    board[0] = pmon("WHT 7", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
        .under_printings(["WHT 6"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    board[OPP_BENCH] = pmon("WHT 11", &[]);
    board[OPP_BENCH + 1] = pmon("WHT 14", &[]);
    let mut g = Position::on(board).game();

    let mut push = g.fork();
    push.act(ATTACK_0);
    assert_eq!(push.damage(OPP), 50);
    assert_eq!(push.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    push.act_p1(target(OPP_BENCH + 1));
    assert_eq!(push.slot_def(OPP), Some(pid("WHT", "14")));
    assert_eq!(push.slot_def(OPP_BENCH + 1), Some(pid("WHT", "45")));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
}

// wht_9_accelgor_acid_spray deferred until WHT-8 Shelmet lands.

#[test]
fn wht_11_tepig_attacks() {
    let mut board = empty_board();
    board[0] = pmon("WHT 11", &["Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    let mut first = g.fork();
    first.act(ATTACK_0);
    assert_eq!(first.damage(OPP), 10);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn wht_12_pignite_attacks() {
    let mut board = empty_board();
    board[0] = pmon("WHT 12", &["Fire Energy", "Fire Energy", "Psychic Energy"])
        .under_printings(["WHT 11"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    let mut first = g.fork();
    first.act(ATTACK_0);
    assert_eq!(first.damage(OPP), 30);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 80);
}

#[test]
fn wht_13_emboar_inferno_fandango_unlimited_and_heat_crash() {
    let mut board = empty_board();
    board[0] = pmon("WHT 13", &[]).under_printings(["WHT 12", "WHT 11"]);
    board[OWN_BENCH] = pmon("WHT 20", &[]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Fire Energy", "Fire Energy", "Fire Energy"]);
    let mut g = pos.game();

    // Attach three Fire Energy from hand to Active and one to Bench in the same turn.
    for _ in 0..3 {
        assert!(g.legal(ability(0)));
        g.act(ability(0));
        g.act(choose("Fire Energy"));
        g.act(target(0));
    }
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(0).len(), 3);
    assert_eq!(g.energy(OWN_BENCH).len(), 1);
    assert!(!g.legal(ability(0)));

    let mut atk_board = empty_board();
    atk_board[0] = pmon("WHT 13", &["Fire Energy", "Fire Energy", "Fire Energy", "Psychic Energy"])
        .under_printings(["WHT 12", "WHT 11"]);
    atk_board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut ag = Position::on(atk_board).game();
    ag.act(ATTACK_0);
    assert_eq!(ag.damage(OPP), 120);
}

#[test]
fn wht_14_pansear_collect_and_scratch() {
    let mut board = empty_board();
    board[0] = pmon("WHT 14", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();

    let mut collect = g.fork();
    collect.act(ATTACK_0);
    assert_eq!(collect.hand().len(), 1);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn wht_15_simisear_gentle_slap() {
    let mut board = empty_board();
    board[0] = pmon("WHT 15", &["Psychic Energy", "Psychic Energy"]).under_printings(["WHT 14"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn wht_17_lampent_fire_blast_discards_one_energy() {
    let mut board = empty_board();
    board[0] = pmon("WHT 17", &["Fire Energy", "Water Energy"]).under_printings(["PBL 36"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.choices(), ids(&["Fire Energy", "Water Energy"]));
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.energy(0), ids(&["Fire Energy"]));
    assert_eq!(g.discard(), ids(&["Water Energy"]));
}

#[test]
fn wht_18_chandelure_incendiary_pillar_threshold_and_burn_it_all_up() {
    // 9 Basic Fire Energy in discard -> 50 damage.
    let mut below = empty_board();
    below[0] = pmon("WHT 18", &["Fire Energy", "Fire Energy"])
        .under_printings(["WHT 17", "PBL 36"]);
    below[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut bpos = Position::on(below);
    bpos.discard[0] = cards(&["Fire Energy"; 9]);
    let mut bg = bpos.game();
    bg.act(ATTACK_0);
    assert_eq!(bg.damage(OPP), 50);

    // 10 Basic Fire Energy in discard -> 150 damage; Burn It All Up discards all Energy.
    let mut at = empty_board();
    at[0] = pmon("WHT 18", &["Fire Energy", "Fire Energy", "Water Energy"])
        .under_printings(["WHT 17", "PBL 36"]);
    at[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut apos = Position::on(at);
    apos.discard[0] = cards(&["Fire Energy"; 10]);
    let mut ag = apos.game();

    let mut pillar = ag.fork();
    pillar.act(ATTACK_0);
    assert_eq!(pillar.damage(OPP), 150);

    ag.act(ATTACK_1);
    assert_eq!(ag.damage(OPP), 180);
    assert!(ag.energy(0).is_empty());
    assert_eq!(ag.discard().len(), 13);
}

#[test]
fn wht_19_heatmor_licking_catch_filters_and_respects_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("WHT 19", &["Fire Energy", "Fire Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![
        printed("WHT 11"), // Fire Basic
        printed("WHT 18"), // Fire Stage 2
        card("Fire Energy"),
        printed("WHT 21"), // Water Basic (excluded)
        card("Water Energy"), // excluded
    ];
    let mut g = pos.game();

    let mut claws = g.fork();
    claws.act(ATTACK_1);
    assert_eq!(claws.damage(OPP), 60);

    g.act(ATTACK_0);
    assert_eq!(
        g.choices(),
        sorted(vec![pid("WHT", "11"), pid("WHT", "18"), id("Fire Energy")])
    );
    g.act(choose_def(pid("WHT", "11")));
    g.act(choose_def(pid("WHT", "18")));
    g.act(choose("Fire Energy"));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("WHT", "11"), pid("WHT", "18"), id("Fire Energy")])
    );

    // Empty deck: no search or shuffle.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("WHT 19", &["Fire Energy"]);
        b[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn wht_20_reshiram_ex_slash_and_blazing_burst_scales_by_opp_prizes_taken() {
    let mut board = empty_board();
    board[0] = pmon("WHT 20", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut pos = Position::on(board);
    // Opponent has 4 Prizes remaining (2 taken) -> 130 + 2 * 50 = 230.
    pos.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g = pos.game();

    let mut slash = g.fork();
    slash.act(ATTACK_0);
    assert_eq!(slash.damage(OPP), 50);
    assert_eq!(slash.energy(0).len(), 3);

    g.act(ATTACK_1);
    // Compendium 2002: Energy discard is declared before damage resolves.
    assert_eq!(g.damage(OPP), 0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.damage(OPP), 230);
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Fire Energy"]));

    // Survival flip (ASC/116 Mega Hawlucha ex) must occur AFTER Energy declaration.
    let mut surv = Position::vs(
        pmon("WHT 20", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        pmon("ASC 116", &[]),
    );
    surv.prizes[1] = cards(&["Psychic Energy"; 3]); // 3 taken -> 280 dmg >= 250 HP
    let mut sg = surv.game();
    sg.act(ATTACK_1);
    assert_eq!(sg.view().prompt_kind, PromptKind::VmChooseCardDef);
    sg.act(choose("Psychic Energy"));
    sg.flip(true);
    assert_eq!(sg.damage(OPP), 240);
    assert_eq!(sg.energy(0), ids(&["Fire Energy", "Fire Energy"]));
}

#[test]
fn wht_21_oshawott_attacks() {
    let mut board = empty_board();
    board[0] = pmon("WHT 21", &["Water Energy", "Water Energy"]);
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    let mut first = g.fork();
    first.act(ATTACK_0);
    assert_eq!(first.damage(OPP), 10);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn wht_22_dewott_energized_shell_counts_energy_units() {
    let mut board = empty_board();
    board[0] = pmon("WHT 22", &["Water Energy", "Ignition Energy"]).under_printings(["WHT 21"]); // 1 + 3 = 4 units on Stage 1
    board[OPP] = pmon("WHT 45", &[]).under_printings(["WHT 44"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn wht_23_samurott_switches_self_then_opponent_chooses_and_scales_damage() {
    let mut b = empty_board();
    b[0] = pmon("WHT 23", &["Water Energy", "Psychic Energy"])
        .under_printings(["WHT 22", "WHT 21"]);
    b[OWN_BENCH] = pmon("WHT 24", &[]);
    b[OPP] = pmon("WHT 31", &[]);
    b[OPP_BENCH] = pmon("WHT 33", &[]);
    b[OPP_BENCH + 1] = pmon("WHT 36", &[]);
    let mut g = Position::on(b).game();
    g.act(ability(0));
    assert_eq!(g.state.chooser(), Seat::P0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(0), Some(pid("WHT", "24")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("WHT", "23")));
    assert_eq!(g.slot_def(OPP), Some(pid("WHT", "36")));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(pid("WHT", "31")));
    assert!(!g.legal(ability(OWN_BENCH)));

    let mut dmg = Position::vs(
        pmon("WHT 23", &["Water Energy", "Psychic Energy"]).under_printings(["WHT 22", "WHT 21"]),
        pmon("WHT 30", &[]), // 210 HP, neutral to Water
    )
    .game();
    dmg.act(ATTACK_0);
    // 30 + 2 * 50 = 130.
    assert_eq!(dmg.damage(OPP), 130);
}

#[test]
fn wht_23_samurott_switches_self_even_when_opp_has_no_bench() {
    let mut b = empty_board();
    b[0] = pmon("WHT 23", &[]).under_printings(["WHT 22", "WHT 21"]);
    b[OWN_BENCH] = pmon("WHT 24", &[]);
    b[OPP] = pmon("WHT 31", &[]);
    let mut g = Position::on(b).game();
    g.act(ability(0));
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("WHT", "24")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("WHT", "23")));
    assert_eq!(g.slot_def(OPP), Some(pid("WHT", "31")));
}

#[test]
fn wht_24_basculin_bared_fangs_requires_damaged_opp_active() {
    let mut clean = Position::vs(pmon("WHT 24", &["Water Energy"]), pmon("WHT 30", &[])).game();
    clean.act(ATTACK_1);
    assert_eq!(clean.damage(OPP), 0);

    let mut damaged = Position::vs(
        pmon("WHT 24", &["Water Energy"]),
        pmon("WHT 30", &[]).dmg(10),
    )
    .game();
    damaged.act(ATTACK_1);
    assert_eq!(damaged.damage(OPP), 60);
}

#[test]
fn wht_27_vanillite_ice_edge_flips_for_single_hit() {
    let mut h = Position::vs(
        pmon("WHT 27", &["Water Energy", "Psychic Energy"]),
        pmon("WHT 31", &[]),
    )
    .game();
    let mut t = h.fork();
    h.act(ATTACK_1);
    h.flip(true);
    assert_eq!(h.damage(OPP), 40);

    t.act(ATTACK_1);
    t.flip(false);
    assert_eq!(t.damage(OPP), 20);
}

#[test]
fn wht_28_vanillish_ice_beam_paralyzes_only_on_heads() {
    let mut h = Position::vs(
        pmon("WHT 28", &["Water Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 27"]),
        pmon("WHT 30", &[]),
    )
    .game();
    let mut t = h.fork();
    h.act(ATTACK_1);
    h.flip(true);
    assert_eq!(h.damage(OPP), 50);
    assert_eq!(h.conditions(OPP), COND_PARALYZED);

    t.act(ATTACK_1);
    t.flip(false);
    assert_eq!(t.damage(OPP), 50);
    assert_eq!(t.conditions(OPP), 0);
}

#[test]
fn wht_29_vanilluxe_double_freeze_checks_all_coin_outcomes() {
    let base = Position::vs(
        pmon("WHT 29", &["Water Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 28", "WHT 27"]),
        pmon("WHT 30", &[]),
    )
    .game();

    for (c1, c2, exp_dmg, exp_cond) in [
        (true, true, 180, COND_PARALYZED),
        (true, false, 90, COND_PARALYZED),
        (false, true, 90, COND_PARALYZED),
        (false, false, 0, 0),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_1);
        g.flip(c1);
        g.flip(c2);
        assert_eq!(g.damage(OPP), exp_dmg);
        assert_eq!(g.conditions(OPP), exp_cond);
    }
}

#[test]
fn wht_30_keldeo_ex_gale_thrust_and_sonic_edge() {
    let mut stay = Position::vs(
        pmon("WHT 30", &["Water Energy", "Psychic Energy"]),
        pmon("WHT 31", &[]),
    )
    .game();
    stay.act(ATTACK_0);
    assert_eq!(stay.damage(OPP), 30);

    let mut b = empty_board();
    b[0] = pmon("WHT 24", &["Water Energy"]);
    b[OWN_BENCH] = pmon("WHT 30", &["Water Energy", "Psychic Energy"]);
    b[OPP] = pmon("WHT 30", &[]); // 210 HP, neutral to Water
    let mut g2 = Position::on(b).game();
    g2.act(retreat(OWN_BENCH));
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 120);

    // Sonic Edge ignores ReduceDamageTakenHost on defender.
    let mut pierce = Position::vs(
        pmon("WHT 30", &["Water Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("WHT 30", &[]), // 210 HP, neutral to Water
    );
    pierce.effects.push(effect(EffectKind::ReduceDamageTakenHost, Seat::P1, Some(OPP), 40));
    let mut pg = pierce.game();
    pg.act(ATTACK_1);
    assert_eq!(pg.damage(OPP), 120);
}

#[test]
fn wht_32_zebstrika_electrobullet_snipes_bench_without_wr() {
    let mut b = empty_board();
    b[0] = pmon("WHT 32", &["Lightning Energy", "Lightning Energy", "Psychic Energy"])
        .under_printings(["WHT 31"]);
    b[OPP] = pmon("WHT 30", &[]);
    b[OPP_BENCH] = pmon("WHT 24", &[]); // Water weak to Lightning, must take 30 (no W/R on Bench).
    let mut g = Position::on(b).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 200);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 30);
}

#[test]
fn wht_33_joltik_surprise_attack_flips_coin() {
    let mut h = Position::vs(pmon("WHT 33", &["Lightning Energy"]), pmon("WHT 31", &[])).game();
    let mut t = h.fork();
    h.act(ATTACK_0);
    h.flip(true);
    assert_eq!(h.damage(OPP), 30);

    t.act(ATTACK_0);
    t.flip(false);
    assert_eq!(t.damage(OPP), 0);
}

#[test]
fn wht_34_galvantula_discharge_discards_only_lightning_providing_energy() {
    let mut g = Position::vs(
        pmon("WHT 34", &["Lightning Energy", "Lightning Energy", "Psychic Energy"])
            .under_printings(["WHT 33"]),
        pmon("WHT 30", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.energy(0), vec![id("Psychic Energy")]);
    assert_eq!(g.discard(), vec![id("Lightning Energy"), id("Lightning Energy")]);
    // 2 * 50 = 100, doubled to 200 vs Water-weak Keldeo ex.
    assert_eq!(g.damage(OPP), 200);

    // Modifiers on discarded Lightning-providing Energy (PBL/84 +20) apply before discard (Compendium 521/2002).
    let mut boosted = Position::vs(
        slot_card(printed("WHT 34"), Box::leak(vec![printed("PBL 84")].into_boxed_slice()))
            .under_printings(["WHT 33"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    boosted.act(ATTACK_0);
    assert_eq!(boosted.damage(OPP), 70);
    assert!(boosted.energy(0).is_empty());
}

#[test]
fn wht_35_stunfisk_muddy_bolt_checks_fighting_energy() {
    let mut no_f = Position::vs(pmon("WHT 35", &["Lightning Energy"]), pmon("WHT 31", &[])).game();
    no_f.act(ATTACK_0);
    assert_eq!(no_f.damage(OPP), 20);

    let mut with_f = Position::vs(pmon("WHT 35", &["Fighting Energy"]), pmon("WHT 31", &[])).game();
    with_f.act(ATTACK_0);
    // Fighting Energy triggers +20 (40 total); Blitzle is weak to Fighting, not Lightning.
    assert_eq!(with_f.damage(OPP), 40);
}

#[test]
fn wht_37_swoobat_happy_return_bounces_bench_and_attachments() {
    let mut b = empty_board();
    b[0] = pmon("WHT 37", &["Psychic Energy"]).under_printings(["WHT 36"]);
    b[OWN_BENCH] = pmon("WHT 36", &["Lightning Energy"]);
    b[OPP] = pmon("WHT 31", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(OWN_BENCH), None);
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("WHT", "36"), id("Lightning Energy")])
    );
}

#[test]
fn wht_38_sigilyph_reflect_and_telekinesis_ignore_wr_only() {
    let mut b = empty_board();
    b[0] = pmon("WHT 38", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    b[OPP] = pmon("WHT 35", &[]); // Lightning weak to Fighting.
    b[OPP_BENCH] = pmon("WHT 31", &[]);
    let mut pos = Position::on(b);
    pos.effects.push(effect(EffectKind::ReduceDamageTakenHost, Seat::P1, Some(OPP), 40));
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.act(target(OPP));
    // Telekinesis respects protective effects (70 - 40 = 30), ignores W/R.
    assert_eq!(g.damage(OPP), 30);

    // Reflect applies ReduceDamageTakenHost(40) for opponent's next turn.
    let mut r = Position::vs(pmon("WHT 38", &["Psychic Energy"]), pmon("WHT 31", &[])).game();
    r.act(ATTACK_0);
    assert!(
        r.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 40)
    );
}

#[test]
fn wht_39_yamask_focused_wish_flips_for_single_hit() {
    let mut h = Position::vs(
        pmon("WHT 39", &["Psychic Energy", "Psychic Energy"]),
        pmon("WHT 31", &[]),
    )
    .game();
    let mut t = h.fork();
    h.act(ATTACK_0);
    h.flip(true);
    assert_eq!(h.damage(OPP), 40);

    t.act(ATTACK_0);
    t.flip(false);
    assert_eq!(t.damage(OPP), 20);
}

// Uses `crate::test_harness::*`. All test names prefixed with `wht_<num>_`.

#[test]
fn wht_49_sawk_rising_chop_requires_ex_and_ignores_wr() {
    // Non-ex opponent: Rising Chop does nothing; Elbow Strike deals 30.
    let pos_non_ex = Position::vs(
        pmon("WHT 49", &["Fighting Energy"]),
        pmon("WHT 63", &[]), // Vullaby (70 HP, Fighting resist)
    );
    let mut g = pos_non_ex.game();
    let mut elbow = g.fork();
    elbow.act(ATTACK_0);
    assert_eq!(elbow.damage(OPP), 0); // 30 - 30 resistance = 0
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 0); // non-ex target -> does nothing

    // Active ex with Fighting Weakness (Fezandipiti ex): ignores W/R -> flat 90.
    let pos_ex = Position::vs(
        pmon("WHT 49", &["Fighting Energy"]),
        mon("Fezandipiti ex", &[]), // Darkness ex, weak to Fighting
    );
    let mut gx = pos_ex.game();
    gx.act(ATTACK_1);
    assert_eq!(gx.damage(OPP), 90);
}

#[test]
fn wht_52_53_mienfoo_and_mienshao_smash_uppercut_ignores_resistance_keeps_weakness() {
    // Mienfoo evolves into Mienshao and Kick deals 20.
    let mut pos = Position::vs(
        pmon("WHT 52", &["Fighting Energy", "Fighting Energy"]),
        pmon("WHT 64", &[]).under_printings(["WHT 63"]), // Mandibuzz (110 HP, Fighting resist)
    );
    pos.hand[0] = vec![printed("WHT 53")];
    let mut g = pos.game();
    let mut kick = g.fork();
    kick.act(ATTACK_0);
    assert_eq!(kick.damage(OPP), 0); // 20 - 30 resist

    g.act(Action::Evolve { def_id: pid("WHT", "53"), slot: 0 });
    assert_eq!(g.slot_def(0), Some(pid("WHT", "53")));
    let mut sweep = g.fork();
    sweep.act(ATTACK_0);
    assert_eq!(sweep.damage(OPP), 10); // 40 - 30 resist
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 80); // ignores Resistance

    // Weakness still applies on Smash Uppercut.
    let mut g_weak = Position::vs(
        pmon("WHT 53", &["Fighting Energy", "Fighting Energy"]).under_printings(["WHT 52"]),
        mon("Fezandipiti ex", &[]), // weak to Fighting
    )
    .game();
    g_weak.act(ATTACK_1);
    assert_eq!(g_weak.damage(OPP), 160);
}

#[test]
fn wht_54_terrakion_retaliate_boosts_after_opp_attack_ko() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let base_pos = Position::vs(
        pmon("WHT 54", &["Fighting Energy", "Fighting Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    let mut g = base_pos.game();
    let mut land = g.fork();
    land.act(ATTACK_1);
    assert_eq!(land.damage(OPP), 100);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);

    // KO by attack damage during opponent's last turn: 50 + 80 = 130.
    let mut ko_pos = Position::vs(
        pmon("WHT 54", &["Fighting Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    ko_pos.flags[0] = KO;
    ko_pos.history.ko_by_attack[0] = true;
    let mut gk = ko_pos.game();
    gk.act(ATTACK_0);
    assert_eq!(gk.damage(OPP), 130);

    // Non-attack KO (e.g. Poison/Checkup): stays at 50.
    let mut non_atk = Position::vs(
        pmon("WHT 54", &["Fighting Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    non_atk.flags[0] = KO;
    non_atk.history.ko_by_attack[0] = false;
    let mut gn = non_atk.game();
    gn.act(ATTACK_0);
    assert_eq!(gn.damage(OPP), 50);
}

#[test]
fn wht_55_purrloin_invite_evil_searches_darkness_only_and_handles_empty_deck() {
    let mut pos = Position::vs(pmon("WHT 55", &["Darkness Energy"]), pmon("DLR 11", &[]).under_printings(["DLR 10"]));
    pos.deck[0] = vec![
        printed("WHT 55"),
        printed("WHT 57"),
        printed("WHT 59"),
        printed("WHT 52"), // Fighting: must not be offered
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    let offered = g.choices();
    assert!(offered.contains(&pid("WHT", "55")));
    assert!(offered.contains(&pid("WHT", "57")));
    assert!(offered.contains(&pid("WHT", "59")));
    assert!(!offered.contains(&pid("WHT", "52")));
    g.act(choose_def(pid("WHT", "55")));
    g.act(choose_def(pid("WHT", "57")));
    g.act(choose_def(pid("WHT", "59")));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("WHT", "55"), pid("WHT", "57"), pid("WHT", "59")])
    );

    // Empty deck: attack ends cleanly without shuffling.
    let mut empty = Position::vs(pmon("WHT 55", &["Darkness Energy"]), pmon("DLR 11", &[]).under_printings(["DLR 10"]));
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn wht_56_liepard_knock_off_deals_50_and_discards_random_opp_card() {
    let mut pos = Position::vs(
        pmon("WHT 56", &["Darkness Energy"]).under_printings(["WHT 55"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    pos.hand[1] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.state.player_view(&g.spec, Seat::P0).opp_hand_len, 2); // 2 - 1 discarded + 1 turn-start draw
    assert_eq!(g.opp_view().own_discard.len(), 1);

    // Empty opposing hand: still deals 50 without waiting on a chance node.
    let empty = Position::vs(
        pmon("WHT 56", &["Darkness Energy"]).under_printings(["WHT 55"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.damage(OPP), 50);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn wht_57_58_scraggy_and_scrafty_ruffians_attack_flips_per_darkness_mon() {
    let mut board = empty_board();
    board[0] = pmon("WHT 58", &["Darkness Energy", "Darkness Energy"]).under_printings(["WHT 57"]);
    board[OWN_BENCH] = pmon("WHT 57", &[]); // Darkness #2
    board[OWN_BENCH + 1] = pmon("WHT 55", &[]); // Darkness #3
    board[OWN_BENCH + 2] = pmon("WHT 52", &[]); // Fighting: ignored
    board[OPP] = pmon("DLR 11", &[]).under_printings(["DLR 10"]); // 340 HP neutral to Darkness
    let pos = Position::on(board);

    let mut all_heads = pos.game();
    all_heads.act(ATTACK_0);
    all_heads.resolve(&[HEADS, HEADS, HEADS]);
    assert_eq!(all_heads.damage(OPP), 180);

    let mut mixed = pos.game();
    mixed.act(ATTACK_0);
    mixed.resolve(&[HEADS, TAILS, HEADS]);
    assert_eq!(mixed.damage(OPP), 120);

    let mut all_tails = pos.game();
    all_tails.act(ATTACK_0);
    all_tails.resolve(&[TAILS, TAILS, TAILS]);
    assert_eq!(all_tails.damage(OPP), 0);

    // Scraggy plain attacks.
    let mut sc = Position::vs(
        pmon("WHT 57", &["Darkness Energy", "Darkness Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut a0 = sc.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);
    sc.act(ATTACK_1);
    assert_eq!(sc.damage(OPP), 30);
}

#[test]
fn wht_59_60_trubbish_and_garbodor_gunk_shot_poisons() {
    let mut tr = Position::vs(
        pmon("WHT 59", &["Darkness Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut drool = tr.fork();
    drool.act(ATTACK_0);
    assert_eq!(drool.damage(OPP), 10);
    tr.act(ATTACK_1);
    assert_eq!(tr.damage(OPP), 20);

    let mut ga = Position::vs(
        pmon("WHT 60", &["Darkness Energy", "Darkness Energy", "Psychic Energy"])
            .under_printings(["WHT 59"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut gas = ga.fork();
    gas.act(ATTACK_0);
    assert_eq!(gas.damage(OPP), 40);
    assert_eq!(gas.conditions(OPP), 0);
    ga.act(ATTACK_1);
    assert_eq!(ga.damage(OPP), 130); // 120 + 10 Poison Checkup
    assert_ne!(ga.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn wht_61_zorua_take_down_deals_30_and_10_recoil() {
    let mut g = Position::vs(pmon("WHT 61", &["Darkness Energy"]), pmon("DLR 11", &[]).under_printings(["DLR 10"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn wht_62_zoroark_mind_jack_and_foul_play() {
    let mut board = empty_board();
    board[0] = pmon("WHT 62", &["Darkness Energy", "Psychic Energy", "Psychic Energy"])
        .under_printings(["WHT 61"]);
    board[OPP] = pmon("WHT 60", &[]).under_printings(["WHT 59"]); // Garbodor: Suffocating Gas 40 / Gunk Shot 120 + Poison
    board[OPP_BENCH] = pmon("WHT 52", &[]);
    board[OPP_BENCH + 1] = pmon("WHT 55", &[]);
    let g0 = Position::on(board).game();

    let mut mj = g0.fork();
    mj.act(ATTACK_0);
    assert_eq!(mj.damage(OPP), 60); // 2 opposing Bench * 30

    let mut fp = g0.fork();
    fp.act(ATTACK_1);
    fp.act(count(1)); // choose Gunk Shot (attack slot 1)
    assert_eq!(fp.damage(OPP), 130); // 120 + 10 Poison Checkup
    assert_ne!(fp.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn wht_63_64_vullaby_and_mandibuzz_look_for_prey_gates_and_forces_70hp_basic() {
    let mut vu = Position::vs(pmon("WHT 63", &["Psychic Energy"]), pmon("DLR 11", &[]).under_printings(["DLR 10"])).game();
    vu.act(ATTACK_0);
    assert_eq!(vu.damage(OPP), 10);

    // Matching 70 HP Basic in opponent hand: revealed and forced onto opposing Bench.
    let mut pos = Position::vs(
        pmon("WHT 64", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 63"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    pos.hand[1] = vec![printed("WHT 57"), printed("WHT 65")]; // Scraggy 70 HP (eligible), Deino 80 HP (too high)
    let mut g = pos.game();
    g.act(ability(0));
    assert_eq!(g.choices(), vec![pid("WHT", "57")]);
    g.act(choose_def(pid("WHT", "57")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("WHT", "57")));
    // Cutting Wind deals 90.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);

    // Empty opposing hand: Ability cannot be activated.
    let no_hand = Position::vs(
        pmon("WHT 64", &[]).under_printings(["WHT 63"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    assert!(!no_hand.legal(ability(0)));

    // Full opposing Bench: Ability cannot be activated.
    let mut full = Position::vs(
        pmon("WHT 64", &[]).under_printings(["WHT 63"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    full.hand[1] = vec![printed("WHT 57")];
    for i in 0..5 {
        full.board[OPP_BENCH + i] = pmon("WHT 52", &[]);
    }
    let gf = full.game();
    assert!(!gf.legal(ability(0)));

    // Non-matching opposing hand: still reveals hand and resolves via Done.
    let mut miss = Position::vs(
        pmon("WHT 64", &[]).under_printings(["WHT 63"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    );
    miss.hand[1] = vec![printed("WHT 65")]; // 80 HP > 70 HP cap
    let mut gm = miss.game();
    gm.act(ability(0));
    assert_eq!(gm.choices(), vec![]);
    gm.act(Action::Done);
    assert_eq!(gm.slot_def(OPP_BENCH), None);
}

#[test]
fn wht_65_66_deino_and_zweilous_coin_flip_attacks() {
    let de = Position::vs(
        pmon("WHT 65", &["Darkness Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut fang = de.fork();
    fang.act(ATTACK_1);
    assert_eq!(fang.damage(OPP), 50);

    let mut slam_h = de.fork();
    slam_h.act(ATTACK_0);
    slam_h.resolve(&[HEADS]);
    assert_eq!(slam_h.damage(OPP), 20);
    assert_ne!(slam_h.conditions(OPP) & COND_PARALYZED, 0);

    let mut slam_t = de.fork();
    slam_t.act(ATTACK_0);
    slam_t.resolve(&[TAILS]);
    assert_eq!(slam_t.damage(OPP), 20);
    assert_eq!(slam_t.conditions(OPP), 0);

    let zw = Position::vs(
        pmon("WHT 66", &["Darkness Energy", "Darkness Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 65"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut pbf = zw.fork();
    pbf.act(ATTACK_1);
    assert_eq!(pbf.damage(OPP), 100);
    for (coins, dmg) in [
        ([HEADS, HEADS], 80),
        ([HEADS, TAILS], 40),
        ([TAILS, HEADS], 40),
        ([TAILS, TAILS], 0),
    ] {
        let mut f = zw.fork();
        f.act(ATTACK_0);
        f.resolve(&coins);
        assert_eq!(f.damage(OPP), dmg);
    }
}

#[test]
fn wht_68_ferroseed_zzzt_and_metal_claw() {
    let g = Position::vs(
        pmon("WHT 68", &["Metal Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under_printings(["DLR 10"]),
    )
    .game();
    let mut a0 = g.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);
    let mut a1 = g.fork();
    a1.act(ATTACK_1);
    assert_eq!(a1.damage(OPP), 40);
}

// WHT/69 Ferrothorn can compile into `2025-wht.rs`.

#[test]
fn wht_69_ferrothorn_power_whip_active_wr_vs_bench_and_metal_claw() {
    // 1 Metal Energy attached -> 20 base. Active Comfey (weak Metal) takes 40; Benched Comfey takes 20.
    let mut board = empty_board();
    board[0] = pmon("WHT 69", &["Metal Energy"]).under_printings(["WHT 68"]);
    board[OPP] = pmon("SCR 63", &[]); // Comfey, 70 HP, weak Metal
    board[OPP_BENCH] = pmon("SCR 63", &[]);
    let mut g = Position::on(board).game();

    let mut active_hit = g.fork();
    active_hit.act(ATTACK_0);
    assert_eq!(active_hit.slot_choices(), vec![OPP, OPP_BENCH]);
    active_hit.act(target(OPP));
    assert_eq!(active_hit.damage(OPP), 40);

    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);

    // 4 Energy units attached -> Power Whip deals 80 to neutral Archaludon ex; Metal Claw deals 130.
    let mut b2 = empty_board();
    b2[0] = pmon(
        "WHT 69",
        &["Metal Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"],
    )
    .under_printings(["WHT 68"]);
    b2[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]); // Archaludon ex, 300 HP, neutral to Metal
    let mut g2 = Position::on(b2).game();

    let mut whip = g2.fork();
    whip.act(ATTACK_0);
    whip.act(target(OPP));
    assert_eq!(whip.damage(OPP), 80);

    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 130);
}

#[test]
fn wht_70_durant_bite_together_bonus_with_bench_durant_and_vise_grip() {
    let mut solo_board = empty_board();
    solo_board[0] = pmon("WHT 70", &["Metal Energy", "Psychic Energy"]);
    solo_board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]); // Archaludon ex, 300 HP, neutral
    let mut solo = Position::on(solo_board).game();

    let mut bite_solo = solo.fork();
    bite_solo.act(ATTACK_0);
    assert_eq!(bite_solo.damage(OPP), 20);

    solo.act(ATTACK_1);
    assert_eq!(solo.damage(OPP), 50);

    let mut pair_board = empty_board();
    pair_board[0] = pmon("WHT 70", &["Metal Energy"]);
    pair_board[OWN_BENCH] = pmon("WHT 70", &[]);
    pair_board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut pair = Position::on(pair_board).game();
    pair.act(ATTACK_0);
    assert_eq!(pair.damage(OPP), 40);
}

#[test]
fn wht_71_druddigon_shred_ignores_defender_effects_and_ambush_flips() {
    let mut board = empty_board();
    board[0] = pmon("WHT 71", &["Fire Energy", "Water Energy", "Psychic Energy"]);
    board[OPP] = pmon("WHT 77", &[]); // Bouffalant ex: Bouffer reduces attack damage by 30
    let mut g = Position::on(board).game();

    let mut shred = g.fork();
    shred.act(ATTACK_0);
    // Ignores Bouffer (-30), so full 40 lands.
    assert_eq!(shred.damage(OPP), 40);

    let mut ambush_heads = g.fork();
    ambush_heads.act(ATTACK_1);
    ambush_heads.flip(true);
    // 90 + 60 = 150, reduced by Bouffer (-30) -> 120.
    assert_eq!(ambush_heads.damage(OPP), 120);

    g.act(ATTACK_1);
    g.flip(false);
    // 90, reduced by Bouffer (-30) -> 60.
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn wht_72_patrat_procurement_searches_item_and_handles_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("WHT 72", &["Psychic Energy"]);
    board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Ultra Ball", "Psychic Energy"]);
    let mut g = pos.game();

    let mut gnaw = g.fork();
    gnaw.act(ATTACK_1);
    assert_eq!(gnaw.damage(OPP), 10);

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Ultra Ball")]);
    g.act(choose("Ultra Ball"));
    g.settle();
    assert!(g.hand().contains(&id("Ultra Ball")));
    assert!(g.revealed().contains(&id("Ultra Ball")));

    // Empty deck: attack succeeds without searching or shuffling.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("WHT 72", &["Psychic Energy"]);
        b[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn wht_74_lillipup_play_rough_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("WHT 74", &["Psychic Energy"]);
    board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn wht_75_herdier_roar_opponent_chooses_switch_and_lunge_out() {
    let mut board = empty_board();
    board[0] = pmon("WHT 75", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
        .under_printings(["WHT 74"]);
    board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    board[OPP_BENCH] = pmon("SCR 63", &[]);
    board[OPP_BENCH + 1] = pmon("WHT 77", &[]);
    let mut g = Position::on(board).game();

    let mut roar = g.fork();
    roar.act(ATTACK_0);
    assert_eq!(roar.state.chooser(), Seat::P1);
    assert_eq!(roar.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    roar.act_p1(target(OPP_BENCH + 1));
    assert_eq!(roar.slot_def(OPP), Some(pid("WHT", "77")));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 70);

    // No opponent bench: Roar is a clean no-op.
    let mut no_bench = Position::vs(
        pmon("WHT 75", &["Psychic Energy"]).under_printings(["WHT 74"]),
        pmon("SSP 130", &[]).under_printings(["SCR 106"]),
    )
    .game();
    no_bench.act(ATTACK_0);
    assert_eq!(no_bench.slot_def(OPP), Some(pid("SSP", "130")));
}

#[test]
fn wht_76_stoutland_odor_sleuth_three_flips_and_special_fang() {
    let mut board = empty_board();
    board[0] = pmon("WHT 76", &["Psychic Energy", "Psychic Energy"])
        .under_printings(["WHT 75", "WHT 74"]);
    board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Ultra Ball", "Switch", "Fire Energy"]);
    let g = pos.game();

    // 0 heads (T, T, T): skips pick prompt.
    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.resolve(&[TAILS, TAILS, TAILS]);
    assert!(zero.hand().is_empty());

    // 2 heads (H, T, H): may pick up to 2 cards from discard.
    let mut two = g.fork();
    two.act(ATTACK_0);
    two.resolve(&[HEADS, TAILS, HEADS]);
    two.act(choose("Ultra Ball"));
    two.act(choose("Switch"));
    assert_eq!(two.hand().len(), 2);
    assert!(two.hand().contains(&id("Ultra Ball")));
    assert!(two.hand().contains(&id("Switch")));

    // 3 heads with empty discard: resolves cleanly with 0 cards picked.
    let empty_discard = Position::on({
        let mut b = empty_board();
        b[0] = pmon("WHT 76", &["Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 75", "WHT 74"]);
        b[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
        b
    });
    let mut eg = empty_discard.game();
    eg.act(ATTACK_0);
    eg.resolve(&[HEADS, HEADS, HEADS]);
    assert!(eg.hand().is_empty());

    // Special Fang: 100 without Special Energy, 200 with Special Energy (Ignition Energy gives 3 C on Stage 2).
    let mut basic_e = Position::vs(
        pmon(
            "WHT 76",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under_printings(["WHT 75", "WHT 74"]),
        pmon("SSP 130", &[]).under_printings(["SCR 106"]),
    )
    .game();
    basic_e.act(ATTACK_1);
    assert_eq!(basic_e.damage(OPP), 100);

    let mut special_e = Position::vs(
        pmon("WHT 76", &["Ignition Energy", "Psychic Energy"])
            .under_printings(["WHT 75", "WHT 74"]),
        pmon("SSP 130", &[]).under_printings(["SCR 106"]),
    )
    .game();
    special_e.act(ATTACK_1);
    assert_eq!(special_e.damage(OPP), 200);
}

#[test]
fn wht_77_bouffalant_ex_bouffer_and_gold_breaker() {
    // Gold Breaker vs ex -> 200; vs non-ex -> 100.
    let mut vs_ex = Position::vs(
        pmon("WHT 77", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("SSP 130", &[]).under_printings(["SCR 106"]), // Archaludon ex (300 HP)
    )
    .game();
    vs_ex.act(ATTACK_0);
    assert_eq!(vs_ex.damage(OPP), 200);

    let mut vs_non_ex = Position::vs(
        pmon("WHT 77", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("WHT 78", &[]), // Tornadus (120 HP, non-ex)
    )
    .game();
    vs_non_ex.act(ATTACK_0);
    assert_eq!(vs_non_ex.damage(OPP), 100);

    // Bouffer: incoming 70 from Herdier Lunge Out becomes 40.
    let mut def = Position::vs(
        pmon("WHT 75", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under_printings(["WHT 74"]),
        pmon("WHT 77", &[]),
    )
    .game();
    def.act(ATTACK_1);
    assert_eq!(def.damage(OPP), 40);
}

#[test]
fn wht_78_tornadus_wrapped_in_wind_and_hurricane() {
    // Wrapped in Wind attaches a Basic Energy from hand to Tornadus.
    let mut pos = Position::vs(pmon("WHT 78", &["Psychic Energy"]), pmon("SSP 130", &[]).under_printings(["SCR 106"]));
    pos.hand[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Psychic Energy"]));
    assert!(g.hand().is_empty());

    // Wrapped in Wind with no Basic Energy in hand is a clean no-op.
    let mut none_hand = Position::vs(pmon("WHT 78", &["Psychic Energy"]), pmon("SSP 130", &[]).under_printings(["SCR 106"]));
    none_hand.hand[0] = cards(&["Ignition Energy"]);
    let mut ng = none_hand.game();
    ng.act(ATTACK_0);
    assert_eq!(ng.energy(0), ids(&["Psychic Energy"]));

    // Hurricane deals 100 and moves a Basic Energy (not Special Energy) to a Benched Pokémon.
    let mut hboard = empty_board();
    hboard[0] = pmon("WHT 78", &["Fire Energy", "Mist Energy", "Psychic Energy"]);
    hboard[OWN_BENCH] = pmon("WHT 74", &[]);
    hboard[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut hg = Position::on(hboard).game();
    hg.act(ATTACK_1);
    assert_eq!(hg.damage(OPP), 100);
    assert_eq!(hg.choices(), ids(&["Fire Energy", "Psychic Energy"]));
    hg.act(choose("Fire Energy"));
    hg.act(target(OWN_BENCH));
    assert_eq!(hg.energy(OWN_BENCH), ids(&["Fire Energy"]));
    assert_eq!(hg.energy(0), ids(&["Mist Energy", "Psychic Energy"]));
}

#[test]
fn wht_81_cheren_draws_three_and_requires_nonempty_deck() {
    let mut pos = Position::vs(pmon("WHT 78", &[]), pmon("SSP 130", &[]).under_printings(["SCR 106"]));
    pos.hand[0] = vec![printed("WHT 81")];
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    let mut g = pos.game();
    g.act(play_card(printed("WHT 81")));
    assert_eq!(
        sorted(g.hand()),
        ids(&["Fire Energy", "Water Energy", "Grass Energy"])
    );

    let mut empty = Position::vs(pmon("WHT 78", &[]), pmon("SSP 130", &[]).under_printings(["SCR 106"]));
    empty.pad = Pad::Discard;
    empty.hand[0] = vec![printed("WHT 81")];
    empty.deck[0] = vec![];
    let eg = empty.game();
    assert!(!eg.legal(play_card(printed("WHT 81"))));
}

#[test]
fn wht_83_harlequin_shuffles_both_hands_and_flips_draw_counts() {
    let mut pos = Position::vs(pmon("WHT 78", &[]), pmon("SSP 130", &[]).under_printings(["SCR 106"]));
    pos.hand[0] = vec![printed("WHT 83"), card("Switch")];
    pos.hand[1] = cards(&["Ultra Ball", "Ultra Ball"]);
    pos.deck[0] = cards(&["Fire Energy"; 6]);
    pos.deck[1] = cards(&["Water Energy"; 6]);
    let mut g = pos.game();

    let mut heads = g.fork();
    heads.act(play_card(printed("WHT 83")));
    heads.resolve(&[HEADS]);
    assert_eq!(heads.hand().len(), 5);
    assert_eq!(heads.opp_view().own_hand.len(), 3);

    g.act(play_card(printed("WHT 83")));
    g.resolve(&[TAILS]);
    assert_eq!(g.hand().len(), 3);
    assert_eq!(g.opp_view().own_hand.len(), 5);
}

#[test]
fn wht_172_victini_v_force_requires_five_benched() {
    let bench_fillers = ["WHT 74", "WHT 74", "WHT 72", "WHT 78", "WHT 70"];
    let mut four_board = empty_board();
    four_board[0] = pmon("WHT 172", &["Fire Energy", "Fire Energy"]);
    for (i, printing) in bench_fillers[..4].iter().enumerate() {
        four_board[OWN_BENCH + i] = pmon(printing, &[]);
    }
    four_board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut four = Position::on(four_board).game();
    four.act(ATTACK_0);
    assert_eq!(four.damage(OPP), 0);

    let mut five_board = empty_board();
    five_board[0] = pmon("WHT 172", &["Fire Energy", "Fire Energy"]);
    for (i, printing) in bench_fillers.iter().enumerate() {
        five_board[OWN_BENCH + i] = pmon(printing, &[]);
    }
    five_board[OPP] = pmon("SSP 130", &[]).under_printings(["SCR 106"]);
    let mut five = Position::on(five_board).game();
    five.act(ATTACK_0);
    assert_eq!(five.damage(OPP), 240); // 120 * 2 (Fire weakness on Metal Archaludon ex)
}
