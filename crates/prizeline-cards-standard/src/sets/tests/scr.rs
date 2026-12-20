//! `SCR` card behavior tests.

use crate::test_harness::*;

#[test]
fn scr_1_venusaur_ex_heals_active_or_bench_and_applies_two_conditions() {
    let mut board = empty_board();
    board[0] = pmon("SCR 1", &["Grass Energy", "Grass Energy", "Psychic Energy"])
        .under(&["Bulbasaur", "Ivysaur"])
        .dmg(80);
    board[OWN_BENCH] = pmon("SCR 2", &[]).dmg(40);
    board[OPP] = pmon("DLR 29", &[]);
    let mut g = Position::on(board).game();

    g.act(ability(0));
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(0), 80);
    assert!(!g.legal(ability(0)));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160); // 150 attack + 10 Poison Checkup
    assert_eq!(g.conditions(OPP), COND_CONFUSED | COND_POISONED);
}

#[test]
fn scr_1_venusaur_ex_ability_requires_active_and_damage() {
    let mut bench_board = empty_board();
    bench_board[0] = pmon("SCR 2", &[]).dmg(20);
    bench_board[OWN_BENCH] = pmon("SCR 1", &[])
        .under(&["Bulbasaur", "Ivysaur"])
        .dmg(60);
    bench_board[OPP] = pmon("DLR 29", &[]);
    let g_bench = Position::on(bench_board).game();
    assert!(!g_bench.legal(ability(OWN_BENCH)));

    let mut clean_board = empty_board();
    clean_board[0] = pmon("SCR 1", &[]).under(&["Bulbasaur", "Ivysaur"]);
    clean_board[OPP] = pmon("DLR 29", &[]);
    let g_clean = Position::on(clean_board).game();
    assert!(!g_clean.legal(ability(0)));
}

#[test]
fn scr_4_celebi_collect_draws_and_leaf_step_deals_30() {
    let mut g = Position::vs(pmon("SCR 4", &["Grass Energy"]), pmon("DLR 29", &[])).game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 1);
    assert_eq!(g.deck_len(), deck_before - 1);

    let mut g2 = Position::vs(pmon("SCR 4", &["Grass Energy"]), pmon("DLR 29", &[])).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn scr_7_carnivine_nosh_and_loom_over_scaling() {
    let mut g_heal = Position::vs(pmon("SCR 7", &["Grass Energy"]).dmg(60), pmon("DLR 29", &[])).game();
    g_heal.act(ATTACK_0);
    assert_eq!(g_heal.damage(0), 20);

    for (dmg, expected) in [(0, 130), (50, 80), (100, 30)] {
        let mut g = Position::vs(
            pmon("SCR 7", &["Grass Energy", "Psychic Energy", "Psychic Energy"]).dmg(dmg),
            pmon("DLR 29", &[]),
        )
        .game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn scr_9_grubbin_ambush_coin_flip() {
    let base = Position::vs(pmon("SCR 9", &["Psychic Energy", "Psychic Energy"]), pmon("DLR 29", &[])).game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn scr_10_gossifleur_double_spin_all_outcomes() {
    let base = Position::vs(pmon("SCR 10", &["Psychic Energy"]), pmon("DLR 29", &[])).game();
    for (c1, c2, expected) in [(true, true, 20), (true, false, 10), (false, true, 10), (false, false, 0)] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.flip(c1);
        g.flip(c2);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn scr_11_eldegoss_breezy_gift_shuffles_self_and_searches_up_to_3() {
    let mut board = empty_board();
    board[0] = pmon("SCR 11", &["Grass Energy"]).under(&["Gossifleur"]);
    board[OWN_BENCH] = pmon("SCR 2", &[]);
    board[OPP] = pmon("DLR 29", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![card("Grass Energy"), card("Fire Energy"), card("Psychic Energy")];
    let mut g = pos.game();
    let deck_before = g.deck_len();

    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("SCR", "2")));

    g.act(choose("Grass Energy"));
    g.act(choose("Fire Energy"));
    g.act(Action::Done);
    g.shuffle();

    assert_eq!(g.hand(), ids(&["Fire Energy", "Grass Energy"]));
    // Eldegoss + Gossifleur + Grass Energy (3 cards) entered deck, 2 left to hand.
    assert_eq!(g.deck_len(), deck_before + 3 - 2);
}

#[test]
fn scr_13_dipplin_blocks_basic_attack_damage_but_not_evolution() {
    // Basic attacker is blocked.
    let mut g_basic = Position::vs(
        pmon("SCR 13", &["Grass Energy"]).under(&["Applin"]),
        pmon("DLR 1", &["Grass Energy"]),
    )
    .game();
    g_basic.act(ATTACK_0);
    assert_eq!(g_basic.damage(OPP), 20);
    g_basic.act_p1(ATTACK_0);
    assert_eq!(g_basic.damage(0), 0);

    // Stage 1 attacker is NOT blocked.
    let mut g_evo = Position::vs(
        pmon("SCR 13", &["Grass Energy"]).under(&["Applin"]),
        pmon("DLR 13", &["Grass Energy", "Grass Energy"]).under(&["Sprigatito"]),
    )
    .game();
    g_evo.act(ATTACK_0);
    assert_eq!(g_evo.damage(OPP), 20);
    g_evo.act_p1(ATTACK_0);
    assert_eq!(g_evo.damage(0), 60);
}

#[test]
fn scr_15_16_17_18_19_22_basic_and_stage1_damage_and_heal() {
    let mut g_nymble = Position::vs(pmon("SCR 15", &["Psychic Energy"]), pmon("DLR 29", &[])).game();
    g_nymble.act(ATTACK_0);
    assert_eq!(g_nymble.damage(OPP), 10);

    let mut g_lokix = Position::vs(
        pmon("SCR 16", &["Psychic Energy"]).under(&["Nymble"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g_lokix.act(ATTACK_0);
    assert_eq!(g_lokix.damage(OPP), 50);

    let mut g_toedscool = Position::vs(
        pmon("SCR 17", &["Grass Energy", "Psychic Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g_toedscool.act(ATTACK_1);
    assert_eq!(g_toedscool.damage(OPP), 20);

    let mut g_toedscruel = Position::vs(
        pmon("SCR 18", &["Grass Energy", "Psychic Energy"]).under(&["Toedscool"]).dmg(50),
        pmon("DLR 29", &[]),
    )
    .game();
    g_toedscruel.act(ATTACK_0);
    assert_eq!(g_toedscruel.damage(OPP), 30);
    assert_eq!(g_toedscruel.damage(0), 20);

    let mut g_ponyta = Position::vs(pmon("SCR 19", &["Fire Energy"]), pmon("DLR 29", &[])).game();
    g_ponyta.act(ATTACK_0);
    assert_eq!(g_ponyta.damage(OPP), 10);

    let mut g_reshiram = Position::vs(
        pmon("SCR 22", &["Fire Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g_reshiram.act(ATTACK_0);
    assert_eq!(g_reshiram.damage(OPP), 90);
}

#[test]
fn scr_20_rapidash_burning_run_coin_flip() {
    let base = Position::vs(
        pmon("SCR 20", &["Fire Energy", "Psychic Energy"]).under(&["Ponyta"]),
        pmon("DLR 29", &[]),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 120);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 60);
}

#[test]
fn scr_21_pansear_call_for_family_and_searing_flame() {
    let mut pos = Position::vs(pmon("SCR 21", &["Psychic Energy"]), pmon("DLR 29", &[]));
    pos.deck[0] = vec![printed("SCR 2")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("SCR", "2")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SCR", "2")));

    let mut g_empty = Position::vs(pmon("SCR 21", &["Psychic Energy"]), pmon("DLR 29", &[]));
    g_empty.pad = Pad::Discard;
    let mut g_empty = g_empty.game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.slot_def(OWN_BENCH), None);

    let mut g_burn = Position::vs(
        pmon("SCR 21", &["Fire Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g_burn.act(ATTACK_1);
    g_burn.flip(false); // Burn Checkup tails -> stays Burned, +20 Checkup damage
    assert_eq!(g_burn.damage(OPP), 40); // 20 attack + 20 Burn Checkup
    assert_eq!(g_burn.conditions(OPP), COND_BURNED);
}


#[test]
fn scr_25_turtonator_burns_locks_retreat_and_recoils() {
    let mut g = Position::vs(
        pmon("SCR 25", &["Fire Energy", "Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("SCR 31", &[]), // Water Lapras (130 HP)
    )
    .game();

    // Attack 0: Ring of Fire 50 + Burn + opp Active can't retreat next turn.
    g.act(ATTACK_0);
    g.flip(false); // Burn Checkup tails -> stays Burned, +20 Checkup damage.
    assert_eq!(g.damage(OPP), 70);
    assert_ne!(g.conditions(OPP) & COND_BURNED, 0);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat && e.subject_seat == Seat::P1)
    );
    g.act_p1(Action::EndTurn);
    g.flip(true); // Second Burn Checkup between P1 EndTurn and P0 turn start.

    // Attack 1: Inferno Onrush 180 + 60 recoil to self (KOs 130 HP Lapras, 60 self damage).
    g.act(ATTACK_1);
    assert_eq!(g.damage(0), 60);
    assert!(g.view().board[OPP].is_none());
}


#[test]
fn scr_34_azumarill_bubble_beam_coin_flip_paralyze() {
    let base = Position::vs(
        pmon("SCR 34", &["Water Energy", "Water Energy"]).under(&["Marill"]),
        pmon("SCR 31", &[]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 60);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 60);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn scr_36_lumineon_return_optional_draw_to_six_and_skips_when_full() {
    let g = Position {
        hand: [cards(&["Water Energy", "Fire Energy"]), vec![]],
        ..Position::vs(
            pmon("SCR 36", &["Water Energy"]).under(&["Finneon"]),
            pmon("SCR 31", &[]),
        )
    }
    .game();

    // Choosing mode 1 draws from 2 -> 6 cards.
    let mut draw = g.fork();
    draw.act(ATTACK_0);
    draw.act(count(1));
    assert_eq!(draw.damage(OPP), 20);
    assert_eq!(draw.hand().len(), 6);

    // Choosing mode 0 declines draw and keeps 2 cards.
    let mut decline = g.fork();
    decline.act(ATTACK_0);
    decline.act(count(0));
    assert_eq!(decline.damage(OPP), 20);
    assert_eq!(decline.hand().len(), 2);

    // Already at 6 cards -> no prompt offered.
    let mut full = Position {
        hand: [cards(&["Water Energy"; 6]), vec![]],
        ..Position::vs(
            pmon("SCR 36", &["Water Energy"]).under(&["Finneon"]),
            pmon("SCR 31", &[]),
        )
    }
    .game();
    full.act(ATTACK_0);
    assert_eq!(full.damage(OPP), 20);
    assert_eq!(full.hand().len(), 6);
    assert_eq!(full.state.chooser(), Seat::P1);
}


#[test]
fn scr_41_greninja_ex_shifting_shuriken_coin_flip() {
    let base = Position::vs(
        pmon("SCR 41", &["Water Energy", "Water Energy"]).under(&["Frogadier", "Froakie"]),
        mon("Mega Kangaskhan ex", &[]), // 300 HP, neutral to Water
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 200);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 100);
}

#[test]
fn scr_46_electabuzz_collect_draws_one_and_magnum_punch_hits_forty() {
    let mut g = Position::vs(
        pmon("SCR 46", &["Lightning Energy", "Lightning Energy"]),
        pmon("SCR 31", &[]),
    )
    .game();
    assert_eq!(g.hand().len(), 0);
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 1);
    g.act_p1(Action::EndTurn);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 80); // 40 * 2 (Lapras weak Lightning)
}


#[test]
fn scr_48_chinchou_double_voltage_two_coins() {
    let mut board = empty_board();
    board[0] = pmon("SCR 48", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]); // 120 HP, neutral to Lightning
    let g = Position::on(board).game();

    for (c1, c2, expected) in [
        (true, true, 40),
        (true, false, 20),
        (false, true, 20),
        (false, false, 0),
    ] {
        let mut branch = g.fork();
        branch.act(ATTACK_0);
        branch.flip(c1);
        branch.flip(c2);
        assert_eq!(branch.damage(OPP), expected);
    }
}

#[test]
fn scr_50_joltik_jolting_charge_attaches_grass_and_lightning_and_handles_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("SCR 50", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("SCR 55", &[]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&[
        "Grass Energy",
        "Grass Energy",
        "Lightning Energy",
        "Lightning Energy",
    ]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose("Grass Energy"));
    g.act(target(0));
    g.act(choose("Grass Energy"));
    g.act(target(OWN_BENCH));
    g.act(choose("Lightning Energy"));
    g.act(target(OWN_BENCH));
    g.act(Action::Done);
    g.settle();
    assert_eq!(g.energy(0), ids(&["Psychic Energy", "Grass Energy"]));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Grass Energy", "Lightning Energy"]));

    // Empty deck: no prompt or shuffle.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("SCR 50", &["Psychic Energy"]);
        b[OPP] = pmon("DLR 9", &[]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn scr_51_galvantula_ex_charged_web_and_fulgurite_item_lock() {
    let d = def_of("Galvantula ex");
    assert!(d.is_tera);
    assert!(d.has_rule_box);
    assert_eq!(d.prize_value, 2);

    // Charged Web vs ex: 110 + 110 = 220.
    let mut vs_ex = empty_board();
    vs_ex[0] = pmon(
        "SCR 51",
        &["Grass Energy", "Lightning Energy", "Fighting Energy"],
    )
    .under(&["Joltik"]);
    vs_ex[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP ex, neutral to L
    let mut g = Position::on(vs_ex).game();

    let mut web = g.fork();
    web.act(ATTACK_0);
    assert_eq!(web.damage(OPP), 220);

    // Fulgurite: 180 dmg, discard all attached Energy, ItemLock on P1.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 180);
    assert!(g.energy(0).is_empty());
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ItemLock && e.subject_seat == Seat::P1)
    );

    // Charged Web vs non-ex: 110.
    let mut vs_non_ex = empty_board();
    vs_non_ex[0] = pmon("SCR 51", &["Lightning Energy", "Psychic Energy"]).under(&["Joltik"]);
    vs_non_ex[OPP] = pmon("DLR 9", &[]); // 120 HP non-ex
    let mut ng = Position::on(vs_non_ex).game();
    ng.act(ATTACK_0);
    assert_eq!(ng.damage(OPP), 110);
}

#[test]
fn scr_52_charjabug_parallel_placement_benches_stage1_copies() {
    let mut board = empty_board();
    board[0] = pmon("SCR 52", &["Lightning Energy"]).under(&["Grubbin"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![printed("SCR 52"), printed("SCR 52"), printed("SCR 52")];
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![pid("SCR", "52")]);
    g.act(choose_def(pid("SCR", "52")));
    g.act(choose_def(pid("SCR", "52")));
    g.act(Action::Done);
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SCR", "52")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("SCR", "52")));
    assert_eq!(g.slot_def(OWN_BENCH + 2), None);
}

#[test]
fn scr_54_togedemaru_electrifying_chance_requires_one_prize() {
    let make_game = |prizes: usize| {
        let mut board = empty_board();
        board[0] = pmon("SCR 54", &["Lightning Energy"]);
        board[OPP] = pmon("DLR 9", &[]);
        let mut pos = Position::on(board);
        pos.prizes[0] = vec![card("Psychic Energy"); prizes];
        pos.game()
    };

    let mut one_prize = make_game(1);
    one_prize.act(ATTACK_0);
    assert_eq!(one_prize.damage(OPP), 30);
    assert_ne!(one_prize.conditions(OPP) & COND_PARALYZED, 0);

    let mut two_prizes = make_game(2);
    two_prizes.act(ATTACK_0);
    assert_eq!(two_prizes.damage(OPP), 30);
    assert_eq!(two_prizes.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn scr_55_zeraora_combat_thunder_scales_with_opp_bench() {
    let mut board = empty_board();
    board[0] = pmon("SCR 55", &["Lightning Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    board[OPP_BENCH] = pmon("SCR 50", &[]);
    board[OPP_BENCH + 1] = pmon("SCR 50", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);

    let mut empty_bench = Position::vs(
        pmon("SCR 55", &["Lightning Energy", "Psychic Energy"]),
        pmon("DLR 9", &[]),
    )
    .game();
    empty_bench.act(ATTACK_0);
    assert_eq!(empty_bench.damage(OPP), 20);
}

#[test]
fn scr_56_pawmi_targeted_spark_applies_wr_only_on_active() {
    let mut board = empty_board();
    board[0] = pmon("SCR 56", &["Lightning Energy"]);
    board[OPP] = pmon("DLR 40", &[]); // Wattrel, 60 HP, weak Lightning
    board[OPP_BENCH] = pmon("DLR 40", &[]);
    let g = Position::on(board).game();

    let mut hit_active = g.fork();
    hit_active.act(ATTACK_0);
    hit_active.act(target(OPP));
    assert_eq!(hit_active.damage(OPP), 40);
    assert_eq!(hit_active.damage(OPP_BENCH), 0);

    let mut hit_bench = g.fork();
    hit_bench.act(ATTACK_0);
    hit_bench.act(target(OPP_BENCH));
    assert_eq!(hit_bench.damage(OPP), 0);
    assert_eq!(hit_bench.damage(OPP_BENCH), 20);
}

#[test]
fn scr_59_mewtwo_super_psy_bolt() {
    let mut g = Position::vs(
        pmon("SCR 59", &["Psychic Energy", "Psychic Energy", "Fire Energy"]),
        pmon("DLR 9", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn scr_60_drifloon_expand_reduces_next_opp_attack_damage() {
    let mut board = empty_board();
    board[0] = pmon("SCR 60", &["Psychic Energy"]);
    board[OPP] = pmon("SCR 64", &["Psychic Energy"]); // Milcery, 60 HP, Psychic 20
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn scr_61_drifblim_everyone_explode_now_scales_and_damages_own_line() {
    let mut board = empty_board();
    board[0] = pmon("SCR 61", &["Psychic Energy"]).under(&["Drifloon"]);
    board[OWN_BENCH] = pmon("SCR 60", &[]);
    board[OWN_BENCH + 1] = pmon("30C 73", &[]); // shares species with SCR 60 Drifloon
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.damage(0), 30);
    assert_eq!(g.damage(OWN_BENCH), 30);
    assert_eq!(g.damage(OWN_BENCH + 1), 30);
}

#[test]
fn scr_62_yamask_ominous_eyes_places_three_counters() {
    let mut board = empty_board();
    board[0] = pmon("SCR 62", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH), 30);
}

#[test]
fn scr_64_milcery_mumble() {
    let mut g = Position::vs(pmon("SCR 64", &["Psychic Energy"]), pmon("DLR 9", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn scr_66_fidough_pleasant_aroma_and_stampede() {
    let mut board = empty_board();
    board[0] = pmon("SCR 66", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![printed("SCR 64")];
    let mut g = pos.game();

    let mut aroma = g.fork();
    aroma.act(ATTACK_0);
    aroma.act(choose_def(pid("SCR", "64")));
    aroma.settle();
    assert_eq!(aroma.slot_def(OWN_BENCH), Some(pid("SCR", "64")));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn scr_68_69_70_vanilla_psychic_lines() {
    let mut g68 = Position::vs(pmon("SCR 68", &["Psychic Energy"]), pmon("DLR 9", &[])).game();
    g68.act(ATTACK_0);
    assert_eq!(g68.damage(OPP), 10);

    let mut g69 = Position::vs(
        pmon("SCR 69", &["Psychic Energy"]).under(&["Flittle"]),
        pmon("DLR 9", &[]),
    )
    .game();
    g69.act(ATTACK_0);
    assert_eq!(g69.damage(OPP), 50);

    let mut g70 = Position::vs(
        pmon("SCR 70", &["Psychic Energy", "Fire Energy", "Water Energy"]),
        pmon("DLR 9", &[]),
    )
    .game();
    let mut first = g70.fork();
    first.act(ATTACK_0);
    assert_eq!(first.damage(OPP), 20);
    g70.act(ATTACK_1);
    assert_eq!(g70.damage(OPP), 50);
}

#[test]
fn scr_71_iron_boulder_adjusted_horn_and_future_trait() {
    assert_ne!(def_of("Iron Boulder").trait_mask & crate::traits::TRAIT_FUTURE, 0);

    let make_game = |own: usize, opp: usize| {
        let mut board = empty_board();
        board[0] = pmon("SCR 71", &["Psychic Energy", "Fire Energy"]);
        board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP
        let mut pos = Position::on(board);
        pos.hand[0] = vec![card("Psychic Energy"); own];
        pos.hand[1] = vec![card("Psychic Energy"); opp];
        pos.game()
    };

    let mut equal = make_game(2, 2);
    equal.act(ATTACK_0);
    assert_eq!(equal.damage(OPP), 170);

    let mut unequal = make_game(1, 2);
    unequal.act(ATTACK_0);
    assert_eq!(unequal.damage(OPP), 0);
}

#[test]
fn scr_72_cubone_reckless_charge_recoil() {
    let mut g = Position::vs(pmon("SCR 72", &["Fighting Energy"]), pmon("DLR 9", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn scr_74_rhyhorn_horn_attack() {
    let mut g = Position::vs(
        pmon("SCR 74", &["Fighting Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn scr_75_rhydon_destructive_horn_heads_and_tails() {
    let base = Position::vs(
        pmon("SCR 75", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Rhyhorn"]),
        mon("Raging Bolt", &["Water Energy"]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 80);
    assert!(heads.energy(OPP).is_empty());

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 80);
    assert_eq!(tails.energy(OPP), vec![id("Water Energy")]);
}

#[test]
fn scr_75_rhydon_destructive_horn_multi_energy_choice() {
    let mut g = Position::vs(
        pmon("SCR 75", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Rhyhorn"]),
        mon("Raging Bolt", &["Water Energy", "Grass Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.choices(), ids(&["Grass Energy", "Water Energy"]));
    g.act(choose("Grass Energy"));
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.energy(OPP), vec![id("Water Energy")]);
}

#[test]
fn scr_77_meditite_beat() {
    let mut g = Position::vs(
        pmon("SCR 77", &["Fighting Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn scr_78_meditite_calm_mind_chop_and_reprint() {
    assert_eq!(
        resolve_printing(&PrintingId::new("SCR", "153")),
        resolve_printing(&PrintingId::new("SCR", "78"))
    );

    let mut heal = Position::vs(
        pmon("SCR 78", &["Psychic Energy"]).dmg(40),
        mon("Raging Bolt", &[]),
    )
    .game();
    heal.act(ATTACK_0);
    assert_eq!(heal.damage(0), 20);
    assert_eq!(heal.damage(OPP), 0);

    let mut chop = Position::vs(
        pmon("SCR 78", &["Fighting Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    chop.act(ATTACK_1);
    assert_eq!(chop.damage(OPP), 50);
}

#[test]
fn scr_79_medicham_double_smash() {
    let base = Position::vs(
        pmon("SCR 79", &["Fighting Energy"]).under(&["Meditite"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    for (first, second, expected) in [
        (true, true, 80),
        (true, false, 40),
        (false, true, 40),
        (false, false, 0),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.flip(first);
        g.flip(second);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn scr_82_lucario_ex_attacks() {
    let mut g = Position::vs(
        pmon("SCR 82", &["Fighting Energy", "Fighting Energy", "Psychic Energy"])
            .under(&["Riolu"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    let mut low = g.fork();
    low.act(ATTACK_0);
    assert_eq!(low.damage(OPP), 50);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn scr_83_mienfoo_knock_off() {
    let mut pos = Position::vs(
        pmon("SCR 83", &["Fighting Energy"]),
        mon("Raging Bolt", &[]),
    );
    pos.hand[1] = cards(&["Water Energy", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.chance(0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.opp_view().own_discard.len(), 1);
    // P1 had 2 cards, lost 1 to Knock Off, then drew 1 at start of P1 turn.
    assert_eq!(g.opp_view().own_hand.len(), 2);

    let mut empty = Position::vs(
        pmon("SCR 83", &["Fighting Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    empty.act(ATTACK_0);
    assert_eq!(empty.damage(OPP), 10);
    assert!(empty.opp_view().own_discard.is_empty());
}

#[test]
fn scr_84_mienshao_gale_roundhouse_hand_threshold() {
    let mut five = Position::vs(
        pmon("SCR 84", &["Fighting Energy"]).under(&["Mienfoo"]),
        mon("Raging Bolt", &[]),
    );
    five.hand[1] = vec![card("Water Energy"); 5];
    let mut g5 = five.game();
    g5.act(ATTACK_0);
    assert_eq!(g5.damage(OPP), 90);

    let mut six = Position::vs(
        pmon("SCR 84", &["Fighting Energy"]).under(&["Mienfoo"]),
        mon("Raging Bolt", &[]),
    );
    six.hand[1] = vec![card("Water Energy"); 6];
    let mut g6 = six.game();
    g6.act(ATTACK_0);
    assert_eq!(g6.damage(OPP), 30);
}

#[test]
fn scr_85_pancham_leer_and_low_kick() {
    let base = Position::vs(
        pmon("SCR 85", &["Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);

    let mut kick = base.fork();
    kick.act(ATTACK_1);
    assert_eq!(kick.damage(OPP), 20);
}

#[test]
fn scr_87_crabrawler_attacks() {
    let base = Position::vs(
        pmon("SCR 87", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    let mut vise = base.fork();
    vise.act(ATTACK_0);
    assert_eq!(vise.damage(OPP), 20);

    let mut hammer = base.fork();
    hammer.act(ATTACK_1);
    assert_eq!(hammer.damage(OPP), 50);
}

#[test]
fn scr_90_koraidon_resolute_fang_vs_ex_and_non_ex() {
    let mut vs_ex = Position::vs(
        pmon("SCR 90", &["Fighting Energy", "Fighting Energy"]),
        mon("Lapras ex", &[]),
    )
    .game();
    vs_ex.act(ATTACK_0);
    assert_eq!(vs_ex.damage(OPP), 120);

    let mut vs_non_ex = Position::vs(
        pmon("SCR 90", &["Fighting Energy", "Fighting Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    vs_non_ex.act(ATTACK_0);
    assert_eq!(vs_non_ex.damage(OPP), 50);
}

#[test]
fn scr_91_gulpin_attacks_and_reprint() {
    assert_eq!(
        resolve_printing(&PrintingId::new("SCR", "154")),
        resolve_printing(&PrintingId::new("SCR", "91"))
    );

    let base = Position::vs(
        pmon("SCR 91", &["Darkness Energy", "Darkness Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    let mut drool = base.fork();
    drool.act(ATTACK_0);
    assert_eq!(drool.damage(OPP), 10);

    let mut poison = base.fork();
    poison.act(ATTACK_1);
    // 30 attack damage + 10 Poison Checkup damage after P0's turn ends.
    assert_eq!(poison.damage(OPP), 40);
    assert_ne!(poison.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn scr_93_pangoro_pull_and_tantrum() {
    let mut board = empty_board();
    board[0] = pmon("SCR 93", &["Darkness Energy", "Darkness Energy", "Psychic Energy"])
        .under(&["Pancham"]);
    board[OPP] = mon("Lapras ex", &[]);
    board[OPP_BENCH] = mon("Comfey", &[]);
    let base = Position::on(board).game();

    let mut pull = base.fork();
    pull.act(ATTACK_0);
    pull.act(target(OPP_BENCH));
    assert_eq!(pull.slot_def(OPP), Some(id("Comfey")));
    assert_eq!(pull.slot_def(OPP_BENCH), Some(id("Lapras ex")));

    let mut tantrum = base.fork();
    tantrum.act(ATTACK_1);
    assert_eq!(tantrum.damage(OPP), 160);
    assert_ne!(tantrum.conditions(0) & COND_CONFUSED, 0);

    let mut no_bench = Position::vs(
        pmon("SCR 93", &["Darkness Energy"]).under(&["Pancham"]),
        mon("Raging Bolt", &[]),
    )
    .game();
    no_bench.act(ATTACK_0);
    assert_eq!(no_bench.slot_def(OPP), Some(id("Raging Bolt")));
}

#[test]
fn scr_94_impidimp_attacks() {
    let base = Position::vs(
        pmon("SCR 94", &["Darkness Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    let mut smack = base.fork();
    smack.act(ATTACK_0);
    assert_eq!(smack.damage(OPP), 10);

    let mut claw = base.fork();
    claw.act(ATTACK_1);
    assert_eq!(claw.damage(OPP), 40);
}

#[test]
fn scr_95_morgrem_attacks() {
    let base = Position::vs(
        pmon("SCR 95", &["Darkness Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Impidimp"]),
        mon("Raging Bolt", &[]),
    )
    .game();

    let mut slap = base.fork();
    slap.act(ATTACK_0);
    assert_eq!(slap.damage(OPP), 40);

    let mut fang = base.fork();
    fang.act(ATTACK_1);
    assert_eq!(fang.damage(OPP), 70);
}

// Note: `scr_96_grimmsnarl_*` uses `.under(&["Impidimp"])` and depends on plain

#[test]
fn scr_96_grimmsnarl_goad_n_grab_switches_and_damages_new_active() {
    let mut board = empty_board();
    board[0] = pmon("SCR 96", &["Darkness Energy", "Darkness Energy"]).under(&["Impidimp"]);
    board[OPP] = pmon("SCR 108", &[]);
    board[OPP_BENCH] = pmon("SCR 105", &[]).under(&["Meltan"]); // 280 HP so it survives 160
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("SCR", "105")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("SCR", "108")));
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(g.damage(OPP_BENCH), 0);
}

#[test]
fn scr_96_grimmsnarl_goad_n_grab_noop_without_bench_or_when_shielded() {
    let mut no_bench = Position::vs(
        pmon("SCR 96", &["Darkness Energy", "Darkness Energy"]).under(&["Impidimp"]),
        pmon("SCR 108", &[]),
    )
    .game();
    no_bench.act(ATTACK_0);
    assert_eq!(no_bench.damage(OPP), 0);

    let mut board = empty_board();
    board[0] = pmon("SCR 96", &["Darkness Energy", "Darkness Energy"]).under(&["Impidimp"]);
    board[OPP] = pmon("SCR 108", &[]);
    board[OPP_BENCH] = pmon("SCR 116", &[]);
    let mut pos = Position::on(board);
    pos.effects
        .push(effect(EffectKind::PreventDamageAndEffectsHost, Seat::P1, Some(OPP), 0));
    let mut shielded = pos.game();
    shielded.act(ATTACK_0);
    assert_eq!(shielded.slot_def(OPP), Some(pid("SCR", "108")));
    assert_eq!(shielded.damage(OPP), 0);
    assert_eq!(shielded.damage(OPP_BENCH), 0);
}

#[test]
fn scr_96_grimmsnarl_knuckle_sandwich_discards_two_energy() {
    let mut g = Position::vs(
        pmon(
            "SCR 96",
            &["Darkness Energy", "Metal Energy", "Psychic Energy"],
        )
        .under(&["Impidimp"]),
        pmon("SCR 105", &[]).under(&["Meltan"]), // 280 HP so it survives 160
    )
    .game();
    g.act(ATTACK_1);
    while g.state.phase() == Phase::AwaitPrompt && g.state.chooser() == Seat::P0 {
        let pick = g.legal_actions()[0];
        g.act(pick);
    }
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(g.energy(0).len(), 1);
    assert_eq!(g.discard().len(), 2);
}

#[test]
fn scr_97_bombirdier_reckless_charge_deals_recoil() {
    let mut g = Position::vs(
        pmon("SCR 97", &["Darkness Energy", "Metal Energy"]),
        pmon("SCR 108", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn scr_98_jirachi_swelling_wish_attaches_from_discard_to_bench() {
    let mut board = empty_board();
    board[0] = pmon("SCR 98", &["Metal Energy"]);
    board[OWN_BENCH] = pmon("SCR 108", &[]);
    board[OPP] = pmon("SCR 108", &[]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Metal Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Metal Energy"]));
    assert!(g.discard().is_empty());
}

#[test]
fn scr_98_jirachi_swelling_wish_noop_without_bench() {
    let mut pos = Position::vs(pmon("SCR 98", &["Metal Energy"]), pmon("SCR 108", &[]));
    pos.discard[0] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.discard(), ids(&["Metal Energy"]));
}

#[test]
fn scr_99_klink_allure_draws_one() {
    let mut g = Position::vs(pmon("SCR 99", &["Metal Energy"]), pmon("SCR 108", &[])).game();
    let before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), before + 1);
}

#[test]
fn scr_100_klang_iron_tackle_deals_recoil() {
    let mut g = Position::vs(
        pmon("SCR 100", &["Metal Energy", "Metal Energy"]).under(&["Klink"]),
        pmon("SCR 108", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn scr_101_klinklang_emergency_rotation_and_hyper_ray() {
    // Emergency Rotation legal when opp has Stage 2 in play.
    let mut board = empty_board();
    board[0] = pmon("SCR 99", &[]);
    board[OPP] = pmon("SCR 14", &[]).under(&["Applin"]); // Hydrapple ex (Stage 2)
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("SCR 101")];
    let mut g = pos.game();
    assert!(g.legal(Action::PlayBasicToBench {
        def_id: pid("SCR", "101"),
    }));
    g.act(Action::PlayBasicToBench {
        def_id: pid("SCR", "101"),
    });
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SCR", "101")));

    // Emergency Rotation illegal without opp Stage 2.
    let mut pos_no_s2 = Position::vs(pmon("SCR 99", &[]), pmon("SCR 108", &[]));
    pos_no_s2.hand[0] = vec![printed("SCR 101")];
    let g_no_s2 = pos_no_s2.game();
    assert!(!g_no_s2.legal(Action::PlayBasicToBench {
        def_id: pid("SCR", "101"),
    }));

    // Hyper Ray discards all Energy from self.
    let mut g_atk = Position::vs(
        pmon("SCR 101", &["Metal Energy", "Metal Energy", "Psychic Energy"]).under(&["Klink"]),
        pmon("SCR 109", &[]).under(&["Varoom"]),
    )
    .game();
    g_atk.act(ATTACK_0);
    assert_eq!(g_atk.damage(OPP), 130);
    assert!(g_atk.energy(0).is_empty());
    assert_eq!(g_atk.discard().len(), 3);
}

#[test]
fn scr_103_meltan_knickknack_carrying_finds_tool_and_shuffles() {
    let mut pos = Position::vs(pmon("SCR 103", &["Metal Energy"]), pmon("SCR 108", &[]));
    pos.deck[0] = cards(&["Gravity Gemstone"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Gravity Gemstone"));
    g.shuffle();
    assert_eq!(g.hand(), ids(&["Gravity Gemstone"]));
    assert_eq!(g.revealed(), ids(&["Gravity Gemstone"]));
}

#[test]
fn scr_104_melmetal_reforged_axe_requires_and_discards_tool() {
    let mut no_tool = Position::vs(
        pmon("SCR 104", &["Metal Energy", "Metal Energy", "Metal Energy"]).under(&["Meltan"]),
        pmon("SCR 109", &[]).under(&["Varoom"]),
    )
    .game();
    no_tool.act(ATTACK_1);
    assert_eq!(no_tool.damage(OPP), 0);

    let mut with_tool = Position::vs(
        pmon("SCR 104", &["Metal Energy", "Metal Energy", "Metal Energy"])
            .under(&["Meltan"])
            .tools(&["Gravity Gemstone"]),
        pmon("SCR 105", &[]).under(&["Meltan"]), // 280 HP so it survives 250
    )
    .game();
    with_tool.act(ATTACK_1);
    assert_eq!(with_tool.damage(OPP), 250);
    assert!(with_tool.tools(0).is_empty());
    assert_eq!(with_tool.discard(), ids(&["Gravity Gemstone"]));
}

#[test]
fn scr_105_melmetal_ex_iron_swing_two_coins() {
    let base = Position::vs(
        pmon(
            "SCR 105",
            &["Metal Energy", "Metal Energy", "Metal Energy", "Metal Energy"],
        )
        .under(&["Meltan"]),
        pmon("SCR 105", &[]).under(&["Meltan"]), // 280 HP
    )
    .game();

    let mut hh = base.fork();
    hh.act(ATTACK_0);
    hh.flip(true);
    hh.flip(true);
    assert_eq!(hh.damage(OPP), 200);

    let mut ht = base.fork();
    ht.act(ATTACK_0);
    ht.flip(true);
    ht.flip(false);
    assert_eq!(ht.damage(OPP), 100);

    let mut tt = base.fork();
    tt.act(ATTACK_0);
    tt.flip(false);
    tt.flip(false);
    assert_eq!(tt.damage(OPP), 0);
}

#[test]
fn scr_112_tauros_destructive_horn_coin_flip_discard() {
    let base = Position::vs(
        pmon("SCR 112", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("SCR 108", &["Metal Energy"]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 70);
    assert!(heads.energy(OPP).is_empty());

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 70);
    assert_eq!(tails.energy(OPP), ids(&["Metal Energy"]));
}

#[test]
fn scr_113_eevee_call_for_family_benches_basic() {
    let mut pos = Position::vs(pmon("SCR 113", &["Metal Energy"]), pmon("SCR 108", &[]));
    pos.deck[0] = vec![printed("SCR 108")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("SCR", "108")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SCR", "108")));
}

#[test]
fn scr_117_purugly_nyan_roll_shields_on_heads() {
    let base = Position::vs(
        pmon("SCR 117", &["Metal Energy", "Metal Energy"]).under(&["Glameow"]),
        pmon("SCR 109", &[]).under(&["Varoom"]),
    )
    .game();

    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 80);
    assert!(heads
        .state
        .active_effects_view()
        .iter()
        .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0)));

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 80);
    assert!(!tails
        .state
        .active_effects_view()
        .iter()
        .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost && e.subject_slot == Some(0)));
}

#[test]
fn scr_120_tornadus_storm_barrier_reduces_next_attack() {
    let mut g = Position::vs(
        pmon("SCR 120", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("SCR 109", &["Metal Energy", "Metal Energy", "Metal Energy"]).under(&["Varoom"]), // Outta-Control Dash 100
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    // P1 attacks back for 100 -> reduced by 50 -> 50 damage to Tornadus.
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 50);
}

#[test]
fn scr_121_fletchling_send_back_damages_then_switches() {
    let mut board = empty_board();
    board[0] = pmon("SCR 121", &["Metal Energy"]);
    board[OPP] = pmon("SCR 108", &[]);
    board[OPP_BENCH] = pmon("SCR 116", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("SCR", "116")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("SCR", "108")));
    assert_eq!(g.damage(OPP_BENCH), 10);
}

#[test]
fn scr_125_dubwool_soft_wool_reduces_after_weakness() {
    let mut g = Position::vs(
        pmon("SCR 81", &["Fighting Energy", "Fighting Energy"]),
        pmon("SCR 125", &[]).under(&["Wooloo"]),
    )
    .game();

    // Riolu (SCR 81) deals 30 Fighting damage -> 60 after Dubwool's Fighting weakness
    // -> 30 after Soft Wool (-30 after W/R).
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn scr_125_dubwool_knock_over_optional_stadium_discard() {
    let mut p = Position::vs(
        pmon("SCR 125", &["Psychic Energy", "Psychic Energy"]).under(&["Wooloo"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    // Use Area Zero Underdepths (SCR 131) on the board.
    p.stadium = Some((printed("SCR 131"), Seat::P1));

    let mut keep_game = p.game();
    keep_game.act(ATTACK_0);
    // Choose mode 0 (keep stadium).
    keep_game.act(count(0));
    assert!(keep_game.view().stadium.is_some());
    assert_eq!(keep_game.damage(OPP), 70);

    let mut discard_game = p.game();
    discard_game.act(ATTACK_0);
    // Choose mode 1 (discard stadium).
    discard_game.act(count(1));
    assert!(discard_game.view().stadium.is_none());
    assert_eq!(discard_game.damage(OPP), 70);
}

#[test]
fn scr_125_dubwool_knock_over_no_stadium_skips_prompt() {
    let mut g = Position::vs(
        pmon("SCR 125", &["Psychic Energy", "Psychic Energy"]).under(&["Wooloo"]),
        pmon("SCR 127", &[]),
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.state.active_seat(), Seat::P1);
}

#[test]
fn scr_126_lechonk_rear_kick_deals_30() {
    let mut g = Position::vs(
        pmon("SCR 126", &["Psychic Energy"]),
        pmon("SCR 127", &[]),
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn scr_127_cyclizar_attacks_and_distinct_printing() {
    let mut g = Position::vs(
        pmon("SCR 127", &["Psychic Energy", "Psychic Energy"]),
        pmon("SCR 125", &[]).under(&["Wooloo"]),
    )
    .game();

    assert_eq!(g.spec.card_defs[pid("SCR", "127").0 as usize].hp, 110);
    assert_ne!(pid("SCR", "127"), pid("DLR", "76"));

    let mut tail = g.fork();
    tail.act(ATTACK_0);
    // 10 reduced to 0 by Dubwool's Soft Wool.
    assert_eq!(tail.damage(OPP), 0);

    g.act(ATTACK_1);
    // 50 reduced to 20 by Dubwool's Soft Wool.
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn scr_139_lacey_draws_4_at_4_prizes_and_8_at_3_prizes() {
    let filler = card("Psychic Energy");

    let mut p4 = Position::vs(pmon("SCR 126", &[]), pmon("SCR 126", &[]));
    p4.hand[0] = vec![printed("SCR 139"), filler, filler];
    p4.prizes[1] = vec![filler; 4];
    let mut g4 = p4.game();
    g4.act(play_card(printed("SCR 139")));
    g4.settle();
    assert_eq!(g4.hand().len(), 4);

    let mut p3 = Position::vs(pmon("SCR 126", &[]), pmon("SCR 126", &[]));
    p3.hand[0] = vec![printed("SCR 139"), filler, filler];
    p3.prizes[1] = vec![filler; 3];
    let mut g3 = p3.game();
    g3.act(play_card(printed("SCR 139")));
    g3.settle();
    assert_eq!(g3.hand().len(), 8);
}

#[test]
fn scr_139_lacey_playability_guard() {
    let filler = card("Psychic Energy");

    // Empty deck and no other cards in hand -> illegal.
    let mut empty = Position::vs(pmon("SCR 126", &[]), pmon("SCR 126", &[]));
    empty.hand[0] = vec![printed("SCR 139")];
    empty.deck[0] = vec![];
    empty.pad = Pad::Discard;
    let g_empty = empty.game();
    assert!(!g_empty.legal(play_card(printed("SCR 139"))));

    // Empty deck but another card in hand -> legal (shuffles 1 back and draws 1).
    let mut hand_only = Position::vs(pmon("SCR 126", &[]), pmon("SCR 126", &[]));
    hand_only.hand[0] = vec![printed("SCR 139"), filler];
    hand_only.deck[0] = vec![];
    hand_only.pad = Pad::Discard;
    let mut g_hand = hand_only.game();
    assert!(g_hand.legal(play_card(printed("SCR 139"))));
    g_hand.act(play_card(printed("SCR 139")));
    g_hand.settle();
    assert_eq!(g_hand.hand().len(), 1);
}

#[test]
fn scr_143_bulbasaur_leech_seed_damages_and_heals() {
    let mut g = Position::vs(
        pmon("SCR 143", &["Grass Energy", "Grass Energy"]).dmg(40),
        pmon("SCR 127", &[]),
    )
    .game();

    assert_ne!(pid("SCR", "143"), pid("MEG", "1"));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn scr_175_bravery_charm_only_boosts_basic_hp() {
    let mut p = Position::vs(
        pmon("SCR 124", &[]).tools(&["Bravery Charm"]),
        pmon("SCR 126", &[]),
    );
    p.hand[0] = vec![printed("SCR 125")];
    let mut g = p.game();

    // Wooloo (70 HP) + Bravery Charm (+50) = 120 HP.
    assert_eq!(g.state.effective_hp(&g.spec, 0), 120);

    // Evolving into Stage 1 Dubwool (130 HP) disables the Basic-only +50 HP bonus.
    g.act(evolve("Dubwool", 0));
    assert_eq!(g.state.effective_hp(&g.spec, 0), 130);
}
