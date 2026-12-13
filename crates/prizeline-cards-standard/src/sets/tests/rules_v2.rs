//! Paired synthetic positions. Historical v1 outcomes are compatibility controls.

use crate::test_harness::*;
use prizeline_core::{
    MatchOutcome,
    SimulationVersion::{Legacy, V2},
    prize_pile,
};

const PSYCHIC: &str = "Psychic Energy";

// A public search followed by Judge leaves one of two identical copies known
// outside Prizes. The seeds change which physical copy reappears in hand.
fn check_prize_support(
    active: SettledBoardSlot<'_>,
    name: &str,
    extras: &[&str],
    seeds: [u64; 2],
    reveal: impl Fn(&mut Game),
) {
    let mut pos = Position::vs(active, mon("Fezandipiti ex", &[]));
    pos.pad = Pad::Discard;
    pos.hand = [cards(&["Poké Pad"]), cards(&["Judge"])];
    pos.deck = [cards(&[PSYCHIC; 9]), cards(&[PSYCHIC; 18])];
    pos.deck[0].extend(cards(&[name; 2]));
    pos.deck[0].extend(cards(extras));
    let def = id(name);
    let can_be_prized = |g: &Game| {
        (202612130000..202612130032).any(|nonce| {
            g.state
                .clone_with_permuted_hidden(&g.spec, Seat::P1, nonce)
                .debug_pile_card_defs(&g.spec, prize_pile(Seat::P0))
                .contains(&def)
        })
    };
    for version in [Legacy, V2] {
        let mut pair = seeds.map(|seed| {
            pos.run_seed = seed;
            let mut g = pos.game_with_version(version);
            g.act(play("Poké Pad"));
            g.act(choose(name));
            g.settle();
            assert_eq!(g.opp_view().opp_revealed_hand, [def]);
            g.act(Action::EndTurn);
            g.act_p1(play("Judge"));
            g.settle();
            g.act_p1(Action::EndTurn);
            assert!(g.opp_view().opp_revealed_hand.is_empty());
            assert!(can_be_prized(&g));
            g
        });
        assert_eq!(pair[0].opp_view(), pair[1].opp_view());
        for g in &mut pair {
            reveal(g);
            assert_eq!(g.state.chooser(), Seat::P1);
        }
        assert_eq!(pair[0].opp_view(), pair[1].opp_view());
        assert_eq!(pair.each_ref().map(can_be_prized), [version == V2, true]);
    }
}

#[test]
fn rare_candy_leaves_the_unseen_duplicate_eligible_for_prizes() {
    check_prize_support(
        mon("Abra", &[]),
        "Alakazam",
        &["Rare Candy"; 4],
        [4, 8],
        |g| {
            g.act(play("Rare Candy"));
            g.act(target(0));
            g.act(choose("Alakazam"));
            if g.legal(count(0)) {
                g.act(count(0));
            }
            assert_eq!(g.slot_def(0), Some(id("Alakazam")));
            g.act(Action::EndTurn);
        },
    );
}

#[test]
fn tyme_leaves_the_unseen_duplicate_eligible_for_prizes() {
    check_prize_support(mon("Abra", &[]), "Alakazam", &["Tyme"; 4], [4, 8], |g| {
        g.act(play("Tyme"));
        g.act(choose("Alakazam"));
        g.act_p1(Action::GuessHp { hp: 140 });
        assert_eq!(g.opp_view().opp_revealed_hand, [id("Alakazam")]);
        g.act(Action::EndTurn);
    });
}

#[test]
fn doublade_leaves_the_unseen_duplicate_eligible_for_prizes() {
    let active = pmon("POR 57", &[PSYCHIC; 2]).under(&["Honedge"]);
    check_prize_support(active, "Honedge", &[], [2, 1], |g| {
        g.act(ATTACK_0);
        g.act(choose("Honedge"));
        for _ in 1..g.hand().len() {
            g.act(Action::Done);
        }
        assert_eq!(g.opp_view().opp_revealed_hand, [id("Honedge")]);
    });
}

#[test]
fn briar_uses_the_attackers_tera_status_even_for_borrowed_attacks() {
    let energy = &[PSYCHIC, "Fire Energy"];
    let dragapult = pmon("TWM 130", energy)
        .under(&["Drakloak", "Dreepy"])
        .entered(3);
    let basic = mon("Abra", &[]);
    let cases = [
        // Opponent's attack, own Benched attack, pre-Evolution attack, own attack.
        (pmon("DRI 87", energy), basic, ATTACK_0, dragapult.dmg(260)),
        (
            pmon("30C 66", energy),
            dragapult,
            Action::Attack { attack_idx: 2 },
            pmon("CRI 73", &[]).under(&["Minccino"]).dmg(200),
        ),
        (
            dragapult,
            pmon("TEF 84", &[]),
            Action::Attack { attack_idx: 2 },
            dragapult.dmg(260),
        ),
        (dragapult, basic, ATTACK_0, dragapult.dmg(260)),
    ];
    for (version, bonus) in [
        (Legacy, [true, true, false, true]),
        (V2, [false, false, true, true]),
    ] {
        for ((active, bench, attack, defender), earns_bonus) in cases.into_iter().zip(bonus) {
            let mut pos = Position::vs(active, defender);
            pos.turn = 7;
            pos.board[1] = bench;
            pos.board[OPP_BENCH] = basic;
            pos.prizes = [cards(&[PSYCHIC; 3]), cards(&[PSYCHIC; 2])];
            pos.hand[0] = cards(&["Briar"]);
            let root = pos.game_with_version(version);
            for play_briar in [false, true] {
                let mut g = root.fork();
                if play_briar {
                    g.act(play("Briar"));
                }
                g.act(attack);
                if g.legal(count(0)) {
                    g.act(count(0));
                }
                if defender.root == Some(printed("CRI 73")) {
                    g.flip(false); // The hit resumes after the prevention flip.
                }
                let wins = play_briar && earns_bonus;
                assert_eq!(g.view().own_prizes_len, u8::from(!wins));
                assert_eq!(
                    g.state.outcome(),
                    wins.then_some(MatchOutcome::Winner(Seat::P0))
                );
            }
        }
    }
}

const TOME: &str = "Transformation Tome";
const OGERPON: &str = "Teal Mask Ogerpon ex";
const GRASS: &str = "Grass Energy";
const DARK: &str = "Darkness Energy";

fn replace(g: &mut Game, slot: usize, incoming: &str) {
    g.act(play(TOME));
    for action in [choose(TOME), target(slot), choose(incoming)] {
        if g.legal(action) {
            g.act(action);
        }
    }
    assert_eq!(g.state.phase(), Phase::Main);
    assert_eq!(g.slot_def(slot), Some(id(incoming)));
    assert_eq!(g.damage(slot), 10);
    assert_eq!(g.energy(slot), ids(&[DARK, GRASS]));
}

#[test]
fn transformation_tome_carries_only_used_abilities_across_replacements() {
    for version in [Legacy, V2] {
        for incoming in [OGERPON, "Munkidori"] {
            let mut unused_hash = None;
            for used in [false, true] {
                let energy: &[&str] = if used { &[DARK] } else { &[DARK, GRASS] };
                let mut pos = Position::vs(mon(OGERPON, energy).dmg(10), mon("Dreepy", &[]));
                pos.board[1] = mon("Abra", &[]);
                pos.discard[0] = cards(&[incoming]);
                pos.hand[0] = cards(&[
                    TOME,
                    TOME,
                    TOME,
                    TOME,
                    "Switch",
                    GRASS,
                    if used { GRASS } else { PSYCHIC },
                ]);
                let mut g = pos.game_with_version(version);
                if used {
                    g.act(ability(0));
                    g.act(choose(GRASS));
                }
                assert_eq!(g.legal(ability(0)), !used);
                replace(&mut g, 0, incoming);
                let available = !used || (version == V2 && incoming != OGERPON);
                assert_eq!(g.legal(ability(0)), available);
                assert_eq!(g.slot(0).ability_used_mask, u8::from(!available));
                // The incoming Ability can be legal in both worlds, but a swap
                // back will have different legal actions. Search must remember.
                let hash = g.state.infoset_hash(&g.spec, Seat::P1);
                assert_eq!(hash, g.opp_view().infoset_hash());
                if !used {
                    unused_hash = Some(hash);
                } else {
                    assert_ne!(Some(hash), unused_hash);
                }
                g.act(play("Switch"));
                g.act(target(1));
                replace(&mut g, 1, OGERPON);
                assert_eq!(g.legal(ability(1)), !used);
                g.act(Action::EndTurn);
                g.act_p1(Action::EndTurn);
                assert!(g.legal(ability(1)));
            }
        }
    }
}

#[test]
fn tome_restores_both_displaced_abilities_from_a_settled_snapshot() {
    let mut pos = Position::vs(mon(OGERPON, &[DARK, GRASS]).dmg(10), mon("Dreepy", &[]));
    pos.board[0].ability_used_mask = 1; // Teal Dance already used.
    pos.board[1] = mon("Dreepy", &[]).dmg(10);
    pos.discard[0] = cards(&["Munkidori", "Abra"]);
    pos.hand[0] = cards(&[TOME; 4]);
    let mut g = pos.game_with_version(V2);
    replace(&mut g, 0, "Munkidori");
    for action in [ability(0), target(1), target(OPP), count(1)] {
        g.act(action);
    }
    assert_eq!(g.damage(OPP), 10);
    replace(&mut g, 0, "Abra");

    // Isolate the public history. Either returning Ability would otherwise be legal.
    let mut resumed = Position::vs(mon("Abra", &[DARK, GRASS]).dmg(10), mon("Dreepy", &[]));
    resumed.discard[0] = cards(&[OGERPON, "Munkidori"]);
    resumed.hand[0] = cards(&[TOME, TOME, GRASS]);
    for (spent, effects) in [(false, vec![]), (true, g.state.active_effects_view())] {
        resumed.effects = effects;
        let root = resumed.game_with_version(V2);
        for incoming in [OGERPON, "Munkidori"] {
            let mut restored = root.fork();
            replace(&mut restored, 0, incoming);
            assert_eq!(restored.legal(ability(0)), !spent, "{incoming}");
        }
    }
}
