//! Special Energy behavior.

use crate::test_harness::*;

/// Mist Energy blocks attack effects (Munkidori's Confusion) on its holder, not damage.
#[test]
fn mist_energy_blocks_attack_effects_but_not_damage() {
    for mist in [false, true] {
        let energy: &[&str] = if mist { &["Mist Energy"] } else { &[] };
        let mut g = Position::vs(
            mon("Munkidori", &["Psychic Energy"; 2]),
            mon("Piplup", energy),
        )
        .game();
        g.act(ATTACK_0);
        assert_eq!(g.damage(OPP), 60);
        assert_eq!(g.conditions(OPP) & COND_CONFUSED != 0, !mist);
    }
}

/// Growing Grass Energy gives a Grass holder +20 HP: Budew (30) survives a 30-damage hit.
#[test]
fn growing_grass_energy_raises_only_grass_hosts_max_hp() {
    for grass in [false, true] {
        let energy: &[&str] = if grass {
            &["Growing Grass Energy"]
        } else {
            &[]
        };
        let mut pos = Position::vs(pmon("MEG 76", &["Fighting Energy"]), mon("Budew", energy));
        pos.board[OPP_BENCH] = mon("Budew", &[]);
        let mut g = pos.game();
        g.act(ATTACK_0);
        assert_eq!(g.slot_def(OPP).is_some(), grass);
    }
    let g = Position::vs(pmon("MEG 76", &["Growing Grass Energy"]), mon("Budew", &[])).game();
    assert_eq!(
        g.state.effective_hp(&g.spec, 0),
        80,
        "non-Grass holder unchanged"
    );
}

fn vs_dhelmise(active: SettledBoardSlot<'static>) -> Position<'static> {
    let mut pos = Position::vs(active, mon("Dhelmise", &[]));
    pos.run_seed = 23;
    pos
}

#[test]
fn bubbly_water_cures_a_water_host_but_not_other_types() {
    let mut pos = vs_dhelmise(mon("Snorunt", &[]).cond(COND_POISONED | COND_CONFUSED));
    pos.board[OWN_BENCH] = mon("Rellor", &[]).cond(COND_POISONED);
    pos.hand[0] = cards(&["Bubbly Water Energy"]);
    let mut g = pos.game();
    g.act(attach("Bubbly Water Energy", 0));
    assert_eq!(g.conditions(0), 0);
    assert!(g.legal(ATTACK_0));
    g.act(Action::EndTurn);
    assert_eq!(g.damage(0), 0, "no poison at checkup");
    let mut g = pos.game();
    g.act(attach("Bubbly Water Energy", OWN_BENCH));
    assert_eq!(g.conditions(OWN_BENCH), COND_POISONED);
}

#[test]
fn voltaic_lightning_adds_20_before_weakness_for_lightning_hosts_only() {
    let volt = ["Voltaic Lightning Energy", "Lightning Energy"];
    let hit = |pos: Position<'static>| {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.damage(OPP)
    };
    assert_eq!(hit(vs_dhelmise(mon("Tapu Koko ex", &volt))), 60 + 20);
    assert_eq!(
        hit(vs_dhelmise(mon("Tapu Koko ex", &["Lightning Energy"; 2]))),
        60
    );
    let only = mon(
        "Tapu Koko ex",
        &["Voltaic Lightning Energy", "Psychic Energy"],
    );
    assert!(
        vs_dhelmise(only).game().legal(ATTACK_0),
        "it provides Lightning"
    );
    assert_eq!(
        hit(vs_dhelmise(mon("Rellor", &["Voltaic Lightning Energy"]))),
        30
    );
    let mut weak = vs_dhelmise(mon("Tapu Koko ex", &volt));
    weak.board[OPP] = mon("Mega Skarmory ex", &[]);
    assert_eq!(hit(weak), (60 + 20) * 2);
}

#[test]
fn magnetic_metal_zeroes_retreat_only_on_metal_hosts() {
    let mut pos = vs_dhelmise(mon("Beldum", &[]));
    pos.board[OWN_BENCH] = mon("Rellor", &["Magnetic Metal Energy"]);
    let g = pos.game();
    let cost = |g: &Game, slot| g.state.effective_retreat_cost(&g.spec, slot);
    assert_eq!((cost(&g, 0), cost(&g, OWN_BENCH)), (1, 1));
    pos.board[0] = mon("Beldum", &["Magnetic Metal Energy"]);
    pos.board[OWN_BENCH] = mon("Rellor", &[]);
    let mut g = pos.game();
    assert_eq!(cost(&g, 0), 0);
    g.act(retreat(OWN_BENCH));
    assert_eq!(g.slot_def(OWN_BENCH), Some(id("Beldum")));
    assert_eq!(g.energy(OWN_BENCH), [id("Magnetic Metal Energy")]);
    assert!(g.discard().is_empty(), "free retreat discards nothing");
}

#[test]
fn shadowy_darkness_shields_benched_darkness_hosts_from_attack_damage() {
    let mut pos = vs_dhelmise(mon("Fezandipiti ex", &["Psychic Energy"; 3]));
    pos.board[OPP] = mon("Yveltal", &["Shadowy Darkness Energy"]);
    pos.board[OPP_BENCH] = mon("Yveltal", &["Shadowy Darkness Energy"]);
    pos.board[OPP_BENCH + 1] = mon("Dhelmise", &["Shadowy Darkness Energy"]);
    pos.board[OPP_BENCH + 2] = mon("Yveltal", &[]);
    for (dest, expected) in [
        (OPP_BENCH, 0),
        (OPP_BENCH + 1, 100),
        (OPP_BENCH + 2, 100),
        (OPP, 100),
    ] {
        let mut g = pos.game();
        g.act(ATTACK_0);
        g.act(target(dest));
        assert_eq!(g.damage(dest), expected, "target slot {dest}");
    }
}

#[test]
fn prism_energy_is_any_type_on_basics_and_colorless_on_evolutions() {
    assert!(
        vs_dhelmise(mon("Ethan's Cyndaquil", &["Prism Energy"]))
            .game()
            .legal(ATTACK_0),
        "Prism pays [R] on a Basic"
    );
    let froslass = |energy: &[&str]| mon("Froslass", energy).under(&["Snorunt"]);
    assert!(
        !vs_dhelmise(froslass(&["Prism Energy"; 2]))
            .game()
            .legal(ATTACK_0)
    );
    let mut g = vs_dhelmise(froslass(&["Water Energy", "Prism Energy"])).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn boomerang_energy_returns_only_after_its_hosts_own_attack_discard() {
    let pos = vs_dhelmise(mon(
        "Ethan's Cyndaquil",
        &["Fire Energy", "Boomerang Energy"],
    ));
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert!(g.legal(choose("Boomerang Energy")) && g.legal(choose("Fire Energy")));
    g.act(choose("Boomerang Energy"));
    assert_eq!(g.view().active_seat, Seat::P1);
    assert!(g.discard().is_empty());
    assert_eq!(g.energy(0), ids(&["Fire Energy", "Boomerang Energy"]));
    assert_eq!(g.damage(OPP), 30);
    let mut g = pos.game();
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.discard(), [id("Fire Energy")]);
    assert_eq!(g.energy(0), [id("Boomerang Energy")]);

    let mut pos = vs_dhelmise(mon("Snorunt", &["Boomerang Energy"]));
    pos.board[OWN_BENCH] = mon("Rellor", &[]);
    let mut g = pos.game();
    g.act(retreat(OWN_BENCH));
    if g.view().phase == Phase::AwaitPrompt {
        g.act(choose("Boomerang Energy"));
    }
    assert_eq!(
        g.discard(),
        [id("Boomerang Energy")],
        "a retreat cost is not an attack discard"
    );
    assert!(g.energy(OWN_BENCH).is_empty());
}

#[test]
fn ignition_energy_provides_one_colorless_on_a_basic_and_leaves_at_end_of_turn() {
    let mut pos = Position::vs(
        mon("Mega Kangaskhan ex", &[]),
        mon("Mega Kangaskhan ex", &[]),
    );
    pos.hand[0] = cards(&["Ignition Energy", "Ignition Energy"]);
    let mut g = pos.game();
    g.act(attach("Ignition Energy", 0));
    assert!(!g.legal(ATTACK_0), "one Colorless on a Basic, not three");
    g.act(Action::EndTurn);
    assert!(g.energy(0).is_empty());
    assert!(g.discard().contains(&id("Ignition Energy")));
}

#[test]
fn rocky_fighting_energy_pays_fighting_and_blocks_attack_effects_only_on_fighting_hosts() {
    let mut pos = Position::vs(
        pmon("MEG 75", &["Rocky Fighting Energy"]),
        mon("Munkidori", &["Psychic Energy"; 2]),
    );
    pos.board[1] = pmon("MEG 74", &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(
        g.damage(OPP),
        70,
        "Rocky Fighting Energy pays the Fighting cost"
    );
    g.act_p1(ATTACK_0);
    g.settle();
    assert!(g.damage(0) > 0, "damage is not prevented");
    assert_eq!(
        g.conditions(0) & COND_CONFUSED,
        0,
        "the Confused effect is prevented on a Fighting host"
    );

    let mut pos = Position::vs(
        mon("Mega Kangaskhan ex", &["Rocky Fighting Energy"]),
        mon("Munkidori", &["Psychic Energy"; 2]),
    );
    pos.board[1] = mon("Piplup", &[]);
    let mut g = pos.game();
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_0);
    g.settle();
    assert_ne!(
        g.conditions(0) & COND_CONFUSED,
        0,
        "a non-Fighting host is not shielded"
    );
}
