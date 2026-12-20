//! `TWM` card behavior tests.

use crate::test_harness::*;


#[test]
fn twm_1_tangela_attacks() {
    let mut g = Position::vs(
        pmon("TWM 1", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("TWM 1", &["Grass Energy", "Psychic Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn twm_2_tangrowth_thicket_body_and_loom_over() {
    // Loom Over: 150 - 10 * counters (with 4 counters -> 110).
    let mut g = Position::vs(
        pmon("TWM 2", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Tangela"])
            .dmg(40),
        pmon("TWM 2", &[]).under(&["Tangela"]),
    )
    .game();
    g.act(ATTACK_0);
    // Thicket Body on defending Tangrowth reduces 110 by 30 -> 80.
    assert_eq!(g.damage(OPP), 80);

    // 15+ damage counters (with boosted max HP via Hero's Cape -> 250 HP) clamps Loom Over to 0.
    let mut g2 = Position::vs(
        pmon("TWM 2", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Tangela"])
            .tools(&["Hero's Cape"])
            .dmg(160),
        pmon("TWM 1", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 0);
}

#[test]
fn twm_4_spinarak_bug_bite() {
    let mut g = Position::vs(
        pmon("TWM 4", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn twm_6_sunkern_bullet_seed_counts_heads() {
    // 3 heads, 1 tail -> single hit of 30.
    let mut g = Position::vs(
        pmon("TWM 6", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(false);
    g.flip(true);
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);

    // All tails -> 0 damage.
    let mut g2 = Position::vs(
        pmon("TWM 6", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    for _ in 0..4 {
        g2.flip(false);
    }
    assert_eq!(g2.damage(OPP), 0);
}

#[test]
fn twm_7_sunflora_redirected_sunlight_and_mega_drain() {
    let mut board = empty_board();
    board[0] = pmon("TWM 7", &["Grass Energy"]).under(&["Sunkern"]);
    board[OPP] = pmon("TWM 28", &["Fire Energy"]);
    board[OPP_BENCH] = pmon("TWM 26", &["Fire Energy", "Fire Energy"]);
    let mut g = Position::on(board).game();
    // 3 Fire Energy across opponent's board -> 180 damage (KO's 80 HP Slugma).
    g.act(ATTACK_0);
    assert_eq!(g.view().own_prizes_len, 5);

    let mut g2 = Position::vs(
        pmon("TWM 7", &["Grass Energy", "Psychic Energy"])
            .under(&["Sunkern"])
            .dmg(40),
        pmon("TWM 1", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 50);
    assert_eq!(g2.damage(0), 10);
}

#[test]
fn twm_8_heracross_body_slam_and_seismic_toss() {
    let mut g = Position::vs(
        pmon("TWM 8", &["Grass Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 60);
    assert_ne!(g.conditions(OPP) & COND_PARALYZED, 0);

    let mut g2 = Position::vs(
        pmon(
            "TWM 8",
            &["Grass Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"],
        ),
        pmon("TWM 2", &[]).under(&["Tangela"]),
    )
    .game();
    g2.act(ATTACK_1);
    // 130 minus 30 (Thicket Body) = 100.
    assert_eq!(g2.damage(OPP), 100);
}

#[test]
fn twm_9_volbeat_quick_sign_and_coordinated_strike() {
    // Quick Sign is usable on turn 1 going first.
    let mut pos = Position::vs(
        pmon("TWM 9", &["Psychic Energy"]),
        pmon("TWM 1", &[]),
    );
    pos.turn = 1;
    pos.deck[0] = vec![printed("TWM 10"), printed("TWM 1")];
    let mut g = pos.game();
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g.act(choose_card(printed("TWM 10")));
    g.act(choose_card(printed("TWM 1")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("TWM", "10")));

    // Coordinated Strike deals 80 when Illumise is on Bench, 20 otherwise.
    let mut board = empty_board();
    board[0] = pmon("TWM 9", &["Psychic Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("TWM 10", &[]);
    board[OPP] = pmon("TWM 30", &[]);
    let mut g2 = Position::on(board).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 80);

    let mut g3 = Position::vs(
        pmon("TWM 9", &["Psychic Energy", "Psychic Energy"]),
        pmon("TWM 30", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    assert_eq!(g3.damage(OPP), 20);
}

#[test]
fn twm_10_illumise_slowing_perfume_turn_gate_and_shuffle() {
    // Turn 1 going first: Slowing Perfume is NOT legal.
    let mut p1 = Position::vs(
        pmon("TWM 10", &["Psychic Energy"]),
        pmon("TWM 1", &[]),
    );
    p1.turn = 1;
    assert!(!p1.game().legal(ATTACK_0));

    // Turn 2 going second: legal and shuffles chosen opp Bench + attachments into opp deck.
    let mut board = empty_board();
    board[0] = pmon("TWM 10", &["Psychic Energy"]);
    board[OPP] = pmon("TWM 1", &[]);
    board[OPP_BENCH] = pmon("TWM 26", &["Fire Energy"]);
    let mut p2 = Position::on(board);
    p2.turn = 2;
    p2.first_seat = Seat::P1;
    let mut g2 = p2.game();
    let opp_deck_before = g2.view().opp_deck_len;
    assert!(g2.legal(ATTACK_0));
    g2.act(ATTACK_0);
    g2.act(target(OPP_BENCH));
    g2.settle();
    assert_eq!(g2.slot_def(OPP_BENCH), None);
    assert_eq!(g2.view().opp_deck_len, opp_deck_before + 1); // +2 bounced - 1 P1 turn-start draw

    // Turn 3+: Slowing Perfume is NOT legal again.
    let mut p3 = Position::vs(
        pmon("TWM 10", &["Psychic Energy"]),
        pmon("TWM 1", &[]),
    );
    p3.turn = 3;
    assert!(!p3.game().legal(ATTACK_0));
}

#[test]
fn twm_11_leafeon_leaflet_blessings() {
    let mut board = empty_board();
    board[0] = pmon("TWM 11", &["Psychic Energy"]).under(&["Eevee"]);
    board[OWN_BENCH] = pmon("TWM 1", &[]).dmg(60);
    board[OPP] = pmon("TWM 1", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![card("Grass Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(choose("Grass Energy"));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.energy(OWN_BENCH).len(), 1);
}

#[test]
fn twm_12_phantump_leech_seed() {
    let mut g = Position::vs(
        pmon("TWM 12", &["Grass Energy", "Psychic Energy"]).dmg(30),
        pmon("TWM 1", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn twm_19_iron_leaves_recovery_net_and_avenging_edge() {
    // Recovery Net recovers 0..=2 Pokémon from discard to hand.
    let mut pos = Position::vs(
        pmon("TWM 19", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    );
    pos.discard[0] = vec![printed("TWM 1"), printed("TWM 4")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_card(printed("TWM 1")));
    g.act(choose_card(printed("TWM 4")));
    assert_eq!(sorted(g.hand()), sorted(vec![pid("TWM", "1"), pid("TWM", "4")]));

    // Avenging Edge: 100 normally (70 after Thicket Body).
    let mut g_base = Position::vs(
        pmon("TWM 19", &["Grass Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 2", &[]).under(&["Tangela"]),
    )
    .game();
    g_base.act(ATTACK_1);
    assert_eq!(g_base.damage(OPP), 70);

    // Avenging Edge after opponent's attack KO'd a friendly Pokémon last turn: 160 (vs 170 HP Vulpix).
    let mut board = empty_board();
    board[0] = pmon("TWM 1", &[]); // 80 HP Grass, weak Fire
    board[OWN_BENCH] = pmon("TWM 19", &["Grass Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("TWM 26", &["Fire Energy", "Fire Energy"]).tools(&["Hero's Cape"]); // 170 HP, Live Coal 40 -> 80 KO
    let mut g_ko = Position::on(board).game();
    g_ko.act(Action::EndTurn);
    // P1 attacks for 80 (KO's Tangela) and takes 1 prize; P0 promotes Iron Leaves.
    g_ko.act_p1(ATTACK_0);
    g_ko.settle();
    if g_ko.state.phase() == Phase::AwaitPrompt {
        while g_ko.state.chooser() == Seat::P1 {
            let a = g_ko.legal_actions()[0];
            g_ko.act_p1(a);
        }
        if g_ko.slot_def(0).is_none() {
            g_ko.act(target(OWN_BENCH));
        }
    }
    g_ko.act(ATTACK_1);
    assert_eq!(g_ko.damage(OPP), 160);
}

#[test]
fn twm_21_poltchageist_tea_server_and_surprise_attack() {
    let mut pos = Position::vs(
        pmon("TWM 21", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    );
    pos.discard[0] = vec![card("Grass Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Grass Energy"));
    assert_eq!(g.hand(), vec![id("Grass Energy")]);

    let mut g2 = Position::vs(
        pmon("TWM 21", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.flip(false);
    assert_eq!(g2.damage(OPP), 0);

    let mut g3 = Position::vs(
        pmon("TWM 21", &["Grass Energy"]),
        pmon("TWM 1", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.flip(true);
    assert_eq!(g3.damage(OPP), 30);
}

#[test]
fn twm_24_teal_mask_ogerpon_attacks() {
    let mut pos = Position::vs(
        pmon("TWM 24", &["Psychic Energy"]),
        pmon("TWM 1", &[]),
    );
    pos.deck[0] = vec![card("Grass Energy"), card("Fire Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Grass Energy"));
    g.act(choose("Fire Energy"));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![id("Grass Energy"), id("Fire Energy")])
    );

    let mut board = empty_board();
    board[0] = pmon("TWM 24", &["Grass Energy", "Psychic Energy"]);
    board[OPP] = pmon("TWM 30", &[]);
    board[OPP_BENCH] = pmon("TWM 1", &[]);
    board[OPP_BENCH + 1] = pmon("TWM 4", &[]);
    let mut g2 = Position::on(board).game();
    g2.act(ATTACK_1);
    // 20 + 20 * 2 = 60.
    assert_eq!(g2.damage(OPP), 60);
}

#[test]
fn twm_26_vulpix_and_twm_27_ninetales() {
    let mut g = Position::vs(
        pmon("TWM 26", &["Fire Energy", "Fire Energy"]),
        pmon("TWM 30", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    let mut g2 = Position::vs(
        pmon("TWM 27", &["Fire Energy", "Fire Energy"]).under(&["Vulpix"]),
        pmon("TWM 30", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    // Burn Checkup flip (tails -> Burn remains, +20 damage).
    g2.flip(false);
    // 90 attack + 20 Burn Checkup = 110.
    assert_eq!(g2.damage(OPP), 110);
    assert_ne!(g2.conditions(OPP) & COND_BURNED, 0);
    assert_ne!(g2.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn twm_28_slugma_and_twm_29_magcargo_ex() {
    let mut g = Position::vs(
        pmon("TWM 28", &["Fire Energy", "Psychic Energy"]),
        pmon("TWM 30", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(false);
    // 20 attack + 20 Burn Checkup = 40.
    assert_eq!(g.damage(OPP), 40);
    assert_ne!(g.conditions(OPP) & COND_BURNED, 0);

    // Magcargo ex Ground Burn: both top cards are Energy -> 420 damage (KO's 270 HP target for 2 Prizes).
    let mut pos = Position::vs(
        pmon("TWM 29", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Slugma"]),
        pmon("TWM 29", &[]).under(&["Slugma"]),
    );
    pos.deck[0] = vec![card("Fire Energy")];
    pos.deck[1] = vec![card("Psychic Energy")];
    let mut g2 = pos.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.view().own_prizes_len, 4);

    // Magcargo ex Ground Burn: only opponent's top card is Energy -> 280 damage.
    let mut pos2 = Position::vs(
        pmon("TWM 29", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Slugma"]),
        pmon("TWM 30", &[]),
    );
    pos2.deck[0] = vec![printed("TWM 1")];
    pos2.deck[1] = vec![card("Psychic Energy")];
    let mut g3 = pos2.game();
    // 280 KO's 130 HP Torkoal.
    g3.act(ATTACK_1);
    assert_eq!(g3.view().own_prizes_len, 5);

    // Magcargo ex Ground Burn: neither top card is Energy -> 140 damage.
    let mut pos3 = Position::vs(
        pmon("TWM 29", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Slugma"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos3.deck[0] = vec![printed("TWM 1")];
    pos3.deck[1] = vec![printed("TWM 1")];
    let mut g4 = pos3.game();
    g4.act(ATTACK_1);
    assert_eq!(g4.damage(OPP), 140);
}

#[test]
fn twm_30_torkoal_ramming_shell_and_fire_spin() {
    let mut g = Position::vs(
        pmon("TWM 30", &["Fire Energy", "Psychic Energy"]),
        pmon("TWM 26", &["Fire Energy", "Fire Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert!(g.state.active_effects_view().iter().any(|e| {
        e.kind == EffectKind::ReduceDamageTakenHost && e.param == 30
    }));
    // Opponent attacks for 40, reduced by 30 -> 10 damage.
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 10);

    let mut g2 = Position::vs(
        pmon("TWM 30", &["Fire Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 30", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.act(choose("Psychic Energy"));
    g2.act(choose("Psychic Energy"));
    assert_eq!(g2.damage(OPP), 110);
    assert_eq!(g2.energy(0).len(), 1);
}

#[test]
fn twm_31_chimchar_firebreathing_coin_flip() {
    let mut heads = Position::vs(
        pmon("TWM 31", &["Fire Energy", "Psychic Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    let mut tails = Position::vs(
        pmon("TWM 31", &["Fire Energy", "Psychic Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
}

#[test]
fn twm_32_monferno_heat_blow_discards_one_energy() {
    let mut g = Position::vs(
        pmon("TWM 32", &["Fire Energy", "Fire Energy", "Psychic Energy"]).under(&["Chimchar"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Psychic Energy"]));
}

#[test]
fn twm_33_infernape_pyro_dance_distinct_elements_and_per_copy() {
    let mut board = empty_board();
    board[0] = pmon("TWM 33", &[]).under(&["Chimchar", "Monferno"]);
    board[OWN_BENCH] = pmon("TWM 33", &[]).under(&["Chimchar", "Monferno"]);
    board[OPP] = mon("Bloodmoon Ursaluna ex", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Fire Energy", "Fighting Energy"]);
    let mut g = pos.game();

    g.act(ability(0));
    g.act(choose("Fire Energy"));
    g.act(target(0));
    // Distinct elements: a second Fire Energy cannot be chosen after picking Fire.
    assert!(!g.choices().contains(&id("Fire Energy")));
    assert!(g.choices().contains(&id("Fighting Energy")));
    g.act(choose("Fighting Energy"));
    g.act(target(0));
    assert_eq!(g.energy(0), ids(&["Fighting Energy", "Fire Energy"]));
    assert!(!g.legal(ability(0)));
    // Second Infernape copy can still use Pyro Dance in the same turn.
    assert!(g.legal(ability(OWN_BENCH)));
    g.act(ability(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy"]));
}

#[test]
fn twm_34_darumaka_and_35_darmanitan_recoil() {
    let mut g34 = Position::vs(
        pmon("TWM 34", &["Fire Energy", "Fire Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g34.act(ATTACK_1);
    assert_eq!(g34.damage(OPP), 50);
    assert_eq!(g34.damage(0), 20);

    let mut g35 = Position::vs(
        pmon("TWM 35", &["Fire Energy", "Fire Energy", "Fire Energy"]).under(&["Darumaka"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g35.act(ATTACK_1);
    assert_eq!(g35.damage(OPP), 210);
    assert_eq!(g35.damage(0), 70);
}

#[test]
fn twm_36_litwick_call_for_family_and_empty_bench_noop() {
    let mut pos = Position::vs(
        pmon("TWM 36", &["Fire Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    );
    pos.deck[0] = cards(&["Darumaka"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Darumaka"));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Darumaka")));

    // Full bench: Call for Family skips deck search and does not shuffle.
    let mut full = empty_board();
    full[0] = pmon("TWM 36", &["Fire Energy"]);
    for offset in 0..5 {
        full[OWN_BENCH + offset] = pmon("TWM 34", &[]);
    }
    full[OPP] = mon("Bloodmoon Ursaluna ex", &[]);
    let mut gf = Position::on(full).game();
    gf.act(ATTACK_0);
    assert_eq!(gf.state.chooser(), Seat::P1);
}

#[test]
fn twm_37_lampent_burn_it_all_up_discards_all_energy() {
    let mut g = Position::vs(
        pmon("TWM 37", &["Fire Energy", "Psychic Energy", "Water Energy"]).under(&["Litwick"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
    assert!(g.energy(0).is_empty());
    assert_eq!(
        sorted(g.discard()),
        ids(&["Fire Energy", "Psychic Energy", "Water Energy"])
    );
}

#[test]
fn twm_40_hearthflame_ogerpon_ex_wrathful_hearth_and_dynamic_blaze() {
    let mut g = Position::vs(
        pmon("TWM 40", &["Fire Energy", "Psychic Energy", "Water Energy"]).dmg(50),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);

    // Against Basic: 140 damage, keeps attached Energy.
    let mut vs_basic = Position::vs(
        pmon("TWM 40", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    vs_basic.act(ATTACK_1);
    assert_eq!(vs_basic.damage(OPP), 140);
    assert_eq!(vs_basic.energy(0).len(), 3);

    // Against Evolution (Stage 1, 380 HP Wailord ex): 280 damage, discards all attached Energy.
    let mut vs_evo = Position::vs(
        pmon("TWM 40", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        pmon("PBL 16", &[]).under(&["Wailmer"]),
    )
    .game();
    vs_evo.act(ATTACK_1);
    assert_eq!(vs_evo.damage(OPP), 280);
    assert!(vs_evo.energy(0).is_empty());
}

#[test]
fn twm_41_poliwag_and_42_poliwhirl_coin_flips_and_sleep() {
    let mut g = Position::vs(
        pmon("TWM 41", &["Water Energy", "Psychic Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.flip(true);
    g.flip(true);
    assert_eq!(g.damage(OPP), 40);

    let mut g_zero = Position::vs(
        pmon("TWM 41", &["Water Energy", "Psychic Energy"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g_zero.act(ATTACK_1);
    g_zero.flip(false);
    g_zero.flip(false);
    assert_eq!(g_zero.damage(OPP), 0);

    let mut g42 = Position::vs(
        pmon("TWM 42", &["Water Energy", "Psychic Energy"]).under(&["Poliwag"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g42.act(ATTACK_0);
    assert_ne!(g42.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn twm_43_poliwrath_jumping_uppercut_keep_or_shuffle() {
    let mut board = empty_board();
    board[0] = pmon("TWM 43", &["Water Energy", "Psychic Energy"]).under(&["Poliwag", "Poliwhirl"]);
    board[OWN_BENCH] = pmon("TWM 41", &[]);
    board[OPP] = mon("Bloodmoon Ursaluna ex", &[]);

    let mut keep = Position::on(board).game();
    keep.act(ATTACK_1);
    keep.act(count(0));
    assert_eq!(keep.damage(OPP), 120);
    assert_eq!(keep.slot_def(0), Some(pid("TWM", "43")));

    let mut shuffle = Position::on(board).game();
    let deck_before = shuffle.deck_len();
    shuffle.act(ATTACK_1);
    shuffle.act(count(1));
    assert_eq!(shuffle.damage(OPP), 240);
    assert_eq!(shuffle.state.prompt_kind(), PromptKind::PromoteBenched);
    shuffle.act(target(OWN_BENCH));
    shuffle.shuffle();
    assert_eq!(shuffle.slot_def(0), Some(pid("TWM", "41")));
    // Poliwrath + Poliwhirl + Poliwag + 2 Energy = 5 cards shuffled into deck.
    assert_eq!(shuffle.deck_len(), deck_before + 5);
}

#[test]
fn twm_45_seaking_peck_off_discards_tool_before_damage() {
    let mut g = Position::vs(
        pmon("TWM 45", &["Water Energy"]).under(&["Goldeen"]),
        mon("Bloodmoon Ursaluna ex", &[]).tools(&["Binding Mochi"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(g.tools(OPP).is_empty());
    assert!(g.view().opp_discard.contains(&id("Binding Mochi")));
}

#[test]
fn twm_48_crawdaunt_snip_snip_and_rampaging_hammer_lock() {
    let mut g = Position::vs(
        pmon("TWM 48", &["Water Energy", "Psychic Energy"]).under(&["Corphish"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    let opp_deck_before = g.view().opp_deck_len;
    g.act(ATTACK_0);
    g.flip(true);
    g.flip(false);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.view().opp_deck_len, opp_deck_before - 2); // 1 milled + 1 P1 turn-start draw

    let mut lock = Position::vs(
        pmon("TWM 48", &["Water Energy", "Water Energy", "Psychic Energy"]).under(&["Corphish"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    lock.act(ATTACK_1);
    assert_eq!(lock.damage(OPP), 180);
    assert!(
        lock.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack && e.subject_seat == Seat::P0)
    );
    lock.act_p1(Action::EndTurn);
    assert!(!lock.legal(ATTACK_0));
    assert!(!lock.legal(ATTACK_1));
}

#[test]
fn twm_49_feebas_flail_and_52_glalie_damage_scaling() {
    let mut g49 = Position::vs(
        pmon("TWM 49", &["Water Energy"]).dmg(20),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    g49.act(ATTACK_0);
    assert_eq!(g49.damage(OPP), 20);

    let mut g52 = Position::vs(
        pmon("TWM 52", &["Water Energy"]).under(&["Snorunt"]),
        mon("Bloodmoon Ursaluna ex", &[]).dmg(30),
    )
    .game();
    g52.act(ATTACK_0);
    assert_eq!(g52.damage(OPP), 90);
}

#[test]
fn twm_55_phione_beckon_and_energy_press() {
    let mut pos = Position::vs(
        pmon("TWM 55", &["Water Energy"]),
        mon("Bloodmoon Ursaluna ex", &["Fire Energy", "Water Energy"]),
    );
    pos.discard[0] = cards(&["Carmine"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Carmine"));
    assert_eq!(g.hand(), vec![id("Carmine")]);
    assert!(g.discard().is_empty());

    let mut g2 = Position::vs(
        pmon("TWM 55", &["Water Energy"]),
        mon("Bloodmoon Ursaluna ex", &["Fire Energy", "Water Energy", "Psychic Energy"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 60);
}

#[test]
fn twm_57_frogadier_numbing_water_paralyzes_on_heads() {
    let mut heads = Position::vs(
        pmon("TWM 57", &["Water Energy"]).under(&["Froakie"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 20);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = Position::vs(
        pmon("TWM 57", &["Water Energy"]).under(&["Froakie"]),
        mon("Bloodmoon Ursaluna ex", &[]),
    )
    .game();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 20);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn twm_58_cramorant_spit_shot_discards_energy_and_snipes_bench_without_wr() {
    let mut pos = Position::vs(
        pmon("TWM 58", &["Water Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("TWM 70", &[]),
    );
    pos.board[OPP_BENCH] = pmon("DLR 23", &[]); // Fire, 190 HP, weak Water: no W/R on Bench (120, not 240)
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.act(target(OPP_BENCH));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.damage(OPP_BENCH), 120);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn twm_62_iron_bundle_interjet_switches_both_only_when_actor_has_bench() {
    // No actor bench: deals 60, opponent does NOT switch.
    let mut pos_no_bench = Position::vs(
        pmon("TWM 62", &["Water Energy", "Psychic Energy"]),
        pmon("TWM 141", &[]), // 260 HP
    );
    pos_no_bench.board[OPP_BENCH] = pmon("TWM 73", &[]);
    let mut g = pos_no_bench.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.slot_def(0), Some(pid("TWM", "62")));
    assert_eq!(g.slot_def(OPP), Some(pid("TWM", "141")));

    // With both benches: actor switches first, then opponent chooses their new Active.
    let mut pos = Position::vs(
        pmon("TWM 62", &["Water Energy", "Psychic Energy"]),
        pmon("TWM 141", &[]), // 260 HP
    );
    pos.board[OWN_BENCH] = pmon("TWM 73", &[]);
    pos.board[OPP_BENCH] = pmon("TWM 85", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("TWM", "73")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("TWM", "62")));
    assert_eq!(g.slot_def(OPP), Some(pid("TWM", "85")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("TWM", "141")));
    assert_eq!(g.damage(OPP_BENCH), 60);
}

#[test]
fn twm_65_zapdos_thunder_wave_and_thunderbolt() {
    let mut g = Position::vs(
        pmon("TWM 65", &["Lightning Energy"]),
        pmon("TWM 85", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.conditions(OPP), COND_PARALYZED);

    let mut g2 = Position::vs(
        pmon("TWM 65", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        pmon("TWM 141", &[]), // 260 HP
    )
    .game();
    g2.act(ATTACK_1);
    assert!(g2.energy(0).is_empty());
    assert_eq!(g2.damage(OPP), 190);
}

#[test]
fn twm_67_luxio_big_bite_locks_opp_retreat() {
    let mut pos = Position::vs(
        pmon("TWM 67", &["Lightning Energy", "Lightning Energy"]).under(&["Shinx"]),
        pmon("TWM 85", &[]),
    );
    pos.board[OPP_BENCH] = pmon("TWM 73", &[]);
    let mut g = pos.game();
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
fn twm_68_luxray_ex_piercing_gaze_and_volt_strike() {
    let mut pos = Position::vs(
        pmon("TWM 68", &["Lightning Energy", "Lightning Energy"]).under(&["Shinx", "Luxio"]),
        pmon("TWM 141", &[]), // 260 HP
    );
    pos.hand[1] = vec![card("Psychic Energy"), card("Lightning Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Lightning Energy"));
    assert_eq!(g.damage(OPP), 120);
    // P1 also draws 1 padding Psychic Energy at start of P1's turn.
    assert_eq!(g.opp_view().own_hand, ids(&["Psychic Energy", "Psychic Energy"]));
    assert_eq!(g.opp_view().own_discard, vec![id("Lightning Energy")]);

    let mut g2 = Position::vs(
        pmon("TWM 68", &["Lightning Energy", "Lightning Energy"]).under(&["Shinx", "Luxio"]),
        pmon("TWM 141", &[]), // 260 HP
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 250);
    assert!(g2.energy(0).is_empty());
}

#[test]
fn twm_69_emolga_sky_wave_damages_all_benched_without_wr() {
    let mut pos = Position::vs(
        pmon("TWM 69", &["Psychic Energy"]),
        pmon("TWM 58", &[]), // weak Lightning -> 20 on Active
    );
    pos.board[OWN_BENCH] = pmon("TWM 58", &[]); // weak Lightning -> 10 on Bench
    pos.board[OPP_BENCH] = pmon("TWM 58", &[]); // weak Lightning -> 10 on Bench
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(OWN_BENCH), 10);
    assert_eq!(g.damage(OPP_BENCH), 10);
}

#[test]
fn twm_70_helioptile_collect_draws_one() {
    let mut g = Position::vs(
        pmon("TWM 70", &["Psychic Energy"]),
        pmon("TWM 85", &[]),
    )
    .game();
    let before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), before + 1);
}

#[test]
fn twm_71_heliolisk_wild_charge_recoil() {
    let mut g = Position::vs(
        pmon("TWM 71", &["Lightning Energy"]).under(&["Helioptile"]),
        pmon("TWM 141", &[]), // 260 HP
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn twm_73_tadbulb_plain_attacks() {
    let mut g = Position::vs(
        pmon("TWM 73", &["Lightning Energy", "Psychic Energy"]),
        pmon("TWM 85", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    let mut g2 = Position::vs(
        pmon("TWM 73", &["Lightning Energy", "Psychic Energy"]),
        pmon("TWM 85", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 20);
}

#[test]
fn twm_74_bellibolt_thunder_shock_paralyzes_on_heads() {
    let mut g = Position::vs(
        pmon("TWM 74", &["Lightning Energy", "Psychic Energy"]).under(&["Tadbulb"]),
        pmon("TWM 85", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.conditions(OPP), COND_PARALYZED);
}

#[test]
fn twm_75_wattrel_thunder_shock_paralyzes_on_heads_not_shield() {
    let mut g = Position::vs(
        pmon("TWM 75", &["Lightning Energy"]),
        pmon("TWM 85", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.conditions(OPP), COND_PARALYZED);
    assert!(
        !g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
}

#[test]
fn twm_81_kadabra_psychic_scales_with_opp_active_energy() {
    let mut g = Position::vs(
        pmon("TWM 81", &["Psychic Energy"]).under(&["Abra"]),
        pmon("TWM 58", &["Water Energy", "Water Energy", "Water Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn twm_83_girafarig_dual_headbutt_hits_own_bench() {
    let mut pos = Position::vs(
        pmon("TWM 83", &["Psychic Energy"]),
        pmon("TWM 58", &[]),
    );
    pos.board[OWN_BENCH] = pmon("TWM 73", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OWN_BENCH), 10);
}

#[test]
fn twm_84_farigiraf_one_derful_rumble_and_eerie_wave() {
    let mut pos = Position::vs(
        pmon("TWM 84", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]).under(&["Girafarig"]),
        pmon("TWM 58", &[]),
    );
    pos.board[OWN_BENCH] = pmon("TWM 71", &[]).under(&["Helioptile"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80); // 2 Stage 1s: Farigiraf + Heliolisk

    let mut g2 = pos.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 80);
    assert_eq!(g2.conditions(OPP), COND_CONFUSED);
}

#[test]
fn twm_85_chimecho_homeward_chime_shuffles_bench_into_deck() {
    let mut pos = Position::vs(
        pmon("TWM 85", &["Psychic Energy", "Psychic Energy"]),
        pmon("TWM 58", &[]),
    );
    pos.board[OWN_BENCH] = pmon("TWM 73", &["Lightning Energy"]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_1);
    g.act(target(OWN_BENCH));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), None);
    assert_eq!(g.deck_len(), deck_before + 2);
}

#[test]
fn twm_86_flabebe_bind_wound_heals_chosen_pokemon() {
    let mut pos = Position::vs(
        pmon("TWM 86", &["Psychic Energy"]),
        pmon("TWM 58", &[]),
    );
    pos.board[OWN_BENCH] = pmon("TWM 83", &[]).dmg(50);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 20);
}

#[test]
fn twm_87_floette_minor_errand_running_reveals_up_to_three_basic_energy() {
    let mut pos = Position::vs(
        pmon("TWM 87", &["Psychic Energy"]).under(&["Flabébé"]),
        pmon("DLR 29", &[]),
    );
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Water Energy",
        "Grass Energy",
        "Psychic Energy",
    ]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    g.act(choose("Grass Energy"));
    g.settle();
    assert_eq!(
        sorted(g.revealed()),
        ids(&["Fire Energy", "Water Energy", "Grass Energy"])
    );
    assert!(g.hand().contains(&id("Fire Energy")));
    assert!(g.hand().contains(&id("Water Energy")));
    assert!(g.hand().contains(&id("Grass Energy")));
}

#[test]
fn twm_88_florges_captivating_invitation_switches_and_confuses_on_heads() {
    let mut board = empty_board();
    board[0] = pmon("TWM 88", &[]).under(&["Flabébé", "Floette"]);
    board[OPP] = pmon("DLR 29", &[]);
    board[OPP_BENCH] = pmon("DLR 1", &[]);
    let mut g = Position::on(board).game();
    g.act(ability(0));
    g.flip(true);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "1")));
    assert_eq!(g.conditions(OPP), COND_CONFUSED);
    // Per-copy once-per-turn: cannot reuse this turn.
    assert!(!g.legal(ability(0)));

    // Tails does not switch or confuse.
    let mut board = empty_board();
    board[0] = pmon("TWM 88", &[]).under(&["Flabébé", "Floette"]);
    board[OPP] = pmon("DLR 29", &[]);
    board[OPP_BENCH] = pmon("DLR 1", &[]);
    let mut g = Position::on(board).game();
    g.act(ability(0));
    g.flip(false);
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "29")));
    assert_eq!(g.conditions(OPP), 0);
}

#[test]
fn twm_89_swirlix_festival_lead_and_sneaky_placement() {
    let mut board = empty_board();
    board[0] = pmon("TWM 89", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 29", &[]);
    board[OPP_BENCH] = pmon("DLR 1", &[]);
    let mut pos = Position::on(board);
    pos.stadium = Some((card("Festival Grounds"), Seat::P0));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);
    // Festival Lead grants a second attack with Festival Grounds in play.
    assert_eq!(g.state.active_seat(), Seat::P0);
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn twm_90_slurpuff_slurp_slurp_outcomes() {
    let base = || {
        Position::vs(
            pmon("TWM 90", &["Psychic Energy", "Psychic Energy"]).under(&["Swirlix"]),
            pmon("DLR 29", &[]),
        )
        .game()
    };

    let mut g = base();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS]);
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.conditions(OPP), 0);

    let mut g = base();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, TAILS]);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.conditions(OPP), 0);

    let mut g = base();
    g.act(ATTACK_0);
    g.resolve(&[TAILS, TAILS]);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.conditions(OPP), COND_CONFUSED);
}

#[test]
fn twm_96_fezandipiti_energy_feather_and_adrena_pheromone() {
    // Energy Feather scales by total attached Energy (30 per unit).
    let mut g = Position::vs(
        pmon("TWM 96", &["Psychic Energy", "Darkness Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);

    // Adrena-Pheromone prevents attack damage on heads when Darkness Energy is attached.
    let mut g = Position::vs(
        pmon("DLR 1", &["Grass Energy"]),
        pmon("TWM 96", &["Darkness Energy"]),
    )
    .game();
    g.act(ATTACK_0); // Heracross 20
    g.flip(true);
    assert_eq!(g.damage(OPP), 0);

    // Tails takes full damage.
    let mut g = Position::vs(
        pmon("DLR 1", &["Grass Energy"]),
        pmon("TWM 96", &["Darkness Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn twm_97_sandshrew_double_scratch() {
    let base = || {
        Position::vs(
            pmon("TWM 97", &["Fighting Energy", "Psychic Energy"]),
            pmon("DLR 29", &[]),
        )
        .game()
    };
    let mut g = base();
    g.act(ATTACK_1);
    g.resolve(&[HEADS, HEADS]);
    assert_eq!(g.damage(OPP), 40);

    let mut g = base();
    g.act(ATTACK_1);
    g.resolve(&[TAILS, HEADS]);
    assert_eq!(g.damage(OPP), 20);

    let mut g = base();
    g.act(ATTACK_1);
    g.resolve(&[TAILS, TAILS]);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn twm_98_sandslash_earthquake_hits_own_bench_ignoring_wr() {
    let mut board = empty_board();
    board[0] = pmon("TWM 98", &["Fighting Energy", "Psychic Energy"]).under(&["Sandshrew"]);
    board[OWN_BENCH] = pmon("DLR 30", &[]); // Lightning, weak Fighting
    board[OPP] = pmon("DLR 29", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    // No Weakness applied to own Benched Pokémon.
    assert_eq!(g.damage(OWN_BENCH), 10);
}

#[test]
fn twm_99_hisuian_growlithe_blazing_destruction_and_take_down() {
    let mut pos = Position::vs(pmon("TWM 99", &[]), pmon("DLR 29", &[]));
    pos.stadium = Some((card("Festival Grounds"), Seat::P1));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.view().stadium.is_none());

    let mut g = Position::vs(
        pmon("TWM 99", &["Fighting Energy", "Psychic Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn twm_100_hisuian_arcanine_proud_fangs_and_searing_flame() {
    // Undamaged bench -> 30.
    let mut board = empty_board();
    board[0] = pmon("TWM 100", &[]).under(&["Hisuian Growlithe"]);
    board[OWN_BENCH] = pmon("DLR 1", &[]);
    board[OPP] = pmon("DLR 29", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    // Damaged bench -> 120.
    let mut board = empty_board();
    board[0] = pmon("TWM 100", &[]).under(&["Hisuian Growlithe"]);
    board[OWN_BENCH] = pmon("DLR 1", &[]).dmg(10);
    board[OPP] = pmon("DLR 29", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    // Searing Flame deals 90 and Burns opposing Active (+20 on Checkup if tails).
    let mut g = Position::vs(
        pmon("TWM 100", &["Fighting Energy", "Fighting Energy", "Psychic Energy"])
            .under(&["Hisuian Growlithe"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_1);
    g.flip(false); // Burn stays; deals +20 Checkup damage.
    assert_eq!(g.damage(OPP), 110);
    assert_eq!(g.conditions(OPP), COND_BURNED);
}

#[test]
fn twm_101_nosepass_power_rush_tails_locks_next_turn_attack() {
    let mut g = Position::vs(
        pmon("TWM 101", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 60);
    g.act(Action::EndTurn); // P1 ends turn -> back to P0 turn 5
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn twm_102_probopass_assault_laser_checks_opp_tool() {
    let mut g = Position::vs(
        pmon("TWM 102", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Nosepass"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);

    let mut g = Position::vs(
        pmon("TWM 102", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under(&["Nosepass"]),
        pmon("DLR 29", &[]).tools(&["Air Balloon"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
}

#[test]
fn twm_103_timburr_best_punch() {
    let mut g = Position::vs(
        pmon("TWM 103", &["Fighting Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 40);

    let mut g = Position::vs(
        pmon("TWM 103", &["Fighting Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn twm_104_gurdurr_superpower_optional_boost_and_recoil() {
    let base = || {
        Position::vs(
            pmon("TWM 104", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
                .under(&["Timburr"]),
            pmon("DLR 29", &[]),
        )
        .game()
    };
    let mut g = base();
    g.act(ATTACK_1);
    g.act(count(0));
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 0);

    let mut g = base();
    g.act(ATTACK_1);
    g.act(count(1));
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn twm_107_hawlucha_prize_count() {
    let mut g = Position::vs(
        pmon("TWM 107", &["Fighting Energy", "Fighting Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);

    let mut pos = Position::vs(
        pmon("TWM 107", &["Fighting Energy", "Fighting Energy"]),
        pmon("DLR 29", &[]),
    );
    pos.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);
}

#[test]
fn twm_108_glimmet_rock_shot_discards_one_energy() {
    let mut g = Position::vs(
        pmon("TWM 108", &["Fighting Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.act(choose("Fighting Energy"));
    assert_eq!(g.damage(OPP), 30);
    assert!(g.energy(0).is_empty());
    assert!(g.discard().contains(&id("Fighting Energy")));
}

#[test]
fn twm_109_glimmora_stun_poison_and_venoshock() {
    let mut g = Position::vs(
        pmon("TWM 109", &["Fighting Energy"]).under(&["Glimmet"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.conditions(OPP), COND_PARALYZED | COND_POISONED);
    assert_eq!(g.damage(OPP), 10); // Poison Checkup

    // Venoshock deals 30 vs healthy, 130 vs Poisoned (+10 Poison Checkup).
    let mut g = Position::vs(
        pmon("TWM 109", &["Fighting Energy"]).under(&["Glimmet"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);

    let mut g = Position::vs(
        pmon("TWM 109", &["Fighting Energy"]).under(&["Glimmet"]),
        pmon("DLR 29", &[]).cond(COND_POISONED),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140); // 130 attack + 10 Poison Checkup
}

#[test]
fn twm_110_ting_lu_ground_crasher_stadium_branch() {
    // Without Stadium: 30 to Active only.
    let mut board = empty_board();
    board[0] = pmon("TWM 110", &["Fighting Energy"]);
    board[OPP] = pmon("DLR 29", &[]);
    board[OPP_BENCH] = pmon("DLR 30", &[]); // Lightning, weak Fighting
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // With Stadium: 30 to Active, 30 to each opp Bench (no W/R), Stadium discarded.
    let mut board = empty_board();
    board[0] = pmon("TWM 110", &["Fighting Energy"]);
    board[OPP] = pmon("DLR 29", &[]);
    board[OPP_BENCH] = pmon("DLR 30", &[]); // Lightning, weak Fighting
    let mut pos = Position::on(board);
    pos.stadium = Some((card("Festival Grounds"), Seat::P1));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(OPP_BENCH), 30);
    assert!(g.view().stadium.is_none());
}

#[test]
fn twm_113_poochyena_continuous_steps() {
    let mut g = Position::vs(
        pmon("TWM 113", &["Darkness Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, HEADS, TAILS]);
    assert_eq!(g.damage(OPP), 30);

    let mut g = Position::vs(
        pmon("TWM 113", &["Darkness Energy"]),
        pmon("DLR 29", &[]),
    )
    .game();
    g.act(ATTACK_0);
    g.resolve(&[TAILS]);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn twm_114_mightyena_hunting_pack_and_corner() {
    let mut b = empty_board();
    b[0] = pmon("TWM 114", &["Darkness Energy"]).under(&["Poochyena"]);
    b[OWN_BENCH] = pmon("TWM 114", &[]).under(&["Poochyena"]);
    b[OPP] = pmon("TWM 136", &[]); // Snorlax 160 HP, neutral to Darkness
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    // Without a Benched Mightyena, Hunting Pack deals 30.
    let mut g3 = Position::vs(
        pmon("TWM 114", &["Darkness Energy"]).under(&["Poochyena"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 30);

    // Corner deals 60 and prevents opposing Active from retreating next turn.
    let mut b4 = empty_board();
    b4[0] = pmon("TWM 114", &["Darkness Energy", "Psychic Energy"]).under(&["Poochyena"]);
    b4[OPP] = pmon("TWM 136", &["Psychic Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    b4[OPP_BENCH] = pmon("TWM 137", &[]);
    let mut g4 = Position::on(b4).game();
    g4.act(ATTACK_1);
    assert_eq!(g4.damage(OPP), 60);
    assert!(!g4.legal(retreat(OPP_BENCH)));
}

#[test]
fn twm_115_venipede_and_twm_116_whirlipede_poison_ring() {
    let mut g = Position::vs(
        pmon("TWM 115", &["Darkness Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.slot(OPP).special_conditions & COND_POISONED, COND_POISONED);
    assert_eq!(g.damage(OPP), 10); // Poison Checkup

    let mut b = empty_board();
    b[0] = pmon("TWM 116", &["Darkness Energy"]).under_card(printed("TWM 115"));
    b[OPP] = pmon("TWM 136", &["Psychic Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    b[OPP_BENCH] = pmon("TWM 137", &[]);
    let mut g2 = Position::on(b).game();
    g2.act(ATTACK_0);
    assert_eq!(g2.slot(OPP).special_conditions & COND_POISONED, COND_POISONED);
    assert_eq!(g2.damage(OPP), 10);
    assert!(!g2.legal(retreat(OPP_BENCH)));
}

#[test]
fn twm_119_skarmory_big_storm_discards_stadium() {
    let mut pos = Position::vs(
        pmon("TWM 119", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("TWM 136", &[]),
    );
    pos.stadium = Some((card("Community Center"), Seat::P0));
    let mut g = pos.game();
    assert!(g.view().stadium.is_some());
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert!(g.view().stadium.is_none());
}

#[test]
fn twm_120_aron_and_twm_121_lairon_recoil() {
    let mut g = Position::vs(
        pmon("TWM 120", &["Metal Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 10);

    let mut g2 = Position::vs(
        pmon("TWM 121", &["Metal Energy"]).under_card(printed("TWM 120")),
        pmon("TWM 136", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 40);
    assert_eq!(g2.damage(0), 20);
}

#[test]
fn twm_122_aggron_angry_slam_and_guard_claw() {
    let mut b = empty_board();
    b[0] = pmon("TWM 122", &["Metal Energy"])
        .under_card(printed("TWM 120"))
        .dmg(10);
    b[OWN_BENCH] = pmon("TWM 137", &[]).dmg(10);
    b[OWN_BENCH + 1] = pmon("TWM 137", &[]); // undamaged
    b[OPP] = pmon("TWM 136", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100); // 2 damaged * 50

    let mut g2 = Position::vs(
        pmon("TWM 122", &["Metal Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("TWM 120")),
        pmon("TWM 136", &["Psychic Energy", "Psychic Energy"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 120);
    assert!(
        g2.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 50)
    );
}

#[test]
fn twm_124_varoom_metal_coating_attaches_from_discard() {
    let mut pos = Position::vs(
        pmon("TWM 124", &["Psychic Energy"]),
        pmon("TWM 136", &[]),
    );
    pos.discard[0].push(card("Metal Energy"));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Metal Energy")]);
    g.act(choose("Metal Energy"));
    assert_eq!(
        g.energy(0),
        ids(&["Metal Energy", "Psychic Energy"])
    );
    assert!(g.discard().is_empty());
}

#[test]
fn twm_125_revavroom_rally_back_and_running_charge() {
    // Without prior KO by attack damage: 30.
    let mut g = Position::vs(
        pmon("TWM 125", &["Metal Energy"]).under_card(printed("TWM 124")),
        pmon("TWM 136", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    // With prior KO by attack damage: 120.
    let mut pos = Position::vs(
        pmon("TWM 125", &["Metal Energy"]).under_card(printed("TWM 124")),
        pmon("TWM 136", &[]),
    );
    pos.flags[0] = prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
    pos.history.ko_by_attack[0] = true;
    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 120);

    // Running Charge: 1 heads then tails = 100.
    let mut g3 = Position::vs(
        pmon("TWM 125", &["Metal Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("TWM 124")),
        pmon("TWM 136", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.flip(true);
    g3.flip(false);
    assert_eq!(g3.damage(OPP), 100);
}

#[test]
fn twm_127_dipplin_syrup_catcher() {
    let mut b = empty_board();
    b[0] = pmon("TWM 127", &["Grass Energy", "Fire Energy"]).under_card(printed("TWM 17"));
    b[OPP] = pmon("TWM 137", &[]);
    b[OPP_BENCH] = pmon("TWM 136", &[]);
    let mut g = Position::on(b).game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("TWM", "136")));
    assert_eq!(g.damage(OPP), 70);

    // No Bench: no-op.
    let mut g2 = Position::vs(
        pmon("TWM 127", &["Grass Energy", "Fire Energy"]).under_card(printed("TWM 17")),
        pmon("TWM 136", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 0);
}

#[test]
fn twm_133_chansey_lucky_attachment_and_boundless_power() {
    let mut b = empty_board();
    b[0] = pmon("TWM 133", &["Psychic Energy"]);
    b[OWN_BENCH] = pmon("TWM 137", &[]);
    b[OPP] = pmon("TWM 136", &[]);
    let mut pos = Position::on(b);
    pos.hand[0].push(card("Fire Energy"));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), vec![id("Fire Energy")]);

    // Boundless Power locks attacking next own turn.
    let mut g2 = Position::vs(
        pmon("TWM 133", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 80);
    g2.act_p1(Action::EndTurn);
    assert!(!g2.legal(ATTACK_0));
    assert!(!g2.legal(ATTACK_1));
}

#[test]
fn twm_134_blissey_ex_happy_switch_and_return() {
    let mut b = empty_board();
    b[0] = pmon("TWM 134", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
        .under_card(printed("TWM 133"));
    b[OWN_BENCH] = pmon("TWM 137", &["Fire Energy"]);
    b[OPP] = pmon("TWM 134", &[]).under_card(printed("TWM 133")); // 300 HP tank
    let mut pos = Position::on(b);
    pos.hand[0] = vec![card("Psychic Energy"); 2];
    let mut g = pos.game();
    g.act(ability(0));
    g.act(target(OWN_BENCH));
    g.act(choose("Fire Energy"));
    g.act(target(0));
    assert!(g.energy(OWN_BENCH).is_empty());
    assert_eq!(
        g.energy(0),
        ids(&["Fire Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"])
    );

    // Return deals 180 and offers optional draw to 6.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 180);
    assert_eq!(g.state.phase(), Phase::AwaitPrompt);
    g.act(count(1));
    assert_eq!(g.hand().len(), 6);
}

#[test]
fn twm_135_eevee_ascension_and_quick_attack() {
    let mut pos = Position::vs(
        pmon("TWM 135", &["Psychic Energy"]),
        pmon("TWM 136", &[]),
    );
    pos.deck[0].insert(0, card("Sylveon ex"));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Sylveon ex"));
    g.settle();
    assert_eq!(g.slot_def(0), Some(id("Sylveon ex")));

    let mut g2 = Position::vs(
        pmon("TWM 135", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.flip(true);
    assert_eq!(g2.damage(OPP), 40);

    let mut g3 = Position::vs(
        pmon("TWM 135", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    g3.flip(false);
    assert_eq!(g3.damage(OPP), 20);
}

#[test]
fn twm_136_snorlax_but_first_food_heals_only_if_attached() {
    let mut pos = Position::vs(
        pmon("TWM 136", &["Psychic Energy"]).dmg(80),
        pmon("TWM 136", &[]),
    );
    pos.hand[0].push(card("Fire Energy"));
    let mut g = pos.game();
    g.act(ATTACK_0);
    let mut g_skip = g.fork();
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(0), 20); // healed 60
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Psychic Energy"]));

    g_skip.act(Action::Done);
    assert_eq!(g_skip.damage(0), 80); // did not heal
}

#[test]
fn twm_139_ducklett_double_draw() {
    let mut g = Position::vs(
        pmon("TWM 139", &["Psychic Energy"]),
        pmon("TWM 136", &[]),
    )
    .game();
    let before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), before + 2);
}

#[test]
fn twm_140_swanna_fighting_wings_vs_ex() {
    let mut g_non_ex = Position::vs(
        pmon("TWM 140", &["Psychic Energy"]).under_card(printed("TWM 139")),
        pmon("TWM 136", &[]),
    )
    .game();
    g_non_ex.act(ATTACK_0);
    assert_eq!(g_non_ex.damage(OPP), 20);

    let mut g_ex = Position::vs(
        pmon("TWM 140", &["Psychic Energy"]).under_card(printed("TWM 139")),
        pmon("TWM 134", &[]).under_card(printed("TWM 133")),
    )
    .game();
    g_ex.act(ATTACK_0);
    assert_eq!(g_ex.damage(OPP), 110);
}

#[test]
fn twm_147_cook_heals_70_and_requires_damage() {
    let mut pos_undamaged = Position::vs(pmon("TWM 136", &[]), pmon("TWM 136", &[]));
    pos_undamaged.hand[0].push(printed("TWM 147"));
    let g_undamaged = pos_undamaged.game();
    assert!(!g_undamaged.legal(play_card(printed("TWM 147"))));

    let mut pos = Position::vs(pmon("TWM 136", &[]).dmg(100), pmon("TWM 136", &[]));
    pos.hand[0].push(printed("TWM 147"));
    let mut g = pos.game();
    g.act(play_card(printed("TWM 147")));
    assert_eq!(g.damage(0), 30);
}

#[test]
fn twm_152_hyper_aroma_is_ace_spec_and_requires_nonempty_deck() {
    assert!(def_of("Hyper Aroma").is_ace_spec);

    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = vec![];
    pos.hand[0] = cards(&["Hyper Aroma"]);
    let g = pos.game();
    assert!(!g.legal(play("Hyper Aroma")));
}

#[test]
fn twm_152_hyper_aroma_picks_up_to_three_stage1_only_and_shuffles() {
    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(&[
        "Drakloak",
        "Thwackey",
        "Dipplin",
        "Froslass",
        "Dreepy",
        "Dragapult ex",
    ]);
    pos.hand[0] = cards(&["Hyper Aroma"]);
    let mut g = pos.game();
    assert!(g.legal(play("Hyper Aroma")));

    g.act(play("Hyper Aroma"));
    // Basic (Dreepy) and Stage 2 (Dragapult ex) are excluded; only Stage 1 creatures appear.
    assert_eq!(
        g.choices(),
        ids(&["Dipplin", "Drakloak", "Froslass", "Thwackey"])
    );

    g.act(choose("Drakloak"));
    g.act(choose("Thwackey"));
    g.act(choose("Dipplin"));
    // Cap is 3: no 4th pick prompt; proceeds straight to shuffle.
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    assert!(g.settle() >= 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Dipplin", "Drakloak", "Thwackey"]));
    assert_eq!(
        sorted(g.revealed()),
        ids(&["Dipplin", "Drakloak", "Thwackey"])
    );
    assert_eq!(g.deck_len(), 3);
}

#[test]
fn twm_152_hyper_aroma_allows_zero_picks_and_shuffles() {
    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(&["Dreepy", "Dragapult ex"]);
    pos.hand[0] = cards(&["Hyper Aroma"]);
    let mut g = pos.game();
    g.act(play("Hyper Aroma"));
    assert_eq!(g.choices(), vec![]);
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    assert!(g.settle() >= 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.hand(), vec![]);
    assert_eq!(g.deck_len(), 2);
}

#[test]
fn twm_160_perrin_requires_creature_in_hand_but_allows_empty_deck() {
    let mut no_mon = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    no_mon.pad = Pad::Discard;
    no_mon.deck[0] = cards(&["Dreepy"]);
    no_mon.hand[0] = cards(&["Perrin", "Psychic Energy"]);
    assert!(!no_mon.game().legal(play("Perrin")));

    let mut empty_deck = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    empty_deck.pad = Pad::Discard;
    empty_deck.deck[0] = vec![];
    empty_deck.hand[0] = cards(&["Perrin", "Dreepy"]);
    let mut g = empty_deck.game();
    assert!(g.legal(play("Perrin")));
    g.act(play("Perrin"));
    assert_eq!(g.choices(), ids(&["Dreepy"]));
    g.act(choose("Dreepy"));
    assert_eq!(g.deck_len(), 1);
    // The returned creature is searchable (or may be declined).
    assert_eq!(g.choices(), ids(&["Dreepy"]));
    g.act(choose("Dreepy"));
    g.settle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.hand(), ids(&["Dreepy"]));
    assert_eq!(g.deck_len(), 0);
}

#[test]
fn twm_160_perrin_two_for_two_and_reveals_all() {
    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(&["Drakloak", "Thwackey", "Dipplin", "Psychic Energy"]);
    pos.hand[0] = cards(&["Perrin", "Dreepy", "Abra", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(play("Perrin"));
    assert_eq!(g.choices(), ids(&["Abra", "Dreepy"]));
    assert!(!g.legal(Action::Done));
    g.act(choose("Dreepy"));
    assert!(g.legal(Action::Done));
    g.act(choose("Abra"));

    assert_eq!(
        g.choices(),
        ids(&["Abra", "Dipplin", "Drakloak", "Dreepy", "Thwackey"])
    );
    g.act(choose("Drakloak"));
    g.act(choose("Thwackey"));
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    assert!(g.settle() >= 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(
        sorted(g.hand()),
        ids(&["Drakloak", "Psychic Energy", "Thwackey"])
    );
    assert_eq!(
        sorted(g.revealed()),
        ids(&["Abra", "Drakloak", "Dreepy", "Thwackey"])
    );
    assert_eq!(g.deck_len(), 4);
}

#[test]
fn twm_160_perrin_one_caps_search_at_one() {
    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(&["Drakloak", "Thwackey"]);
    pos.hand[0] = cards(&["Perrin", "Dreepy", "Abra"]);
    let mut g = pos.game();
    g.act(play("Perrin"));
    g.act(choose("Dreepy"));
    g.act(Action::Done);

    // Only 1 returned -> at most 1 searched from deck.
    g.act(choose("Drakloak"));
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    assert!(g.settle() >= 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(sorted(g.hand()), ids(&["Abra", "Drakloak"]));
    assert_eq!(g.deck_len(), 2);
}

#[test]
fn twm_160_perrin_allows_zero_deck_picks_after_returning() {
    let mut pos = Position::vs(mon("Abra", &[]), mon("Dreepy", &[]));
    pos.pad = Pad::Discard;
    pos.deck[0] = cards(&["Drakloak"]);
    pos.hand[0] = cards(&["Perrin", "Dreepy"]);
    let mut g = pos.game();
    g.act(play("Perrin"));
    g.act(choose("Dreepy"));
    // Hand is now empty, so we enter the deck search prompt directly and may pick 0.
    assert!(g.legal(Action::Done));
    g.act(Action::Done);
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    assert!(g.settle() >= 1);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.hand(), vec![]);
    assert_eq!(g.deck_len(), 2);
}
