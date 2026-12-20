//! Stage 2 regressions: final five cards and Wave 6 ruling fixes.

use crate::test_harness::*;

const MEMORY_HELIX_SLOT1_ATTACK1: Action = Action::Attack { attack_idx: 3 };

fn sylveon_ex(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Sylveon ex", energy).under_card(printed("SSP 143"))
}

fn mega_lucario() -> SettledBoardSlot<'static> {
    mon("Mega Lucario ex", &[]).under_card(printed("MEG 76"))
}

/// Salvatore evolves from the deck into an Ability-less evolution of a creature in play,
/// including one that entered or already evolved this turn (Advanced Manual §C-12), while
/// blocking play when no creature on board has a catalog Ability-less evolution or after devolution.
#[test]
fn salvatore_evolves_abilityless_targets_including_same_turn_evolutions_and_gates_playability() {
    // 1. Newly entered Basic qualifies; Ability evolutions are skipped; same-turn hand evolution
    //    (Dreepy -> Drakloak -> Dragapult ex) is legal under Salvatore.
    let mut pos = Position::vs(
        mon("Dreepy", &[]).entered(1),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Slowpoke", &[]).entered(3);
    pos.board[2] = pmon("ASC 83", &[]).entered(1);
    pos.hand[0] = cards(&["Drakloak", "Salvatore"]);
    pos.deck[0] = cards(&["Dragapult ex", "Slowking", "Azumarill ex"]);
    let mut g = pos.game();
    let mut fresh = g.fork();
    fresh.act(play("Salvatore"));
    assert_eq!(
        sorted(fresh.choices()),
        ids(&["Slowking"]),
        "Azumarill ex has an Ability and Dreepy has no Ability-less Stage 1"
    );
    fresh.act(choose("Slowking"));
    assert_eq!(fresh.slot_choices(), [1]);
    fresh.act(target(1));
    fresh.settle();
    assert_eq!(
        fresh.slot_def(1),
        Some(id("Slowking")),
        "a creature put into play this turn qualifies"
    );
    assert_eq!(fresh.slot(1).under_evolutions, [id("Slowpoke")]);

    g.act(evolve("Drakloak", 0));
    g.act(play("Salvatore"));
    assert_eq!(
        sorted(g.choices()),
        ids(&["Dragapult ex", "Slowking"]),
        "Drakloak evolved this turn may still evolve into Dragapult ex via Salvatore"
    );
    g.act(choose("Dragapult ex"));
    assert_eq!(g.slot_choices(), [0]);
    g.act(target(0));
    g.settle();
    assert_eq!(g.slot_def(0), Some(id("Dragapult ex")));

    // 2. Stage-2-only board cannot play Salvatore even with a nonempty deck.
    let mut no_target = Position::vs(
        mon("Dragapult ex", &[]).under(&["Drakloak", "Dreepy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    no_target.hand[0] = cards(&["Salvatore"]);
    no_target.deck[0] = cards(&["Slowking"]);
    assert!(
        !no_target.game().legal(play("Salvatore")),
        "Stage 2 cannot evolve; Salvatore must be unplayable"
    );

    // 3. Devolved creature (SLOT_CANT_EVOLVE_THIS_TURN) cannot be evolved by Salvatore.
    let mut devolved = Position::vs(
        mon("Slowking", &[]).under(&["Slowpoke"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    devolved.hand[0] = cards(&["Strange Timepiece", "Salvatore"]);
    devolved.deck[0] = cards(&["Slowking"]);
    let mut dg = devolved.game();
    dg.act(play("Strange Timepiece"));
    dg.act(target(0));
    dg.settle();
    assert!(
        !dg.legal(play("Salvatore")),
        "devolved Slowpoke is locked from evolving this turn"
    );
}

/// Mystery Garden: discard an Energy card to draw up to the Psychic creature count, once
/// per turn, and only when at least one card would be drawn from a nonempty deck.
#[test]
fn mystery_garden_draws_to_the_psychic_creature_count_once_per_turn() {
    let garden = |hand: &[&str], deck: &[&str]| {
        let mut pos = Position::vs(mon("Mew ex", &[]), mon("Mega Kangaskhan ex", &[]));
        pos.stadium = Some((card("Mystery Garden"), Seat::P1));
        pos.board[1] = mon("Munkidori", &[]);
        pos.board[2] = sylveon_ex(&[]);
        pos.board[3] = mon("Piplup", &[]);
        pos.hand[0] = cards(hand);
        pos.deck = [cards(deck), cards(&["Piplup"])];
        pos.pad = Pad::Discard;
        pos
    };
    let deck = ["Abra", "Switch", "Rare Candy"];
    let mut g = garden(&["Psychic Energy", "Switch"], &deck).game();
    g.act(STADIUM_ACTION);
    g.act(choose("Psychic Energy"));
    g.settle();
    assert_eq!(
        sorted(g.hand()),
        ids(&["Abra", "Switch", "Switch"]),
        "three Psychic creatures in play"
    );
    assert!(g.discard().contains(&id("Psychic Energy")));
    assert!(!g.legal(STADIUM_ACTION), "once per turn");
    assert!(
        !garden(&["Switch", "Rare Candy"], &deck)
            .game()
            .legal(STADIUM_ACTION),
        "no Energy card to discard"
    );
    let full = ["Psychic Energy", "Switch", "Abra", "Rare Candy"];
    assert!(
        !garden(&full, &deck).game().legal(STADIUM_ACTION),
        "would draw nothing"
    );
    assert!(
        !garden(&["Psychic Energy"], &[])
            .game()
            .legal(STADIUM_ACTION),
        "empty deck"
    );
}

/// Seek Inspiration discards the top card and runs one of its attacks only when it is a
/// non-Rule Box creature, including copy attacks and another Slowking.
#[test]
fn slowking_seek_inspiration_copies_discarded_non_rule_box_attacks_including_copiers() {
    let seek = |top: &[Card]| {
        let slowking = pmon("SCR 58", &["Psychic Energy"; 3]).under(&["Slowpoke"]);
        let mut pos = Position::vs(
            slowking,
            mon("Dragapult ex", &[]).under(&["Dreepy", "Drakloak"]),
        );
        pos.deck[0] = top.to_vec();
        let mut g = pos.game();
        g.act(ATTACK_0);
        g
    };
    let mut g = seek(&[printed("DRI 87")]);
    g.act(count(1));
    g.settle();
    assert_eq!(
        g.damage(OPP),
        200,
        "Mimikyu's Tera copy of Dragapult ex's second attack"
    );
    assert!(g.discard().contains(&id("Team Rocket's Mimikyu")));
    let mut g = seek(&[printed("SCR 58"), printed("SCR 58")]);
    g.act(count(1));
    g.settle();
    assert_eq!(g.damage(OPP), 120, "another Slowking's printed attack");
    let mut g = seek(&[printed("SCR 58"), printed("DRI 87")]);
    g.act(count(0));
    g.act(count(0));
    g.settle();
    assert_eq!(
        g.damage(OPP),
        70,
        "Slowking → Slowking → Mimikyu → Dragapult ex"
    );
    let mut g = seek(&[card("Mew ex")]);
    g.settle();
    assert_eq!(g.damage(OPP), 0, "Rule Box creatures are skipped");
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn dewgong_wash_out_moves_benched_water_energy_to_the_active_only_when_possible() {
    let mut pos = Position::vs(
        mon("Mega Kangaskhan ex", &[]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = mon("Dewgong", &[]).under(&["Seel"]);
    pos.board[2] = mon("Seel", &["Psychic Energy"]);
    assert!(
        !pos.game().legal(ability(1)),
        "no Water-providing Energy on the Bench"
    );
    pos.board[2] = mon("Seel", &["Psychic Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ability(1));
    assert_eq!(g.slot_choices(), [2]);
    g.act(target(2));
    assert_eq!(
        g.choices(),
        [id("Water Energy")],
        "only Water-providing Energy moves"
    );
    g.act(choose("Water Energy"));
    assert_eq!(g.slot_choices(), [0], "the Active is the only destination");
    g.act(target(0));
    g.settle();
    assert_eq!(g.energy(0), [id("Water Energy")]);
    assert_eq!(g.energy(2), [id("Psychic Energy")]);
    assert!(!g.legal(ability(1)), "no further valid transfer");
}

#[test]
fn azumarill_ex_bubble_gathering_pulls_energy_to_itself_and_balloon_scales_with_psychic() {
    let azumarill = |energy| mon("Azumarill ex", energy).under(&["Marill"]);
    let mut pos = Position::vs(
        azumarill(&["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("ASC 83", &[]);
    assert!(
        !pos.game().legal(ability(0)),
        "no Energy on another friendly creature"
    );
    pos.board[1] = pmon("ASC 83", &["Psychic Energy", "Water Energy"]);
    let mut g = pos.game();
    g.act(ability(0));
    assert!(!g.legal(target(0)), "the host is never a source");
    assert_eq!(g.slot_choices(), [1]);
    g.act(target(1));
    g.act(choose("Psychic Energy"));
    assert_eq!(g.slot_choices(), [0], "the host is the only destination");
    g.act(target(0));
    g.settle();
    assert_eq!(g.energy(0), ids(&["Psychic Energy", "Psychic Energy"]));
    assert_eq!(g.energy(1), [id("Water Energy")]);
    for (energy, expected) in [
        (&["Water Energy"; 3][..], 60),
        (&["Psychic Energy", "Water Energy", "Water Energy"], 100),
        (&["Psychic Energy"; 3], 180),
    ] {
        let mut g = Position::vs(azumarill(energy), mon("Mega Kangaskhan ex", &[])).game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), expected, "{energy:?}");
    }
}

#[test]
fn accompanying_flute_needs_an_open_opposing_bench_slot() {
    let mut pos = Position::vs(mon("Rellor", &[]), pmon("JTG 70", &[]));
    pos.hand[0] = cards(&["Accompanying Flute"]);
    pos.deck[1] = vec![card("Rellor"), printed("MEG 88")];
    for s in 0..5 {
        pos.board[OPP_BENCH + s] = pmon("JTG 70", &[]);
    }
    assert!(!pos.game().legal(play("Accompanying Flute")), "full Bench");
    pos.board[OPP_BENCH + 4] = SettledBoardSlot::default();
    let mut g = pos.game();
    g.act(play("Accompanying Flute"));
    assert!(g.legal(choose_def(pid("MEG", "88"))));
    g.act(choose("Rellor"));
    assert_eq!(g.settle(), 1, "the filled Bench ends the picks");
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(OPP_BENCH + 4), Some(id("Rellor")));
}

#[test]
fn ns_plan_discards_team_rockets_energy_moved_onto_a_non_rocket_active() {
    let mut pos = Position::vs(pmon("JTG 70", &[]), pmon("JTG 70", &[]));
    pos.board[1] = mon("Team Rocket's Mimikyu", &["Team Rocket's Energy"]);
    pos.hand[0] = cards(&["N's Plan"]);
    let mut g = pos.game();
    g.act(play("N's Plan"));
    g.act(target(1));
    g.act(choose("Team Rocket's Energy"));
    g.act(target(0));
    g.settle();
    assert_eq!(
        g.view().phase,
        Phase::Main,
        "nothing is left to move a second time"
    );
    assert!(g.energy(0).is_empty() && g.energy(1).is_empty());
    assert!(g.discard().contains(&id("Team Rocket's Energy")));
}

#[test]
fn scoop_up_cyclone_reprint_imports_as_the_ace_spec() {
    let deck = parse_and_validate_standard_deck(
        "1 Scoop Up Cyclone PLB 95\n4 Piplup PFL 27\n55 Water Energy MEE 11",
    )
    .unwrap();
    assert_eq!(
        crate::worlds_2026::resolved_deck_def_ids(&deck)[0],
        id("Scoop Up Cyclone")
    );
    assert_eq!(
        parse_and_validate_standard_deck(
            "1 Scoop Up Cyclone PLB 95\n1 Scoop Up Cyclone TWM 162\n4 Piplup PFL 27\n54 Water Energy MEE 11"
        ),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

/// Boosted Evolution survives a Strange Timepiece devolution only in the Active Spot.
#[test]
fn eevee_devolved_by_strange_timepiece_re_evolves_only_while_active() {
    for (at, legal) in [(0, true), (1, false)] {
        let mut pos = Position::vs(
            mon("Mega Kangaskhan ex", &[]),
            mon("Mega Kangaskhan ex", &[]),
        );
        pos.board[1] = mon("Piplup", &[]);
        pos.board[at] = sylveon_ex(&[]).entered(1);
        pos.hand[0] = cards(&["Strange Timepiece"]);
        let mut g = pos.game();
        g.act(play("Strange Timepiece"));
        g.act(target(at));
        g.settle();
        assert_eq!(g.slot_def(at), Some(pid("SSP", "143")));
        assert!(g.slot(at).cant_evolve_this_turn);
        assert_eq!(g.legal(evolve("Sylveon ex", at)), legal, "slot {at}");
    }
}

/// Retreats the Active to slot 1, discarding the first offered Energy for each cost unit.
fn retreat_paying(g: &mut Game) {
    g.act(retreat(1));
    while g.state.phase() == Phase::AwaitPrompt {
        g.act(choose_def(g.choices()[0]));
    }
}

/// Mew ex borrowing Angelite obeys the shared last-turn lock in both directions and leaves
/// the attack history consistent.
#[test]
fn sylveon_ex_angelite_copied_by_mew_ex_shares_the_last_turn_lock() {
    let energy = ["Water Energy", "Lightning Energy", "Psychic Energy"];
    let angelite_via_mew = Action::Attack { attack_idx: 3 };
    let mut pos = Position::vs(mon("Mew ex", &energy), mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = sylveon_ex(&energy);
    pos.board[OPP_BENCH] = mon("Piplup", &[]);
    let mut g = pos.game();
    g.act(angelite_via_mew);
    g.act(target(OPP_BENCH));
    g.settle();
    assert_eq!(g.slot_def(OPP_BENCH), None);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(angelite_via_mew), "Mew's own use locks Mew");
    retreat_paying(&mut g);
    assert_eq!(g.slot_def(0), Some(id("Sylveon ex")));
    assert!(!g.legal(ATTACK_1), "Mew's use locks Sylveon ex too");
    assert!(g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_1), "the lock lasts one turn");

    let mut pos = Position::vs(sylveon_ex(&energy), mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Mew ex", &energy);
    let mut g = pos.game();
    g.act(ATTACK_1);
    g.act_p1(Action::EndTurn);
    retreat_paying(&mut g);
    assert!(
        !g.legal(angelite_via_mew),
        "Sylveon's own use locks the copy"
    );
    assert!(g.legal(Action::Attack { attack_idx: 2 }));
}

/// Goldeen's Festival trait satisfies Thwackey's Festival-Active requirement.
#[test]
fn goldeen_counts_as_a_festival_active_for_thwackey() {
    let mut pos = Position::vs(mon("Goldeen", &[]), mon("Mega Kangaskhan ex", &[]));
    pos.board[1] = mon("Thwackey", &[]).under(&["Grookey"]);
    pos.stadium = Some((card("Festival Grounds"), Seat::P0));
    pos.deck[0] = cards(&["Switch"]);
    let mut g = pos.game();
    g.act(ability(1));
    g.act(choose("Switch"));
    g.settle();
    assert_eq!(g.hand(), [id("Switch")]);
}

#[test]
fn raging_bolt_scr111_carries_the_ancient_trait() {
    assert_ne!(
        def_of("Raging Bolt").trait_mask & crate::traits::TRAIT_ANCIENT,
        0
    );
    assert_eq!(
        def_of_printing("ASC", "121").trait_mask & crate::traits::TRAIT_ANCIENT,
        0,
        "control: no Ancient tag"
    );
}

#[test]
fn palafin_zero_to_hero_never_prompts_on_an_empty_deck() {
    let mut pos = Position::vs(
        pmon("TWM 60", &["Water Energy"]).under(&["Finizen"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("WHT 35", &[]);
    pos.hand[0] = cards(&["Switch"]);
    pos.discard[0] = cards(&["Palafin ex"]);
    pos.pad = Pad::Discard;
    let mut g = pos.game();
    assert_eq!(g.deck_len(), 0);
    g.act(play("Switch"));
    g.act(target(1));
    assert_eq!(g.settle(), 0);
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.slot_def(1), Some(pid("TWM", "60")));
}

#[test]
fn dark_bell_is_unplayable_when_both_actives_are_already_confused() {
    let mut pos = Position::vs(
        mon("Rellor", &[]).cond(COND_CONFUSED),
        pmon("JTG 70", &[]).cond(COND_CONFUSED),
    );
    pos.hand[0] = cards(&["Dark Bell"]);
    assert!(!pos.game().legal(play("Dark Bell")));
    pos.board[0] = mon("Rellor", &[]);
    assert!(pos.game().legal(play("Dark Bell")));
}

#[test]
fn acerolas_mischief_shield_follows_the_creature_from_active_to_bench_and_back() {
    let mut pos = Position::vs(
        mon("Iron Leaves ex", &[]),
        mon("Tapu Koko ex", &["Lightning Energy"; 2]),
    );
    pos.board[OWN_BENCH] = mon("Hoothoot", &[]);
    pos.board[OPP_BENCH] = mon("Hoothoot", &[]);
    pos.hand[0] = cards(&["Acerola's Mischief", "Switch", "Switch"]);
    pos.prizes[1].truncate(2);
    let mut g = pos.game();
    g.act(play("Acerola's Mischief"));
    g.act(target(0));
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    g.act(play("Switch"));
    g.act(target(OWN_BENCH));
    g.settle();
    assert_eq!(g.slot_def(0), Some(id("Iron Leaves ex")));
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(0), 0);
}

#[test]
fn amulet_of_hope_requires_a_first_pick_while_the_deck_has_cards() {
    let mut pos = Position::vs(
        mon("Fan Rotom", &["Psychic Energy"]),
        mon("Hoothoot", &[]).tools(&["Amulet of Hope"]),
    );
    pos.board[OPP_BENCH] = mon("Rellor", &[]);
    pos.deck[1] = cards(&["Rellor", "Lucian"]);
    pos.stadium = Some((card("Community Center"), Seat::P0));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.state.chooser(), Seat::P1);
    assert!(!g.legal(Action::Done), "at least one card");
    g.act_p1(choose("Lucian"));
    assert!(g.legal(Action::Done));
}

/// Mega Brave's next-turn lock on Mew ex follows the copied species, not the bench slot.
#[test]
fn mew_ex_memory_helix_mega_brave_lock_survives_a_bench_reorder() {
    let mut pos = Position::vs(
        mon("Mew ex", &["Fighting Energy"; 2]),
        mon("Talonflame ex", &[]),
    );
    pos.board[1] = mega_lucario();
    pos.board[2] = mega_lucario();
    pos.deck[1] = cards(&["Piplup"]);
    pos.hand[0] = cards(&["Scoop Up Cyclone"]);
    let mut g = pos.game();
    g.act(MEMORY_HELIX_SLOT1_ATTACK1);
    assert_eq!(
        g.damage(OPP),
        270,
        "a copied attack keeps Mew's Psychic type, so no Resistance"
    );
    g.act_p1(Action::EndTurn);
    g.act(play("Scoop Up Cyclone"));
    g.act(target(1));
    g.settle();
    let attacks: Vec<Action> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::Attack { .. }))
        .collect();
    assert_eq!(
        attacks.len(),
        1,
        "only the remaining Lucario's first attack: {attacks:?}"
    );
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert_eq!(
        g.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::Attack { .. }))
            .count(),
        2
    );
}

#[test]
fn lampent_on_a_full_bench_and_cinderace_on_an_empty_bench_never_shuffle() {
    let mut pos = Position::vs(
        pmon("PBL 37", &["Psychic Energy"]).under(&["Litwick"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1..6].fill(pmon("PBL 36", &[]));
    pos.deck[0] = cards(&["Lampent"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 0);
    assert_eq!(g.view().active_seat, Seat::P1);
    let cinderace = pmon("MEG 28", &["Fire Energy"]).under(&["Raboot", "Scorbunny"]);
    let mut pos = Position::vs(cinderace, mon("Mega Kangaskhan ex", &[]));
    pos.deck[0] = cards(&["Fire Energy", "Scorbunny"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.settle(), 0);
    assert_eq!(g.damage(OPP), 50);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn slowking_copying_duskull_come_and_get_you_benches_the_discarded_duskull() {
    let mut pos = Position::vs(
        pmon("SCR 58", &["Psychic Energy"; 2]).under(&["Slowpoke"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.deck[0] = vec![printed("PRE 35")];
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(count(0)); // Come and Get You
    assert_eq!(
        g.choices(),
        [printed("PRE 35").0],
        "copied attack keeps Duskull's printed species for SameSpeciesAsSource"
    );
    g.act(Action::ChooseCardDef {
        def_id: printed("PRE 35").0,
    });
    g.settle();
    assert_eq!(g.slot_def(1), Some(printed("PRE 35").0));

    // Memory Helix borrowing Duskull's Come and Get You also keeps Duskull's species, not Mew ex.
    let mut mh = Position::vs(
        pmon("30C 66", &["Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    mh.board[1] = pmon("PRE 35", &[]);
    mh.discard[0] = vec![printed("30C 66"), printed("PRE 35")];
    let mut mg = mh.game();
    mg.act(Action::Attack { attack_idx: 2 }); // Duskull Come and Get You via Memory Helix
    assert_eq!(
        mg.choices(),
        [printed("PRE 35").0],
        "Memory Helix must offer Duskull, never Mew ex"
    );
    mg.act(Action::ChooseCardDef {
        def_id: printed("PRE 35").0,
    });
    mg.settle();
    assert_eq!(mg.slot_def(2), Some(printed("PRE 35").0));
}

#[test]
fn memory_helix_riolu_lock_blocks_only_accelerating_stab_not_other_riolu_printings() {
    let mut pos = Position::vs(
        pmon("30C 66", &["Fighting Energy"; 2]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("MEG 76", &[]);
    pos.board[2] = pmon("SCR 81", &[]);
    let mut g = pos.game();
    // Attack ordinals: 0-1 Mew ex, 2-3 MEG 76 Riolu (slot 2 = Accelerating Stab), 4-5 SCR 81 Riolu (slot 4 = Jab).
    g.act(Action::Attack { attack_idx: 2 });
    assert_eq!(g.damage(OPP), 30);
    g.act_p1(Action::EndTurn);
    let legal = g.legal_actions();
    assert!(
        !legal.contains(&Action::Attack { attack_idx: 2 }),
        "MEG 76 Accelerating Stab must be locked next turn"
    );
    assert!(
        legal.contains(&Action::Attack { attack_idx: 4 }),
        "SCR 81 Riolu's Jab is a different attack and must stay legal"
    );
}

#[test]
fn mew_ex_copying_seek_inspiration_into_accelerating_stab_locks_accelerating_stab_next_turn() {
    let mut pos = Position::vs(
        pmon("30C 66", &["Psychic Energy", "Fighting Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("SCR 58", &[]).under(&["Slowpoke"]);
    pos.board[2] = pmon("MEG 76", &[]);
    pos.deck[0] = vec![printed("MEG 76")];
    let mut g = pos.game();
    // Borrow Slowking's Seek Inspiration (attack_idx 2), discard MEG 76 Riolu, run Accelerating Stab.
    g.act(Action::Attack { attack_idx: 2 });
    assert_eq!(g.damage(OPP), 30);
    g.act_p1(Action::EndTurn);
    assert!(
        !g.legal(Action::Attack { attack_idx: 4 }),
        "copied Accelerating Stab must lock Accelerating Stab via Memory Helix next turn"
    );
    assert!(
        g.legal(Action::Attack { attack_idx: 2 }),
        "Seek Inspiration itself remains legal"
    );
}

#[test]
fn settled_snapshot_round_trip_preserves_program_attack_lock_and_acerola_switch_shield() {
    // 1. Program-keyed CantUseAttackSlot survives active_effects_view -> from_settled_main_snapshot.
    let mut pos = Position::vs(
        pmon("30C 66", &["Fighting Energy"; 2]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[1] = pmon("MEG 76", &[]);
    pos.board[2] = pmon("SCR 81", &[]);
    let mut g = pos.game();
    g.act(Action::Attack { attack_idx: 2 });
    g.act_p1(Action::EndTurn);
    let effects = g.state.active_effects_view();
    assert!(
        effects.iter().any(|e| e.kind == EffectKind::CantUseAttackSlot && (e.flags & 2) != 0),
        "program-id lock bit must be exported on SettledEffect"
    );
    let mut rebuilt = Position::vs(
        pmon("30C 66", &["Fighting Energy"; 2]),
        mon("Mega Kangaskhan ex", &[]),
    );
    rebuilt.turn = g.view().turn;
    rebuilt.board[1] = pmon("MEG 76", &[]);
    rebuilt.board[2] = pmon("SCR 81", &[]);
    rebuilt.effects = effects;
    let rg = rebuilt.game();
    assert!(!rg.legal(Action::Attack { attack_idx: 2 }));
    assert!(rg.legal(Action::Attack { attack_idx: 4 }));

    // 2. Acerola's Mischief Trainer shield flag (bit 0) survives settled round trip across a switch.
    let mut a_pos = Position::vs(mon("Mew ex", &[]), mon("Mega Kangaskhan ex", &["Psychic Energy"; 3]));
    a_pos.board[1] = mon("Munkidori", &[]);
    a_pos.hand[0] = cards(&["Acerola's Mischief", "Switch"]);
    a_pos.prizes[1] = cards(&["Psychic Energy"; 2]);
    let mut ag = a_pos.game();
    ag.act(play("Acerola's Mischief"));
    ag.act(target(0));
    ag.settle();
    let a_effects = ag.state.active_effects_view();
    assert!(
        a_effects.iter().any(|e| e.kind == EffectKind::PreventDamageAndEffectsFromFilter && (e.flags & 1) != 0),
        "Acerola Trainer-shield persistence bit must be exported on SettledEffect"
    );
    let mut a_rebuilt = Position::vs(mon("Mew ex", &[]), mon("Mega Kangaskhan ex", &["Psychic Energy"; 3]));
    a_rebuilt.turn = ag.view().turn;
    a_rebuilt.board[1] = mon("Munkidori", &[]);
    a_rebuilt.hand[0] = cards(&["Switch", "Switch"]);
    a_rebuilt.prizes[1] = cards(&["Psychic Energy"; 2]);
    a_rebuilt.effects = a_effects;
    let mut arg = a_rebuilt.game();
    // Switch Active -> Bench -> Active; shield must remain intact.
    arg.act(play("Switch"));
    arg.act(target(1));
    arg.act(play("Switch"));
    arg.act(target(1));
    arg.act(Action::EndTurn);
    arg.act_p1(ATTACK_0);
    assert_eq!(arg.damage(0), 0, "Acerola shield persisted through settled round trip and switch");
}

#[test]
fn devolving_same_turn_evolution_clears_evolved_this_turn_flag() {
    let mut pos = Position::vs(
        mon("Slowpoke", &[]).entered(1),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.hand[0] = cards(&["Slowking", "Strange Timepiece"]);
    let mut g = pos.game();
    g.act(evolve("Slowking", 0));
    assert!(g.slot(0).evolved_this_turn);
    g.act(play("Strange Timepiece"));
    g.act(target(0));
    g.settle();
    assert!(
        !g.slot(0).evolved_this_turn,
        "devolving must clear evolved_this_turn so native and FFI settled views agree"
    );
    assert!(g.slot(0).cant_evolve_this_turn);
}
