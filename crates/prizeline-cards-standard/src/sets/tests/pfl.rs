//! `PFL` card behavior tests.

use crate::test_harness::*;

// Focused tests for `PFL_01_1_30` authored cards.
// Paste into `crates/prizeline-cards-standard/src/sets/tests/` (imports `crate::test_harness::*`).

#[test]
fn pfl_1_oddish_and_pfl_5_lotad_plain_damage_and_weakness() {
    let mut g = Position::vs(
        pmon("PFL 1", &["Grass Energy"]),
        pmon("JTG 79", &[]).under(&["Swinub", "Piloswine"]), // 340 HP, weak Grass
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    let mut g = Position::vs(
        pmon("PFL 5", &["Grass Energy", "Grass Energy"]),
        pmon("PFL 84", &[]).under(&["Buneary"]), // 330 HP, neutral
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn pfl_2_gloom_disperse_drool_hits_both_benches_without_wr() {
    let mamoswine = pmon("JTG 79", &[]).under(&["Swinub", "Piloswine"]); // 340 HP, weak Grass
    let mut pos = Position::vs(
        pmon("PFL 2", &["Grass Energy"]).under(&["Oddish"]),
        mamoswine,
    );
    pos.board[OWN_BENCH] = pmon("PFL 1", &[]);
    pos.board[OPP_BENCH] = mamoswine; // Bench, weak Grass -> still 20
    pos.board[OPP_BENCH + 1] = pmon("SSP 36", &[]).under(&["Charcadet"]); // Tera on Bench -> 0
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(OWN_BENCH), 20);
    assert_eq!(g.damage(OPP_BENCH), 20);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
}

#[test]
fn pfl_6_lombre_and_pfl_21_seel_damage_and_heal_self() {
    let opp = pmon("PFL 84", &[]).under(&["Buneary"]); // 330 HP, neutral
    let mut g = Position::vs(
        pmon("PFL 6", &["Grass Energy", "Grass Energy"])
            .under(&["Lotad"])
            .dmg(50),
        opp,
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 20);

    let mut g = Position::vs(
        pmon("PFL 21", &["Water Energy", "Water Energy"]).dmg(10),
        opp,
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 0);
}

#[test]
fn pfl_7_ludicolo_excited_heal_requires_grass_mega_ex_and_is_per_copy() {
    let ludicolo = pmon("PFL 7", &["Grass Energy", "Grass Energy"]).under(&["Lotad", "Lombre"]);
    let grass_mega = pmon("MEG 3", &[]).under(&["Bulbasaur", "Ivysaur"]);
    let fire_mega = pmon("PFL 13", &[]).under(&["Charmander", "Charmeleon"]);
    let opp = pmon("PFL 84", &[]).under(&["Buneary"]);

    // No Grass Mega ex (Fire Mega ex does not count).
    let mut pos = Position::vs(ludicolo.dmg(70), opp);
    pos.board[OWN_BENCH] = fire_mega;
    assert!(!pos.game().legal(ability(0)));

    // Grass Mega ex present, but nothing damaged.
    let mut pos = Position::vs(ludicolo, opp);
    pos.board[OWN_BENCH] = grass_mega;
    assert!(!pos.game().legal(ability(0)));

    // Two Ludicolo can each heal once per turn when a Grass Mega ex is in play.
    let mut pos = Position::vs(ludicolo.dmg(80), opp);
    pos.board[OWN_BENCH] = grass_mega.dmg(30);
    pos.board[OWN_BENCH + 1] = ludicolo;
    let mut g = pos.game();
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    assert_eq!(g.slot_choices(), vec![0, OWN_BENCH]);
    g.act(target(0));
    assert_eq!(g.damage(0), 20);
    assert!(!g.legal(ability(0)));
    assert!(g.legal(ability(OWN_BENCH + 1)));
    g.act(ability(OWN_BENCH + 1));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert!(!g.legal(ability(OWN_BENCH + 1)));
}

#[test]
fn pfl_8_genesect_bugs_cannon_applies_wr_only_to_active() {
    let mamoswine = pmon("JTG 79", &[]).under(&["Swinub", "Piloswine"]); // 340 HP, weak Grass
    let mut pos = Position::vs(
        pmon("PFL 8", &["Grass Energy", "Grass Energy", "Grass Energy"]),
        mamoswine,
    );
    pos.board[OPP_BENCH] = mamoswine;

    let mut active_hit = pos.game();
    active_hit.act(ATTACK_0);
    active_hit.act(target(OPP));
    assert_eq!(active_hit.damage(OPP), 120); // 60 * 2
    assert_eq!(active_hit.damage(OPP_BENCH), 0);

    let mut bench_hit = pos.game();
    bench_hit.act(ATTACK_0);
    bench_hit.act(target(OPP_BENCH));
    assert_eq!(bench_hit.damage(OPP), 0);
    assert_eq!(bench_hit.damage(OPP_BENCH), 60); // no weakness on Bench
}

#[test]
fn pfl_9_nymble_flail_around_flips_three_coins_single_hit() {
    let opp = pmon("PFL 84", &[]).under(&["Buneary"]);
    for (coins, expected) in [
        ([TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, TAILS], 10),
        ([HEADS, TAILS, HEADS], 20),
        ([HEADS, HEADS, HEADS], 30),
    ] {
        let mut g = Position::vs(pmon("PFL 9", &["Grass Energy"]), opp).game();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn pfl_10_lokix_jumping_shot_shuffles_self_and_attachments_into_deck() {
    let mut pos = Position::vs(
        pmon("PFL 10", &["Grass Energy", "Grass Energy", "Grass Energy"]).under(&["Nymble"]),
        pmon("PFL 84", &[]).under(&["Buneary"]), // 330 HP
    );
    pos.board[OWN_BENCH] = pmon("PFL 5", &[]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    g.act(target(OWN_BENCH));
    assert_eq!(g.resolve(&[]), 1);
    assert_eq!(g.slot_def(0), Some(pid("PFL", "5")));
    assert_eq!(g.deck_len(), deck_before + 5); // Nymble + Lokix + 3 Grass Energy
}

#[test]
fn pfl_15_darumaka_and_pfl_16_darmanitan_blaze_ball_scale_by_fire_energy() {
    let venusaur = pmon("MEG 3", &[]).under(&["Bulbasaur", "Ivysaur"]); // 380 HP, weak Fire
    let mut g = Position::vs(
        pmon("PFL 15", &["Fire Energy", "Fire Energy", "Water Energy"]),
        venusaur,
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100); // (10 + 40) * 2

    let mut g = Position::vs(
        pmon(
            "PFL 16",
            &["Fire Energy", "Fire Energy", "Fire Energy", "Water Energy"],
        )
        .under(&["Darumaka"]),
        venusaur,
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 320); // (40 + 120) * 2
}

#[test]
fn pfl_17_reshiram_burning_flare_deals_recoil() {
    let mut g = Position::vs(
        pmon(
            "PFL 17",
            &["Fire Energy", "Fire Energy", "Fire Energy", "Fire Energy"],
        ),
        pmon("PFL 13", &[]).under(&["Charmander", "Charmeleon"]), // 360 HP, neutral
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(g.damage(0), 60);
}

#[test]
fn pfl_19_charcadet_gather_strength_searches_basic_energy_and_guards_empty_deck() {
    let opp = pmon("PFL 84", &[]).under(&["Buneary"]);
    let mut pos = Position::vs(pmon("PFL 19", &["Fire Energy"]), opp);
    pos.pad = Pad::Discard;
    pos.deck[0] = vec![card("Fire Energy"), card("Water Energy"), printed("PFL 1")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Fire Energy", "Water Energy"]));
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    assert_eq!(g.resolve(&[]), 1);
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(sorted(g.revealed()), ids(&["Fire Energy", "Water Energy"]));

    // Empty deck: no search and no shuffle.
    let mut empty = Position::vs(pmon("PFL 19", &["Fire Energy"]), opp);
    empty.pad = Pad::Discard;
    let mut g = empty.game();
    g.act(ATTACK_0);
    assert_eq!(g.resolve(&[]), 0);
    assert_eq!(g.hand(), vec![]);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn pfl_20_ceruledge_infernal_slash_requires_four_basic_fire_energy_in_hand() {
    let opp = pmon("PFL 13", &[]).under(&["Charmander", "Charmeleon"]); // 360 HP, neutral

    // Only 3 Basic Fire Energy in hand: does nothing.
    let mut short = Position::vs(pmon("PFL 20", &["Fire Energy"]).under(&["Charcadet"]), opp);
    short.hand[0] = cards(&["Fire Energy", "Fire Energy", "Fire Energy"]);
    let mut g = short.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.hand().len(), 3);
    assert_eq!(g.view().active_seat, Seat::P1);

    // Exactly 4 Basic Fire Energy in hand: discards all 4 and hits for 220.
    let mut full = Position::vs(pmon("PFL 20", &["Fire Energy"]).under(&["Charcadet"]), opp);
    full.hand[0] = cards(&["Fire Energy"; 4]);
    let mut g = full.game();
    g.act(ATTACK_0);
    for _ in 0..4 {
        g.act(choose("Fire Energy"));
    }
    assert_eq!(g.damage(OPP), 220);
    assert_eq!(g.hand().len(), 0);
    assert_eq!(g.discard(), [id("Fire Energy"); 4]);
}

#[test]
fn pfl_23_swinub_pfl_24_piloswine_and_pfl_30_yamper_attacks() {
    let opp = pmon("PFL 84", &[]).under(&["Buneary"]); // 330 HP, neutral
    let mut g = Position::vs(pmon("PFL 23", &["Water Energy", "Water Energy"]), opp).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    for (heads, expected) in [(false, 30), (true, 60)] {
        let mut g = Position::vs(
            pmon("PFL 24", &["Water Energy", "Water Energy"]).under(&["Swinub"]),
            opp,
        )
        .game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }

    for (heads, expected) in [(false, 20), (true, 40)] {
        let mut g = Position::vs(
            pmon("PFL 30", &["Lightning Energy", "Lightning Energy"]),
            opp,
        )
        .game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn pfl_31_boltund_electric_run_coin_bonus() {
    let mut heads = Position::vs(
        pmon("PFL 31", &["Lightning Energy", "Psychic Energy"]).under_printings(["PFL 30"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]), // Mega Charizard X ex, 360 HP, neutral to Lightning
    )
    .game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 140);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 70);
}

#[test]
fn pfl_32_pawmi_growl_reduces_before_weakness_and_tiny_charge() {
    // Pawmi (weak Fighting) uses Growl on Vibrava (Fighting, 60 dmg).
    // Before W/R reduction: (60 - 30) * 2 = 60, not 60 * 2 - 30 = 90.
    let mut g = Position::vs(
        pmon("PFL 32", &["Lightning Energy"]).tools(&["Hero's Cape"]),
        pmon("PFL 52", &["Fighting Energy", "Fighting Energy"]).under_printings(["PFL 51"]),
    )
    .game();

    let mut tiny = g.fork();
    tiny.act(ATTACK_1);
    assert_eq!(tiny.damage(OPP), 10);

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 60);
}

#[test]
fn pfl_33_pawmo_electric_punch() {
    let mut g = Position::vs(
        pmon("PFL 33", &["Lightning Energy", "Lightning Energy"]).under_printings(["PFL 32"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pfl_34_pawmot_voltaic_fist_optional_recoil_and_paralyze() {
    let mut skip = Position::vs(
        pmon("PFL 34", &["Lightning Energy", "Lightning Energy"])
            .under_printings(["PFL 33", "PFL 32"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    let mut apply = skip.fork();

    skip.act(ATTACK_0);
    assert_eq!(skip.legal_actions(), [count(0), count(1)]);
    skip.act(count(0));
    assert_eq!(skip.damage(OPP), 130);
    assert_eq!(skip.damage(0), 0);
    assert_eq!(skip.conditions(OPP) & COND_PARALYZED, 0);

    apply.act(ATTACK_0);
    apply.act(count(1));
    assert_eq!(apply.damage(OPP), 130);
    assert_eq!(apply.damage(0), 60);
    assert_ne!(apply.conditions(OPP) & COND_PARALYZED, 0);
}

#[test]
fn pfl_35_misdreavus_petty_grudge_and_resistance() {
    let mut g = Position::vs(
        pmon("PFL 35", &["Psychic Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn pfl_37_snubbull_tackle() {
    let mut g = Position::vs(
        pmon("PFL 37", &["Psychic Energy", "Fighting Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn pfl_38_granbull_finishing_blow_checks_existing_damage() {
    let mut fresh = Position::vs(
        pmon("PFL 38", &["Psychic Energy", "Psychic Energy", "Fighting Energy"])
            .under_printings(["PFL 37"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    fresh.act(ATTACK_1);
    assert_eq!(fresh.damage(OPP), 90);

    let mut damaged = Position::vs(
        pmon("PFL 38", &["Psychic Energy", "Psychic Energy", "Fighting Energy"])
            .under_printings(["PFL 37"]),
        pmon("PFL 13", &[])
            .under_printings(["PFL 12", "PFL 11"])
            .dmg(10),
    )
    .game();
    damaged.act(ATTACK_1);
    assert_eq!(damaged.damage(OPP), 190);
}

#[test]
fn pfl_39_cresselia_swelling_light_attaches_and_empty_deck_noops() {
    let mut board = empty_board();
    board[0] = pmon("PFL 39", &["Psychic Energy"]);
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Psychic Energy", "Psychic Energy", "Lightning Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![id("Psychic Energy")]);
    g.act(choose("Psychic Energy"));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(0).len(), 3);
    assert_eq!(g.revealed(), vec![id("Psychic Energy"), id("Psychic Energy")]);

    let mut empty_board_pos = Position::vs(
        pmon("PFL 39", &["Psychic Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    );
    empty_board_pos.pad = Pad::Discard;
    empty_board_pos.deck[0] = vec![];
    let mut eg = empty_board_pos.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
    assert_eq!(eg.energy(0).len(), 1);
}

#[test]
fn pfl_40_meloetta_soothing_melody_heals_one_benched_psychic() {
    let mut board = empty_board();
    board[0] = pmon("PFL 40", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("PFL 35", &[]).dmg(60);
    board[OWN_BENCH + 1] = pmon("PFL 37", &[]).dmg(50);
    board[OWN_BENCH + 2] = pmon("PFL 49", &[]).dmg(40); // Fighting, not eligible
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH, OWN_BENCH + 1]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OWN_BENCH), 0);
    assert_eq!(g.damage(OWN_BENCH + 1), 50);
    assert_eq!(g.damage(OWN_BENCH + 2), 40);
}

#[test]
fn pfl_41_mega_diancie_ex_diamond_coat_and_garland_ray() {
    // Diamond Coat reduces 30 after Weakness: SCR 106 Duraludon [M] hits 30 * 2 - 30 = 30.
    let mut coat = Position::vs(
        pmon("SCR 106", &["Metal Energy"]),
        pmon("PFL 41", &[]),
    )
    .game();
    coat.act(ATTACK_0);
    assert_eq!(coat.damage(OPP), 30);

    // Garland Ray: discard 0, 1, or 2 Energy cards for 120x.
    let mut g0 = Position::vs(
        pmon("PFL 41", &["Psychic Energy", "Psychic Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    let mut g1 = g0.fork();
    let mut g2 = g0.fork();

    g0.act(ATTACK_0);
    g0.act(Action::Done);
    assert_eq!(g0.damage(OPP), 0);
    assert_eq!(g0.energy(0).len(), 2);

    g1.act(ATTACK_0);
    g1.act(choose("Psychic Energy"));
    g1.act(Action::Done);
    assert_eq!(g1.damage(OPP), 120);
    assert_eq!(g1.energy(0).len(), 1);

    g2.act(ATTACK_0);
    g2.act(choose("Psychic Energy"));
    g2.act(choose("Psychic Energy"));
    assert_eq!(g2.damage(OPP), 240);
    assert_eq!(g2.energy(0).len(), 0);
}

#[test]
fn pfl_42_mimikyu_call_for_family_guards_empty_deck_and_full_bench() {
    let mut board = empty_board();
    board[0] = pmon("PFL 42", &["Psychic Energy"]);
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut pos = Position::on(board);
    pos.deck[0] = vec![printed("PFL 43"), printed("PFL 44")]; // Basic + Stage 1
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), vec![pid("PFL", "43")]);
    g.act(choose_def(pid("PFL", "43")));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("PFL", "43")));

    // Full bench: no search, no shuffle.
    let mut full = empty_board();
    full[0] = pmon("PFL 42", &["Psychic Energy"]);
    for i in 0..5 {
        full[OWN_BENCH + i] = pmon("PFL 43", &[]);
    }
    full[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut fg = Position::on(full).game();
    fg.act(ATTACK_0);
    assert_eq!(fg.settle(), 0);

    // Empty deck: no search, no shuffle.
    let mut empty = Position::vs(
        pmon("PFL 42", &["Psychic Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    );
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn pfl_43_milcery_draining_kiss_damages_and_heals() {
    let mut g = Position::vs(
        pmon("PFL 43", &["Psychic Energy"]).dmg(20),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn pfl_44_alcremie_sweet_circle_counts_own_board() {
    let mut board = empty_board();
    board[0] = pmon("PFL 44", &["Psychic Energy"]).under_printings(["PFL 43"]);
    board[OWN_BENCH] = pmon("PFL 43", &[]);
    board[OWN_BENCH + 1] = pmon("PFL 35", &[]);
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60); // 3 * 20
}

#[test]
fn pfl_45_zacian_limit_break_prize_threshold() {
    let mut four = Position::vs(
        pmon("PFL 45", &["Psychic Energy", "Fighting Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    );
    four.prizes[1] = cards(&["Psychic Energy"; 4]);
    let mut g4 = four.game();
    g4.act(ATTACK_0);
    assert_eq!(g4.damage(OPP), 50);

    let mut three = Position::vs(
        pmon("PFL 45", &["Psychic Energy", "Fighting Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    );
    three.prizes[1] = cards(&["Psychic Energy"; 3]);
    let mut g3 = three.game();
    g3.act(ATTACK_0);
    assert_eq!(g3.damage(OPP), 140);
}

#[test]
fn pfl_46_bramblin_sneaky_placement_places_one_counter_anywhere() {
    let mut board = empty_board();
    board[0] = pmon("PFL 46", &["Psychic Energy"]);
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    board[OPP_BENCH] = pmon("PFL 35", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH), 10);
}

#[test]
fn pfl_47_brambleghast_prison_panic_optional_confuse_on_evolve() {
    let mut board = empty_board();
    board[0] = pmon("PFL 46", &[]);
    board[OPP] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]);
    let mut pos = Position::on(board);
    pos.hand[0] = vec![printed("PFL 47")];
    let mut g = pos.game();

    g.act(evolve("Brambleghast", 0));
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    let mut declined = g.fork();
    declined.act(count(0));
    assert_eq!(declined.conditions(OPP) & COND_CONFUSED, 0);

    g.act(count(1));
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0);
}

#[test]
fn pfl_49_gligar_poison_jab() {
    let mut g = Position::vs(
        pmon("PFL 49", &["Fighting Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    // 10 attack damage + 10 Poison Checkup tick.
    assert_eq!(g.damage(OPP), 20);
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
}

#[test]
fn pfl_50_gliscor_poison_ring_poisons_and_locks_retreat() {
    let mut board = empty_board();
    board[0] = pmon("PFL 50", &["Fighting Energy"]).under_printings(["PFL 49"]);
    board[OPP] = pmon("PFL 13", &["Fire Energy", "Fire Energy"]).under_printings(["PFL 12", "PFL 11"]);
    board[OPP_BENCH] = pmon("PFL 35", &[]);
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    // 50 attack damage + 10 Poison Checkup tick.
    assert_eq!(g.damage(OPP), 60);
    assert_ne!(g.conditions(OPP) & COND_POISONED, 0);
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(retreat(OPP_BENCH)));
}

#[test]
fn pfl_51_trapinch_double_headbutt_three_outcomes() {
    let mut hh = Position::vs(
        pmon("PFL 51", &["Fighting Energy"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    let mut ht = hh.fork();
    let mut th = hh.fork();
    let mut tt = hh.fork();

    hh.act(ATTACK_0);
    hh.flip(true);
    hh.flip(true);
    assert_eq!(hh.damage(OPP), 20);

    ht.act(ATTACK_0);
    ht.flip(true);
    ht.flip(false);
    assert_eq!(ht.damage(OPP), 10);

    th.act(ATTACK_0);
    th.flip(false);
    th.flip(true);
    assert_eq!(th.damage(OPP), 10);

    tt.act(ATTACK_0);
    tt.flip(false);
    tt.flip(false);
    assert_eq!(tt.damage(OPP), 0);
}

#[test]
fn pfl_52_vibrava_super_vibration() {
    let mut g = Position::vs(
        pmon("PFL 52", &["Fighting Energy", "Fighting Energy"]).under_printings(["PFL 51"]),
        pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

// Uses `crate::test_harness::*`. Every test name is prefixed with `pfl_<num>_`.
// before PFL 79 (Ambipom) can compile into `2025-pfl.rs`.

#[test]
fn pfl_54_gastly_petty_grudge_deals_10_distinct_from_por_48() {
    let mut board = empty_board();
    board[0] = pmon("PFL 54", &["Darkness Energy"]);
    board[OPP] = pmon("PFL 63", &[]); // Absol (110 HP, neutral to Darkness)
    let mut g = Position::on(board).game();

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_ne!(pid("PFL", "54"), pid("POR", "48"));
}

#[test]
fn pfl_57_murkrow_ambush_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("PFL 57", &["Darkness Energy"]);
    board[OPP] = pmon("PFL 63", &[]);
    let mut heads = Position::on(board).game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn pfl_58_honchkrow_wind_and_sniping_feathers() {
    let mut board = empty_board();
    board[0] = pmon(
        "PFL 58",
        &["Darkness Energy", "Darkness Energy", "Psychic Energy"],
    )
    .under_printings(["PFL 57"]);
    board[OPP] = pmon("PFL 69", &[]); // Eternatus (150 HP, neutral to Darkness)
    board[OPP_BENCH] = pmon("PFL 69", &[]);
    let mut g = Position::on(board).game();

    let mut wind = g.fork();
    wind.act(ATTACK_0);
    assert_eq!(wind.damage(OPP), 30);

    // Sniping Feathers chooses target and declares 2 Energy units before damage, then discards.
    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    g.act(choose("Darkness Energy"));
    g.act(choose("Darkness Energy"));
    assert_eq!(g.energy(0), ids(&["Psychic Energy"]));
    assert_eq!(g.damage(OPP_BENCH), 120);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn pfl_59_sableye_cocky_claw_checks_stage2_darkness_on_bench() {
    let mut base = empty_board();
    base[0] = pmon("PFL 59", &["Darkness Energy"]);
    base[OPP] = pmon("PFL 69", &[]); // Eternatus (150 HP)
    let mut g = Position::on(base).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    // Stage 2 Darkness on Bench boosts 20 -> 90.
    let mut with_s2 = empty_board();
    with_s2[0] = pmon("PFL 59", &["Darkness Energy"]);
    with_s2[OWN_BENCH] = pmon("PFL 56", &[]).under_printings(["PFL 55", "PFL 54"]); // Mega Gengar ex (Stage 2 Darkness)
    with_s2[OPP] = pmon("PFL 69", &[]);
    let mut bg = Position::on(with_s2).game();
    bg.act(ATTACK_0);
    assert_eq!(bg.damage(OPP), 90);

    // Non-Darkness Stage 2 on Bench does not boost.
    let mut wrong_elem = empty_board();
    wrong_elem[0] = pmon("PFL 59", &["Darkness Energy"]);
    wrong_elem[OWN_BENCH] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]); // Mega Charizard X ex (Stage 2 Fire)
    wrong_elem[OPP] = pmon("PFL 69", &[]);
    let mut wg = Position::on(wrong_elem).game();
    wg.act(ATTACK_0);
    assert_eq!(wg.damage(OPP), 20);
}

#[test]
fn pfl_62_seviper_excited_power_requires_darkness_mega_ex() {
    let energy = ["Darkness Energy", "Darkness Energy", "Darkness Energy"];

    // No Mega ex: 120.
    let mut plain = empty_board();
    plain[0] = pmon("PFL 62", &energy);
    plain[OPP] = pmon("PFL 56", &[]).under_printings(["PFL 55", "PFL 54"]); // Mega Gengar ex (350 HP, neutral to Darkness)
    let mut pg = Position::on(plain).game();
    pg.act(ATTACK_0);
    assert_eq!(pg.damage(OPP), 120);

    // Fire Mega ex (not Darkness): still 120.
    let mut fire_mega = empty_board();
    fire_mega[0] = pmon("PFL 62", &energy);
    fire_mega[OWN_BENCH] = pmon("PFL 13", &[]).under_printings(["PFL 12", "PFL 11"]); // Mega Charizard X ex (Fire)
    fire_mega[OPP] = pmon("PFL 56", &[]).under_printings(["PFL 55", "PFL 54"]);
    let mut fg = Position::on(fire_mega).game();
    fg.act(ATTACK_0);
    assert_eq!(fg.damage(OPP), 120);

    // Darkness Mega ex in play: 120 + 120 = 240 (before W/R).
    let mut dark_mega = empty_board();
    dark_mega[0] = pmon("PFL 62", &energy);
    dark_mega[OWN_BENCH] = pmon("PFL 61", &[]).under_printings(["PFL 60"]); // Mega Sharpedo ex (Darkness Mega ex)
    dark_mega[OPP] = pmon("PFL 56", &[]).under_printings(["PFL 55", "PFL 54"]);
    let mut dg = Position::on(dark_mega).game();
    dg.act(ATTACK_0);
    assert_eq!(dg.damage(OPP), 240);
}

#[test]
fn pfl_63_absol_allure_draws_2_and_dark_cutter_deals_60() {
    let mut board = empty_board();
    board[0] = pmon("PFL 63", &["Darkness Energy", "Psychic Energy"]);
    board[OPP] = pmon("PFL 69", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();

    let mut draw = g.fork();
    draw.act(ATTACK_0);
    assert_eq!(draw.hand().len(), 2);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pfl_64_sandile_and_pfl_65_krokorok_attacks() {
    let mut board = empty_board();
    board[0] = pmon("PFL 64", &["Darkness Energy", "Psychic Energy"]);
    board[OPP] = pmon("PFL 69", &[]);
    let mut g = Position::on(board).game();
    let mut a0 = g.fork();
    a0.act(ATTACK_0);
    assert_eq!(a0.damage(OPP), 10);
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);

    let mut kboard = empty_board();
    kboard[0] = pmon(
        "PFL 65",
        &["Darkness Energy", "Psychic Energy", "Psychic Energy"],
    )
    .under_card(printed("PFL 64"));
    kboard[OPP] = pmon("PFL 69", &[]);
    let mut kg = Position::on(kboard).game();
    let mut ka0 = kg.fork();
    ka0.act(ATTACK_0);
    assert_eq!(ka0.damage(OPP), 30);
    kg.act(ATTACK_1);
    assert_eq!(kg.damage(OPP), 60);
}

#[test]
fn pfl_66_krookodile_vengeful_fang_and_hammer_in() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let energy = [
        "Darkness Energy",
        "Psychic Energy",
        "Psychic Energy",
        "Psychic Energy",
    ];
    let make = |flags, ko_by_attack| {
        let mut board = empty_board();
        board[0] = pmon("PFL 66", &energy).under_printings(["PFL 65", "PFL 64"]);
        board[OPP] = pmon("PFL 56", &[]).under_printings(["PFL 55", "PFL 54"]); // Mega Gengar ex (350 HP, neutral to Darkness)
        let mut pos = Position::on(board);
        pos.flags = flags;
        pos.history = SettledMainHistory {
            ko_by_attack: [ko_by_attack, false],
            ..SettledMainHistory::default()
        };
        pos.game()
    };

    let mut none = make([0, 0], false);
    none.act(ATTACK_0);
    assert_eq!(none.damage(OPP), 60);

    // KO not from attack damage: no bonus.
    let mut effect_ko = make([KO, 0], false);
    effect_ko.act(ATTACK_0);
    assert_eq!(effect_ko.damage(OPP), 60);

    // KO from attack damage last turn: 60 + 160 = 220.
    let mut atk_ko = make([KO, 0], true);
    atk_ko.act(ATTACK_0);
    assert_eq!(atk_ko.damage(OPP), 220);

    let mut hammer = make([0, 0], false);
    hammer.act(ATTACK_1);
    assert_eq!(hammer.damage(OPP), 160);
}

#[test]
fn pfl_69_eternatus_shatter_discards_stadium_and_power_rush_locks_on_tails() {
    let energy = ["Darkness Energy", "Darkness Energy", "Darkness Energy"];
    let mut board = empty_board();
    board[0] = pmon("PFL 69", &energy);
    board[OPP] = pmon("PFL 75", &[]).under_printings(["PFL 74"]); // Archaludon (180 HP)
    let mut pos = Position::on(board);
    pos.stadium = Some((printed("PFL 85"), Seat::P1)); // Battle Cage
    let mut g = pos.game();

    let mut shatter = g.fork();
    shatter.act(ATTACK_0);
    assert_eq!(shatter.damage(OPP), 50);
    assert_eq!(shatter.view().stadium, None);

    // Power Rush tails: deals 130 and locks self from attacking on own next turn.
    let mut tails = g.fork();
    tails.act(ATTACK_1);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 130);
    tails.act_p1(Action::EndTurn);
    assert!(!tails.legal(ATTACK_0) && !tails.legal(ATTACK_1));

    // Power Rush heads: deals 130 and can attack again on own next turn.
    g.act(ATTACK_1);
    g.flip(true);
    assert_eq!(g.damage(OPP), 130);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
}

#[test]
fn pfl_71_bronzor_iron_defense_prevents_damage_but_not_effects() {
    // Against Basic Fire attacker (Weakness would double 20 -> 40, prevented to 0 on heads).
    let mut vs_basic = empty_board();
    vs_basic[0] = pmon("PFL 71", &["Psychic Energy"]);
    vs_basic[OPP] = pmon("PFL 11", &["Fire Energy"]); // Charmander (Basic Fire, 20 dmg)
    let mut g = Position::on(vs_basic).game();
    let mut tails = g.fork();

    g.act(ATTACK_0);
    g.flip(true);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 0);

    tails.act(ATTACK_0);
    tails.flip(false);
    tails.act_p1(ATTACK_0);
    assert_eq!(tails.damage(0), 40);

    // Against Evolution attacker (Haunter PFL 55, 40 dmg): prevented to 0 on heads.
    let mut vs_evo = empty_board();
    vs_evo[0] = pmon("PFL 71", &["Psychic Energy"]);
    vs_evo[OPP] = pmon("PFL 55", &["Darkness Energy"]).under_printings(["PFL 54"]);
    let mut eg = Position::on(vs_evo).game();
    eg.act(ATTACK_0);
    eg.flip(true);
    eg.act_p1(ATTACK_0);
    assert_eq!(eg.damage(0), 0);

    // Non-damage effect (POR 49 Haunter places 3 damage counters) still applies.
    let mut vs_counters = empty_board();
    vs_counters[0] = pmon("PFL 71", &["Psychic Energy"]);
    vs_counters[OPP] = pmon("POR 49", &["Darkness Energy"]).under_printings(["POR 48"]);
    let mut cg = Position::on(vs_counters).game();
    cg.act(ATTACK_0);
    cg.flip(true);
    cg.act_p1(ATTACK_0);
    assert_eq!(cg.damage(0), 30);

    // Effect-piercing attack (Mega Lopunny ex PFL 84 attack 1, 160 ignoring effects) still hits.
    let mut vs_pierce = empty_board();
    vs_pierce[0] = pmon("PFL 71", &["Psychic Energy"]);
    vs_pierce[OPP] = pmon("PFL 84", &["Psychic Energy", "Psychic Energy"]).under_printings(["PFL 83"]);
    let mut pg = Position::on(vs_pierce).game();
    pg.act(ATTACK_0);
    pg.flip(true);
    pg.act_p1(ATTACK_1);
    assert_eq!(pg.slot_def(0), None); // KO'd (160 > 80 HP)
}

#[test]
fn pfl_73_togedemaru_find_a_friend_and_empty_deck_guard() {
    let mut board = empty_board();
    board[0] = pmon("PFL 73", &["Metal Energy"]);
    board[OPP] = pmon("PFL 69", &[]);
    let mut pos = Position::on(board);
    pos.deck[0] = cards(&["Absol", "Fire Energy"]);
    let mut g = pos.game();

    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Absol"]));
    g.act(choose("Absol"));
    g.settle();
    assert!(g.hand().contains(&id("Absol")));
    assert_eq!(g.revealed(), vec![id("Absol")]);

    // Empty deck: no prompt and no shuffle.
    let mut empty = Position::on({
        let mut b = empty_board();
        b[0] = pmon("PFL 73", &["Metal Energy"]);
        b[OPP] = pmon("PFL 69", &[]);
        b
    });
    empty.pad = Pad::Discard;
    empty.deck[0] = vec![];
    let mut eg = empty.game();
    eg.act(ATTACK_0);
    assert_eq!(eg.settle(), 0);
}

#[test]
fn pfl_74_duraludon_hyper_beam_discards_only_from_opp_active() {
    // 1 Energy on opp Active: auto-discards; Benched Energy untouched.
    let mut board = empty_board();
    board[0] = pmon("PFL 74", &["Metal Energy", "Metal Energy", "Metal Energy"]);
    board[OPP] = pmon("PFL 69", &["Darkness Energy"]);
    board[OPP_BENCH] = pmon("PFL 63", &["Fire Energy"]);
    let mut g = Position::on(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
    assert!(g.energy(OPP).is_empty());
    assert_eq!(g.energy(OPP_BENCH), ids(&["Fire Energy"]));

    // 0 Energy on opp Active, 1 on opp Bench: Bench Energy must NOT be discarded.
    let mut bench_only = empty_board();
    bench_only[0] = pmon("PFL 74", &["Metal Energy", "Metal Energy", "Metal Energy"]);
    bench_only[OPP] = pmon("PFL 69", &[]);
    bench_only[OPP_BENCH] = pmon("PFL 63", &["Fire Energy"]);
    let mut bg = Position::on(bench_only).game();
    bg.act(ATTACK_0);
    assert_eq!(bg.damage(OPP), 70);
    assert_eq!(bg.energy(OPP_BENCH), ids(&["Fire Energy"]));
}

#[test]
fn pfl_75_archaludon_coated_attack_blocks_basic_only() {
    let energy = ["Metal Energy", "Metal Energy", "Metal Energy"];

    let mut vs_basic = empty_board();
    vs_basic[0] = pmon("PFL 75", &energy).under_card(printed("PFL 74"));
    vs_basic[OPP] = pmon("PFL 69", &["Darkness Energy", "Darkness Energy"]); // Eternatus (150 HP, Shatter 50)
    let mut bg = Position::on(vs_basic).game();
    bg.act(ATTACK_0);
    assert_eq!(bg.damage(OPP), 120);
    bg.act_p1(ATTACK_0);
    assert_eq!(bg.damage(0), 0);

    // Evolution attacker still deals damage.
    let mut vs_evo = empty_board();
    vs_evo[0] = pmon("PFL 75", &energy).under_card(printed("PFL 74"));
    vs_evo[OPP] = pmon("PFL 66", &["Darkness Energy"]).under_printings(["PFL 65", "PFL 64"]); // Krookodile (170 HP, 60 dmg)
    let mut eg = Position::on(vs_evo).game();
    eg.act(ATTACK_0);
    assert_eq!(eg.damage(OPP), 120);
    eg.act_p1(ATTACK_0);
    assert_eq!(eg.damage(0), 60);
}

#[test]
fn pfl_76_jigglypuff_ball_roll_flips_until_tails() {
    let mut board = empty_board();
    board[0] = pmon("PFL 76", &["Psychic Energy"]);
    board[OPP] = pmon("PFL 69", &[]); // Eternatus (150 HP)
    let mut g = Position::on(board).game();

    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.flip(false);
    assert_eq!(zero.damage(OPP), 0);

    g.act(ATTACK_0);
    g.flip(true);
    g.flip(true);
    g.flip(true);
    g.flip(false);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn pfl_80_smeargle_energizing_sketch_flips_3_and_attaches_freely() {
    let mut board = empty_board();
    board[0] = pmon("PFL 80", &["Psychic Energy"]);
    board[OWN_BENCH] = pmon("PFL 63", &[]);
    board[OWN_BENCH + 1] = pmon("PFL 69", &[]);
    board[OPP] = pmon("PFL 69", &[]);
    let mut pos = Position::on(board);
    pos.discard[0] = cards(&["Fire Energy", "Water Energy", "Metal Energy"]);
    let mut g = pos.game();

    // 0 heads: flips all 3 coins, attaches nothing.
    let mut h0 = g.fork();
    h0.act(ATTACK_0);
    h0.resolve(&[TAILS, TAILS, TAILS]);
    assert!(h0.energy(OWN_BENCH).is_empty());
    assert!(h0.energy(OWN_BENCH + 1).is_empty());

    // 2 heads: flips all 3 coins, attaches 2 Energy freely (both to same Bench slot allowed).
    let mut h2 = g.fork();
    h2.act(ATTACK_0);
    h2.resolve(&[HEADS, TAILS, HEADS]);
    h2.act(choose("Fire Energy"));
    h2.act(target(OWN_BENCH));
    h2.act(choose("Water Energy"));
    h2.act(target(OWN_BENCH));
    assert_eq!(h2.energy(OWN_BENCH), ids(&["Fire Energy", "Water Energy"]));

    // 3 heads: flips all 3 coins, splits across Bench slots.
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, HEADS]);
    g.act(choose("Fire Energy"));
    g.act(target(OWN_BENCH));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Metal Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy", "Metal Energy"]));
    assert_eq!(g.energy(OWN_BENCH + 1), ids(&["Water Energy"]));

    // No Bench: still flips all 3 coins, then ends cleanly.
    let mut no_bench = empty_board();
    no_bench[0] = pmon("PFL 80", &["Psychic Energy"]);
    no_bench[OPP] = pmon("PFL 69", &[]);
    let mut nb_pos = Position::on(no_bench);
    nb_pos.discard[0] = cards(&["Fire Energy"]);
    let mut nbg = nb_pos.game();
    nbg.act(ATTACK_0);
    nbg.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(nbg.discard(), ids(&["Fire Energy"]));
}

#[test]
fn pfl_81_zigzagoon_surprise_attack_coin_flip() {
    let mut board = empty_board();
    board[0] = pmon("PFL 81", &["Psychic Energy"]);
    board[OPP] = pmon("PFL 69", &[]);
    let mut heads = Position::on(board).game();
    let mut tails = heads.fork();

    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 30);

    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 0);
}

#[test]
fn pfl_102_paldean_wooper_trip_over_flips_and_applies_weakness() {
    let mut neutral = Position::vs(
        pmon("PFL 102", &["Darkness Energy"]),
        pmon("PFL 61", &[]).under_printings(["PFL 60"]), // Mega Sharpedo ex: 330 HP, Darkness, neutral to Darkness
    )
    .game();

    let mut heads = neutral.fork();
    heads.act(ATTACK_0);
    heads.resolve(&[HEADS]);
    assert_eq!(heads.damage(OPP), 30);

    neutral.act(ATTACK_0);
    neutral.resolve(&[TAILS]);
    assert_eq!(neutral.damage(OPP), 10);

    // Single hit: Weakness to Darkness doubles the full 30 on heads and 10 on tails.
    let mut weak = Position::vs(
        pmon("PFL 102", &["Darkness Energy"]),
        pmon("MEG 56", &[]).under_printings(["MEG 55", "MEG 54"]), // Alakazam: 140 HP, weak Darkness
    )
    .game();

    let mut weak_heads = weak.fork();
    weak_heads.act(ATTACK_0);
    weak_heads.resolve(&[HEADS]);
    assert_eq!(weak_heads.damage(OPP), 60);

    weak.act(ATTACK_0);
    weak.resolve(&[TAILS]);
    assert_eq!(weak.damage(OPP), 20);
}

#[test]
fn pfl_106_meowth_fury_swipes_counts_heads_and_zero_skips_hit() {
    let base = Position::vs(
        pmon("PFL 106", &["Psychic Energy", "Psychic Energy"]),
        pmon("PFL 61", &[])
            .under_printings(["PFL 60"])
            .tools(&["Punk Helmet"]), // 330 HP, Darkness, retaliates on >0 dmg
    )
    .game();

    for (coins, expected_opp, expected_self) in [
        ([TAILS, TAILS, TAILS], 0, 0),
        ([HEADS, TAILS, TAILS], 20, 40),
        ([HEADS, TAILS, HEADS], 40, 40),
        ([HEADS, HEADS, HEADS], 60, 40),
    ] {
        let mut g = base.fork();
        g.act(ATTACK_0);
        g.resolve(&coins);
        assert_eq!(g.damage(OPP), expected_opp, "coins={coins:?}");
        assert_eq!(g.damage(0), expected_self, "coins={coins:?}");
    }
}
