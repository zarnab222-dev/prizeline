//! `PBL` card behavior tests.
use crate::test_harness::*;

fn under_pair(mut s: SettledBoardSlot<'static>, cards: [Card; 2]) -> SettledBoardSlot<'static> {
    s.under_evolutions = Box::leak(Box::new(cards));
    s
}

// Note: tests assume all authored entries in `PBL_01_1_28_entries.rs` are merged into `2026-pbl.rs`
// (and that `Sizzlipede` exists so `PBL 10 Centiskorch` resolves its `evolves_from` base).

#[test]
fn pbl_1_tropius_fruity_aroma_reveals_picked_pokemon_and_shuffles_rest() {
    let mut pos = Position::vs(
        pmon("PBL 1", &["Grass Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.deck[0] = vec![
        card("Psychic Energy"),
        printed("PBL 2"),
        printed("PBL 15"),
        card("Water Energy"),
        card("Grass Energy"),
        card("Lightning Energy"),
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseCardDef);
    assert_eq!(g.choices(), sorted(vec![pid("PBL", "2"), pid("PBL", "15")]));
    g.act(choose_def(pid("PBL", "2")));
    assert_eq!(g.choices(), vec![pid("PBL", "15")]);
    g.act(Action::Done);
    assert_eq!(g.settle(), 1, "unpicked cards must shuffle back into deck");
    assert_eq!(g.hand(), vec![pid("PBL", "2")]);
    assert_eq!(g.revealed(), vec![pid("PBL", "2")]);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn pbl_1_tropius_fruity_aroma_no_ops_on_empty_deck() {
    let mut pos = Position::vs(
        pmon("PBL 1", &["Grass Energy"]),
        mon("Iron Leaves ex", &[]),
    );
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    assert_eq!(g.deck_len(), 0);
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(g.hand().is_empty());
}

#[test]
fn pbl_2_grubbin_string_shot_paralyzes_only_on_heads() {
    for (heads, expected_cond) in [(false, 0), (true, COND_PARALYZED)] {
        let mut g = Position::vs(
            pmon("PBL 2", &["Grass Energy"]),
            mon("Dunsparce", &[]),
        )
        .game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 10);
        assert_eq!(g.conditions(OPP), expected_cond);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn pbl_3_fomantis_reckless_charge_deals_30_and_10_recoil() {
    let mut g = Position::vs(
        pmon("PBL 3", &["Grass Energy"]),
        mon("Dunsparce", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn pbl_14_seaking_hydro_jet_scales_by_water_energy_and_respects_bench_wr() {
    let mut pos = Position::vs(
        pmon("PBL 14", &["Water Energy", "Water Energy", "Psychic Energy"])
            .under_card(printed("PBL 13")),
        pmon("JTG 31", &[]),
    );
    // JTG 31 Volcanion ex is 220 HP, weak Water: takes 60 on Bench (no W/R), 120 on Active (x2).
    pos.board[OPP_BENCH] = pmon("JTG 31", &[]);
    let mut bench_g = pos.game();
    bench_g.act(ATTACK_0);
    assert_eq!(bench_g.slot_choices(), vec![OPP, OPP_BENCH]);
    bench_g.act(target(OPP_BENCH));
    assert_eq!(bench_g.damage(OPP_BENCH), 60);
    assert_eq!(bench_g.damage(OPP), 0);

    let mut active_g = pos.game();
    active_g.act(ATTACK_0);
    active_g.act(target(OPP));
    assert_eq!(active_g.damage(OPP), 120);

    // Zero Water Energy attached deals 0 damage.
    let mut zero_g = Position::vs(
        pmon("PBL 14", &["Psychic Energy"; 3]).under_card(printed("PBL 13")),
        pmon("JTG 31", &[]),
    )
    .game();
    zero_g.act(ATTACK_0);
    zero_g.act(target(OPP));
    assert_eq!(zero_g.damage(OPP), 0);
}

#[test]
fn pbl_16_wailord_ex_falling_down_puts_self_to_sleep_and_is_two_prizes() {
    let pos = Position::vs(
        pmon("PBL 16", &["Water Energy"; 5]).under_card(printed("PBL 15")),
        mon("Mega Kangaskhan ex", &[]),
    );
    let mut g = pos.game();
    assert_eq!(g.spec.card_defs[pid("PBL", "16").0 as usize].prize_value, 2);
    g.act(ATTACK_1);
    g.flip(false);
    assert_eq!(g.damage(OPP), 270);
    assert_eq!(g.conditions(0), COND_ASLEEP);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn pbl_20_primarina_enriching_melody_heals_all_and_aqua_return_shuffles_host() {
    let mut pos = Position::vs(
        pmon("PBL 19", &["Water Energy", "Psychic Energy"]).under_card(printed("PBL 18")).dmg(40),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = mon("Wailmer", &[]).dmg(100);
    pos.hand[0] = vec![printed("PBL 20")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("PBL", "20"),
        slot: 0,
    });
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(1));
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(0), 40);

    // Aqua Return deals 120, shuffles Primarina + evolution line + attached Energy into deck.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.view().prompt_kind, PromptKind::PromoteBenched);
    g.act(target(OWN_BENCH));
    assert_eq!(g.settle(), 1, "Aqua Return must shuffle the deck");
    assert_eq!(g.slot_def(0), Some(id("Wailmer")));
}

#[test]
fn pbl_20_primarina_enriching_melody_not_offered_without_damaged_ally() {
    let mut pos = Position::vs(
        pmon("PBL 19", &[]).under_card(printed("PBL 18")),
        mon("Dunsparce", &[]),
    );
    pos.hand[0] = vec![printed("PBL 20")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("PBL", "20"),
        slot: 0,
    });
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(0), Some(pid("PBL", "20")));
}

#[test]
fn pbl_21_finizen_draining_fin_deals_20_and_heals_self_20() {
    let mut g = Position::vs(
        pmon("PBL 21", &["Water Energy"; 2]).dmg(50),
        mon("Dunsparce", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn pbl_22_palafin_knuckle_justice_boosts_only_at_exactly_one_opp_prize() {
    for (opp_prizes, expected) in [(3, 80), (2, 80), (1, 280)] {
        let mut pos = Position::vs(
            pmon("PBL 22", &["Water Energy"; 2]).under_card(printed("PBL 21")),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.prizes[1] = vec![card("Psychic Energy"); opp_prizes];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "opp_prizes={opp_prizes}");
    }
}

#[test]
fn pbl_26_vikavolt_quick_dive_and_giga_railgun_voltaic_gate() {
    // Without Voltaic Lightning Energy, Giga Railgun does nothing.
    let mut g_no_voltaic = Position::vs(
        under_pair(
            pmon("PBL 26", &["Lightning Energy"; 2]),
            [printed("PBL 25"), printed("PBL 2")],
        ),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_no_voltaic.act(ATTACK_1);
    assert_eq!(g_no_voltaic.damage(OPP), 0);

    // With Voltaic Lightning Energy, Giga Railgun deals 260 + 20 = 280 (Voltaic bonus).
    let mut g_voltaic = Position::vs(
        under_pair(
            pmon("PBL 26", &["Lightning Energy", "Voltaic Lightning Energy"]),
            [printed("PBL 25"), printed("PBL 2")],
        ),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_voltaic.act(ATTACK_1);
    assert_eq!(g_voltaic.damage(OPP), 280);

    // Quick Dive snipes 50 on bench (PBL 15 Wailmer is Lightning-weak; no W/R on bench).
    let mut pos = Position::vs(
        under_pair(
            pmon("PBL 26", &["Lightning Energy"]),
            [printed("PBL 25"), printed("PBL 2")],
        ),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OPP_BENCH] = pmon("PBL 15", &[]);
    let mut g_snipe = pos.game();
    g_snipe.act(ATTACK_0);
    g_snipe.act(target(OPP_BENCH));
    assert_eq!(g_snipe.damage(OPP_BENCH), 50);
    assert_eq!(g_snipe.damage(OPP), 0);
}

#[test]
fn pbl_27_mega_zeraora_ex_scales_and_switches_and_is_three_prizes() {
    let mut pos = Position::vs(
        pmon("PBL 27", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    assert_eq!(g.spec.card_defs[pid("PBL", "27").0 as usize].prize_value, 3);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120, "only Lightning Energy units count");

    pos.board[0] = pmon("PBL 27", &["Lightning Energy"; 3]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(id("Dunsparce")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("PBL", "27")));
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn pbl_29_slowpoke_discards_chosen_hand_cards_or_zero() {
    let mut g = Position::vs(pmon("PBL 29", &["Psychic Energy"]), pmon("PBL 57", &[])).game();
    // Skip discarding by choosing Done immediately.
    let mut empty = Position::vs(pmon("PBL 29", &["Psychic Energy"]), pmon("PBL 57", &[]));
    empty.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g0 = empty.game();
    g0.act(ATTACK_0);
    g0.act(Action::Done);
    assert_eq!(sorted(g0.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert!(g0.discard().is_empty());

    // Discard one chosen card and stop.
    let mut pos = Position::vs(pmon("PBL 29", &["Psychic Energy"]), pmon("PBL 57", &[]));
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g1 = pos.game();
    g1.act(ATTACK_0);
    g1.act(choose("Fire Energy"));
    g1.act(Action::Done);
    assert_eq!(sorted(g1.hand()), ids(&["Water Energy"]));
    assert_eq!(sorted(g1.discard()), ids(&["Fire Energy"]));

    // Works with empty hand too.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn pbl_30_slowbro_all_out_bonus_requires_empty_hand() {
    let mut g_empty = Position::vs(
        pmon("PBL 30", &["Psychic Energy"]).under_card(printed("PBL 29")),
        pmon("PBL 49", &[]),
    )
    .game();
    g_empty.act(ATTACK_0);
    // Vullaby (Darkness) has no Psychic weakness or resistance -> 210 damage (KO).
    assert_eq!(g_empty.slot_def(OPP), None);
    assert_eq!(g_empty.view().own_prizes_len, 5);

    let mut pos = Position::vs(
        pmon("PBL 30", &["Psychic Energy"]).under_card(printed("PBL 29")),
        pmon("PBL 49", &[]),
    );
    pos.hand[0] = cards(&["Psychic Energy"]);
    let mut g_full = pos.game();
    g_full.act(ATTACK_0);
    assert_eq!(g_full.damage(OPP), 50);
}

#[test]
fn pbl_31_mega_slowbro_ex_retaliates_even_when_koed() {
    let mut board = empty_board();
    board[0] = pmon("PBL 31", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]).dmg(300);
    board[OWN_BENCH] = pmon("PBL 29", &[]);
    board[OPP] = pmon("PBL 48", &["Darkness Energy", "Darkness Energy"]); // Mega Darkrai ex, 280 HP, 110 -> 220 vs Psychic weak
    board[OPP_BENCH] = pmon("PBL 49", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 180);
    g.act_p1(ATTACK_0);
    // Mega Slowbro ex is KO'd by 220 (300 + 220 >= 330), and Mega Darkrai ex is KO'd by 12 retaliation counters (180 + 120 >= 280).
    assert_eq!(g.view().own_prizes_len, 3);
    assert_eq!(g.view().opp_prizes_len, 3);
}

#[test]
fn pbl_40_marshadow_scales_with_opp_retreat_cost() {
    let mut g = Position::vs(
        pmon("PBL 40", &["Psychic Energy"]),
        pmon("PBL 58", &[]).under_card(printed("PBL 57")),
    )
    .game(); // Mabosstiff retreat 3
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn pbl_47_koraidon_battle_claw_and_gaia_impact() {
    // vs Basic -> 30
    let mut g_basic = Position::vs(pmon("PBL 47", &["Fighting Energy"]), pmon("PBL 48", &[])).game();
    g_basic.act(ATTACK_0);
    assert_eq!(g_basic.damage(OPP), 30);

    // vs Evolution -> 60
    let mut g_evo = Position::vs(
        pmon("PBL 47", &["Fighting Energy"]),
        pmon("PBL 58", &[]).under_card(printed("PBL 57")),
    )
    .game();
    g_evo.act(ATTACK_0);
    assert_eq!(g_evo.damage(OPP), 60);

    // Gaia Impact -> 190 and discards all Energy from self
    let mut g_gaia = Position::vs(
        pmon("PBL 47", &["Fighting Energy", "Fighting Energy", "Psychic Energy"]),
        pmon("PBL 48", &[]),
    )
    .game();
    g_gaia.act(ATTACK_1);
    assert_eq!(g_gaia.damage(OPP), 190);
    assert!(g_gaia.energy(0).is_empty());
}

#[test]
fn pbl_50_mandibuzz_snipes_only_special_energy_targets() {
    let mut board = empty_board();
    board[0] = pmon("PBL 50", &["Darkness Energy"]).under_card(printed("PBL 49"));
    board[OPP] = pmon("PBL 29", &["Psychic Energy"]); // Basic Energy only, weak Darkness
    board[OPP_BENCH] = pmon("PBL 57", &["Shadowy Darkness Energy"]); // Darkness bench with Shadowy Darkness Energy (shield!)
    board[OPP_BENCH + 1] = pmon("PBL 49", &[]); // no Energy
    let mut g_shield = Position::on(board).game();
    g_shield.act(ATTACK_0);
    // Only OPP_BENCH is eligible (even though Shadowy Darkness Energy prevents bench damage).
    assert_eq!(g_shield.slot_choices(), vec![OPP_BENCH]);
    g_shield.act(target(OPP_BENCH));
    assert_eq!(g_shield.damage(OPP_BENCH), 0);

    let mut board2 = empty_board();
    board2[0] = pmon("PBL 50", &["Darkness Energy"]).under_card(printed("PBL 49"));
    board2[OPP] = pmon("PBL 49", &["Voltaic Lightning Energy"]); // Special Energy on Active
    board2[OPP_BENCH] = pmon("PBL 29", &["Voltaic Lightning Energy"]); // Special Energy on Psychic Bench (no W/R)
    board2[OPP_BENCH + 1] = pmon("PBL 49", &["Darkness Energy"]); // Basic only
    let mut g = Position::on(board2).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    // Psychic Bench takes 70 (no Weakness on Bench -> KO on 70 HP Slowpoke).
    assert_eq!(g.slot_def(OPP_BENCH), None);
}

#[test]
fn pbl_51_inkay_procurement_searches_item_and_shuffles() {
    let mut pos = Position::vs(pmon("PBL 51", &["Darkness Energy"]), pmon("PBL 49", &[]));
    pos.deck[0] = cards(&["Dark Bell", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Dark Bell"]));
    g.act(choose("Dark Bell"));
    assert_eq!(g.revealed(), ids(&["Dark Bell"]));
    assert!(g.hand().contains(&id("Dark Bell")));
    assert_eq!(g.settle(), 1);
}

#[test]
fn pbl_52_malamar_brain_crush_requires_confused() {
    let mut g_none = Position::vs(
        pmon("PBL 52", &["Darkness Energy"]).under_card(printed("PBL 51")),
        pmon("PBL 48", &[]),
    )
    .game();
    g_none.act(ATTACK_1);
    assert_eq!(g_none.damage(OPP), 0);

    let mut g_poison = Position::vs(
        pmon("PBL 52", &["Darkness Energy"]).under_card(printed("PBL 51")),
        pmon("PBL 48", &[]).cond(COND_POISONED),
    )
    .game();
    g_poison.act(ATTACK_1);
    assert_eq!(g_poison.damage(OPP), 10); // 0 attack damage + 10 Poison checkup

    let mut g_conf = Position::vs(
        pmon("PBL 52", &["Darkness Energy"]).under_card(printed("PBL 51")),
        pmon("PBL 48", &[]).cond(COND_CONFUSED),
    )
    .game();
    g_conf.act(ATTACK_1);
    assert_eq!(g_conf.damage(OPP), 130);

    let mut g_perplex = Position::vs(
        pmon("PBL 52", &["Darkness Energy"]).under_card(printed("PBL 51")),
        pmon("PBL 48", &[]),
    )
    .game();
    g_perplex.act(ATTACK_0);
    assert_ne!(g_perplex.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn pbl_55_morpeko_ex_wheely_draw_and_hangry_blaster() {
    let mut pos = Position::vs(pmon("PBL 55", &["Darkness Energy"]), pmon("PBL 48", &[]));
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    pos.deck[0] = vec![card("Psychic Energy"); 10];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.hand().len(), 6);

    // 3 damage counters on Morpeko ex -> 40 + 3 * 40 = 160.
    let mut g2 = Position::vs(
        pmon("PBL 55", &["Darkness Energy", "Darkness Energy"]).dmg(30),
        pmon("PBL 48", &[]),
    )
    .game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 160);
}

#[test]
fn pbl_58_mabosstiff_plunging_headbutt_increases_damage_taken() {
    let mut g = Position::vs(
        pmon("PBL 58", &["Darkness Energy", "Darkness Energy", "Darkness Energy"])
            .under_card(printed("PBL 57")),
        pmon("PBL 48", &["Darkness Energy", "Darkness Energy"]), // Mega Darkrai ex, 280 HP, 110 dmg
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 210);
    g.act_p1(ATTACK_0);
    // 110 + 100 (after W/R; Darkness vs Darkness has no W/R) = 210 -> KO on 140 HP Mabosstiff.
    assert_eq!(g.slot_def(0), None);
}

#[test]
fn pbl_60_skarmory_steel_cutter_scales_with_discarded_metal() {
    let mut pos = Position::vs(pmon("PBL 60", &["Metal Energy"]), pmon("PBL 48", &[]));
    pos.hand[0] = cards(&["Metal Energy", "Metal Energy", "Metal Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Metal Energy"]));
    g.act(choose("Metal Energy"));
    g.act(choose("Metal Energy"));
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(sorted(g.discard()), ids(&["Metal Energy", "Metal Energy"]));
}

#[test]
fn pbl_63_bronzor_mirror_attack_checks_metal_active() {
    let mut g_non = Position::vs(pmon("PBL 63", &["Metal Energy"]), pmon("PBL 49", &[])).game();
    g_non.act(ATTACK_0);
    assert_eq!(g_non.damage(OPP), 10);

    let mut g_metal = Position::vs(pmon("PBL 63", &["Metal Energy"]), pmon("PBL 60", &[])).game();
    g_metal.act(ATTACK_0);
    assert_eq!(g_metal.damage(OPP), 40);
}

#[test]
fn pbl_66_pikipek_double_stab_deals_ten_per_heads() {
    let base = Position::vs(pmon("PBL 66", &["Psychic Energy"]), pmon("PBL 48", &[]));
    for (coins, expected) in [
        ([TAILS, TAILS], 0),
        ([HEADS, TAILS], 10),
        ([TAILS, HEADS], 10),
        ([HEADS, HEADS], 20),
    ] {
        let mut g = base.game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected, "{coins:?}");
    }
}

#[test]
fn pbl_67_trumbeak_fly_shields_only_on_heads() {
    let mut pos = Position::vs(
        pmon("PBL 67", &["Psychic Energy"]),
        pmon("PBL 69", &["Psychic Energy", "Psychic Energy"]),
    );
    pos.board[OWN_BENCH] = pmon("PBL 69", &[]);
    let mut g_tails = pos.game();
    g_tails.act(ATTACK_0);
    g_tails.resolve(&[TAILS]);
    assert_eq!(g_tails.damage(OPP), 0);
    g_tails.act_p1(ATTACK_0);
    assert_eq!(g_tails.damage(0), 40);

    let mut g_heads = pos.game();
    g_heads.act(ATTACK_0);
    g_heads.resolve(&[HEADS]);
    assert_eq!(g_heads.damage(OPP), 30);
    g_heads.act_p1(ATTACK_0);
    assert_eq!(g_heads.damage(0), 0);
}

#[test]
fn pbl_68_toucannon_draws_once_per_copy_and_scales_with_both_benches() {
    let mut pos = Position::vs(pmon("PBL 68", &["Psychic Energy"]), pmon("PBL 48", &[]));
    pos.board[OWN_BENCH] = pmon("PBL 69", &[]);
    pos.board[OWN_BENCH + 1] = pmon("PBL 68", &[]);
    pos.board[OPP_BENCH] = pmon("PBL 69", &[]);
    pos.board[OPP_BENCH + 1] = pmon("PBL 69", &[]);
    pos.board[OPP_BENCH + 2] = pmon("PBL 69", &[]);
    pos.deck[0] = cards(&["Water Energy", "Fire Energy"]);
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert!(!g.legal(ability(0)));
    assert!(g.legal(ability(OWN_BENCH + 1)));
    g.act(ability(OWN_BENCH + 1));
    assert_eq!(g.hand().len(), 2);
    // 60 + 20 * (2 own bench + 3 opp bench) = 160
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(resolve_printing(&PrintingId::new("PBL", "94")), resolve_printing(&PrintingId::new("PBL", "68")));
}

#[test]
fn pbl_68_toucannon_aerial_draw_requires_nonempty_deck() {
    let mut pos = Position::vs(
        under_pair(pmon("PBL 68", &[]), [printed("PBL 67"), printed("PBL 66")]),
        pmon("PBL 48", &[]),
    );
    pos.pad = Pad::Discard;
    let g = pos.game();
    assert_eq!(g.deck_len(), 0);
    assert!(!g.legal(ability(0)));
}

#[test]
fn pbl_69_type_null_power_edge_deals_forty() {
    let mut g = Position::vs(
        pmon("PBL 69", &["Psychic Energy", "Psychic Energy"]),
        pmon("PBL 48", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn pbl_70_silvally_call_a_buddy_requires_empty_hand_and_air_slash_discards_energy() {
    let mut pos = Position::vs(
        pmon("PBL 70", &["Psychic Energy", "Fire Energy", "Water Energy"])
            .under_card(printed("PBL 69")),
        pmon("PBL 48", &[]),
    );
    pos.hand[0] = vec![printed("PBL 79")];
    pos.deck[0] = vec![printed("PBL 79"), card("Psychic Energy")];
    let g_nonempty = pos.game();
    assert!(!g_nonempty.legal(ability(0)));

    pos.hand[0].clear();
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert!(!g.legal(choose("Psychic Energy")));
    g.act(choose_def(pid("PBL", "79")));
    g.settle();
    assert_eq!(g.hand(), vec![pid("PBL", "79")]);
    assert_eq!(g.revealed(), vec![pid("PBL", "79")]);
    assert!(!g.legal(ability(0)));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    g.act(choose("Fire Energy"));
    assert_eq!(g.energy(0), ids(&["Psychic Energy", "Water Energy"]));
    assert_eq!(resolve_printing(&PrintingId::new("PBL", "95")), resolve_printing(&PrintingId::new("PBL", "70")));
}

#[test]
fn pbl_71_bombirdier_challenging_delivery_benches_any_stage_on_double_heads() {
    let mut pos = Position::vs(
        pmon("PBL 71", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]),
        pmon("PBL 48", &[]),
    );
    pos.deck[0] = vec![printed("PBL 68"), card("Psychic Energy")];

    let mut g_miss = pos.game();
    g_miss.act(ATTACK_0);
    g_miss.resolve(&[TAILS, HEADS]);
    assert_eq!(g_miss.slot_def(OWN_BENCH), None);

    let mut g_hit = pos.game();
    g_hit.act(ATTACK_0);
    g_hit.resolve(&[HEADS, HEADS]);
    assert!(!g_hit.legal(choose("Psychic Energy")));
    g_hit.act(choose_def(pid("PBL", "68")));
    g_hit.settle();
    assert_eq!(g_hit.slot_def(OWN_BENCH), Some(pid("PBL", "68")));

    let mut g_wing = pos.game();
    g_wing.act(ATTACK_1);
    assert_eq!(g_wing.damage(OPP), 100);
}

#[test]
fn pbl_79_jett_draws_per_opposing_mega_ex_only() {
    let mut pos = Position::vs(pmon("PBL 69", &[]), pmon("PBL 48", &[]));
    pos.hand[0] = vec![printed("PBL 79")];
    pos.board[OPP_BENCH] = pmon("PBL 65", &[]);
    pos.board[OPP_BENCH + 1] = mon("Dragapult ex", &[]);
    pos.deck[0] = cards(&["Water Energy", "Fire Energy", "Grass Energy"]);
    let mut g = pos.game();
    g.act(play_card(printed("PBL 79")));
    // Only the two Mega ex count; regular ex does not.
    assert_eq!(sorted(g.hand()), ids(&["Water Energy", "Fire Energy"]));

    let mut no_mega = Position::vs(
        pmon("PBL 69", &[]),
        under_pair(
            mon("Dragapult ex", &[]),
            [printed("TWM 129"), printed("TWM 128")],
        ),
    );
    no_mega.hand[0] = vec![printed("PBL 79")];
    assert!(!no_mega.game().legal(play_card(printed("PBL 79"))));
}

#[test]
fn pbl_80_mistys_vitality_attaches_up_to_four_water_to_one_slot_and_ends_turn() {
    let mut pos = Position::vs(pmon("PBL 69", &[]), pmon("PBL 48", &[]));
    pos.board[OWN_BENCH] = pmon("PBL 66", &[]);
    pos.hand[0] = vec![printed("PBL 80")];
    pos.deck[0] = cards(&[
        "Water Energy",
        "Water Energy",
        "Water Energy",
        "Water Energy",
        "Fire Energy",
    ]);
    let mut g = pos.game();
    g.act(play_card(printed("PBL 80")));
    assert!(!g.legal(choose("Fire Energy")));
    g.act(choose("Water Energy"));
    g.act(choose("Water Energy"));
    g.act(choose("Water Energy"));
    g.act(Action::Done);
    g.act(target(OWN_BENCH));
    g.settle();
    assert_eq!(g.energy(OWN_BENCH), ids(&["Water Energy"; 3]));
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert_eq!(resolve_printing(&PrintingId::new("PBL", "111")), resolve_printing(&PrintingId::new("PBL", "80")));
}

#[test]
fn pbl_81_rust_syndicate_grunt_requires_ko_last_turn_and_discards_opp_energy() {
    let mut pos = Position::vs(pmon("PBL 69", &[]), pmon("PBL 48", &["Psychic Energy"]));
    pos.hand[0] = vec![printed("PBL 81")];
    assert!(!pos.game().legal(play_card(printed("PBL 81"))));

    pos.flags[0] = prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
    let mut g = pos.game();
    assert!(g.legal(play_card(printed("PBL 81"))));
    g.act(play_card(printed("PBL 81")));
    assert_eq!(g.slot_choices(), vec![OPP]);
    g.act(target(OPP));
    assert!(g.energy(OPP).is_empty());
    assert_eq!(resolve_printing(&PrintingId::new("PBL", "112")), resolve_printing(&PrintingId::new("PBL", "81")));
}
