//! `MEG` card behavior tests.

use crate::test_harness::*;

#[test]
fn meg_4_exeggcute_attaches_basic_grass_and_skips_empty_deck() {
    let grass = id("Grass Energy");
    let mut g = Position {
        deck: [vec![card("Grass Energy"), card("Fire Energy")], vec![]],
        ..Position::vs(pmon("MEG 4", &["Psychic Energy"]), mon("Mega Kangaskhan ex", &[]))
    }
    .game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&grass));
    assert!(!g.choices().contains(&id("Fire Energy")));
    g.act(choose("Grass Energy"));
    g.settle();
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Psychic Energy"]));
    assert_eq!(g.revealed(), vec![grass]);

    let mut empty = Position {
        pad: Pad::Discard,
        ..Position::vs(pmon("MEG 4", &["Psychic Energy"]), mon("Mega Kangaskhan ex", &[]))
    }
    .game();
    empty.act(ATTACK_0);
    assert_eq!(empty.settle(), 0);
    assert_eq!(empty.energy(0), ids(&["Psychic Energy"]));
}

#[test]
fn meg_5_exeggutor_guard_press_and_stomping_wood() {
    let mut g = Position::vs(
        pmon("MEG 5", &["Grass Energy", "Grass Energy", "Psychic Energy"])
            .under_printings(["MEG 4"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    // Stomping Wood: 60 + 2 * 30 = 120.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);

    // Guard Press: 30 damage and reduces incoming attack damage by 30 after W/R.
    let mut g2 = Position::vs(
        pmon("MEG 5", &["Grass Energy"]).under_printings(["MEG 4"]),
        pmon("MEG 26", &["Fire Energy"]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 30);
    assert_eq!(g2.state.phase(), Phase::Main);
    assert_eq!(g2.state.chooser(), Seat::P1);
    g2.act_p1(ATTACK_0);
    g2.flip(true); // Scorbunny heads: 30 * 2 (Fire weakness) - 30 (Guard Press) = 30.
    assert_eq!(g2.damage(0), 30);
}

#[test]
fn meg_6_tangela_poisons_and_meg_7_tangrowth_heals_and_extra_energy() {
    let mut g = Position::vs(
        pmon("MEG 6", &["Grass Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_POISONED);

    let mut g_base = Position::vs(
        pmon(
            "MEG 7",
            &[
                "Grass Energy",
                "Grass Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under_printings(["MEG 6"])
        .dmg(40),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    // Absorb heals 30 from Tangrowth and deals 30.
    g_base.act(ATTACK_0);
    assert_eq!(g_base.damage(0), 10);
    assert_eq!(g_base.damage(OPP), 30);

    // Only 1 extra energy (5 vs cost 4): 120 damage.
    let mut g_one = Position::vs(
        pmon(
            "MEG 7",
            &[
                "Grass Energy",
                "Grass Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under_printings(["MEG 6"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_one.act(ATTACK_1);
    assert_eq!(g_one.damage(OPP), 120);

    // 2 extra energy (6 vs cost 4): 260 damage.
    let mut g_two = Position::vs(
        pmon(
            "MEG 7",
            &[
                "Grass Energy",
                "Grass Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
                "Psychic Energy",
            ],
        )
        .under_printings(["MEG 6"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_two.act(ATTACK_1);
    assert_eq!(g_two.damage(OPP), 260);
}

#[test]
fn meg_11_shuckle_requires_grass_energy_and_damaged_target() {
    let no_grass = Position::vs(
        pmon("MEG 11", &["Psychic Energy"]).dmg(30),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    assert!(!no_grass.legal(ability(0)));

    let healthy = Position::vs(
        pmon("MEG 11", &["Grass Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    assert!(!healthy.legal(ability(0)));

    let mut board = empty_board();
    board[0] = pmon("MEG 11", &["Grass Energy"]);
    board[OWN_BENCH] = mon("Mega Kangaskhan ex", &[]).dmg(40);
    board[OPP] = mon("Mega Kangaskhan ex", &[]);
    let mut g = Position::on(board).game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 10);
    assert!(!g.legal(ability(0)));
}

#[test]
fn meg_13_seedot_heals_self_even_at_zero_damage() {
    let mut damaged = Position::vs(
        pmon("MEG 13", &["Psychic Energy"]).dmg(30),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    damaged.act(ATTACK_0);
    assert_eq!(damaged.damage(0), 10);

    let mut full = Position::vs(
        pmon("MEG 13", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    full.act(ATTACK_0);
    assert_eq!(full.damage(0), 0);
}

#[test]
fn meg_15_shiftry_reversing_gust_and_perplex() {
    let mut board = empty_board();
    board[0] = pmon("MEG 15", &["Grass Energy", "Psychic Energy"])
        .under_printings(["MEG 14", "MEG 13"]);
    board[OPP] = mon("Mega Kangaskhan ex", &["Lightning Energy"]);
    board[OPP_BENCH] = pmon("MEG 26", &[]);
    let mut heads = Position::on(board).game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.slot_choices(), vec![OPP, OPP_BENCH]);
    let opp_deck_before = heads.opp_view().own_deck_len;
    heads.act(target(OPP_BENCH));
    heads.settle();
    assert_eq!(heads.slot_def(OPP_BENCH), None);
    // +1 bounced Scorbunny, -1 P1 mandatory turn-start draw.
    assert_eq!(heads.opp_view().own_deck_len, opp_deck_before + 1 - 1);

    let mut tails = Position::on(board).game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert!(tails.slot_def(OPP_BENCH).is_some());

    let mut perplex = Position::on(board).game();
    perplex.act(ATTACK_1);
    assert_eq!(perplex.damage(OPP), 100);
    assert_eq!(perplex.conditions(OPP), COND_CONFUSED);
}

#[test]
fn meg_21_numel_and_meg_32_mantine_call_for_family() {
    for (printing, energy) in [("MEG 21", "Fire Energy"), ("MEG 32", "Psychic Energy")] {
        let mut g = Position {
            deck: [vec![printed("MEG 16"), printed("MEG 26")], vec![]],
            ..Position::vs(pmon(printing, &[energy]), mon("Mega Kangaskhan ex", &[]))
        }
        .game();
        g.act(ATTACK_0);
        assert!(g.choices().contains(&pid("MEG", "16")));
        g.act(choose_card(printed("MEG 16")));
        g.act(choose_card(printed("MEG 26")));
        g.settle();
        assert_eq!(g.slot_def(OWN_BENCH), Some(pid("MEG", "16")));
        assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("MEG", "26")));

        let mut empty = Position {
            pad: Pad::Discard,
            ..Position::vs(pmon(printing, &[energy]), mon("Mega Kangaskhan ex", &[]))
        }
        .game();
        empty.act(ATTACK_0);
        assert_eq!(empty.settle(), 0);
        assert_eq!(empty.slot_def(OWN_BENCH), None);
    }
}

#[test]
fn meg_25_volcanion_singe_and_backfire() {
    let mut singe = Position::vs(
        pmon("MEG 25", &["Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    singe.act(ATTACK_0);
    assert_eq!(singe.conditions(OPP), COND_BURNED);

    let mut backfire = Position::vs(
        pmon("MEG 25", &["Fire Energy", "Fire Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    backfire.act(ATTACK_1);
    assert_eq!(backfire.damage(OPP), 130);
    // MoveHostEnergy (max = 2) prompts per card to return 2 Fire Energy to hand.
    assert_eq!(backfire.choices(), ids(&["Fire Energy"]));
    backfire.act(choose("Fire Energy"));
    backfire.act(choose("Fire Energy"));
    assert_eq!(backfire.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(backfire.hand(), ids(&["Fire Energy", "Fire Energy"]));
}

#[test]
fn meg_30_centiskorch_coiling_crush_discards_from_opp_active_only() {
    let mut board = empty_board();
    board[0] = pmon("MEG 30", &["Psychic Energy", "Psychic Energy"]).under_printings(["MEG 29"]);
    board[OPP] = mon("Mega Kangaskhan ex", &["Lightning Energy", "Lightning Energy"]);
    board[OPP_BENCH] = pmon("MEG 26", &["Fire Energy"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(true);
    assert_eq!(g.damage(OPP), 50);
    assert!(g.energy(OPP).is_empty());
    assert_eq!(g.energy(OPP_BENCH), ids(&["Fire Energy"]));

    let mut one_heads = Position::on(board).game();
    one_heads.act(ATTACK_0);
    one_heads.flip(true);
    one_heads.flip(false);
    assert_eq!(one_heads.energy(OPP), ids(&["Lightning Energy"]));

    let mut zero_heads = Position::on(board).game();
    zero_heads.act(ATTACK_0);
    zero_heads.flip(false);
    zero_heads.flip(false);
    assert_eq!(
        zero_heads.energy(OPP),
        ids(&["Lightning Energy", "Lightning Energy"])
    );
}

#[test]
fn meg_33_corphish_take_down_deals_recoil_and_meg_37_clauncher_hits_50() {
    let mut g = Position::vs(
        pmon("MEG 33", &["Psychic Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);

    let mut cl = Position::vs(
        pmon("MEG 37", &["Water Energy", "Water Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    cl.act(ATTACK_0);
    assert_eq!(cl.damage(OPP), 50);
}

#[test]
fn meg_16_19_23_29_vanilla_attacks_match_printed_damage() {
    for (printing, energy, atk, expected) in [
        ("MEG 16", &["Psychic Energy"][..], ATTACK_0, 20),
        ("MEG 19", &["Psychic Energy"][..], ATTACK_0, 10),
        ("MEG 19", &["Fire Energy", "Psychic Energy"][..], ATTACK_1, 20),
        ("MEG 23", &["Fire Energy", "Psychic Energy"][..], ATTACK_0, 30),
        ("MEG 29", &["Fire Energy"][..], ATTACK_0, 10),
        (
            "MEG 29",
            &["Fire Energy", "Fire Energy", "Psychic Energy"][..],
            ATTACK_1,
            50,
        ),
    ] {
        let mut g = Position::vs(pmon(printing, energy), mon("Mega Kangaskhan ex", &[])).game();
        g.act(atk);
        assert_eq!(g.damage(OPP), expected, "{printing}");
    }
}

#[test]
fn meg_38_clawitzer_reloads_on_switch_and_discards_all_energy_on_attack() {
    let mut board = empty_board();
    board[0] = pmon("MEG 38", &["Water Energy", "Water Energy", "Water Energy"])
        .under_printings(["MEG 37"]);
    board[OWN_BENCH] = pmon("MEG 39", &[]);
    board[OPP] = pmon("MEG 39", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Switch", "Water Energy", "Water Energy", "Lightning Energy"]);
    let mut g = pos.game();

    // Moving Clawitzer Active -> Bench via Switch offers optional Fall Back to Reload.
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    assert_eq!(g.choices(), ids(&["Water Energy"]));
    g.act(choose("Water Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(OWN_BENCH).len(), 5);

    // Attacking with Aqua Launcher hits for 210 and discards all attached Energy.
    let mut board2 = empty_board();
    board2[0] = pmon("MEG 38", &["Water Energy", "Water Energy", "Water Energy"])
        .under_printings(["MEG 37"]);
    board2[OPP] = pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]);
    let mut g2 = Position::on(board2).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 210);
    assert!(g2.energy(0).is_empty());
}

#[test]
fn meg_39_sobble_surprise_attack_flips_once() {
    let mut g = Position::vs(
        pmon("MEG 39", &["Water Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn meg_40_drizzile_double_stab_flips_two_coins() {
    let base = Position::vs(
        pmon("MEG 40", &["Water Energy"]).under_printings(["MEG 39"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    for (coins, want) in [
        ([HEADS, HEADS], 60),
        ([HEADS, TAILS], 30),
        ([TAILS, HEADS], 30),
        ([TAILS, TAILS], 0),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), want);
    }
}

#[test]
fn meg_42_snom_hide_prevents_damage_and_effects_on_heads() {
    let mut g = Position::vs(
        pmon("MEG 42", &["Water Energy"]),
        pmon("MEG 53", &["Psychic Energy"]).under_printings(["MEG 52"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    // Opponent's Dazzle Blast deals 20 and Confuses, both must be prevented.
    assert_eq!(g.state.active_seat(), Seat::P1);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
    assert_eq!(g.conditions(0) & COND_CONFUSED, 0);
}

#[test]
fn meg_43_frosmoth_chilling_wings_wr_active_only_and_sleeps() {
    let mut board = empty_board();
    board[0] = pmon("MEG 43", &["Water Energy"]).under_printings(["MEG 42"]);
    board[OPP] = pmon("MEG 26", &[]); // Fire, weak Water, 70 HP
    board[OPP_BENCH] = pmon("MEG 26", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(OPP_BENCH), 20);
    assert_ne!(g.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn meg_44_eiscue_freezing_headbutt_paralyzes_on_heads() {
    let base = Position::vs(
        pmon("MEG 44", &["Psychic Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn meg_45_magnemite_and_46_magneton_attacks() {
    let mut g = Position::vs(
        pmon("MEG 45", &["Lightning Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("MEG 46", &["Lightning Energy"]).under_printings(["MEG 45"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g2.act(ATTACK_0);
    g2.flip(true);
    assert_eq!(g2.damage(OPP), 30);
    assert_ne!(g2.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn meg_52_helioptile_and_53_heliolisk_attacks() {
    let mut g = Position::vs(
        pmon("MEG 52", &["Lightning Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS]);
    assert_eq!(g.damage(OPP), 20);

    let mut g2 = Position::vs(
        pmon("MEG 53", &["Lightning Energy"]).under_printings(["MEG 52"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 20);
    assert_ne!(g2.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn meg_57_jynx_scales_with_opp_active_energy() {
    let mut g = Position::vs(
        pmon("MEG 57", &["Psychic Energy", "Psychic Energy"]),
        pmon("MEG 60", &["Water Energy", "Water Energy", "Water Energy"])
            .under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn meg_58_ralts_collect_and_59_kirlia_call_sign() {
    let mut pos = Position::vs(
        pmon("MEG 58", &["Psychic Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    );
    pos.deck[0] = cards(&["Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand(), ids(&["Water Energy"]));

    let mut pos2 = Position::vs(
        pmon("MEG 59", &["Psychic Energy"]).under_printings(["MEG 58"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    );
    pos2.deck[0] = cards(&["Ralts", "Kirlia", "Mega Gardevoir ex", "Water Energy"]);
    let mut g2 = pos2.game();
    g2.act(ATTACK_0);
    g2.act(choose("Ralts"));
    g2.act(choose("Kirlia"));
    g2.act(choose("Mega Gardevoir ex"));
    assert!(g2.settle() > 0);
    assert_eq!(sorted(g2.hand()), ids(&["Kirlia", "Mega Gardevoir ex", "Ralts"]));
}

#[test]
fn meg_60_mega_gardevoir_ex_overflowing_wishes_and_mega_symphonia() {
    // 0 Bench: Overflowing Wishes does nothing and does not shuffle.
    let mut pos0 = Position::vs(
        pmon("MEG 60", &["Psychic Energy"]).under_printings(["MEG 59", "MEG 58"]),
        pmon("MEG 44", &[]),
    );
    pos0.deck[0] = cards(&["Psychic Energy", "Psychic Energy"]);
    let mut g0 = pos0.game();
    g0.act(ATTACK_0);
    assert_eq!(g0.settle(), 0);

    // 2 Benched allies: attaches up to 1 Basic Psychic Energy to each distinct Bench slot, then shuffles.
    let mut board = empty_board();
    board[0] = pmon("MEG 60", &["Psychic Energy"]).under_printings(["MEG 59", "MEG 58"]);
    board[OWN_BENCH] = pmon("MEG 58", &[]);
    board[OWN_BENCH + 1] = pmon("MEG 62", &[]);
    board[OPP] = pmon("MEG 44", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Psychic Energy", "Psychic Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(choose("Psychic Energy"));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Psychic Energy"));
    assert!(g.settle() > 0);
    assert_eq!(g.energy(OWN_BENCH), ids(&["Psychic Energy"]));
    assert_eq!(g.energy(OWN_BENCH + 1), ids(&["Psychic Energy"]));

    // Mega Symphonia: 50 * total Psychic Energy across own board (1 + 2 = 3 -> 150).
    let mut b2 = empty_board();
    b2[0] = pmon("MEG 60", &["Psychic Energy"]).under_printings(["MEG 59", "MEG 58"]);
    b2[OWN_BENCH] = pmon("MEG 58", &["Psychic Energy", "Psychic Energy"]);
    b2[OPP] = pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 150);
}

#[test]
fn meg_62_spoink_triple_spin_flips_three_coins() {
    let base = Position::vs(pmon("MEG 62", &["Psychic Energy"]), pmon("MEG 44", &[])).game();
    for (coins, want) in [
        ([HEADS, HEADS, HEADS], 30),
        ([HEADS, TAILS, HEADS], 20),
        ([TAILS, TAILS, HEADS], 10),
        ([TAILS, TAILS, TAILS], 0),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), want);
    }
}

#[test]
fn meg_63_grumpig_energized_steps_attaches_from_top_4_and_shuffles_rest() {
    let mut board = empty_board();
    board[0] = pmon("MEG 39", &[]);
    board[OWN_BENCH] = pmon("MEG 62", &[]);
    board[OPP] = pmon("MEG 44", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("MEG 63")];
    pos.deck[0] = cards(&["Psychic Energy", "Water Energy", "Ralts", "Spoink"]);
    let mut g = pos.game();

    g.act(evolve("Grumpig", OWN_BENCH));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    g.act(choose("Psychic Energy"));
    g.act(target(0));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));
    g.act(Action::Done);
    assert!(g.settle() > 0);
    assert_eq!(g.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Water Energy"]));
}

#[test]
fn meg_64_xerneas_geo_gate_and_bright_horns_lock() {
    let mut pos = Position::vs(pmon("MEG 64", &["Psychic Energy"]), pmon("MEG 44", &[]));
    pos.deck[0] = cards(&["Ralts", "Spoink", "Sobble"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(sorted(g.choices()), ids(&["Ralts", "Spoink"]));
    g.act(choose("Ralts"));
    g.act(choose("Spoink"));
    g.act(Action::Done);
    assert!(g.settle() > 0);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("MEG", "58")));

    let mut g2 = Position::vs(
        pmon("MEG 64", &["Psychic Energy", "Psychic Energy", "Water Energy"]),
        pmon("MEG 60", &[]).under_printings(["MEG 59", "MEG 58"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 120);
    assert_eq!(g2.state.active_seat(), Seat::P1);
    g2.act_p1(Action::EndTurn);
    assert!(!g2.legal(ATTACK_1));
}

// `compile_standard_card_pool()` can resolve Crawdaunt's evolution base.

#[test]
fn meg_65_greavard_take_down_deals_recoil_without_wr() {
    let mut g = Position::vs(
        pmon("MEG 65", &["Psychic Energy", "Fighting Energy"]),
        pmon("MEG 94", &[]), // 270 HP Metal, neutral to Psychic
    )
    .game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn meg_70_onix_bind_paralyzes_only_on_heads() {
    let g = Position::vs(
        pmon("MEG 70", &["Fighting Energy", "Fighting Energy"]),
        pmon("MEG 94", &[]),
    )
    .game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);
    assert_eq!(heads.conditions(OPP), COND_PARALYZED);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 30);
    assert_eq!(tails.conditions(OPP), 0);
}

#[test]
fn meg_71_tyrogue_pow_pow_punching_free_coin_loop() {
    let g = Position::vs(pmon("MEG 71", &[]), pmon("MEG 94", &[])).game();

    let mut zero_heads = g.fork();
    zero_heads.act(ATTACK_0);
    zero_heads.resolve(&[TAILS]);
    assert_eq!(zero_heads.damage(OPP), 10);

    let mut two_heads = g.fork();
    two_heads.act(ATTACK_0);
    two_heads.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(two_heads.damage(OPP), 70);
}

#[test]
fn meg_79_toxicroak_reckless_charge_deals_recoil() {
    let mut g = Position::vs(
        pmon("MEG 79", &["Fighting Energy"]).under_printings(["MEG 78"]),
        pmon("MEG 94", &[]),
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn meg_81_stonjourner_stony_kick_skips_bench_wr_and_handles_no_bench() {
    let mut board = empty_board();
    board[0] = pmon(
        "MEG 81",
        &["Fighting Energy", "Fighting Energy", "Metal Energy"],
    );
    board[OPP] = pmon("MEG 94", &[]); // neutral to Fighting
    board[OPP_BENCH] = pmon("MEG 65", &[]); // Psychic, resists Fighting
    let mut g = Position::on(board).game();

    let mut kick = g.fork();
    kick.act(ATTACK_0);
    assert_eq!(kick.slot_choices(), vec![OPP_BENCH]);
    kick.act(target(OPP_BENCH));
    assert_eq!(kick.damage(OPP), 20);
    assert_eq!(kick.damage(OPP_BENCH), 20);

    // No opponent bench: Stony Kick deals Active damage with no target prompt.
    let mut solo = Position::vs(
        pmon("MEG 81", &["Fighting Energy"]),
        pmon("MEG 94", &[]),
    )
    .game();
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 20);

    // Boundless Power prevents attacking on the attacker's next turn.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(g.legal(ATTACK_1));
}

#[test]
fn meg_83_naclstack_rock_hurl_ignores_resistance() {
    let mut g = Position::vs(
        pmon("MEG 83", &["Fighting Energy", "Metal Energy"]).under_printings(["MEG 82"]),
        pmon("MEG 65", &[]), // Psychic 80 HP, resists Fighting (-30)
    )
    .game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn meg_84_garganacl_powerful_asalt_stacks_before_weakness() {
    let mut board = empty_board();
    board[0] = pmon("MEG 78", &["Fighting Energy"]); // Croagunk, 20 dmg
    board[OWN_BENCH] = pmon("MEG 84", &[]).under_printings(["MEG 83", "MEG 82"]);
    board[OPP] = pmon("MEG 92", &[]).under_printings(["MEG 91"]); // Grafaiai, 100 HP weak Fighting

    let mut one = Position::on(board).game();
    one.act(ATTACK_0);
    // (20 + 30) * 2 = 100 -> KO on Grafaiai (100 HP).
    assert!(one.slot_def(OPP).is_none());

    let mut board2 = empty_board();
    board2[0] = pmon("MEG 78", &["Fighting Energy"]);
    board2[OWN_BENCH] = pmon("MEG 84", &[]).under_printings(["MEG 83", "MEG 82"]);
    board2[OWN_BENCH + 1] = pmon("MEG 84", &[]).under_printings(["MEG 83", "MEG 82"]);
    board2[OPP] = pmon("MEG 94", &[]); // 270 HP neutral to Fighting
    let mut two = Position::on(board2).game();
    two.act(ATTACK_0);
    assert_eq!(two.damage(OPP), 80); // 20 + 30 + 30
}

#[test]
fn meg_85_crawdaunt_cutting_riposte_cost_drops_when_damaged() {
    let healthy = Position::vs(
        pmon("MEG 85", &["Darkness Energy"]).under_printings(["MEG 33"]),
        pmon("MEG 94", &[]),
    )
    .game();
    assert!(healthy.legal(ATTACK_0));
    assert!(!healthy.legal(ATTACK_1));

    let mut damaged = Position::vs(
        pmon("MEG 85", &["Darkness Energy"])
            .under_printings(["MEG 33"])
            .dmg(10),
        pmon("MEG 94", &[]),
    )
    .game();
    assert!(damaged.legal(ATTACK_1));
    damaged.act(ATTACK_1);
    assert_eq!(damaged.damage(OPP), 130);
}

#[test]
fn meg_90_thievul_greedy_hunt_optional_draw_to_six() {
    let mut pos = Position::vs(
        pmon("MEG 90", &["Darkness Energy"]).under_printings(["MEG 89"]),
        pmon("MEG 94", &[]),
    );
    pos.hand[0] = cards(&["Darkness Energy", "Darkness Energy"]);
    pos.deck[0] = cards(&[
        "Metal Energy",
        "Metal Energy",
        "Metal Energy",
        "Metal Energy",
        "Metal Energy",
    ]);
    let g = pos.game();

    let mut draw = g.fork();
    draw.act(ATTACK_0);
    draw.act(count(1));
    assert_eq!(draw.damage(OPP), 20);
    assert_eq!(draw.hand().len(), 6);

    let mut skip = g.fork();
    skip.act(ATTACK_0);
    skip.act(count(0));
    assert_eq!(skip.damage(OPP), 20);
    assert_eq!(skip.hand().len(), 2);

    // Hand already at 6: no optional prompt.
    let mut full = Position::vs(
        pmon("MEG 90", &["Darkness Energy"]).under_printings(["MEG 89"]),
        pmon("MEG 94", &[]),
    );
    full.hand[0] = cards(&[
        "Darkness Energy",
        "Darkness Energy",
        "Darkness Energy",
        "Darkness Energy",
        "Darkness Energy",
        "Darkness Energy",
    ]);
    let mut fg = full.game();
    fg.act(ATTACK_0);
    assert_eq!(fg.damage(OPP), 20);
    assert_eq!(fg.hand().len(), 6);
}

#[test]
fn meg_91_shroodle_poison_jab_poisons_active() {
    let mut g = Position::vs(
        pmon("MEG 91", &["Darkness Energy", "Metal Energy"]),
        pmon("MEG 94", &[]),
    )
    .game();

    g.act(ATTACK_0);
    // 20 attack + 10 Poison checkup.
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.conditions(OPP), COND_POISONED);
}

#[test]
fn meg_92_grafaiai_miraculous_paint_chooses_any_special_condition_on_heads() {
    let g = Position::vs(
        pmon("MEG 92", &["Darkness Energy", "Metal Energy"]).under_printings(["MEG 91"]),
        pmon("MEG 94", &[]),
    )
    .game();

    for (grp, idx, expected, expected_dmg) in [
        (0, 0, COND_ASLEEP, 90),
        (0, 1, COND_CONFUSED, 90),
        (0, 2, COND_PARALYZED, 90),
        (1, 0, COND_BURNED, 110),
        (1, 1, COND_POISONED, 100),
    ] {
        let mut heads = g.fork();
        heads.act(ATTACK_0);
        heads.flip(true);
        heads.act(count(grp));
        heads.act(count(idx));
        assert_eq!(heads.damage(OPP), expected_dmg);
        assert_eq!(heads.conditions(OPP), expected);
    }

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 90);
    assert_eq!(tails.conditions(OPP), 0);
}

#[test]
fn meg_93_steelix_welcoming_tail_bonus_only_at_six_prizes() {
    let mut six = Position::vs(
        pmon("MEG 93", &["Metal Energy", "Metal Energy"]).under_printings(["MEG 70"]),
        pmon("MEG 94", &[]),
    )
    .game();
    six.act(ATTACK_0);
    assert_eq!(six.damage(OPP), 240);

    let mut pos5 = Position::vs(
        pmon("MEG 93", &["Metal Energy", "Metal Energy"]).under_printings(["MEG 70"]),
        pmon("MEG 94", &[]),
    );
    pos5.prizes[0].pop();
    let mut five = pos5.game();
    five.act(ATTACK_0);
    assert_eq!(five.damage(OPP), 40);
}

#[test]
fn meg_94_mega_mawile_ex_gobble_down_and_huge_bite() {
    // Gobble Down: 0, 1, 3, and 5 Prizes taken.
    for (remaining, expected_dmg) in [(6usize, 0u16), (5, 80), (3, 240)] {
        let mut pos = Position::vs(
            pmon("MEG 94", &["Metal Energy", "Metal Energy"]),
            pmon("MEG 94", &[]), // 270 HP neutral
        );
        pos.prizes[0].truncate(remaining);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected_dmg);
    }

    // 5 Prizes taken (1 remaining) => 400 dmg, KO on 270 HP defender.
    let mut pos1 = Position::vs(
        pmon("MEG 94", &["Metal Energy", "Metal Energy"]),
        pmon("MEG 94", &[]),
    );
    pos1.prizes[0].truncate(1);
    let mut one_left = pos1.game();
    one_left.act(ATTACK_0);
    assert!(one_left.slot_def(OPP).is_none());

    // Huge Bite: 260 on undamaged defender, 30 base on damaged defender.
    let mut clean = Position::vs(
        pmon("MEG 94", &["Metal Energy", "Metal Energy", "Darkness Energy"]),
        pmon("MEG 94", &[]),
    )
    .game();
    clean.act(ATTACK_1);
    assert_eq!(clean.damage(OPP), 260);

    let mut hurt = Position::vs(
        pmon("MEG 94", &["Metal Energy", "Metal Energy", "Darkness Energy"]),
        pmon("MEG 94", &[]).dmg(10),
    )
    .game();
    hurt.act(ATTACK_1);
    assert_eq!(hurt.damage(OPP), 40);
}

#[test]
fn meg_95_dialga_beam_and_chrono_burst_optional_shuffle() {
    let mut board = empty_board();
    board[0] = pmon("MEG 95", &["Metal Energy", "Metal Energy", "Psychic Energy"]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut g = Position::on(board).game();

    let mut beam = g.fork();
    beam.act(ATTACK_0);
    assert_eq!(beam.damage(OPP), 30);
    assert_eq!(beam.energy(0).len(), 3);

    let mut keep = g.fork();
    keep.act(ATTACK_1);
    keep.act(count(0));
    assert_eq!(keep.damage(OPP), 80);
    assert_eq!(keep.energy(0).len(), 3);

    let deck_before = g.deck_len();
    g.act(ATTACK_1);
    g.act(count(1));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.damage(OPP), 160);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.deck_len(), deck_before + 3);
}

#[test]
fn meg_96_tinkatink_beat() {
    let mut board = empty_board();
    board[0] = pmon("MEG 96", &["Metal Energy"]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn meg_97_tinkatuff_haphazard_hammer_and_light_punch() {
    // Opponent Active has Energy: evolve prompt offered; heads discards, tails keeps.
    let mut board = empty_board();
    board[0] = pmon("MEG 96", &["Metal Energy"]);
    board[OPP] = pmon("MEG 104", &["Fire Energy"]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("MEG 97")];
    let mut g = pos.game();

    g.act(Action::Evolve {
        def_id: pid("MEG", "97"),
        slot: 0,
    });
    assert_eq!(g.legal_actions(), [count(0), count(1)]);

    let mut heads = g.fork();
    heads.act(count(1));
    heads.flip(true);
    assert!(heads.energy(OPP).is_empty());
    assert_eq!(heads.view().opp_discard, ids(&["Fire Energy"]));

    g.act(count(1));
    g.flip(false);
    assert_eq!(g.energy(OPP), ids(&["Fire Energy"]));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    // Opponent Active has no Energy: optional evolve trigger is not offered.
    let mut no_energy = empty_board();
    no_energy[0] = pmon("MEG 96", &["Metal Energy"]);
    no_energy[OPP] = pmon("MEG 104", &[]);
    let mut pos_no_e = Position::on(no_energy);
    pos_no_e.hand[0] = vec![printed("MEG 97")];
    let mut g_no_e = pos_no_e.game();
    g_no_e.act(Action::Evolve {
        def_id: pid("MEG", "97"),
        slot: 0,
    });
    assert_eq!(g_no_e.view().phase, Phase::Main);
}

#[test]
fn meg_100_mega_latias_ex_strafe_and_illusory_impulse() {
    let mut board = empty_board();
    board[0] = pmon("MEG 100", &["Fire Energy", "Psychic Energy", "Metal Energy"]);
    board[OWN_BENCH] = pmon("MEG 96", &[]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut g = Position::on(board).game();

    // Strafe: decline switch.
    let mut stay = g.fork();
    stay.act(ATTACK_0);
    stay.act(count(0));
    assert_eq!(stay.damage(OPP), 40);
    assert_eq!(stay.slot_def(0), Some(pid("MEG", "100")));

    // Strafe: accept switch.
    let mut sw = g.fork();
    sw.act(ATTACK_0);
    sw.act(count(1));
    sw.act(target(OWN_BENCH));
    assert_eq!(sw.damage(OPP), 40);
    assert_eq!(sw.slot_def(0), Some(pid("MEG", "96")));
    assert_eq!(sw.slot_def(OWN_BENCH), Some(pid("MEG", "100")));

    // Illusory Impulse: deals 300 (KO on 300 HP Mega Kangaskhan ex, 3 Prizes) and discards all Energy.
    g.act(ATTACK_1);
    assert!(g.slot_def(OPP).is_none());
    assert_eq!(g.view().own_prizes_len, 3);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.discard().len(), 3);
}

#[test]
fn meg_102_spearow_pluck_discards_active_tool_before_damage() {
    let mut board = empty_board();
    board[0] = pmon("MEG 102", &["Metal Energy"]);
    board[OPP] = pmon("MEG 104", &[]).tools(&["Lucky Helmet"]);
    board[OPP_BENCH] = pmon("MEG 96", &[]).tools(&["Air Balloon"]);
    let mut g = Position::on(board).game();

    let opp_hand_before = g.opp_view().own_hand.len();
    g.act(ATTACK_0);
    assert!(g.tools(OPP).is_empty());
    assert_eq!(g.view().opp_discard, ids(&["Lucky Helmet"]));
    assert_eq!(g.tools(OPP_BENCH), ids(&["Air Balloon"]));
    assert_eq!(g.damage(OPP), 10);
    // Lucky Helmet was discarded before damage, so P1 only drew their turn-start card (+1), not +2.
    assert_eq!(g.opp_view().own_hand.len(), opp_hand_before + 1);
}

#[test]
fn meg_103_fearow_repeating_drill_flips_all_five_coins() {
    let mut board = empty_board();
    board[0] = pmon("MEG 103", &["Metal Energy"]).under_card(printed("MEG 102"));
    board[OPP] = pmon("MEG 104", &[]);
    let g = Position::on(board).game();

    for (coins, expected_dmg) in [
        ([TAILS, TAILS, TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, HEADS, TAILS, HEADS], 90),
        ([HEADS, HEADS, HEADS, HEADS, HEADS], 150),
    ] {
        let mut run = g.fork();
        run.act(ATTACK_0);
        run.resolve(&coins);
        assert_eq!(run.damage(OPP), expected_dmg);
    }
}

#[test]
fn meg_105_delibird_quick_gift_turn_one_going_first_and_gentle_slap() {
    // Turn 1 going first: Quick Gift is legal and takes any 1 card unrevealed, then shuffles.
    let mut board = empty_board();
    board[0] = pmon("MEG 105", &["Metal Energy"]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut pos = Position::on(board);
    pos.turn = 1;
    pos.first_seat = Seat::P0;
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Water Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.hand(), ids(&["Water Energy"]));
    assert!(g.revealed().is_empty());

    // Turn 3: Gentle Slap deals 30.
    let mut b2 = empty_board();
    b2[0] = pmon("MEG 105", &["Metal Energy", "Metal Energy"]);
    b2[OPP] = pmon("MEG 104", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn meg_106_miltank_bellyful_of_milk_two_coins_and_tackle() {
    let mut board = empty_board();
    board[0] = pmon("MEG 106", &["Metal Energy", "Metal Energy", "Metal Energy"]).dmg(40);
    board[OWN_BENCH] = pmon("MEG 96", &[]).dmg(60);
    board[OPP] = pmon("MEG 104", &[]);
    let g = Position::on(board).game();

    // Both heads: heals chosen damaged Pokémon fully.
    let mut hh = g.fork();
    hh.act(ATTACK_0);
    hh.resolve(&[HEADS, HEADS]);
    assert_eq!(hh.slot_choices(), vec![0, OWN_BENCH]);
    hh.act(target(OWN_BENCH));
    assert_eq!(hh.damage(OWN_BENCH), 0);
    assert_eq!(hh.damage(0), 40);

    // First tails still flips second coin; no heal.
    let mut th = g.fork();
    th.act(ATTACK_0);
    th.resolve(&[TAILS, HEADS]);
    assert_eq!(th.damage(OWN_BENCH), 60);
    assert_eq!(th.damage(0), 40);

    // Tackle deals 60.
    let mut tackle = g.fork();
    tackle.act(ATTACK_1);
    assert_eq!(tackle.damage(OPP), 60);
}

#[test]
fn meg_108_lopunny_dashing_kick_bench_only_no_wr() {
    let mut board = empty_board();
    board[0] = pmon("MEG 108", &["Metal Energy", "Metal Energy"]).under(&["Buneary"]);
    board[OPP] = pmon("MEG 104", &[]);
    board[OPP_BENCH] = pmon("MEG 109", &[]); // Fighting-weak Colorless; Bench ignores W/R anyway
    let mut g = Position::on(board).game();

    let mut snipe = g.fork();
    snipe.act(ATTACK_0);
    assert_eq!(snipe.slot_choices(), vec![OPP_BENCH]);
    snipe.act(target(OPP_BENCH));
    assert_eq!(snipe.damage(OPP_BENCH), 50);
    assert_eq!(snipe.damage(OPP), 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);

    // Empty opposing Bench: Dashing Kick is a legal no-op.
    let mut solo = empty_board();
    solo[0] = pmon("MEG 108", &["Metal Energy"]).under(&["Buneary"]);
    solo[OPP] = pmon("MEG 104", &[]);
    let mut gs = Position::on(solo).game();
    gs.act(ATTACK_0);
    assert_eq!(gs.damage(OPP), 0);
}

#[test]
fn meg_109_yungoos_collect_and_gnaw() {
    let mut board = empty_board();
    board[0] = pmon("MEG 109", &["Metal Energy", "Metal Energy"]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();

    let mut draw = g.fork();
    draw.act(ATTACK_0);
    assert_eq!(draw.hand(), ids(&["Fire Energy"]));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn meg_111_stufful_attacks() {
    let mut board = empty_board();
    board[0] = pmon("MEG 111", &["Metal Energy", "Metal Energy"]);
    board[OPP] = pmon("MEG 104", &[]);
    let mut g = Position::on(board).game();

    let mut a0 = g.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn meg_112_bewear_hyper_lariat_flips_both_coins() {
    let mut board = empty_board();
    board[0] = pmon("MEG 112", &["Metal Energy", "Metal Energy", "Metal Energy"])
        .under_card(printed("MEG 111"));
    board[OPP] = pmon("MEG 104", &[]);
    let g = Position::on(board).game();

    let mut knuckle = g.fork();
    knuckle.act(ATTACK_0);
    assert_eq!(knuckle.damage(OPP), 50);

    for (coins, expected_dmg) in [
        ([HEADS, HEADS], 200),
        ([HEADS, TAILS], 100),
        ([TAILS, HEADS], 100),
        ([TAILS, TAILS], 100),
    ] {
        let mut run = g.fork();
        run.act(ATTACK_1);
        run.resolve(&coins);
        assert_eq!(run.damage(OPP), expected_dmg);
    }
}
