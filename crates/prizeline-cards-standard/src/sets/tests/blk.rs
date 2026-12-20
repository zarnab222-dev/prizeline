//! `BLK` card behavior tests.

use crate::test_harness::*;

#[test]
fn blk_1_snivy_tackle_and_vine_whip() {
    let mut g = Position::vs(
        pmon("BLK 1", &["Grass Energy", "Grass Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut g2 = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn blk_2_servine_wrap_paralyzes_only_on_heads() {
    let pos = Position::vs(
        pmon("BLK 2", &["Grass Energy"]).under_card(printed("BLK 1")),
        mon("Mega Kangaskhan ex", &[]),
    );
    let mut heads = pos.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);
    assert_eq!(heads.conditions(OPP), COND_PARALYZED);

    let mut tails = pos.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.conditions(OPP), 0);
}

#[test]
fn blk_3_serperior_ex_regal_cheer_stacks_before_weakness_and_searches_optionally() {
    // Two Serperior ex in play stack +20 +20 = +40 before Weakness (190 * 2 = 380 KO on Groudon).
    let mut ko_pos = Position::vs(
        pmon("BLK 3", &["Grass Energy"; 4]).under_printings(["BLK 2", "BLK 1"]),
        pmon("DLR 53", &[]), // Groudon: 150 HP, weak Grass
    );
    ko_pos.board[OWN_BENCH] = pmon("BLK 3", &[]).under_printings(["BLK 2", "BLK 1"]);
    ko_pos.deck[0] = cards(&["Switch", "Piplup", "Grass Energy"]);
    let mut g = ko_pos.game();
    let hand_before = g.hand().len();
    g.act(ATTACK_0);
    g.act(count(1));
    assert!(!g.legal(Action::Done));
    g.act(choose("Switch"));
    assert!(g.legal(Action::Done));
    g.act(choose("Piplup"));
    g.act(Action::Done);
    g.settle();
    assert_eq!(g.hand().len(), hand_before + 3); // 2 searched + 1 Prize from KO
    assert!(g.opp_view().own_discard.contains(&pid("DLR", "53")));

    // Non-weak target with two Serperior ex takes 150 + 20 + 20 = 190.
    let mut pos = Position::vs(
        pmon("BLK 3", &["Grass Energy"; 4]).under_printings(["BLK 2", "BLK 1"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("BLK 3", &[]).under_printings(["BLK 2", "BLK 1"]);
    pos.deck[0] = cards(&["Switch", "Piplup", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(count(0));
    assert_eq!(g.settle(), 0);
    assert_eq!(g.damage(OPP), 190);

    // Declining with a single Serperior ex skips the search and shuffle and deals 170.
    let mut decline_pos = Position::vs(
        pmon("BLK 3", &["Grass Energy"; 4]).under_printings(["BLK 2", "BLK 1"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    decline_pos.deck[0] = cards(&["Switch", "Piplup", "Grass Energy"]);
    let mut dg = decline_pos.game();
    let d_hand = dg.hand().len();
    dg.act(ATTACK_0);
    dg.act(count(0));
    assert_eq!(dg.settle(), 0);
    assert_eq!(dg.damage(OPP), 170);
    assert_eq!(dg.hand().len(), d_hand);
}

#[test]
fn blk_4_5_17_18_pansage_simisage_panpour_simipour() {
    let mut g = Position::vs(
        pmon("BLK 4", &["Grass Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let hand_before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), hand_before + 1);

    let mut g = Position::vs(
        pmon("BLK 5", &["Grass Energy", "Grass Energy"]).under_card(printed("BLK 4")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);

    let mut g = Position::vs(
        pmon("BLK 17", &["Water Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let hand_before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), hand_before + 1);

    let mut g = Position::vs(
        pmon("BLK 18", &["Water Energy", "Water Energy"]).under_card(printed("BLK 17")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn blk_6_petilil_hide_blocks_opp_attack_only_on_heads() {
    let pos = Position::vs(
        pmon("BLK 6", &["Grass Energy"]),
        pmon("BLK 1", &["Grass Energy"]),
    );
    let mut heads = pos.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    // Opponent's next turn attack should deal 0 to Petilil.
    heads.act_p1(ATTACK_0);
    assert_eq!(heads.damage(0), 0);

    let mut tails = pos.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    tails.act_p1(ATTACK_0);
    assert_eq!(tails.damage(0), 10);
}

#[test]
fn blk_7_lilligant_bemusing_aroma_heads_and_tails() {
    let pos = Position::vs(
        pmon("BLK 7", &["Grass Energy"]).under_card(printed("BLK 6")),
        mon("Mega Kangaskhan ex", &[]),
    );
    let mut heads = pos.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);
    assert_eq!(heads.conditions(OPP), COND_PARALYZED | COND_POISONED);

    let mut tails = pos.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 30);
    assert_eq!(tails.conditions(OPP), COND_CONFUSED);
}

#[test]
fn blk_10_11_foongus_poisons_and_amoonguss_scales_on_special_condition() {
    let mut g = Position::vs(
        pmon("BLK 10", &["Grass Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_POISONED);

    let mut clean = Position::vs(
        pmon("BLK 11", &["Grass Energy"]).under_card(printed("BLK 10")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 30);

    let mut afflicted = Position::vs(
        pmon("BLK 11", &["Grass Energy"]).under_card(printed("BLK 10")),
        mon("Mega Kangaskhan ex", &[]).cond(COND_POISONED),
    )
    .game();
    afflicted.act(ATTACK_0);
    assert_eq!(afflicted.damage(OPP), 160);
}

#[test]
fn blk_12_victini_v_force_requires_five_benched_pokemon() {
    let mut pos = Position::vs(
        pmon("BLK 12", &["Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    for slot in &mut pos.board[OWN_BENCH..OWN_BENCH + 4] {
        *slot = mon("Piplup", &[]);
    }
    let mut four = pos.game();
    four.act(ATTACK_0);
    assert_eq!(four.damage(OPP), 0);

    pos.board[OWN_BENCH + 4] = mon("Piplup", &[]);
    let mut five = pos.game();
    five.act(ATTACK_0);
    assert_eq!(five.damage(OPP), 120);
}

#[test]
fn blk_13_14_darumaka_and_darmanitan() {
    let mut g = Position::vs(
        pmon("BLK 13", &["Fire Energy", "Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    let mut g = Position::vs(
        pmon("BLK 14", &["Fire Energy"; 4]).under_card(printed("BLK 13")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut g2 = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.conditions(OPP), COND_BURNED);

    g2.act(ATTACK_1);
    g2.act(choose("Fire Energy"));
    g2.act(choose("Fire Energy"));
    assert_eq!(g2.damage(OPP), 180);
    assert_eq!(g2.energy(0).len(), 2);
}

#[test]
fn blk_15_larvesta_peck_off_discards_tool_before_damage_unless_shielded() {
    let mut g = Position::vs(
        pmon("BLK 15", &["Fire Energy"]),
        mon("Mega Kangaskhan ex", &[]).tools(&["Lucky Helmet"]),
    )
    .game();
    g.act(ATTACK_0);
    assert!(g.tools(OPP).is_empty());
    assert_eq!(g.damage(OPP), 10);

    let mut shielded = Position::vs(
        pmon("BLK 15", &["Fire Energy"]),
        mon("Mega Kangaskhan ex", &["Mist Energy"]).tools(&["Lucky Helmet"]),
    )
    .game();
    shielded.act(ATTACK_0);
    assert_eq!(shielded.tools(OPP), vec![id("Lucky Helmet")]);
    assert_eq!(shielded.damage(OPP), 10);
}

#[test]
fn blk_16_volcarona_torrid_scales_discards_basic_fire_per_copy() {
    let mut pos = Position::vs(
        pmon("BLK 16", &[]).under_card(printed("BLK 15")),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("BLK 16", &[]).under_card(printed("BLK 15"));
    let no_fire = pos.game();
    assert!(!no_fire.legal(ability(0)));
    assert!(!no_fire.legal(ability(OWN_BENCH)));

    pos.hand[0] = cards(&["Fire Energy", "Fire Energy"]);
    let mut g = pos.game();
    assert!(g.legal(ability(OWN_BENCH)));
    g.act(ability(OWN_BENCH));
    g.act(choose("Fire Energy"));
    assert_eq!(g.conditions(OPP), COND_BURNED);
    assert_eq!(g.discard(), vec![id("Fire Energy")]);
    assert!(!g.legal(ability(OWN_BENCH)));
    assert!(g.legal(ability(0)));
}

#[test]
fn blk_24_alomomola_gentle_fin_recovers_only_small_basics_when_active() {
    let mut board = empty_board();
    board[0] = pmon("BLK 24", &[]);
    board[OPP] = pmon("BLK 47", &[]);
    let mut pos = Position::on(board);
    pos.discard[0] = vec![
        printed("BLK 47"), // Basic 70 HP (eligible)
        printed("BLK 27"), // Basic 90 HP (ineligible)
        printed("BLK 38"), // Stage 1 70 HP (ineligible)
    ];
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert_eq!(g.choices(), vec![pid("BLK", "47")]);
    g.act(choose_def(pid("BLK", "47")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("BLK", "47")));

    // Not usable from the Bench.
    let mut bench_board = empty_board();
    bench_board[0] = pmon("BLK 47", &[]);
    bench_board[OWN_BENCH] = pmon("BLK 24", &[]);
    bench_board[OPP] = pmon("BLK 47", &[]);
    let mut bpos = Position::on(bench_board);
    bpos.discard[0] = vec![printed("BLK 47")];
    let bg = bpos.game();
    assert!(!bg.legal(ability(OWN_BENCH)));
}

#[test]
fn blk_25_cubchoo_snotted_up_locks_defending_active_next_turn() {
    let mut g = Position::vs(pmon("BLK 25", &["Water Energy"]), pmon("BLK 47", &["Fighting Energy"]))
        .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn blk_26_beartic_continuous_headbutt_and_sheer_cold() {
    let mut g0 = Position::vs(
        pmon("BLK 26", &["Water Energy"]).under_card(printed("BLK 25")),
        pmon("BLK 47", &[]),
    )
    .game();
    g0.act(ATTACK_0);
    g0.flip(false);
    assert_eq!(g0.damage(OPP), 0);

    let mut g3 = Position::vs(
        pmon("BLK 26", &["Water Energy"]).under_card(printed("BLK 25")),
        pmon("BLK 43", &[]).under_card(printed("BLK 42")),
    )
    .game();
    g3.act(ATTACK_0);
    g3.resolve(&[HEADS, HEADS, HEADS, TAILS]);
    assert_eq!(g3.damage(OPP), 150);

    let mut gs = Position::vs(
        pmon(
            "BLK 26",
            &[
                "Water Energy",
                "Water Energy",
                "Water Energy",
                "Water Energy",
            ],
        )
        .under_card(printed("BLK 25")),
        pmon("BLK 28", &["Water Energy", "Water Energy"]),
    )
    .game();
    gs.act(ATTACK_1);
    assert_eq!(gs.damage(OPP), 150);
    assert!(!gs.legal(ATTACK_0));
}

#[test]
fn blk_27_cryogonal_drag_off_switches_and_damages_only_when_switched() {
    // With opponent bench: switches and deals 20 to the new Active.
    let mut board = empty_board();
    board[0] = pmon("BLK 27", &["Water Energy"]);
    board[OPP] = pmon("BLK 47", &[]);
    board[OPP_BENCH] = pmon("BLK 29", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("BLK", "29")));
    assert_eq!(g.damage(OPP), 20);

    // Without opponent bench: no switch and 0 damage.
    let mut empty_bench = Position::vs(pmon("BLK 27", &["Water Energy"]), pmon("BLK 47", &[])).game();
    empty_bench.act(ATTACK_0);
    assert_eq!(empty_bench.damage(OPP), 0);
}

#[test]
fn blk_28_kyurem_ex_blizzard_burst_scales_bench_damage_by_opp_prizes_taken() {
    let mut board = empty_board();
    board[0] = pmon("BLK 28", &["Water Energy", "Water Energy", "Water Energy"]);
    board[OPP] = pmon("BLK 28", &[]);
    board[OPP_BENCH] = pmon("BLK 45", &[]); // Fighting (not Water-weak, verify no W/R)
    board[OPP_BENCH + 1] = pmon("BLK 34", &[]);
    let mut pos = Position::on(board);
    // 4 prizes remaining => opponent has taken 2 prizes => 20 to each bench.
    pos.prizes[1] = vec![card("Psychic Energy"); 4];
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.damage(OPP_BENCH), 20);
    assert_eq!(g.damage(OPP_BENCH + 1), 20);

    // 0 prizes taken => 0 bench damage.
    let mut board0 = empty_board();
    board0[0] = pmon("BLK 28", &["Water Energy", "Water Energy", "Water Energy"]);
    board0[OPP] = pmon("BLK 28", &[]);
    board0[OPP_BENCH] = pmon("BLK 45", &[]);
    let mut g0 = Position::on(board0).game();
    g0.act(ATTACK_1);
    assert_eq!(g0.damage(OPP), 130);
    assert_eq!(g0.damage(OPP_BENCH), 0);
}

#[test]
fn blk_29_emolga_call_for_family_benches_basics_and_shuffles() {
    let mut pos = Position::vs(pmon("BLK 29", &["Lightning Energy"]), pmon("BLK 47", &[]));
    pos.deck[0] = vec![printed("BLK 37"), printed("BLK 47"), printed("BLK 38")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), sorted(vec![pid("BLK", "37"), pid("BLK", "47")]));
    g.act(choose_def(pid("BLK", "37")));
    g.act(choose_def(pid("BLK", "47")));
    let shuffles = g.settle();
    assert_eq!(shuffles, 1);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("BLK", "37")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("BLK", "47")));
}

#[test]
fn blk_32_eelektross_thunder_fang_and_buzz_flip() {
    let mut gf = Position::vs(
        pmon("BLK 32", &["Lightning Energy"]).under_printings(["ASC 60", "ASC 59"]),
        pmon("BLK 28", &[]),
    )
    .game();
    gf.act(ATTACK_0);
    gf.flip(true);
    assert_eq!(gf.damage(OPP), 60);
    assert_ne!(gf.conditions(OPP) & COND_PARALYZED, 0);

    let mut gb = Position::vs(
        pmon(
            "BLK 32",
            &[
                "Lightning Energy",
                "Lightning Energy",
                "Lightning Energy",
                "Lightning Energy",
            ],
        )
        .under_printings(["ASC 60", "ASC 59"]),
        pmon("BLK 28", &[]),
    )
    .game();
    gb.act(ATTACK_1);
    gb.resolve(&[HEADS, TAILS, HEADS, TAILS]);
    assert_eq!(gb.damage(OPP), 200);
}

#[test]
fn blk_33_thundurus_charge_and_disaster_volt() {
    let mut pos = Position::vs(pmon("BLK 33", &["Lightning Energy"]), pmon("BLK 47", &[]));
    pos.deck[0] = vec![card("Lightning Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Lightning Energy"));
    g.settle();
    assert_eq!(g.energy(0), ids(&["Lightning Energy", "Lightning Energy"]));

    let mut gd = Position::vs(
        pmon(
            "BLK 33",
            &["Lightning Energy", "Lightning Energy", "Lightning Energy"],
        ),
        pmon("BLK 43", &[]).under_card(printed("BLK 42")),
    )
    .game();
    gd.act(ATTACK_1);
    gd.act(choose("Lightning Energy"));
    assert_eq!(gd.damage(OPP), 110);
    assert_eq!(gd.energy(0).len(), 2);
}

#[test]
fn blk_34_zekrom_ex_voltage_burst_scales_with_opp_prizes_and_recoils() {
    let mut board = empty_board();
    board[0] = pmon("BLK 34", &["Lightning Energy", "Lightning Energy", "Lightning Energy"]);
    board[OPP] = pmon("BLK 28", &[]); // 230 HP ex
    board[OPP_BENCH] = pmon("BLK 47", &[]);
    let mut pos = Position::on(board);
    pos.prizes[1] = vec![card("Psychic Energy"); 4]; // opp took 2 prizes => 130 + 100 = 230
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(0), 30);
    assert_eq!(g.view().own_prizes_len, 4); // KO'd 230 HP ex
}

#[test]
fn blk_35_munna_rest_sleeps_and_heals_30() {
    let mut g = Position::vs(pmon("BLK 35", &["Psychic Energy"]).dmg(50), pmon("BLK 47", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 20);
    assert_ne!(g.conditions(0) & COND_ASLEEP, 0);
}

#[test]
fn blk_36_musharna_dream_calling_and_sleep_pulse() {
    let mut pos = Position::vs(
        pmon("BLK 36", &["Psychic Energy"]).under_card(printed("BLK 35")),
        pmon("BLK 47", &[]),
    );
    pos.deck[0] = vec![card("Fennel"), card("Fennel")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(count(1));
    g.act(choose("Fennel"));
    g.act(choose("Fennel"));
    g.act(Action::Done);
    let shuffles = g.settle();
    assert_eq!(shuffles, 1);
    assert_eq!(g.revealed(), ids(&["Fennel", "Fennel"]));

    // Declining search skips shuffle.
    let mut g_skip = pos.game();
    g_skip.act(ATTACK_0);
    g_skip.act(count(0));
    assert_eq!(g_skip.settle(), 0);

    // Sleep Pulse: 50 + Asleep.
    let mut gs = Position::vs(
        pmon("BLK 36", &["Psychic Energy"]).under_card(printed("BLK 35")),
        pmon("BLK 28", &[]),
    )
    .game();
    gs.act(ATTACK_1);
    assert_eq!(gs.damage(OPP), 50);
    assert_ne!(gs.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn blk_38_duosion_cellular_evolution_ignores_same_turn_timing() {
    let mut board = empty_board();
    board[0] = pmon("BLK 38", &["Psychic Energy"])
        .under_card(printed("BLK 37"))
        .entered(3);
    board[OWN_BENCH] = pmon("BLK 42", &[]).entered(3);
    board[OPP] = pmon("BLK 47", &[]);
    let mut pos = Position::on(board);
    pos.turn = 3;
    pos.deck[0] = vec![printed("BLK 43")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("BLK", "43")));
    g.act(target(OWN_BENCH));
    let shuffles = g.settle();
    assert_eq!(shuffles, 1);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("BLK", "43")));
}

#[test]
fn blk_41_beheeyem_calm_mind_and_psychic() {
    let mut gc = Position::vs(
        pmon("BLK 41", &["Psychic Energy"])
            .under_card(printed("BLK 40"))
            .dmg(60),
        pmon("BLK 47", &[]),
    )
    .game();
    gc.act(ATTACK_0);
    assert_eq!(gc.damage(0), 20);

    let mut gp = Position::vs(
        pmon("BLK 41", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("BLK 40")),
        pmon("BLK 28", &["Water Energy", "Water Energy"]),
    )
    .game();
    gp.act(ATTACK_1);
    assert_eq!(gp.damage(OPP), 140); // 80 + 30 * 2
}

#[test]
fn blk_42_golett_best_punch_coin_flip() {
    let mut gh = Position::vs(
        pmon("BLK 42", &["Psychic Energy", "Psychic Energy"]),
        pmon("BLK 28", &[]),
    )
    .game();
    gh.act(ATTACK_0);
    gh.flip(true);
    assert_eq!(gh.damage(OPP), 60);

    let mut gt = Position::vs(
        pmon("BLK 42", &["Psychic Energy", "Psychic Energy"]),
        pmon("BLK 28", &[]),
    )
    .game();
    gt.act(ATTACK_0);
    gt.flip(false);
    assert_eq!(gt.damage(OPP), 0);
}

#[test]
fn blk_43_golurk_double_smash() {
    let mut g = Position::vs(
        pmon("BLK 43", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("BLK 42")),
        pmon("BLK 28", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS]);
    assert_eq!(g.damage(OPP), 160);
}

#[test]
fn blk_45_drilbur_vanilla_attacks_distinct_from_tef_and_pbl() {
    let mut g = Position::vs(pmon("BLK 45", &["Fighting Energy", "Fighting Energy"]), pmon("BLK 47", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(pmon("BLK 45", &["Fighting Energy", "Fighting Energy"]), pmon("BLK 47", &[])).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn blk_46_excadrill_ex_piercing_drill_and_rock_tumble() {
    let mut board = empty_board();
    board[0] = pmon("BLK 46", &["Fighting Energy", "Fighting Energy"]).under_card(printed("BLK 45"));
    board[OPP] = pmon("BLK 28", &[]);
    board[OPP_BENCH] = pmon("BLK 36", &[])
        .under_card(printed("BLK 35"))
        .dmg(10); // Psychic (Fighting-resistant; verify ignored on Bench)
    board[OPP_BENCH + 1] = pmon("BLK 47", &[]); // undamaged (ineligible)
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(OPP_BENCH), 70); // 10 + 60, no resistance

    // No damaged bench => skips prompt cleanly.
    let mut b2 = empty_board();
    b2[0] = pmon("BLK 46", &["Fighting Energy", "Fighting Energy"]).under_card(printed("BLK 45"));
    b2[OPP] = pmon("BLK 28", &[]);
    b2[OPP_BENCH] = pmon("BLK 47", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 60);
    assert_eq!(g2.damage(OPP_BENCH), 0);

    // Rock Tumble: 200 ignoring Resistance (Psychic resists Fighting).
    let mut br = empty_board();
    br[0] = pmon("BLK 46", &["Fighting Energy", "Fighting Energy", "Fighting Energy"])
        .under_card(printed("BLK 45"));
    br[OPP] = pmon("BLK 43", &[]).under_card(printed("BLK 42")); // 160 HP Psychic (resists Fighting)
    br[OPP_BENCH] = pmon("BLK 47", &[]);
    let mut gr = Position::on(br).game();
    gr.act(ATTACK_1);
    assert_eq!(gr.view().own_prizes_len, 5); // KO through resistance
}

#[test]
fn blk_37_and_47_vanilla_basics() {
    let mut gs = Position::vs(pmon("BLK 37", &["Psychic Energy"]), pmon("BLK 47", &[])).game();
    gs.act(ATTACK_0);
    assert_eq!(gs.damage(OPP), 20); // 10 * 2 Psychic weakness

    let mut gt = Position::vs(
        pmon("BLK 47", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("BLK 43", &[]).under_card(printed("BLK 42")),
    )
    .game();
    gt.act(ATTACK_1);
    assert_eq!(gt.damage(OPP), 20); // 50 - 30 resistance
}

// Focused tests for BLK 48..=70 authored cards (using `crate::test_harness::*`).

#[test]
fn blk_48_gurdurr_hammer_arm_mills_top_card() {
    let top = card("Lightning Energy");
    let mut g = Position::vs(
        pmon("BLK 48", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("BLK 47")),
        pmon("BLK 53", &[]),
    );
    g.deck[1] = vec![top, card("Grass Energy")];
    let mut g = g.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.opp_view().own_discard, vec![top.0]);
}

#[test]
fn blk_48_gurdurr_hammer_arm_empty_opp_deck_is_noop() {
    let mut g = Position::vs(
        pmon("BLK 48", &["Fighting Energy", "Fighting Energy", "Fighting Energy"])
            .under_card(printed("BLK 47")),
        pmon("BLK 53", &[]),
    );
    g.pad = Pad::Discard;
    let mut g = g.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn blk_51_dwebble_flail_scales_with_host_counters() {
    let mut g = Position::vs(
        pmon("BLK 51", &["Fighting Energy"]).dmg(40),
        pmon("BLK 53", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    let mut g0 = Position::vs(
        pmon("BLK 51", &["Fighting Energy"]),
        pmon("BLK 53", &[]),
    )
    .game();
    g0.act(ATTACK_0);
    assert_eq!(g0.damage(OPP), 0);
}

#[test]
fn blk_53_landorus_abundant_harvest_and_earthquake() {
    // Abundant Harvest attaches Basic Fighting Energy from discard to self.
    let mut g = Position::vs(pmon("BLK 53", &["Psychic Energy"]), pmon("BLK 68", &[]));
    g.discard[0] = vec![card("Fighting Energy"), card("Psychic Energy")];
    let mut g = g.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Fighting Energy")]);
    g.act(choose("Fighting Energy"));
    assert_eq!(
        g.energy(0),
        sorted(vec![id("Fighting Energy"), id("Psychic Energy")])
    );

    // Earthquake hits Active for 110 and own Bench for 10 (no W/R on Bench).
    let mut board = empty_board();
    board[0] = pmon("BLK 53", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]);
    board[OWN_BENCH] = pmon("BLK 68", &[]);
    board[OWN_BENCH + 1] = pmon("BLK 51", &[]); // weak Grass, still takes 10 (not Fighting weak, no W/R)
    board[OPP] = pmon("BLK 66", &[]); // 120 HP
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 110);
    assert_eq!(g.damage(OWN_BENCH), 10);
    assert_eq!(g.damage(OWN_BENCH + 1), 10);
}

#[test]
fn blk_54_venipede_poison_spray_applies_poison() {
    let mut g = Position::vs(pmon("BLK 54", &["Darkness Energy"]), pmon("BLK 68", &[])).game();
    g.act(ATTACK_0);
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn blk_55_whirlipede_venoshock_bonus_only_when_poisoned() {
    let mut g_clean = Position::vs(
        pmon("BLK 55", &["Darkness Energy"]).under_card(printed("BLK 54")),
        pmon("BLK 68", &[]),
    )
    .game();
    g_clean.act(ATTACK_0);
    assert_eq!(g_clean.damage(OPP), 30);

    let mut g_burn = Position::vs(
        pmon("BLK 55", &["Darkness Energy"]).under_card(printed("BLK 54")),
        pmon("BLK 68", &[]).cond(COND_BURNED),
    )
    .game();
    g_burn.act(ATTACK_0);
    assert_eq!(g_burn.damage(OPP), 50);

    let mut g_poison = Position::vs(
        pmon("BLK 55", &["Darkness Energy"]).under_card(printed("BLK 54")),
        pmon("BLK 66", &[]).cond(COND_POISONED),
    )
    .game();
    g_poison.act(ATTACK_0);
    assert_eq!(g_poison.damage(OPP), 100);
}

#[test]
fn blk_56_scolipede_poison_point_and_venoshock() {
    // Venoshock deals 90 unpoisoned, 180 poisoned (KO on 120 HP).
    let mut g_clean = Position::vs(
        pmon("BLK 56", &["Darkness Energy", "Darkness Energy"]).under_printings(["BLK 55", "BLK 54"]),
        pmon("BLK 66", &[]),
    )
    .game();
    g_clean.act(ATTACK_0);
    assert_eq!(g_clean.damage(OPP), 90);

    let mut g_poison = Position::vs(
        pmon("BLK 56", &["Darkness Energy", "Darkness Energy"]).under_printings(["BLK 55", "BLK 54"]),
        pmon("BLK 70", &[])
            .under_printings(["BLK 69", "BLK 68"])
            .cond(COND_POISONED),
    )
    .game();
    g_poison.act(ATTACK_0);
    assert!(g_poison.slot_def(OPP).is_none());

    // Poison Point poisons the attacker when Scolipede takes attack damage (even if KO'd).
    let mut g_trig = Position::vs(
        pmon("BLK 69", &["Fighting Energy", "Metal Energy"]).under_card(printed("BLK 68")), // 90 dmg
        pmon("BLK 56", &[])
            .under_printings(["BLK 55", "BLK 54"])
            .dmg(100), // 160 HP -> KO'd by 90
    )
    .game();
    g_trig.act(ATTACK_1);
    assert!(g_trig.slot_def(OPP).is_none());
    assert_ne!(g_trig.conditions(0) & COND_POISONED, 0);
}

#[test]
fn blk_57_sandile_tighten_up_discards_one_opp_card() {
    let mut g = Position::vs(pmon("BLK 57", &["Darkness Energy"]), pmon("BLK 68", &[]));
    g.hand[1] = cards(&["Grass Energy", "Fire Energy"]);
    let mut g = g.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(choose("Grass Energy"));
    assert_eq!(
        sorted(g.opp_view().own_hand),
        sorted(vec![id("Fire Energy"), id("Psychic Energy")])
    );
    assert_eq!(g.opp_view().own_discard, vec![id("Grass Energy")]);
}

#[test]
fn blk_58_krokorok_tighten_up_discards_two_opp_cards() {
    let mut g = Position::vs(
        pmon("BLK 58", &["Darkness Energy", "Darkness Energy"]).under_card(printed("BLK 57")),
        pmon("BLK 68", &[]),
    );
    g.hand[1] = cards(&["Grass Energy", "Fire Energy", "Water Energy"]);
    let mut g = g.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    g.act_p1(choose("Grass Energy"));
    g.act_p1(choose("Fire Energy"));
    assert_eq!(
        sorted(g.opp_view().own_hand),
        sorted(vec![id("Water Energy"), id("Psychic Energy")])
    );
}

#[test]
fn blk_59_krookodile_cursed_slug_thresholds_at_three_hand_cards() {
    let mut g_three = Position::vs(
        pmon("BLK 59", &["Darkness Energy", "Darkness Energy", "Darkness Energy"])
            .under_printings(["BLK 58", "BLK 57"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    );
    g_three.hand[1] = cards(&["Grass Energy"; 3]);
    let mut g_three = g_three.game();
    g_three.act(ATTACK_1);
    assert!(g_three.slot_def(OPP).is_none()); // 240 >= 170 HP

    let mut g_four = Position::vs(
        pmon("BLK 59", &["Darkness Energy", "Darkness Energy", "Darkness Energy"])
            .under_printings(["BLK 58", "BLK 57"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    );
    g_four.hand[1] = cards(&["Grass Energy"; 4]);
    let mut g_four = g_four.game();
    g_four.act(ATTACK_1);
    assert_eq!(g_four.damage(OPP), 120);
}

#[test]
fn blk_60_escavalier_wild_lances_recoils_30() {
    let mut g = Position::vs(
        pmon("BLK 60", &["Metal Energy"]).under_card(printed("JTG 9")),
        pmon("BLK 66", &[]),
    ).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn blk_61_62_klink_klang_hard_gears_reduces_damage() {
    let mut g1 = Position::vs(pmon("BLK 61", &["Metal Energy"]), pmon("BLK 68", &[])).game();
    g1.act(ATTACK_0);
    assert_eq!(g1.damage(OPP), 10);
    assert!(
        g1.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 10)
    );

    let mut g2 = Position::vs(
        pmon("BLK 62", &["Metal Energy", "Metal Energy"]).under_card(printed("BLK 61")),
        pmon("BLK 68", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 50);
    assert!(
        g2.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 20)
    );
}

#[test]
fn blk_64_pawniard_corner_locks_opp_retreat() {
    let mut g = Position::vs(pmon("BLK 64", &["Metal Energy"]), pmon("BLK 68", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat)
    );
}

#[test]
fn blk_65_bisharp_finishing_blow_checks_existing_damage() {
    let mut g_clean = Position::vs(
        pmon("BLK 65", &["Metal Energy", "Metal Energy"]).under_card(printed("BLK 64")),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_clean.act(ATTACK_1);
    assert_eq!(g_clean.damage(OPP), 60);

    let mut g_dmg = Position::vs(
        pmon("BLK 65", &["Metal Energy", "Metal Energy"]).under_card(printed("BLK 64")),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]).dmg(10),
    )
    .game();
    g_dmg.act(ATTACK_1);
    assert_eq!(g_dmg.damage(OPP), 130); // 10 + 120
}

#[test]
fn blk_66_cobalion_righteous_edge_and_metal_arms() {
    // Righteous Edge discards Special Energy from opposing Active.
    let mut g = Position::vs(
        pmon("BLK 66", &["Metal Energy"]),
        pmon("BLK 70", &["Prism Energy"]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert!(g.energy(OPP).is_empty());

    // Mist Energy shields the opposing Active from Righteous Edge's discard effect.
    let mut g_mist = Position::vs(
        pmon("BLK 66", &["Metal Energy"]),
        pmon("BLK 70", &["Mist Energy"]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_mist.act(ATTACK_0);
    assert_eq!(g_mist.damage(OPP), 20);
    assert_eq!(g_mist.energy(OPP), vec![id("Mist Energy")]);

    // Metal Arms deals 80 without a Tool, 120 with a Tool.
    let mut g_no_tool = Position::vs(
        pmon("BLK 66", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_no_tool.act(ATTACK_1);
    assert_eq!(g_no_tool.damage(OPP), 80);

    let mut g_tool = Position::vs(
        pmon("BLK 66", &["Metal Energy", "Metal Energy", "Metal Energy"]).tools(&["Custom Vest"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_tool.act(ATTACK_1);
    assert_eq!(g_tool.damage(OPP), 120);
}

#[test]
fn blk_68_axew_gather_strength_searches_up_to_2_basic_energy() {
    let mut g = Position::vs(pmon("BLK 68", &["Psychic Energy"]), pmon("BLK 66", &[]));
    g.deck[0] = cards(&["Metal Energy", "Fighting Energy", "Custom Vest"]);
    g.pad = Pad::Discard;
    let mut g = g.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.choices(),
        sorted(vec![id("Metal Energy"), id("Fighting Energy")])
    );
    g.act(choose("Metal Energy"));
    g.act(choose("Fighting Energy"));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![id("Metal Energy"), id("Fighting Energy")])
    );
}

#[test]
fn blk_69_fraxure_boundless_power_applies_cant_attack() {
    let mut g = Position::vs(
        pmon("BLK 69", &["Fighting Energy", "Metal Energy"]).under_card(printed("BLK 68")),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
}

#[test]
fn blk_70_haxorus_crosscut_and_axe_blast() {
    // Cross-Cut: 80 vs Basic, 160 vs Evolution.
    let mut g_basic = Position::vs(
        pmon("BLK 70", &["Fighting Energy", "Metal Energy"]).under_printings(["BLK 69", "BLK 68"]),
        pmon("BLK 66", &[]),
    )
    .game();
    g_basic.act(ATTACK_0);
    assert_eq!(g_basic.damage(OPP), 80);

    let mut g_evo = Position::vs(
        pmon("BLK 70", &["Fighting Energy", "Metal Energy"]).under_printings(["BLK 69", "BLK 68"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_evo.act(ATTACK_0);
    assert_eq!(g_evo.damage(OPP), 160);

    // Axe Blast: KOs Basic, no-op on Evolution.
    let mut g_ko = Position::vs(
        pmon("BLK 70", &["Fighting Energy", "Metal Energy", "Metal Energy"])
            .under_printings(["BLK 69", "BLK 68"]),
        pmon("BLK 66", &[]),
    )
    .game();
    g_ko.act(ATTACK_1);
    assert!(g_ko.slot_def(OPP).is_none());

    let mut g_no_ko = Position::vs(
        pmon("BLK 70", &["Fighting Energy", "Metal Energy", "Metal Energy"])
            .under_printings(["BLK 69", "BLK 68"]),
        pmon("BLK 70", &[]).under_printings(["BLK 69", "BLK 68"]),
    )
    .game();
    g_no_ko.act(ATTACK_1);
    assert_eq!(g_no_ko.slot_def(OPP), Some(pid("BLK", "70")));
    assert_eq!(g_no_ko.damage(OPP), 0);
}

// Note: `blk_72_*` and `blk_73_*` require a `Pidove` printing (BLK 71 is held in
// `needs_engine_primitives` for pure opponent-hand reveal) to be present when compiling
// the standard card pool.

#[test]
fn blk_74_audino_return_optionally_draws_until_six() {
    let mut pos = Position::vs(
        pmon("BLK 74", &["Psychic Energy"]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    pos.hand[0] = cards(&["Fighting Energy"; 4]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);

    let mut decline = g.fork();
    decline.act(count(0));
    assert_eq!(decline.hand().len(), 4);

    g.act(count(1));
    assert_eq!(g.hand().len(), 6);

    // Already at 6 cards: no draw prompt is offered.
    pos.hand[0] = cards(&["Fighting Energy"; 6]);
    let mut full = pos.game();
    full.act(ATTACK_0);
    assert_eq!(full.damage(OPP), 30);
    assert_eq!(full.view().active_seat, Seat::P1);
    assert_eq!(full.hand().len(), 6);

    // Empty deck: no draw prompt is offered.
    pos.hand[0] = cards(&["Fighting Energy"; 2]);
    pos.pad = Pad::Discard;
    let mut empty = pos.game();
    empty.act(ATTACK_0);
    assert_eq!(empty.damage(OPP), 30);
    assert_eq!(empty.view().active_seat, Seat::P1);
    assert_eq!(empty.hand().len(), 2);
}

#[test]
fn blk_75_minccino_tail_slap_flips_two_coins_for_twenty_each() {
    let pos = Position::vs(
        pmon("BLK 75", &["Psychic Energy"]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    for (coins, expected) in [
        ([HEADS, HEADS], 40),
        ([HEADS, TAILS], 20),
        ([TAILS, HEADS], 20),
        ([TAILS, TAILS], 0),
    ] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.resolve(&coins), 0);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn blk_76_cinccino_do_the_wave_scales_with_own_bench() {
    let mut g = Position::vs(
        pmon("BLK 76", &["Psychic Energy"]).under_card(printed("BLK 75")),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    let mut pos = Position::vs(
        pmon("BLK 76", &["Psychic Energy"]).under_card(printed("BLK 75")),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    pos.board[OWN_BENCH] = pmon("BLK 77", &[]);
    pos.board[OWN_BENCH + 1] = pmon("BLK 75", &[]);
    pos.board[OPP_BENCH] = pmon("BLK 77", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // 20 base + 20 * 2 own benched (opposing bench is ignored).
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn blk_77_rufflet_attacks_deal_printed_damage() {
    let pos = Position::vs(
        pmon("BLK 77", &["Psychic Energy"; 2]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = pos.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 20);
}

#[test]
fn blk_78_braviary_aerial_ace_and_speed_wing() {
    let pos = Position::vs(
        pmon("BLK 78", &["Psychic Energy"; 4]).under_card(printed("BLK 77")),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    let mut heads = pos.game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 80);

    let mut tails = pos.game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 40);

    let mut wing = pos.game();
    wing.act(ATTACK_1);
    assert_eq!(wing.damage(OPP), 130);
}

#[test]
fn blk_81_energy_coin_flips_both_coins_and_attaches_only_on_double_heads() {
    let coin = by_printing("BLK", "81");
    let mut pos = Position::vs(
        pmon("BLK 77", &[]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    pos.board[OWN_BENCH] = pmon("BLK 75", &[]);
    pos.hand[0] = vec![coin];
    pos.deck[0] = cards(&["Fire Energy"]);
    pos.filler = card("Grass Energy");

    // Empty deck: unplayable.
    let mut empty_pos = Position::vs(
        pmon("BLK 77", &[]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    empty_pos.hand[0] = vec![coin];
    empty_pos.pad = Pad::Discard;
    assert!(!empty_pos.game().legal(play_card(coin)));

    // Any non-HH pair still flips both coins and neither searches nor shuffles.
    for coins in [[HEADS, TAILS], [TAILS, HEADS], [TAILS, TAILS]] {
        let mut g = pos.game();
        g.act(play_card(coin));
        assert_eq!(g.resolve(&coins), 0);
        assert_eq!(g.view().phase, Phase::Main);
        assert!(g.energy(0).is_empty() && g.energy(OWN_BENCH).is_empty());
    }

    // HH: attaches up to one Basic Energy from deck to chosen friendly slot, then shuffles.
    let mut g = pos.game();
    g.act(play_card(coin));
    assert_eq!(g.resolve(&[HEADS, HEADS]), 0);
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
    g.act(choose("Fire Energy"));
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(OWN_BENCH), [id("Fire Energy")]);
    assert!(g.energy(0).is_empty());

    // HH with fail-to-find still shuffles the deck.
    let mut decline = pos.game();
    decline.act(play_card(coin));
    assert_eq!(decline.resolve(&[HEADS, HEADS]), 0);
    decline.act(Action::Done);
    assert_eq!(decline.settle(), 1);
    assert!(decline.energy(0).is_empty() && decline.energy(OWN_BENCH).is_empty());
}

#[test]
fn blk_82_fennel_heals_only_own_board_and_requires_damage() {
    let fennel = by_printing("BLK", "82");
    // Unplayable when only the opponent is damaged.
    let mut pos = Position::vs(
        pmon("BLK 77", &[]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")).dmg(50),
    );
    pos.hand[0] = vec![fennel];
    assert!(!pos.game().legal(play_card(fennel)));

    // Heals 40 from each own creature; opponent is untouched.
    pos.board[0] = pmon("BLK 77", &[]).dmg(50);
    pos.board[OWN_BENCH] = pmon("BLK 75", &[]).dmg(30);
    let mut g = pos.game();
    g.act(play_card(fennel));
    assert_eq!(g.damage(0), 10);
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn blk_85_professors_research_discards_hand_and_draws_seven() {
    let research = by_printing("BLK", "85");
    // Empty deck and no other card in hand: unplayable.
    let mut pos = Position::vs(
        pmon("BLK 77", &[]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    pos.hand[0] = vec![research];
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(play_card(research)));

    // Empty deck with another card in hand: discards hand and draws 0.
    pos.hand[0] = vec![research, card("Fire Energy")];
    let mut g = pos.game();
    let discard_before = g.discard().len();
    g.act(play_card(research));
    while g.state.phase() == Phase::AwaitPrompt {
        assert!(!g.legal(Action::Done));
        g.act(g.legal_actions()[0]);
    }
    assert!(g.hand().is_empty());
    assert_eq!(g.discard().len(), discard_before + 2);
    assert!(g.discard().contains(&research.0));
    assert!(g.discard().contains(&id("Fire Energy")));

    // Non-empty deck with two other hand cards: discards both and draws 7.
    let mut pos = Position::vs(
        pmon("BLK 77", &[]),
        pmon("BLK 78", &[]).under_card(printed("BLK 77")),
    );
    pos.hand[0] = vec![research, card("Fire Energy"), card("Grass Energy")];
    pos.filler = card("Fighting Energy");
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play_card(research));
    while g.state.phase() == Phase::AwaitPrompt {
        assert!(!g.legal(Action::Done));
        g.act(g.legal_actions()[0]);
    }
    assert_eq!(g.hand().len(), 7);
    assert_eq!(g.deck_len(), deck_before - 7);
    assert_eq!(
        sorted(g.discard()),
        sorted(vec![research.0, id("Fire Energy"), id("Grass Energy")])
    );
}
