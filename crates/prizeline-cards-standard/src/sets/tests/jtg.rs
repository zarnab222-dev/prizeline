//! `JTG` card behavior tests.

use crate::test_harness::*;

// Focused unit tests for JTG slice 1-22.
// Note: tests referencing JTG/3 Butterfree and JTG/5 Parasect require Metapod/Paras
// evolution bases to exist in the registry before compiling.

#[test]
fn jtg_1_caterpie_bug_bite_deals_20() {
    let mut g = Position::vs(
        pmon("JTG 1", &["Grass Energy"]),
        pmon("DLR 1", &[]), // Heracross 130 HP, Grass, weak Fire
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn jtg_6_petilil_leaf_step_deals_30() {
    let mut g = Position::vs(
        pmon("JTG 6", &["Grass Energy", "Psychic Energy"]),
        pmon("DLR 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn jtg_7_lilligant_sunny_day_boosts_grass_and_fire_and_stacks() {
    let mut board = empty_board();
    board[0] = pmon("JTG 1", &["Grass Energy"]); // Bug Bite 20
    board[OWN_BENCH] = pmon("JTG 7", &[]).under_printings(["JTG 6"]);
    board[OWN_BENCH + 1] = pmon("JTG 7", &[]).under_printings(["JTG 6"]);
    board[OPP] = pmon("JTG 11", &[]).under_printings(["JTG 10"]); // 260 HP
    let mut g_grass = Position::on(board).game();
    g_grass.act(ATTACK_0);
    assert_eq!(g_grass.damage(OPP), 60); // 20 + 20 + 20

    let mut board_fire = empty_board();
    board_fire[0] = pmon("JTG 22", &["Fire Energy", "Psychic Energy"]); // Scratch 30
    board_fire[OWN_BENCH] = pmon("JTG 7", &[]).under_printings(["JTG 6"]);
    board_fire[OPP] = pmon("DLR 1", &[]); // Grass, weak Fire
    let mut g_fire = Position::on(board_fire).game();
    g_fire.act(ATTACK_0);
    assert_eq!(g_fire.damage(OPP), 100); // (30 + 20) * 2 (before Weakness)

    let mut board_other = empty_board();
    board_other[0] = pmon("DLR 43", &["Psychic Energy"]); // Drowzee (Psychic, 20)
    board_other[OWN_BENCH] = pmon("JTG 7", &[]).under_printings(["JTG 6"]);
    board_other[OPP] = pmon("JTG 11", &[]).under_printings(["JTG 10"]);
    let mut g_psychic = Position::on(board_other).game();
    g_psychic.act(ATTACK_0);
    assert_eq!(g_psychic.damage(OPP), 20);
}

#[test]
fn jtg_8_maractus_exploding_needles_and_corner() {
    // Active Maractus KO'd by opponent attack damage places 6 counters on attacker.
    let mut board = empty_board();
    board[0] = pmon("JTG 11", &["Grass Energy", "Psychic Energy"]).under_printings(["JTG 10"]); // Champignon's Swing 100/180
    board[OPP] = pmon("JTG 8", &[]); // 110 HP
    board[OPP_BENCH] = pmon("JTG 1", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    g.resolve(&[HEADS]); // 180 >= 110 KO
    assert_eq!(g.damage(0), 60);

    // Benched Maractus KO'd by snipe does NOT trigger Exploding Needles.
    let mut b_snipe = empty_board();
    b_snipe[0] = pmon("JTG 111", &["Psychic Energy"]); // Hop's Zacian ex 30 Active + 30 Bench
    b_snipe[OPP] = pmon("JTG 11", &[]).under_printings(["JTG 10"]);
    b_snipe[OPP_BENCH] = pmon("JTG 8", &[]).dmg(80); // 30 left -> KO'd on Bench
    let mut g_snipe = Position::on(b_snipe).game();
    g_snipe.act(ATTACK_0);
    g_snipe.act(target(OPP_BENCH));
    assert_eq!(g_snipe.damage(0), 0);

    // Corner deals 20 and locks opposing Active from retreating.
    let mut b_corner = empty_board();
    b_corner[0] = pmon("JTG 8", &["Psychic Energy"]);
    b_corner[OPP] = pmon("DLR 1", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    b_corner[OPP_BENCH] = pmon("JTG 1", &[]);
    let mut g_corner = Position::on(b_corner).game();
    g_corner.act(ATTACK_0);
    assert_eq!(g_corner.damage(OPP), 20);
    // Advance to opponent's turn; retreat must be illegal.
    g_corner.settle();
    assert_eq!(g_corner.state.chooser(), Seat::P1);
    assert!(!g_corner.legal(retreat(OPP_BENCH)));
}

#[test]
fn jtg_9_karrablast_push_down_opponent_chooses_replacement() {
    let mut board = empty_board();
    board[0] = pmon("JTG 9", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 1", &[]);
    board[OPP_BENCH] = pmon("JTG 1", &[]);
    board[OPP_BENCH + 1] = pmon("JTG 6", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(pid("JTG", "6")));
}

#[test]
fn jtg_10_foongus_and_11_amoonguss_ex() {
    let mut g_f = Position::vs(
        pmon("JTG 10", &["Grass Energy"]),
        pmon("DLR 1", &[]),
    )
    .game();
    g_f.act(ATTACK_0);
    assert_eq!(g_f.damage(OPP), 10);
    assert_ne!(g_f.conditions(OPP) & COND_ASLEEP, 0);

    let g_ex = Position::vs(
        pmon("JTG 11", &["Grass Energy", "Psychic Energy"]).under_printings(["JTG 10"]),
        pmon("JTG 11", &[]).under_printings(["JTG 10"]),
    )
    .game();
    assert_eq!(g_ex.spec.def(pid("JTG", "11")).prize_value, 2);
    let mut g_heads = g_ex.fork();
    g_heads.act(ATTACK_1);
    g_heads.resolve(&[HEADS]);
    assert_eq!(g_heads.damage(OPP), 180);

    let mut g_tails = g_ex.fork();
    g_tails.act(ATTACK_1);
    g_tails.resolve(&[TAILS]);
    assert_eq!(g_tails.damage(OPP), 100);
}

#[test]
fn jtg_12_shelmet_shell_smack_blocks_damage_not_effects_and_bypasses_ignore() {
    // On heads: blocks damage from Foongus Spore Ball 10, but Asleep still applies.
    let mut g = Position::vs(
        pmon("JTG 12", &["Grass Energy", "Psychic Energy"]),
        pmon("JTG 10", &["Grass Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS]);
    assert_eq!(g.damage(OPP), 20);
    // Opponent attacks on their turn.
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);
    assert_ne!(g.conditions(0) & COND_ASLEEP, 0);

    // Effects-ignoring attack (JTG 121 Dudunsparce ex, attack 1: 150 ignoring effects) bypasses shield.
    let mut g_ign = Position::vs(
        pmon("JTG 12", &["Grass Energy", "Psychic Energy"]),
        pmon("JTG 121", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]).under_printings(["JTG 120"]),
    )
    .game();
    g_ign.act(ATTACK_0);
    g_ign.resolve(&[HEADS]);
    assert_eq!(g_ign.state.chooser(), Seat::P1);
    g_ign.act_p1(ATTACK_1);
    // 150 >= 70 HP -> Shelmet is KO'd (slot 0 no longer holds JTG 12).
    assert_ne!(g_ign.slot_def(0), Some(pid("JTG", "12")));
}

#[test]
fn jtg_13_accelgor_poisonous_ploy_conditions_and_switch() {
    let mut board = empty_board();
    board[0] = pmon("JTG 13", &["Grass Energy", "Psychic Energy"]).under_printings(["JTG 12"]);
    board[OWN_BENCH] = pmon("JTG 1", &[]);
    board[OPP] = pmon("DLR 1", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("JTG", "1")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("JTG", "13")));

    // Empty bench: still deals 70 and applies both conditions without prompting;
    // turn ends immediately and Poison checkup adds 10.
    let mut g_empty = Position::vs(
        pmon("JTG 13", &["Grass Energy", "Psychic Energy"]).under_printings(["JTG 12"]),
        pmon("DLR 1", &[]),
    )
    .game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.damage(OPP), 80);
    assert_ne!(g_empty.conditions(OPP) & COND_CONFUSED, 0);
    assert_ne!(g_empty.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn jtg_14_durant_crunch_discards_energy_on_heads_only() {
    let base = Position::vs(
        pmon("JTG 14", &["Grass Energy", "Psychic Energy"]),
        pmon("DLR 1", &["Grass Energy"]),
    )
    .game();
    let mut g_heads = base.fork();
    g_heads.act(ATTACK_0);
    g_heads.resolve(&[HEADS]);
    assert_eq!(g_heads.damage(OPP), 50);
    assert!(g_heads.energy(OPP).is_empty());

    let mut g_tails = base.fork();
    g_tails.act(ATTACK_0);
    g_tails.resolve(&[TAILS]);
    assert_eq!(g_tails.damage(OPP), 50);
    assert_eq!(g_tails.energy(OPP).len(), 1);
}

#[test]
fn jtg_15_virizion_leaf_drain_and_slicing_blade() {
    let mut g = Position::vs(
        pmon("JTG 15", &["Grass Energy", "Psychic Energy"]).dmg(50),
        pmon("DLR 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn jtg_16_sprigatito_tons_of_treading_flips_3_coins() {
    let base = Position::vs(
        pmon("JTG 16", &["Psychic Energy"]),
        pmon("DLR 1", &[]),
    )
    .game();
    for (coins, dmg) in [
        ([TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, TAILS], 10),
        ([HEADS, HEADS, HEADS], 30),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), dmg);
    }
}

#[test]
fn jtg_17_floragato_magical_leaf_heads_bonus_and_heal() {
    let base = Position::vs(
        pmon("JTG 17", &["Psychic Energy", "Psychic Energy"]).under_printings(["JTG 16"]).dmg(40),
        pmon("DLR 1", &[]),
    )
    .game();
    let mut g_heads = base.fork();
    g_heads.act(ATTACK_0);
    g_heads.resolve(&[HEADS]);
    assert_eq!(g_heads.damage(OPP), 60);
    assert_eq!(g_heads.damage(0), 10);

    let mut g_tails = base.fork();
    g_tails.act(ATTACK_0);
    g_tails.resolve(&[TAILS]);
    assert_eq!(g_tails.damage(OPP), 30);
    assert_eq!(g_tails.damage(0), 40);
}

#[test]
fn jtg_19_nymble_20_magmar_22_torchic() {
    let mut g_n = Position::vs(pmon("JTG 19", &["Psychic Energy"]), pmon("DLR 1", &[])).game();
    g_n.act(ATTACK_0);
    assert_eq!(g_n.damage(OPP), 20);

    let mut g_m = Position::vs(
        pmon("JTG 20", &["Fire Energy", "Psychic Energy"]),
        pmon("JTG 11", &[]).under_printings(["JTG 10"]), // 260 HP, Grass, weak Fire
    )
    .game();
    g_m.act(ATTACK_0);
    g_m.resolve(&[HEADS, TAILS]); // Attack flip heads (Burn), checkup flip tails (stays Burned)
    assert_eq!(g_m.damage(OPP), 80); // 30 * 2 (weak Fire) + 20 (Burn checkup)
    assert_ne!(g_m.conditions(OPP) & COND_BURNED, 0);

    let mut g_t = Position::vs(
        pmon("JTG 22", &["Fire Energy", "Psychic Energy"]),
        pmon("JTG 11", &[]).under_printings(["JTG 10"]),
    )
    .game();
    g_t.act(ATTACK_0);
    assert_eq!(g_t.damage(OPP), 60);
}

// Uses `crate::test_harness::*`. All test names prefixed with `jtg_<num>_`.

#[test]
fn jtg_23_combusken_slash_distinct_from_dri_41() {
    let mut board = empty_board();
    board[0] = pmon("JTG 23", &["Fire Energy", "Psychic Energy"]).under_printings(["JTG 22"]);
    board[OPP] = pmon("JTG 40", &[]); // Wailmer (130 HP, neutral to Fire)
    let mut g = Position::on(board).game();
    assert_ne!(pid("JTG", "23"), pid("DRI", "41"));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn jtg_30_reshiram_ex_scorching_fire_discards_one_energy_card() {
    let mut board = empty_board();
    board[0] = pmon("JTG 30", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]); // Wailord (240 HP, neutral to Fire)
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert!(g.choices().contains(&id("Fire Energy")));
    assert!(g.choices().contains(&id("Psychic Energy")));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.damage(OPP), 200);
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Fire Energy"]));
    assert_eq!(g.discard(), ids(&["Psychic Energy"]));
}

#[test]
fn jtg_32_articuno_frigid_fluttering_attaches_and_respects_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("JTG 32", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 40", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Water Energy", "Water Energy", "Fire Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Water Energy")]);
    g.act(choose("Water Energy"));
    g.act(choose("Water Energy"));
    g.settle();
    assert_eq!(
        g.energy(0),
        ids(&["Psychic Energy", "Water Energy", "Water Energy"])
    );
    assert_eq!(g.revealed(), vec![id("Water Energy"), id("Water Energy")]);

    // Same-set reprint alias resolves to JTG-32.
    assert_eq!(pid("JTG", "161"), pid("JTG", "32"));

    // Empty deck: no prompt and no shuffle.
    let mut empty_board_pos = empty_board();
    empty_board_pos[0] = pmon("JTG 32", &["Psychic Energy"]);
    empty_board_pos[OPP] = pmon("JTG 40", &[]);
    let mut empty = Position::on(empty_board_pos);
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn jtg_33_remoraid_flail_scales_with_damage_counters() {
    let mut board = empty_board();
    board[0] = pmon("JTG 33", &["Water Energy"]).dmg(40);
    board[OPP] = pmon("JTG 40", &[]); // neutral to Water
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn jtg_36_lombre_aqua_slash_locks_self_next_turn() {
    let mut board = empty_board();
    board[0] = pmon("JTG 36", &["Water Energy", "Water Energy"]).under_printings(["JTG 35"]);
    board[OPP] = pmon("JTG 40", &[]); // 130 HP, survives 70
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    // Pass opponent's turn back to P0.
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn jtg_41_wailord_hydro_pump_scales_with_water_energy() {
    let mut board = empty_board();
    board[0] = pmon(
        "JTG 41",
        &["Water Energy", "Water Energy", "Water Energy", "Psychic Energy"],
    )
    .under_printings(["JTG 40"]);
    board[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]); // 240 HP, neutral to Water
    let mut g = Position::on(board).game();
    assert_eq!(pid("JTG", "162"), pid("JTG", "41"));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160); // 10 + 50 * 3
}

#[test]
fn jtg_42_regice_blizzard_hits_active_and_all_bench_without_wr() {
    let mut board = empty_board();
    board[0] = pmon("JTG 42", &["Water Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 25", &[]); // Torkoal (weak Water -> 180 -> KO)
    board[OPP_BENCH] = pmon("JTG 25", &[]); // weak Water, Bench takes flat 10
    board[OPP_BENCH + 1] = pmon("JTG 40", &[]); // Bench takes flat 10
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP_BENCH), 10);
    assert_eq!(g.damage(OPP_BENCH + 1), 10);
}

#[test]
fn jtg_43_veluza_ex_purging_strike_optional_hand_discard() {
    let mut board = empty_board();
    board[0] = pmon("JTG 43", &["Water Energy", "Water Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]); // Wailord (240 HP, neutral to Water)
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    // Decline discarding hand -> 120 damage, hand preserved.
    let mut keep = g.fork();
    keep.act(ATTACK_1);
    assert_eq!(keep.legal_actions(), [count(0), count(1)]);
    keep.act(count(0));
    assert_eq!(keep.damage(OPP), 120);
    assert_eq!(keep.hand().len(), 2);

    // Discard entire hand -> 240 damage (KO).
    g.act(ATTACK_1);
    g.act(count(1));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.hand().len(), 1); // 1 Prize taken into hand after KO
    assert_eq!(g.discard(), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(g.view().own_prizes_len, 5);

    // Empty hand: auto-declines without prompting and deals 120.
    let mut empty_b = empty_board();
    empty_b[0] = pmon("JTG 43", &["Water Energy", "Water Energy", "Psychic Energy"]);
    empty_b[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]);
    let mut eg = Position::on(empty_b).game();
    eg.act(ATTACK_1);
    assert_eq!(eg.damage(OPP), 120);
}

#[test]
fn jtg_46_alolan_golem_catapult_and_megaton_fall_recoil() {
    let mut board = empty_board();
    board[0] = pmon("JTG 46", &["Lightning Energy", "Psychic Energy"]).under_printings(["JTG 45", "JTG 44"]);
    board[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]); // Wailord (240 HP, weak Lightning)
    let mut g = Position::on(board).game();

    // Electromagnetic Catapult: 2 heads then tails -> 140 * 2 (weakness) = 280 KO.
    let mut flip = g.fork();
    flip.act(ATTACK_0);
    flip.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(flip.view().own_prizes_len, 5);

    // Megaton Fall: 160 * 2 (weakness) KO + 40 recoil to self.
    g.act(ATTACK_1);
    assert_eq!(g.damage(0), 40);
    assert_eq!(g.view().own_prizes_len, 5);
}

#[test]
fn jtg_48_ionos_electrode_thump_thump_boom_heads_and_tails() {
    let mut board = empty_board();
    board[0] = pmon("JTG 48", &["Lightning Energy", "Lightning Energy"]).under_printings(["JTG 47"]);
    board[OWN_BENCH] = pmon("JTG 47", &[]); // Iono's Voltorb replacement
    board[OPP] = pmon("JTG 41", &[]).under_printings(["JTG 40"]); // Wailord (240 HP)
    board[OPP_BENCH] = pmon("JTG 40", &[]); // Wailmer replacement
    let mut g = Position::on(board).game();

    // Heads: both Active Pokemon are Knocked Out simultaneously.
    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.resolve(&[HEADS]);
    assert_eq!(heads.view().own_prizes_len, 5);
    assert_eq!(heads.view().opp_prizes_len, 5);

    // Tails: only Iono's Electrode is Knocked Out; Wailord survives undamaged.
    g.act(ATTACK_0);
    g.resolve(&[TAILS]);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.view().own_prizes_len, 6);
    assert_eq!(g.view().opp_prizes_len, 5);
}

#[test]
fn jtg_49_ns_joltik_zapping_short_discards_tool_before_damage_and_paralyzes() {
    // With Lucky Helmet: Tool is discarded before damage (so Lucky Helmet does not draw),
    // opponent's Active is Paralyzed, and takes 30 damage.
    let mut board = empty_board();
    board[0] = pmon("JTG 49", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 25", &[]).tools(&["Lucky Helmet"]); // Torkoal (130 HP, neutral to Lightning)
    let mut g = Position::on(board).game();
    let opp_hand_before = g.opp_view().own_hand.len();
    g.act(ATTACK_0);
    assert!(g.tools(OPP).is_empty());
    assert_eq!(g.opp_view().own_discard, vec![id("Lucky Helmet")]);
    // P1 draws 1 for turn start, but Lucky Helmet does not draw 2.
    assert_eq!(g.opp_view().own_hand.len(), opp_hand_before + 1);
    assert_ne!(g.conditions(OPP) & COND_PARALYZED, 0);
    assert_eq!(g.damage(OPP), 30);

    // Without a Tool: deals 30 damage, no Paralysis.
    let mut no_tool_board = empty_board();
    no_tool_board[0] = pmon("JTG 49", &["Psychic Energy", "Psychic Energy"]);
    no_tool_board[OPP] = pmon("JTG 25", &[]);
    let mut ng = Position::on(no_tool_board).game();
    ng.act(ATTACK_0);
    assert_eq!(ng.conditions(OPP) & COND_PARALYZED, 0);
    assert_eq!(ng.damage(OPP), 30);
}

#[test]
fn jtg_50_togedemaru_heads_shields_and_tails_does_not() {
    let mut g = Position::vs(
        pmon("JTG 50", &["Lightning Energy", "Psychic Energy"]),
        pmon("JTG 76", &[]),
    )
    .game();
    let mut tails = g.fork();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 40);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 40);
    assert!(
        !tails
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
}

#[test]
fn jtg_57_alolan_marowak_retaliate_bonus_after_opp_attack_ko() {
    let base = Position::vs(
        pmon("JTG 57", &["Psychic Energy"]).under_printings(["JTG 76"]),
        pmon("JTG 70", &[]),
    );
    let mut boosted = Position::vs(
        pmon("JTG 57", &["Psychic Energy"]).under_printings(["JTG 76"]),
        pmon("JTG 70", &[]),
    );
    boosted.flags[0] = prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
    boosted.history.ko_by_attack = [true, false];

    let mut g_base = base.game();
    g_base.act(ATTACK_0);
    assert_eq!(g_base.damage(OPP), 30);

    let mut g_boosted = boosted.game();
    g_boosted.act(ATTACK_0);
    assert_eq!(g_boosted.damage(OPP), 120);
}

#[test]
fn jtg_58_mr_mime_mimic_draws_opp_hand_size_and_psy_bolt_paralyzes_on_heads() {
    let mut p = Position::vs(
        pmon("JTG 58", &["Psychic Energy", "Psychic Energy"]),
        pmon("JTG 76", &[]),
    );
    p.hand[0] = cards(&["Cubone", "Cubone"]);
    p.hand[1] = cards(&["Cubone", "Cubone", "Cubone", "Cubone"]);
    p.deck[0] = cards(&["Psychic Energy"; 6]);

    let mut g = p.game();
    let mut psy = g.fork();
    g.act(ATTACK_0);
    g.shuffle();
    assert_eq!(g.hand().len(), 4);

    psy.act(ATTACK_1);
    psy.flip(true);
    assert_eq!(psy.damage(OPP), 40);
    assert_ne!(psy.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn jtg_59_shuppet_is_distinct_from_pbl_33() {
    let mut g = Position::vs(pmon("JTG 59", &["Psychic Energy"]), pmon("JTG 76", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_ne!(pid("JTG", "59"), pid("PBL", "33"));
}

#[test]
fn jtg_61_62_beldum_and_metang_are_distinct_from_metal_printings() {
    assert_ne!(pid("JTG", "61"), pid("TEF", "113"));
    assert_ne!(pid("JTG", "61"), pid("CRI", "59"));
    assert_ne!(pid("JTG", "62"), pid("TEF", "114"));

    let mut g = Position::vs(
        pmon("JTG 62", &["Psychic Energy", "Psychic Energy"]).under_printings(["JTG 61"]),
        pmon("JTG 70", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn jtg_63_metagross_conjoined_beams_requires_both_beldum_and_metang_on_bench() {
    let mut board_both = empty_board();
    board_both[0] = pmon("JTG 63", &["Psychic Energy", "Psychic Energy"]).under_printings(["JTG 62", "JTG 61"]);
    board_both[OWN_BENCH] = pmon("JTG 61", &[]);
    board_both[OWN_BENCH + 1] = pmon("JTG 62", &[]).under_printings(["JTG 61"]);
    board_both[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);

    let mut g_both = Position::on(board_both).game();
    g_both.act(ATTACK_1);
    assert_eq!(g_both.damage(OPP), 280);

    // Works with Metal printings of Beldum/Metang too (same species_id).
    let mut board_metal = empty_board();
    board_metal[0] = pmon("JTG 63", &["Psychic Energy", "Psychic Energy"]).under_printings(["JTG 62", "JTG 61"]);
    board_metal[OWN_BENCH] = pmon("TEF 113", &[]);
    board_metal[OWN_BENCH + 1] = pmon("TEF 114", &[]).under_printings(["TEF 113"]);
    board_metal[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);

    let mut g_metal = Position::on(board_metal).game();
    g_metal.act(ATTACK_1);
    assert_eq!(g_metal.damage(OPP), 280);

    // Only Beldum on bench -> base 130 only.
    let mut board_one = empty_board();
    board_one[0] = pmon("JTG 63", &["Psychic Energy", "Psychic Energy"]).under_printings(["JTG 62", "JTG 61"]);
    board_one[OWN_BENCH] = pmon("JTG 61", &[]);
    board_one[OPP] = mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]);

    let mut g_one = Position::on(board_one).game();
    g_one.act(ATTACK_1);
    assert_eq!(g_one.damage(OPP), 130);
}

#[test]
fn jtg_65_oricorio_call_for_family_benches_up_to_two_basics() {
    let mut p = Position::vs(pmon("JTG 65", &["Psychic Energy"]), pmon("JTG 76", &[]));
    p.deck[0] = vec![printed("JTG 71"), printed("JTG 74"), printed("JTG 72")];

    let mut g = p.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), sorted(vec![pid("JTG", "71"), pid("JTG", "74")]));
    g.act(choose_def(pid("JTG", "71")));
    g.act(choose_def(pid("JTG", "74")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("JTG", "71")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("JTG", "74")));
}

#[test]
fn jtg_68_lillies_comfey_inviting_flowers_and_fade_out() {
    let mut p = Position::vs(pmon("JTG 68", &["Psychic Energy"]), pmon("JTG 76", &[]));
    p.board[OWN_BENCH] = pmon("JTG 76", &[]);
    p.deck[0] = vec![
        printed("JTG 56"), // Lillie's Clefairy ex (Basic Lillie)
        printed("JTG 66"), // Lillie's Cutiefly (Basic Lillie)
        printed("JTG 67"), // Lillie's Ribombee (Stage 1 Lillie - excluded)
        printed("JTG 65"), // Oricorio (non-Lillie - excluded)
    ];

    let mut g = p.game();
    let mut fade = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), sorted(vec![pid("JTG", "56"), pid("JTG", "66")]));
    g.act(choose_def(pid("JTG", "56")));
    g.act(choose_def(pid("JTG", "66")));
    g.act(Action::Done);
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("JTG", "56")));
    assert_eq!(g.slot_def(OWN_BENCH + 2), Some(pid("JTG", "66")));

    // Fade Out deals 30 and bounces self + attached Energy to hand, promoting bench.
    fade.act(ATTACK_1);
    assert_eq!(fade.view().prompt_kind, PromptKind::PromoteBenched);
    fade.act(target(OWN_BENCH));
    assert_eq!(fade.damage(OPP), 30);
    assert!(fade.hand().contains(&pid("JTG", "68")));
    assert!(fade.hand().contains(&id("Psychic Energy")));
    assert_eq!(fade.slot_def(0), Some(pid("JTG", "76")));
}

#[test]
fn jtg_69_mimikyu_ex_mischievous_hands_and_ghostly_trip() {
    let mut board = empty_board();
    board[0] = pmon("JTG 69", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 70", &[]);
    board[OPP_BENCH] = pmon("JTG 76", &[]);

    let mut g = Position::on(board).game();
    let mut trip = g.fork();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP));
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 30);

    trip.act(ATTACK_1);
    assert_eq!(trip.damage(OPP), 120);
    assert_ne!(trip.conditions(OPP) & COND_CONFUSED, 0);

    // Single opposing creature still receives 3 counters cleanly.
    let mut solo = Position::vs(
        pmon("JTG 69", &["Psychic Energy", "Psychic Energy"]),
        pmon("JTG 70", &[]),
    )
    .game();
    solo.act(ATTACK_0);
    solo.act(target(OPP));
    assert_eq!(solo.damage(OPP), 30);
}

#[test]
fn jtg_70_dhelmise_bind_down_locks_opp_retreat() {
    assert_ne!(pid("JTG", "70"), pid("PBL", "39"));
    let mut g = Position::vs(
        pmon("JTG 70", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("JTG 75", &[]).under_printings(["JTG 74"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantRetreat)
    );
}

#[test]
fn jtg_73_grimmsnarl_shadowy_knot_scales_with_opp_retreat_cost() {
    let mut g = Position::vs(
        pmon("JTG 73", &["Psychic Energy"]).under_printings(["JTG 72", "JTG 71"]),
        pmon("JTG 63", &[]).under_printings(["JTG 62", "JTG 61"]), // Metagross has Retreat Cost 3 and 170 HP
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn jtg_75_alcremie_ex_heals_damaged_own_slot_once_per_turn() {
    let mut board = empty_board();
    board[0] = pmon("JTG 75", &[]).under_printings(["JTG 74"]).dmg(40);
    board[OWN_BENCH] = pmon("JTG 74", &[]).dmg(30);
    board[OPP] = pmon("JTG 76", &[]);

    let mut g = Position::on(board).game();
    g.act(ability(0));
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    g.act(target(0));
    assert_eq!(g.damage(0), 10);
    assert!(!g.legal(ability(0)));
}

#[test]
fn jtg_80_larvitar_crunch_discards_energy_on_heads() {
    let mut g = Position::vs(
        pmon("JTG 80", &["Fighting Energy", "Fighting Energy"]),
        pmon("JTG 76", &["Psychic Energy"]),
    )
    .game();
    let mut tails = g.fork();

    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 20);
    assert!(g.energy(OPP).is_empty());

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.energy(OPP), vec![id("Psychic Energy")]);
}

#[test]
fn jtg_81_pupitar_take_down_deals_recoil() {
    let mut g = Position::vs(
        pmon("JTG 81", &["Fighting Energy", "Fighting Energy"]).under_printings(["JTG 80"]),
        pmon("JTG 76", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn jtg_82_regirock_rock_armor_and_breaching_lariat() {
    // Rock Armor reduces damage by 30 only when Energy is attached.
    let mut with_energy = Position::vs(
        pmon("JTG 76", &["Fighting Energy", "Fighting Energy"]),
        pmon("JTG 82", &["Fighting Energy"]),
    )
    .game();
    with_energy.act(ATTACK_1); // Cubone Light Punch 20, Grass weakness N/A -> reduced to 0
    assert_eq!(with_energy.damage(OPP), 0);

    let mut no_energy = Position::vs(
        pmon("JTG 76", &["Fighting Energy", "Fighting Energy"]),
        pmon("JTG 82", &[]),
    )
    .game();
    no_energy.act(ATTACK_1); // 20 damage without Energy attached
    assert_eq!(no_energy.damage(OPP), 20);

    // Breaching Lariat ignores Fighting resistance (-30 on JTG 70 Dhelmise, 130 HP).
    let mut ignore_resist = Position::vs(
        pmon("JTG 82", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("JTG 70", &[]), // Psychic, resists Fighting, 130 HP
    )
    .game();
    ignore_resist.act(ATTACK_0);
    assert_eq!(ignore_resist.damage(OPP), 120);
}

// NOTE: JTG/85 Lycanroc depends on JTG/84 Rockruff (held in needs_engine_primitives).
// NOTE: JTG/100 Lokix, JTG/102 Escavalier, and JTG/108 Hop's Corviknight depend on
// Nymble, Karrablast, and Hop's Corvisquire respectively (not yet registered in pool).

#[test]
fn jtg_83_pancham_corkscrew_punch_and_focus_fist() {
    let mut g = Position::vs(
        pmon("JTG 83", &["Fighting Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();

    let mut cork = g.fork();
    cork.act(ATTACK_0);
    assert_eq!(cork.damage(OPP), 20); // 10 * 2 (weak Fighting)

    let mut heads = g.fork();
    heads.act(ATTACK_1);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 100); // 50 * 2 (weak Fighting)

    g.act(ATTACK_1);
    g.flip(false);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn jtg_86_hops_silicobra_turf_maker_searches_stadium_and_respects_empty_deck() {
    let mut pos = Position::vs(
        pmon("JTG 86", &["Fighting Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = cards(&["Postwick", "Psychic Energy"]);
    let mut g = pos.game();

    let mut gnaw = g.fork();
    gnaw.act(ATTACK_1);
    assert_eq!(gnaw.damage(OPP), 40); // 20 * 2 (weak Fighting)

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Postwick")]);
    g.act(choose("Postwick"));
    g.settle();
    assert_eq!(g.hand(), vec![id("Postwick")]);

    let mut empty = Position::vs(
        pmon("JTG 86", &["Fighting Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn jtg_87_hops_sandaconda_rumble_locks_retreat_and_break_ground_hits_own_bench() {
    let mut pos = Position::vs(
        pmon("JTG 87", &["Fighting Energy"; 3]).under(&["Hop's Silicobra"]),
        mon("Mega Kangaskhan ex", &["Psychic Energy"; 4]),
    );
    pos.board[OWN_BENCH] = pmon("JTG 88", &[]); // Fighting, weak Grass (no W/R on Bench)
    pos.board[OWN_BENCH + 1] = pmon("JTG 91", &[]); // Darkness, weak Fighting (no W/R on Bench)
    pos.board[OPP_BENCH] = pmon("JTG 88", &[]);
    let mut g = pos.game();

    let mut rumble = g.fork();
    rumble.act(ATTACK_0);
    assert_eq!(rumble.damage(OPP), 60); // 30 * 2 (weak Fighting)
    assert!(rumble.opp_view().legal_actions.iter().all(|a| !matches!(a, Action::Retreat { .. })));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280); // 140 * 2 (weak Fighting)
    assert_eq!(g.damage(OWN_BENCH), 20);
    assert_eq!(g.damage(OWN_BENCH + 1), 20); // No weakness doubling on own Bench.
}

#[test]
fn jtg_88_toedscool_spray_fluid() {
    let mut g = Position::vs(
        pmon("JTG 88", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20); // 10 * 2 (weak Fighting)
}

#[test]
fn jtg_90_klawf_snipping_pincers_flips_two_and_discards_per_heads() {
    let mut g = Position::vs(
        pmon("JTG 90", &["Fighting Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &["Fire Energy", "Water Energy"]),
    )
    .game();

    let mut hammer = g.fork();
    hammer.act(ATTACK_1);
    assert_eq!(hammer.damage(OPP), 200); // 100 * 2 (weak Fighting)

    let mut two_heads = g.fork();
    two_heads.act(ATTACK_0);
    two_heads.flip(true);
    two_heads.act(choose("Fire Energy"));
    two_heads.flip(true);
    assert!(two_heads.energy(OPP).is_empty());

    let mut one_head = g.fork();
    one_head.act(ATTACK_0);
    one_head.flip(true);
    one_head.act(choose("Fire Energy"));
    one_head.flip(false);
    assert_eq!(one_head.energy(OPP), vec![id("Water Energy")]);

    g.act(ATTACK_0);
    g.flip(false);
    g.flip(false);
    assert_eq!(g.energy(OPP), ids(&["Fire Energy", "Water Energy"]));
}

#[test]
fn jtg_91_koffing_attacks_and_jtg_93_paldean_wooper_trip_over() {
    let mut k = Position::vs(
        pmon("JTG 91", &["Darkness Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut tackle = k.fork();
    tackle.act(ATTACK_0);
    assert_eq!(tackle.damage(OPP), 10);
    k.act(ATTACK_1);
    assert_eq!(k.damage(OPP), 20);

    let mut w = Position::vs(
        pmon("JTG 93", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut heads = w.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);
    w.act(ATTACK_0);
    w.flip(false);
    assert_eq!(w.damage(OPP), 10);
}

#[test]
fn jtg_94_paldean_clodsire_ex_poison_ring_and_giga_impact() {
    let mut pos = Position::vs(
        pmon("JTG 94", &["Darkness Energy", "Darkness Energy", "Psychic Energy"])
            .under(&["Paldean Wooper"]),
        mon("Mega Kangaskhan ex", &["Psychic Energy"; 4]),
    );
    pos.board[OPP_BENCH] = pmon("JTG 88", &[]);
    let mut g = pos.game();

    let mut ring = g.fork();
    ring.act(ATTACK_0);
    assert_eq!(ring.damage(OPP), 70); // 60 + 10 (Poison checkup)
    assert_eq!(ring.conditions(OPP) & COND_POISONED, COND_POISONED);
    assert!(ring.opp_view().legal_actions.iter().all(|a| !matches!(a, Action::Retreat { .. })));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 220);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn jtg_99_pangoro_torment_locks_chosen_attack_and_power_tackle_locks_self() {
    let mut g = Position::vs(
        pmon("JTG 99", &["Darkness Energy", "Darkness Energy", "Psychic Energy"])
            .under(&["Pancham"]),
        mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Drakloak", "Dreepy"]),
    )
    .game();

    let mut torment = g.fork();
    torment.act(ATTACK_0);
    assert_eq!(torment.damage(OPP), 30);
    torment.act(count(0));
    torment.settle();
    assert_eq!(torment.view().active_seat, Seat::P1);
    assert!(!torment.opp_view().legal_actions.contains(&ATTACK_0));
    assert!(torment.opp_view().legal_actions.contains(&ATTACK_1));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn jtg_100_lokix_low_sweep() {
    let mut g = Position::vs(
        pmon("JTG 100", &["Darkness Energy"]).under(&["Nymble"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn jtg_101_bombirdier_drop_shot_discards_all_energy_and_respects_wr_only_on_active() {
    let mut pos = Position::vs(
        pmon("JTG 101", &["Darkness Energy", "Darkness Energy", "Psychic Energy"]),
        mon("Latias ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Latias ex", &[]);
    // Raise HP so the 240-damage Weakness hit on Active is directly observable without KO promotion.
    pos.patch_defs = Some(|defs| {
        defs[id("Latias ex").0 as usize].hp = 300;
    });
    let mut g = pos.game();

    let mut glide = g.fork();
    glide.act(ATTACK_0);
    assert_eq!(glide.damage(OPP), 40); // 20 * 2 (weak Darkness)

    let mut bench_hit = g.fork();
    bench_hit.act(ATTACK_1);
    bench_hit.act(target(OPP_BENCH));
    assert!(bench_hit.energy(0).is_empty());
    assert_eq!(bench_hit.discard().len(), 3);
    assert_eq!(bench_hit.damage(OPP_BENCH), 120); // No Weakness on Bench.

    g.act(ATTACK_1);
    g.act(target(OPP));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.damage(OPP), 240); // Weakness applied to Active (120 * 2).
}

#[test]
fn jtg_102_escavalier_iron_buster_locks_next_turn() {
    let mut g = Position::vs(
        pmon("JTG 102", &["Metal Energy", "Psychic Energy"]).under(&["Karrablast"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut pierce = g.fork();
    pierce.act(ATTACK_0);
    assert_eq!(pierce.damage(OPP), 20);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn jtg_103_104_105_ns_klink_line_coin_flips_and_confuse() {
    let mut klink = Position::vs(
        pmon("JTG 103", &["Metal Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut k2 = klink.fork();
    k2.act(ATTACK_0);
    k2.flip(true);
    k2.flip(true);
    assert_eq!(k2.damage(OPP), 20);
    klink.act(ATTACK_0);
    klink.flip(true);
    klink.flip(false);
    assert_eq!(klink.damage(OPP), 10);

    let mut klang = Position::vs(
        pmon("JTG 104", &["Metal Energy", "Psychic Energy"]).under(&["N's Klink"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut gears = klang.fork();
    gears.act(ATTACK_0);
    assert_eq!(gears.damage(OPP), 20);
    assert_eq!(gears.conditions(OPP) & COND_CONFUSED, COND_CONFUSED);
    klang.act(ATTACK_1);
    assert_eq!(klang.damage(OPP), 40);

    let mut klinklang = Position::vs(
        pmon("JTG 105", &["Metal Energy", "Metal Energy", "Psychic Energy"])
            .under_printings(["JTG 104", "JTG 103"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut triple = klinklang.fork();
    triple.act(ATTACK_1);
    triple.flip(true);
    triple.flip(true);
    triple.flip(false);
    assert_eq!(triple.damage(OPP), 240);
    klinklang.act(ATTACK_1);
    klinklang.flip(false);
    klinklang.flip(false);
    klinklang.flip(false);
    assert_eq!(klinklang.damage(OPP), 0);
}

#[test]
fn jtg_106_galarian_stunfisk_bounding_bite_recoil() {
    let mut g = Position::vs(
        pmon("JTG 106", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    let mut slap = g.fork();
    slap.act(ATTACK_0);
    assert_eq!(slap.damage(OPP), 40);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn jtg_108_hops_corviknight_shoot_through_and_steel_wing() {
    let mut pos = Position::vs(
        pmon("JTG 108", &["Metal Energy", "Metal Energy", "Psychic Energy"])
            .under_printings(["JTG 134", "JTG 133"]),
        mon("Mega Kangaskhan ex", &["Psychic Energy"; 4]),
    );
    pos.board[OPP_BENCH] = pmon("JTG 88", &[]);
    let mut g = pos.game();

    let mut shoot = g.fork();
    shoot.act(ATTACK_0);
    shoot.act(target(OPP_BENCH));
    assert_eq!(shoot.damage(OPP), 50);
    assert_eq!(shoot.damage(OPP_BENCH), 50);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 60)
    );
}

// Uses `crate::test_harness::*`. All test names are prefixed with `jtg_<num>_`.

#[test]
fn jtg_109_110_cufant_and_copperajah_plain_attacks() {
    let mut board = empty_board();
    board[0] = pmon("JTG 110", &["Metal Energy", "Metal Energy", "Psychic Energy", "Psychic Energy"]).under(&["Cufant"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]); // 320 HP Dragon, no W/R
    let mut g = Position::on(board).game();

    let mut ram = g.fork();
    ram.act(ATTACK_0);
    assert_eq!(ram.damage(OPP), 100);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
}

#[test]
fn jtg_112_bagon_reckless_charge_deals_recoil() {
    let mut board = empty_board();
    board[0] = pmon("JTG 112", &["Fire Energy", "Water Energy"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn jtg_113_shelgon_guard_press_reduces_next_attack_damage() {
    let mut board = empty_board();
    board[0] = pmon("JTG 113", &["Psychic Energy", "Psychic Energy"]).under(&["Bagon"]);
    board[OPP] = pmon("JTG 110", &["Metal Energy", "Metal Energy", "Psychic Energy"]).under(&["Cufant"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().active_seat, Seat::P1);
    g.act_p1(ATTACK_0); // Ram 100 - 30 = 70
    assert_eq!(g.damage(0), 70);
}

#[test]
fn jtg_114_salamence_ex_wide_blast_and_dragon_impact() {
    let mut board = empty_board();
    board[0] = pmon("JTG 114", &["Fire Energy", "Water Energy", "Psychic Energy", "Psychic Energy"])
        .under(&["Shelgon", "Bagon"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    board[OPP_BENCH] = pmon("JTG 118", &[]); // 60 HP
    board[OPP_BENCH + 1] = pmon("JTG 130", &[]); // 120 HP
    let mut g = Position::on(board).game();

    let mut wide = g.fork();
    wide.act(ATTACK_0);
    assert_eq!(wide.damage(OPP), 0);
    assert_eq!(wide.damage(OPP_BENCH), 50);
    assert_eq!(wide.damage(OPP_BENCH + 1), 50);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 300);
    let mut discarded = 0;
    while g.state.phase() == Phase::AwaitPrompt {
        let act = g.legal_actions()[0];
        g.act(act);
        discarded += 1;
    }
    assert!(discarded >= 1);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn jtg_115_druddigon_dragons_fury_attaches_fire_from_discard_to_dragon() {
    let mut board = empty_board();
    board[0] = pmon("JTG 115", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("JTG 112", &[]);
    board[OWN_BENCH + 1] = pmon("JTG 118", &[]); // Colorless, not eligible
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Fire Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    while g.state.phase() == Phase::AwaitPrompt {
        if g.choices().contains(&id("Fire Energy")) {
            g.act(choose("Fire Energy"));
        } else {
            let slots = g.slot_choices();
            assert_eq!(slots, vec![0, OWN_BENCH]);
            g.act(target(OWN_BENCH));
        }
    }
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy"]));

    // Without Fire Energy in discard: still deals 20 with no prompt.
    let mut no_fire = Position::on({
        let mut b = empty_board();
        b[0] = pmon("JTG 115", &["Psychic Energy"]);
        b[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
        b
    });
    no_fire.discard[0] = cards(&["Water Energy"]);
    let mut ng = no_fire.game();
    ng.act(ATTACK_0);
    assert_eq!(ng.damage(OPP), 20);
    assert_eq!(ng.view().active_seat, Seat::P1);
}

#[test]
fn jtg_122_kecleon_stealth_attack_protects_on_heads() {
    let mut board = empty_board();
    board[0] = pmon("JTG 122", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 130", &["Psychic Energy"]); // Drampa Ram 30
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 80);
    heads.act_p1(ATTACK_0);
    assert_eq!(heads.damage(0), 0);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 80);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn jtg_123_tropius_fruit_bearing_discards_one_then_draws_three() {
    let mut board = empty_board();
    board[0] = pmon("JTG 123", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy"]);
    pos.deck[0] = cards(&["Water Energy", "Grass Energy", "Metal Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.discard(), ids(&["Fire Energy"]));
    assert_eq!(g.hand().len(), 3);

    // Empty hand: no discard, no draw.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("JTG 123", &["Psychic Energy"]);
        b[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
        b
    });
    empty.hand[0].clear();
    empty.deck[0] = cards(&["Water Energy", "Grass Energy", "Metal Energy"]);
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.hand().len(), 0);
    assert!(eg.discard().is_empty());
}

#[test]
fn jtg_124_audino_beckon_recovers_supporter_from_discard() {
    let mut board = empty_board();
    board[0] = pmon("JTG 124", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Black Belt's Training", "Fire Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Black Belt's Training"]));
    g.act(choose("Black Belt's Training"));
    assert_eq!(g.hand(), ids(&["Black Belt's Training"]));
    assert_eq!(g.discard(), ids(&["Fire Energy"]));
}

#[test]
fn jtg_125_minccino_is_distinct_from_cri_72() {
    let mut board = empty_board();
    board[0] = pmon("JTG 125", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn jtg_128_noivern_tuning_echo_ignores_cost_when_hand_sizes_equal() {
    let mut board = empty_board();
    board[0] = pmon("JTG 128", &[]).under(&["Noibat"]); // 0 Energy attached
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    pos.hand[1] = cards(&["Grass Energy", "Metal Energy"]);
    let mut eq = pos.game();

    assert!(eq.legal(ATTACK_0));
    eq.act(ATTACK_0);
    assert_eq!(eq.damage(OPP), 110);
    assert_eq!(eq.conditions(OPP) & COND_CONFUSED, COND_CONFUSED);

    // Unequal hand sizes: Frightening Howl is not usable with 0 Energy.
    pos.hand[1].push(card("Psychic Energy"));
    let ne = pos.game();
    assert!(!ne.legal(ATTACK_0));
}

#[test]
fn jtg_131_132_skwovet_and_greedent_draw_attacks() {
    let mut board = empty_board();
    board[0] = pmon("JTG 132", &["Psychic Energy", "Psychic Energy"]).under(&["Skwovet"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.hand().len(), 2);
}

#[test]
fn jtg_133_hops_rookidee_intimidating_stare_reduces_defending_attack() {
    let mut board = empty_board();
    board[0] = pmon("JTG 133", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 130", &["Psychic Energy"]); // Drampa Ram 30
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    g.act_p1(ATTACK_0); // 30 - 20 = 10
    assert_eq!(g.damage(0), 10);
}

#[test]
fn jtg_137_cramorant_ceaseless_spitting_scales_with_heads_until_tails() {
    let mut board = empty_board();
    board[0] = pmon("JTG 137", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 114", &[]).under(&["Shelgon", "Bagon"]);
    let mut g = Position::on(board).game();

    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.resolve(&[TAILS]);
    assert_eq!(zero.damage(OPP), 0);

    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, HEADS, TAILS]);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn jtg_139_lechonk_ram_deals_10_damage() {
    let mut board = empty_board();
    board[0] = pmon("JTG 139", &["Psychic Energy"]);
    board[OPP] = pmon("JTG 141", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn jtg_140_oinkologne_aromatic_stomps_heads_locks_opp_and_tails_does_not() {
    let mut board = empty_board();
    board[0] = pmon("JTG 140", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
        .under_card(printed("JTG 139"));
    board[OPP] = pmon("JTG 141", &["Psychic Energy", "Psychic Energy"]);
    let mut g = Position::on(board).game();

    // Heads: deals 50 and prevents defending Squawkabilly from attacking on P1's next turn.
    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 50);
    assert_eq!(heads.state.chooser(), Seat::P1);
    assert!(!heads.legal(ATTACK_0));
    assert!(!heads.legal(ATTACK_1));
    assert!(heads.legal(Action::EndTurn));

    // Tails: deals 50 and does not lock defending Squawkabilly.
    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 50);
    assert_eq!(tails.state.chooser(), Seat::P1);
    assert!(tails.legal(ATTACK_0));
    assert!(tails.legal(ATTACK_1));

    // Headbutt Bounce: flat 120 (KOs 70 HP Squawkabilly).
    g.act(ATTACK_1);
    assert_eq!(g.slot_def(OPP), None);
}

#[test]
fn jtg_141_squawkabilly_add_on_draws_two_and_hyper_voice_hits_40() {
    let mut board = empty_board();
    board[0] = pmon("JTG 141", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("JTG 139", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    let mut draw = g.fork();
    draw.act(ATTACK_0);
    assert_eq!(sorted(draw.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(draw.damage(OPP), 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn jtg_142_billy_and_onare_bonus_draw_threshold_and_empty_deck() {
    let make = |extra_hand: usize, deck_cards: Vec<Card>| {
        let mut board = empty_board();
        board[0] = pmon("JTG 139", &[]);
        board[OPP] = pmon("JTG 139", &[]);
        let mut pos = Position::on(board);
        pos.pad = Pad::Discard;
        pos.hand[0] = std::iter::once(printed("JTG 142"))
            .chain(vec![card("Fire Energy"); extra_hand])
            .collect();
        pos.deck[0] = deck_cards;
        pos.game()
    };

    // 7 other cards -> draw 2 -> hand is 9 (< 10), no bonus draw.
    let mut nine = make(7, vec![card("Water Energy"); 5]);
    nine.act(play_card(printed("JTG 142")));
    assert_eq!(nine.hand().len(), 9);
    assert_eq!(nine.deck_len(), 3);

    // 8 other cards -> draw 2 -> hand is 10 (>= 10), draws 2 more for 12.
    let mut ten = make(8, vec![card("Water Energy"); 5]);
    ten.act(play_card(printed("JTG 142")));
    assert_eq!(ten.hand().len(), 12);
    assert_eq!(ten.deck_len(), 1);

    // Empty deck -> unplayable.
    let empty = make(3, vec![]);
    assert!(!empty.legal(play_card(printed("JTG 142"))));
}

#[test]
fn jtg_149_iris_fighting_spirit_discard_cost_and_draw_until_six() {
    let make = |others: Vec<Card>, deck_cards: Vec<Card>| {
        let mut board = empty_board();
        board[0] = pmon("JTG 139", &[]);
        board[OPP] = pmon("JTG 139", &[]);
        let mut pos = Position::on(board);
        pos.pad = Pad::Discard;
        pos.hand[0] = std::iter::once(printed("JTG 149"))
            .chain(others)
            .collect();
        pos.deck[0] = deck_cards;
        pos.game()
    };

    // No other card to discard -> unplayable.
    let solo = make(vec![], vec![card("Water Energy"); 6]);
    assert!(!solo.legal(play_card(printed("JTG 149"))));

    // 7 other cards -> after discarding 1, hand would already be 6 -> unplayable.
    let too_full = make(vec![card("Fire Energy"); 7], vec![card("Water Energy"); 6]);
    assert!(!too_full.legal(play_card(printed("JTG 149"))));

    // Empty deck -> unplayable even with discardable cards.
    let empty_deck = make(vec![card("Fire Energy"); 2], vec![]);
    assert!(!empty_deck.legal(play_card(printed("JTG 149"))));

    // 6 other cards -> discard 1 (5 left) -> draw 1 to reach 6.
    let mut edge = make(vec![card("Fire Energy"); 6], vec![card("Water Energy"); 3]);
    edge.act(play_card(printed("JTG 149")));
    edge.act(choose("Fire Energy"));
    assert_eq!(edge.hand().len(), 6);
    assert_eq!(edge.deck_len(), 2);

    // 2 other cards -> discard 1 (1 left) -> draw 5 to reach 6.
    let mut normal = make(
        vec![card("Fire Energy"), card("Grass Energy")],
        vec![card("Water Energy"); 6],
    );
    normal.act(play_card(printed("JTG 149")));
    normal.act(choose("Fire Energy"));
    assert_eq!(normal.hand().len(), 6);
    assert_eq!(normal.deck_len(), 1);
    assert!(normal.discard().contains(&id("Fire Energy")));
}

#[test]
fn jtg_155_professors_research_discards_hand_and_draws_seven_with_edge_gates() {
    let make = |others: Vec<Card>, deck_cards: Vec<Card>| {
        let mut board = empty_board();
        board[0] = pmon("JTG 139", &[]);
        board[OPP] = pmon("JTG 139", &[]);
        let mut pos = Position::on(board);
        pos.pad = Pad::Discard;
        pos.hand[0] = std::iter::once(printed("JTG 155"))
            .chain(others)
            .collect();
        pos.deck[0] = deck_cards;
        pos.game()
    };

    // Normal: discards both other cards and draws 7.
    let mut g = make(
        vec![card("Fire Energy"), card("Grass Energy")],
        vec![card("Water Energy"); 8],
    );
    g.act(play_card(printed("JTG 155")));
    g.act(choose("Fire Energy"));
    g.act(choose("Grass Energy"));
    assert_eq!(g.hand().len(), 7);
    assert_eq!(g.deck_len(), 1);
    assert!(g.discard().contains(&id("Fire Energy")));
    assert!(g.discard().contains(&id("Grass Energy")));

    // Empty hand (only Professor's Research), non-empty deck -> playable, draws 7.
    let mut solo = make(vec![], vec![card("Water Energy"); 7]);
    solo.act(play_card(printed("JTG 155")));
    assert_eq!(solo.hand().len(), 7);
    assert_eq!(solo.deck_len(), 0);

    // Empty deck, has another card -> playable, discards and draws 0.
    let mut no_deck = make(vec![card("Fire Energy")], vec![]);
    no_deck.act(play_card(printed("JTG 155")));
    no_deck.act(choose("Fire Energy"));
    assert_eq!(no_deck.hand().len(), 0);
    assert!(no_deck.discard().contains(&id("Fire Energy")));

    // Both empty -> unplayable.
    let dead = make(vec![], vec![]);
    assert!(!dead.legal(play_card(printed("JTG 155"))));
}

#[test]
fn jtg_158_super_potion_heals_60_and_discards_energy_when_present() {
    // Undamaged board -> unplayable even with Energy attached.
    let mut board_clean = empty_board();
    board_clean[0] = pmon("JTG 140", &["Fire Energy"]).under_printings(["JTG 139"]);
    board_clean[OPP] = pmon("JTG 139", &[]);
    let mut pos_clean = Position::on(board_clean);
    pos_clean.hand[0] = vec![printed("JTG 158")];
    assert!(!pos_clean.game().legal(play_card(printed("JTG 158"))));

    // Damaged slot with 2 distinct Energy AND damaged bench slot with 0 Energy.
    let mut board = empty_board();
    board[0] = pmon("JTG 140", &["Fire Energy", "Water Energy"]).under_printings(["JTG 139"]).dmg(80);
    board[OWN_BENCH] = pmon("JTG 139", &[]).dmg(30);
    board[OPP] = pmon("JTG 139", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("JTG 158")];
    let mut g = pos.game();

    // Branch A: heal Active (80 -> 20) and choose which Energy to discard.
    let mut with_energy = g.fork();
    with_energy.act(play_card(printed("JTG 158")));
    assert_eq!(with_energy.slot_choices(), vec![0, OWN_BENCH]);
    with_energy.act(target(0));
    assert_eq!(with_energy.damage(0), 20);
    assert_eq!(with_energy.choices(), ids(&["Fire Energy", "Water Energy"]));
    with_energy.act(choose("Fire Energy"));
    assert_eq!(with_energy.energy(0), ids(&["Water Energy"]));
    assert!(with_energy.discard().contains(&id("Fire Energy")));

    // Branch B: heal bench with 0 Energy attached (30 -> 0) and skip discard.
    g.act(play_card(printed("JTG 158")));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.energy(OWN_BENCH), vec![]);
    assert_eq!(g.damage(0), 80);
}
