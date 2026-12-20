//! `ASC` card behavior tests.
use crate::test_harness::*;

use crate::traits::{TRAIT_ETHAN, TRAIT_MEGA};

#[test]
fn asc_11_wurmple_bug_bite_deals_twenty() {
    let mut g = Position::vs(
        pmon("ASC 11", &["Grass Energy"]),
        pmon("ASC 28", &[]).under_card(printed("ASC 27")),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_12_silcoon_multiplying_cocoon_benches_silcoon_or_cascoon_and_respects_gates() {
    let mut pos = Position::vs(
        pmon("ASC 11", &[]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    pos.hand[0] = vec![printed("ASC 12")];
    pos.deck[0] = vec![
        printed("ASC 11"), // Wurmple: excluded
        printed("ASC 12"), // Silcoon: eligible
        printed("ASC 14"), // Cascoon: eligible
    ];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(evolve("Silcoon", 0));
    assert_eq!(g.legal_actions(), [count(0), count(1)]);

    // Decline path skips search and shuffle.
    let mut declined = g.fork();
    declined.act(count(0));
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.slot_def(OWN_BENCH), None);
    assert_eq!(declined.deck_len(), deck_before);

    // Accept path offers only Silcoon and Cascoon (not Wurmple).
    g.act(count(1));
    assert_eq!(
        g.choices(),
        sorted(vec![pid("ASC", "12"), pid("ASC", "14")])
    );
    g.act(choose_def(pid("ASC", "14")));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("ASC", "14")));
    assert_eq!(g.deck_len(), deck_before - 1);

    // Full Bench suppresses the optional trigger.
    let mut full = Position::vs(
        pmon("ASC 11", &[]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    for i in 0..5 {
        full.board[OWN_BENCH + i] = pmon("ASC 11", &[]);
    }
    full.hand[0] = vec![printed("ASC 12")];
    full.deck[0] = vec![printed("ASC 14")];
    let mut g = full.game();
    g.act(evolve("Silcoon", 0));
    assert_eq!(g.view().phase, Phase::Main);

    // Empty deck suppresses the optional trigger.
    let mut empty = Position::vs(
        pmon("ASC 11", &[]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    empty.hand[0] = vec![printed("ASC 12")];
    empty.pad = Pad::Discard;
    let mut g = empty.game();
    g.act(evolve("Silcoon", 0));
    assert_eq!(g.view().phase, Phase::Main);
}

#[test]
fn asc_14_cascoon_trading_places_switches_or_noops_with_empty_bench() {
    let mut pos = Position::vs(
        pmon("ASC 14", &["Grass Energy"]).under_card(printed("ASC 11")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    pos.board[OWN_BENCH] = pmon("ASC 11", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), [OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.slot_def(0), Some(pid("ASC", "11")));
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("ASC", "14")));

    // Empty bench: attack still executes as a no-op and ends the turn.
    let mut g = Position::vs(
        pmon("ASC 14", &["Grass Energy"]).under_card(printed("ASC 11")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_def(0), Some(pid("ASC", "14")));
    assert_eq!(g.state.chooser(), Seat::P1);
}

#[test]
fn asc_17_grubbin_ambush_flips_for_forty_or_ten() {
    let base = Position::vs(
        pmon("ASC 17", &["Grass Energy", "Grass Energy"]),
        pmon("ASC 28", &[]).under_card(printed("ASC 27")),
    )
    .game();
    let mut heads = base.fork();
    heads.act(ATTACK_0);
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 40);

    let mut tails = base.fork();
    tails.act(ATTACK_0);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn asc_21_charmeleon_differs_from_pfl_12_and_hits_for_fifty() {
    let asc = def_of_printing("ASC", "21");
    let pfl = def_of_printing("PFL", "12");
    assert_eq!((asc.hp, asc.retreat_cost), (100, 1));
    assert_eq!((pfl.hp, pfl.retreat_cost), (110, 2));
    assert_ne!(asc.id, pfl.id);

    let mut g = Position::vs(
        pmon("ASC 21", &["Fire Energy", "Psychic Energy"]).under_card(printed("ASC 20")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn asc_23_ethans_slugma_has_ethan_trait_and_hits_for_twenty() {
    assert_ne!(def_of_printing("ASC", "23").trait_mask & TRAIT_ETHAN, 0);
    let mut g = Position::vs(
        pmon("ASC 23", &["Fire Energy"]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_24_ethans_magcargo_melt_away_and_lava_burst_cap_at_five() {
    assert_ne!(def_of_printing("ASC", "24").trait_mask & TRAIT_ETHAN, 0);
    assert_eq!(pid("ASC", "222"), pid("ASC", "24"));

    // Melt Away: free retreat with 0 Energy; blocked with only 1 Energy (cost 3).
    let mut pos = Position::vs(
        pmon("ASC 24", &[]).under_card(printed("ASC 23")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    pos.board[OWN_BENCH] = pmon("ASC 23", &[]);
    let free = pos.game();
    assert!(free.legal(retreat(OWN_BENCH)));

    let mut pos_paid = Position::vs(
        pmon("ASC 24", &["Fire Energy"]).under_card(printed("ASC 23")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    );
    pos_paid.board[OWN_BENCH] = pmon("ASC 23", &[]);
    let paid = pos_paid.game();
    assert!(!paid.legal(retreat(OWN_BENCH)));

    // Lava Burst: discard 0 -> 0 dmg, discard 2 -> 140 dmg, cap at 5 -> 350 dmg.
    let base = Position::vs(
        pmon("ASC 24", &["Fire Energy"; 6]).under_card(printed("ASC 23")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();

    let mut zero = base.fork();
    zero.act(ATTACK_0);
    zero.act(Action::Done);
    assert_eq!(zero.damage(OPP), 0);
    assert_eq!(zero.energy(0).len(), 6);

    let mut two = base.fork();
    two.act(ATTACK_0);
    two.act(choose("Fire Energy"));
    two.act(choose("Fire Energy"));
    two.act(Action::Done);
    assert_eq!(two.damage(OPP), 140);
    assert_eq!(two.energy(0).len(), 4);

    let mut five = base.fork();
    five.act(ATTACK_0);
    for _ in 0..5 {
        five.act(choose("Fire Energy"));
    }
    assert_eq!(five.damage(OPP), 350);
    assert_eq!(five.energy(0).len(), 1);
}

#[test]
fn asc_28_camerupt_roasting_burn_requires_burn_and_power_stomp_discards_two() {
    let mut unburned = Position::vs(
        pmon("ASC 28", &["Fire Energy"]).under_card(printed("ASC 27")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    unburned.act(ATTACK_0);
    assert_eq!(unburned.damage(OPP), 0);

    let mut burned = Position::vs(
        pmon("ASC 28", &["Fire Energy"]).under_card(printed("ASC 27")),
        pmon("ASC 31", &[])
            .under(&["Pignite", "Tepig"])
            .cond(COND_BURNED),
    )
    .game();
    burned.act(ATTACK_0);
    burned.flip(false);
    assert_eq!(burned.damage(OPP), 130);

    let mut stomp = Position::vs(
        pmon("ASC 28", &["Fire Energy"; 4]).under_card(printed("ASC 27")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    stomp.act(ATTACK_1);
    stomp.act(choose("Fire Energy"));
    stomp.act(choose("Fire Energy"));
    assert_eq!(stomp.damage(OPP), 170);
    assert_eq!(stomp.energy(0).len(), 2);
}

#[test]
fn asc_29_30_31_emboar_line_damage_burn_and_recoil() {
    let emboar_def = def_of_printing("ASC", "31");
    assert_eq!(emboar_def.prize_value, 3);
    assert_ne!(emboar_def.trait_mask & TRAIT_MEGA, 0);
    assert_eq!(pid("ASC", "273"), pid("ASC", "31"));

    let mut tepig = Position::vs(
        pmon("ASC 29", &["Fire Energy"]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    tepig.act(ATTACK_0);
    assert_eq!(tepig.damage(OPP), 20);

    let mut pignite = Position::vs(
        pmon("ASC 30", &["Fire Energy"; 3]).under_card(printed("ASC 29")),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    pignite.act(ATTACK_0);
    pignite.flip(false);
    assert_eq!(pignite.damage(OPP), 90);
    assert_ne!(pignite.conditions(OPP) & COND_BURNED, 0);

    let mut emboar = Position::vs(
        pmon("ASC 31", &["Fire Energy"; 3]).under(&["Pignite", "Tepig"]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    emboar.act(ATTACK_0);
    assert_eq!(emboar.damage(OPP), 320);
    assert_eq!(emboar.damage(0), 60);
}

#[test]
fn asc_34_salandit_ember_deals_thirty_and_discards_one_energy() {
    let mut g = Position::vs(
        pmon("ASC 34", &["Fire Energy"]),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 30);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.discard(), vec![id("Fire Energy")]);
}

#[test]
fn asc_36_scorbunny_quick_attack_coin_flip_and_reprint_alias() {
    assert_eq!(pid("ASC", "225"), pid("ASC", "36"));
    let mut g = Position::vs(pmon("ASC 36", &["Fire Energy"]), mon("Dunsparce", &[])).game();
    let mut tails = g.fork();
    tails.act(ATTACK_0);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 10);

    g.act(ATTACK_0);
    g.resolve(&[HEADS]);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_37_raboot_attacks() {
    let mut g = Position::vs(
        pmon("ASC 37", &["Fire Energy", "Fire Energy", "Fire Energy"])
            .under_card(printed("ASC 36")),
        mon("Lillie's Clefairy ex", &[]),
    )
    .game();
    let mut second = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    second.act(ATTACK_1);
    assert_eq!(second.damage(OPP), 60);
}

#[test]
fn asc_38_cinderace_ex_tera_shield_flare_strike_lock_and_garnet_volley() {
    // Tera bench shield: opposing bench snipe deals 0 to Benched Cinderace ex.
    let mut pos = Position::vs(pmon("ASC 54", &["Water Energy"]), mon("Dunsparce", &[]));
    pos.board[OPP_BENCH] = pmon("ASC 38", &[]);
    let mut snipe_g = pos.game();
    snipe_g.act(ATTACK_0);
    snipe_g.act(target(OPP_BENCH));
    assert_eq!(snipe_g.damage(OPP_BENCH), 0);

    // Flare Strike: 280 damage + locked during owner's next turn.
    let mut g = Position::vs(
        pmon(
            "ASC 38",
            &["Fire Energy", "Fighting Energy", "Darkness Energy"],
        )
        .under(&["Raboot", "Scorbunny"]),
        pmon("ASC 43", &[]).under(&["Croconaw", "Totodile"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 280);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(g.legal(ATTACK_1));

    // Garnet Volley: 180 damage to chosen Benched target.
    let mut pos2 = Position::vs(
        pmon(
            "ASC 38",
            &["Fire Energy", "Fighting Energy", "Darkness Energy"],
        )
        .under(&["Raboot", "Scorbunny"]),
        mon("Dunsparce", &[]),
    );
    pos2.board[OPP_BENCH] = mon("Lillie's Clefairy ex", &[]);
    let mut volley = pos2.game();
    volley.act(ATTACK_1);
    volley.act(target(OPP_BENCH));
    assert_eq!(volley.damage(OPP_BENCH), 180);
}

#[test]
fn asc_40_golduck_damp_locks_self_ko_and_hydro_pump_scales_water() {
    // Damp blocks Dusclops Cursed Blast while Golduck is in play.
    let mut pos = Position::vs(
        pmon(
            "ASC 40",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
        .under_card(printed("ASC 39")),
        mon("Dunsparce", &[]),
    );
    pos.board[OWN_BENCH] = mon("Dusclops", &[]);
    let damp_g = pos.game();
    assert!(!damp_g.legal(ability(OWN_BENCH)));

    // Hydro Pump: 60 + 20 * 2 = 100 damage with 2 Water Energy attached.
    let mut g = Position::vs(
        pmon(
            "ASC 40",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
        .under_card(printed("ASC 39")),
        mon("Lillie's Clefairy ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn asc_41_totodile_slight_intrusion_recoil() {
    let mut g = Position::vs(
        pmon("ASC 41", &["Water Energy", "Water Energy"]),
        mon("Dunsparce", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn asc_42_croconaw_crunch_discards_only_opp_active_on_heads() {
    let mut pos = Position::vs(
        pmon("ASC 42", &["Water Energy", "Water Energy"]).under_card(printed("ASC 41")),
        mon("Lillie's Clefairy ex", &["Psychic Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &["Water Energy"]);
    let mut g = pos.game();
    let mut tails = g.fork();

    tails.act(ATTACK_0);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 50);
    assert_eq!(tails.energy(OPP), vec![id("Psychic Energy")]);

    g.act(ATTACK_0);
    g.resolve(&[HEADS]);
    assert_eq!(g.damage(OPP), 50);
    assert!(g.energy(OPP).is_empty());
    assert_eq!(g.energy(OPP_BENCH), vec![id("Water Energy")]);
}

#[test]
fn asc_43_mega_feraligatr_ex_mortal_crunch_and_reprint_alias() {
    assert_eq!(pid("ASC", "274"), pid("ASC", "43"));
    // Undamaged target: 200 damage (370 HP target survives).
    let mut undamaged = Position::vs(
        pmon(
            "ASC 43",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
        .under(&["Croconaw", "Totodile"]),
        pmon("ASC 43", &[]).under(&["Croconaw", "Totodile"]),
    )
    .game();
    undamaged.act(ATTACK_0);
    assert_eq!(undamaged.damage(OPP), 200);

    // Damaged target: 400 damage (KOs 370 HP Mega Feraligatr ex for 3 Prizes).
    let mut damaged = Position::vs(
        pmon(
            "ASC 43",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
        .under(&["Croconaw", "Totodile"]),
        pmon("ASC 43", &[]).under(&["Croconaw", "Totodile"]).dmg(10),
    )
    .game();
    damaged.act(ATTACK_0);
    assert_eq!(damaged.view().own_prizes_len, 3);
}

#[test]
fn asc_44_sneasel_beset_locks_retreat_next_opp_turn() {
    let mut pos = Position::vs(
        pmon("ASC 44", &["Water Energy", "Water Energy"]),
        mon(
            "Lillie's Clefairy ex",
            &["Psychic Energy", "Psychic Energy"],
        ),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)));
}

#[test]
fn asc_45_weavile_hail_claw_discards_all_energy_and_paralyzes() {
    assert_eq!(pid("ASC", "228"), pid("ASC", "45"));
    let mut g = Position::vs(
        pmon(
            "ASC 45",
            &["Water Energy", "Water Energy", "Psychic Energy"],
        )
        .under_card(printed("ASC 44")),
        mon("Lillie's Clefairy ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 70);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.conditions(OPP) & COND_PARALYZED, COND_PARALYZED);
}

#[test]
fn asc_49_ns_vanillite_call_for_family_and_empty_guards() {
    let mut pos = Position::vs(pmon("ASC 49", &["Psychic Energy"]), mon("Dunsparce", &[]));
    pos.deck[0] = vec![printed("ASC 52"), printed("ASC 55")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("ASC", "52")));
    g.act(choose_def(pid("ASC", "55")));
    g.settle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("ASC", "52")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("ASC", "55")));
}

#[test]
fn asc_50_ns_vanillish_sheer_cold_locks_defender_attacks() {
    let mut g = Position::vs(
        pmon(
            "ASC 50",
            &["Water Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under_card(printed("ASC 49")),
        pmon("ASC 44", &["Water Energy", "Water Energy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn asc_51_ns_vanilluxe_snow_coating_and_blizzard() {
    // Snow Coating doubles counters on Active and Bench (0 stays 0).
    let mut pos = Position::vs(
        pmon("ASC 51", &["Psychic Energy", "Psychic Energy"])
            .under(&["N's Vanillish", "N's Vanillite"]),
        mon("Lillie's Clefairy ex", &[]).dmg(20),
    );
    pos.board[OPP_BENCH] = mon("Lillie's Clefairy ex", &[]).dmg(50);
    pos.board[OPP_BENCH + 1] = mon("Dunsparce", &[]);
    let mut sc = pos.game();
    sc.act(ATTACK_0);
    sc.act(target(OPP));
    sc.act(target(OPP_BENCH));
    sc.act(target(OPP_BENCH + 1));
    assert_eq!(sc.damage(OPP), 40);
    assert_eq!(sc.damage(OPP_BENCH), 100);
    assert_eq!(sc.damage(OPP_BENCH + 1), 0);

    // Blizzard: 120 to Active, 10 to each Benched (Tera bench shield blocks damage).
    let mut pos2 = Position::vs(
        pmon(
            "ASC 51",
            &["Water Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under(&["N's Vanillish", "N's Vanillite"]),
        mon("Lillie's Clefairy ex", &[]),
    );
    pos2.board[OPP_BENCH] = mon("Dunsparce", &[]);
    pos2.board[OPP_BENCH + 1] = pmon("ASC 38", &[]);
    let mut bz = pos2.game();
    bz.act(ATTACK_1);
    assert_eq!(bz.damage(OPP), 120);
    assert_eq!(bz.damage(OPP_BENCH), 10);
    assert_eq!(bz.damage(OPP_BENCH + 1), 0);
}

#[test]
fn asc_52_snom_icicle() {
    let mut g = Position::vs(pmon("ASC 52", &["Water Energy"]), mon("Dunsparce", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_53_frosmoth_alluring_wings_and_cold_cyclone() {
    let mut pos = Position::vs(
        pmon("ASC 53", &["Water Energy", "Water Energy"]),
        mon("Lillie's Clefairy ex", &[]),
    );
    pos.board[OWN_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    let h0 = g.hand().len();
    let oh0 = g.opp_view().own_hand.len();
    g.act(ability(0));
    assert_eq!(g.hand().len(), h0 + 1);
    assert_eq!(g.opp_view().own_hand.len(), oh0 + 1);
    assert!(!g.legal(ability(0)));

    // Cold Cyclone: 90 damage and moves 1 Water Energy from Frosmoth to Bench.
    g.act(ATTACK_0);
    g.act(target(0));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.energy(0), vec![id("Water Energy")]);
    assert_eq!(g.energy(OWN_BENCH), vec![id("Water Energy")]);
}

#[test]
fn asc_54_glastrier_ice_shot_and_frosty_typhoon_lock() {
    let mut pos = Position::vs(
        pmon("ASC 54", &["Water Energy", "Water Energy", "Water Energy"]),
        mon("Lillie's Clefairy ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    let mut ice_shot = g.fork();
    ice_shot.act(ATTACK_0);
    ice_shot.act(target(OPP_BENCH));
    assert_eq!(ice_shot.damage(OPP), 20);
    assert_eq!(ice_shot.damage(OPP_BENCH), 20);

    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_1));
    assert!(g.legal(ATTACK_0));
}

#[test]
fn asc_55_pikachu_attacks() {
    let mut g = Position::vs(
        pmon("ASC 55", &["Lightning Energy", "Psychic Energy"]),
        mon("Dunsparce", &[]),
    )
    .game();
    let mut second = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    second.act(ATTACK_1);
    assert_eq!(second.damage(OPP), 30);
}

#[test]
fn asc_56_raichu_quick_blow_and_strong_volt() {
    let mut g = Position::vs(
        pmon(
            "ASC 56",
            &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
        )
        .under_card(printed("ASC 55")),
        mon("Lillie's Clefairy ex", &[]),
    )
    .game();
    let mut heads = g.fork();
    let mut tails = g.fork();
    heads.act(ATTACK_0);
    heads.resolve(&[HEADS]);
    assert_eq!(heads.damage(OPP), 70);
    tails.act(ATTACK_0);
    tails.resolve(&[TAILS]);
    assert_eq!(tails.damage(OPP), 20);

    g.act(ATTACK_1);
    g.act(choose("Lightning Energy"));
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.energy(0), ids(&["Lightning Energy", "Psychic Energy"]));
}

#[test]
fn asc_58_voltorb_ex_hundred_hitting_ball() {
    let mut g = Position::vs(
        pmon(
            "ASC 58",
            &["Psychic Energy", "Psychic Energy", "Psychic Energy"],
        ),
        pmon("ASC 31", &[]).under(&["Pignite", "Tepig"]),
    )
    .game();
    let mut zero = g.fork();
    zero.act(ATTACK_0);
    zero.resolve(&[TAILS]);
    assert_eq!(zero.damage(OPP), 100);

    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, TAILS]);
    assert_eq!(g.damage(OPP), 300);
}

#[test]
fn asc_63_helioptile_zap_kick() {
    let mut g = Position::vs(
        pmon("ASC 63", &["Lightning Energy", "Psychic Energy"]),
        mon("Dunsparce", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn asc_65_charjabug_static_shock_deals_60() {
    let mut g = Position::vs(
        pmon("ASC 65", &["Lightning Energy"; 2]).under_card(printed("ASC 17")),
        mon("Groudon", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn asc_66_vikavolt_volt_switch_requires_lightning_bench_and_sparking_strike_hits_240() {
    let mut pos = Position::vs(
        pmon("ASC 66", &["Lightning Energy"; 2]).under(&["Charjabug", "Grubbin"]),
        mon("Groudon", &[]),
    );
    pos.board[OWN_BENCH] = pmon("ASC 65", &[]);
    pos.board[OWN_BENCH + 1] = pmon("ASC 68", &[]);
    pos.board[OWN_BENCH + 2] = pmon("ASC 74", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.slot_choices(), vec![OWN_BENCH, OWN_BENCH + 1]);
    assert!(!g.legal(target(OWN_BENCH + 2)));
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.slot_def(0), Some(pid("ASC", "68")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("ASC", "66")));

    // Non-Lightning-only bench: deals 90 and stays Active.
    let mut no_l = Position::vs(
        pmon("ASC 66", &["Lightning Energy"]).under(&["Charjabug", "Grubbin"]),
        mon("Groudon", &[]),
    );
    no_l.board[OWN_BENCH] = pmon("ASC 74", &[]);
    let mut g = no_l.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.slot_def(0), Some(pid("ASC", "66")));

    // Sparking Strike deals 240.
    let mut g = Position::vs(
        pmon("ASC 66", &["Lightning Energy"; 4]).under(&["Charjabug", "Grubbin"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 240);
}

#[test]
fn asc_68_hops_pincurchin_ex_counterattack_quills_and_spiky_thunder() {
    // Non-KO hit from opposing attacker places 3 damage counters on attacker.
    let mut g = Position::vs(
        pmon("ASC 68", &["Lightning Energy"; 3]),
        pmon("DLR 53", &["Fighting Energy"; 2]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(g.hand().len(), 2);

    // On opponent's turn, attacking Active Hop's Pincurchin ex triggers 3 counters on attacker (even on KO).
    let mut ko_pos = Position::vs(
        pmon("ASC 68", &[]).dmg(170),
        pmon("DLR 53", &["Fighting Energy"; 2]),
    );
    ko_pos.board[OWN_BENCH] = pmon("ASC 74", &[]);
    let mut g = ko_pos.game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0); // 40 * 2 (Fighting weakness) = 80 KO
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn asc_73_miraidon_ex_tera_shield_and_hadron_spark() {
    // Hadron Spark vs non-ex deals 120.
    let mut g = Position::vs(
        pmon("ASC 73", &["Lightning Energy"; 3]),
        mon("Groudon", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);

    // Hadron Spark vs ex deals 240.
    let mut g = Position::vs(
        pmon("ASC 73", &["Lightning Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 240);

    // Slashing Claw deals 40.
    let mut g = Position::vs(pmon("ASC 73", &["Lightning Energy"]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn asc_74_clefairy_moon_kick_deals_40() {
    let mut g = Position::vs(pmon("ASC 74", &["Psychic Energy"; 2]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn asc_75_clefable_metronome_copies_opp_active_attack() {
    let mut g = Position::vs(
        pmon("ASC 75", &["Psychic Energy"; 2]).under_card(printed("ASC 74")),
        pmon("ASC 87", &[]),
    )
    .game();
    g.act(ATTACK_0);
    // Ralts has 2 attacks: 0 = Collect (draw 1), 1 = Headbutt (10).
    let mut draw_branch = g.fork();
    draw_branch.act(count(0));
    assert_eq!(draw_branch.hand().len(), 1);
    assert_eq!(draw_branch.damage(OPP), 0);

    g.act(count(1));
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.hand().len(), 0);
}

#[test]
fn asc_77_team_rockets_exeggcute_focused_wish_coin_flip() {
    let mut g = Position::vs(pmon("ASC 77", &["Psychic Energy"]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    let mut tails = g.fork();
    g.flip(true);
    assert_eq!(g.damage(OPP), 30);
    tails.flip(false);
    assert_eq!(tails.damage(OPP), 10);
}

#[test]
fn asc_80_togepi_pound_deals_30() {
    let mut g = Position::vs(pmon("ASC 80", &["Psychic Energy"; 2]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn asc_81_togetic_draining_kiss_deals_30_and_heals_30() {
    let mut g = Position::vs(
        pmon("ASC 81", &["Psychic Energy"; 2])
            .under_card(printed("ASC 80"))
            .dmg(50),
        mon("Groudon", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn asc_85_misdreavus_ascension_evolves_from_deck_and_shuffles() {
    let mut pos = Position::vs(
        pmon("ASC 85", &["Psychic Energy"]).entered(3),
        mon("Groudon", &[]),
    );
    pos.deck[0] = vec![printed("ASC 86")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&pid("ASC", "86")));
    g.act(choose_def(pid("ASC", "86")));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.slot_def(0), Some(pid("ASC", "86")));
}

#[test]
fn asc_86_mismagius_assassins_magic_requires_special_condition() {
    // No Special Condition: deals 60, no bench counters.
    let mut pos = Position::vs(
        pmon("ASC 86", &["Psychic Energy"; 2]).under_card(printed("ASC 85")),
        mon("Groudon", &[]),
    );
    pos.board[OPP_BENCH] = pmon("ASC 74", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // Poisoned Active (even if knocked out by 60): places 6 counters on chosen opp Bench.
    let mut ko_pos = Position::vs(
        pmon("ASC 86", &["Psychic Energy"; 2]).under_card(printed("ASC 85")),
        pmon("ASC 74", &[]).cond(COND_POISONED),
    );
    ko_pos.board[OPP_BENCH] = pmon("ASC 80", &[]);
    ko_pos.board[OPP_BENCH + 1] = pmon("ASC 81", &[]);
    let mut g = ko_pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.damage(OPP_BENCH + 1), 60);
}

#[test]
fn asc_87_ralts_collect_and_headbutt() {
    let mut g = Position::vs(pmon("ASC 87", &["Psychic Energy"]), mon("Groudon", &[])).game();
    let mut headbutt = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 1);
    assert_eq!(g.damage(OPP), 0);

    headbutt.act(ATTACK_1);
    assert_eq!(headbutt.damage(OPP), 10);
}

#[test]
fn asc_88_kirlia_call_sign_searches_up_to_3_creatures_and_empty_deck_noops() {
    let mut pos = Position::vs(
        pmon("ASC 88", &["Psychic Energy"]).under_card(printed("ASC 87")),
        mon("Groudon", &[]),
    );
    pos.deck[0] = vec![
        printed("ASC 87"),
        printed("ASC 89"),
        printed("ASC 74"),
        printed("ASC 93"),
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("ASC", "87")));
    g.act(choose_def(pid("ASC", "89")));
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(
        sorted(g.hand()),
        sorted(vec![pid("ASC", "87"), pid("ASC", "89")])
    );

    // Empty deck skips search and shuffle.
    let mut empty = Position::vs(
        pmon("ASC 88", &["Psychic Energy"]).under_card(printed("ASC 87")),
        mon("Groudon", &[]),
    );
    empty.pad = Pad::Discard;
    let mut g = empty.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(g.hand().is_empty());
}

#[test]
fn asc_89_mega_gardevoir_ex_overflowing_wishes_and_mega_symphonia() {
    let mut pos = Position::vs(
        pmon("ASC 89", &["Psychic Energy"]).under(&["Kirlia", "Ralts"]),
        mon("Groudon", &[]),
    );
    pos.board[OWN_BENCH] = pmon("ASC 87", &[]);
    pos.board[OWN_BENCH + 1] = pmon("ASC 74", &[]);
    pos.deck[0] = vec![card("Psychic Energy"), card("Psychic Energy")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OWN_BENCH));
    g.act(target(OWN_BENCH + 1));
    g.act(choose("Psychic Energy"));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(OWN_BENCH), vec![id("Psychic Energy")]);
    assert_eq!(g.energy(OWN_BENCH + 1), vec![id("Psychic Energy")]);

    // Empty bench skips search and shuffle.
    let mut no_bench = Position::vs(
        pmon("ASC 89", &["Psychic Energy"]).under(&["Kirlia", "Ralts"]),
        mon("Groudon", &[]),
    );
    no_bench.deck[0] = vec![card("Psychic Energy")];
    let mut g = no_bench.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);

    // Mega Symphonia counts Psychic Energy across all own creatures (3 * 50 = 150).
    let mut sym = Position::vs(
        pmon("ASC 89", &["Psychic Energy"]).under(&["Kirlia", "Ralts"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    sym.board[OWN_BENCH] = pmon("ASC 87", &["Psychic Energy"; 2]);
    let mut g = sym.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn asc_90_shuppet_spooky_shot_deals_20() {
    let mut g = Position::vs(pmon("ASC 90", &["Psychic Energy"]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_93_swirlix_ram_deals_20() {
    let mut g = Position::vs(pmon("ASC 93", &["Psychic Energy"]), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_94_slurpuff_tackle_and_magical_shot() {
    let mut g = Position::vs(
        pmon("ASC 94", &["Psychic Energy"; 2]).under_card(printed("ASC 93")),
        mon("Groudon", &[]),
    )
    .game();
    let mut second = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    second.act(ATTACK_1);
    assert_eq!(second.damage(OPP), 70);
}

#[test]
fn asc_98_spectrier_spooky_shot_and_phantasmal_barrage() {
    let mut g = Position::vs(pmon("ASC 98", &["Psychic Energy"]), mon("Genesect ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    let mut pos = Position::vs(
        pmon(
            "ASC 98",
            &["Psychic Energy", "Psychic Energy", "Fighting Energy"],
        ),
        mon("Genesect ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Genesect ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert!(g.energy(0).is_empty());
    assert_eq!(g.damage(OPP_BENCH), 120);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn asc_100_team_rockets_diglett_mills_per_heads_until_tails() {
    // 0 heads -> 0 milled (opponent then draws 1 for turn start).
    let mut pos = Position::vs(
        pmon("ASC 100", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    );
    pos.deck[1] = cards(&["Honedge", "Wooloo", "Minccino", "Beldum"]);
    let mut g = pos.game();
    let opp_deck = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    g.resolve(&[TAILS]);
    assert_eq!(g.opp_view().own_deck_len, opp_deck - 1);
    assert!(g.opp_view().own_discard.is_empty());

    // 3 heads then tails -> 3 milled from top (opponent then draws 1 for turn start).
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, HEADS, TAILS]);
    assert_eq!(g.opp_view().own_deck_len, opp_deck - 3 - 1);
    assert_eq!(
        sorted(g.opp_view().own_discard),
        ids(&["Honedge", "Wooloo", "Minccino"])
    );

    // More heads than remaining deck cards clamps cleanly at empty deck.
    let mut small = Position::vs(
        pmon("ASC 100", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    );
    small.pad = Pad::Discard;
    small.deck[1] = cards(&["Honedge", "Wooloo"]);
    let mut g = small.game();
    g.act(ATTACK_0);
    g.resolve(&[HEADS, HEADS, HEADS, HEADS, TAILS]);
    assert_eq!(g.opp_view().own_deck_len, 0);
}

#[test]
fn asc_102_hitmontop_shuffles_hand_and_draws_six_or_low_kick() {
    let mut pos = Position::vs(
        pmon("ASC 102", &["Fighting Energy", "Psychic Energy"]),
        mon("Genesect ex", &[]),
    );
    pos.hand[0] = cards(&["Honedge", "Wooloo"]);
    let mut g = pos.game();
    let total_before = g.hand().len() + usize::from(g.deck_len());
    g.act(ATTACK_0);
    g.shuffle();
    assert_eq!(g.hand().len(), 6);
    assert_eq!(g.hand().len() + usize::from(g.deck_len()), total_before);

    // Low Kick deals 50.
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);

    // Empty hand still shuffles deck and draws 6.
    let empty_hand = Position::vs(
        pmon("ASC 102", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    );
    let mut g = empty_hand.game();
    assert!(g.hand().is_empty());
    g.act(ATTACK_0);
    g.shuffle();
    assert_eq!(g.hand().len(), 6);
}

#[test]
fn asc_103_meditite_collect_and_gentle_slap() {
    let mut g = Position::vs(
        pmon("ASC 103", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 1);

    let mut g = Position::vs(
        pmon("ASC 103", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn asc_104_medicham_seventh_kick_requires_exact_seven_cards() {
    for (hand_size, expected) in [(6, 0), (7, 150), (8, 0)] {
        let mut pos = Position::vs(
            pmon("ASC 104", &["Fighting Energy"]).under(&["Meditite"]),
            mon("Genesect ex", &[]),
        );
        pos.hand[0] = vec![card("Psychic Energy"); hand_size];
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "hand_size={hand_size}");
    }
}

#[test]
fn asc_107_regirock_ex_regi_charge_and_giant_rock() {
    assert_eq!(
        lookup_card(&PrintingId::new("ASC", "107"))
            .unwrap()
            .prize_value,
        2
    );

    // Regi Charge attaches up to 2 Basic Fighting Energy from discard (ignores Psychic).
    let mut pos = Position::vs(
        pmon("ASC 107", &["Psychic Energy"]),
        mon("Genesect ex", &[]),
    );
    pos.discard[0] = cards(&[
        "Fighting Energy",
        "Fighting Energy",
        "Fighting Energy",
        "Psychic Energy",
    ]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Fighting Energy"]));
    g.act(choose("Fighting Energy"));
    g.act(choose("Fighting Energy"));
    assert_eq!(
        g.energy(0),
        ids(&["Psychic Energy", "Fighting Energy", "Fighting Energy"])
    );

    // Giant Rock: 140 vs Basic, 280 vs Stage 2.
    let mut g = Position::vs(
        pmon("ASC 107", &["Fighting Energy"; 4]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);

    let mut g = Position::vs(
        pmon("ASC 107", &["Fighting Energy"; 4]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 280);
}

#[test]
fn asc_108_groudon_hammer_in_and_megaton_fall_recoil() {
    let mut g = Position::vs(
        pmon("ASC 108", &["Fighting Energy"; 4]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    assert_eq!(g.damage(0), 0);

    let mut g = Position::vs(
        pmon("ASC 108", &["Fighting Energy"; 4]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.damage(0), 30);
}

#[test]
fn asc_114_stunfisk_ex_big_bite_lock_and_flopping_trap_bonus() {
    assert_eq!(
        lookup_card(&PrintingId::new("ASC", "114"))
            .unwrap()
            .prize_value,
        2
    );

    // Big Bite deals 30 and locks opponent's retreat during opponent's next turn.
    let mut pos = Position::vs(
        pmon("ASC 114", &["Fighting Energy"]),
        mon("Honedge", &["Metal Energy"; 2]),
    );
    pos.board[OPP_BENCH] = mon("Wooloo", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().active_seat, Seat::P1);
    g.settle();
    assert!(!g.legal(retreat(OPP_BENCH)));

    // Flopping Trap: 100 undamaged, 200 damaged.
    let mut g = Position::vs(
        pmon("ASC 114", &["Fighting Energy"; 3]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);

    let mut g = Position::vs(
        pmon("ASC 114", &["Fighting Energy"; 3]).dmg(10),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 200);
}

#[test]
fn asc_115_pancham_reckless_charge_deals_recoil() {
    let mut g = Position::vs(
        pmon("ASC 115", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.damage(0), 10);
}

#[test]
fn asc_116_mega_hawlucha_ex_survives_lethal_on_heads_and_discards_stadium() {
    let entry = lookup_card(&PrintingId::new("ASC", "116")).unwrap();
    assert_eq!(entry.prize_value, 3);
    assert_ne!(entry.trait_mask & crate::traits::TRAIT_MEGA, 0);

    // Somersault Dive without Stadium: 120.
    let mut g = Position::vs(
        pmon("ASC 116", &["Fighting Energy"; 3]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    // Somersault Dive with Stadium: 260 and discards Stadium.
    let mut pos = Position::vs(
        pmon("ASC 116", &["Fighting Energy"; 3]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    );
    pos.stadium = Some((card("Jamming Tower"), Seat::P1));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 260);
    assert!(g.view().stadium.is_none());

    // Tenacious Body: lethal attack damage (260 >= 250 HP); heads leaves 10 HP, tails KOs for 3 Prizes.
    let mut pos = Position::vs(
        pmon("DRI 104", &["Fighting Energy"; 2]).under(&["Cynthia's Gabite", "Cynthia's Gible"]),
        pmon("ASC 116", &[]),
    );
    pos.board[OPP_BENCH] = mon("Honedge", &[]);
    let mut survive = pos.game();
    let prizes_before = survive.view().own_prizes_len;
    survive.act(ATTACK_1);
    survive.flip(true);
    assert_eq!(survive.damage(OPP), 240);
    assert_eq!(survive.view().own_prizes_len, prizes_before);

    let mut ko = pos.game();
    ko.act(ATTACK_1);
    ko.flip(false);
    assert!(ko.view().board[OPP].is_none());
    assert_eq!(ko.view().own_prizes_len, prizes_before - 3);
}

#[test]
fn asc_118_rolycoly_mud_slap() {
    let mut g = Position::vs(
        pmon("ASC 118", &["Fighting Energy"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn asc_119_carkol_guard_press_reduces_next_attack_damage() {
    let mut g = Position::vs(
        pmon("ASC 119", &["Fighting Energy"; 3]).under(&["Rolycoly"]),
        pmon("ASC 108", &["Fighting Energy"; 3]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.view().active_seat, Seat::P1);
    g.settle();
    g.act_p1(ATTACK_0); // 80 - 20 = 60
    assert_eq!(g.damage(0), 60);

    // Power Gem deals 60.
    let mut g = Position::vs(
        pmon("ASC 119", &["Fighting Energy"; 3]).under(&["Rolycoly"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn asc_120_coalossal_tar_cannon_gate_and_bulky_bump() {
    // 9 Basic Fighting Energy in discard -> Tar Cannon does nothing (no target prompt).
    let mut pos = Position::vs(
        pmon("ASC 120", &["Fighting Energy"; 4]).under(&["Carkol", "Rolycoly"]),
        mon("Genesect ex", &[]),
    );
    pos.board[OPP_BENCH] = mon("Genesect ex", &[]);
    pos.discard[0] = vec![card("Fighting Energy"); 9];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.damage(OPP_BENCH), 0);

    // 10 Basic Fighting Energy in discard -> Tar Cannon snipes Bench for 140 (no W/R).
    pos.discard[0].push(card("Fighting Energy"));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), vec![OPP, OPP_BENCH]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP_BENCH), 140);
    assert_eq!(g.damage(OPP), 0);

    // Bulky Bump deals 220 and discards 3 Energy units from self.
    let mut g = Position::vs(
        pmon("ASC 120", &["Fighting Energy"; 4]).under(&["Carkol", "Rolycoly"]),
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
    )
    .game();
    g.act(ATTACK_1);
    for _ in 0..3 {
        g.act(choose("Fighting Energy"));
    }
    assert_eq!(g.damage(OPP), 220);
    assert_eq!(g.energy(0).len(), 1);
}

#[test]
fn asc_123_gastly_petty_grudge() {
    let mut g = Position::vs(
        pmon("ASC 123", &["Darkness Energy"]),
        mon("Genesect ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn asc_128_poochyena_gnaw_off_coin_flip_single_hit() {
    for (heads, expected) in [(true, 50), (false, 30)] {
        let mut g = Position::vs(
            pmon("ASC 128", &["Darkness Energy", "Darkness Energy"]),
            pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
        )
        .game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn asc_129_mightyena_kick_away_opponent_chooses_replacement_and_sharp_fang() {
    let mut pos = Position::vs(
        pmon("ASC 129", &["Darkness Energy"; 3]).under_card(printed("ASC 128")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.board[OPP_BENCH] = pmon("ASC 150", &[]);
    pos.board[OPP_BENCH + 1] = pmon("ASC 151", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.state.chooser(), Seat::P1);
    assert_eq!(g.slot_choices(), vec![OPP_BENCH, OPP_BENCH + 1]);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(pid("ASC", "151")));

    // Sharp Fang deals flat 130 (no W/R on Dragon).
    let mut g = Position::vs(
        pmon("ASC 129", &["Darkness Energy"; 3]).under_card(printed("ASC 128")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    // Reprint alias ASC 243 resolves to ASC 129.
    assert_eq!(pid("ASC", "243"), pid("ASC", "129"));
}

#[test]
fn asc_130_131_132_galarian_zigzagoon_line_and_obstagoon_attacks() {
    // Evolution chain + vanilla attacks.
    let mut pos = Position::vs(
        pmon("ASC 130", &["Darkness Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.hand[0] = vec![printed("ASC 131")];
    let mut g = pos.game();
    assert!(g.legal(Action::Evolve {
        def_id: pid("ASC", "131"),
        slot: 0
    }));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);

    let mut pos = Position::vs(
        pmon("ASC 131", &["Darkness Energy"; 2]).under_card(printed("ASC 130")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.hand[0] = vec![printed("ASC 132")];
    let mut g = pos.game();
    assert!(g.legal(Action::Evolve {
        def_id: pid("ASC", "132"),
        slot: 0
    }));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);

    // Scarring Shout: 70 per damage counter on opponent Active.
    for (prior, expected) in [(0, 0), (30, 210)] {
        let mut g = Position::vs(
            pmon("ASC 132", &["Darkness Energy"; 3])
                .under(&["Galarian Zigzagoon", "Galarian Linoone"]),
            pmon("ASC 152", &[])
                .under(&["Dragonair", "Dratini"])
                .dmg(prior),
        )
        .game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), prior + expected);
    }

    // Punk Smash: 160 and discards exactly 1 Energy card.
    let mut g = Position::vs(
        pmon(
            "ASC 132",
            &["Darkness Energy", "Fire Energy", "Water Energy"],
        )
        .under(&["Galarian Zigzagoon", "Galarian Linoone"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 160);
    assert_eq!(g.energy(0).len(), 2);
    assert!(g.discard().contains(&id("Fire Energy")));
    assert_eq!(pid("ASC", "245"), pid("ASC", "132"));
}

#[test]
fn asc_134_scraggy_knock_off_discards_random_opp_card() {
    let mut pos = Position::vs(
        pmon("ASC 134", &["Darkness Energy"; 2]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.hand[1] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    g.chance(0);
    assert_eq!(g.view().opp_discard.len(), 1);
    assert_eq!(g.view().opp_hand_len, 2);

    // Empty opponent hand still deals 20 without hanging.
    let mut g = Position::vs(
        pmon("ASC 134", &["Darkness Energy"; 2]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.view().opp_discard.len(), 0);
}

#[test]
fn asc_135_mega_scrafty_ex_retaliates_even_on_ko_and_outlaw_leg() {
    // 3 Prizes, Mega trait, Rule Box.
    let def = def_of("Mega Scrafty ex");
    assert_eq!(def.prize_value, 3);
    assert!(def.has_rule_box);

    // Counterattacking Crest places 5 counters on attacker when damaged (non-KO).
    let mut g = Position::vs(
        pmon("ASC 135", &[]).under_card(printed("ASC 134")),
        pmon(
            "ASC 153",
            &["Fire Energy", "Lightning Energy", "Metal Energy"],
        ),
    )
    .game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 130);
    assert_eq!(g.damage(OPP), 50);

    // Counterattacking Crest also fires when Mega Scrafty ex is Knocked Out.
    let mut pos = Position::vs(
        pmon("ASC 135", &[]).under_card(printed("ASC 134")),
        pmon(
            "ASC 152",
            &["Water Energy", "Lightning Energy", "Lightning Energy"],
        )
        .under(&["Dragonair", "Dratini"]),
    );
    pos.board[OWN_BENCH] = pmon("ASC 134", &[]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    g.act_p1(choose("Lightning Energy"));
    g.act_p1(choose("Lightning Energy"));
    assert_eq!(g.damage(OPP), 50);

    // Outlaw Leg deals 160, discards 1 random card from opp hand, and discards top opp deck card.
    let mut pos = Position::vs(
        pmon("ASC 135", &["Darkness Energy"; 3]).under_card(printed("ASC 134")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.hand[1] = cards(&["Fire Energy"]);
    pos.deck[1] = cards(&["Water Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 160);
    g.chance(0);
    assert!(g.view().opp_discard.contains(&id("Fire Energy")));
    assert!(g.view().opp_discard.contains(&id("Water Energy")));
    assert_eq!(g.view().opp_deck_len, 0);
    assert_eq!(pid("ASC", "270"), pid("ASC", "135"));
    assert_eq!(pid("ASC", "285"), pid("ASC", "135"));
}

#[test]
fn asc_138_139_vullaby_and_mandibuzz_ex_bone_shot_wr_and_vulture_claw() {
    let mut g = Position::vs(
        pmon("ASC 138", &["Darkness Energy"; 2]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    // Mandibuzz ex Bone Shot applies Weakness on Active (Hop's Trevenant, Psychic 140 HP,
    // weak to Darkness: 50 -> 100) but NOT on Bench (stays 50).
    for (slot, expected) in [(OPP, 100), (OPP_BENCH, 50)] {
        let mut pos = Position::vs(
            pmon("ASC 139", &["Darkness Energy"; 2]).under_card(printed("ASC 138")),
            pmon("ASC 96", &[]).under_card(printed("ASC 95")),
        );
        pos.board[OPP_BENCH] = pmon("ASC 96", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(slot));
        assert_eq!(g.damage(slot), expected);
    }

    // Vulture Claw deals 160 and discards a random card from opp hand.
    let mut pos = Position::vs(
        pmon("ASC 139", &["Darkness Energy"; 3]).under_card(printed("ASC 138")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.hand[1] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 160);
    g.chance(0);
    assert_eq!(g.view().opp_discard, vec![id("Metal Energy")]);
}

#[test]
fn asc_141_hoopa_filch_and_knuckle_impact_self_lock() {
    let mut pos = Position::vs(
        pmon("ASC 141", &["Darkness Energy"; 3]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), 2);

    let mut g = Position::vs(
        pmon("ASC 141", &["Darkness Energy"; 3]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
}

#[test]
fn asc_144_mawile_call_for_family_and_bite() {
    let mut pos = Position::vs(
        pmon("ASC 144", &["Metal Energy"; 3]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.deck[0] = vec![printed("ASC 146"), printed("ASC 150"), printed("ASC 147")];
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done));
    assert!(!g.choices().contains(&pid("ASC", "147")));
    g.act(choose_def(pid("ASC", "146")));
    g.act(choose_def(pid("ASC", "150")));
    g.shuffle();
    assert_eq!(g.slot_def(OWN_BENCH), Some(pid("ASC", "146")));
    assert_eq!(g.slot_def(OWN_BENCH + 1), Some(pid("ASC", "150")));

    // Bite deals 90.
    let mut g = Position::vs(
        pmon("ASC 144", &["Metal Energy"; 3]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(pid("ASC", "246"), pid("ASC", "144"));
}

#[test]
fn asc_145_registeel_ex_regi_charge_and_protecting_steel() {
    let mut pos = Position::vs(
        pmon("ASC 145", &["Metal Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.discard[0] = cards(&["Metal Energy", "Metal Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&id("Metal Energy")));
    assert!(!g.choices().contains(&id("Fire Energy")));
    g.act(choose("Metal Energy"));
    g.act(choose("Metal Energy"));
    assert_eq!(g.energy(0).len(), 3);

    // Protecting Steel reduces next incoming attack by 50 (after W/R).
    let mut g = Position::vs(
        pmon("ASC 145", &["Metal Energy"; 4]),
        pmon(
            "ASC 153",
            &["Fire Energy", "Lightning Energy", "Metal Energy"],
        )
        .tools(&["Hero's Cape"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    g.act_p1(ATTACK_1);
    // Rayquaza Dragon Claw hits for 130 -> 80 after -50.
    assert_eq!(g.damage(0), 80);
}

#[test]
fn asc_146_147_pawniard_push_down_and_bisharp_rapid_draw() {
    let mut pos = Position::vs(
        pmon("ASC 146", &["Metal Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.board[OPP_BENCH] = pmon("ASC 150", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
    assert_eq!(g.state.chooser(), Seat::P1);
    g.act_p1(target(OPP_BENCH));
    assert_eq!(g.slot_def(OPP), Some(pid("ASC", "150")));

    let mut pos = Position::vs(
        pmon("ASC 147", &["Metal Energy"]).under_card(printed("ASC 146")),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.deck[0] = cards(&["Metal Energy", "Fire Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.hand().len(), 2);
}

#[test]
fn asc_153_rayquaza_breakthrough_assault_and_dragon_claw() {
    for (moved, expected) in [(false, 20), (true, 110)] {
        let mut body = pmon(
            "ASC 153",
            &["Fire Energy", "Lightning Energy", "Metal Energy"],
        );
        body.moved_to_active_this_turn = moved;
        let mut g =
            Position::vs(body, pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"])).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut g = Position::vs(
        pmon(
            "ASC 153",
            &["Fire Energy", "Lightning Energy", "Metal Energy"],
        ),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 130);
}

#[test]
fn asc_156_noibat_knickknack_carrying_and_bite() {
    let mut pos = Position::vs(
        pmon("ASC 156", &["Psychic Energy", "Darkness Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.deck[0] = cards(&["Air Balloon", "Fire Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.choices().contains(&id("Air Balloon")));
    assert!(!g.choices().contains(&id("Fire Energy")));
    g.act(choose("Air Balloon"));
    g.shuffle();
    assert_eq!(g.revealed(), vec![id("Air Balloon")]);
    assert!(g.hand().contains(&id("Air Balloon")));

    // Empty deck is a no-op with no shuffle.
    let mut pos = Position::vs(
        pmon("ASC 156", &["Psychic Energy", "Darkness Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    );
    pos.deck[1] = cards(&["Fire Energy"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.view().active_seat, Seat::P1);

    // Bite deals 30.
    let mut g = Position::vs(
        pmon("ASC 156", &["Psychic Energy", "Darkness Energy"]),
        pmon("ASC 152", &[]).under(&["Dragonair", "Dratini"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

#[test]
fn asc_157_noivern_agility_shields_on_heads_only() {
    let mut heads_game = Position::vs(
        pmon("ASC 157", &["Psychic Energy", "Darkness Energy"]).under_card(printed("ASC 156")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    heads_game.act(ATTACK_0);
    heads_game.resolve(&[HEADS]);
    assert_eq!(heads_game.damage(OPP), 40);
    assert!(
        heads_game
            .state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::PreventDamageAndEffectsHost
                && e.subject_seat == Seat::P0
                && e.subject_slot == Some(0))
    );

    let mut tails_game = Position::vs(
        pmon("ASC 157", &["Psychic Energy", "Darkness Energy"]).under_card(printed("ASC 156")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    tails_game.act(ATTACK_0);
    tails_game.resolve(&[TAILS]);
    assert_eq!(tails_game.damage(OPP), 40);
    assert!(
        !tails_game.state.active_effects_view().iter().any(|e| e.kind
            == EffectKind::PreventDamageAndEffectsHost
            && e.subject_seat == Seat::P0)
    );
}

#[test]
fn asc_157_noivern_enhanced_blade_bonus_with_tool() {
    let mut no_tool = Position::vs(
        pmon("ASC 157", &["Psychic Energy", "Darkness Energy"]).under_card(printed("ASC 156")),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    no_tool.act(ATTACK_1);
    assert_eq!(no_tool.damage(OPP), 70);

    let mut with_tool = Position::vs(
        pmon("ASC 157", &["Psychic Energy", "Darkness Energy"])
            .under_card(printed("ASC 156"))
            .tools(&["Air Balloon"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    with_tool.act(ATTACK_1);
    assert_eq!(with_tool.damage(OPP), 140);
}

#[test]
fn asc_162_team_rockets_kangaskhan_ex_comet_punch_counts_four_coins() {
    for (flips, expected) in [
        ([TAILS, TAILS, TAILS, TAILS], 0),
        ([HEADS, TAILS, TAILS, TAILS], 30),
        ([HEADS, TAILS, HEADS, TAILS], 60),
        ([TAILS, HEADS, HEADS, HEADS], 90),
        ([HEADS, HEADS, HEADS, HEADS], 120),
    ] {
        let mut g = Position::vs(
            pmon("ASC 162", &["Psychic Energy", "Psychic Energy"]),
            mon("Mega Kangaskhan ex", &[]),
        )
        .game();
        g.act(ATTACK_0);
        g.resolve(&flips);
        assert_eq!(g.damage(OPP), expected, "flips {flips:?}");
    }
}

#[test]
fn asc_162_team_rockets_kangaskhan_ex_wicked_impact_supporter_bonus() {
    let mut no_sup = Position::vs(
        pmon("ASC 162", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    no_sup.act(ATTACK_1);
    assert_eq!(no_sup.damage(OPP), 120);

    let mut non_rocket = Position::vs(
        pmon("ASC 162", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    non_rocket.flags[0] |= prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED;
    let mut g_other = non_rocket.game();
    g_other.act(ATTACK_1);
    assert_eq!(g_other.damage(OPP), 120);

    let mut rocket = Position::vs(
        pmon("ASC 162", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    );
    rocket.flags[0] |= prizeline_core::state::SEAT_FLAG_SUPPORTER_PLAYED;
    rocket.history.played_supporter_traits = crate::traits::TRAIT_TEAM_ROCKET;
    let mut g_rocket = rocket.game();
    g_rocket.act(ATTACK_1);
    assert_eq!(g_rocket.damage(OPP), 220);
}

#[test]
fn asc_165_skitty_and_asc_166_delcatty_energy_crush_counts_opp_board() {
    let mut g_skitty = Position::vs(
        pmon("ASC 165", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g_skitty.act(ATTACK_0);
    assert_eq!(g_skitty.damage(OPP), 20);

    let mut pos = Position::vs(
        pmon("ASC 166", &["Psychic Energy", "Psychic Energy"]).under_card(printed("ASC 165")),
        mon("Mega Kangaskhan ex", &["Fire Energy", "Water Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Dreepy", &["Psychic Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    // 4 Energy units across opponent's Active (2) and Bench (2) => 160 damage.
    assert_eq!(g.damage(OPP), 160);
}

#[test]
fn asc_167_zangoose_ex_spike_draw_and_wild_scissors() {
    let mut draw_pos = Position::vs(
        pmon("ASC 167", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    draw_pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g_draw = draw_pos.game();
    g_draw.act(ATTACK_0);
    assert_eq!(g_draw.damage(OPP), 20);
    assert_eq!(sorted(g_draw.hand()), ids(&["Fire Energy", "Water Energy"]));

    let mut recoil_game = Position::vs(
        pmon("ASC 167", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    recoil_game.act(ATTACK_1);
    assert_eq!(recoil_game.damage(OPP), 180);
    assert_eq!(recoil_game.damage(0), 30);
}

#[test]
fn asc_176_drampa_dragon_strike_locks_same_slot_next_own_turn() {
    let mut g = Position::vs(
        pmon("ASC 176", &["Psychic Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 120);
    assert!(
        g.state
            .active_effects_view()
            .iter()
            .any(|e| e.kind == EffectKind::CantUseAttackSlot
                && e.subject_seat == Seat::P0
                && e.subject_slot == Some(0))
    );
    // Advance past opponent's turn back to P0's next turn.
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0), "Gentle Slap remains legal");
    assert!(!g.legal(ATTACK_1), "Dragon Strike is locked next turn");
}

#[test]
fn asc_178_terapagos_prism_charge_attaches_distinct_basic_energy_to_tera_only() {
    let mut pos = Position::vs(
        pmon("ASC 178", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OWN_BENCH] = mon("Dragapult ex", &[]); // Tera
    pos.board[OWN_BENCH + 1] = mon("Mega Kangaskhan ex", &[]); // non-Tera
    pos.deck[0] = cards(&[
        "Fire Energy",
        "Fire Energy",
        "Water Energy",
        "Lightning Energy",
    ]);
    let mut g = pos.game();
    g.act(ATTACK_0);

    // Pick Fire, then Fire must no longer be offered; Water & Lightning remain.
    g.act(choose("Fire Energy"));
    assert_eq!(g.slot_choices(), vec![OWN_BENCH]); // only Tera slot eligible
    g.act(target(OWN_BENCH));

    assert!(!g.choices().contains(&id("Fire Energy")));
    assert!(g.choices().contains(&id("Water Energy")));
    assert!(g.choices().contains(&id("Lightning Energy")));
    g.act(choose("Water Energy"));
    g.act(target(OWN_BENCH));

    g.act(Action::Done);
    g.settle();
    assert_eq!(g.energy(OWN_BENCH), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(g.energy(OWN_BENCH + 1), vec![]);
}

#[test]
fn asc_178_terapagos_prism_charge_shuffles_even_without_tera_targets() {
    let mut pos = Position::vs(
        pmon("ASC 178", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = cards(&["Fire Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Deck is non-empty so search executes (0 attachable) and still shuffles.
    assert_eq!(g.settle(), 1);
}

// Expected imports in test module:
//   use crate::test_harness::*;
//   use crate::traits::TRAIT_MEGA;

#[test]
fn asc_190_iris_discards_one_and_draws_until_six() {
    let mut pos = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    pos.hand[0] = vec![
        printed("ASC 190"),
        card("Psychic Energy"),
        card("Lightning Energy"),
    ];
    let mut g = pos.game();
    assert_eq!(pid("ASC", "292"), pid("ASC", "190"));
    g.act(play_card(printed("ASC 190")));
    assert_eq!(g.choices(), ids(&["Lightning Energy", "Psychic Energy"]));
    g.act(choose("Lightning Energy"));
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand().len(), 6);
    assert!(g.discard().contains(&id("Lightning Energy")));
}

#[test]
fn asc_190_iris_unplayable_without_discard_empty_deck_or_seven_other_cards() {
    // Only Iris in hand.
    let mut only_iris = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    only_iris.hand[0] = vec![printed("ASC 190")];
    assert!(!only_iris.game().legal(play_card(printed("ASC 190"))));

    // Seven other cards in hand (six remain after discarding one).
    let mut full_hand = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    full_hand.hand[0] = std::iter::once(printed("ASC 190"))
        .chain(std::iter::repeat_n(card("Psychic Energy"), 7))
        .collect();
    assert!(!full_hand.game().legal(play_card(printed("ASC 190"))));

    // Six other cards in hand is still playable (five remain, draws one).
    let mut six_others = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    six_others.hand[0] = std::iter::once(printed("ASC 190"))
        .chain(std::iter::repeat_n(card("Psychic Energy"), 6))
        .collect();
    let mut g = six_others.game();
    assert!(g.legal(play_card(printed("ASC 190"))));
    g.act(play_card(printed("ASC 190")));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.hand().len(), 6);

    // Empty deck.
    let mut empty_deck = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    empty_deck.hand[0] = vec![printed("ASC 190"), card("Psychic Energy")];
    empty_deck.pad = Pad::Discard;
    assert!(!empty_deck.game().legal(play_card(printed("ASC 190"))));
}

#[test]
fn asc_191_light_ball_boosts_pikachu_ex_vs_active_ex_before_wr() {
    let attacker = pmon(
        "ASC 276",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    )
    .tools(&["Light Ball"]);
    // Neutral ex Active: 120 + 50 = 170.
    let mut g = Position::vs(attacker, mon("Fezandipiti ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 170);

    // Lightning-weak ex Active (Mega Starmie ex, 330 HP): (120 + 50) * 2 = 340 (KO).
    let attacker = pmon(
        "ASC 276",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    )
    .tools(&["Light Ball"]);
    let mut weak = Position::vs(attacker, mon("Mega Starmie ex", &[]));
    weak.board[OPP_BENCH] = mon("Chikorita", &[]);
    let mut g = weak.game();
    g.act(ATTACK_0);
    assert!(g.view().board[OPP].is_none());
}

#[test]
fn asc_191_light_ball_ignores_non_pikachu_non_ex_and_jamming_tower() {
    // Non-ex target (Team Rocket's Spidops, 130 HP): 120, not 170.
    let attacker = pmon(
        "ASC 276",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    )
    .tools(&["Light Ball"]);
    let mut g = Position::vs(
        attacker,
        mon("Team Rocket's Spidops", &[]).under(&["Team Rocket's Tarountula"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);

    // Non-Pikachu ex wearer (Sprigatito ex Scratch 20): 20, not 70.
    let sprig = pmon("ASC 251", &["Psychic Energy"]).tools(&["Light Ball"]);
    let mut g = Position::vs(sprig, mon("Fezandipiti ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    // Jamming Tower suppresses Light Ball.
    let attacker = pmon(
        "ASC 276",
        &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
    )
    .tools(&["Light Ball"]);
    let mut pos = Position::vs(attacker, mon("Fezandipiti ex", &[]));
    pos.stadium = Some((card("Jamming Tower"), Seat::P1));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn asc_205_team_rockets_great_ball_heads_finds_evolution_tails_finds_basic() {
    let mut pos = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    pos.hand[0] = vec![printed("ASC 205")];
    pos.deck[0] = cards(&[
        "Team Rocket's Spidops",
        "Team Rocket's Tarountula",
        "Dolliv",
        "Chikorita",
    ]);
    let base = pos.game();

    // Heads: only Evolution Team Rocket's creature.
    let mut heads = base.fork();
    heads.act(play_card(printed("ASC 205")));
    heads.flip(true);
    assert_eq!(heads.choices(), [id("Team Rocket's Spidops")]);
    heads.act(choose("Team Rocket's Spidops"));
    heads.shuffle();
    assert!(heads.hand().contains(&id("Team Rocket's Spidops")));
    assert!(heads.revealed().contains(&id("Team Rocket's Spidops")));

    // Tails: only Basic Team Rocket's creature.
    let mut tails = base.fork();
    tails.act(play_card(printed("ASC 205")));
    tails.flip(false);
    assert_eq!(tails.choices(), [id("Team Rocket's Tarountula")]);
    tails.act(choose("Team Rocket's Tarountula"));
    tails.shuffle();
    assert!(tails.hand().contains(&id("Team Rocket's Tarountula")));
    assert!(tails.revealed().contains(&id("Team Rocket's Tarountula")));

    // Empty deck: unplayable.
    let mut empty = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    empty.hand[0] = vec![printed("ASC 205")];
    empty.pad = Pad::Discard;
    assert!(!empty.game().legal(play_card(printed("ASC 205"))));
}

#[test]
fn asc_206_team_rockets_hypnotizer_sleeps_attacker_including_on_ko() {
    // Surviving Team Rocket's host puts the attacking Pokemon to sleep.
    let mut pos = Position::vs(
        pmon("ASC 8", &["Grass Energy", "Grass Energy"]),
        mon("Team Rocket's Tarountula", &[]).tools(&["Team Rocket's Hypnotizer"]),
    );
    pos.board[OPP_BENCH] = mon("Chikorita", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_ne!(g.conditions(0) & COND_ASLEEP, 0);

    // KO'd Team Rocket's host still puts the attacker to sleep.
    let mut ko = Position::vs(
        pmon("ASC 8", &["Grass Energy", "Grass Energy"]),
        mon("Team Rocket's Tarountula", &[])
            .tools(&["Team Rocket's Hypnotizer"])
            .dmg(30),
    );
    ko.board[OPP_BENCH] = mon("Chikorita", &[]);
    let mut g = ko.game();
    g.act(ATTACK_1);
    assert!(g.view().board[OPP].is_none());
    assert_ne!(g.conditions(0) & COND_ASLEEP, 0);
}

#[test]
fn asc_206_team_rockets_hypnotizer_ignores_non_rocket_and_jamming_tower() {
    let mut non_rocket = Position::vs(
        pmon("ASC 8", &["Grass Energy", "Grass Energy"]),
        mon("Chikorita", &[]).tools(&["Team Rocket's Hypnotizer"]),
    );
    non_rocket.board[OPP_BENCH] = mon("Chikorita", &[]);
    let mut g = non_rocket.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.conditions(0) & COND_ASLEEP, 0);

    let mut jammed = Position::vs(
        pmon("ASC 8", &["Grass Energy", "Grass Energy"]),
        mon("Team Rocket's Tarountula", &[]).tools(&["Team Rocket's Hypnotizer"]),
    );
    jammed.stadium = Some((card("Jamming Tower"), Seat::P0));
    jammed.board[OPP_BENCH] = mon("Chikorita", &[]);
    let mut g = jammed.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.conditions(0) & COND_ASLEEP, 0);
}

#[test]
fn asc_214_urbain_draws_three_and_requires_nonempty_deck() {
    let mut pos = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    pos.hand[0] = vec![printed("ASC 214")];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play_card(printed("ASC 214")));
    assert_eq!(g.hand().len(), 3);
    assert_eq!(g.deck_len(), deck_before - 3);

    let mut empty = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    empty.hand[0] = vec![printed("ASC 214")];
    empty.pad = Pad::Discard;
    assert!(!empty.game().legal(play_card(printed("ASC 214"))));
}

#[test]
fn asc_215_waitress_attaches_basic_energy_from_top_six_and_shuffles_rest() {
    let mut pos = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    pos.board[OWN_BENCH] = mon("Chikorita", &[]);
    pos.hand[0] = vec![printed("ASC 215")];
    pos.deck[0] = cards(&[
        "Chikorita",
        "Dolliv",
        "Grass Energy",
        "Chikorita",
        "Dolliv",
        "Chikorita",
    ]);
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play_card(printed("ASC 215")));
    assert_eq!(g.choices(), [id("Grass Energy")]);
    g.act(choose("Grass Energy"));
    assert_eq!(g.slot_choices(), [0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.energy(OWN_BENCH), [id("Grass Energy")]);
    assert_eq!(g.deck_len(), deck_before - 1);
    assert!(g.revealed().contains(&id("Grass Energy")));

    // Top 6 with no Basic Energy: Done allowed, still shuffles.
    let mut miss = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    miss.hand[0] = vec![printed("ASC 215")];
    miss.deck[0] = cards(&["Chikorita"; 6]);
    let mut g = miss.game();
    let deck_before = g.deck_len();
    g.act(play_card(printed("ASC 215")));
    assert!(g.choices().is_empty());
    g.act(Action::Done);
    assert_eq!(g.settle(), 1);
    assert_eq!(g.deck_len(), deck_before);
}

#[test]
fn asc_251_sprigatito_ex_scratch_and_magical_leaf_heal() {
    let mut g = Position::vs(
        pmon("ASC 251", &["Psychic Energy"]),
        mon("Fezandipiti ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);

    let mut g = Position::vs(
        pmon(
            "ASC 251",
            &["Grass Energy", "Psychic Energy", "Psychic Energy"],
        )
        .dmg(50),
        mon("Fezandipiti ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(0), 20);
}

#[test]
fn asc_258_cheren_draws_three_and_requires_nonempty_deck() {
    let mut pos = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    pos.hand[0] = vec![printed("ASC 258")];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(play_card(printed("ASC 258")));
    assert_eq!(g.hand().len(), 3);
    assert_eq!(g.deck_len(), deck_before - 3);

    let mut empty = Position::vs(pmon("ASC 276", &[]), mon("Fezandipiti ex", &[]));
    empty.hand[0] = vec![printed("ASC 258")];
    empty.pad = Pad::Discard;
    assert!(!empty.game().legal(play_card(printed("ASC 258"))));
}

#[test]
fn asc_267_mega_diancie_ex_diamond_coat_and_garland_ray() {
    assert_eq!(pid("ASC", "282"), pid("ASC", "267"));
    let def = def_of("Mega Diancie ex");
    assert_eq!(def.prize_value, 3);
    assert_ne!(def.trait_mask & TRAIT_MEGA, 0);

    // Diamond Coat reduces after Weakness: Aegislash (Metal) 80 * 2 - 30 = 130.
    let mut g = Position::vs(
        mon("Aegislash", &["Psychic Energy"; 3]).under(&["Doublade", "Honedge"]),
        pmon("ASC 267", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);

    // Garland Ray discards 0, 1, or 2 Energy cards (including Special Energy) for 120 each.
    let base = Position::vs(
        pmon(
            "ASC 267",
            &["Psychic Energy", "Psychic Energy", "Prism Energy"],
        ),
        mon("Mega Venusaur ex", &[]).under(&["Ivysaur", "Bulbasaur"]),
    )
    .game();

    let mut d0 = base.fork();
    d0.act(ATTACK_0);
    d0.act(Action::Done);
    assert_eq!(d0.damage(OPP), 0);
    assert_eq!(d0.energy(0).len(), 3);

    let mut d1 = base.fork();
    d1.act(ATTACK_0);
    d1.act(choose("Prism Energy"));
    d1.act(Action::Done);
    assert_eq!(d1.damage(OPP), 120);
    assert_eq!(d1.energy(0).len(), 2);
    assert!(d1.discard().contains(&id("Prism Energy")));

    let mut d2 = base.fork();
    d2.act(ATTACK_0);
    d2.act(choose("Psychic Energy"));
    d2.act(choose("Prism Energy"));
    assert_eq!(d2.damage(OPP), 240);
    assert_eq!(d2.energy(0), [id("Psychic Energy")]);
}

#[test]
fn asc_276_pikachu_ex_thunderbolt_deals_120_and_gives_two_prizes() {
    assert_eq!(def_of("Pikachu ex").prize_value, 2);
    let mut g = Position::vs(
        pmon(
            "ASC 276",
            &["Lightning Energy", "Lightning Energy", "Psychic Energy"],
        ),
        mon("Fezandipiti ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}
