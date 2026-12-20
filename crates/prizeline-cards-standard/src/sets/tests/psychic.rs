//! Psychic Pokemon behavior.

use crate::test_harness::*;

#[test]
fn marill_hide_shields_damage_and_effects_only_on_heads_for_one_opposing_turn() {
    let pos = Position::vs(
        pmon("ASC 83", &["Psychic Energy"]),
        mon("Munkidori", &["Psychic Energy"; 2]),
    );
    for heads in [false, true] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 0);
        assert_eq!(g.state.active_seat(), Seat::P1);
        g.act(ATTACK_0);
        let hit = (60, COND_CONFUSED);
        assert_eq!(
            (g.damage(0), g.conditions(0)),
            if heads { (0, 0) } else { hit }
        );
        if heads {
            g.act(Action::EndTurn);
            g.act(ATTACK_0);
            assert_eq!((g.damage(0), g.conditions(0)), hit);
        }
    }
}

#[test]
fn marill_flop_needs_psychic_and_hits_for_twenty() {
    let opp = mon("Mega Kangaskhan ex", &[]);
    let off_type = Position::vs(pmon("ASC 83", &["Fire Energy"; 2]), opp).game();
    assert!(off_type.legal(ATTACK_0) && !off_type.legal(ATTACK_1));
    let mut g = Position::vs(pmon("ASC 83", &["Psychic Energy", "Fire Energy"]), opp).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(g.state.active_seat(), Seat::P1);
}

#[test]
fn slowpoke_dangle_tail_returns_exactly_one_discarded_pokemon() {
    let mut pos = Position::vs(
        mon("Slowpoke", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.discard[0] = vec![card("Fire Energy"), printed("ASC 83"), card("Slowpoke")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), sorted(vec![pid("ASC", "83"), id("Slowpoke")]));
    g.act(choose_def(pid("ASC", "83")));
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.state.active_seat(), Seat::P1);
    assert_eq!(g.hand(), [pid("ASC", "83")]);
    assert_eq!(sorted(g.discard()), ids(&["Fire Energy", "Slowpoke"]));

    pos.discard[0].truncate(1);
    let mut empty = pos.game();
    empty.act(ATTACK_0);
    assert_eq!(empty.state.active_seat(), Seat::P1);
    assert!(empty.hand().is_empty());
    assert_eq!(empty.discard(), [id("Fire Energy")]);
}

#[test]
fn slowpoke_tackle_hits_for_thirty() {
    let energy = ["Psychic Energy", "Fire Energy"];
    let mut g = Position::vs(mon("Slowpoke", &energy), mon("Mega Kangaskhan ex", &[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

fn crown_position(active: SettledBoardSlot<'static>, crowns_on_bench: usize) -> Position<'static> {
    let mut pos = Position::vs(active, pmon("ASC 121", &[]));
    pos.board[1..=crowns_on_bench].fill(mon("Iron Crown ex", &[]));
    pos
}

#[test]
fn cobalt_command_adds_20_per_copy_to_other_future_attackers_only() {
    let leaves = mon(
        "Iron Leaves ex",
        &["Grass Energy", "Grass Energy", "Water Energy"],
    );
    let pao = mon("Chien-Pao", &["Water Energy"; 3]);
    for (active, crowns, expected) in [
        (leaves, 0, 180),
        (leaves, 1, 200),
        (leaves, 2, 220),
        (pao, 2, 120),
    ] {
        let mut g = crown_position(active, crowns).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{crowns} crowns");
    }
}

#[test]
fn cobalt_command_never_boosts_an_iron_crown() {
    let mut pos = crown_position(mon("Iron Crown ex", &["Psychic Energy"; 3]), 1);
    pos.board[OPP_BENCH] = mon("Chien-Pao", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    g.act(target(OPP_BENCH));
    assert_eq!((g.damage(OPP), g.damage(OPP_BENCH)), (50, 50));
}

#[test]
fn twin_shotels_hits_two_distinct_targets_through_weakness_and_defender_effects() {
    let mut pos = crown_position(mon("Iron Crown ex", &["Psychic Energy"; 3]), 0);
    pos.board[OPP_BENCH] = mon("Teal Mask Ogerpon ex", &[]);
    pos.board[OPP_BENCH + 1] = mon("Chien-Pao", &[]);
    // The Active is weak to Psychic and carries a lasting 30 reduction; the Benched
    // Tera would normally be shielded. None of that applies.
    assert_eq!(def_of_printing("ASC", "121").weakness, Some(Element::Psychic));
    pos.effects = vec![effect(
        EffectKind::ReduceDamageTakenHost,
        Seat::P1,
        Some(OPP),
        30,
    )];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.legal_actions().len(), 3);
    assert_eq!(g.slot_choices(), [OPP, OPP_BENCH, OPP_BENCH + 1]);
    g.act(target(OPP));
    // Damage resolves only after both picks, and a target cannot repeat.
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.slot_choices(), [OPP_BENCH, OPP_BENCH + 1]);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(
        (g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)),
        (50, 50, 0)
    );
}

#[test]
fn twin_shotels_hits_once_when_only_one_target_exists() {
    let mut g = crown_position(mon("Iron Crown ex", &["Psychic Energy"; 3]), 0).game();
    g.act(ATTACK_0);
    g.act(target(OPP));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn slight_shift_moves_one_chosen_opposing_energy_to_another_opposing_creature() {
    let mut pos = Position::vs(
        pmon("BLK 40", &["Psychic Energy"]),
        mon("Chien-Pao", &["Water Energy", "Grass Energy"]),
    );
    pos.board[OPP_BENCH] = mon("Dunsparce", &["Psychic Energy"]);
    pos.board[OPP_BENCH + 1] = mon("Iron Leaves ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    // Mandatory: any opposing creature with Energy may be the source, no `Done`.
    assert_eq!(g.view().prompt_kind, PromptKind::VmChooseSlot);
    assert_eq!(g.legal_actions(), [target(OPP), target(OPP_BENCH)]);
    g.act(target(OPP));
    assert_eq!(g.legal_actions().len(), 2);
    assert_eq!(g.choices(), ids(&["Water Energy", "Grass Energy"]));
    g.act(choose("Grass Energy"));
    // Any other opposing creature, never the source itself.
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 1)]
    );
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.energy(OPP), [id("Water Energy")]);
    assert_eq!(g.energy(OPP_BENCH + 1), [id("Grass Energy")]);
    assert_eq!(g.energy(OPP_BENCH), [id("Psychic Energy")]);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn slight_shift_does_nothing_against_a_lone_opposing_active() {
    let mut g = Position::vs(
        pmon("BLK 40", &["Psychic Energy"]),
        mon("Chien-Pao", &["Water Energy"]),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.energy(OPP), [id("Water Energy")]);
}

#[test]
fn elgyem_beam_deals_40() {
    let mut g = Position::vs(
        pmon("BLK 40", &["Water Energy"; 3]),
        mon("Iron Leaves ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn banette_puppet_pull_does_80_then_optionally_searches_any_card() {
    let mut pos = Position::vs(
        mon("Banette", &["Psychic Energy"]).under(&["Shuppet"]),
        mon("Raging Bolt ex", &[]),
    );
    pos.filler = card("Fighting Energy");
    pos.deck[0] = cards(&["Fighting Energy", "Boss's Orders"]);
    for search in [true, false] {
        let mut g = pos.game();
        let deck_before = g.deck_len();
        g.act(ATTACK_0);
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(u8::from(search)));
        if search {
            assert!(
                !g.legal(Action::Done),
                "an unfiltered search must find a card"
            );
            assert_eq!(g.choices(), ids(&["Fighting Energy", "Boss's Orders"]));
            g.act(choose("Boss's Orders"));
            g.settle();
        }
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(g.damage(OPP), 80);
        if search {
            assert_eq!(g.hand(), [id("Boss's Orders")]);
            assert_eq!(g.deck_len(), deck_before - 1);
        } else {
            assert!(g.hand().is_empty());
            assert_eq!(g.deck_len(), deck_before);
        }
    }
}

#[test]
fn lillies_cutiefly_heals_ten_from_itself_and_litwick_hits_for_twenty() {
    let cutiefly = mon("Lillie's Cutiefly", &["Psychic Energy"]).dmg(20);
    let mut g = Position::vs(cutiefly, pmon("JTG 70", &[])).game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(0), g.damage(OPP)), (10, 0));
    let mut g = Position::vs(pmon("PBL 36", &["Psychic Energy"]), pmon("JTG 70", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn comfey_makes_both_seats_draw_three_and_play_rough_adds_twenty_on_heads() {
    let mut pos = Position::vs(mon("Comfey", &["Psychic Energy"]), pmon("JTG 70", &[]));
    pos.run_seed = 17;
    pos.hand = [cards(&["Litwick"]), cards(&["Litwick", "Comfey"])];
    let mut g = pos.game();
    let (own_deck, opp_deck) = (g.deck_len(), g.view().opp_deck_len);
    g.act(ATTACK_0);
    g.resolve(&[]);
    assert_eq!(g.hand().len(), 1 + 3);
    assert_eq!(g.deck_len(), own_deck - 3);
    // The opponent drew three from the attack, then one for its new turn.
    let opp = g.opp_view();
    assert_eq!((opp.active_seat, opp.turn), (Seat::P1, 4));
    assert_eq!(opp.own_deck_len, opp_deck - 3 - 1);
    assert_eq!(opp.own_hand.len(), 2 + 3 + 1);
    assert_eq!(g.damage(OPP), 0);
    for (coin, expected) in [(1, 40), (0, 20)] {
        let mut g = pos.game();
        g.act(ATTACK_1);
        g.resolve(&[coin]);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn smoochum_commits_zero_one_or_two_basic_psychic_to_one_benched_target() {
    let mut pos = Position::vs(mon("Smoochum", &[]), mon("Kyurem", &[]));
    pos.board[1] = mon("Heatran", &[]);
    pos.board[2] = mon("Slakoth", &[]);
    pos.deck[0] = cards(&[
        "Metal Energy",
        "Prism Energy",
        "Psychic Energy",
        "Psychic Energy",
    ]);
    pos.filler = card("Fire Energy");
    for n in 0..=2 {
        let mut g = pos.game();
        let before = g.deck_len() as usize;
        g.act(ATTACK_0);
        for i in 0..2 {
            assert_eq!(g.choices(), [id("Psychic Energy")]);
            g.act(if i < n {
                choose("Psychic Energy")
            } else {
                Action::Done
            });
        }
        if n > 0 {
            assert_eq!(g.legal_actions(), [target(1), target(2)]);
            g.act(target(2));
        }
        g.shuffle();
        assert_eq!(g.deck_len() as usize, before - n);
        assert_eq!(g.energy(2), vec![id("Psychic Energy"); n]);
        assert!(g.energy(0).is_empty() && g.energy(1).is_empty());
    }
    pos.board[1..=2].fill(Default::default());
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.state.phase(), Phase::AwaitChance);
    g.shuffle();
    assert!(g.energy(0).is_empty());
}

/// Abra's Teleporter works only from the Active Spot, shuffles Abra and its attachments
/// into the deck without giving up a Prize; with no Bench to promote the owner loses.
#[test]
fn abra_teleporter_only_works_from_active_and_shuffles_attachments_without_a_prize() {
    let mut pos = Position::vs(
        pmon("TWM 80", &["Psychic Energy"]).tools(&["Gravity Gemstone"]),
        pmon("JTG 70", &[]),
    );
    pos.board[1] = pmon("TWM 80", &[]);
    let mut g = pos.game();
    assert!(!g.legal(ability(1)));
    let before = g.deck_len();
    g.act(ability(0));
    g.settle();
    g.act(target(1));
    assert_eq!(g.deck_len(), before + 3);
    assert!(g.energy(0).is_empty() && g.tools(0).is_empty());
    assert_eq!(g.view().opp_prizes_len, 6);
    g.act(ability(0));
    g.settle();
    assert_eq!(
        g.state.outcome(),
        Some(prizeline_core::MatchOutcome::Winner(Seat::P1))
    );
}

/// Flutter Mane's Midnight Fluttering blocks only the opposing Active's Ability, and only
/// while Flutter Mane is Active.
#[test]
fn flutter_mane_midnight_fluttering_leaves_the_opposing_bench_abilities_available() {
    let mut pos = Position::vs(
        mon("Flutter Mane", &["Psychic Energy"]),
        pmon("TWM 80", &[]),
    );
    pos.board[1] = pmon("JTG 70", &[]);
    pos.board[OPP_BENCH] = mon("Dudunsparce", &[]).under(&["Dunsparce"]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    assert!(!g.legal(ability(OPP)));
    assert!(g.legal(ability(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    g.act(retreat(1));
    g.act(Action::EndTurn);
    assert!(g.legal(ability(OPP)));
}

#[test]
fn flutter_mane_hex_hurl_deals_active_damage_and_can_split_its_two_bench_counters() {
    let mut pos = Position::vs(
        mon("Flutter Mane", &["Psychic Energy"; 3]),
        mon("Fezandipiti ex", &[]),
    );
    pos.board[OPP_BENCH] = pmon("JTG 70", &[]);
    pos.board[OPP_BENCH + 1] = pmon("JTG 70", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(target(OPP)));
    g.act(target(OPP_BENCH));
    g.act(target(OPP_BENCH + 1));
    assert_eq!(
        [g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)],
        [90, 10, 10]
    );
}

#[test]
fn enamorus_love_resonance_counts_a_type_shared_only_by_the_two_benches() {
    for shared in [false, true] {
        let mut pos = Position::vs(
            mon("Enamorus", &["Psychic Energy"; 3]),
            mon("Fezandipiti ex", &[]),
        );
        if shared {
            pos.board[1] = mon("N's Zekrom", &[]);
        }
        pos.board[OPP_BENCH] = mon("N's Zekrom", &[]);
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), if shared { 200 } else { 80 });
    }
}

/// Lillie's Pearl takes one Prize off only when its host has the Lillie trait and is
/// Knocked Out by attack damage (here a synthetic two-Prize Abra; Hex Hurl counters on the
/// Bench do not qualify).
#[test]
fn lillies_pearl_only_reduces_prizes_for_a_matching_host_knocked_out_by_attack_damage() {
    fn two_prize_abra(defs: &mut [prizeline_core::CardDef]) {
        defs[usize::from(pid("TWM", "80").0)].prize_value = 2;
    }
    fn two_prize_lillie_abra(defs: &mut [prizeline_core::CardDef]) {
        two_prize_abra(defs);
        defs[usize::from(pid("TWM", "80").0)].trait_mask =
            defs[usize::from(id("Lillie's Clefairy ex").0)].trait_mask;
    }
    for (matching, attack_damage, prizes_left) in
        [(true, true, 5), (false, true, 4), (true, false, 4)]
    {
        let abra = pmon("TWM 80", &[]).tools(&["Lillie's Pearl"]);
        let fez = mon("Fezandipiti ex", &[]);
        let (active, benched) = if attack_damage {
            (abra, fez)
        } else {
            (fez, abra)
        };
        let mut pos = Position::vs(mon("Flutter Mane", &["Psychic Energy"; 3]), active);
        pos.board[OPP_BENCH] = benched;
        pos.patch_defs = Some(if matching {
            two_prize_lillie_abra
        } else {
            two_prize_abra
        });
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(OPP_BENCH));
        g.act(target(OPP_BENCH));
        if attack_damage {
            g.act(target(OPP_BENCH));
        } else {
            g.act_p1(Action::EndTurn);
            g.act(ATTACK_0);
            g.act(target(OPP_BENCH));
            g.act(target(OPP_BENCH));
        }
        assert_eq!(
            g.view().own_prizes_len,
            prizes_left,
            "{matching} {attack_damage}"
        );
        assert!(g.view().opp_discard.contains(&id("Lillie's Pearl")));
    }
}

#[test]
fn lillies_pearl_reduces_the_attack_ko_award_on_lillies_clefairy_ex() {
    for pearl in [false, true] {
        let tools: &[&str] = if pearl { &["Lillie's Pearl"] } else { &[] };
        let mut pos = Position::vs(
            mon("Dragapult ex", &["Fire Energy", "Psychic Energy"]).under(&["Dreepy"]),
            mon("Lillie's Clefairy ex", &[]).tools(tools),
        );
        pos.board[OPP_BENCH] = mon("Fezandipiti ex", &[]);
        let mut g = pos.game();
        g.act(ATTACK_1);
        for _ in 0..7 {
            g.act(target(OPP_BENCH));
        }
        let v = g.view();
        assert_eq!(v.own_prizes_len, if pearl { 5 } else { 4 });
        assert!(v.opp_discard.contains(&id("Lillie's Clefairy ex")));
        assert_eq!(v.opp_discard.contains(&id("Lillie's Pearl")), pearl);
    }
}

/// Gravity Gemstone adds 1 to both Actives' Retreat Cost only while its holder is Active.
#[test]
fn gravity_gemstone_applies_to_both_actives_and_turns_off_on_the_bench() {
    let costs =
        |g: &Game| [0, OPP, 1, OPP_BENCH].map(|s| g.state.effective_retreat_cost(&g.spec, s));
    let mut pos = Position::vs(pmon("TWM 80", &["Psychic Energy"]), pmon("TWM 80", &[]));
    pos.board[1] = pmon("TWM 80", &[]).tools(&["Gravity Gemstone"]);
    pos.board[OPP_BENCH] = pmon("TWM 80", &[]);
    let mut g = pos.game();
    assert_eq!(costs(&g), [1, 1, 1, 1]);
    g.act(retreat(1));
    assert_eq!(costs(&g), [2, 2, 1, 1]);

    let mut pos = Position::vs(
        pmon("TWM 80", &["Psychic Energy"]).tools(&["Gravity Gemstone"]),
        pmon("TWM 80", &[]).tools(&["Air Balloon"]),
    );
    pos.board[1] = pmon("TWM 80", &[]);
    pos.board[OPP_BENCH] = pmon("TWM 80", &[]);
    pos.hand[0] = cards(&["Psychic Energy"]);
    let mut g = pos.game();
    assert_eq!(costs(&g), [2, 0, 1, 1]);
    assert!(!g.legal(retreat(1)));
    g.act(attach("Psychic Energy", 0));
    g.act(retreat(1));
    assert_eq!(costs(&g), [1, 0, 1, 1]);
}

/// Duskull's Come and Get You benches up to three Duskull (any printing) from the discard.
#[test]
fn duskull_come_and_get_you_benches_up_to_three_duskull_from_discard() {
    let mut pos = Position::vs(
        mon("Duskull", &["Psychic Energy"]),
        mon("Fezandipiti ex", &[]),
    );
    pos.discard[0] = vec![
        by_printing("SFA", "18"),
        card("Duskull"),
        card("Duskull"),
        printed("TWM 80"),
    ];
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(choose_card(printed("TWM 80"))));
    let mut none = g.fork();
    none.act(Action::Done);
    assert!(none.view().board[1].is_none());
    for _ in 0..3 {
        g.act(choose("Duskull"));
    }
    let v = g.view();
    assert!(
        v.board[1..4]
            .iter()
            .all(|s| s.as_ref().unwrap().root_def == Some(id("Duskull")))
    );
    assert!(v.board[4].is_none());
    assert!(!v.own_discard.contains(&id("Duskull")));
    assert!(v.own_discard.contains(&pid("TWM", "80")));

    let mut g = Position::vs(
        mon("Duskull", &["Psychic Energy"; 2]),
        mon("Fezandipiti ex", &[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 30);
}

/// Dusclops (5 counters) and Dusknoir (13 counters) Cursed Blast self-KO and give up a
/// Prize; Psyduck's Damp on either side blocks them.
#[test]
fn cursed_blast_self_kos_both_evolutions_unless_damp_is_in_play() {
    for (host, under, damage, tgt) in [
        ("Dusclops", &["Duskull"][..], 50, OPP),
        ("Dusknoir", &["Duskull", "Dusclops"][..], 130, OPP_BENCH),
    ] {
        for damp in [None, Some(Seat::P0), Some(Seat::P1)] {
            let mut pos = Position::vs(pmon("TWM 80", &[]), mon("Fezandipiti ex", &[]));
            pos.board[1] = mon(host, &[]).under(under);
            pos.board[OPP_BENCH] = mon("Fezandipiti ex", &[]);
            match damp {
                Some(Seat::P0) => pos.board[2] = mon("Psyduck", &[]),
                Some(Seat::P1) => pos.board[OPP_BENCH + 1] = mon("Psyduck", &[]),
                None => {}
            }
            let mut g = pos.game();
            let free = damp.is_none();
            assert_eq!(g.legal(ability(1)), free, "{host} {damp:?}");
            if free {
                g.act(ability(1));
                assert!(!g.legal(target(0)));
                g.act(target(tgt));
            }
            assert_eq!(g.damage(tgt), if free { damage } else { 0 });
            let v = g.view();
            assert_eq!(v.board[1].is_none(), free);
            assert_eq!(v.opp_prizes_len, if free { 5 } else { 6 });
            for c in ["Duskull", host] {
                assert_eq!(v.own_discard.contains(&id(c)), free);
            }
        }
    }
}

/// Dusknoir's Shadow Bind stops the Defending Pokemon retreating during the next turn only;
/// Dusclops's attack leaves retreat open.
#[test]
fn dusknoir_shadow_bind_locks_the_defender_for_one_turn() {
    for (attacker, under, energy, damage) in [
        ("Dusclops", &["Duskull"][..], 2, 50),
        ("Dusknoir", &["Duskull", "Dusclops"][..], 3, 150),
    ] {
        let mut pos = Position::vs(
            mon(attacker, &vec!["Psychic Energy"; energy]).under(under),
            mon("Fezandipiti ex", &["Psychic Energy"]),
        );
        pos.board[OPP_BENCH] = pmon("TWM 80", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), damage);
        let bound = attacker == "Dusknoir";
        assert_eq!(g.legal(retreat(OPP_BENCH)), !bound);
        if bound {
            g.act_p1(Action::EndTurn);
            g.act(Action::EndTurn);
            assert!(g.legal(retreat(OPP_BENCH)));
        }
    }
}

/// Lillie's Clefairy ex's Fairy Zone makes opposing (not its owner's) Dragon Pokemon weak
/// to Psychic.
#[test]
fn fairy_zone_doubles_full_moon_rondo_against_opposing_dragapult_only() {
    let dragapult = || mon("Dragapult ex", &[]).under(&["Dreepy"]);
    let mut pos = Position::vs(
        mon("Lillie's Clefairy ex", &["Psychic Energy"; 2]),
        mon("Dragapult ex", &["Psychic Energy"]).under(&["Dreepy"]),
    );
    pos.board[1] = dragapult();
    pos.board[OPP_BENCH] = pmon("TWM 80", &["Psychic Energy"]);
    pos.hand[1] = cards(&["Boss's Orders"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(retreat(OPP_BENCH));
    g.act_p1(play("Boss's Orders"));
    g.act_p1(target(1));
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 10);
}

/// Alakazam (TWM 82) has no Ability; Strange Hacking confuses and may move opposing damage
/// counters off the Active; Psychic scales with the Defending Pokemon's Energy units.
#[test]
fn alakazam_strange_hacking_confuses_and_moves_counters_then_psychic_counts_active_energy() {
    for move_counters in [false, true] {
        let energy: &[&str] = if move_counters {
            &["Neo Upper Energy"]
        } else {
            &[]
        };
        let mut pos = Position::vs(
            pmon("TWM 82", &["Psychic Energy"]).under(&["Abra", "Kadabra"]),
            mon("Dragapult ex", energy).under(&["Dreepy"]).dmg(30),
        );
        pos.board[OPP_BENCH] = pmon("JTG 70", &[]);
        pos.board[OPP_BENCH + 1] = pmon("JTG 70", &[]);
        let mut g = pos.game();
        assert!(!g.legal(ability(0)));
        g.act(ATTACK_0);
        assert_eq!(g.conditions(OPP), COND_CONFUSED);
        assert!(!g.legal(target(0)));
        if move_counters {
            for t in [OPP_BENCH, OPP_BENCH + 1] {
                g.act(target(OPP));
                assert!(!g.legal(target(OPP)));
                g.act(target(t));
                assert_eq!(g.damage(t), 10);
            }
        }
        g.act(Action::Done);
        let prior = if move_counters { 10 } else { 30 };
        assert_eq!(g.damage(OPP), prior);
        g.act_p1(Action::EndTurn);
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), prior + if move_counters { 110 } else { 10 });
    }
}

/// Strange Hacking moves all 256 counters off an eight-wide Area Zero Bench.
#[test]
fn alakazam_strange_hacking_can_move_all_256_counters_from_an_expanded_bench() {
    let mut pos = Position::vs(
        pmon("TWM 82", &["Psychic Energy"]).under(&["Abra", "Kadabra"]),
        mon("Fezandipiti ex", &[]),
    );
    for i in 0..8 {
        pos.board[OPP_BENCH + i] = if i < 4 {
            mon("Dragapult ex", &[])
                .under(&["Dreepy"])
                .dmg(310)
                .entered(2)
        } else {
            mon("Mega Lucario ex", &[])
                .under(&["Riolu"])
                .dmg(330)
                .entered(2)
        };
    }
    pos.bench_limit = [5, 8];
    pos.stadium = Some((card("Area Zero Underdepths"), Seat::P1));
    pos.turn = 15;
    let mut g = pos.game();
    g.act(ATTACK_0);
    for i in 0..8 {
        let s = OPP_BENCH + i;
        for _ in 0..g.damage(s) / 10 {
            g.act(target(s));
            g.act(target(OPP));
        }
        assert_eq!(g.damage(s), 0);
    }
    assert_eq!(g.damage(OPP), 2560);
    g.act(Action::Done);
    g.act(target(OPP_BENCH));
    assert_eq!(g.view().own_prizes_len, 4);
}

/// Frillish's Oceanic Gloom: 20 damage and the opponent cannot play Items next turn.
#[test]
fn frillish_oceanic_gloom_hits_for_20_and_item_locks_the_opponents_next_turn() {
    let mut pos = Position::vs(
        mon("Frillish", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Cynthia's Roselia", &[]).tools(&["Binding Mochi"]);
    pos.hand[1] = cards(&["Tool Scrapper", "Ultra Ball", "Psychic Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    g.settle();
    assert_eq!(
        (g.view().active_seat, g.view().phase),
        (Seat::P1, Phase::Main)
    );
    for item in ["Tool Scrapper", "Ultra Ball"] {
        assert!(!g.legal(play(item)), "{item} must be locked");
    }
    assert!(g.legal(attach("Psychic Energy", OPP)));
    let mut control = pos.game();
    control.act(Action::EndTurn);
    control.settle();
    assert!(control.legal(play("Tool Scrapper")));
}

/// Team Rocket's Chingling discards a random card from the opponent's hand (none when empty).
#[test]
fn team_rockets_chingling_discards_a_random_opposing_hand_card() {
    let mut pos = Position::vs(
        mon("Team Rocket's Chingling", &[]),
        mon("Mega Kangaskhan ex", &[]),
    );
    let opp_hand = ["Beldum", "Metal Energy", "Riolu"];
    pos.hand[1] = cards(&opp_hand);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.chance(0);
    let v = g.view();
    assert_eq!(v.opp_hand_len, 3 - 1 + 1);
    assert_eq!(v.opp_discard.len(), 1);
    assert!(ids(&opp_hand).contains(&v.opp_discard[0]));
    assert_eq!(g.damage(OPP), 0);
    pos.hand[1].clear();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.view().opp_discard.is_empty());
}

fn mega_gengar() -> SettledBoardSlot<'static> {
    mon("Mega Gengar ex", &[]).under(&["Haunter", "Gastly"])
}

fn mega_chandelure(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Chandelure ex", energy).under(&["Lampent", "Litwick"])
}

/// Lampent's Spreading Light benches up to three Lampent from the deck (no other cards),
/// limited by open Bench space.
#[test]
fn lampent_spreading_light_benches_up_to_three_lampent_from_the_deck() {
    let lampent = || pmon("PBL 37", &["Psychic Energy"]).under(&["Litwick"]);
    let mut pos = Position::vs(lampent(), mega_gengar());
    pos.board[1] = pmon("PBL 36", &[]);
    pos.deck[0] = vec![
        printed("PBL 36"),
        printed("WHT 17"),
        printed("WHT 17"),
        printed("WHT 17"),
        printed("WHT 17"),
    ];
    let mut g = pos.game();
    let deck_before = g.deck_len();
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done) && !g.legal(choose_def(pid("PBL", "36"))));
    for _ in 0..3 {
        g.act(choose_def(pid("WHT", "17")));
    }
    g.settle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(
        (1..5).map(|s| g.slot_def(s)).collect::<Vec<_>>(),
        [
            Some(pid("PBL", "36")),
            Some(pid("WHT", "17")),
            Some(pid("WHT", "17")),
            Some(pid("WHT", "17"))
        ]
    );
    assert_eq!(g.deck_len(), deck_before - 3);
    let mut pos = Position::vs(lampent(), mega_gengar());
    pos.board[1..4].fill(pmon("PBL 36", &[]));
    pos.board[4] = mon("Scorbunny", &[]);
    pos.deck[0] = vec![printed("WHT 17"), printed("WHT 17")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose_def(pid("WHT", "17")));
    g.settle();
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.slot_def(5), Some(pid("WHT", "17")));
}

/// Mega Chandelure ex: Binding Flame adds 50 per Benched copy; Phantom Maze adds 1 to the
/// opposing Active's Retreat Cost per copy in play.
#[test]
fn mega_chandelure_binding_flame_stacks_from_the_bench_and_phantom_maze_counts_modified_retreat() {
    for (bench_copies, expected) in [(0, 280), (1, 330)] {
        let mut pos = Position::vs(mega_chandelure(&["Psychic Energy"; 2]), mega_gengar());
        pos.board[1..=bench_copies].fill(mega_chandelure(&[]));
        let mut g = pos.game();
        assert_eq!(
            g.state.effective_retreat_cost(&g.spec, OPP),
            3 + bench_copies as u8
        );
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected);
    }
    let mut pos = Position::vs(mega_chandelure(&[]), mega_gengar());
    pos.board[1] = mega_chandelure(&[]);
    pos.board[OPP_BENCH] = mega_gengar();
    let g = pos.game();
    assert_eq!(
        [0, OPP_BENCH, OPP].map(|s| g.state.effective_retreat_cost(&g.spec, s)),
        [2, 2, 4]
    );
}

/// Lillie's Ribombee's evolve trigger (optional) may Bench any of the opponent's Basic
/// Pokemon from their hand.
#[test]
fn lillies_ribombee_inviting_wink_may_bench_the_opponents_basics_on_evolution() {
    let setup = || {
        let mut pos = Position::vs(mon("Lillie's Cutiefly", &[]), mega_gengar());
        pos.board[OPP_BENCH] = pmon("PBL 36", &[]);
        pos.hand = [
            cards(&["Lillie's Ribombee"]),
            vec![
                card("Scorbunny"),
                printed("WHT 17"),
                printed("PBL 36"),
                card("Psychic Energy"),
            ],
        ];
        let mut g = pos.game();
        g.act(evolve("Lillie's Ribombee", 0));
        g
    };
    let mut g = setup();
    assert_eq!(g.view().prompt_kind, PromptKind::VmConfirmTrigger);
    g.act(count(0));
    assert_eq!(g.view().opp_hand_len, 4);
    assert_eq!(g.slot_def(OPP_BENCH + 1), None);
    let mut g = setup();
    g.act(count(1));
    assert!(
        g.legal(Action::Done) && !g.legal(choose_def(pid("WHT", "17"))) && !g.legal(choose("Psychic Energy"))
    );
    g.act(choose("Scorbunny"));
    g.act(choose_def(pid("PBL", "36")));
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.view().opp_hand_len, 2);
    let benched: Vec<_> = (OPP_BENCH + 1..OPP_BENCH + 3)
        .filter_map(|s| g.slot_def(s))
        .collect();
    assert_eq!(sorted(benched), sorted(vec![id("Scorbunny"), pid("PBL", "36")]));
    assert_eq!(g.slot_def(0), Some(id("Lillie's Ribombee")));
    let mut g = setup();
    g.act(count(1));
    g.act(Action::Done);
    assert_eq!(g.view().opp_hand_len, 4);
}

/// Mew ex's Memory Helix uses a Benched Pokemon's attack paid with Mew's own Energy.
#[test]
fn mew_ex_memory_helix_borrows_benched_attacks_paid_by_mew() {
    let mut pos = Position::vs(mon("Mew ex", &["Darkness Energy"]), mega_chandelure(&[]));
    pos.board[1] = pmon("PFL 55", &[]).under(&["Gastly"]);
    let mut g = pos.game();
    assert!(!g.legal(ATTACK_0), "Mew's own attack needs Psychic");
    g.act(Action::Attack { attack_idx: 2 });
    assert_eq!(g.damage(OPP), 40);
    let mut pos = Position::vs(mon("Mew ex", &[]), mega_chandelure(&[]));
    pos.board[1] = pmon("PFL 55", &["Darkness Energy"]).under(&["Gastly"]);
    assert!(!pos.game().legal(Action::Attack { attack_idx: 2 }));
}

#[test]
fn mew_ex_teleportation_burst_deals_30_then_may_switch_with_the_bench() {
    for swap in [false, true] {
        let mut pos = Position::vs(mon("Mew ex", &["Psychic Energy"]), mega_gengar());
        pos.board[1] = pmon("PBL 36", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 30);
        g.act(count(u8::from(swap)));
        if swap {
            g.act(target(1));
        }
        assert_eq!(
            g.slot_def(0),
            Some(if swap { pid("PBL", "36") } else { id("Mew ex") })
        );
    }
    let mut g = Position::vs(mon("Mew ex", &["Psychic Energy"]), mega_gengar()).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.state.phase(), Phase::Main);
}

#[test]
fn annihilape_places_all_five_counters_on_one_chosen_bench_or_skips_an_empty_bench() {
    let mut pos = super::metal::vs_excadrill(pmon("PBL 41", &["Psychic Energy"; 2]));
    let mut alone = pos.game();
    alone.act(ATTACK_0);
    assert_eq!(alone.damage(OPP), 100);
    pos.board[OPP_BENCH] = mon("Duraludon", &[]);
    pos.board[OPP_BENCH + 1] = mon("Magearna", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(target(OPP)));
    g.act(target(OPP_BENCH + 1));
    assert_eq!(
        (g.damage(OPP), g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1)),
        (100, 0, 50)
    );
}

#[test]
fn annihilape_flips_only_on_lethal_attack_damage() {
    let mut pos = super::metal::vs_excadrill(pmon("PBL 41", &["Psychic Energy"; 2]));
    pos.board[OPP] = pmon("PBL 41", &[]);
    let mut nonlethal = pos.game();
    nonlethal.act(ATTACK_0);
    assert_eq!(nonlethal.damage(OPP), 100);
    pos.board[OPP].damage = 60;
    let mut g = pos.game();
    g.act(ATTACK_0);
    let mut heads = g.fork();
    heads.flip(true);
    assert_eq!(heads.damage(OPP), 140);
    g.flip(false);
    assert_eq!(g.slot_def(OPP), None);
    pos.board[OPP] = mon("Mega Excadrill ex", &[]);
    pos.board[OPP_BENCH] = pmon("PBL 41", &[]).dmg(100);
    let mut counters = pos.game();
    counters.act(ATTACK_0);
    counters.act(target(OPP_BENCH));
    assert_eq!(counters.slot_def(OPP_BENCH), None);
    assert_eq!(counters.view().own_prizes_len, 5);
}
