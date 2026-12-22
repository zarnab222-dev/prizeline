//! `CRI` card behavior tests.
use crate::test_harness::*;

// Requires `use crate::test_harness::*;` when pasted into a test module.

#[test]
fn cri_5_chespin_reprint_and_plain_attacks() {
    assert_eq!(pid("CRI", "87"), pid("CRI", "5"));
    let mut g = Position::vs(
        pmon("CRI 5", &["Grass Energy", "Grass Energy"]),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("CRI 5", &["Grass Energy", "Grass Energy"]),
        mon("Latias ex", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn cri_6_quilladin_leafy_charge_attaches_basic_grass_and_shuffles() {
    let mut pos = Position::vs(
        pmon("CRI 6", &["Grass Energy"]).under_card(printed("CRI 5")),
        mon("Latias ex", &[]),
    );
    pos.deck[0] = cards(&["Grass Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.choices(), vec![id("Grass Energy")]);
    g.act(choose("Grass Energy"));
    assert_eq!(g.revealed(), vec![id("Grass Energy")]);
    g.shuffle();
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Grass Energy"]));

    // Empty deck skips search and shuffle cleanly.
    let mut empty = Position::vs(
        pmon("CRI 6", &["Grass Energy"]).under_card(printed("CRI 5")),
        mon("Latias ex", &[]),
    );
    empty.pad = Pad::Discard;
    let mut g_empty = empty.game();
    g_empty.act(ATTACK_0);
    assert_eq!(g_empty.damage(OPP), 20);
    assert_eq!(g_empty.view().active_seat, Seat::P1);
}

#[test]
fn cri_8_vulpix_singe_burns_opponent_active() {
    let mut g = Position::vs(pmon("CRI 8", &["Fire Energy"]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    // Checkup deals 20 Burn damage before prompting the Burn recovery coin flip.
    assert_eq!(g.damage(OPP), 20);
    assert_ne!(g.conditions(OPP) & COND_BURNED, 0);
    let mut tails = g.fork();
    tails.flip(false);
    assert_ne!(tails.conditions(OPP) & COND_BURNED, 0);
    g.flip(true);
    assert_eq!(g.conditions(OPP) & COND_BURNED, 0);
}

#[test]
fn cri_9_ninetales_transfers_only_from_damaged_bench_and_respects_lock() {
    let mut board = empty_board();
    board[0] = pmon("CRI 9", &["Fire Energy"]).under_card(printed("CRI 8"));
    board[OWN_BENCH] = pmon("CRI 8", &[]);
    board[OWN_BENCH + 1] = pmon("CRI 14", &[]).dmg(40);
    board[OPP] = mon("Latias ex", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH + 1]);
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.damage(OWN_BENCH + 1), 0);
    assert_eq!(g.damage(OPP), 40);

    // No damaged bench -> no-op.
    let mut clean_board = empty_board();
    clean_board[0] = pmon("CRI 9", &["Fire Energy"]).under_card(printed("CRI 8"));
    clean_board[OWN_BENCH] = pmon("CRI 8", &[]);
    clean_board[OPP] = mon("Latias ex", &[]);
    let mut g_clean = Position::on(clean_board).game();
    g_clean.act(ATTACK_0);
    assert_eq!(g_clean.damage(OPP), 0);
    assert_eq!(g_clean.view().active_seat, Seat::P1);

    // BlockDamageCounterMovement (Patrat) blocks the transfer.
    let mut locked = empty_board();
    locked[0] = pmon("CRI 9", &["Fire Energy"]).under_card(printed("CRI 8"));
    locked[OWN_BENCH] = pmon("CRI 14", &[]).dmg(30);
    locked[OPP] = pmon("CRI 70", &[]);
    let mut g_locked = Position::on(locked).game();
    g_locked.act(ATTACK_0);
    g_locked.act(target(OWN_BENCH));
    assert_eq!(g_locked.damage(OWN_BENCH), 30);
    assert_eq!(g_locked.damage(OPP), 0);
}

#[test]
fn cri_10_ho_oh_revives_basics_and_bright_wing_discards_fire() {
    let mut pos = Position::vs(pmon("CRI 10", &["Fire Energy"]), mon("Latias ex", &[]));
    pos.discard[0] = vec![
        printed("CRI 8"),
        printed("CRI 14"),
        printed("CRI 16"),
        printed("CRI 25"),
        printed("CRI 9"), // Stage 1 - ineligible
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(choose_def(pid("CRI", "9"))));
    g.act(choose_def(pid("CRI", "8")));
    g.act(choose_def(pid("CRI", "14")));
    g.act(choose_def(pid("CRI", "16")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("CRI", "8")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("CRI", "14")));
    assert_eq!(g.slot_def(OWN_BENCH + 2), Some(pid("CRI", "16")));

    // Bright Wing deals 130 and discards 1 Fire Energy unit.
    let mut g2 = Position::vs(
        pmon("CRI 10", &["Fire Energy", "Fire Energy", "Fire Energy"]),
        mon("Latias ex", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    g2.act(choose("Fire Energy"));
    assert_eq!(g2.damage(OPP), 130);
    assert_eq!(g2.energy(0).len(), 2);
}

#[test]
fn cri_11_fennekin_call_for_family_guards_bench_and_deck() {
    let mut pos = Position::vs(pmon("CRI 11", &["Psychic Energy"]), mon("Latias ex", &[]));
    pos.deck[0] = vec![printed("CRI 8"), printed("CRI 14"), printed("CRI 9")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(choose_def(pid("CRI", "9"))));
    g.act(choose_def(pid("CRI", "8")));
    g.act(choose_def(pid("CRI", "14")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("CRI", "8")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("CRI", "14")));

    // Full bench skips search and shuffle.
    let mut full = empty_board();
    full[0] = pmon("CRI 11", &["Psychic Energy"]);
    for slot in &mut full[1..=5] {
        *slot = pmon("CRI 14", &[]);
    }
    full[OPP] = mon("Latias ex", &[]);
    let mut g_full = Position::on(full).game();
    g_full.act(ATTACK_0);
    assert_eq!(g_full.view().active_seat, Seat::P1);
}

#[test]
fn cri_12_braixen_flamethrower_discards_one_energy() {
    let mut g = Position::vs(
        pmon("CRI 12", &["Fire Energy", "Fire Energy"]).under_card(printed("CRI 11")),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.choices(), vec![id("Fire Energy")]);
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.energy(0).len(), 1);
}

#[test]
fn cri_14_16_23_25_plain_attacks_match_printed_damage() {
    for (mon_str, energies, atk_idx, expected) in [
        ("CRI 14", &["Psychic Energy"][..], 0, 10),
        ("CRI 16", &["Water Energy"][..], 0, 20),
        ("CRI 23", &["Water Energy"][..], 0, 10),
        (
            "CRI 23",
            &["Water Energy", "Psychic Energy", "Psychic Energy"][..],
            1,
            50,
        ),
        ("CRI 25", &["Water Energy"][..], 0, 10),
        ("CRI 25", &["Psychic Energy", "Psychic Energy"][..], 1, 20),
    ] {
        let mut g = Position::vs(pmon(mon_str, energies), mon("Latias ex", &[])).game();
        g.act(Action::Attack {
            attack_idx: atk_idx,
        });
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn cri_19_keldeo_shoot_through_and_reflect_energy() {
    let mut board = empty_board();
    board[0] = pmon("CRI 19", &["Water Energy", "Water Energy"]);
    board[OPP] = mon("Latias ex", &[]);
    board[OPP_BENCH] = pmon("CRI 8", &[]); // weak Water, bench ignores weakness
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);

    // Reflect Energy moves one energy to a friendly benched creature.
    let mut b2 = empty_board();
    b2[0] = pmon("CRI 19", &["Water Energy", "Water Energy"]);
    b2[OWN_BENCH] = pmon("CRI 16", &[]);
    b2[OPP] = mon("Latias ex", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 70);
    g2.act(choose("Water Energy"));
    g2.act(target(OWN_BENCH));
    assert_eq!(g2.energy(0), vec![id("Water Energy")]);
    assert_eq!(g2.energy(OWN_BENCH), vec![id("Water Energy")]);

    // Empty bench skips move cleanly.
    let mut solo = Position::vs(
        pmon("CRI 19", &["Water Energy", "Water Energy"]),
        mon("Latias ex", &[]),
    )
    .game();
    solo.act(ATTACK_1);
    assert_eq!(solo.damage(OPP), 70);
    assert_eq!(solo.energy(0).len(), 2);
}

#[test]
fn cri_24_avalugg_iceberg_breaker_discards_top_6_and_scales() {
    let mut pos = Position::vs(
        pmon("CRI 24", &["Water Energy"]).under_card(printed("CRI 23")),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = cards(&[
        "Water Energy",
        "Fire Energy",
        "Water Energy",
        "Psychic Energy",
        "Water Energy",
        "Water Energy",
        "Grass Energy", // 7th card stays on deck
    ]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.discard().len(), 6);
}

#[test]
fn cri_30_emolga_errand_running_and_sky_return() {
    let mut pos = Position::vs(pmon("CRI 30", &["Lightning Energy"]), mon("Latias ex", &[]));
    pos.deck[0] = cards(&["Lightning Energy", "Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Lightning Energy"));
    g.act(choose("Fire Energy"));
    assert_eq!(
        g.revealed(),
        vec![id("Lightning Energy"), id("Fire Energy")]
    );
    g.shuffle();
    assert_eq!(sorted(g.hand()), ids(&["Lightning Energy", "Fire Energy"]));

    // Sky Return deals 30 and bounces self + attached cards to hand.
    let mut b2 = empty_board();
    b2[0] = pmon("CRI 30", &["Lightning Energy"]);
    b2[OWN_BENCH] = pmon("CRI 14", &[]);
    b2[OPP] = mon("Latias ex", &[]);
    let mut g2 = Position::on(b2).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
    let mut bounced = g2.hand();
    bounced.sort();
    assert_eq!(
        bounced,
        sorted(vec![pid("CRI", "30"), id("Lightning Energy")])
    );
}

#[test]
fn cri_31_deoxys_genome_charge_and_psychic_scaling() {
    let mut pos = Position::vs(pmon("CRI 31", &["Psychic Energy"]), mon("Latias ex", &[]));
    pos.deck[0] = cards(&["Psychic Energy", "Psychic Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Psychic Energy"));
    g.act(choose("Psychic Energy"));
    assert_eq!(
        g.revealed(),
        vec![id("Psychic Energy"), id("Psychic Energy")]
    );
    g.shuffle();
    assert_eq!(g.energy(0), ids(&["Psychic Energy"; 3]));

    // Psychic deals 80 + 20 * 2 = 120 against opponent with 2 attached Energy units.
    let mut g2 = Position::vs(
        pmon(
            "CRI 31",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
        ),
        mon("Latias ex", &["Fire Energy", "Water Energy"]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 120);
}

#[test]
fn cri_56_trubbish_acid_spray_discards_active_energy_on_heads() {
    // Tails: deals 10, keeps Energy.
    let mut g = Position::vs(
        pmon("CRI 56", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &["Water Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(
        g.opp_view().board[OPP].as_ref().unwrap().attached_energy,
        [id("Water Energy")]
    );

    // Heads with 1 Energy: auto-discards it.
    let mut g = Position::vs(
        pmon("CRI 56", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &["Water Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    assert!(
        g.opp_view().board[OPP]
            .as_ref()
            .unwrap()
            .attached_energy
            .is_empty()
    );

    // Heads with 2 distinct Energies: prompts chooser for which Energy to discard.
    let mut g = Position::vs(
        pmon("CRI 56", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &["Water Energy", "Fire Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.choices(), ids(&["Fire Energy", "Water Energy"]));
    g.act(choose("Fire Energy"));
    assert_eq!(
        g.opp_view().board[OPP].as_ref().unwrap().attached_energy,
        [id("Water Energy")]
    );

    // Heads with Mist Energy (blocks attack effects): damage applies, Energy remains.
    let mut g = Position::vs(
        pmon("CRI 56", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &["Mist Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    g.flip(true);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(
        g.opp_view().board[OPP].as_ref().unwrap().attached_energy,
        [id("Mist Energy")]
    );
}

#[test]
fn cri_60_metang_evolves_from_beldum_and_guard_press_reduces_damage() {
    for beldum in ["CRI 59", "TEF 113"] {
        let mut pos = Position::vs(pmon(beldum, &[]), mon("Mega Kangaskhan ex", &[]));
        pos.hand[0] = vec![printed("CRI 60")];
        let g = pos.game();
        assert!(
            g.legal(Action::Evolve {
                def_id: pid("CRI", "60"),
                slot: 0,
            }),
            "{beldum}"
        );
    }

    let energy = ["Metal Energy", "Metal Energy", "Psychic Energy"];
    let mut g = Position::vs(
        pmon("CRI 60", &energy).under_card(printed("CRI 59")),
        pmon("CRI 60", &energy).under_card(printed("CRI 59")),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    let mut g = Position::vs(
        pmon("CRI 60", &energy).under_card(printed("CRI 59")),
        pmon("CRI 60", &energy).under_card(printed("CRI 59")),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.view().active_seat, Seat::P1);
    // Opponent's 70-damage Guard Press is reduced by 30 to 40.
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 40);
}

#[test]
fn cri_62_ferroseed_rolling_tackle() {
    let g = Position::vs(
        pmon("CRI 62", &["Metal Energy", "Psychic Energy"]),
        mon("Weedle", &[]),
    )
    .game();
    assert!(!g.legal(ATTACK_0));

    let mut g = Position::vs(pmon("CRI 62", &["Metal Energy"; 2]), mon("Weedle", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn cri_64_cobalion_ex_metal_road_and_power_tackle_lock() {
    let mut pos = Position::vs(mon("Weedle", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[OWN_BENCH] = pmon("CRI 64", &[]);
    pos.board[OWN_BENCH + 1] = pmon("CRI 59", &["Metal Energy", "Psychic Energy"]);
    pos.hand[0] = cards(&["Switch"]);
    let mut g = pos.game();
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    // Optional Metal Road trigger offered once Cobalion ex moves from Bench to Active.
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    // Source is OWN_BENCH + 1 (only Metal Energy may move, not Psychic Energy).
    assert_eq!(g.slot_choices(), [OWN_BENCH + 1]);
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.choices(), [id("Metal Energy")]);
    g.act(choose("Metal Energy"));
    assert_eq!(g.slot_choices(), [0]);
    g.act(target(0));
    assert_eq!(g.energy(0), [id("Metal Energy")]);
    assert_eq!(g.energy(OWN_BENCH + 1), [id("Psychic Energy")]);

    // Also verifies Magnetic Metal Energy (provides Metal) is eligible and Power Tackle locks attacks.
    let mut pos = Position::vs(mon("Weedle", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[OWN_BENCH] = pmon("CRI 64", &["Metal Energy", "Metal Energy"]);
    pos.board[OWN_BENCH + 1] = pmon("CRI 59", &["Magnetic Metal Energy"]);
    pos.hand[0] = cards(&["Switch"]);
    let mut g = pos.game();
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Magnetic Metal Energy"));
    g.act(target(0));
    assert_eq!(
        g.energy(0),
        ids(&["Magnetic Metal Energy", "Metal Energy", "Metal Energy"])
    );
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 200);
    // Advance past opponent turn back to P0: Power Tackle host lock prevents attacking.
    g.act_p1(Action::EndTurn);
    assert_eq!(g.view().active_seat, Seat::P0);
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn cri_66_goomy_absorb_heals_thirty_and_cri_67_sliggoo_evolves() {
    let wp = ["Water Energy", "Psychic Energy"];
    let mut g = Position::vs(pmon("CRI 66", &wp).dmg(40), mon("Mega Kangaskhan ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);

    // Undamaged Goomy clamps at 0.
    let mut g = Position::vs(pmon("CRI 66", &wp), mon("Mega Kangaskhan ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 0);

    // Sliggoo evolves from CRI 66 Goomy and deals 70 for [W][P].
    let mut pos = Position::vs(pmon("CRI 66", &wp), mon("Mega Kangaskhan ex", &[]));
    pos.hand[0] = vec![printed("CRI 67")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("CRI", "67"),
        slot: 0,
    });
    assert_eq!(g.slot_def(0), Some(pid("CRI", "67")));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn cri_32_deoxys_psyspear_snipes_bench_only_with_two_extra_energy() {
    let mut pos = Position::vs(pmon("CRI 32", &["Psychic Energy"; 4]), mon("Latias ex", &[]));
    pos.board[OPP_BENCH] = mon("Latias ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.damage(OPP_BENCH), 0);

    let mut pos2 = Position::vs(pmon("CRI 32", &["Psychic Energy"; 5]), mon("Latias ex", &[]));
    pos2.board[OPP_BENCH] = mon("Mega Kangaskhan ex", &[]);
    let mut g2 = pos2.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 120);
    assert_eq!(g2.slot_choices(), [OPP_BENCH]);
    g2.act(target(OPP_BENCH));
    assert_eq!(g2.damage(OPP_BENCH), 120);
}

#[test]
fn cri_34_deoxys_psyspeed_optional_draw_until_five() {
    let mut pos = Position::vs(pmon("CRI 34", &["Psychic Energy"]), mon("Latias ex", &[]));
    pos.hand[0] = cards(&["Psychic Energy", "Psychic Energy"]);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy", "Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    g.act(count(0));
    assert_eq!(g.hand().len(), 2);

    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    g2.act(count(1));
    assert_eq!(g2.hand().len(), 5);

    let mut pos3 = Position::vs(pmon("CRI 34", &["Psychic Energy"]), mon("Latias ex", &[]));
    pos3.hand[0] = cards(&["Psychic Energy"; 5]);
    let mut g3 = pos3.game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 30);
    assert_eq!(g3.hand().len(), 5);
}

#[test]
fn cri_35_mega_floette_ex_gentle_light_and_eternity_bloom() {
    let mut pos = Position::vs(
        pmon("CRI 35", &["Psychic Energy"; 3]).dmg(50),
        mon("Mega Kangaskhan ex", &[]).dmg(40),
    );
    pos.board[OWN_BENCH] = pmon("CRI 40", &[]).dmg(20);
    pos.board[OPP_BENCH] = mon("Latias ex", &[]).dmg(60);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 20);
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.damage(OPP_BENCH), 30);

    let mut pos2 = Position::vs(
        pmon("CRI 35", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos2.board[OWN_BENCH] = pmon("CRI 40", &[]);
    pos2.board[OWN_BENCH + 1] = pmon("CRI 42", &[]);
    pos2.deck[0] = cards(&["Psychic Energy", "Psychic Energy", "Water Energy"]);
    let mut g2 = pos2.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 200);
    g2.act(choose("Psychic Energy"));
    assert_eq!(g2.slot_choices(), [OWN_BENCH, OWN_BENCH + 1]);
    g2.act(target(OWN_BENCH));
    g2.act(choose("Psychic Energy"));
    g2.act(target(OWN_BENCH + 1));
    g2.act(Action::Done);
    g2.shuffle();
    assert_eq!(g2.energy(OWN_BENCH), ids(&["Psychic Energy"]));
    assert_eq!(g2.energy(OWN_BENCH + 1), ids(&["Psychic Energy"]));
}

#[test]
fn cri_37_meowstic_tricky_steps_optional_energy_move() {
    let mut pos = Position::vs(
        pmon("CRI 37", &["Psychic Energy", "Psychic Energy"]).under(&["Espurr"]),
        mon("Mega Kangaskhan ex", &["Fire Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Latias ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    g.act(count(0));
    assert_eq!(g.energy(OPP), ids(&["Fire Energy"]));

    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    g2.act(count(1));
    g2.act(choose("Fire Energy"));
    g2.act(target(OPP_BENCH));
    assert!(g2.energy(OPP).is_empty());
    assert_eq!(g2.energy(OPP_BENCH), ids(&["Fire Energy"]));
}

#[test]
fn cri_40_pumpkaboo_and_cri_41_gourgeist_ex_attacks() {
    let mut g = Position::vs(pmon("CRI 40", &["Psychic Energy"]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    let mut pos = Position::vs(
        pmon("CRI 41", &["Psychic Energy", "Psychic Energy"])
            .under(&["Pumpkaboo"])
            .dmg(30),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("CRI 40", &[]).dmg(10);
    pos.board[OWN_BENCH + 1] = pmon("CRI 40", &[]).dmg(20);
    pos.board[OWN_BENCH + 2] = pmon("CRI 40", &[]);
    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 130);

    let mut pos3 = Position::vs(
        pmon("CRI 41", &["Psychic Energy", "Psychic Energy"]).under(&["Pumpkaboo"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos3.hand[1] = cards(&["Fire Energy", "Water Energy"]);
    let mut g3 = pos3.game();
    g3.act(ATTACK_1);
    g3.chance(0);
    assert_eq!(g3.damage(OPP), 140);
    // Discard removes one of P1's two hand cards; start of P1's turn then draws 1 Psychic Energy.
    assert_eq!(g3.opp_view().own_discard.len(), 1);
    assert!(
        g3.opp_view().own_discard == [id("Fire Energy")]
            || g3.opp_view().own_discard == [id("Water Energy")]
    );
    assert_eq!(g3.opp_view().own_hand.len(), 2);
}

#[test]
fn cri_42_xerneas_geo_storm_counts_all_psychic_energy() {
    let mut pos = Position::vs(
        pmon("CRI 42", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("CRI 40", &["Psychic Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn cri_43_sudowoodo_tome_search_and_rock_hurl_ignores_resistance() {
    let mut pos = Position::vs(pmon("CRI 43", &["Fighting Energy"]), pmon("CRI 40", &[]));
    pos.deck[0] = cards(&["Transformation Tome", "Transformation Tome", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Transformation Tome"));
    g.act(choose("Transformation Tome"));
    assert_eq!(
        g.revealed(),
        vec![id("Transformation Tome"), id("Transformation Tome")]
    );
    g.shuffle();
    assert_eq!(
        sorted(g.hand()),
        ids(&["Transformation Tome", "Transformation Tome"])
    );

    let mut g2 = pos.game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 30);
}

#[test]
fn cri_44_phanpy_and_cri_46_baltoy_attacks() {
    let mut g = Position::vs(
        pmon("CRI 44", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("CRI 35", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut g2 = Position::vs(
        pmon("CRI 44", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]),
        pmon("CRI 35", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 40);

    let mut g3 = Position::vs(pmon("CRI 46", &["Fighting Energy"]), pmon("CRI 35", &[])).game();
    g3.act(ATTACK_0);
    g3.flip(true);
    g3.flip(true);
    g3.flip(false);
    assert_eq!(g3.damage(OPP), 60);

    let mut g4 = Position::vs(pmon("CRI 46", &["Fighting Energy"]), pmon("CRI 35", &[])).game();
    g4.act(ATTACK_0);
    g4.flip(false);
    assert_eq!(g4.damage(OPP), 0);
}

#[test]
fn cri_48_mega_gallade_ex_gale_slash_and_marvelous_edge() {
    let mut g = Position::vs(
        pmon("CRI 48", &["Fighting Energy"; 3]).under(&["Ralts", "Kirlia"]),
        pmon("CRI 35", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 200);

    let mut g2 = Position::vs(
        pmon("CRI 48", &["Fighting Energy"; 3])
            .under(&["Ralts", "Kirlia"])
            .dmg(10),
        pmon("CRI 35", &[]),
    )
    .game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 50);

    let mut g3 = Position::vs(
        pmon("CRI 48", &["Fighting Energy"; 3]).under(&["Ralts", "Kirlia"]),
        pmon("CRI 35", &[]),
    )
    .game();
    g3.act(ATTACK_1);
    assert_eq!(g3.damage(OPP), 240);
}

#[test]
fn cri_49_zubat_cri_50_golbat_and_cri_51_crobat() {
    let mut g = Position::vs(pmon("CRI 49", &["Darkness Energy"]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_CONFUSED);

    let pos = Position::vs(
        pmon("CRI 50", &["Darkness Energy"]).under(&["Zubat"]),
        mon("Mega Kangaskhan ex", &["Psychic Energy"; 3]),
    );
    let mut g2 = pos.game();
    g2.act(ATTACK_0);
    assert_eq!(g2.damage(OPP), 30);
    g2.act_p1(ATTACK_0);
    g2.flip(false);
    assert_eq!(g2.damage(0), 0);

    let mut pos3 = Position::vs(
        pmon("CRI 51", &["Darkness Energy"]).under(&["Zubat", "Golbat"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos3.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g3 = pos3.game();
    g3.act(ability(0));
    g3.act(choose("Water Energy"));
    g3.shuffle();
    assert!(g3.revealed().is_empty());
    assert!(!g3.legal(ability(0)));
    g3.act(ATTACK_0);
    // 80 attack damage + 10 Poison damage during Checkup.
    assert_eq!(g3.damage(OPP), 90);
    assert_eq!(g3.conditions(OPP), COND_CONFUSED | COND_POISONED);
}

#[test]
fn cri_52_qwilfish_poison_point_and_venoshock() {
    let mut g = Position::vs(
        pmon("CRI 52", &["Darkness Energy"]),
        pmon("CRI 53", &["Darkness Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    g.act_p1(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_POISONED);

    let mut g2 = Position::vs(
        pmon("CRI 52", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &[]).cond(COND_POISONED),
    )
    .game();
    g2.act(ATTACK_0);
    // 80 attack damage + 10 Poison damage during Checkup.
    assert_eq!(g2.damage(OPP), 90);
}

#[test]
fn cri_53_stunky_scratch() {
    let mut g = Position::vs(
        pmon("CRI 53", &["Darkness Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn cri_70_patrat_blocks_munkidori_activation_precondition() {
    assert_eq!(pid("MEP", "110"), pid("30C", "92"));

    // Without Patrat, Munkidori with Darkness Energy and a damaged ally can activate Adrena-Brain.
    let mut open = empty_board();
    open[0] = mon("Munkidori", &["Darkness Energy"]).dmg(30);
    open[OPP] = mon("Latias ex", &[]);
    let g_open = Position::on(open).game();
    assert!(g_open.legal(ability(0)));

    // With Patrat (CRI 70, Watchful Eye) on opponent's bench, Adrena-Brain is not legal to activate.
    let mut locked = empty_board();
    locked[0] = mon("Munkidori", &["Darkness Energy"]).dmg(30);
    locked[OPP] = mon("Latias ex", &[]);
    locked[OPP_BENCH] = pmon("CRI 70", &[]);
    let g_locked = Position::on(locked).game();
    assert!(!g_locked.legal(ability(0)));
}
