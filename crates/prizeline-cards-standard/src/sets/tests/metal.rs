//! Metal Pokemon behavior.

use crate::test_harness::*;

fn mega_excadrill() -> SettledBoardSlot<'static> {
    mon("Mega Excadrill ex", &[]).under(&["Drilbur"])
}

#[test]
fn metang_evolves_from_either_beldum_printing() {
    for beldum in ["CRI 59", "TEF 113"] {
        let mut pos = Position::vs(pmon(beldum, &[]), mega_excadrill());
        pos.hand[0] = vec![printed("TEF 114")];
        let g = pos.game();
        assert!(
            g.legal(Action::Evolve {
                def_id: pid("TEF", "114"),
                slot: 0
            }),
            "{beldum}"
        );
    }
}

#[test]
fn duraludon_hammer_in_is_flat_and_raging_hammer_scales_with_own_damage_counters() {
    for (own_damage, attack_idx, expected) in [
        (0, 0, 30),
        (60, 0, 30),
        (0, 1, 80),
        (50, 1, 130),
        (120, 1, 200),
    ] {
        let energy = ["Metal Energy", "Metal Energy", "Psychic Energy"];
        let mut pos = Position::vs(mon("Duraludon", &energy).dmg(own_damage), mega_excadrill());
        // Damage on a benched creature never feeds Raging Hammer.
        pos.board[1] = mon("Honedge", &[]).dmg(50);
        let mut g = pos.game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected, "{own_damage} {attack_idx}");
        assert_eq!(g.damage(0), own_damage);
    }
}

#[test]
fn honedge_beldum_and_minccino_basic_attacks() {
    for (attacker, attack_idx, expected, recoil) in [
        ("POR 56", 0, 10, 0),
        ("CRI 59", 0, 10, 0),
        ("CRI 59", 1, 20, 0),
        ("CRI 72", 0, 30, 10),
    ] {
        let energy = ["Metal Energy", "Psychic Energy"];
        let mut g = Position::vs(pmon(attacker, &energy), mega_excadrill()).game();
        g.act(Action::Attack { attack_idx });
        assert_eq!(g.damage(OPP), expected, "{attacker} {attack_idx}");
        assert_eq!(g.damage(0), recoil, "{attacker} {attack_idx}");
    }
    // Beldum's first attack needs Metal specifically.
    let g = Position::vs(pmon("CRI 59", &["Psychic Energy"; 2]), mega_excadrill()).game();
    assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
}

#[test]
fn wish_granter_draws_up_to_seven_and_never_discards() {
    for (hand_size, expected) in [(0usize, 7usize), (3, 7), (7, 7), (9, 9)] {
        let mut pos = Position::vs(
            mon("Jirachi ex", &["Grass Energy"]),
            mon("Lillie's Clefairy ex", &[]),
        );
        pos.hand[0] = vec![card("Water Energy"); hand_size];
        let mut g = pos.game();
        let deck_before = g.deck_len() as usize;
        g.act(ATTACK_0);
        assert_eq!(g.hand().len(), expected, "hand {hand_size}");
        assert_eq!(deck_before - g.deck_len() as usize, expected - hand_size);
        assert_eq!(g.damage(OPP), 0);
    }
}

#[test]
fn swift_ignores_weakness_and_defender_damage_reduction() {
    // The defender is weak to Metal (2x would KO its 190 HP) and may carry a lasting
    // 30-damage reduction; neither applies.
    assert_eq!(
        def_of("Lillie's Clefairy ex").weakness,
        Some(Element::Metal)
    );
    let reduction = effect(EffectKind::ReduceDamageTakenHost, Seat::P1, Some(OPP), 30);
    for effects in [vec![], vec![reduction]] {
        let mut pos = Position::vs(
            mon("Jirachi ex", &["Grass Energy"; 3]),
            mon("Lillie's Clefairy ex", &[]),
        );
        pos.effects = effects;
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 150);
    }
}

#[test]
fn heatran_discards_all_metal_providers_and_keeps_off_type_energy() {
    let energy = [
        "Metal Energy",
        "Prism Energy",
        "Fire Energy",
        "Metal Energy",
    ];
    let mut g = Position::vs(mon("Heatran", &energy), mon("Mega Kangaskhan ex", &[])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
    assert_eq!(g.energy(0), [id("Fire Energy")]);
    assert_eq!(
        sorted(g.discard()),
        ids(&["Metal Energy", "Metal Energy", "Prism Energy"])
    );
    let g = Position::vs(
        mon("Heatran", &["Fire Energy"; 3]),
        mon("Mega Kangaskhan ex", &[]),
    )
    .game();
    assert!(!g.legal(ATTACK_0));
}

#[test]
fn heatran_burns_the_attacker_even_on_a_knockout() {
    for initial_damage in [0, 90] {
        let vigoroth = mon("Vigoroth", &["Water Energy"; 2]).under(&["Slakoth"]);
        let mut pos = Position::vs(vigoroth, mon("Heatran", &[]).dmg(initial_damage));
        pos.board[OPP_BENCH] = mon("Slakoth", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_ne!(g.conditions(0) & COND_BURNED, 0);
        if initial_damage == 0 {
            g.flip(false);
            assert_eq!((g.damage(0), g.damage(OPP)), (20, 50));
        } else {
            assert!(g.view().opp_discard.contains(&id("Heatran")));
        }
    }
}

fn genesect(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Genesect ex", energy)
}

fn excadrill(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon("Mega Excadrill ex", energy).under(&["Drilbur"])
}

fn metang() -> SettledBoardSlot<'static> {
    mon("Metang", &[]).under_card(printed("TEF 113"))
}

#[test]
fn beldum_dig_claws_is_flat_and_iron_tackle_recoils_ten() {
    let mut pos = Position::vs(
        pmon(
            "TEF 113",
            &["Metal Energy", "Psychic Energy", "Psychic Energy"],
        ),
        genesect(&[]),
    );
    pos.board[1] = pmon("SCR 81", &[]);
    let mut claws = pos.game();
    claws.act(ATTACK_0);
    assert_eq!((claws.damage(OPP), claws.damage(0)), (10, 0));
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!((g.damage(OPP), g.damage(0)), (50, 10));
}

/// Metang's ability looks at the top of the deck, attaches any seen Metal Energy to any of
/// the owner's Pokemon one at a time, bottoms the rest, and is once per copy per turn.
#[test]
fn metang_attaches_seen_metal_energy_anywhere_and_bottoms_the_rest() {
    let mut pos = Position::vs(pmon("SCR 81", &[]), genesect(&[]));
    pos.board[1] = metang();
    pos.board[2] = metang();
    pos.deck[0] = cards(&[
        "Metal Energy",
        "Riolu",
        "Metal Energy",
        "Fighting Energy",
        "Metal Energy",
    ]);
    let mut g = pos.game();
    let deck = g.deck_len();
    assert!(g.legal(ability(1)) && g.legal(ability(2)));
    g.act(ability(1));
    assert_eq!(g.legal_actions(), [Action::Done, choose("Metal Energy")]);
    assert!(g.opp_view().legal_actions.is_empty());
    let mut declined = g.fork();
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.deck_len(), deck);
    assert!(!declined.legal(ability(1)) && declined.legal(ability(2)));
    g.act(choose("Metal Energy"));
    assert_eq!(g.legal_actions(), [target(0), target(1), target(2)]);
    g.act(target(0));
    g.act(choose("Metal Energy"));
    g.act(target(2));
    while g.state.phase() == Phase::AwaitPrompt {
        assert_eq!(g.legal_actions(), [Action::Done]);
        g.act(Action::Done);
    }
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 2);
    assert_eq!(
        [g.energy(0), g.energy(1), g.energy(2)],
        [ids(&["Metal Energy"]), vec![], ids(&["Metal Energy"])]
    );
    assert!(g.hand().is_empty());
    assert!(!g.legal(ability(1)) && g.legal(ability(2)));
}

/// Genesect ex tutors up to two Metal evolutions (revealed); its attack's Protect Charge
/// takes 30 off the next hit during the opponent's next turn only.
#[test]
fn genesect_tutors_up_to_two_metal_evolutions_and_protect_charge_softens_the_next_hit() {
    let mut pos = Position::vs(
        genesect(&["Metal Energy", "Metal Energy", "Psychic Energy"]),
        excadrill(&["Metal Energy", "Metal Energy"]),
    );
    pos.deck[0] = cards(&[
        "Beldum",
        "Metang",
        "Mega Skarmory ex",
        "Mega Excadrill ex",
        "Metang",
    ]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ability(0));
    assert_eq!(
        g.legal_actions(),
        [Action::Done, choose("Metang"), choose("Mega Excadrill ex")]
    );
    g.act(choose("Metang"));
    g.act(choose("Mega Excadrill ex"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.deck_len(), deck - 2);
    assert_eq!(sorted(g.hand()), ids(&["Metang", "Mega Excadrill ex"]));
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        ids(&["Metang", "Mega Excadrill ex"])
    );
    assert!(!g.legal(ability(0)));
    let mut ended = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 60);
    ended.act(Action::EndTurn);
    ended.act_p1(ATTACK_0);
    assert_eq!(ended.damage(0), 90);
    assert_eq!(ended.deck_len(), deck - 2 - 2 - 1);
}

/// Full Metal Lab: Metal Pokemon on both sides take 30 less; stacks with Protect Charge.
#[test]
fn full_metal_lab_shields_metal_creatures_on_both_sides_and_stacks_with_protect_charge() {
    let mut pos = Position::vs(
        genesect(&["Metal Energy", "Metal Energy", "Psychic Energy"]),
        excadrill(&["Metal Energy", "Metal Energy"]),
    );
    pos.hand[0] = cards(&["Full Metal Lab"]);
    let mut g = pos.game();
    g.act(play("Full Metal Lab"));
    assert_eq!(g.view().stadium, Some((id("Full Metal Lab"), Seat::P0)));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 30);
    let mut pos = Position::vs(
        genesect(&["Metal Energy", "Metal Energy", "Psychic Energy"]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.stadium = Some((card("Full Metal Lab"), Seat::P0));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150);
}

#[test]
fn mega_skarmory_shuffles_its_energy_away_and_snipes_any_target_for_220() {
    let mut pos = Position::vs(
        mon(
            "Mega Skarmory ex",
            &["Metal Energy", "Metal Energy", "Psychic Energy"],
        ),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.board[OPP_BENCH] = excadrill(&[]);
    for (snipe, other) in [(OPP, OPP_BENCH), (OPP_BENCH, OPP)] {
        let mut g = pos.game();
        let deck = g.deck_len();
        g.act(ATTACK_0);
        assert_eq!(g.legal_actions(), [target(OPP), target(OPP_BENCH)]);
        g.act(target(snipe));
        g.shuffle();
        assert!(g.energy(0).is_empty());
        assert_eq!(g.deck_len(), deck + 3);
        assert_eq!((g.damage(snipe), g.damage(other)), (220, 0));
    }
}

/// Mega Excadrill ex evolves from either Drilbur; its first attack mills two from the
/// opponent's deck; its second adds 130 only with two extra Energy beyond its cost.
#[test]
fn mega_excadrill_evolves_from_either_drilbur_mills_two_and_scales_with_extra_energy() {
    for base in ["TEF 85", "PBL 46"] {
        let mut pos = Position::vs(pmon(base, &["Metal Energy"; 2]), excadrill(&[]));
        pos.deck[1] = cards(&["Riolu", "Beldum", "Team Rocket's Chingling"]);
        pos.hand[0] = cards(&["Mega Excadrill ex"]);
        let mut g = pos.game();
        let opp_deck = g.view().opp_deck_len;
        g.act(evolve("Mega Excadrill ex", 0));
        assert_eq!(g.slot(0).under_evolutions, [printed(base).0]);
        assert!(!g.legal(ATTACK_1));
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 90);
        assert_eq!(g.view().opp_deck_len, opp_deck - 2 - 1);
        assert_eq!(sorted(g.view().opp_discard), ids(&["Riolu", "Beldum"]));
    }
    let m = "Metal Energy";
    let p = "Psychic Energy";
    for (energy, expected) in [
        (&[m, m, m][..], 200),
        (&[m, m, m, p][..], 200),
        (&[m, m, m, p, p][..], 330),
    ] {
        let mut g = Position::vs(excadrill(energy), excadrill(&[])).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn prinplup_pecks_for_twenty_and_targeted_dive_hits_only_the_bench_without_weakness() {
    let prinplup = mon("Prinplup", &["Psychic Energy"; 3]).under(&["Piplup"]);
    let pos = Position::vs(prinplup, genesect(&[]));
    let mut peck = pos.game();
    peck.act(ATTACK_0);
    assert_eq!(peck.damage(OPP), 20);
    let mut empty = pos.game();
    empty.act(ATTACK_1);
    assert_eq!(
        (empty.view().phase, empty.view().active_seat),
        (Phase::Main, Seat::P1)
    );
    assert_eq!(empty.damage(OPP), 0);
    let mut pos = pos;
    pos.board[OPP_BENCH] = mon("Volcanion ex", &[]);
    pos.board[OPP_BENCH + 1] = mon("Mega Skarmory ex", &[]);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(
        g.legal_actions(),
        [target(OPP_BENCH), target(OPP_BENCH + 1)]
    );
    g.act(target(OPP_BENCH));
    assert_eq!(
        [g.damage(OPP_BENCH), g.damage(OPP_BENCH + 1), g.damage(OPP)],
        [70, 0, 0]
    );
}

/// Empoleon ex evolves from Prinplup; Iron Feathers takes 60 off the next hit.
#[test]
fn empoleon_evolves_from_prinplup_and_iron_feathers_softens_the_next_hit_by_sixty() {
    let mut pos = Position::vs(mon("Prinplup", &[]).under(&["Piplup"]), genesect(&[]));
    pos.hand[0] = cards(&["Empoleon ex"]);
    let mut g = pos.game();
    g.act(evolve("Empoleon ex", 0));
    assert_eq!(g.slot(0).under_evolutions, [id("Prinplup"), id("Piplup")]);
    let mut g = Position::vs(
        mon(
            "Empoleon ex",
            &["Metal Energy", "Metal Energy", "Psychic Energy"],
        )
        .under(&["Prinplup", "Piplup"]),
        genesect(&["Metal Energy", "Metal Energy", "Psychic Energy"]),
    )
    .game();
    let mut ended = g.fork();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 210);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 90);
    ended.act(Action::EndTurn);
    ended.act_p1(ATTACK_0);
    assert_eq!(ended.damage(0), 150);
}

/// Emperor's Stance blocks opposing attack effects (Paralysis) but not their damage.
#[test]
fn empoleon_emperors_stance_blocks_opposing_attack_effects_but_not_their_damage() {
    for (defender, under, damage, paralyzed) in [
        ("Empoleon ex", &["Prinplup", "Piplup"][..], 20, false),
        ("Prinplup", &["Piplup"][..], 40, true),
    ] {
        let mut g = Position::vs(
            mon(defender, &[]).under(under),
            mon("Mareep", &["Lightning Energy", "Psychic Energy"]),
        )
        .game();
        g.act(Action::EndTurn);
        g.act_p1(ATTACK_0);
        g.flip(true);
        assert_eq!(g.damage(0), damage, "{defender}");
        assert_eq!(
            g.conditions(0) & COND_PARALYZED != 0,
            paralyzed,
            "{defender}"
        );
    }
}

/// `attacker` vs a Mega Excadrill ex; each seat has an Abra prize so evolved-only boards
/// still list a Basic.
pub(super) fn vs_excadrill(attacker: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(attacker, mon("Mega Excadrill ex", &[]));
    for prizes in &mut pos.prizes {
        prizes[0] = card("Abra");
    }
    pos
}

#[test]
fn metal_rocket_fighting_evolutions_evolve_only_from_their_base() {
    for (printing, base) in [
        ("CRI 61", "Metang"),
        ("DRI 154", "Team Rocket's Porygon"),
        ("POR 57", "Honedge"),
        ("POR 58", "Doublade"),
        ("SSP 130", "Duraludon"),
        ("PBL 41", "Primeape"),
    ] {
        let root = printed(printing);
        let mut pos = vs_excadrill(mon(base, &[]));
        pos.board[1] = mon("Abra", &[]);
        pos.hand[0].push(root);
        let mut g = pos.game();
        assert!(
            !g.legal(Action::Evolve {
                def_id: root.0,
                slot: 1
            }),
            "{printing}"
        );
        g.act(Action::Evolve {
            def_id: root.0,
            slot: 0,
        });
        assert_eq!(g.slot_def(0), Some(root.0));
    }
}

#[test]
fn metagross_gust_is_chosen_by_defender_after_damage() {
    let mut pos = vs_excadrill(pmon("CRI 61", &["Metal Energy"]));
    let mut alone = pos.game();
    alone.act(ATTACK_0);
    assert_eq!(alone.damage(OPP), 60);
    pos.board[OPP_BENCH] = mon("Abra", &[]);
    pos.board[OPP_BENCH + 1] = mon("Duraludon", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(id("Duraludon")));
    assert_eq!(g.damage(OPP_BENCH + 1), 60);
}

#[test]
fn metallic_hammer_counts_metal_units_including_double_wildcard() {
    let [metal, double, water] = [
        card("Metal Energy"),
        card("Neo Upper Energy"),
        card("Water Energy"),
    ];
    let mut g = vs_excadrill(pmon(
        "CRI 61",
        &["Metal Energy", "Neo Upper Energy", "Water Energy"],
    ))
    .game();
    g.act(ATTACK_1);
    let mut keep = g.fork();
    keep.act(count(0));
    assert_eq!(keep.damage(OPP), 150);
    assert_eq!(keep.energy(0), sorted(vec![metal.0, double.0, water.0]));
    g.act(count(1));
    assert!(!g.legal(choose_card(water)));
    g.act(choose_card(double));
    assert!(!g.legal(Action::Done));
    g.act(choose_card(metal));
    assert_eq!(g.energy(0), [water.0]);
    assert_eq!(g.damage(OPP), 300);
}

#[test]
fn copied_metallic_hammer_discards_as_much_as_available_including_zero() {
    for available in 0..=2 {
        let energy = [vec!["Darkness Energy"; 2], vec!["Metal Energy"; available]].concat();
        let mut pos = vs_excadrill(mon("N's Zoroark ex", &energy));
        pos.board[1] = mon("Metagross", &[]);
        // Synthetic: tag Metagross as an N's creature so Zoroark may copy it.
        pos.patch_defs =
            Some(|defs| defs[pid("CRI", "61").0 as usize].trait_mask |= crate::traits::TRAIT_N);
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(1));
        g.act(count(1));
        g.act(count(1));
        for _ in 0..available {
            g.act(choose("Metal Energy"));
        }
        assert_eq!(g.damage(OPP), 300);
        assert_eq!(g.energy(0), [id("Darkness Energy"); 2]);
    }
}

#[test]
fn magearna_heals_only_the_hand_attachment_recipient_while_active() {
    for (active, recipient, damage, expected) in [
        (true, 1, 120, 30),
        (true, 1, 40, 0),
        (true, 0, 40, 0),
        (false, 0, 120, 120),
    ] {
        let mut pos = vs_excadrill(mon("Magearna", &[]));
        pos.board[1] = mon("Bloodmoon Ursaluna ex", &[]);
        if !active {
            pos.board.swap(0, 1);
        }
        pos.board[recipient].damage = damage;
        pos.board[1 - recipient].damage = 20;
        pos.hand[0] = cards(&["Water Energy"]);
        let mut g = pos.game();
        g.act(attach("Water Energy", recipient));
        assert_eq!(
            (g.damage(recipient), g.damage(1 - recipient)),
            (expected, 20)
        );
    }
    let mut pos = vs_excadrill(mon("Magearna", &["Water Energy"]));
    pos.deck[0] = cards(&["Abra", "Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 20);
    assert_eq!(sorted(g.hand()), ids(&["Abra", "Metal Energy"]));
}

#[test]
fn magearna_does_not_heal_an_attachment_from_discard() {
    let mut pos = vs_excadrill(mon("Magearna", &[]));
    pos.board[1] = mon("Duraludon", &[]).dmg(60);
    pos.hand[0] = cards(&["Archaludon ex"]);
    pos.discard[0] = cards(&["Metal Energy"]);
    let mut g = pos.game();
    g.act(evolve("Archaludon ex", 1));
    g.act(count(1));
    g.act(choose("Metal Energy"));
    g.act(target(1));
    assert_eq!(g.energy(1), [id("Metal Energy")]);
    assert_eq!(g.damage(1), 60);
}

#[test]
fn doublade_reveals_only_committed_copies_simultaneously_and_keeps_them() {
    let mut pos = vs_excadrill(pmon("POR 98", &["Water Energy"; 2]));
    pos.hand[0] = cards(&["Honedge", "Honedge", "Doublade", "Aegislash", "Duraludon"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(choose("Duraludon")));
    let mut skip = g.fork();
    for _ in &pos.hand[0] {
        skip.act(Action::Done);
    }
    assert_eq!(skip.damage(OPP), 0);
    for name in ["Honedge", "Doublade", "Honedge", "Aegislash"] {
        assert!(g.opp_view().opp_revealed_hand.is_empty());
        g.act(choose(name));
    }
    assert!(!g.legal(choose("Honedge")));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 240);
    assert_eq!(
        sorted(g.opp_view().opp_revealed_hand),
        ids(&["Honedge", "Doublade", "Honedge", "Aegislash"])
    );
    assert_eq!(g.hand().len(), 5);
}

#[test]
fn aegislash_metal_slash_blocks_both_attacks_for_one_own_turn() {
    let mut g = vs_excadrill(mon("Aegislash", &["Metal Energy"; 4])).game();
    let mut slash = g.fork();
    slash.act(ATTACK_0);
    assert_eq!(slash.damage(OPP), 80);
    slash.act_p1(Action::EndTurn);
    assert!(slash.legal(ATTACK_0) && slash.legal(ATTACK_1));
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 230);
    g.act_p1(Action::EndTurn);
    assert!(!g.legal(ATTACK_0) && !g.legal(ATTACK_1));
    g.act(Action::EndTurn);
    g.act_p1(Action::EndTurn);
    assert!(g.legal(ATTACK_0) && g.legal(ATTACK_1));
}

#[test]
fn archaludon_evolution_accepts_only_basic_metal_and_allows_split_or_same_host() {
    let metal = card("Metal Energy");
    let mut pos = vs_excadrill(mon("Duraludon", &[]));
    pos.board[1] = mon("Magearna", &[]);
    pos.board[2] = mon("Abra", &[]);
    pos.hand[0] = vec![printed("SSP 241")];
    pos.discard[0] = cards(&[
        "Metal Energy",
        "Metal Energy",
        "Metal Energy",
        "Neo Upper Energy",
        "Water Energy",
    ]);
    let mut g = pos.game();
    g.act(Action::Evolve {
        def_id: pid("SSP", "130"),
        slot: 0,
    });
    let mut decline = g.fork();
    decline.act(count(0));
    assert_eq!(decline.discard().len(), 5);
    g.act(count(1));
    assert!(g.legal(Action::Done));
    assert!(!g.legal(choose("Neo Upper Energy")) && !g.legal(choose("Water Energy")));
    g.act(choose_card(metal));
    assert!(!g.legal(target(2)));
    g.act(target(1));
    let mut stop = g.fork();
    stop.act(Action::Done);
    assert_eq!(stop.energy(1), [metal.0]);
    g.act(choose_card(metal));
    let mut same = g.fork();
    same.act(target(1));
    assert_eq!(same.energy(1), [metal.0; 2]);
    g.act(target(0));
    assert_eq!(g.energy(0), [metal.0]);
    assert_eq!(g.energy(1), [metal.0]);
    assert_eq!(g.discard().len(), 3);
}

#[test]
fn archaludon_has_no_fire_weakness_on_the_opponents_next_turn() {
    let mut pos = vs_excadrill(mon("Archaludon ex", &["Metal Energy"; 3]));
    pos.board[OPP] = mon("Ethan's Ho-Oh ex", &["Fire Energy"; 4]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 220);
    g.act_p1(ATTACK_0);
    assert_eq!(g.damage(0), 160);
    assert!(
        g.view()
            .slot_locks_and_attack_history
            .iter()
            .all(|e| e.kind != EffectKind::NoWeakness)
    );
}
