//! `MEP` card behavior tests.

use crate::test_harness::*;

// Uses `crate::test_harness::*`. All test names are prefixed with `mep_<num>_`.

#[test]
fn mep_5_drifloon_pull_coin_flip_and_empty_bench() {
    let mut board = empty_board();
    board[0] = pmon("MEP 5", &["Psychic Energy"]);
    board[OPP] = pmon("MEP 18", &[]); // Cottonee
    board[OPP_BENCH] = pmon("MEP 20", &[]); // Sneasel
    let mut g = Position::on(board).game();

    // Tails: no switch.
    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.slot_def(OPP), Some(pid("MEP", "18")));

    // Heads: switch opponent bench into Active.
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("MEP", "20")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("MEP", "18")));

    // Heads with no opponent bench: no prompt, Active unchanged.
    let mut solo = empty_board();
    solo[0] = pmon("MEP 5", &["Psychic Energy"]);
    solo[OPP] = pmon("MEP 18", &[]);
    let mut sg = Position::on(solo).game();
    sg.act(ATTACK_0);
    sg.flip(true);
    assert_eq!(sg.slot_def(OPP), Some(pid("MEP", "18")));
}

#[test]
fn mep_6_drifblim_creepy_wind_and_balloon_return() {
    let mut board = empty_board();
    board[0] = pmon("MEP 6", &["Psychic Energy", "Psychic Energy"]).under_card(printed("MEP 5"));
    board[OWN_BENCH] = pmon("MEP 18", &[]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Psychic
    let mut g = Position::on(board).game();

    let mut wind = g.fork();
    wind.act(ATTACK_0);
    assert_ne!(wind.conditions(OPP) & COND_CONFUSED, 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 110);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("MEP", "18")));
    let h = sorted(g.hand());
    assert_eq!(
        h,
        sorted(vec![
            pid("MEP", "6"),
            pid("MEP", "5"),
            id("Psychic Energy"),
            id("Psychic Energy"),
        ])
    );
}

#[test]
fn mep_8_golduck_damp_locks_self_ko_and_hydro_pump_scales() {
    let mut board = empty_board();
    board[0] = pmon("MEP 8", &["Water Energy", "Water Energy", "Psychic Energy"]).under(&["Psyduck"]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Water
    let mut g = Position::on(board).game();
    assert_eq!(def_of("Golduck").passive, prizeline_core::PassiveEffect::LockSelfKoAbilities);

    g.act(ATTACK_0);
    // 60 + 2 * 20 = 100 damage.
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn mep_11_mega_latias_ex_strafe_optional_switch_and_illusory_impulse() {
    let mut board = empty_board();
    board[0] = pmon("MEP 11", &["Fire Energy", "Psychic Energy", "Water Energy"]);
    board[OWN_BENCH] = pmon("MEP 18", &[]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, Mega ex
    let mut g = Position::on(board).game();

    // Strafe: choose to stay.
    let mut stay = g.fork();
    stay.act(ATTACK_0);
    assert_eq!(stay.damage(OPP), 40);
    let stay_modes: Vec<Action> = stay.legal_actions();
    assert!(stay_modes.contains(&Action::ChooseCount { count: 0 }));
    stay.act(count(0));
    assert_eq!(stay.slot_def(0), Some(pid("MEP", "11")));

    // Strafe: choose to switch.
    let mut swap = g.fork();
    swap.act(ATTACK_0);
    swap.act(count(1));
    assert_eq!(swap.slot_choices(), vec![OWN_BENCH]);
    swap.act(target(OWN_BENCH));
    assert_eq!(swap.slot_def(0), Some(pid("MEP", "18")));

    // Illusory Impulse: 300 damage (KOs 280 HP) and discards all attached Energy.
    g.act(ATTACK_1);
    assert_eq!(sorted(g.discard()), ids(&["Fire Energy", "Psychic Energy", "Water Energy"]));
    assert!(g.energy(0).is_empty());
}

#[test]
fn mep_14_ceruledge_infernal_slash_requires_four_basic_fire_in_hand() {
    let mut board = empty_board();
    board[0] = pmon("MEP 14", &["Fire Energy"]).under_printings(["MEP 22"]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP
    let mut pos_few = Position::on(board);
    pos_few.hand[0] = cards(&["Fire Energy", "Fire Energy", "Fire Energy"]);
    let mut fg = pos_few.game();
    fg.act(ATTACK_0);
    assert_eq!(fg.damage(OPP), 0);
    assert_eq!(fg.hand().len(), 3);

    let mut pos_ok = Position::on(board);
    pos_ok.hand[0] = cards(&[
        "Fire Energy",
        "Fire Energy",
        "Fire Energy",
        "Fire Energy",
        "Psychic Energy",
    ]);
    let mut og = pos_ok.game();
    og.act(ATTACK_0);
    for _ in 0..4 {
        og.act(choose("Fire Energy"));
    }
    assert_eq!(og.damage(OPP), 220);
    assert_eq!(og.hand(), vec![id("Psychic Energy")]);
    assert_eq!(og.discard().len(), 4);
}

#[test]
fn mep_15_zacian_limit_break_prize_threshold() {
    let mut board = empty_board();
    board[0] = pmon("MEP 15", &["Psychic Energy", "Fire Energy"]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Psychic
    let mut p4 = Position::on(board);
    p4.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g4 = p4.game();
    g4.act(ATTACK_0);
    assert_eq!(g4.damage(OPP), 50);

    let mut p3 = Position::on(board);
    p3.prizes[1] = cards(&["Psychic Energy"; 3]);
    let mut g3 = p3.game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 140);
}

#[test]
fn mep_18_cottonee_collect_draws_one() {
    let mut board = empty_board();
    board[0] = pmon("MEP 18", &["Psychic Energy"]);
    board[OPP] = pmon("MEP 20", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand(), vec![id("Fire Energy")]);
}

#[test]
fn mep_19_whimsicott_healing_fluff_and_uturn() {
    let mut board = empty_board();
    board[0] = pmon("MEP 19", &["Psychic Energy"]).under_card(printed("MEP 18"));
    board[OWN_BENCH] = pmon("MEP 11", &[]).dmg(250);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Psychic
    let mut g = Position::on(board).game();

    // Healing Fluff clears all 250 damage from bench.
    let mut heal = g.fork();
    heal.act(ATTACK_0);
    assert_eq!(heal.slot_choices(), vec![OWN_BENCH]);
    heal.act(target(OWN_BENCH));
    assert_eq!(heal.damage(OWN_BENCH), 0);

    // U-turn deals 50 and switches with bench.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("MEP", "11")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("MEP", "19")));
}

#[test]
fn mep_20_sneasel_plain_attacks() {
    let mut board = empty_board();
    board[0] = pmon("MEP 20", &["Darkness Energy", "Darkness Energy"]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Darkness
    let mut g = Position::on(board).game();
    let mut a0 = g.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn mep_21_weavile_retaliatory_claw_remaining_hp_threshold() {
    // 90 HP - 30 dmg = 60 remaining (> 50) -> 20 damage.
    let mut b60 = empty_board();
    b60[0] = pmon("MEP 21", &["Darkness Energy", "Darkness Energy"])
        .under_card(printed("MEP 20"))
        .dmg(30);
    b60[OPP] = pmon("MEP 11", &[]);
    let mut g60 = Position::on(b60).game();
    g60.act(ATTACK_0);
    assert_eq!(g60.damage(OPP), 20);

    // 90 HP - 40 dmg = 50 remaining (<= 50) -> 190 damage.
    let mut b50 = empty_board();
    b50[0] = pmon("MEP 21", &["Darkness Energy", "Darkness Energy"])
        .under_card(printed("MEP 20"))
        .dmg(40);
    b50[OPP] = pmon("MEP 11", &[]);
    let mut g50 = Position::on(b50).game();
    g50.act(ATTACK_0);
    assert_eq!(g50.damage(OPP), 190);
}

#[test]
fn mep_22_charcadet_gather_strength_and_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("MEP 22", &["Fire Energy"]);
    board[OPP] = pmon("MEP 11", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    g.settle();
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(sorted(g.revealed()), ids(&["Fire Energy", "Water Energy"]));

    // Empty deck: no search prompt or shuffle.
    let mut empty = Position::on(board);
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn mep_26_meloetta_soothing_melody_targets_psychic_bench() {
    let mut board = empty_board();
    board[0] = pmon("MEP 26", &["Psychic Energy", "Fire Energy"]);
    board[OWN_BENCH] = pmon("MEP 18", &[]).dmg(50); // Psychic bench
    board[OWN_BENCH + 1] = pmon("MEP 20", &[]).dmg(50); // Darkness bench (ineligible)
    board[OPP] = pmon("MEP 11", &[]);
    let mut g = Position::on(board).game();

    let mut heal = g.fork();
    heal.act(ATTACK_0);
    assert_eq!(heal.slot_choices(), vec![OWN_BENCH]);
    heal.act(target(OWN_BENCH));
    assert_eq!(heal.damage(OWN_BENCH), 0);
    assert_eq!(heal.damage(OWN_BENCH + 1), 50);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn mep_28_celebratory_fanfare_heals_and_ends_turn() {
    // Undamaged board: stadium ability is not legal.
    let mut clean = empty_board();
    clean[0] = pmon("MEP 18", &[]);
    clean[OPP] = pmon("MEP 18", &[]);
    let mut pc = Position::on(clean);
    pc.stadium = Some((printed("MEP 28"), Seat::P0));
    let cg = pc.game();
    assert!(!cg.legal(STADIUM_ACTION));

    // Damaged board: heals 10 from each own Pokemon and ends turn immediately.
    let mut board = empty_board();
    board[0] = pmon("MEP 18", &[]).dmg(20);
    board[OWN_BENCH] = pmon("MEP 20", &[]).dmg(10);
    board[OPP] = pmon("MEP 18", &[]).dmg(20);
    let mut pos = Position::on(board);
    pos.stadium = Some((printed("MEP 28"), Seat::P0));
    let mut g = pos.game();
    assert!(g.legal(STADIUM_ACTION));
    g.act(STADIUM_ACTION);
    assert_eq!(g.damage(0), 10);
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.state.active_seat(), Seat::P1);
}

#[test]
fn mep_32_mega_gardevoir_ex_overflowing_wishes_and_mega_symphonia() {
    let mut board = empty_board();
    board[0] = pmon("MEP 32", &["Psychic Energy"]).under(&["Kirlia", "Ralts"]);
    board[OWN_BENCH] = pmon("MEP 18", &[]);
    board[OWN_BENCH + 1] = pmon("MEP 26", &[]);
    board[OPP] = pmon("MEP 11", &[]); // 280 HP, neutral to Psychic
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Psychic Energy", "Psychic Energy"]);
    let mut g = pos.game();

    // Overflowing Wishes attaches up to 1 Basic Psychic Energy to each distinct bench slot, then shuffles.
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH, OWN_BENCH + 1]);
    g.act(target(OWN_BENCH));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH + 1]);
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Psychic Energy"));
    assert!(g.settle() >= 1);
    assert_eq!(g.energy(OWN_BENCH), vec![id("Psychic Energy")]);
    assert_eq!(g.energy(OWN_BENCH + 1), vec![id("Psychic Energy")]);

    // Mega Symphonia: 3 Psychic Energy across own board * 50 = 150 damage.
    let mut b2 = empty_board();
    b2[0] = pmon("MEP 32", &["Psychic Energy"]).under(&["Kirlia", "Ralts"]);
    b2[OWN_BENCH] = pmon("MEP 18", &["Psychic Energy", "Psychic Energy"]);
    b2[OPP] = pmon("MEP 11", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 150);
}

#[test]
fn mep_34_mega_meganium_ex_aliases_asc_10() {
    assert_eq!(pid("MEP", "34"), pid("ASC", "10"));
}

#[test]
fn mep_35_mega_emboar_ex_deals_320_and_60_recoil() {
    let mut g = Position::vs(
        pmon("MEP 35", &["Fire Energy"; 3]).under(&["Tepig"]),
        mon("Latias ex", &[]),
    )
    .game();
    let def = &g.spec.card_defs[pid("MEP", "35").0 as usize];
    assert_eq!(def.prize_value, 3);
    assert!(def.has_rule_box);
    assert_ne!(def.trait_mask & crate::traits::TRAIT_MEGA, 0);
    g.act(ATTACK_0);
    assert!(g.slot_def(OPP).is_none());
    assert_eq!(g.damage(0), 60);
    assert_eq!(g.view().own_prizes_len, 4);
}

#[test]
fn mep_36_mega_feraligatr_ex_doubles_only_against_damaged_active() {
    let mut clean = Position::vs(
        pmon("MEP 36", &["Water Energy"; 3]).under(&["Totodile"]),
        mon("Latias ex", &[]),
    )
    .game();
    let def = &clean.spec.card_defs[pid("MEP", "36").0 as usize];
    assert_eq!(def.prize_value, 3);
    assert!(def.has_rule_box);
    assert_ne!(def.trait_mask & crate::traits::TRAIT_MEGA, 0);
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 200);

    let mut damaged = Position::vs(
        pmon("MEP 36", &["Water Energy"; 3]).under(&["Totodile"]),
        mon("Latias ex", &[]).dmg(10),
    )
    .game();
    damaged.act(ATTACK_0);
    assert!(damaged.slot_def(OPP).is_none());
    assert_eq!(damaged.view().own_prizes_len, 4);
}

#[test]
fn mep_37_bulbasaur_leech_seed_deals_10_and_heals_10() {
    let mut g = Position::vs(
        pmon("MEP 37", &["Grass Energy"]).dmg(20),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (10, 10));

    let mut full = Position::vs(pmon("MEP 37", &["Grass Energy"]), mon("Latias ex", &[])).game();
    full.act(ATTACK_0);
    assert_eq!((full.damage(OPP), full.damage(0)), (10, 0));
}

#[test]
fn mep_39_squirtle_bubble_paralyzes_only_on_heads() {
    for (heads, paralyzed) in [(true, true), (false, false)] {
        let mut g =
            Position::vs(pmon("MEP 39", &["Water Energy"]), mon("Latias ex", &[])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 10);
        assert_eq!(g.conditions(OPP) & COND_PARALYZED != 0, paralyzed);
    }
}

#[test]
fn mep_41_chimchar_fury_swipes_scales_with_three_flips() {
    for (coins, expected) in [
        ([HEADS, HEADS, HEADS], 60),
        ([HEADS, TAILS, HEADS], 40),
        ([TAILS, HEADS, TAILS], 20),
        ([TAILS, TAILS, TAILS], 0),
    ] {
        let mut g = Position::vs(
            pmon("MEP 41", &["Fire Energy"; 2]),
            mon("Latias ex", &[]),
        )
        .game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "coins {coins:?}");
    }
}

#[test]
fn mep_44_litten_fire_fang_deals_20_and_burns() {
    let mut g = Position::vs(pmon("MEP 44", &["Fire Energy"; 2]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    assert_ne!(g.conditions(OPP) & COND_BURNED, 0);
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    g.flip(false);
    assert_eq!(g.damage(OPP), 40, "20 attack + 20 burn checkup");
}

#[test]
fn mep_45_popplio_disarming_voice_deals_20_and_confuses() {
    let mut g = Position::vs(pmon("MEP 45", &["Water Energy"; 2]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn mep_50_tepig_ember_deals_40_and_discards_chosen_energy() {
    let mut g = Position::vs(
        pmon("MEP 50", &["Fire Energy", "Fire Energy", "Water Energy"]),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.energy(0), [id("Fire Energy"); 2]);
    assert!(g.discard().contains(&id("Water Energy")));
}

#[test]
fn mep_51_oshawott_razor_shell_adds_30_on_heads() {
    for (heads, expected) in [(true, 40), (false, 10)] {
        let mut g =
            Position::vs(pmon("MEP 51", &["Water Energy"; 2]), mon("Latias ex", &[])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn mep_53_scorbunny_double_kick_scales_with_two_flips() {
    for (coins, expected) in [
        ([HEADS, HEADS], 40),
        ([HEADS, TAILS], 20),
        ([TAILS, HEADS], 20),
        ([TAILS, TAILS], 0),
    ] {
        let mut g = Position::vs(
            pmon("MEP 53", &["Fire Energy"; 2]),
            mon("Latias ex", &[]),
        )
        .game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "coins {coins:?}");
    }
}

#[test]
fn mep_40_to_56_vanilla_starters_deal_printed_damage() {
    for (printing, energy, expected) in [
        ("MEP 40", &["Grass Energy"; 3][..], 60),
        ("MEP 42", &["Water Energy"; 1][..], 20),
        ("MEP 43", &["Grass Energy"; 2][..], 20),
        ("MEP 46", &["Grass Energy"; 2][..], 30),
        ("MEP 47", &["Fire Energy"; 3][..], 40),
        ("MEP 48", &["Water Energy"; 3][..], 50),
        ("MEP 49", &["Grass Energy"; 1][..], 20),
        ("MEP 52", &["Grass Energy"; 2][..], 40),
        ("MEP 54", &["Water Energy"; 3][..], 40),
        ("MEP 55", &["Grass Energy"; 1][..], 20),
        ("MEP 56", &["Fire Energy"; 1][..], 20),
    ] {
        let mut g = Position::vs(pmon(printing, energy), mon("Latias ex", &[])).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{printing}");
    }
}

// Behavior tests for slice `MEP_03_57_85`.
// Uses `crate::test_harness::*` and never hard-codes numeric `CardDefId`s.

#[test]
fn mep_57_mudkip_deals_40_for_two_water() {
    let mut g = Position::vs(
        pmon("MEP 57", &["Water Energy", "Water Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn mep_58_chespin_pin_missile_single_hit_scales_with_heads() {
    for (coins, expected) in [
        ([TAILS, TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, HEADS, TAILS], 20),
        ([HEADS, HEADS, HEADS, HEADS], 40),
    ] {
        let mut g = Position::vs(
            pmon("MEP 58", &["Grass Energy", "Psychic Energy"]),
            mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
        )
        .game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn mep_59_fennekin_deals_30_for_fire_colorless() {
    let mut g = Position::vs(
        pmon("MEP 59", &["Fire Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn mep_60_froakie_deals_20_for_two_colorless() {
    let mut g = Position::vs(
        pmon("MEP 60", &["Psychic Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn mep_61_sprigatito_deals_40_for_grass_two_colorless() {
    let mut g = Position::vs(
        pmon("MEP 61", &["Grass Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn mep_62_fuecoco_flamethrower_deals_70_and_discards_one_energy() {
    let mut g = Position::vs(
        pmon("MEP 62", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn mep_63_quaxly_deals_30_for_water_colorless() {
    let mut g = Position::vs(
        pmon("MEP 63", &["Water Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn mep_64_serperior_regal_command_and_solar_coiling() {
    // Regal Command: 20 per own Pokemon in play (Active + 2 Bench = 60).
    let mut board = empty_board();
    board[0] = pmon("MEP 64", &["Grass Energy", "Grass Energy", "Grass Energy"]).under(&["Servine", "Snivy"]);
    board[OWN_BENCH] = pmon("MEP 57", &[]);
    board[OWN_BENCH + 1] = pmon("MEP 59", &[]);
    board[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);

    // Solar Coiling without Rosa's Encouragement in discard: 100 damage.
    let mut g_base = Position::vs(
        pmon("MEP 64", &["Grass Energy", "Grass Energy", "Grass Energy"]).under(&["Servine", "Snivy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g_base.act(ATTACK_1);
    assert_eq!(g_base.damage(OPP), 100);

    // Solar Coiling with Rosa's Encouragement in discard: 250 damage.
    let mut pos = Position::vs(
        pmon("MEP 64", &["Grass Energy", "Grass Energy", "Grass Energy"]).under(&["Servine", "Snivy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos.discard[0] = vec![card("Rosa's Encouragement")];
    let mut g_boosted = pos.game();
    g_boosted.act(ATTACK_1);
    assert_eq!(g_boosted.damage(OPP), 250);
}

#[test]
fn mep_76_crobat_nighttime_maneuvers_and_poison_sound_wave() {
    // Ability requires Active Spot.
    let mut bench_board = empty_board();
    bench_board[0] = pmon("MEP 57", &[]);
    bench_board[OWN_BENCH] = pmon("MEP 76", &[]).under(&["Golbat", "Zubat"]);
    bench_board[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);
    let g_bench = Position::on(bench_board).game();
    assert!(!g_bench.legal(ability(OWN_BENCH)));

    // Active Crobat searches deck for 1 card, shuffles, and puts it on top.
    let mut pos = Position::vs(
        pmon("MEP 76", &["Darkness Energy"]).under(&["Golbat", "Zubat"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos.deck[0] = vec![card("Fire Energy"), card("Water Energy")];
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    g.settle();
    assert_eq!(g.deck_len(), deck_before);
    assert_eq!(g.conditions(OPP), 0);

    // Poison Sound Wave: 80 damage + 10 Poison Checkup damage + Confused and Poisoned.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.conditions(OPP) & (COND_CONFUSED | COND_POISONED), COND_CONFUSED | COND_POISONED);
}

#[test]
fn mep_80_fennekin_call_for_family_and_steady_firebreathing() {
    // Full Bench skips search and shuffle.
    let mut full = empty_board();
    full[0] = pmon("MEP 80", &["Psychic Energy"]);
    for i in 0..5 {
        full[OWN_BENCH + i] = pmon("MEP 57", &[]);
    }
    full[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);
    let mut pos_full = Position::on(full);
    pos_full.deck[0] = vec![printed("MEP 57")];
    pos_full.pad = Pad::Discard;
    let mut g_full = pos_full.game();
    g_full.act(ATTACK_0);
    assert_eq!(g_full.settle(), 0);
    assert_eq!(g_full.deck_len(), 1);

    // Empty deck skips search and shuffle.
    let mut pos_empty = Position::vs(
        pmon("MEP 80", &["Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos_empty.pad = Pad::Discard;
    let mut g_empty = pos_empty.game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.settle(), 0);

    // Normal search benches up to 2 Basics and shuffles.
    let mut pos = Position::vs(
        pmon("MEP 80", &["Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos.deck[0] = vec![printed("MEP 57"), printed("MEP 61")];
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("MEP", "57")));
    g.act(choose_def(pid("MEP", "61")));
    let shuffles = g.settle();
    assert_eq!(shuffles, 1);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("MEP", "57")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("MEP", "61")));

    // Second attack: [R] deals 10.
    let mut g_atk = Position::vs(
        pmon("MEP 80", &["Fire Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g_atk.act(ATTACK_1);
    assert_eq!(g_atk.damage(OPP), 10);
}

#[test]
fn mep_83_slowbro_all_out_checks_empty_hand() {
    // Non-empty hand: 50 damage.
    let mut pos_hand = Position::vs(
        pmon("MEP 83", &["Psychic Energy"]).under(&["Slowpoke"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos_hand.hand[0] = vec![card("Psychic Energy")];
    let mut g_hand = pos_hand.game();
    g_hand.act(ATTACK_0);
    assert_eq!(g_hand.damage(OPP), 50);

    // Empty hand: 210 damage.
    let mut g_empty = Position::vs(
        pmon("MEP 83", &["Psychic Energy"]).under(&["Slowpoke"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.damage(OPP), 210);
}

// Uses `crate::test_harness::*`.

#[test]
fn mep_89_thunderous_fist_and_zepto_turn() {
    let mut g = Position::vs(
        pmon("MEP 89", &["Lightning Energy", "Lightning Energy", "Lightning Energy"]),
        mon("Charmander", &[]),
    )
    .game();
    // 3 Lightning energy -> 180 damage; Charmander is KO'd? Check damage or use high-HP target.
    g.act(ATTACK_0);
    g.settle();
    assert!(g.view().board[OPP].is_none());

    let mut b = empty_board();
    b[0] = pmon("MEP 89", &["Lightning Energy", "Lightning Energy", "Lightning Energy"]);
    b[OWN_BENCH] = pmon("SFA 50", &[]);
    b[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut g2 = Position::on(b).game();
    g2.act(ATTACK_1);
    g2.act(target(OWN_BENCH));
    g2.settle();
    assert_eq!(g2.damage(OPP), 150);
    assert_eq!(g2.slot_def(0), Some(pid("SFA", "50")));
    assert_eq!(g2.slot_def(OWN_BENCH), Some(pid("MEP", "89")));

    // Empty bench: Zepto Turn still deals 150 with no switch prompt.
    let mut g3 = Position::vs(
        pmon("MEP 89", &["Lightning Energy", "Lightning Energy", "Lightning Energy"]),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.settle();
    assert_eq!(g3.damage(OPP), 150);
    assert_eq!(g3.slot_def(0), Some(pid("MEP", "89")));
}

#[test]
fn mep_94_scale_up_and_mega_drain() {
    let five = Position::vs(
        pmon(
            "MEP 94",
            &[
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
            ],
        )
        .under(&["Exeggcute"])
        .dmg(40),
        mon("Charmander", &[]),
    )
    .game();
    assert_eq!(five.state.effective_hp(&five.spec, 0), 150);

    let mut six = Position::vs(
        pmon(
            "MEP 94",
            &[
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
                "Grass Energy",
            ],
        )
        .under(&["Exeggcute"])
        .dmg(70),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    assert_eq!(six.state.effective_hp(&six.spec, 0), 400);
    six.act(ATTACK_0);
    six.settle();
    assert_eq!(six.damage(OPP), 150);
    assert_eq!(six.damage(0), 20);
}

#[test]
fn mep_96_97_98_flapping_abilities_and_attacks() {
    // Missing one bird -> Fiery Flapping is illegal.
    let mut missing = empty_board();
    missing[0] = pmon("MEP 96", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    missing[OWN_BENCH] = pmon("MEP 97", &[]);
    missing[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut pm = Position::on(missing);
    pm.hand[0] = cards(&["Fire Energy"]);
    let g_missing = pm.game();
    assert!(!g_missing.legal(ability(0)));

    // Full trio present -> Moltres attaches Fire Energy and Fire Spin discards 2.
    let mut trio = empty_board();
    trio[0] = pmon("MEP 96", &["Fire Energy", "Fire Energy"]);
    trio[OWN_BENCH] = pmon("MEP 97", &[]);
    trio[OWN_BENCH + 1] = pmon("MEP 98", &[]);
    trio[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut pt = Position::on(trio);
    pt.hand[0] = cards(&["Fire Energy"]);
    let mut g = pt.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    assert_eq!(g.energy(0).len(), 3);
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    g.settle();
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.energy(0).len(), 1);

    // Articuno Hail: 30 to Active (with W/R) and 30 to each Bench (no W/R).
    let mut b_art = empty_board();
    b_art[0] = pmon("MEP 97", &["Water Energy", "Water Energy", "Psychic Energy"]);
    b_art[OPP] = mon("Charmander", &[]); // weak to Water -> 60
    b_art[OPP_BENCH] = mon("Charmander", &[]); // Bench -> 30 (no W/R)
    let mut g_art = Position::on(b_art).game();
    g_art.act(ATTACK_0);
    g_art.settle();
    assert_eq!(g_art.damage(OPP), 60);
    assert_eq!(g_art.damage(OPP_BENCH), 30);

    // Zapdos Thundering Lightning: 210 to Active, 60 recoil to self.
    let mut g_zap = Position::vs(
        pmon(
            "MEP 98",
            &[
                "Lightning Energy",
                "Lightning Energy",
                "Lightning Energy",
                "Psychic Energy",
            ],
        ),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g_zap.act(ATTACK_0);
    g_zap.settle();
    assert_eq!(g_zap.damage(OPP), 210);
    assert_eq!(g_zap.damage(0), 60);
}

#[test]
fn mep_101_share_happiness_heals_damaged_slot() {
    let healthy = Position::vs(
        pmon("MEP 101", &[]).under(&["Nidoran♀"]),
        mon("Charmander", &[]),
    )
    .game();
    assert!(!healthy.legal(ability(0)));

    let mut b = empty_board();
    b[0] = pmon("MEP 101", &[]).under(&["Nidoran♀"]);
    b[OWN_BENCH] = pmon("SFA 50", &[]).dmg(50);
    b[OPP] = mon("Charmander", &[]);
    let mut g = Position::on(b).game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 20);
    assert!(!g.legal(ability(0)));
}

#[test]
fn mep_102_call_for_family() {
    let mut p = Position::vs(pmon("MEP 102", &["Psychic Energy"]), mon("Charmander", &[]));
    p.deck[0] = vec![printed("SFA 50"), card("Charmander"), card("Psychic Energy")];
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("SFA", "50")));
    g.act(choose("Charmander"));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SFA", "50")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Charmander")));

    // Empty deck: no prompt or shuffle.
    let mut p_empty = Position::vs(pmon("MEP 102", &["Psychic Energy"]), mon("Charmander", &[]));
    p_empty.pad = Pad::Discard;
    p_empty.deck[0] = vec![];
    let mut g_empty = p_empty.game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.settle(), 0);
}

#[test]
fn mep_103_rapid_draw_and_electrobullet() {
    let mut p = Position::vs(
        pmon("MEP 103", &["Lightning Energy", "Psychic Energy"]),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    );
    p.deck[0] = cards(&["Grass Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.hand().len(), 1);

    let mut b = empty_board();
    b[0] = pmon("MEP 103", &["Lightning Energy", "Psychic Energy"]);
    b[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    b[OPP_BENCH] = pmon("SFA 50", &[]);
    let mut g2 = Position::on(b).game();
    g2.act(ATTACK_1);
    g2.act(target(OPP_BENCH));
    g2.settle();
    assert_eq!(g2.damage(OPP), 50);
    assert_eq!(g2.damage(OPP_BENCH), 20);
}

#[test]
fn mep_104_empower_and_psydrive() {
    let mut b = empty_board();
    b[0] = pmon("MEP 104", &["Psychic Energy", "Psychic Energy", "Lightning Energy"]);
    b[OWN_BENCH] = pmon("SFA 50", &[]);
    b[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut p = Position::on(b);
    p.discard[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = p.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    g.settle();
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy", "Water Energy"]));

    let mut g2 = Position::vs(
        pmon("MEP 104", &["Psychic Energy", "Psychic Energy", "Lightning Energy"]),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.act(choose("Lightning Energy"));
    g2.settle();
    assert_eq!(g2.damage(OPP), 120);
    assert_eq!(g2.energy(0), ids(&["Psychic Energy", "Psychic Energy"]));
}

#[test]
fn mep_105_mew_psychic_scales_with_opp_energy() {
    let mut g = Position::vs(
        pmon("MEP 105", &["Psychic Energy", "Psychic Energy"]),
        mon("Mega Dragonite ex", &["Fire Energy", "Water Energy", "Grass Energy"])
            .under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(OPP), 130); // 10 + 40 * 3
}

#[test]
fn mep_107_pika_pika_parade_and_thunderbolt() {
    let mut p = Position::vs(
        pmon("MEP 107", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]),
    );
    p.deck[0] = vec![printed("SFA 50"), card("Charmander"), card("Psychic Energy")];
    let mut g = p.game();
    let mut g_bolt = g.fork();
    g.act(ATTACK_0);
    g.act(choose_def(pid("SFA", "50")));
    g.act(choose("Charmander"));
    g.act(Action::Done);
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("SFA", "50")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(id("Charmander")));

    g_bolt.act(ATTACK_1);
    g_bolt.settle();
    assert_eq!(g_bolt.damage(OPP), 200);
    assert!(g_bolt.energy(0).is_empty());
}

#[test]
fn mep_108_espeon_ex_solar_beatdown() {
    let mut b = empty_board();
    b[0] = pmon("MEP 108", &["Psychic Energy", "Fire Energy"]).under(&["Eevee"]);
    b[OWN_BENCH] = pmon("SFA 50", &[]);
    b[OWN_BENCH + 1] = mon("Charmander", &[]);
    b[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(OPP), 90); // 30 * 3
}

#[test]
fn mep_109_zip_zap_frenzy_and_thunder() {
    let mut b = empty_board();
    b[0] = pmon("MEP 109", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]);
    b[OWN_BENCH] = pmon("SFA 50", &[]);
    b[OPP] = mon("Mega Dragonite ex", &[]).under(&["Dragonair", "Dratini"]);
    let mut p = Position::on(b);
    p.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = p.game();
    let mut g_thunder = g.fork();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(target(0));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));
    g.settle();
    assert_eq!(g.energy(0).len(), 4);
    assert_eq!(g.energy(OWN_BENCH), ids(&["Water Energy"]));

    g_thunder.act(ATTACK_1);
    g_thunder.settle();
    assert_eq!(g_thunder.damage(OPP), 200);
    assert_eq!(g_thunder.damage(0), 30);
}

#[test]
fn mep_110_umbreon_ex_evolves_from_eevee_and_gives_two_prizes() {
    let g = Position::vs(
        pmon("MEP 110", &["Darkness Energy", "Psychic Energy"]).under(&["Eevee"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    let def = g.spec.def(pid("MEP", "110"));
    assert_eq!(def.hp, 270);
    assert_eq!(def.prize_value, 2);
    assert!(def.has_rule_box);
    assert_eq!(def.weakness, Some(Element::Grass));
    assert_eq!(def.resistance, None);
    assert_eq!(def.retreat_cost, 2);
    assert_eq!(def.evolves_from_species, Some(def_of_printing("SFA", "50").species_id));
}

#[test]
fn mep_110_umbreon_ex_lunatic_claw_scales_only_on_damaged_active() {
    let mut clean = Position::vs(
        pmon("MEP 110", &["Darkness Energy", "Psychic Energy"]).under(&["Eevee"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 100);

    let mut damaged = Position::vs(
        pmon("MEP 110", &["Darkness Energy", "Psychic Energy"]).under(&["Eevee"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]).dmg(10),
    )
    .game();
    damaged.act(ATTACK_0);
    assert_eq!(damaged.damage(OPP), 250); // 10 existing + 240
}

#[test]
fn mep_110_umbreon_ex_lunatic_claw_applies_weakness() {
    let mut pos = Position::vs(
        pmon("MEP 110", &["Darkness Energy", "Psychic Energy"]).under(&["Eevee"]),
        pmon("TWM 95", &[]), // Munkidori: 110 HP, weak Darkness
    );
    pos.board[OPP_BENCH] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.slot_def(OPP).is_none()); // 100 * 2 = 200 KOs Munkidori
    assert_eq!(g.view().own_prizes_len, 5);
}

#[test]
fn mep_115_spritzee_sweet_scent_heals_chosen_own_slot_and_ram_deals_10() {
    let mut board = empty_board();
    board[0] = pmon("MEP 115", &["Psychic Energy"]).dmg(40);
    board[OWN_BENCH] = pmon("MEP 115", &[]).dmg(20);
    board[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);

    for (healed, expected) in [(0, (10, 20)), (OWN_BENCH, (40, 0))] {
        let mut g = Position::on(board).game();
        g.act(ATTACK_0);
        assert!(!g.legal(target(OPP)));
        g.act(target(healed));
        assert_eq!((g.damage(0), g.damage(OWN_BENCH)), expected);
    }

    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn mep_117_kyogre_waterfall_and_distinct_from_meg_34() {
    let mut g = Position::vs(
        pmon("MEP 117", &["Water Energy", "Psychic Energy"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    assert_ne!(pid("MEP", "117"), pid("MEG", "34"));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn mep_117_kyogre_brutal_whirlpool_requires_legendary_stadium_and_skips_bench_wr() {
    let mut board = empty_board();
    board[0] = pmon("MEP 117", &["Water Energy", "Water Energy", "Psychic Energy"]);
    board[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);
    board[OPP_BENCH] = pmon("DLR 20", &[]); // Magmar: 90 HP, weak Water
    board[OPP_BENCH + 1] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);

    let mut no_stad = Position::on(board).game();
    no_stad.act(ATTACK_1);
    assert_eq!(no_stad.damage(OPP), 100);
    assert_eq!(no_stad.damage(OPP_BENCH), 0);
    assert_eq!(no_stad.damage(OPP_BENCH + 1), 0);

    let mut with_stad = Position::on(board);
    with_stad.hand[0] = vec![printed("DLR 94"), printed("DLR 95")]; // Legendary Pyroduct + partner
    let mut sg = with_stad.game();
    sg.act(Action::PlayTrainer {
        def_id: pid("DLR", "94"),
    });
    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 100);
    assert_eq!(sg.damage(OPP_BENCH), 50); // no Water weakness on Bench (would be 100/KO)
    assert_eq!(sg.damage(OPP_BENCH + 1), 0); // Tera shields Benched Dragapult ex from attack damage
}
