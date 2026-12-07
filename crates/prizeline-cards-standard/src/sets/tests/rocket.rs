//! Team Rocket's creature, Supporter, and Energy behavior.

use super::metal::vs_excadrill;
use crate::test_harness::*;

#[test]
fn porygon_discard_is_mandatory_private_and_conditional_on_first_discard() {
    let mut pos = vs_excadrill(pmon("DRI 153", &["Water Energy"]));
    pos.hand[1] = cards(&["Abra", "Fire Energy"]);
    let mut empty = pos.game();
    empty.act(ATTACK_0);
    assert!(empty.opp_view().own_discard.is_empty());
    pos.hand[0] = cards(&["Grass Energy", "Metal Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(!g.legal(Action::Done));
    g.act(choose("Grass Energy"));
    assert!(g.view().opp_revealed_hand.is_empty());
    assert!(!g.legal(Action::Done));
    g.act_p1(choose("Fire Energy"));
    assert_eq!(g.discard(), [id("Grass Energy")]);
    assert_eq!(g.opp_view().own_discard, [id("Fire Energy")]);
    assert_eq!(g.damage(OPP), 0);
    pos.hand[1].clear();
    let mut no_opponent_cards = pos.game();
    no_opponent_cards.act(ATTACK_0);
    no_opponent_cards.act(choose("Metal Energy"));
    assert_eq!(no_opponent_cards.discard(), [id("Metal Energy")]);
}

#[test]
fn porygon2_counts_only_friendly_discarded_rocket_supporters() {
    let mut pos = vs_excadrill(pmon("DRI 154", &["Team Rocket's Energy", "Water Energy"]));
    pos.hand[0] = cards(&["Team Rocket's Proton"]);
    pos.discard[1] = cards(&["Team Rocket's Giovanni"]);
    pos.discard[0] = cards(&[
        "Team Rocket's Porygon",
        "Team Rocket's Energy",
        "Boss's Orders",
    ]);
    let mut zero = pos.game();
    zero.act(ATTACK_0);
    assert_eq!(zero.damage(OPP), 0);
    pos.discard[0].extend(cards(&[
        "Team Rocket's Archer",
        "Team Rocket's Archer",
        "Team Rocket's Ariana",
    ]));
    let mut three = pos.game();
    three.act(ATTACK_0);
    assert_eq!(three.damage(OPP), 60);
}

#[test]
fn rocket_energy_restricts_attachment_and_shares_two_units() {
    use crate::author::cost_c;
    use Element::{Darkness, Psychic, Water};
    use prizeline_core::EnergyCost;
    let mut pos = super::stadiums_tools::two_prize("Team Rocket's Chingling", "Grookey");
    pos.board[1] = mon("Frillish", &[]);
    pos.hand[0].push(card("Team Rocket's Energy"));
    let mut g = pos.game();
    assert!(
        !g.legal(attach("Team Rocket's Energy", 1)),
        "non-Team Rocket's host"
    );
    g.act(attach("Team Rocket's Energy", 0));
    let pool = g.state.attached_energy_pool(&g.spec, 0);
    for cost in [
        EnergyCost::dual(Psychic, 1, Darkness, 1, 0),
        EnergyCost::single(Darkness, 2, 0),
        EnergyCost::single(Psychic, 2, 0),
        cost_c(2),
    ] {
        assert!(cost.is_satisfied_by_pool(&pool));
    }
    for cost in [
        cost_c(3),
        EnergyCost::single(Water, 1, 0),
        EnergyCost::dual(Darkness, 1, Psychic, 1, 1),
    ] {
        assert!(!cost.is_satisfied_by_pool(&pool));
    }
}

#[test]
fn rocket_transceiver_fetches_rocket_supporters_and_skips_others() {
    let mut pos = super::stadiums_tools::two_prize("Grookey", "Grookey");
    pos.hand[0] = cards(&["Team Rocket's Transceiver"]);
    pos.deck[0] = cards(&["Team Rocket's Petrel", "Boss's Orders"]);
    let mut g = pos.game();
    g.act(play("Team Rocket's Transceiver"));
    assert!(g.legal(choose("Team Rocket's Petrel")));
    assert!(!g.legal(choose("Boss's Orders")));
    assert!(g.legal(Action::Done));
    g.act(choose("Team Rocket's Petrel"));
    assert_eq!(g.hand(), [id("Team Rocket's Petrel")]);
}

const TAROUNTULA: &str = "Team Rocket's Tarountula";
const SPIDOPS: &str = "Team Rocket's Spidops";
const ARCHER: &str = "Team Rocket's Archer";
const ARIANA: &str = "Team Rocket's Ariana";
const GIOVANNI: &str = "Team Rocket's Giovanni";
const PROTON: &str = "Team Rocket's Proton";
const ARTICUNO: &str = "Team Rocket's Articuno";
const MEWTWO: &str = "Team Rocket's Mewtwo ex";
const MIMIKYU: &str = "Team Rocket's Mimikyu";
const MURKROW: &str = "Team Rocket's Murkrow";
const HONCHKROW: &str = "Team Rocket's Honchkrow";

fn vs_kanga(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Mega Kangaskhan ex", &[]));
    pos.run_seed = 17;
    pos
}

fn spidops(energy: &[&str]) -> SettledBoardSlot<'static> {
    mon(SPIDOPS, energy).under(&[TAROUNTULA])
}

#[test]
fn rocket_reprints_resolve_to_their_canonical_printing() {
    for (printing, expected) in [
        ("ASC 18", TAROUNTULA),
        ("ASC 19", SPIDOPS),
        ("DRI 187", SPIDOPS),
        ("DRI 223", ARCHER),
        ("ASC 201", ARCHER),
        ("DRI 224", ARIANA),
        ("DRI 237", ARIANA),
        ("ASC 202", ARIANA),
        ("DRI 225", GIOVANNI),
        ("DRI 238", GIOVANNI),
        ("ASC 204", GIOVANNI),
        ("DRI 227", PROTON),
        ("ASC 208", PROTON),
        ("DRI 213", MEWTWO),
        ("DRI 231", MEWTWO),
        ("DRI 240", MEWTWO),
        ("SVP 205", MEWTWO),
        ("SVP 216", MEWTWO),
        ("ASC 79", MEWTWO),
        ("ASC 281", MEWTWO),
        ("ASC 97", MIMIKYU),
        ("ASC 238", MIMIKYU),
        ("DRI 200", MURKROW),
        ("ASC 126", MURKROW),
    ] {
        assert_eq!(printed(printing).0, id(expected), "{printing}");
    }
}

#[test]
fn honchkrow_evolves_from_murkrow() {
    let mut pos = vs_kanga(mon(MURKROW, &[]));
    pos.hand[0] = cards(&[HONCHKROW]);
    let mut g = pos.game();
    g.act(evolve(HONCHKROW, 0));
    assert_eq!(g.slot(0).under_evolutions, [id(MURKROW)]);
}

#[test]
fn take_down_damages_defender_and_can_knock_out_attacker() {
    let mut pos = vs_kanga(mon(TAROUNTULA, &["Grass Energy"]));
    pos.board[1] = mon("Toxel", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (30, 10));
    pos.board[0].damage = 40;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert!(g.discard().contains(&id(TAROUNTULA)));
    assert!(g.discard().contains(&id("Grass Energy")));
    assert_eq!(g.view().opp_prizes_len, 5);
}

#[test]
fn charging_up_attaches_to_each_copy_once_and_rocket_rush_counts_friendly_roots() {
    let mut pos = vs_kanga(mon(TAROUNTULA, &["Grass Energy"]));
    pos.board[1] = mon(TAROUNTULA, &[]);
    pos.board[2] = mon("Toxel", &[]);
    pos.board[OPP_BENCH] = mon(TAROUNTULA, &[]);
    pos.hand[0] = cards(&[SPIDOPS; 2]);
    pos.discard[0] = cards(&["Water Energy", "Fire Energy", "Ignition Energy"]);
    let mut g = pos.game();
    assert!(!g.legal(evolve(SPIDOPS, 2)));
    g.act(evolve(SPIDOPS, 0));
    g.act(evolve(SPIDOPS, 1));
    assert!(!g.legal(ATTACK_0));
    g.act(ability(1));
    assert_eq!(
        sorted(g.legal_actions()),
        sorted(vec![choose("Water Energy"), choose("Fire Energy")])
    );
    g.act(choose("Water Energy"));
    assert_eq!(g.energy(1), [id("Water Energy")]);
    assert!(!g.legal(ability(1)));
    assert!(g.legal(ability(0)));
    g.act(ability(0));
    g.act(choose("Fire Energy"));
    assert_eq!(g.discard(), [id("Ignition Energy")]);
    assert_eq!(g.energy(0), ids(&["Grass Energy", "Fire Energy"]));
    g.act(ATTACK_0);
    assert_eq!(
        g.damage(OPP),
        60,
        "two friendly Rocket roots, not the opposing one"
    );
}

#[test]
fn charging_up_requires_basic_energy_in_own_discard() {
    let mut pos = vs_kanga(mon(TAROUNTULA, &[]));
    pos.hand[0] = cards(&[SPIDOPS, "Grass Energy"]);
    pos.discard[0] = cards(&["Ignition Energy"]);
    let mut g = pos.game();
    g.act(evolve(SPIDOPS, 0));
    assert!(!g.legal(ability(0)));
}

#[test]
fn archer_requires_a_rocket_knock_out_last_turn_then_refreshes_both_hands() {
    use prizeline_core::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN as KO;
    let history = |traits| SettledMainHistory {
        ko_traits: [traits, 0],
        ..SettledMainHistory::default()
    };
    let mut pos = vs_kanga(mon(TAROUNTULA, &[]));
    pos.hand = [
        cards(&[ARCHER, "Toxel", "Grass Energy"]),
        cards(&["Toxel"; 4]),
    ];
    for (flags, traits) in [(0, 0), (KO, 0), (KO, crate::traits::TRAIT_MEGA)] {
        pos.flags[0] = flags;
        pos.history = history(traits);
        assert!(!pos.game().legal(play(ARCHER)));
    }
    pos.flags[0] = KO;
    pos.history = history(crate::traits::TRAIT_TEAM_ROCKET);
    let mut g = pos.game();
    let (own_deck, opp_deck) = (g.deck_len(), g.view().opp_deck_len);
    g.act(play(ARCHER));
    assert_eq!(g.settle(), 2);
    let v = g.view();
    assert_eq!((v.own_hand.len(), v.opp_hand_len), (5, 3));
    assert_eq!(v.own_deck_len, own_deck + 2 - 5);
    assert_eq!(v.opp_deck_len, opp_deck + 4 - 3);
    assert_eq!(v.own_discard, [id(ARCHER)]);
}

#[test]
fn ariana_draws_to_five_or_to_eight_when_every_friendly_creature_is_rocket() {
    let run = |all_rocket: bool, extras: usize| {
        let mut pos = vs_kanga(mon(TAROUNTULA, &[]));
        pos.board[1] = mon(if all_rocket { MURKROW } else { "Toxel" }, &[]);
        pos.hand[0] = [cards(&[ARIANA]), cards(&vec!["Grass Energy"; extras])].concat();
        let mut g = pos.game();
        let playable = g.legal(play(ARIANA));
        if playable {
            g.act(play(ARIANA));
        }
        (playable, g.hand().len())
    };
    assert_eq!(run(false, 1), (true, 5));
    assert_eq!(run(true, 1), (true, 8));
    assert_eq!(run(false, 5), (false, 6));
    assert_eq!(run(true, 5), (true, 8));
    assert_eq!(run(true, 7), (true, 8));
    assert_eq!(run(true, 8), (false, 9));
}

#[test]
fn giovanni_swaps_rocket_actives_then_drags_up_the_chosen_opposing_bench() {
    let mut pos = vs_kanga(mon(TAROUNTULA, &[]));
    pos.board[1] = mon("Toxel", &[]);
    pos.board[2] = mon(MURKROW, &[]);
    pos.board[OPP_BENCH] = mon("Toxel", &[]);
    pos.board[OPP_BENCH + 1] = mon(TAROUNTULA, &[]);
    pos.hand[0] = cards(&[GIOVANNI]);
    let mut g = pos.game();
    g.act(play(GIOVANNI));
    assert_eq!(
        g.legal_actions(),
        [target(2)],
        "only the Benched Rocket creature may come up"
    );
    g.act(target(2));
    assert_eq!(g.legal_actions().len(), 2);
    g.act(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(0), Some(id(MURKROW)));
    assert_eq!(g.slot_def(2), Some(id(TAROUNTULA)));
    assert_eq!(g.slot_def(OPP), Some(id(TAROUNTULA)));
    assert_eq!(g.slot_def(OPP_BENCH + 1), Some(id("Mega Kangaskhan ex")));

    let mut lone = vs_kanga(mon(TAROUNTULA, &[]));
    lone.board[1..3].copy_from_slice(&pos.board[1..3]);
    lone.hand[0] = cards(&[GIOVANNI]);
    let mut g = lone.game();
    g.act(play(GIOVANNI));
    g.act(target(2));
    assert_eq!(g.slot_def(0), Some(id(MURKROW)));
    assert_eq!(g.slot_def(OPP), Some(id("Mega Kangaskhan ex")));
    assert_eq!(g.discard(), [id(GIOVANNI)]);

    let mut non_rocket_active = vs_kanga(mon("Toxel", &[]));
    non_rocket_active.board[1..].copy_from_slice(&pos.board[1..]);
    let mut no_rocket_bench = vs_kanga(mon(TAROUNTULA, &[]));
    no_rocket_bench.board[1..].copy_from_slice(&pos.board[1..]);
    no_rocket_bench.board[2] = SettledBoardSlot::default();
    for mut p in [non_rocket_active, no_rocket_bench] {
        p.hand[0] = cards(&[GIOVANNI]);
        assert!(!p.game().legal(play(GIOVANNI)));
    }
}

#[test]
fn proton_opens_on_turn_one_and_fetches_up_to_three_basic_rockets() {
    let mut pos = vs_kanga(mon("Toxel", &[]));
    pos.turn = 1;
    pos.hand[0] = cards(&[PROTON, ARIANA]);
    pos.deck[0] = cards(&[TAROUNTULA, SPIDOPS, "Toxel", ARTICUNO, MURKROW, MEWTWO]);
    let mut g = pos.game();
    assert!(!g.legal(play(ARIANA)), "ordinary Supporters stay banned");
    g.act(play(PROTON));
    for name in [TAROUNTULA, ARTICUNO, MURKROW, MEWTWO] {
        assert!(g.legal(choose(name)), "{name}");
    }
    for name in [SPIDOPS, "Toxel", "Psychic Energy"] {
        assert!(!g.legal(choose(name)), "{name}");
    }
    g.act(choose(MEWTWO));
    g.act(choose(ARTICUNO));
    g.act(choose(TAROUNTULA));
    assert_eq!(g.settle(), 1);
    assert_eq!(
        sorted(g.hand()),
        ids(&[ARIANA, MEWTWO, ARTICUNO, TAROUNTULA])
    );
}

#[test]
fn articuno_shields_basic_rockets_from_attack_effects_but_not_damage() {
    for (defender, shielded) in [
        (mon(ARTICUNO, &[]), true),
        (mon(MURKROW, &[]), true),
        (spidops(&[]), false),
        (mon("Munkidori", &[]), false),
    ] {
        let mut pos = Position::vs(mon("Munkidori", &["Psychic Energy"; 2]), defender);
        pos.run_seed = 17;
        if defender.root != Some(card(ARTICUNO)) {
            pos.board[OPP_BENCH] = mon(ARTICUNO, &[]);
        }
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 60);
        assert_eq!(
            g.conditions(OPP) & COND_CONFUSED == 0,
            shielded,
            "{:?}",
            defender.root
        );
    }
    let mut g = Position::vs(mon("Munkidori", &["Psychic Energy"; 2]), mon(MURKROW, &[])).game();
    g.act(ATTACK_0);
    assert_ne!(g.conditions(OPP) & COND_CONFUSED, 0, "no Articuno in play");
}

#[test]
fn dark_frost_doubles_only_with_a_team_rocket_energy_attached() {
    let mut pos = vs_kanga(mon(
        ARTICUNO,
        &["Water Energy", "Fire Energy", "Grass Energy"],
    ));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
    // Synthetic: tag Fire Energy as a Team Rocket's Energy.
    pos.patch_defs = Some(|defs| {
        defs[id("Fire Energy").0 as usize].trait_mask = crate::traits::TRAIT_TEAM_ROCKET
    });
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 120);
}

#[test]
fn mewtwo_needs_four_friendly_rockets_and_erasure_ball_scales_with_bench_discards() {
    let mut pos = vs_kanga(mon(MEWTWO, &["Psychic Energy"; 3]));
    pos.board[1] = mon(TAROUNTULA, &["Grass Energy"]);
    pos.board[2] = spidops(&["Fire Energy", "Water Energy"]);
    pos.board[3] = mon("Toxel", &[]);
    pos.board[OPP_BENCH] = mon(TAROUNTULA, &[]);
    assert!(!pos.game().legal(ATTACK_0), "three friendly Rockets");
    pos.board[4] = mon(MURKROW, &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(Action::Done) && g.legal(target(1)) && g.legal(target(2)));
    assert!(!g.legal(target(0)), "Active is excluded");
    g.act(target(2));
    g.act(choose("Fire Energy"));
    g.act(target(1));
    assert_eq!(g.damage(OPP), 280);
    assert_eq!(g.energy(0).len(), 3);
    assert!(g.energy(1).is_empty());
    assert_eq!(g.energy(2), [id("Water Energy")]);
    assert_eq!(sorted(g.discard()), ids(&["Fire Energy", "Grass Energy"]));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 160);
    assert!(g.discard().is_empty());
}

#[test]
fn gemstone_mimicry_copies_a_chosen_tera_attack_and_whiffs_otherwise() {
    let mimikyu = mon(MIMIKYU, &["Psychic Energy", "Grass Energy"]);
    let dragapult = mon("Dragapult ex", &[]).under(&["Dreepy", "Drakloak"]);
    for (copied, damage) in [(0, 70), (1, 200)] {
        let mut g = Position::vs(mimikyu, dragapult).game();
        g.act(ATTACK_0);
        assert_eq!(g.legal_actions(), [count(0), count(1)]);
        g.act(count(copied));
        assert_eq!(g.damage(OPP), damage);
    }
    let mut g = vs_kanga(mimikyu).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn deceit_fetches_one_supporter_from_the_deck() {
    let mut pos = vs_kanga(mon(MURKROW, &["Psychic Energy"]));
    pos.deck[0] = cards(&["Ultra Ball", ARCHER, "Boss's Orders"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(choose(ARCHER)) && g.legal(choose("Boss's Orders")));
    assert!(!g.legal(choose("Ultra Ball")));
    g.act(choose("Boss's Orders"));
    assert_eq!(g.settle(), 1);
    assert_eq!(g.hand(), [id("Boss's Orders")]);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn torment_locks_only_the_chosen_attack_during_the_next_opposing_turn() {
    let murkrow = mon(MURKROW, &["Darkness Energy", "Psychic Energy"]);
    let dragapult = mon("Dragapult ex", &["Psychic Energy"]).under(&["Dreepy", "Drakloak"]);
    for (locked, jet_headbutt_open) in [(0u8, false), (1, true)] {
        let mut g = Position::vs(murkrow, dragapult).game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), 30);
        g.act(count(locked));
        g.settle();
        assert_eq!(g.view().active_seat, Seat::P1);
        assert_eq!(
            g.opp_view().legal_actions.contains(&ATTACK_0),
            jet_headbutt_open
        );
    }
}

#[test]
fn rocket_feathers_scales_with_discarded_rocket_supporters_and_hammer_in_is_flat() {
    let mut pos = vs_kanga(
        mon(
            HONCHKROW,
            &["Darkness Energy", "Psychic Energy", "Psychic Energy"],
        )
        .under(&[MURKROW]),
    );
    pos.hand[0] = cards(&[ARCHER, ARIANA, "Boss's Orders", "Grass Energy"]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(choose(ARCHER)) && g.legal(choose(ARIANA)));
    assert!(!g.legal(choose("Boss's Orders")) && !g.legal(choose("Grass Energy")));
    g.act(choose(ARCHER));
    g.act(choose(ARIANA));
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 120);
    assert_eq!(sorted(g.discard()), ids(&[ARCHER, ARIANA]));
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(Action::Done);
    assert_eq!(g.damage(OPP), 0);
    assert_eq!(g.hand().len(), 4);
    let mut g = pos.game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 100);
}
