//! Ladder staples: Psychic/Fire/Lightning/Fighting attackers, the Poison package, and the
//! single-card mechanics they introduced (evolution and poisoned-retreat seat locks,
//! retaliation counters, heavy Poison, root swaps, board-wide damage reduction).

use crate::test_harness::*;
use crate::traits::TRAIT_LEGENDARY;
use prizeline_core::{COND_POISON_HEAVY, HEAVY_POISON_COUNTERS};

/// Tough, Weakness-neutral wall for most attackers here (340 HP, weak Water).
fn camerupt(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Camerupt ex", energy).under(&["Numel"])
}

fn dragalge(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Dragalge ex", energy).under(&["Skrelp"])
}

/// Act on every currently legal copy of `action` (auto-resolved single choices skip it).
fn act_if_legal(g: &mut Game, action: Action) {
    if g.legal(action) {
        g.act(action);
    }
}

fn opp_discard(g: &Game) -> Vec<CardDefId> {
    g.opp_view().own_discard
}

#[test]
fn bronzor_tackles_psychic_actives_for_forty() {
    let bronzor = || mon("Bronzor", &["Psychic Energy"]);
    let mut g = Position::vs(bronzor(), mon("Team Rocket's Wobbuffet", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    let mut g = Position::vs(bronzor(), mon("Groudon", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn bronzong_bars_evolving_from_hand_only_during_the_next_opposing_turn() {
    let bronzong = mon("Bronzong", &["Psychic Energy"]).under(&["Bronzor"]);
    let mut pos = Position::vs(bronzong, mon("Magmar", &[]));
    pos.hand[1] = cards(&["Magmortar"]);
    let mut g = pos.game();
    let mut free = g.fork();
    free.act(Action::EndTurn);
    assert!(free.legal(evolve("Magmortar", OPP)));

    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(evolve("Magmortar", OPP)));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(evolve("Magmortar", OPP)));
}

#[test]
fn bronzong_second_attack_deals_one_hundred() {
    let energy = ["Psychic Energy"; 3];
    let bronzong = mon("Bronzong", &energy).under(&["Bronzor"]);
    let mut g = Position::vs(bronzong, camerupt(&[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
}

#[test]
fn perilous_jungle_adds_two_counters_to_non_darkness_poison() {
    let mut pos = Position::vs(
        mon("Groudon", &[]).cond(COND_POISONED),
        mon("Skrelp", &[]).cond(COND_POISONED),
    );
    pos.stadium = Some((card("Perilous Jungle"), Seat::P0));
    let mut g = pos.game();
    g.act(Action::EndTurn);
    assert_eq!(g.damage(0), 30);
    assert_eq!(g.damage(OPP), 10, "Darkness creatures are exempt");
}

#[test]
fn curly_wall_needs_a_second_bouffalant_and_does_not_stack() {
    let hit_with_bench = |bench: &[&str]| {
        let mut pos = Position::vs(pmon("SCR 119", &[]), camerupt(&["Fire Energy"]));
        for (i, printing) in bench.iter().enumerate() {
            pos.board[OWN_BENCH + i] = pmon(printing, &[]);
        }
        let mut g = pos.game();
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        g.damage(0)
    };
    assert_eq!(hit_with_bench(&[]), 80);
    assert_eq!(hit_with_bench(&["SSP 151"]), 20);
    assert_eq!(hit_with_bench(&["SSP 151", "SCR 119"]), 20);
}

#[test]
fn curly_wall_skips_non_colorless_allies() {
    let mut pos = Position::vs(mon("Groudon", &[]), camerupt(&["Fire Energy"]));
    pos.board[OWN_BENCH] = pmon("SCR 119", &[]);
    pos.board[OWN_BENCH + 1] = pmon("SSP 151", &[]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 80);
}

#[test]
fn boundless_power_locks_the_attacker_through_its_next_turn() {
    let energy = ["Psychic Energy"; 3];
    let mut g = Position::vs(pmon("SCR 119", &energy), camerupt(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0));
}

#[test]
fn rellor_draws_one_or_bites_for_ten() {
    let rellor = || pmon("SSP 13", &["Grass Energy"]);
    let mut g = Position::vs(rellor(), camerupt(&[])).game();
    let before = g.hand().len();
    g.act(ATTACK_0);
    assert_eq!(g.hand().len(), before + 1);
    let mut g = Position::vs(rellor(), camerupt(&[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn annihilape_confuses_itself_or_knocks_out_both_actives() {
    let ape = || pmon("SSP 100", &["Fighting Energy"; 2]).under(&["Mankey", "Primeape"]);
    let mut pos = Position::vs(ape(), camerupt(&[]));
    pos.board[OWN_BENCH] = mon("Groudon", &[]);
    pos.board[OPP_BENCH] = mon("Groudon", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 130);
    assert_eq!(g.conditions(0), COND_CONFUSED);

    let mut g = pos.game();
    g.act(ATTACK_1);
    assert!(g.view().board[0].is_none() && g.view().board[OPP].is_none());
    assert!(g.discard().contains(&pid("SSP", "100")));
    assert!(opp_discard(&g).contains(&id("Mega Camerupt ex")));
}

#[test]
fn ready_to_ram_puts_six_counters_on_the_attacker_even_through_a_knock_out() {
    for preset in [0, 100] {
        let mut pos = Position::vs(
            pmon("SSP 151", &["Psychic Energy"; 2]).dmg(preset),
            camerupt(&["Fire Energy"]),
        );
        pos.board[OWN_BENCH] = mon("Groudon", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 40);
        g.act_p1(ATTACK_0);
        assert_eq!(g.damage(OPP), 100, "preset {preset}");
        if preset == 0 {
            assert_eq!(g.damage(0), 80);
        } else {
            assert!(g.discard().contains(&pid("SSP", "151")));
        }
    }
}

#[test]
fn smashing_headbutt_discards_two_energy() {
    let mut g = Position::vs(pmon("SSP 151", &["Psychic Energy"; 4]), camerupt(&[])).game();
    g.act(ATTACK_1);
    act_if_legal(&mut g, choose("Psychic Energy"));
    act_if_legal(&mut g, choose("Psychic Energy"));
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn ns_darumaka_attacks_for_twenty_and_fifty() {
    let darumaka = || mon("N's Darumaka", &["Fire Energy"; 3]);
    let mut g = Position::vs(darumaka(), camerupt(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    let mut g = Position::vs(darumaka(), camerupt(&[])).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 50);
}

#[test]
fn ns_darmanitan_back_draft_counts_opposing_basic_energy_in_discard() {
    let darmanitan = || mon("N's Darmanitan", &["Fire Energy"; 2]).under(&["N's Darumaka"]);
    let mut pos = Position::vs(darmanitan(), camerupt(&[]));
    pos.discard[1] = cards(&["Fire Energy", "Water Energy", "Fighting Energy", "Switch"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 90);
}

#[test]
fn ns_darmanitan_flamebody_cannon_discards_all_energy_and_snipes() {
    let energy = [
        "Fire Energy",
        "Fire Energy",
        "Fire Energy",
        "Psychic Energy",
    ];
    let darmanitan = mon("N's Darmanitan", &energy).under(&["N's Darumaka"]);
    let mut pos = Position::vs(darmanitan, camerupt(&[]));
    pos.board[OPP_BENCH] = mon("Groudon", &[]);
    pos.board[OPP_BENCH + 1] = mon("Skrelp", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.act(target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 90);
    assert_eq!(g.damage(OPP_BENCH), 90);
    assert_eq!(g.damage(OPP_BENCH + 1), 0);
    assert!(g.energy(0).is_empty());
    assert_eq!(
        g.discard()
            .iter()
            .filter(|&&d| d == id("Fire Energy"))
            .count(),
        3
    );
}

#[test]
fn rocket_mirror_moves_every_counter_from_a_benched_team_rockets_creature() {
    let energy = ["Psychic Energy"; 2];
    let mut pos = Position::vs(mon("Team Rocket's Wobbuffet", &energy), camerupt(&[]));
    pos.board[OWN_BENCH] = mon("Groudon", &[]).dmg(30);
    pos.board[OWN_BENCH + 1] = mon("Team Rocket's Wobbuffet", &[]).dmg(70);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.slot_choices(), [OWN_BENCH + 1]);
    g.act(target(OWN_BENCH + 1));
    assert_eq!(g.damage(OPP), 70);
    assert_eq!(g.damage(OWN_BENCH + 1), 0);
    assert_eq!(g.damage(OWN_BENCH), 30);

    pos.board[OWN_BENCH + 1] = SettledBoardSlot::default();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0, "no Team Rocket's creature on the Bench");
    let mut g = Position::vs(
        mon("Team Rocket's Wobbuffet", &["Psychic Energy"; 3]),
        camerupt(&[]),
    )
    .game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 70);
}

#[test]
fn mega_camerupt_roasting_heat_triples_against_a_burned_active() {
    let mut g = Position::vs(camerupt(&["Fire Energy"]), dragalge(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 80);
    let mut g = Position::vs(camerupt(&["Fire Energy"]), dragalge(&[]).cond(COND_BURNED)).game();
    g.act(ATTACK_0);
    assert_eq!(
        g.damage(OPP),
        240 + 20,
        "plus Burn at the Checkup that ends the turn"
    );
}

#[test]
fn mega_camerupt_volcanic_meteor_discards_two_energy() {
    let mut g = Position::vs(camerupt(&["Fire Energy"; 4]), dragalge(&[])).game();
    g.act(ATTACK_1);
    act_if_legal(&mut g, choose("Fire Energy"));
    act_if_legal(&mut g, choose("Fire Energy"));
    assert_eq!(g.damage(OPP), 280);
    assert_eq!(g.energy(0).len(), 2);
}

#[test]
fn lucario_hits_active_and_one_benched_creature() {
    let lucario = pmon("MEP 95", &["Fighting Energy"; 3]).under(&["Riolu"]);
    let mut pos = Position::vs(lucario, camerupt(&[]));
    pos.board[OPP_BENCH] = mon("Groudon", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    act_if_legal(&mut g, target(OPP_BENCH));
    assert_eq!(g.damage(OPP), 100);
    assert_eq!(g.damage(OPP_BENCH), 60);
}

#[test]
fn numel_burns_an_attacker_that_damages_it() {
    let mut g = Position::vs(pmon("ASC 27", &[]), pmon("DLR 53", &["Fighting Energy"; 2])).game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 40);
    assert_ne!(g.conditions(OPP) & COND_BURNED, 0);

    let mut g = Position::vs(pmon("ASC 27", &["Fire Energy"; 2]), camerupt(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn skrelp_attacks_for_ten() {
    let mut g = Position::vs(mon("Skrelp", &["Darkness Energy"]), camerupt(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn corrosive_liquid_strips_every_opposing_tool_and_special_energy() {
    let energy = ["Psychic Energy"; 2];
    let mut pos = Position::vs(
        dragalge(&energy),
        mon("Groudon", &["Ignition Energy", "Fighting Energy"]).tools(&["Custom Vest"]),
    );
    pos.board[OPP_BENCH] = mon("Skrelp", &["Ignition Energy"]).tools(&["Custom Vest"]);
    pos.board[OWN_BENCH] = mon("Skrelp", &["Ignition Energy"]).tools(&["Custom Vest"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert!(g.tools(OPP).is_empty() && g.tools(OPP_BENCH).is_empty());
    assert_eq!(g.energy(OPP), [id("Fighting Energy")]);
    assert!(g.energy(OPP_BENCH).is_empty());
    assert_eq!(
        g.tools(OWN_BENCH),
        [id("Custom Vest")],
        "own side untouched"
    );
    let discard = opp_discard(&g);
    assert_eq!(
        discard.iter().filter(|&&d| d == id("Custom Vest")).count(),
        2
    );
    assert_eq!(
        discard
            .iter()
            .filter(|&&d| d == id("Ignition Energy"))
            .count(),
        2
    );
}

#[test]
fn pernicious_poison_places_sixteen_counters_plus_jungle_extras() {
    let energy = ["Water Energy", "Darkness Energy"];
    for jungle in [false, true] {
        let mut pos = Position::vs(dragalge(&energy), camerupt(&[]));
        if jungle {
            pos.stadium = Some((card("Perilous Jungle"), Seat::P1));
        }
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.conditions(OPP), COND_POISONED | COND_POISON_HEAVY);
        // The attack ends the turn; its Checkup applies the Poison once.
        let extra = if jungle { 20 } else { 0 };
        assert_eq!(g.damage(OPP), 10 * HEAVY_POISON_COUNTERS + extra);
    }
}

#[test]
fn ordinary_poison_replaces_pernicious_poison() {
    let heavy = COND_POISONED | COND_POISON_HEAVY;
    let mut g = Position::vs(
        mon("Brute Bonnet", &["Darkness Energy"]),
        camerupt(&[]).cond(heavy),
    )
    .game();
    g.act(ATTACK_0);
    assert_eq!(g.conditions(OPP), COND_POISONED);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn roxies_performance_keeps_poisoned_opponents_from_retreating() {
    let mut pos = Position::vs(
        mon("Groudon", &[]),
        mon("Skrelp", &["Darkness Energy"]).cond(COND_POISONED),
    );
    pos.board[OPP_BENCH] = mon("Groudon", &[]);
    pos.hand[0] = cards(&["Roxie's Performance"]);
    let mut free = pos.game();
    free.act(Action::EndTurn);
    assert!(free.legal(retreat(OPP_BENCH)));

    let mut g = pos.game();
    g.act(play("Roxie's Performance"));
    g.act(Action::EndTurn);
    assert!(!g.legal(retreat(OPP_BENCH)));
    g.act_p1(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat(OPP_BENCH)), "lock lasts one opposing turn");

    pos.board[OPP] = mon("Skrelp", &["Darkness Energy"]);
    let mut g = pos.game();
    g.act(play("Roxie's Performance"));
    g.act(Action::EndTurn);
    assert!(
        g.legal(retreat(OPP_BENCH)),
        "unpoisoned creatures retreat freely"
    );
}

#[test]
fn transformation_tome_needs_a_pair_and_swaps_the_root_in_place() {
    let mut pos = Position::vs(mon("Magmar", &["Fire Energy"]).dmg(30), camerupt(&[]));
    pos.discard[0] = cards(&["Groudon"]);
    pos.hand[0] = cards(&["Transformation Tome"]);
    assert!(!pos.game().legal(play("Transformation Tome")));

    pos.hand[0] = cards(&["Transformation Tome"; 2]);
    let mut g = pos.game();
    g.act(play("Transformation Tome"));
    act_if_legal(&mut g, choose("Transformation Tome"));
    act_if_legal(&mut g, target(0));
    act_if_legal(&mut g, choose("Groudon"));
    assert_eq!(g.slot_def(0), Some(id("Groudon")));
    assert_eq!(g.damage(0), 30);
    assert_eq!(g.energy(0), [id("Fire Energy")]);
    assert!(g.hand().is_empty());
    assert_eq!(
        sorted(g.discard()),
        sorted(ids(&[
            "Magmar",
            "Transformation Tome",
            "Transformation Tome"
        ]))
    );

    pos.discard[0] = cards(&["Magmortar"]);
    assert!(
        !pos.game().legal(play("Transformation Tome")),
        "needs a Basic creature in the discard"
    );
}

#[test]
fn magmar_searches_up_to_two_basic_energy() {
    let mut pos = Position::vs(pmon("DLR 20", &["Fire Energy"]), camerupt(&[]));
    pos.deck[0] = cards(&["Groudon", "Lightning Energy", "Fire Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.choices().contains(&id("Groudon")));
    g.act(choose("Lightning Energy"));
    g.act(choose("Fire Energy"));
    g.settle();
    let hand = g.hand();
    assert!(hand.contains(&id("Lightning Energy")) && hand.contains(&id("Fire Energy")));
}

#[test]
fn buddy_boost_attaches_fire_and_lightning_only_to_electivire_and_magmortar() {
    let mut pos = Position::vs(mon("Magmortar", &[]).under(&["Magmar"]), camerupt(&[]));
    pos.board[OWN_BENCH] = mon("Electivire", &[]).under(&["Electabuzz"]);
    pos.board[OWN_BENCH + 1] = mon("Magmar", &[]);
    pos.hand[0] = cards(&[
        "Fire Energy",
        "Fire Energy",
        "Lightning Energy",
        "Water Energy",
    ]);
    let mut g = pos.game();
    g.act(ability(0));
    assert_eq!(
        g.choices(),
        sorted(ids(&["Fire Energy", "Lightning Energy"]))
    );
    g.act(choose("Fire Energy"));
    assert_eq!(g.slot_choices(), [0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(
        g.choices(),
        [id("Lightning Energy")],
        "never two of one type"
    );
    g.act(choose("Lightning Energy"));
    assert_eq!(g.slot_choices(), [0, OWN_BENCH]);
    g.act(target(OWN_BENCH));
    assert_eq!(
        g.energy(OWN_BENCH),
        sorted(ids(&["Fire Energy", "Lightning Energy"]))
    );
    assert!(!g.legal(ability(0)), "once per turn");

    pos.hand[0] = cards(&["Water Energy"]);
    assert!(!pos.game().legal(ability(0)));
}

#[test]
fn electabuzz_benches_up_to_two_basic_creatures() {
    let mut pos = Position::vs(pmon("DLR 30", &["Lightning Energy"]), camerupt(&[]));
    pos.deck[0] = cards(&["Groudon", "Magmortar", "Skrelp"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.choices().contains(&id("Magmortar")));
    g.act(choose("Groudon"));
    g.act(choose("Skrelp"));
    g.settle();
    let bench = sorted(vec![
        g.slot_def(OWN_BENCH).unwrap(),
        g.slot_def(OWN_BENCH + 1).unwrap(),
    ]);
    assert_eq!(bench, sorted(ids(&["Groudon", "Skrelp"])));
}

#[test]
fn electivire_paralyzes_on_heads() {
    for heads in [false, true] {
        let electivire = mon("Electivire", &["Lightning Energy"; 2]).under(&["Electabuzz"]);
        let mut g = Position::vs(electivire, camerupt(&[])).game();
        g.act(ATTACK_0);
        g.flip(heads);
        assert_eq!(g.damage(OPP), 30);
        assert_eq!(g.conditions(OPP) & COND_PARALYZED != 0, heads);
    }
}

#[test]
fn voltaic_hammer_deals_sixty_per_chosen_basic_energy() {
    let energy = [
        "Lightning Energy",
        "Lightning Energy",
        "Lightning Energy",
        "Psychic Energy",
    ];
    let electivire = mon("Electivire", &energy).under(&["Electabuzz"]);
    let g = Position::vs(electivire, camerupt(&[])).game();
    for picks in [0, 2] {
        let mut g = g.fork();
        g.act(ATTACK_1);
        for _ in 0..picks {
            g.act(choose("Lightning Energy"));
        }
        g.act(Action::Done);
        assert_eq!(g.damage(OPP), 60 * picks as u16);
        assert_eq!(g.energy(0).len(), 4 - picks);
    }
}

#[test]
fn groudon_hits_harder_with_a_legendary_stadium() {
    let groudon = || pmon("DLR 53", &["Fighting Energy"; 3]);
    let mut g = Position::vs(groudon(), camerupt(&[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);

    let mut pos = Position::vs(groudon(), camerupt(&[]));
    pos.stadium = Some((card("Perilous Jungle"), Seat::P1));
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);

    let [left, right] = [printed("DLR 94"), printed("DLR 95")];
    pos.stadium = None;
    pos.hand[0] = vec![left, right];
    let mut g = pos.game();
    g.act(play_card(left));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 270);
}

#[test]
fn legendary_trait_tracks_printed_names() {
    let pool = crate::compile_standard_card_pool().unwrap();
    for (entry, def) in crate::all_standard_cards().iter().zip(&pool.card_defs) {
        assert_eq!(
            entry.canonical_name.contains("Legendary"),
            def.trait_mask & TRAIT_LEGENDARY != 0,
            "{}",
            entry.canonical_name
        );
    }
}
