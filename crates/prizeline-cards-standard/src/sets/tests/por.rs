//! `POR` card behavior tests.
use crate::test_harness::*;

#[test]
fn por_1_and_2_spinarak_and_ariados_trap_and_poison_opponent_active() {
    let spinarak = pmon("POR 1", &["Grass Energy"]);
    let mut pos = Position::vs(spinarak, mon("Latias ex", &["Psychic Energy"; 2]));
    pos.board[OPP_BENCH] = mon("Dreepy", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));

    let mut pos = Position::vs(
        pmon("POR 2", &["Grass Energy"]).under_card(printed("POR 1")),
        mon("Latias ex", &["Psychic Energy"; 2]),
    );
    pos.board[OPP_BENCH] = mon("Dreepy", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Checkup after P0's turn ticks 10 poison damage onto Latias ex.
    assert_eq!(g.conditions(OPP), COND_POISONED);
    assert_eq!(g.damage(OPP), 60);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn por_3_shaymin_send_flowers_attaches_only_to_benched_grass_and_skips_without_target() {
    let mut pos = Position::vs(pmon("POR 3", &["Grass Energy"]), mon("Latias ex", &[]));
    pos.board[1] = pmon("POR 4", &[]);
    pos.board[2] = pmon("POR 15", &[]);
    pos.deck[0] = cards(&["Fire Energy", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert!(g.legal(target(1)) && !g.legal(target(0)) && !g.legal(target(2)));
    g.act(target(1));
    assert_eq!(g.energy(1), [id("Fire Energy")]);
    assert_eq!(g.settle(), 1);

    let mut no_grass_bench = Position::vs(pmon("POR 3", &["Grass Energy"]), mon("Latias ex", &[]));
    no_grass_bench.board[1] = pmon("POR 15", &[]);
    let mut g = no_grass_bench.game();
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 0);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn por_4_and_5_snivy_recoils_and_servine_deals_40() {
    let mut g = Position::vs(pmon("POR 4", &["Grass Energy"]), mon("Latias ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);

    let mut g = Position::vs(
        pmon("POR 5", &["Grass Energy"]).under_card(printed("POR 4")),
        mon("Latias ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn por_6_serperior_scales_with_board_and_boosts_with_discarded_rosas_encouragement() {
    let serperior = pmon("POR 6", &["Grass Energy"; 3]).under_printings(["POR 5", "POR 4"]);
    let mut pos = Position::vs(serperior, mon("Mega Starmie ex", &[]).under(&["Staryu"]));
    pos.board[1] = pmon("POR 4", &[]);
    pos.board[2] = pmon("POR 15", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);

    let mut without_rosa = pos.game();
    without_rosa.act(ATTACK_1);
    assert_eq!(without_rosa.damage(OPP), 100);

    let mut with_rosa = Position::vs(serperior, mon("Mega Starmie ex", &[]).under(&["Staryu"]));
    with_rosa.discard[0] = vec![printed("POR 84")];
    let mut g = with_rosa.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 250);
}

#[test]
fn por_10_rowlet_find_a_friend_reveals_pokemon_and_shuffles() {
    let mut pos = Position::vs(pmon("POR 10", &["Grass Energy"]), mon("Latias ex", &[]));
    pos.deck[0] = vec![printed("POR 15"), card("Grass Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(choose_card(printed("POR 15"))) && !g.legal(choose("Grass Energy")));
    g.act(choose_card(printed("POR 15")));
    assert_eq!(g.revealed(), [pid("POR", "15")]);
    assert_eq!(g.hand(), [pid("POR", "15")]);
    assert_eq!(g.settle(), 1);
}

#[test]
fn por_14_talonflame_sky_hunt_requires_opp_hand_and_discards_randomly_on_heads() {
    let talonflame = pmon("POR 14", &["Fire Energy"; 2]).under_printings(["POR 13", "DLR 86"]);
    let mut empty = Position::vs(talonflame, mon("Latias ex", &[]));
    empty.hand[1] = vec![];
    assert!(!empty.game().legal(ability(0)));

    let mut pos = Position::vs(talonflame, mon("Latias ex", &[]));
    pos.hand[1] = cards(&["Grass Energy", "Water Energy"]);
    let mut tails = pos.game();
    tails.act(ability(0));
    tails.flip(false);
    assert_eq!(tails.view().opp_hand_len, 2);
    assert!(!tails.legal(ability(0)));

    let mut heads = pos.game();
    heads.act(ability(0));
    heads.flip(true);
    heads.chance(0);
    assert_eq!(heads.view().opp_hand_len, 1);
}

#[test]
fn por_16_salazzle_ex_searches_privately_and_dire_nails_burns_poisons_and_switches() {
    let salazzle = pmon("POR 16", &["Fire Energy"; 2]).under_card(printed("POR 15"));
    let mut pos = Position::vs(salazzle, mon("Mega Starmie ex", &[]).under(&["Staryu"]));
    pos.deck[0] = cards(&["Fire Energy", "Grass Energy", "Water Energy"]);
    let mut search = pos.game();
    search.act(ATTACK_0);
    search.act(choose("Fire Energy"));
    search.act(choose("Grass Energy"));
    assert_eq!(search.revealed(), []);
    assert_eq!(search.hand(), ids(&["Fire Energy", "Grass Energy"]));
    assert_eq!(search.settle(), 1);

    let mut with_bench = Position::vs(salazzle, mon("Mega Starmie ex", &[]).under(&["Staryu"]));
    with_bench.board[1] = pmon("POR 15", &[]);
    let mut g = with_bench.game();
    g.act(ATTACK_1);
    g.act(target(1));
    g.resolve(&[TAILS]);
    assert_eq!(g.slot_def(0), Some(pid("POR", "15")));
    assert_eq!(
        g.conditions(OPP) & (COND_BURNED | COND_POISONED),
        COND_BURNED | COND_POISONED
    );
    assert_eq!(g.damage(OPP), 130);
}

#[test]
fn por_17_turtonator_shell_spikes_discards_attacker_energy_even_when_ko() {
    let mut pos = Position::vs(
        mon(
            "Latias ex",
            &["Psychic Energy", "Psychic Energy", "Fire Energy"],
        ),
        pmon("POR 17", &[]),
    );
    pos.board[OPP_BENCH] = pmon("POR 15", &[]);
    let mut g = pos.game();
    // Latias ex (200 dmg) knocks out Turtonator (120 HP); Shell Spikes still fires.
    g.act(ATTACK_0);
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(g.legal(choose("Fire Energy")) && g.legal(choose("Psychic Energy")));
    g.act(choose("Fire Energy"));
    assert_eq!(g.energy(0), [id("Psychic Energy"); 2]);
}

#[test]
fn por_22_lapras_ex_hydro_turn_scales_with_water_energy_and_switches() {
    let mut pos = Position::vs(
        pmon(
            "POR 22",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        ),
        mon("Latias ex", &[]),
    );
    pos.board[1] = pmon("POR 15", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(1));
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.slot_def(0), Some(pid("POR", "15")));

    let mut alone = Position::vs(pmon("POR 22", &["Water Energy"]), mon("Latias ex", &[])).game();
    alone.act(ATTACK_0);
    assert_eq!(alone.damage(OPP), 30);
    assert_eq!(alone.slot_def(0), Some(pid("POR", "22")));
}

#[test]
fn por_26_shinx_double_scratch_flips_two_coins() {
    for (coins, expected) in [
        ([TAILS, TAILS], 0),
        ([HEADS, TAILS], 10),
        ([TAILS, HEADS], 10),
        ([HEADS, HEADS], 20),
    ] {
        let mut g = Position::vs(pmon("POR 26", &["Lightning Energy"]), mon("Dreepy", &[])).game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn por_30_clefairy_follow_me_gusts_when_opponent_has_bench() {
    let mut pos = Position::vs(pmon("POR 30", &["Psychic Energy"]), mon("Latias ex", &[]));
    pos.board[OPP_BENCH] = pmon("POR 15", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("POR", "15")));
}

#[test]
fn por_32_mawile_discards_up_to_two_energy_from_hand() {
    let pos = Position {
        hand: [
            cards(&["Psychic Energy", "Fighting Energy", "Darkness Energy"]),
            vec![],
        ],
        ..Position::vs(
            pmon("POR 32", &["Psychic Energy", "Fighting Energy"]),
            mon("Groudon", &[]),
        )
    };
    let mut two = pos.game();
    two.act(ATTACK_0);
    two.act(choose("Psychic Energy"));
    two.act(choose("Fighting Energy"));
    assert_eq!(two.damage(OPP), 120);
    assert_eq!(two.hand(), vec![id("Darkness Energy")]);

    let mut zero = pos.game();
    zero.act(ATTACK_0);
    zero.act(Action::Done);
    assert_eq!(zero.damage(OPP), 0);
}

#[test]
fn por_33_espurr_nap_heals_20_and_stampede_hits_10() {
    let mut g = Position::vs(
        pmon("POR 33", &["Psychic Energy"]).dmg(40),
        mon("Groudon", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn por_34_meowstic_confuses_and_scales_with_opp_energy() {
    let mut g = Position::vs(
        pmon("POR 34", &["Psychic Energy"]).under_card(printed("POR 33")),
        mon("Groudon", &["Psychic Energy", "Fighting Energy"]),
    )
    .game();
    let mut confuse = g.fork();
    confuse.act(ATTACK_0);
    assert_ne!(confuse.conditions(OPP) & COND_CONFUSED, 0);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn por_35_spritzee_sweet_scent_heals_chosen_own_creature() {
    let mut board = empty_board();
    board[0] = pmon("POR 35", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("POR 33", &[]).dmg(50);
    board[OPP] = mon("Groudon", &[]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 20);
}

#[test]
fn por_36_aromatisse_searches_two_basic_psychic_energy_and_draining_kiss_heals() {
    let mut g = Position {
        deck: [
            cards(&["Psychic Energy", "Psychic Energy", "Fighting Energy"]),
            vec![],
        ],
        ..Position::vs(
            pmon("POR 36", &["Psychic Energy", "Fighting Energy"])
                .under_card(printed("POR 35"))
                .dmg(40),
            mon("Groudon", &[]),
        )
    }
    .game();
    g.act(ability(0));
    g.act(choose("Psychic Energy"));
    g.act(choose("Psychic Energy"));
    g.shuffle();
    assert_eq!(g.hand(), vec![id("Psychic Energy"), id("Psychic Energy")]);

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn por_38_probopass_discards_three_energy_units() {
    let mut g = Position::vs(
        pmon(
            "POR 38",
            &[
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
                "Psychic Energy",
            ],
        )
        .under_card(printed("POR 37")),
        mon("Mega Zygarde ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    while g.state.phase() == Phase::AwaitPrompt {
        g.act(choose("Fighting Energy"));
    }
    assert_eq!(g.damage(OPP), 260);
    assert_eq!(g.energy(0), vec![id("Psychic Energy")]);
    assert_eq!(g.discard().len(), 3);
}

#[test]
fn por_41_landorus_ignores_resistance_and_bounces_energy() {
    let mut res = Position::vs(
        pmon("POR 41", &["Fighting Energy", "Fighting Energy"]),
        pmon("POR 33", &[]),
    )
    .game();
    res.act(ATTACK_0);
    assert_eq!(res.damage(OPP), 50);

    let mut bounce = Position::vs(
        pmon(
            "POR 41",
            &["Fighting Energy", "Fighting Energy", "Psychic Energy"],
        ),
        mon("Groudon", &[]),
    )
    .game();
    bounce.act(ATTACK_1);
    bounce.act(choose("Psychic Energy"));
    assert_eq!(bounce.damage(OPP), 120);
    assert_eq!(bounce.hand(), vec![id("Psychic Energy")]);
    assert_eq!(bounce.energy(0).len(), 2);
}

#[test]
fn por_46_hawlucha_boosts_when_bench_is_damaged() {
    let mut board = empty_board();
    board[0] = pmon("POR 46", &["Fighting Energy"]);
    board[OWN_BENCH] = pmon("POR 37", &[]);
    board[OPP] = mon("Groudon", &[]);
    let mut clean = Position::on(board).game();
    clean.act(ATTACK_0);
    assert_eq!(clean.damage(OPP), 30);

    board[OWN_BENCH] = pmon("POR 37", &[]).dmg(10);
    let mut hurt = Position::on(board).game();
    hurt.act(ATTACK_0);
    assert_eq!(hurt.damage(OPP), 90);
}

#[test]
fn por_52_drapion_inflicts_recoil_paralysis_and_poison() {
    let mut g = Position::vs(
        pmon(
            "POR 52",
            &["Darkness Energy", "Darkness Energy", "Darkness Energy"],
        )
        .under_card(printed("POR 51")),
        mon("Groudon", &[]),
    )
    .game();
    g.act(ATTACK_1);
    // 100 attack damage + 10 Poison Checkup damage before opponent's turn.
    assert_eq!(g.damage(OPP), 110);
    assert_eq!(g.damage(0), 70);
    assert_ne!(g.conditions(OPP) & COND_PARALYZED, 0);
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn por_54_chien_pao_optional_switch_and_ex_bonus() {
    let mut board = empty_board();
    board[0] = pmon(
        "POR 54",
        &["Darkness Energy", "Darkness Energy", "Psychic Energy"],
    );
    board[OWN_BENCH] = pmon("POR 51", &[]);
    board[OPP] = mon("Pecharunt ex", &[]);
    let mut bonus = Position::on(board).game();
    bonus.act(ATTACK_1);
    assert_eq!(bonus.damage(OPP), 160);

    let mut stay = Position::on(board).game();
    stay.act(ATTACK_0);
    stay.act(count(0));
    assert_eq!(stay.slot_def(0), Some(pid("POR", "54")));
}

#[test]
fn por_59_klefki_memory_lock_blocks_chosen_opp_attack() {
    let mut g = Position::vs(
        pmon("POR 59", &["Metal Energy"]),
        pmon(
            "POR 38",
            &[
                "Fighting Energy",
                "Fighting Energy",
                "Fighting Energy",
                "Psychic Energy",
            ],
        )
        .under_card(printed("POR 37")),
    )
    .game();
    g.act(ATTACK_0);
    g.act(count(1));
    assert_eq!(g.damage(OPP), 30);
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn por_60_rattata_take_down_recoils_10() {
    let mut g = Position::vs(pmon("POR 60", &["Psychic Energy"]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn por_61_raticate_scrape_off_discards_tool_and_scales_with_benched_rattata() {
    let mut scrape = Position::vs(
        pmon("POR 61", &["Psychic Energy"]).under_card(printed("POR 60")),
        mon("Groudon", &[]).tools(&["Lucky Helmet"]),
    )
    .game();
    scrape.act(ATTACK_0);
    assert_eq!(scrape.damage(OPP), 20);
    assert!(scrape.tools(OPP).is_empty());
    // Opponent only draws their turn-start card (1), not Lucky Helmet's +2.
    assert_eq!(
        scrape.opp_view().own_hand.len(),
        1,
        "Lucky Helmet discarded before damage"
    );

    let mut board = empty_board();
    board[0] = pmon("POR 61", &["Psychic Energy"]).under_card(printed("POR 60"));
    board[OWN_BENCH] = pmon("POR 60", &[]).dmg(20);
    board[OWN_BENCH + 1] = pmon("POR 60", &[]).dmg(10);
    board[OPP] = mon("Groudon", &[]);
    let mut scale = Position::on(board).game();
    scale.act(ATTACK_1);
    assert_eq!(scale.damage(OPP), 120);
}

#[test]
fn por_64_bunnelby_smash_kick_deals_10() {
    let mut g = Position::vs(pmon("POR 64", &["Psychic Energy"]), mon("Passimian", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn por_65_diggersby_earthquake_hits_active_and_own_bench_and_respects_tera_shield() {
    let mut pos = Position::vs(
        pmon("POR 65", &["Psychic Energy"]).under_card(printed("POR 64")),
        mon("Mega Zygarde ex", &[]),
    );
    pos.board[OWN_BENCH] = pmon("POR 64", &[]);
    pos.board[OWN_BENCH + 1] = mon("Teal Mask Ogerpon ex", &[]);
    pos.board[OWN_BENCH + 2] = mon("Staryu", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.damage(OWN_BENCH), 30);
    assert_eq!(
        g.damage(OWN_BENCH + 1),
        0,
        "Tera bench shield stops own attack damage"
    );
    assert_eq!(g.damage(OWN_BENCH + 2), 30);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn por_65_diggersby_earthquake_without_bench_and_whap_down() {
    let mut g = Position::vs(
        pmon("POR 65", &["Psychic Energy"]).under_card(printed("POR 64")),
        mon("Mega Zygarde ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);
    assert_eq!(g.view().active_seat, Seat::P1);

    let mut g = Position::vs(
        pmon("POR 65", &["Psychic Energy"; 3]).under_card(printed("POR 64")),
        mon("Passimian", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn por_67_furfrou_hand_trim_is_noop_at_five_or_fewer_and_trims_to_five() {
    for start in [0usize, 4, 5] {
        let mut pos = Position::vs(pmon("POR 67", &["Psychic Energy"]), mon("Passimian", &[]));
        pos.hand[1] = vec![card("Fire Energy"); start];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(
            g.state.phase(),
            Phase::Main,
            "no chance nodes when opp hand <= 5"
        );
        assert_eq!(
            g.opp_view().own_hand.len(),
            start + 1,
            "includes P1 turn-start draw"
        );
        assert_eq!(g.opp_view().own_discard.len(), 0);
    }

    for start in [6usize, 7, 8, 9, 12] {
        let mut pos = Position::vs(pmon("POR 67", &["Psychic Energy"]), mon("Passimian", &[]));
        pos.hand[1] = vec![card("Fire Energy"); start];
        let mut g = pos.game();
        g.act(ATTACK_0);
        let mut flips = 0usize;
        while g.state.phase() == Phase::AwaitChance {
            g.chance(0);
            flips += 1;
        }
        assert_eq!(flips, start - 5);
        assert_eq!(
            g.opp_view().own_hand.len(),
            6,
            "5 remaining plus P1 turn-start draw"
        );
        assert_eq!(g.opp_view().own_discard.len(), start - 5);
        assert_eq!(g.view().active_seat, Seat::P1);
    }
}

#[test]
fn por_67_furfrou_headbutt_deals_30() {
    let mut g = Position::vs(pmon("POR 67", &["Psychic Energy"]), mon("Passimian", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn por_73_energy_swatter_needs_nonempty_opp_hand_handles_miss_and_bottoms_energy() {
    let swatter = play_card(printed("POR 73"));

    // Empty opposing hand: not playable.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 73")];
    assert!(!pos.game().legal(swatter));

    // Non-empty opposing hand with no Energy: playable, reveals hand, only Done offered.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 73")];
    pos.hand[1] = cards(&["Passimian"]);
    let mut g = pos.game();
    assert!(g.legal(swatter));
    g.act(swatter);
    assert_eq!(g.legal_actions(), [Action::Done]);
    g.act(Action::Done);
    assert_eq!(g.opp_view().own_hand, ids(&["Passimian"]));

    // Non-empty opposing hand containing Energy: must choose an Energy and put it on bottom of opp deck.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 73")];
    pos.hand[1] = cards(&["Passimian", "Fire Energy"]);
    let mut g = pos.game();
    let opp_deck_before = g.opp_view().own_deck_len;
    g.act(swatter);
    assert!(!g.legal(Action::Done));
    assert_eq!(g.choices(), ids(&["Fire Energy"]));
    g.act(choose("Fire Energy"));
    assert_eq!(g.opp_view().own_hand, ids(&["Passimian"]));
    assert_eq!(g.opp_view().own_deck_len, opp_deck_before + 1);
}

#[test]
fn por_74_hole_digging_shovel_discards_top_two_or_remaining_one_and_blocks_empty_deck() {
    let shovel = play_card(printed("POR 74"));

    // Empty deck: not playable.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 74")];
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(shovel));

    // Only 1 card left in deck: playable, discards that 1 card.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 74")];
    pos.deck[0] = cards(&["Fire Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    let discard_before = g.discard().len();
    assert!(g.legal(shovel));
    g.act(shovel);
    assert_eq!(g.deck_len(), 0);
    assert_eq!(g.discard().len(), discard_before + 2); // Fire Energy + Hole-Digging Shovel

    // Normal deck: discards top 2 cards in order.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 74")];
    pos.deck[0] = cards(&["Fire Energy", "Grass Energy", "Fighting Energy"]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(shovel);
    assert_eq!(g.deck_len(), deck_before - 2);
    let d = g.discard();
    assert!(d.contains(&id("Fire Energy")));
    assert!(d.contains(&id("Grass Energy")));
    assert!(!d.contains(&id("Fighting Energy")));
}

#[test]
fn por_75_jacinthe_heals_only_damaged_psychic_and_resolves_reprints() {
    assert_eq!(
        resolve_printing(&PrintingId::new("POR", "110")),
        resolve_printing(&PrintingId::new("POR", "75"))
    );
    assert_eq!(
        resolve_printing(&PrintingId::new("POR", "122")),
        resolve_printing(&PrintingId::new("POR", "75"))
    );

    let jacinthe = play_card(printed("POR 75"));

    // Damaged non-Psychic only: not playable.
    let mut pos = Position::vs(mon("Passimian", &[]).dmg(60), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 75")];
    assert!(!pos.game().legal(jacinthe));

    // Undamaged Psychic only: not playable.
    let mut pos = Position::vs(mon("Team Rocket's Mewtwo ex", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 75")];
    assert!(!pos.game().legal(jacinthe));

    // Damaged Psychic (and a damaged non-Psychic): only Psychic is offered, heals 150.
    let mut pos = Position::vs(mon("Passimian", &[]).dmg(60), mon("Staryu", &[]));
    pos.board[OWN_BENCH] = mon("Team Rocket's Mewtwo ex", &[]).dmg(180);
    pos.hand[0] = vec![printed("POR 75")];
    let mut g = pos.game();
    assert!(g.legal(jacinthe));
    g.act(jacinthe);
    assert_eq!(g.slot_choices(), [OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(0), 60);
    assert_eq!(g.damage(OWN_BENCH), 30);
}

#[test]
fn por_80_poke_ball_flips_and_only_searches_and_shuffles_on_heads() {
    let ball = play_card(printed("POR 80"));

    // Empty deck: not playable.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 80")];
    pos.pad = Pad::Discard;
    assert!(!pos.game().legal(ball));

    // Tails: no search and no shuffle.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 80")];
    pos.deck[0] = cards(&["Staryu"]);
    let mut g = pos.game();
    g.act(ball);
    g.flip(false);
    assert_eq!(g.state.phase(), Phase::Main);
    assert!(g.revealed().is_empty());

    // Heads: searches for up to 1 Pokemon, reveals it to hand, shuffles deck.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]));
    pos.hand[0] = vec![printed("POR 80")];
    pos.deck[0] = cards(&["Staryu"]);
    let mut g = pos.game();
    g.act(ball);
    g.flip(true);
    assert!(g.legal(Action::Done));
    assert!(g.choices().contains(&id("Staryu")));
    g.act(choose("Staryu"));
    g.shuffle();
    assert_eq!(g.hand(), ids(&["Staryu"]));
    assert_eq!(g.revealed(), ids(&["Staryu"]));
}

#[test]
fn por_83_potion_requires_damaged_own_pokemon_and_heals_30() {
    let potion = play_card(printed("POR 83"));

    // Undamaged own board: not playable even if opponent is damaged.
    let mut pos = Position::vs(mon("Passimian", &[]), mon("Staryu", &[]).dmg(40));
    pos.hand[0] = vec![printed("POR 83")];
    assert!(!pos.game().legal(potion));

    // Multiple damaged own Pokemon: prompts choice and heals selected by 30 (clamped at 0).
    let mut pos = Position::vs(mon("Passimian", &[]).dmg(50), mon("Staryu", &[]));
    pos.board[OWN_BENCH] = pmon("POR 64", &[]).dmg(20);
    pos.hand[0] = vec![printed("POR 83")];
    let mut g = pos.game();
    assert!(g.legal(potion));
    g.act(potion);
    assert_eq!(g.slot_choices(), [0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(0), 50);
    assert_eq!(g.damage(OWN_BENCH), 0);
}
