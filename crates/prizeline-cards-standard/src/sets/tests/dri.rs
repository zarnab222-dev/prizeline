//! `DRI` card behavior tests.

use crate::test_harness::*;

// Uses `crate::test_harness::*`. All test names are prefixed with `dri_<num>_`.

#[test]
fn dri_1_ethans_pinsir_rallying_horn_checks_ethan_attack_ko() {
    use crate::traits::{TRAIT_ETHAN, TRAIT_TEAM_ROCKET};
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;

    let make = |flags: u8, history: SettledMainHistory| {
        let mut board = empty_board();
        board[0] = pmon("DRI 1", &["Grass Energy", "Psychic Energy", "Psychic Energy"]);
        board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP, weak Fire
        let mut pos = Position::on(board);
        pos.flags[0] = flags;
        pos.history = history;
        pos.game()
    };

    // Base damage without KO last turn.
    let mut base = make(0, SettledMainHistory::default());
    base.act(ATTACK_0);
    assert_eq!(base.damage(OPP), 20);

    let mut plain_horn = make(0, SettledMainHistory::default());
    plain_horn.act(ATTACK_1);
    assert_eq!(plain_horn.damage(OPP), 70);

    // Non-Ethan KO by attack does not trigger bonus.
    let mut other_ko = make(
        KO,
        SettledMainHistory {
            ko_by_attack: [true, false],
            ko_traits: [TRAIT_TEAM_ROCKET, 0],
            ko_attack_traits: [TRAIT_TEAM_ROCKET, 0],
            ..Default::default()
        },
    );
    other_ko.act(ATTACK_1);
    assert_eq!(other_ko.damage(OPP), 70);

    // Ethan KO by effect (not attack damage) does not trigger bonus.
    let mut effect_ko = make(
        KO,
        SettledMainHistory {
            ko_by_attack: [false, false],
            ko_traits: [TRAIT_ETHAN, 0],
            ko_attack_traits: [0, 0],
            ..Default::default()
        },
    );
    effect_ko.act(ATTACK_1);
    assert_eq!(effect_ko.damage(OPP), 70);

    // Ethan KO by attack damage triggers +100 bonus (170 total).
    let mut ethan_ko = make(
        KO,
        SettledMainHistory {
            ko_by_attack: [true, false],
            ko_traits: [TRAIT_ETHAN, 0],
            ko_attack_traits: [TRAIT_ETHAN, 0],
            ..Default::default()
        },
    );
    ethan_ko.act(ATTACK_1);
    assert_eq!(ethan_ko.damage(OPP), 170);
}

#[test]
fn dri_4_5_pineco_and_shroomish_vanilla_damage() {
    let mut pineco = Position::vs(
        pmon("DRI 4", &["Psychic Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    pineco.act(ATTACK_0);
    assert_eq!(pineco.damage(OPP), 10);

    let mut shroomish = Position::vs(
        pmon("DRI 5", &["Psychic Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    shroomish.act(ATTACK_0);
    assert_eq!(shroomish.damage(OPP), 30);
}

#[test]
fn dri_6_breloom_damage_rush_and_mega_drain() {
    let mut board = empty_board();
    board[0] = pmon("DRI 6", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
        .under_card(printed("DRI 5"))
        .dmg(40);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 30);

    let mut two_heads = g.fork();
    two_heads.act(ATTACK_0);
    two_heads.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(two_heads.damage(OPP), 130);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn dri_9_mow_rotom_discards_stadium_and_counts_tools() {
    let mut board = empty_board();
    board[0] = pmon("DRI 9", &["Grass Energy", "Psychic Energy"]).tools(&["Lucky Helmet"]);
    board[OWN_BENCH] = pmon("DRI 4", &[]).tools(&["Air Balloon"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]).tools(&["Hero's Cape"]);
    let mut pos = Position::on(board);
    pos.stadium = Some((card("Spikemuth Gym"), Seat::P1));
    let mut g = pos.game();

    let mut trim = g.fork();
    trim.act(ATTACK_0);
    assert_eq!(trim.damage(OPP), 20);
    assert_eq!(trim.view().stadium, None);

    // Only P0's 2 Tools count (not the opponent's Tool).
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn dri_13_14_fomantis_and_lurantis_petal_blade_dance() {
    let mut fomantis = Position::vs(
        pmon("DRI 13", &["Grass Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    fomantis.act(ATTACK_0);
    assert_eq!(fomantis.damage(OPP), 20);

    // Only 1 Basic Grass in hand: attack does nothing.
    let mut board = empty_board();
    board[0] = pmon("DRI 14", &["Grass Energy"]).under_card(printed("DRI 13"));
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut short = Position::on(board);
    short.hand[0] = cards(&["Grass Energy"]);
    let mut sg = short.game();
    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 0);
    assert_eq!(sg.hand(), ids(&["Grass Energy"]));

    // With 2 Basic Grass in hand: discards both and deals 130.
    let mut full = Position::on(board);
    full.hand[0] = cards(&["Grass Energy", "Grass Energy"]);
    let mut fg = full.game();
    fg.act(ATTACK_1);
    fg.act(choose("Grass Energy"));
    fg.act(choose("Grass Energy"));
    assert_eq!(fg.damage(OPP), 130);
    assert_eq!(fg.hand().len(), 0);
    assert_eq!(fg.discard(), ids(&["Grass Energy", "Grass Energy"]));
}

#[test]
fn dri_16_17_applin_and_dipplin_effects() {
    let mut app_board = empty_board();
    app_board[0] = pmon("DRI 16", &["Grass Energy"]).dmg(20);
    app_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut ag = Position::on(app_board).game();
    ag.act(ATTACK_0);
    assert_eq!(ag.damage(OPP), 10);
    assert_eq!(ag.damage(0), 10);

    let mut dip_board = empty_board();
    dip_board[0] = pmon("DRI 17", &["Grass Energy"]).under_card(printed("DRI 16"));
    dip_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut dg = Position::on(dip_board).game();
    dg.act(ATTACK_0);
    dg.act(choose("Grass Energy"));
    assert_eq!(dg.damage(OPP), 50);
    assert!(dg.energy(0).is_empty());
    assert_eq!(dg.hand(), ids(&["Grass Energy"]));
}

#[test]
fn dri_18_hydrapple_hydra_breath_requires_six_basic_grass() {
    let mut board = empty_board();
    board[0] = pmon("DRI 18", &["Grass Energy", "Psychic Energy", "Psychic Energy"])
        .under(&["Applin", "Dipplin"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    board[OPP_BENCH] = pmon("DRI 4", &[]);

    // Only 5 Basic Grass in hand: nothing happens.
    let mut short = Position::on(board);
    short.hand[0] = cards(&["Grass Energy"; 5]);
    let mut sg = short.game();
    sg.act(ATTACK_0);
    assert_eq!(sg.damage(OPP), 0);
    assert_eq!(sg.slot_def(OPP), Some(pid("DLR", "11")));
    assert_eq!(sg.hand().len(), 5);

    // 6 Basic Grass in hand: discards all 6 and KOs opposing Active.
    let mut full = Position::on(board);
    full.hand[0] = cards(&["Grass Energy"; 6]);
    let mut fg = full.game();
    let mut whip = fg.fork();
    whip.act(ATTACK_1);
    assert_eq!(whip.damage(OPP), 140);

    fg.act(ATTACK_0);
    for _ in 0..6 {
        fg.act(choose("Grass Energy"));
    }
    for _ in 0..8 {
        match fg.state.phase() {
            Phase::AwaitChance => {
                fg.settle();
            }
            Phase::AwaitPrompt => {
                let first = fg.legal_actions()[0];
                fg.act(first);
            }
            _ => break,
        }
    }
    assert_eq!(fg.view().own_prizes_len, 3);
    assert_eq!(fg.discard().len(), 6);
    assert_eq!(fg.slot_def(OPP), Some(pid("DRI", "4")));
}

#[test]
fn dri_26_teal_mask_ogerpon_kagura_and_hammer_lock() {
    let mut board = empty_board();
    board[0] = pmon("DRI 26", &["Grass Energy", "Grass Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("DRI 4", &[]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Grass Energy", "Fire Energy"]);
    let mut g = pos.game();

    let mut kagura = g.fork();
    kagura.act(ATTACK_0);
    kagura.act(choose("Grass Energy"));
    kagura.act(target(OWN_BENCH));
    kagura.settle();
    assert_eq!(kagura.energy(OWN_BENCH), ids(&["Grass Energy"]));

    // Ogre's Hammer locks attack slot 1 during owner's next turn.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn dri_27_28_growlithe_and_arcanine_punishing_fang() {
    let mut growlithe = Position::vs(
        pmon("DRI 27", &["Fire Energy", "Psychic Energy"]),
        pmon("DRI 81", &[]), // Psychic, 280 HP
    )
    .game();
    let mut coal = growlithe.fork();
    coal.act(ATTACK_0);
    assert_eq!(coal.damage(OPP), 10);
    growlithe.act(ATTACK_1);
    assert_eq!(growlithe.damage(OPP), 20);

    // Non-Darkness Active: 100 damage.
    let mut arc_non_dark = Position::vs(
        pmon("DRI 28", &["Fire Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DRI 27")),
        pmon("DRI 81", &[]),
    )
    .game();
    arc_non_dark.act(ATTACK_1);
    assert_eq!(arc_non_dark.damage(OPP), 100);

    // Darkness Active: 200 damage.
    let mut arc_dark = Position::vs(
        pmon("DRI 28", &["Fire Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DRI 27")),
        pmon("DLR 69", &[]).under(&["Inkay"]), // Darkness, 320 HP
    )
    .game();
    arc_dark.act(ATTACK_1);
    assert_eq!(arc_dark.damage(OPP), 200);
}

#[test]
fn dri_29_30_ponyta_flips_and_rapidash_hurried_gait() {
    let ponyta = Position::vs(
        pmon("DRI 29", &["Psychic Energy"]),
        pmon("DRI 81", &[]),
    )
    .game();
    for (coins, expected) in [
        ([TAILS, TAILS], 0),
        ([HEADS, TAILS], 10),
        ([TAILS, HEADS], 10),
        ([HEADS, HEADS], 20),
    ] {
        let mut f = ponyta.fork();
        f.act(ATTACK_0);
        f.resolve(&coins);
        assert_eq!(f.damage(OPP), expected);
    }

    let mut board = empty_board();
    board[0] = pmon("DRI 30", &["Fire Energy", "Psychic Energy"]).under_card(printed("DRI 29"));
    board[OPP] = pmon("DRI 81", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Water Energy"]);
    let mut g = pos.game();
    g.act(ability(0));
    assert_eq!(g.hand(), ids(&["Water Energy"]));
    assert!(!g.legal(ability(0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn dri_35_36_ethans_slugma_and_magcargo() {
    let mut slugma = Position::vs(
        pmon("DRI 35", &["Fire Energy"]),
        pmon("DRI 81", &[]),
    )
    .game();
    slugma.act(ATTACK_0);
    assert_eq!(slugma.damage(OPP), 20);

    // Melt Away: free retreat when no Energy is attached.
    let mut no_energy_board = empty_board();
    no_energy_board[0] = pmon("DRI 36", &[]).under_card(printed("DRI 35"));
    no_energy_board[OWN_BENCH] = pmon("DRI 35", &[]);
    no_energy_board[OPP] = pmon("DRI 81", &[]);
    let g_free = Position::on(no_energy_board).game();
    assert!(g_free.legal(retreat(OWN_BENCH)));

    // With 4 Fire Energy: not free retreat (cost 3 <= 4 so legal with payment); test Lava Burst.
    let mut board = empty_board();
    board[0] = pmon(
        "DRI 36",
        &["Fire Energy", "Fire Energy", "Fire Energy", "Fire Energy"],
    )
    .under_card(printed("DRI 35"));
    board[OPP] = pmon("DRI 81", &[]);
    let mut g = Position::on(board).game();

    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.act(Action::Done);
    assert_eq!(zero.damage(OPP), 0);
    assert_eq!(zero.energy(0).len(), 4);

    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn dri_37_38_team_rockets_houndour_and_houndoom() {
    let mut houndour = Position::vs(
        pmon("DRI 37", &["Fire Energy"]),
        pmon("DRI 81", &[]),
    )
    .game();
    houndour.act(ATTACK_0);
    assert_eq!(houndour.damage(OPP), 20);

    let mut board = empty_board();
    board[0] = pmon("DRI 38", &["Fire Energy", "Psychic Energy"]).under_card(printed("DRI 37"));
    board[OPP] = pmon("DRI 81", &[]);
    let mut g = Position::on(board).game();

    let mut coal = g.fork();
    coal.act(ATTACK_0);
    assert_eq!(coal.conditions(OPP), COND_BURNED | COND_CONFUSED);

    g.act(ATTACK_1);
    g.act(choose("Psychic Energy"));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.energy(0), ids(&["Fire Energy"]));
}

#[test]
fn dri_42_blaziken_heat_blast_and_inferno_kick_flurry() {
    let mut board = empty_board();
    board[0] = pmon("DRI 42", &["Fire Energy", "Fire Energy", "Psychic Energy"])
        .under(&["Torchic", "Combusken"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]); // 330 HP, neutral to Fire
    board[OPP_BENCH] = pmon("DLR 11", &[]).under(&["Wimpod"]); // weak Fire; no W/R on Bench
    let mut g = Position::on(board).game();

    let mut heat_blast = g.fork();
    heat_blast.act(ATTACK_0);
    assert_eq!(heat_blast.damage(OPP), 70);
    assert_eq!(heat_blast.damage(OPP_BENCH), 0);
    assert_eq!(heat_blast.energy(0).len(), 3);

    g.act(ATTACK_1);
    g.act(choose("Fire Energy"));
    g.act(choose("Fire Energy"));
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.damage(OPP_BENCH), 120);
    assert_eq!(g.energy(0), vec![id("Psychic Energy")]);
}

#[test]
fn dri_43_heat_rotom_singe_and_gadget_show() {
    let mut board = empty_board();
    board[0] = pmon("DRI 43", &["Fire Energy", "Psychic Energy"]).tools(&["Lucky Helmet"]);
    board[OWN_BENCH] = pmon("DRI 57", &[]).tools(&["Rescue Board"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]); // 330 HP, neutral to Fire
    let mut g = Position::on(board).game();

    let mut singe = g.fork();
    singe.act(ATTACK_0);
    assert_eq!(singe.conditions(OPP), COND_BURNED);
    assert_eq!(singe.damage(OPP), 20); // 0 attack dmg + 20 Burn Checkup

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn dri_43_heat_rotom_gadget_show_zero_tools() {
    let mut board = empty_board();
    board[0] = pmon("DRI 43", &["Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn dri_44_hearthflame_mask_ogerpon_fire_kagura_and_searing_flame() {
    let mut board = empty_board();
    board[0] = pmon("DRI 44", &["Fire Energy", "Fire Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("DRI 57", &[]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]); // 330 HP, neutral to Fire
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    let mut kagura = g.fork();
    kagura.act(ATTACK_0);
    kagura.act(choose("Fire Energy"));
    kagura.act(target(OWN_BENCH));
    kagura.settle();
    assert_eq!(kagura.energy(OWN_BENCH), vec![id("Fire Energy")]);
    assert!(kagura.revealed().contains(&id("Fire Energy")));

    let mut empty_deck_board = empty_board();
    empty_deck_board[0] = pmon("DRI 44", &["Psychic Energy"]);
    empty_deck_board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut empty = Position::on(empty_deck_board);
    empty.pad = Pad::Discard;
    let mut empty_g = empty.game();
    empty_g.act(ATTACK_0);
    assert_eq!(empty_g.deck_len(), 0);
    assert_eq!(empty_g.energy(0), vec![id("Psychic Energy")]);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100); // 80 attack dmg + 20 Burn Checkup
    assert_eq!(g.conditions(OPP), COND_BURNED);
}

#[test]
fn dri_52_cynthias_feebas_undulate_coin_flip_shield() {
    let mut board = empty_board();
    board[0] = pmon("DRI 52", &["Psychic Energy"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut heads = Position::on(board).game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 10);
    assert!(
        heads
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
    assert!(
        !tails
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
}

#[test]
fn dri_53_cynthias_milotic_aqua_split_hits_active_and_two_bench() {
    let mut board = empty_board();
    board[0] = pmon("DRI 53", &["Water Energy", "Psychic Energy"]).under(&["Cynthia's Feebas"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]); // 330 HP, neutral to Water
    board[OPP_BENCH] = pmon("DRI 57", &[]);
    board[OPP_BENCH + 1] = pmon("DRI 62", &[]);
    board[OPP_BENCH + 2] = pmon("DRI 64", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(OPP_BENCH), 30);
    assert_eq!(g.damage(OPP_BENCH + 1), 30);
    assert_eq!(g.damage(OPP_BENCH + 2), 0);
}

#[test]
fn dri_54_clamperl_shell_press_reduces_damage_taken() {
    let mut board = empty_board();
    board[0] = pmon("DRI 54", &["Water Energy"]);
    board[OPP] = pmon("DRI 57", &["Psychic Energy"]); // Tail Whap 10
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::ReduceDamageTakenHost && e.param == 10)
    );
}

#[test]
fn dri_56_gorebyss_crescendo_wave_attaches_from_hand_before_damage() {
    let mut board = empty_board();
    board[0] = pmon("DRI 56", &["Water Energy"]).under(&["Clamperl"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Water Energy", "Water Energy", "Fire Energy"]);
    let mut g = pos.game();

    let mut attach_all = g.fork();
    attach_all.act(ATTACK_0);
    attach_all.act(choose("Water Energy"));
    attach_all.act(choose("Water Energy"));
    attach_all.act(Action::Done);
    assert_eq!(attach_all.damage(OPP), 90);
    assert_eq!(
        attach_all.energy(0),
        ids(&["Water Energy", "Water Energy", "Water Energy"])
    );
    assert_eq!(attach_all.hand(), vec![id("Fire Energy")]);

    g.act(ATTACK_0);
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.energy(0), vec![id("Water Energy")]);
}

#[test]
fn dri_57_buizel_and_dri_58_floatzel_whirlpool_and_aqua_slash() {
    let mut board = empty_board();
    board[0] = pmon("DRI 58", &["Water Energy", "Psychic Energy", "Psychic Energy"])
        .under(&["Buizel"]);
    board[OPP] = pmon("MEG 50", &["Fire Energy"]).under(&["Electrike"]);
    let mut g = Position::on(board).game();

    let mut whirlpool = g.fork();
    whirlpool.act(ATTACK_0);
    assert_eq!(whirlpool.damage(OPP), 30);
    assert!(whirlpool.energy(OPP).is_empty());

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantAttack)
    );
}

#[test]
fn dri_59_snover_distinct_from_meg_35() {
    assert_ne!(pid("DRI", "59"), pid("MEG", "35"));
    let mut board = empty_board();
    board[0] = pmon("DRI 59", &["Water Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut g = Position::on(board).game();

    let mut punch = g.fork();
    punch.act(ATTACK_0);
    assert_eq!(punch.damage(OPP), 20);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn dri_60_abomasnow_frozen_wood_checks_grass_energy() {
    let mut board_no_grass = empty_board();
    board_no_grass[0] =
        pmon("DRI 60", &["Water Energy", "Water Energy", "Water Energy", "Grass Energy"])
            .under(&["Snover"]);
    board_no_grass[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut g1 = Position::on(board_no_grass).game();
    g1.act(ATTACK_1);
    assert_eq!(g1.damage(OPP), 120);

    let mut board_two_grass = empty_board();
    board_two_grass[0] = pmon(
        "DRI 60",
        &[
            "Water Energy",
            "Water Energy",
            "Water Energy",
            "Grass Energy",
            "Grass Energy",
        ],
    )
    .under(&["Snover"]);
    board_two_grass[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut g2 = Position::on(board_two_grass).game();
    g2.act(ATTACK_1);
    assert_eq!(g2.damage(OPP), 240);
}

#[test]
fn dri_61_wash_rotom_manual_wash_and_gadget_show() {
    let mut board = empty_board();
    board[0] = pmon("DRI 61", &["Water Energy", "Psychic Energy"])
        .dmg(20)
        .tools(&["Lucky Helmet"]);
    board[OWN_BENCH] = pmon("DRI 57", &[]).dmg(10).tools(&["Rescue Board"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut g = Position::on(board).game();

    let mut wash = g.fork();
    wash.act(ATTACK_0);
    assert_eq!(wash.damage(OPP), 20);
    assert_eq!(wash.damage(0), 10);
    assert_eq!(wash.damage(OWN_BENCH), 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn dri_62_arrokuda_and_dri_63_barraskewda_and_dri_64_cetoddle() {
    let mut board = empty_board();
    board[0] = pmon("DRI 62", &["Water Energy"]);
    board[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut arrokuda = Position::on(board).game();
    arrokuda.act(ATTACK_0);
    assert_eq!(arrokuda.damage(OPP), 30);
    assert_eq!(arrokuda.damage(0), 10);

    let mut b2 = empty_board();
    b2[0] = pmon("DRI 63", &["Water Energy", "Water Energy"]).under(&["Arrokuda"]);
    b2[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut heads = Position::on(b2).game();
    let mut tails = heads.fork();
    heads.act(ATTACK_1);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 60);
    assert!(
        heads
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );
    tails.act(ATTACK_1);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 60);
    assert!(
        !tails
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost)
    );

    let mut b3 = empty_board();
    b3[0] = pmon("DRI 64", &["Water Energy", "Water Energy", "Water Energy", "Psychic Energy"]);
    b3[OPP] = pmon("MEG 50", &[]).under(&["Electrike"]);
    let mut cetoddle = Position::on(b3).game();
    cetoddle.act(ATTACK_1);
    assert_eq!(cetoddle.damage(OPP), 80);
}

// Uses `crate::test_harness::*`. All test names are prefixed with `dri_<num>_`.

#[test]
fn dri_66_dondozo_ex_avenging_billow_and_dynamic_dive() {
    // Avenging Billow: 30 + 10 per damage counter on Dondozo ex.
    let mut board = empty_board();
    board[0] = pmon("DRI 66", &["Water Energy", "Water Energy", "Psychic Energy", "Psychic Energy"]).dmg(40);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // 340 HP, neutral to Water
    let mut g = Position::on(board).game();

    let mut billow = g.fork();
    billow.act(ATTACK_0);
    assert_eq!(billow.damage(OPP), 70); // 30 + 4 * 10
    assert_eq!(billow.damage(0), 40);

    // Dynamic Dive mode 0: plain 120, no recoil.
    let mut normal = g.fork();
    normal.act(ATTACK_1);
    assert_eq!(normal.legal_actions(), [count(0), count(1)]);
    normal.act(count(0));
    assert_eq!(normal.damage(OPP), 120);
    assert_eq!(normal.damage(0), 40);

    // Dynamic Dive mode 1: 240 plus 50 recoil damage.
    g.act(ATTACK_1);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    g.act(count(1));
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.damage(0), 90);
}

#[test]
fn dri_67_wellspring_mask_ogerpon_water_kagura_and_bubble_drain() {
    // Water Kagura attaches 1 Basic Water Energy from deck to a chosen own slot and shuffles.
    let mut board = empty_board();
    board[0] = pmon("DRI 67", &["Water Energy", "Water Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("DLR 9", &[]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Water Energy", "Fire Energy"]);
    let g = pos.game();

    let mut kagura = g.fork();
    kagura.act(ATTACK_0);
    assert_eq!(kagura.choices(), vec![id("Water Energy")]);
    kagura.act(choose("Water Energy"));
    assert_eq!(kagura.slot_choices(), vec![0, OWN_BENCH]);
    kagura.act(target(OWN_BENCH));
    kagura.settle();
    assert_eq!(kagura.energy(OWN_BENCH), vec![id("Water Energy")]);

    // Bubble Drain deals 100 and heals 30 on attacker.
    let mut heal_board = empty_board();
    heal_board[0] = pmon("DRI 67", &["Water Energy", "Water Energy", "Psychic Energy"]).dmg(50);
    heal_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut hg = Position::on(heal_board).game();
    hg.act(ATTACK_1);
    assert_eq!(hg.damage(OPP), 100);
    assert_eq!(hg.damage(0), 20);

    // Water Kagura does nothing on an empty deck.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DRI 67", &["Psychic Energy"]);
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
fn dri_68_electabuzz_electroslug_deals_50() {
    let mut g = Position::vs(
        pmon("DRI 68", &["Lightning Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn dri_69_electivire_ex_dual_bolt_wr_and_high_voltage_press() {
    // Dual Bolt: 50 to 2 distinct opp slots; W/R applies to Active only, not Bench.
    let mut board = empty_board();
    board[0] = pmon("DRI 69", &["Lightning Energy", "Lightning Energy", "Psychic Energy"]).under(&["Electabuzz"]);
    board[OPP] = pmon("DLR 25", &[]); // Mantine: 110 HP, weak Lightning -> 100 dmg
    board[OPP_BENCH] = pmon("DLR 25", &[]); // Bench Mantine: no W/R -> 50 dmg
    let g = Position::on(board).game();

    let mut dual = g.fork();
    dual.act(ATTACK_0);
    assert_eq!(dual.slot_choices(), vec![OPP, OPP_BENCH]);
    dual.act(target(OPP));
    assert_eq!(dual.slot_choices(), vec![OPP_BENCH]);
    dual.act(target(OPP_BENCH));
    assert_eq!(dual.damage(OPP), 100);
    assert_eq!(dual.damage(OPP_BENCH), 50);

    // High-Voltage Press without 2 extra Energy: 180.
    let mut base_board = empty_board();
    base_board[0] = pmon("DRI 69", &["Lightning Energy", "Lightning Energy", "Psychic Energy", "Psychic Energy"]).under(&["Electabuzz"]);
    base_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut bg = Position::on(base_board).game();
    bg.act(ATTACK_1);
    assert_eq!(bg.damage(OPP), 180);

    // High-Voltage Press with 2 extra Energy (5 total vs cost 3): 280.
    let mut boost_board = empty_board();
    boost_board[0] = pmon("DRI 69", &["Lightning Energy", "Lightning Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"]).under(&["Electabuzz"]);
    boost_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pg = Position::on(boost_board).game();
    pg.act(ATTACK_1);
    assert_eq!(pg.damage(OPP), 280);
}

#[test]
fn dri_70_team_rockets_zapdos_jamming_wing_and_wicked_thunder() {
    let mut board = empty_board();
    board[0] = pmon("DRI 70", &["Lightning Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &["Fire Energy"]).under(&["Wimpod"]);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    let mut g = Position::on(board).game();

    // Decline Jamming Wing move.
    let mut skip = g.fork();
    skip.act(ATTACK_0);
    assert_eq!(skip.damage(OPP), 30);
    assert_eq!(skip.legal_actions(), [count(0), count(1)]);
    skip.act(count(0));
    assert_eq!(skip.energy(OPP), vec![id("Fire Energy")]);
    assert_eq!(skip.energy(OPP_BENCH), vec![]);

    // Accept Jamming Wing move.
    let mut move_e = g.fork();
    move_e.act(ATTACK_0);
    assert_eq!(move_e.legal_actions(), [count(0), count(1)]);
    move_e.act(count(1));
    move_e.act(choose("Fire Energy"));
    move_e.act(target(OPP_BENCH));
    assert_eq!(move_e.energy(OPP), vec![]);
    assert_eq!(move_e.energy(OPP_BENCH), vec![id("Fire Energy")]);

    // Wicked Thunder without Team Rocket's Energy: 60.
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);

    // Wicked Thunder with Team Rocket's Energy: 120.
    let mut tr_board = empty_board();
    tr_board[0] = pmon("DRI 70", &["Lightning Energy", "Team Rocket's Energy"]);
    tr_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut tg = Position::on(tr_board).game();
    tg.act(ATTACK_1);
    assert_eq!(tg.damage(OPP), 120);
}

#[test]
fn dri_72_team_rockets_mareep_procurement_and_tiny_bolt() {
    let mut board = empty_board();
    board[0] = pmon("DRI 72", &["Lightning Energy"]);
    board[OPP] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Sacred Ash", "Fire Energy"]);
    let mut g = pos.game();

    let mut search = g.fork();
    search.act(ATTACK_0);
    assert_eq!(search.choices(), vec![id("Sacred Ash")]);
    search.act(choose("Sacred Ash"));
    search.settle();
    assert!(search.hand().contains(&id("Sacred Ash")));
    assert_eq!(search.revealed(), vec![id("Sacred Ash")]);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn dri_73_team_rockets_flaaffy_thunder_shock_flips_for_paralyzed() {
    let mut g = Position::vs(
        pmon("DRI 73", &["Lightning Energy", "Psychic Energy"]).under_card(printed("DRI 72")),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 50);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    g.act(ATTACK_0);
    g.flip(false);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn dri_75_electrike_attacks() {
    let mut g = Position::vs(
        pmon("DRI 75", &["Lightning Energy", "Psychic Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();

    let mut kick = g.fork();
    kick.act(ATTACK_0);
    assert_eq!(kick.damage(OPP), 10);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn dri_76_manectric_flash_impact_self_bench_damage_and_no_bench() {
    // With a Benched ally (even one weak to Lightning): deals 120 to opp Active and flat 40 to own Bench.
    let mut board = empty_board();
    board[0] = pmon("DRI 76", &["Lightning Energy", "Psychic Energy"]).under_card(printed("DRI 75"));
    board[OWN_BENCH] = pmon("DLR 25", &[]); // Mantine: weak Lightning, takes flat 40 on Bench
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();

    let mut zap = g.fork();
    zap.act(ATTACK_0);
    assert_eq!(zap.damage(OPP), 30);
    assert_eq!(zap.damage(OWN_BENCH), 0);

    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.damage(OWN_BENCH), 40);

    // Without a Bench: Flash Impact deals 120 cleanly with no slot prompt.
    let mut solo = Position::vs(
        pmon("DRI 76", &["Lightning Energy", "Psychic Energy"]).under_card(printed("DRI 75")),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    solo.act(ATTACK_1);
    assert_eq!(solo.damage(OPP), 120);
}

#[test]
fn dri_79_team_rockets_drowzee_hypnotic_ray_sleeps_active() {
    let mut g = Position::vs(
        pmon("DRI 79", &["Psychic Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(g.conditions(OPP) & COND_ASLEEP, 0);
}

#[test]
fn dri_83_stevens_baltoy_summoning_sign_and_psychic_sphere() {
    let mut board = empty_board();
    board[0] = pmon("DRI 83", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![printed("DRI 86"), printed("DRI 83"), printed("DLR 9")];
    let mut g = pos.game();

    let mut summon = g.fork();
    summon.act(ATTACK_0);
    assert_eq!(
        summon.choices(),
        sorted(vec![pid("DRI", "83"), pid("DRI", "86")])
    );
    summon.act(choose_def(pid("DRI", "86")));
    summon.act(choose_def(pid("DRI", "83")));
    summon.settle();
    assert_eq!(summon.slot_def(OWN_BENCH), Some(pid("DRI", "86")));
    assert_eq!(summon.slot_def(OWN_BENCH + 1), Some(pid("DRI", "83")));

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn dri_84_stevens_claydol_eerie_light_and_clay_blast() {
    let mut g = Position::vs(
        pmon("DRI 84", &["Psychic Energy", "Psychic Energy", "Water Energy"]).under_card(printed("DRI 83")),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
    )
    .game();

    let mut light = g.fork();
    light.act(ATTACK_0);
    assert_eq!(light.damage(OPP), 20);
    assert_ne!(light.conditions(OPP) & COND_CONFUSED, 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 220);
    assert_eq!(g.energy(0), vec![]);
}

#[test]
fn dri_86_stevens_carbink_stone_palace_bench_only_and_non_stacking() {
    // Two Benched Steven's Carbinks still reduce incoming damage to a Steven's Active by 30 (not 60).
    let mut survive = empty_board();
    survive[0] = pmon("DLR 9", &["Grass Energy", "Grass Energy", "Psychic Energy"]); // Virizion: 110 dmg attack
    survive[OPP] = pmon("DRI 84", &[]).under_card(printed("DRI 83")); // 120 HP Steven's Claydol, neutral to Grass
    survive[OPP_BENCH] = pmon("DRI 86", &[]);
    survive[OPP_BENCH + 1] = pmon("DRI 86", &[]);
    let mut sg = Position::on(survive).game();
    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 80); // 110 - 30 (non-stacking)

    // When Steven's Carbink itself is Active (none on Bench), Stone Palace does NOT apply.
    let mut active_only = Position::vs(
        pmon("DLR 9", &["Grass Energy", "Grass Energy", "Psychic Energy"]),
        pmon("DRI 86", &[]), // 80 HP
    )
    .game();
    active_only.act(ATTACK_1);
    assert!(active_only.slot_def(OPP).is_none()); // KO'd by full 110 damage

    // Non-Steven's Pokémon do NOT receive the reduction.
    let mut non_steven = empty_board();
    non_steven[0] = pmon("DLR 9", &["Grass Energy", "Grass Energy", "Psychic Energy"]);
    non_steven[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]); // neutral to Grass
    non_steven[OPP_BENCH] = pmon("DRI 86", &[]);
    let mut nsg = Position::on(non_steven).game();
    nsg.act(ATTACK_1);
    assert_eq!(nsg.damage(OPP), 110);
}

#[test]
fn dri_90_mankey_wild_kick_coin_flip() {
    let mut g = Position::vs(
        pmon("DRI 90", &["Fighting Energy"]),
        pmon("DLR 11", &[]).under(&["Wimpod"]),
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
fn dri_91_primeape_drag_off_switches_and_handles_empty_bench_and_shields() {
    // Normal Drag Off: switches chosen opp Bench to Active and deals 30 to the new Active.
    let mut board = empty_board();
    board[0] = pmon("DRI 91", &["Fighting Energy"]).under_card(printed("DRI 90"));
    board[OPP] = pmon("DLR 9", &[]);
    board[OPP_BENCH] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DLR", "11")));
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("DLR", "9")));

    // Empty opp Bench: does nothing (0 damage).
    let mut empty = Position::vs(
        pmon("DRI 91", &["Fighting Energy"]).under_card(printed("DRI 90")),
        pmon("DLR 9", &[]),
    )
    .game();
    empty.act(ATTACK_0);
    assert_eq!(empty.damage(OPP), 0);

    // Shielded opp Active (Team Rocket's Articuno protects Basic Team Rocket's Active from attack effects):
    // switch fails and no 30 damage is dealt.
    let mut shielded = empty_board();
    shielded[0] = pmon("DRI 91", &["Fighting Energy"]).under_card(printed("DRI 90"));
    shielded[OPP] = pmon("DRI 51", &[]); // Team Rocket's Articuno
    shielded[OPP_BENCH] = pmon("DLR 9", &[]);
    let mut shg = Position::on(shielded).game();
    shg.act(ATTACK_0);
    assert_eq!(shg.slot_def(OPP), Some(pid("DRI", "51")));
    assert_eq!(shg.damage(OPP), 0);
}

#[test]
fn dri_92_annihilape_lose_cool_and_impact_blow_lock() {
    // 1 damage counter (10 dmg): Lose Cool inactive -> 160 damage.
    let mut low_board = empty_board();
    low_board[0] = pmon("DRI 92", &["Fighting Energy", "Fighting Energy"])
        .under_printings(["DRI 91", "DRI 90"])
        .dmg(10);
    low_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut lg = Position::on(low_board).game();
    lg.act(ATTACK_0);
    assert_eq!(lg.damage(OPP), 160);

    // 2 damage counters (20 dmg): Lose Cool active -> 160 + 120 = 280 damage, and Impact Blow locked next own turn.
    let mut board = empty_board();
    board[0] = pmon("DRI 92", &["Fighting Energy", "Fighting Energy"])
        .under_printings(["DRI 91", "DRI 90"])
        .dmg(20);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 280);
    // Pass opponent's turn to reach actor's next turn.
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn dri_93_ethans_sudowoodo_impound_and_try_to_imitate() {
    // Impound deals 20 and locks the opposing Active from retreating during P1's next turn.
    let mut board = empty_board();
    board[0] = pmon("DRI 93", &["Fighting Energy", "Psychic Energy"]);
    board[OPP] = pmon("DRI 97", &["Fighting Energy", "Fighting Energy", "Fighting Energy"]); // Nosepass 80 HP, retreat 3
    board[OPP_BENCH] = pmon("DRI 97", &[]);
    let mut g = Position::on(board).game();

    let mut impound = g.fork();
    impound.act(ATTACK_0);
    assert_eq!(impound.damage(OPP), 20);
    impound.settle(); // enter P1's turn
    assert!(!impound.legal(Action::Retreat { bench_slot: OPP_BENCH as u8 }));

    // Try to Imitate: tails does nothing; heads lets actor pick an attack from opp Active.
    let mut tails = g.fork();
    tails.act(ATTACK_1);
    tails.chance(TAILS);
    assert_eq!(tails.damage(OPP), 0);

    g.act(ATTACK_1);
    g.chance(HEADS);
    g.act(count(0)); // copy Headbutt (20) from Nosepass
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn dri_94_team_rockets_larvitar_mountain_munch_mills_one() {
    let mut board = empty_board();
    board[0] = pmon("DRI 94", &["Psychic Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut pos = Position::on(board);
    pos.deck[1] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    let opp_deck_before = g.opp_view().own_deck_len;

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before - 1 - 1); // 1 milled + 1 P1 turn-start draw
    assert!(g.opp_view().own_discard.contains(&id("Fire Energy")));
}

#[test]
fn dri_95_team_rockets_pupitar_explosive_ascension_deals_30_and_skips_on_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("DRI 95", &["Psychic Energy"]).under_card(printed("DRI 94"));
    board[OPP] = pmon("DRI 97", &[]);
    let mut pos = Position::on(board);
    pos.pad = Pad::Discard;
    pos.deck[0] = vec![];
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.settle(), 0);
    assert_eq!(g.slot_def(0), Some(pid("DRI", "95")));
}

#[test]
fn dri_97_nosepass_attacks() {
    let mut board = empty_board();
    board[0] = pmon("DRI 97", &["Fighting Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DRI 101", &[]); // 230 HP, neutral to Fighting
    let mut g = Position::on(board).game();

    let mut headbutt = g.fork();
    headbutt.act(ATTACK_0);
    assert_eq!(headbutt.damage(OPP), 20);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn dri_98_probopass_mountain_drop_bonus_with_stadium() {
    let make = |with_stadium: bool| {
        let mut board = empty_board();
        board[0] = pmon("DRI 98", &["Fighting Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DRI 97"));
        board[OPP] = pmon("DRI 101", &[]);
        let mut pos = Position::on(board);
        if with_stadium {
            pos.stadium = Some((printed("DRI 169"), Seat::P0)); // Spikemuth Gym
        }
        pos.game()
    };

    let mut no_stad = make(false);
    let mut power_gem = no_stad.fork();
    power_gem.act(ATTACK_0);
    assert_eq!(power_gem.damage(OPP), 40);
    no_stad.act(ATTACK_1);
    assert_eq!(no_stad.damage(OPP), 70);

    let mut with_stad = make(true);
    with_stad.act(ATTACK_1);
    assert_eq!(with_stad.damage(OPP), 140);
}

#[test]
fn dri_99_meditite_steady_punch_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("DRI 99", &["Fighting Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.chance(HEADS);
    assert_eq!(heads.damage(OPP), 30);

    g.act(ATTACK_0);
    g.chance(TAILS);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn dri_101_regirock_ex_regi_charge_and_giant_rock_vs_stage2() {
    // Regi Charge attaches 0..=2 Basic Fighting Energy from discard; skips cleanly when none exist.
    let mut board = empty_board();
    board[0] = pmon("DRI 101", &["Psychic Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Fighting Energy", "Fighting Energy", "Fire Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Fighting Energy")]);
    g.act(choose_def(id("Fighting Energy")));
    g.act(choose_def(id("Fighting Energy")));
    assert_eq!(g.energy(0).iter().filter(|&&e| e == id("Fighting Energy")).count(), 2);

    // No Basic Fighting Energy in discard -> no prompt.
    let mut empty_disc = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DRI 101", &["Psychic Energy"]);
        b[OPP] = pmon("DRI 97", &[]);
        b
    });
    empty_disc.discard[0] = cards(&["Fire Energy"]);
    let mut eg = empty_disc.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.energy(0), vec![id("Psychic Energy")]);

    // Giant Rock: 140 base, 280 vs Stage 2 (Cynthia's Garchomp ex DRI 104, 330 HP, weak Grass).
    let mut base_b = empty_board();
    base_b[0] = pmon("DRI 101", &["Fighting Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    base_b[OPP] = pmon("DRI 39", &[]); // Ethan's Ho-Oh ex (Basic, 230 HP, neutral to Fighting)
    let mut bg = Position::on(base_b).game();
    bg.act(ATTACK_1);
    assert_eq!(bg.damage(OPP), 140);

    let mut st2_b = empty_board();
    st2_b[0] = pmon("DRI 101", &["Fighting Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    st2_b[OPP] = pmon("DRI 104", &[]).under(&["Cynthia's Gible", "Cynthia's Gabite"]);
    let mut sg = Position::on(st2_b).game();
    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 280);
}

#[test]
fn dri_105_hippopotas_push_down_deals_10_and_opp_switches() {
    let mut board = empty_board();
    board[0] = pmon("DRI 105", &["Fighting Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    board[OPP_BENCH] = pmon("DRI 101", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("DRI", "101")));
    assert_eq!(g.slot_def(OPP_BENCH), Some(pid("DRI", "97")));
    assert_eq!(g.damage(OPP_BENCH), 10);
}

#[test]
fn dri_107_mudbray_running_charge_flips_until_tails() {
    let mut board = empty_board();
    board[0] = pmon("DRI 107", &["Fighting Energy", "Psychic Energy"]);
    board[OPP] = pmon("DRI 101", &[]);
    let mut g = Position::on(board).game();

    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.chance(TAILS);
    assert_eq!(zero.damage(OPP), 0);

    g.act(ATTACK_0);
    g.chance(HEADS);
    g.chance(HEADS);
    g.chance(HEADS);
    g.chance(TAILS);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn dri_108_mudsdale_mud_coat_reduces_damage_by_30_and_heavy_impact() {
    // Mud Coat reduces incoming attack damage by 30 after W/R.
    let mut board = empty_board();
    board[0] = pmon("DRI 97", &["Fighting Energy", "Psychic Energy", "Psychic Energy"]); // Rock Throw 40
    board[OPP] = pmon("DRI 108", &[]).under_card(printed("DRI 107"));
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);

    // Heavy Impact deals 130.
    let mut atk_b = empty_board();
    atk_b[0] = pmon("DRI 108", &["Fighting Energy", "Fighting Energy", "Psychic Energy"])
        .under_card(printed("DRI 107"));
    atk_b[OPP] = pmon("DRI 101", &[]);
    let mut ag = Position::on(atk_b).game();
    ag.act(ATTACK_0);
    assert_eq!(ag.damage(OPP), 130);
}

#[test]
fn dri_111_cornerstone_mask_ogerpon_rock_kagura_and_mountain_ramming() {
    let mut board = empty_board();
    board[0] = pmon("DRI 111", &["Fighting Energy", "Fighting Energy", "Psychic Energy"]);
    board[OWN_BENCH] = pmon("DRI 97", &[]);
    board[OPP] = pmon("DRI 101", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fighting Energy"]);
    pos.deck[1] = cards(&["Water Energy"]);
    let mut g = pos.game();

    let mut kagura = g.fork();
    kagura.act(ATTACK_0);
    kagura.act(choose_def(id("Fighting Energy")));
    kagura.act(target(OWN_BENCH));
    kagura.settle();
    assert_eq!(kagura.energy(OWN_BENCH), vec![id("Fighting Energy")]);

    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before - 1 - 1); // 1 milled + 1 P1 turn-start draw
    assert!(g.opp_view().own_discard.contains(&id("Water Energy")));
}

#[test]
fn dri_112_team_rockets_ekans_drag_down_and_gnaw() {
    let mut board = empty_board();
    board[0] = pmon("DRI 112", &["Darkness Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.chance(HEADS);
    assert_ne!(heads.conditions(OPP) & COND_PARALYZED, 0);

    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.chance(TAILS);
    assert_eq!(tails.conditions(OPP) & COND_PARALYZED, 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn dri_114_team_rockets_nidoran_f_surprise_attack() {
    let mut board = empty_board();
    board[0] = pmon("DRI 114", &["Darkness Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut g = Position::on(board).game();

    let mut heads = g.fork();
    heads.act(ATTACK_0);
    heads.chance(HEADS);
    assert_eq!(heads.damage(OPP), 30);

    g.act(ATTACK_0);
    g.chance(TAILS);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn dri_117_team_rockets_nidoran_m_attacks() {
    let mut board = empty_board();
    board[0] = pmon("DRI 117", &["Darkness Energy", "Psychic Energy"]);
    board[OPP] = pmon("DRI 97", &[]);
    let mut g = Position::on(board).game();

    let mut pierce = g.fork();
    pierce.act(ATTACK_0);
    assert_eq!(pierce.damage(OPP), 10);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn dri_118_nidorino_horn_rend_checks_opp_damage() {
    let dark = ["Darkness Energy", "Darkness Energy", "Darkness Energy"];
    let mut clean = Position::vs(
        pmon("DRI 118", &dark).under_card(printed("DRI 117")),
        pmon("DRI 101", &[]), // 230 HP, neutral to Darkness
    )
    .game();
    clean.act(ATTACK_1);
    assert_eq!(clean.damage(OPP), 60);

    let mut hurt = Position::vs(
        pmon("DRI 118", &dark).under_card(printed("DRI 117")),
        pmon("DRI 101", &[]).dmg(10),
    )
    .game();
    hurt.act(ATTACK_1);
    assert_eq!(hurt.damage(OPP), 130); // 10 + 120
}

#[test]
fn dri_120_zubat_poison_spray_applies_poison_without_damage() {
    let mut g = Position::vs(
        pmon("DRI 120", &["Darkness Energy"]),
        pmon("DRI 141", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10); // 0 attack dmg + 10 Poison Checkup
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn dri_121_golbat_sneaky_bite_and_confuse_ray() {
    let mut board = empty_board();
    board[0] = pmon("DRI 120", &["Darkness Energy"]);
    board[OPP] = pmon("DRI 141", &[]);
    board[OPP_BENCH] = pmon("DRI 143", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("DRI 121")];
    let mut g = pos.game();

    // Optional OnEvolveFromHand places 2 counters on chosen opponent slot (including Bench).
    g.act(Action::Evolve {
        def_id: pid("DRI", "121"),
        slot: 0,
    });
    g.act(Action::ChooseCount { count: 1 });
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 20);

    // Confuse Ray deals 30 and Confuses Active.
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn dri_130_131_marnie_purrloin_and_liepard_bonus_vs_ex() {
    let mut p_vs_reg = Position::vs(
        pmon("DRI 130", &["Darkness Energy"]),
        pmon("DRI 141", &[]),
    )
    .game();
    p_vs_reg.act(ATTACK_0);
    assert_eq!(p_vs_reg.damage(OPP), 20);

    let mut p_vs_ex = Position::vs(
        pmon("DRI 130", &["Darkness Energy"]),
        pmon("DRI 139", &[]).under_card(printed("DRI 138")),
    )
    .game();
    p_vs_ex.act(ATTACK_0);
    assert_eq!(p_vs_ex.damage(OPP), 60);

    let d2 = ["Darkness Energy", "Darkness Energy"];
    let mut l_vs_reg = Position::vs(
        pmon("DRI 131", &d2).under_card(printed("DRI 130")),
        pmon("DRI 141", &[]),
    )
    .game();
    l_vs_reg.act(ATTACK_0);
    assert_eq!(l_vs_reg.damage(OPP), 70);

    let mut l_vs_ex = Position::vs(
        pmon("DRI 131", &d2).under_card(printed("DRI 130")),
        pmon("DRI 139", &[]).under_card(printed("DRI 138")),
    )
    .game();
    l_vs_ex.act(ATTACK_0);
    assert_eq!(l_vs_ex.damage(OPP), 140);
}

#[test]
fn dri_132_scraggy_crunch_discards_opp_energy() {
    let mut g = Position::vs(
        pmon("DRI 132", &["Darkness Energy", "Darkness Energy", "Darkness Energy"]),
        pmon("DRI 141", &["Metal Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert!(g.energy(OPP).is_empty());
}

#[test]
fn dri_133_scrafty_wild_tackle_recoils() {
    let mut g = Position::vs(
        pmon("DRI 133", &["Darkness Energy", "Darkness Energy", "Darkness Energy"])
            .under_card(printed("DRI 132")),
        pmon("DRI 139", &[]).under_card(printed("DRI 138")),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn dri_137_morpeko_spiky_wheel_scales_with_dark_energy() {
    let mut g_none = Position::vs(
        pmon("DRI 137", &["Metal Energy", "Metal Energy", "Metal Energy"]),
        pmon("DRI 141", &[]),
    )
    .game();
    g_none.act(ATTACK_0);
    assert_eq!(g_none.damage(OPP), 20);

    let mut g_two = Position::vs(
        pmon("DRI 137", &["Darkness Energy", "Darkness Energy", "Metal Energy"]),
        pmon("DRI 141", &[]),
    )
    .game();
    g_two.act(ATTACK_0);
    assert_eq!(g_two.damage(OPP), 100); // 20 + 2 * 40
}

#[test]
fn dri_138_139_arven_maschiff_and_mabosstiff_ex() {
    let mut clean = Position::vs(
        pmon("DRI 139", &["Psychic Energy"]).under_card(printed("DRI 138")),
        pmon("DRI 101", &[]), // 230 HP, neutral to Darkness
    )
    .game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 150);

    let mut hurt = Position::vs(
        pmon("DRI 139", &["Psychic Energy"])
            .under_card(printed("DRI 138"))
            .dmg(10),
        pmon("DRI 101", &[]),
    )
    .game();
    hurt.act(ATTACK_0);
    assert_eq!(hurt.damage(OPP), 30);

    // Boss Headbutt locks only that attack slot on the owner's next turn.
    let mut lock_g = Position::vs(
        pmon("DRI 139", &["Psychic Energy", "Psychic Energy", "Psychic Energy"])
            .under_card(printed("DRI 138")),
        pmon("DRI 139", &[]).under_card(printed("DRI 138")),
    )
    .game();
    lock_g.act(ATTACK_1);
    assert_eq!(lock_g.damage(OPP), 210);
    lock_g.act_p1(Action::EndTurn);
    assert!(lock_g.legal(ATTACK_0));
    assert!(!lock_g.legal(ATTACK_1));
    assert_eq!(
        resolve_printing(&PrintingId::new("DRI", "218")),
        resolve_printing(&PrintingId::new("DRI", "139"))
    );
    assert_eq!(
        resolve_printing(&PrintingId::new("DRI", "235")),
        resolve_printing(&PrintingId::new("DRI", "139"))
    );
}

#[test]
fn dri_140_forretress_iron_shake_up_and_hurricane_of_needles() {
    // Iron Shake-Up optional skip still deals 20.
    let mut board = empty_board();
    board[0] = pmon("DRI 140", &["Metal Energy", "Metal Energy"]).under_card(printed("DRI 4"));
    board[OWN_BENCH] = pmon("DRI 143", &[]);
    board[OPP] = pmon("DRI 141", &[]);
    let mut skip_g = Position::on(board).game();
    skip_g.act(ATTACK_0);
    assert_eq!(skip_g.damage(OPP), 20);
    skip_g.act(count(0)); // skip moving
    assert_eq!(skip_g.energy(0).len(), 2);
    assert!(skip_g.energy(OWN_BENCH).is_empty());

    // Moving 1 Metal Energy then Done works.
    let mut move_g = Position::on(board).game();
    move_g.act(ATTACK_0);
    move_g.act(count(1));
    move_g.act(target(0));
    move_g.act(choose("Metal Energy"));
    move_g.act(target(OWN_BENCH));
    move_g.act(Action::Done);
    assert_eq!(move_g.energy(0).len(), 1);
    assert_eq!(move_g.energy(OWN_BENCH), vec![id("Metal Energy")]);

    // Hurricane of Needles: 4 flips -> 0, 80, 160, 240, 320 (vs 340 HP Mega Golisopod ex).
    let e = ["Metal Energy", "Psychic Energy", "Psychic Energy", "Psychic Energy"];
    for (coins, expected) in [
        ([TAILS, TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, TAILS, TAILS], 80),
        ([HEADS, TAILS, HEADS, TAILS], 160),
        ([HEADS, HEADS, TAILS, HEADS], 240),
        ([HEADS, HEADS, HEADS, HEADS], 320),
    ] {
        let mut g = Position::vs(
            pmon("DRI 140", &e).under_card(printed("DRI 4")),
            pmon("DLR 11", &[]).under(&["Wimpod"]),
        )
        .game();
        g.act(ATTACK_1);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn dri_141_skarmory_roost_heals_and_blocks_retreat() {
    let mut board = empty_board();
    board[0] = pmon("DRI 141", &["Metal Energy"]).dmg(60);
    board[OWN_BENCH] = pmon("DRI 143", &[]);
    board[OPP] = pmon("DRI 143", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 10);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(retreat(OWN_BENCH)));
}

#[test]
fn dri_142_stevens_skarmory_sonic_double_targets_two_distinct_opp_slots() {
    let mut board = empty_board();
    board[0] = pmon("DRI 142", &["Metal Energy", "Metal Energy", "Psychic Energy"]);
    board[OPP] = pmon("DRI 143", &[]);
    board[OPP_BENCH] = pmon("DRI 143", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP));
    assert_eq!(g.slot_choices(), vec![OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(OPP_BENCH), 50);

    // Single opponent creature caps picks to 1.
    let mut solo = Position::vs(
        pmon("DRI 142", &["Metal Energy", "Metal Energy", "Psychic Energy"]),
        pmon("DRI 143", &[]),
    )
    .game();
    solo.act(ATTACK_1);
    solo.act(target(OPP));
    assert_eq!(solo.damage(OPP), 50);
}

#[test]
fn dri_144_stevens_metang_metal_slash_locks_attack() {
    let mut g = Position::vs(
        pmon("DRI 144", &["Metal Energy", "Psychic Energy"]).under_card(printed("DRI 143")),
        pmon("DRI 139", &[]).under_card(printed("DRI 138")),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
}

// Uses `crate::test_harness::*`. All test names are prefixed with `dri_<num>_`.

#[test]
fn dri_147_team_rockets_rattata_dangerous_incisors_poisons() {
    let mut board = empty_board();
    board[0] = pmon("DRI 147", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20); // 10 attack dmg + 10 Poison Checkup
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn dri_148_team_rockets_raticate_always_flips_two_and_recoils_only_on_double_tails() {
    let mut board = empty_board();
    board[0] = pmon("DRI 148", &["Psychic Energy"]).under_card(printed("DRI 147"));
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let base = Position::on(board).game();

    for coins in [&[HEADS, HEADS][..], &[HEADS, TAILS][..], &[TAILS, HEADS][..]] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(coins);
        assert_eq!(g.damage(OPP), 90);
        assert_eq!(g.damage(0), 0);
    }

    let mut tt = base.fork();
    tt.act(ATTACK_0);
    tt.resolve(&[TAILS, TAILS]);
    assert_eq!(tt.damage(OPP), 90);
    assert_eq!(tt.slot_def(0), None);
}

#[test]
fn dri_151_kangaskhan_gentle_slap_and_dizzy_punch() {
    let mut board = empty_board();
    board[0] = pmon("DRI 151", &["Psychic Energy", "Psychic Energy", "Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let base = Position::on(board).game();

    let mut slap = base.fork();
    slap.act(ATTACK_0);
    assert_eq!(slap.damage(OPP), 50);

    for (coins, expected) in [
        (&[HEADS, HEADS][..], 180),
        (&[HEADS, TAILS][..], 90),
        (&[TAILS, HEADS][..], 90),
        (&[TAILS, TAILS][..], 0),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_1);
        g.resolve(coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn dri_152_tauros_clean_hit_bonus_vs_evolution() {
    let mut basic_board = empty_board();
    basic_board[0] = pmon("DRI 152", &["Psychic Energy", "Psychic Energy"]);
    basic_board[OPP] = pmon("DLR 9", &[]);
    let mut g_basic = Position::on(basic_board).game();
    let mut horn = g_basic.fork();
    horn.act(ATTACK_0);
    assert_eq!(horn.damage(OPP), 30);
    g_basic.act(ATTACK_1);
    assert_eq!(g_basic.damage(OPP), 50);

    let mut evo_board = empty_board();
    evo_board[0] = pmon("DRI 152", &["Psychic Energy", "Psychic Energy"]);
    evo_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut g_evo = Position::on(evo_board).game();
    g_evo.act(ATTACK_1);
    assert_eq!(g_evo.damage(OPP), 100);
}

#[test]
fn dri_155_team_rockets_porygon_z_reconstitute_and_r_command() {
    let mut board = empty_board();
    board[0] = pmon("DRI 155", &["Psychic Energy", "Psychic Energy"])
        .under(&["Team Rocket's Porygon2", "Team Rocket's Porygon"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pos = Position::on(board);
    pos.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    pos.deck[0] = cards(&["Grass Energy"]);
    pos.discard[0] = vec![
        printed("DRI 170"), // Team Rocket's Archer (Supporter)
        printed("DRI 171"), // Team Rocket's Ariana (Supporter)
        printed("DRI 178"), // Team Rocket's Transceiver (Item — excluded)
        printed("DLR 92"),  // Emcee's Hype (non-TR Supporter — excluded)
    ];
    let mut g = pos.game();

    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.hand(), ids(&["Grass Energy"]));
    assert!(!g.legal(ability(0)));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    // Fewer than 2 discardable hand cards blocks Reconstitute.
    let mut short_hand = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DRI 155", &[]).under(&["Team Rocket's Porygon2", "Team Rocket's Porygon"]);
        b[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
        b
    });
    short_hand.hand[0] = cards(&["Fire Energy"]);
    short_hand.deck[0] = cards(&["Grass Energy"]);
    assert!(!short_hand.game().legal(ability(0)));

    // Empty deck blocks Reconstitute.
    let mut empty_deck = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DRI 155", &[]).under(&["Team Rocket's Porygon2", "Team Rocket's Porygon"]);
        b[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
        b
    });
    empty_deck.pad = Pad::Discard;
    empty_deck.hand[0] = cards(&["Fire Energy", "Water Energy"]);
    empty_deck.deck[0] = vec![];
    assert!(!empty_deck.game().legal(ability(0)));
}

#[test]
fn dri_156_taillow_and_dri_157_swellow() {
    let mut t_board = empty_board();
    t_board[0] = pmon("DRI 156", &["Psychic Energy"]);
    t_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut tg = Position::on(t_board).game();
    tg.act(ATTACK_0);
    assert_eq!(tg.damage(OPP), 20);

    let mut s_board = empty_board();
    s_board[0] = pmon("DRI 157", &["Psychic Energy", "Psychic Energy"]).under_card(printed("DRI 156"));
    s_board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    let mut pos = Position::on(s_board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy", "Grass Energy"]);
    let mut sg = pos.game();

    let mut draw = sg.fork();
    draw.act(ATTACK_0);
    assert_eq!(draw.hand().len(), 3);

    sg.act(ATTACK_1);
    assert_eq!(sg.damage(OPP), 70);
}

#[test]
fn dri_160_squawkabilly_push_down_optional_opp_chosen_switch() {
    let mut board = empty_board();
    board[0] = pmon("DRI 160", &["Psychic Energy"]);
    board[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    board[OPP_BENCH + 1] = pmon("DLR 15", &[]);
    let base = Position::on(board).game();

    let mut declined = base.fork();
    declined.act(ATTACK_0);
    assert_eq!(declined.damage(OPP), 20);
    assert_eq!(declined.legal_actions(), vec![count(0), count(1)]);
    declined.act(count(0));
    assert_eq!(declined.slot_def(OPP), Some(pid("DLR", "11")));

    let mut accepted = base.fork();
    accepted.act(ATTACK_0);
    accepted.act(count(1));
    assert_eq!(accepted.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    accepted.act_p1(target(OPP_BENCH + 1));
    assert_eq!(accepted.slot_def(OPP), Some(pid("DLR", "15")));
    assert_eq!(accepted.damage(OPP_BENCH + 1), 20);

    // No Bench: skips optional switch prompt completely.
    let mut solo = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DRI 160", &["Psychic Energy"]);
        b[OPP] = pmon("DLR 11", &[]).under(&["Wimpod"]);
        b
    })
    .game();
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 20);
    assert_eq!(solo.view().phase, Phase::Main);
}

#[test]
fn dri_175_team_rockets_great_ball_searches_by_coin_and_checks_empty_deck() {
    let mut board = empty_board();
    board[0] = pmon("DLR 9", &[]);
    board[OPP] = pmon("DLR 15", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("DRI 175")];
    pos.deck[0] = vec![printed("DRI 147"), printed("DRI 148")];
    let base = pos.game();

    let mut heads = base.fork();
    heads.act(play_card(printed("DRI 175")));
    heads.flip(true);
    assert_eq!(heads.choices(), vec![pid("DRI", "148")]);
    heads.act(choose_def(pid("DRI", "148")));
    assert_eq!(heads.revealed(), vec![pid("DRI", "148")]);
    assert!(heads.hand().contains(&pid("DRI", "148")));
    assert_eq!(heads.settle(), 1);

    let mut tails = base.fork();
    tails.act(play_card(printed("DRI 175")));
    tails.flip(false);
    assert_eq!(tails.choices(), vec![pid("DRI", "147")]);
    tails.act(choose_def(pid("DRI", "147")));
    assert_eq!(tails.revealed(), vec![pid("DRI", "147")]);
    assert!(tails.hand().contains(&pid("DRI", "147")));
    assert_eq!(tails.settle(), 1);

    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("DLR 9", &[]);
        b[OPP] = pmon("DLR 15", &[]);
        b
    });
    empty.pad = Pad::Discard;
    empty.hand[0] = vec![printed("DRI 175")];
    empty.deck[0] = vec![];
    assert!(!empty.game().legal(play_card(printed("DRI 175"))));
}

#[test]
fn dri_179_team_rockets_venture_bomb_heads_opp_tails_self() {
    let mut board = empty_board();
    board[0] = pmon("DLR 9", &[]);
    board[OPP] = pmon("DLR 15", &[]);
    board[OPP_BENCH] = pmon("DLR 9", &[]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("DRI 179")];
    let base = pos.game();

    let mut heads = base.fork();
    heads.act(play_card(printed("DRI 179")));
    heads.flip(true);
    assert_eq!(heads.slot_choices(), vec![OPP, OPP_BENCH]);
    heads.act(target(OPP_BENCH));
    assert_eq!(heads.damage(OPP_BENCH), 20);
    assert_eq!(heads.damage(0), 0);

    let mut tails = base.fork();
    tails.act(play_card(printed("DRI 179")));
    tails.flip(false);
    assert_eq!(tails.damage(0), 20);
    assert_eq!(tails.damage(OPP), 0);
}
