//! Fighting Pokemon behavior.

use crate::test_harness::*;

fn vs_genesect(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Genesect ex", &[]));
    pos.run_seed = 17;
    pos
}

#[test]
fn swinub_benches_up_to_two_basics_from_the_deck_and_shuffles_only_after_searching() {
    let mut pos = vs_genesect(mon("Swinub", &["Fighting Energy"]));
    pos.board[1] = mon("Minccino", &[]);
    pos.deck[0] = cards(&["Honedge", "Piloswine", "Beldum", "Metal Energy", "Wooloo"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ATTACK_0);
    // Only Basic creatures are offered; the Stage 1 and the Energy are not.
    assert_eq!(g.legal_actions().len(), 4);
    assert!(g.legal(Action::Done));
    assert_eq!(g.choices(), ids(&["Honedge", "Beldum", "Wooloo"]));
    assert!(g.opp_view().legal_actions.is_empty());

    // Finding nothing still shuffles the searched deck.
    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.deck_len(), deck);
    assert_eq!(declined.view().active_seat, Seat::P1);

    g.act(choose("Honedge"));
    g.act(choose("Wooloo"));
    g.shuffle();
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.deck_len(), deck - 2);
    let benched = sorted(vec![g.slot_def(2).unwrap(), g.slot_def(3).unwrap()]);
    assert_eq!(benched, ids(&["Honedge", "Wooloo"]));
    assert_eq!(g.damage(OPP), 0);

    // With a full Bench there is no search and therefore no shuffle.
    pos.board[1..=5].fill(mon("Minccino", &[]));
    let mut full = pos.game();
    let full_deck = full.deck_len();
    full.act(ATTACK_0);
    assert_ne!(full.state.phase(), Phase::AwaitChance);
    assert_eq!(full.view().active_seat, Seat::P1);
    assert_eq!(full.deck_len(), full_deck);

    // Lunge Out.
    let mut g = vs_genesect(mon("Swinub", &["Fighting Energy"])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn piloswine_evolves_from_swinub_and_hits_for_twenty_and_fifty() {
    let mut pos = vs_genesect(mon("Swinub", &["Fighting Energy"; 2]));
    pos.board[1] = mon("Honedge", &[]);
    pos.hand[0] = cards(&["Piloswine"]);
    let g = pos.game();
    assert!(!g.legal(evolve("Piloswine", 1)));
    for (attack_idx, expected) in [(0, 20), (1, 50)] {
        let mut g = g.fork();
        g.act(evolve("Piloswine", 0));
        assert_eq!(g.slot_def(0), Some(id("Piloswine")));
        assert_eq!(g.slot(0).under_evolutions, [id("Swinub")]);
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn mamoswine_ex_tutors_one_creature_once_per_turn_and_reveals_it() {
    let mamo = mon("Mamoswine ex", &[]).under(&["Piloswine", "Swinub"]);
    let mut pos = vs_genesect(mon("Honedge", &[]));
    pos.board[1] = mamo;
    pos.board[2] = mamo;
    pos.deck[0] = cards(&[
        "Metal Energy",
        "Honedge",
        "Fighting Energy",
        "Swinub",
        "Piloswine",
    ]);
    let mut g = pos.game();
    let deck = g.deck_len();
    assert!(g.legal(ability(1)) && g.legal(ability(2)));
    g.act(ability(1));
    assert_eq!(g.legal_actions().len(), 4);
    assert!(g.legal(Action::Done));
    assert_eq!(g.choices(), ids(&["Honedge", "Swinub", "Piloswine"]));

    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.deck_len(), deck);
    assert!(declined.hand().is_empty());
    assert!(!declined.legal(ability(1)));

    g.act(choose("Swinub"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 1);
    assert_eq!(g.hand(), [id("Swinub")]);
    assert_eq!(g.opp_view().opp_revealed_hand, [id("Swinub")]);
    assert!(!g.legal(ability(1)) && g.legal(ability(2)));
}

#[test]
fn rumbling_march_adds_forty_per_own_benched_stage_two_only() {
    let mamo = mon("Mamoswine ex", &[]).under(&["Piloswine", "Swinub"]);
    let mut pos = Position::vs(
        mon("Mamoswine ex", &["Fighting Energy"; 2]).under(&["Piloswine", "Swinub"]),
        mon("Mega Excadrill ex", &[]).under(&["Drilbur"]),
    );
    // Opposing Stage 2s on the opponent's Bench never count.
    pos.board[OPP_BENCH] = mamo;
    let hit = |pos: &Position| {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.damage(OPP)
    };
    assert_eq!(hit(&pos), 180);
    // A benched Stage 1 does not count; each benched Stage 2 adds 40.
    pos.board[1] = mon("Piloswine", &[]).under(&["Swinub"]);
    pos.board[2] = mamo;
    assert_eq!(hit(&pos), 220);
    pos.board[3] = mamo;
    assert_eq!(hit(&pos), 260);
}

fn koraidon_position(flags: [u8; 2], history: SettledMainHistory) -> Position<'static> {
    let energy = ["Fighting Energy", "Fighting Energy", "Water Energy"];
    let mut pos = Position::vs(mon("Koraidon ex", &energy), mon("Iron Leaves ex", &[]));
    pos.board[1] = mon("Dunsparce", &[]);
    pos.flags = flags;
    pos.history = history;
    pos
}

#[test]
fn orichalcum_fang_adds_120_only_after_a_knock_out_by_attack_damage() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let none = SettledMainHistory::default();
    let by_attack = SettledMainHistory {
        ko_by_attack: [true, false],
        ..none
    };
    // A Knock Out last turn that did not come from attack damage gives no bonus.
    for (flags, history, expected) in [
        ([0, 0], none, 50),
        ([KO, 0], none, 50),
        ([KO, 0], by_attack, 170),
    ] {
        let mut g = koraidon_position(flags, history).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{flags:?} {history:?}");
    }
}

#[test]
fn orichalcum_fang_reads_a_real_attack_knock_out_from_the_previous_turn() {
    let energy = ["Fighting Energy", "Fighting Energy", "Water Energy"];
    let opp_energy = ["Grass Energy", "Grass Energy", "Water Energy"];
    let mut pos = Position::vs(mon("Dunsparce", &[]), mon("Iron Leaves ex", &opp_energy));
    pos.board[1] = mon("Koraidon ex", &energy);
    pos.board[OPP_BENCH] = mon("Dunsparce", &[]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    // The opposing attack knocks out the Active; Koraidon is the only promotion.
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions(), [target(1)]);
    g.act(target(1));
    g.settle();
    assert_eq!(
        (g.view().active_seat, g.view().phase),
        (Seat::P0, Phase::Main)
    );
    assert_eq!(g.slot_def(0), Some(id("Koraidon ex")));
    let mut no_bonus_next_turn = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 170);
    // The window covers only the opponent's previous turn.
    no_bonus_next_turn.act(Action::EndTurn);
    no_bonus_next_turn.act(Action::EndTurn);
    assert_eq!(no_bonus_next_turn.view().active_seat, Seat::P0);
    no_bonus_next_turn.act(ATTACK_0);
    assert_eq!(no_bonus_next_turn.damage(OPP), 50);
}

#[test]
fn impact_blow_hits_200_then_locks_only_itself_for_the_next_own_turn() {
    let mut g = koraidon_position([0, 0], SettledMainHistory::default()).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 200);
    g.act(Action::EndTurn);
    assert_eq!(g.view().active_seat, Seat::P0);
    assert!(!g.legal(ATTACK_1) && g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(ATTACK_1));
}

#[test]
fn passimian_counts_only_its_owners_basics_in_play() {
    let mut pos = Position::vs(
        mon("Passimian", &["Fighting Energy"]),
        mon("Raging Bolt ex", &[]),
    );
    pos.board[1..=2].fill(mon("Passimian", &[]));
    // The opponent's three extra Basics must not add damage.
    pos.board[OPP_BENCH..OPP_BENCH + 3].fill(mon("Passimian", &[]));
    assert!(
        !pos.game().legal(ATTACK_0),
        "one Energy does not pay [F][C]"
    );
    pos.board[0] = mon("Passimian", &["Fighting Energy"; 2]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // 3 own Basics x 20; the Dragon defender has no Weakness/Resistance.
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn cynthias_gible_bypasses_resistance_and_still_applies_weakness() {
    for (target, expected) in [("Frillish", 20), ("Mega Kangaskhan ex", 40)] {
        let mut g = Position::vs(
            mon("Cynthia's Gible", &["Fighting Energy"]),
            mon(target, &[]),
        )
        .game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{target}");
    }
}

/// Garchomp ex's first attack may refill the hand to six (declinable, nothing at six);
/// its second discards only its own Energy.
#[test]
fn cynthias_garchomp_ex_can_decline_the_refill_and_only_discards_its_own_energy() {
    let game = |hand: Vec<Card>| {
        let mut pos = Position::vs(
            mon(
                "Cynthia's Gabite",
                &["Fighting Energy", "Fighting Energy", "Spiky Energy"],
            )
            .under(&["Cynthia's Gible"]),
            mon("Cynthia's Garchomp ex", &[]).under(&["Cynthia's Gible", "Cynthia's Gabite"]),
        );
        pos.board[1] = mon("Cynthia's Gible", &["Fighting Energy"]);
        pos.hand[0] = hand;
        let mut g = pos.game();
        g.act(evolve("Cynthia's Garchomp ex", 0));
        g
    };
    let hand = cards(&["Cynthia's Garchomp ex", "Cynthia's Gible"]);
    for (choice, size) in [(0, 1), (1, 6)] {
        let mut g = game(hand.clone());
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 100);
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(choice));
        assert_eq!(g.hand().len(), size);
    }
    let mut full = vec![card("Fire Energy"); 6];
    full.push(card("Cynthia's Garchomp ex"));
    let mut g = game(full);
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.hand().len(), 6);

    let mut g = game(hand);
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 260);
    assert!(g.energy(0).is_empty());
    assert_eq!(g.energy(1), [id("Fighting Energy")]);
    assert_eq!(g.discard().len(), 3);
    assert!(g.discard().contains(&id("Spiky Energy")));
}

/// Drilbur's bench trigger may discard up to three Basic Fighting Energy from the deck.
#[test]
fn drilbur_optionally_discards_up_to_three_basic_fighting_energy_from_the_deck() {
    let mut pos = vs_genesect(pmon("SCR 81", &[]));
    pos.deck[0] = cards(&[
        "Fighting Energy",
        "Metal Energy",
        "Fighting Energy",
        "Fighting Energy",
        "Fighting Energy",
    ]);
    pos.hand[0] = vec![printed("TEF 85")];
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(Action::PlayBasicToBench {
        def_id: pid("TEF", "85"),
    });
    assert_eq!(g.legal_actions(), [count(0), count(1)]);
    let mut declined = g.fork();
    declined.act(count(0));
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.deck_len(), deck);
    assert!(declined.discard().is_empty());
    g.act(count(1));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Fighting Energy")]);
    for _ in 0..3 {
        g.act(choose("Fighting Energy"));
    }
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 3);
    assert_eq!(g.discard(), ids(&["Fighting Energy"; 3]));
    assert_eq!(g.slot_def(1), Some(pid("TEF", "85")));
    let mut g = vs_genesect(pmon("TEF 85", &["Fighting Energy", "Psychic Energy"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn riolu_punches_for_thirty_before_weakness() {
    let mut g = Position::vs(
        pmon("SCR 81", &["Fighting Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30 * 2);
}

/// Relicanth lets evolved Pokemon use their pre-evolutions' attacks (indices 2-3); it does
/// not grant a Basic's Bench-mate attacks.
#[test]
fn relicanth_lets_evolved_creatures_use_attacks_printed_beneath_them() {
    let metang = || {
        mon(
            "Metang",
            &["Metal Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under_card(printed("TEF 113"))
    };
    let attack = |attack_idx| Action::Attack { attack_idx };
    let g = Position::vs(metang(), mon("Mega Skarmory ex", &[])).game();
    assert!(g.legal(attack(0)) && !g.legal(attack(2)) && !g.legal(attack(3)));
    let mut pos = Position::vs(metang(), mon("Mega Skarmory ex", &[]));
    pos.board[1] = mon("Relicanth", &[]);
    let g = pos.game();
    assert!(g.legal(attack(0)) && g.legal(attack(2)) && g.legal(attack(3)));
    let mut claws = g.fork();
    claws.act(attack(2));
    assert_eq!(claws.damage(OPP), 10);
    let mut g = g.fork();
    g.act(attack(3));
    assert_eq!((g.damage(OPP), g.damage(0)), (50, 10));
    let mut pos = vs_genesect(mon("Relicanth", &["Fighting Energy", "Psychic Energy"]));
    pos.board[1] = pmon("TEF 113", &[]);
    let mut g = pos.game();
    assert!(!g.legal(attack(2)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
}

fn riolu(energy: &[&str]) -> SettledBoardSlot<'static> {
    pmon("MEG 76", energy)
}

/// Riolu (MEG 76) hits for 30 (+30 under Premium Power Pro) and cannot reuse the attack
/// during its owner's next turn.
#[test]
fn premium_power_pro_boosts_fighting_attack_and_attack_slot_lock_holds_next_turn() {
    for (boost, dealt) in [(false, 30), (true, 60)] {
        let mut pos = Position::vs(riolu(&["Fighting Energy"]), mon("Piplup", &[]));
        pos.hand[0] = cards(&["Premium Power Pro"]);
        let mut g = pos.game();
        if boost {
            g.act(play("Premium Power Pro"));
        }
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), dealt);
        g.act_p1(Action::EndTurn);
        assert!(!g.legal(ATTACK_0), "locked during the next turn");
        g.act(Action::EndTurn);
        g.act_p1(Action::EndTurn);
        assert!(g.legal(ATTACK_0));
    }
}

/// Spiky Energy puts 20 on the attacker whenever its holder is damaged by an attack, even
/// when that attack Knocks it Out.
#[test]
fn spiky_energy_counters_the_attacker_even_through_a_knockout() {
    for (spiky, piplup_damage, recoil) in [(false, 0, 0), (true, 0, 20), (true, 50, 20)] {
        let energy: &[&str] = if spiky { &["Spiky Energy"] } else { &[] };
        let mut pos = Position::vs(
            riolu(&["Fighting Energy"]),
            mon("Piplup", energy).dmg(piplup_damage),
        );
        pos.board[OPP_BENCH] = mon("Piplup", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(
            g.damage(0),
            recoil,
            "spiky {spiky}, KO {}",
            piplup_damage > 0
        );
        assert_eq!(g.slot_def(OPP).is_none(), piplup_damage > 0);
    }
}

/// Fighting Gong offers only Basic Fighting Pokemon and Basic Fighting Energy.
#[test]
fn fighting_gong_offers_only_basic_fighting_creatures_and_basic_fighting_energy() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Piplup", &[]));
    pos.deck[0] = vec![
        printed("MEG 76"),
        card("Mega Lucario ex"),
        card("Piplup"),
        card("Fighting Energy"),
        card("Metal Energy"),
    ];
    pos.hand[0] = cards(&["Fighting Gong"]);
    let mut g = pos.game();
    g.act(play("Fighting Gong"));
    assert_eq!(
        g.choices(),
        sorted(vec![pid("MEG", "76"), id("Fighting Energy")])
    );
    g.act(choose_card(printed("MEG 76")));
    g.settle();
    assert_eq!(g.hand(), [pid("MEG", "76")]);
    let mut empty = pos;
    empty.pad = Pad::Discard;
    empty.deck[0].clear();
    assert!(!empty.game().legal(play("Fighting Gong")));
}

/// Gravity Mountain takes 30 off Stage 2 maximum HP: 270 + 30 KO's Dragapult ex (290) only
/// under the Stadium.
#[test]
fn gravity_mountain_lowers_stage2_knockout_threshold_by_30() {
    for mountain in [false, true] {
        let mut pos = Position::vs(
            mon("Mega Lucario ex", &["Fighting Energy"; 2]).under_card(printed("MEG 76")),
            mon("Dragapult ex", &[]).under(&["Dreepy"]),
        );
        pos.board[OPP_BENCH] = mon("Dreepy", &[]);
        pos.hand[0] = cards(&["Premium Power Pro"]);
        pos.stadium = mountain.then(|| (card("Gravity Mountain"), Seat::P0));
        let mut g = pos.game();
        assert_eq!(
            g.state.effective_hp(&g.spec, OPP),
            if mountain { 290 } else { 320 }
        );
        assert_eq!(
            g.state.effective_hp(&g.spec, OPP_BENCH),
            70,
            "Basics unaffected"
        );
        g.act(play("Premium Power Pro"));
        g.act(ATTACK_1);
        if mountain {
            assert_eq!(g.slot_def(OPP), None);
            assert_eq!(g.view().own_prizes_len, 4);
        } else {
            assert_eq!(g.damage(OPP), 300);
        }
    }
}

/// Mega Lucario ex: the first attack attaches up to three Basic Fighting Energy from the
/// discard to Benched Pokemon; the second (270) locks itself for the next turn; a Mega ex
/// KO is worth three Prizes, a Riolu one.
#[test]
fn mega_lucario_ex_attacks_and_knockout_prize_values() {
    let lucario = |energy: &[&str]| mon("Mega Lucario ex", energy).under_card(printed("MEG 76"));
    let mut pos = Position::vs(lucario(&["Fighting Energy"]), mon("Genesect ex", &[]));
    pos.board[1] = riolu(&[]);
    pos.discard[0] = cards(&["Fighting Energy"; 4]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    for _ in 0..3 {
        g.act(choose("Fighting Energy"));
        if g.legal(target(1)) {
            g.act(target(1));
        }
    }
    g.settle();
    assert_eq!(g.energy(1), ids(&["Fighting Energy"; 3]));

    let mut g = Position::vs(
        lucario(&["Fighting Energy"; 2]),
        mon("Dragapult ex", &[]).under(&["Dreepy"]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 270);
    for (target_slot, prizes_left) in [(lucario(&[]).dmg(100), 3), (riolu(&[]), 5)] {
        let mut pos = Position::vs(lucario(&["Fighting Energy"; 2]), target_slot);
        pos.board[OPP_BENCH] = riolu(&[]);
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.view().own_prizes_len, prizes_left);
        g.act_p1(target(OPP_BENCH));
        g.act_p1(Action::EndTurn);
        assert!(!g.legal(ATTACK_1) && g.legal(ATTACK_0));
    }
}

/// Lunatone's ability needs Solrock in play.
#[test]
fn lunatone_ability_needs_its_partner_in_play() {
    for partner in [false, true] {
        let mut pos = Position::vs(mon("Lunatone", &[]), mon("Piplup", &[]));
        pos.board[1] = mon(if partner { "Solrock" } else { "Lunatone" }, &[]);
        pos.hand[0] = cards(&["Fighting Energy"]);
        let g = pos.game();
        assert_eq!(g.legal(ability(0)), partner);
        assert!(!g.legal(ability(1)) || partner);
    }
}

#[test]
fn primeape_evolves_from_mankey_and_both_deal_printed_damage() {
    let mut pos = Position::new(printed("PBL 42"), printed("TWM 128"));
    pos.hand[0] = vec![printed("PBL 43")];
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("PBL", "43"),
        slot: 0,
    });
    assert_eq!(g.slot_def(0), Some(pid("PBL", "43")));
    for (attacker, damage) in [
        (pmon("PBL 42", &["Fighting Energy"]), 20),
        (
            pmon("PBL 43", &["Fighting Energy"; 2]).under_card(printed("PBL 42")),
            50,
        ),
    ] {
        let mut pos = Position::new(printed("PBL 42"), printed("TWM 128"));
        pos.board[0] = attacker;
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn okidogi_gains_both_bonuses_from_darkness_or_a_wildcard() {
    for (extra, hp, hit) in [
        ("Water Energy", 130, 70),
        ("Darkness Energy", 230, 170),
        ("Prism Energy", 230, 170),
    ] {
        let mut pos = super::metal::vs_excadrill(pmon("TWM 111", &["Fighting Energy"; 2]));
        pos.board[1] = pmon("SFA 74", &[]);
        pos.hand[0] = cards(&[extra]);
        let mut g = pos.game();
        assert_eq!(g.state.effective_hp(&g.spec, 0), 130);
        g.act(attach(extra, 0));
        assert_eq!(g.state.effective_hp(&g.spec, 0), hp);
        assert_eq!(g.state.effective_hp(&g.spec, 1), 130);
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), hit);
    }
}

#[test]
fn suppressing_okidogis_ability_removes_both_bonuses() {
    let mut pos = super::metal::vs_excadrill(pmon(
        "TWM 111",
        &["Fighting Energy", "Fighting Energy", "Darkness Energy"],
    ));
    pos.board[OPP] = mon("Flutter Mane", &[]);
    let mut g = pos.game();
    assert_eq!(g.state.effective_hp(&g.spec, 0), 130);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn bloodmoon_ursaluna_trigger_is_noninterfering_and_mad_bite_scales() {
    let bear = printed("PRE 54");
    let game = |hand: &[Card], deck: &str| {
        let mut pos = Position::vs(mon("Mega Audino ex", &[]), mon("Mega Audino ex", &[]));
        pos.pad = Pad::Discard;
        pos.hand[0] = hand.to_vec();
        pos.deck = [cards(&[deck]), vec![pos.filler; 6]];
        pos.game()
    };
    let mut with_f = game(
        &[bear, card("Fighting Energy"), card("Water Energy")],
        "Water Energy",
    );
    let mut without_f = game(
        &[bear, card("Water Energy"), card("Water Energy")],
        "Fighting Energy",
    );
    assert_eq!(with_f.opp_view(), without_f.opp_view());
    for g in [&mut with_f, &mut without_f] {
        g.act(Action::PlayBasicToBench { def_id: bear.0 });
    }
    assert_eq!(
        with_f.opp_view(),
        without_f.opp_view(),
        "trigger offer must not reveal hidden Fighting Energy in hand"
    );
    with_f.act(count(1));
    with_f.act(choose("Fighting Energy"));
    with_f.act(Action::Done);
    assert_eq!(with_f.energy(1), [id("Fighting Energy")]);
    without_f.act(count(0));
    assert!(without_f.energy(1).is_empty());

    let attacker = pmon(
        "PRE 54",
        &["Fighting Energy", "Fighting Energy", "Water Energy"],
    );
    let mut g = Position::vs(attacker, pmon("ASC 48", &[]).dmg(20)).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20 + 100 + 30 * 2);
}

#[test]
fn hariyama_gusts_on_evolution_and_wild_press_recoils_70() {
    let mut pos = Position::vs(pmon("MEG 72", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[OPP_BENCH] = mon("Piplup", &[]);
    pos.hand[0] = vec![printed("MEG 73")];
    let mut g = pos.game();
    g.act(evolve("Hariyama", 0));
    assert!(g.legal(count(0)), "the gust is optional");
    g.act(count(1));
    g.act(target(OPP_BENCH));
    g.settle();
    assert_eq!(
        (g.slot_def(OPP), g.slot_def(OPP_BENCH)),
        (Some(id("Piplup")), Some(id("Mega Kangaskhan ex")))
    );

    let energy = ["Fighting Energy"; 3];
    let mut pos = Position::vs(pmon("MEG 73", &energy), mon("Talonflame ex", &[]));
    pos.deck = [cards(&["Makuhita"]), cards(&["Piplup"])];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        (g.damage(0), g.damage(OPP)),
        (70, 210 - 30),
        "Talonflame ex resists Fighting"
    );
    pos.board[OPP] = mon("Mega Kangaskhan ex", &[]);
    pos.board[OPP_BENCH] = mon("Piplup", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.view().own_prizes_len,
        3,
        "doubled by Weakness for a three-prize knock out"
    );
    assert_eq!(g.damage(0), 70);
}

#[test]
fn riolu_pre50_is_poffin_searchable_evolves_and_flips_quick_attack() {
    let mut pos = Position::vs(mon("Piplup", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.hand[0] = cards(&["Buddy-Buddy Poffin"]);
    pos.deck[0] = vec![printed("PRE 50")];
    let mut g = pos.game();
    g.act(play("Buddy-Buddy Poffin"));
    g.act(choose_card(printed("PRE 50")));
    g.act(Action::Done);
    g.settle();
    assert_eq!(g.slot_def(1), Some(pid("PRE", "50")));

    let mut pos = Position::vs(
        pmon("PRE 50", &["Fighting Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("PRE 50", &[]);
    pos.hand[0] = cards(&["Mega Lucario ex"]);
    let mut g = pos.game();
    g.act(evolve("Mega Lucario ex", 1));
    assert_eq!(g.slot_def(1), Some(id("Mega Lucario ex")));
    for (coin, expected) in [(TAILS, 20), (HEADS, 60)] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.resolve(&[coin]);
        assert_eq!(
            g.damage(OPP),
            expected,
            "Fighting Weakness doubles 10 or 30"
        );
    }
}

#[test]
fn lunar_cycle_discards_a_fighting_energy_to_draw_three() {
    let mut pos = Position::vs(pmon("MEG 75", &[]), mon("Piplup", &[]));
    pos.board[1] = pmon("MEG 74", &[]);
    pos.hand[0] = cards(&["Fighting Energy", "Switch"]);
    pos.deck[0] = cards(&["Abra", "Piplup", "Rare Candy", "Metal Energy"]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(choose("Fighting Energy"));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        ids(&["Abra", "Piplup", "Rare Candy", "Switch"])
    );
    assert!(g.discard().contains(&id("Fighting Energy")));
    assert!(!g.legal(ability(1)));
}

#[test]
fn solrock_cosmic_beam_needs_a_benched_lunatone_and_ignores_weakness_and_resistance() {
    for (lunatone, opp, expected) in [
        (false, "Mega Kangaskhan ex", 0),
        (true, "Mega Kangaskhan ex", 70),
        (true, "Talonflame ex", 70),
    ] {
        let mut pos = Position::vs(pmon("MEG 75", &["Fighting Energy"]), mon(opp, &[]));
        pos.deck[1] = cards(&["Piplup"]);
        if lunatone {
            pos.board[1] = pmon("MEG 74", &[]);
        }
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{opp} with Lunatone {lunatone}");
    }
}
