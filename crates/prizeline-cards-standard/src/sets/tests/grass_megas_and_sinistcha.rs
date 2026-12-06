//! Card behavior tests for the `grass_megas_and_sinistcha` card family (printings span several sets).

use crate::author::cost_c;
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{compile_standard_card_pool, test_harness::*};
use prizeline_core::{Action, COND_POISONED, Seat, Stage};
use prizeline_core::{Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("ASC", "8"),
    ("MEG", "9"),
    ("DRI", "22"),
    ("DRI", "23"),
    ("MEG", "3"),
    ("TWM", "20"),
    ("TWM", "22"),
    ("TWM", "23"),
    ("DLR", "5"),
    ("TEF", "5"),
];

/// Reprint aliases this suite covers.
const ALIASES: &[PrintingAlias] = &[
    alias("DRI", "207", "DRI", "23"),
    alias("MEP", "13", "MEG", "3"),
    alias("MEG", "155", "MEG", "3"),
    alias("MEG", "177", "MEG", "3"),
    alias("TWM", "171", "TWM", "20"),
    alias("TWM", "189", "TWM", "23"),
    alias("TWM", "210", "TWM", "23"),
    alias("TEF", "163", "TEF", "5"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

fn position(board: Board<'_>) -> Position<'_> {
    let mut pos = Position::on(board);
    pos.deck = [
        vec![by_printing("PFL", "83")],
        vec![by_printing("PFL", "83")],
    ];
    pos
}

fn attacker<'a>(set: &str, number: &str, energies: &'a [Card]) -> Board<'a> {
    let mut board = empty_board();
    board[0] = slot_card(by_printing(set, number), energies);
    board[OPP] = basic("Latias ex");
    board
}

#[test]
fn verified_printings_match_stats_costs_and_evolve_through_their_species() {
    assert_shard_verified(entries(), ALIASES);
    let pool = compile_standard_card_pool().unwrap();
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    let gg = EnergyCost::single(Element::Grass, 2, 0);
    let gc = EnergyCost::single(Element::Grass, 1, 1);
    use Stage::{Basic, Stage1, Stage2};
    let rows: &[(_, _, _, _, _, _, _, &[_])] = &[
        (
            "ASC",
            "8",
            Basic,
            70,
            1,
            1,
            None,
            &[(cost_c(1), 0), (gg, 30)],
        ),
        (
            "MEG",
            "9",
            Stage1,
            110,
            2,
            1,
            Some("Chikorita"),
            &[(gc, 50)],
        ),
        (
            "DRI",
            "22",
            Stage1,
            90,
            1,
            1,
            Some("Smoliv"),
            &[(grass, 0), (cost_c(2), 40)],
        ),
        (
            "DRI",
            "23",
            Stage2,
            310,
            2,
            2,
            Some("Dolliv"),
            &[(grass, 0), (cost_c(3), 160)],
        ),
        (
            "MEG",
            "3",
            Stage2,
            380,
            4,
            3,
            Some("Ivysaur"),
            &[(EnergyCost::single(Element::Grass, 4, 0), 240)],
        ),
        ("TWM", "20", Basic, 30, 1, 1, None, &[(grass, 10)]),
        (
            "TWM",
            "22",
            Stage1,
            70,
            1,
            1,
            Some("Poltchageist"),
            &[(grass, 0), (grass, 0)],
        ),
        (
            "TWM",
            "23",
            Stage1,
            240,
            1,
            2,
            Some("Poltchageist"),
            &[(cost_c(1), 0), (gc, 120)],
        ),
        (
            "DLR",
            "5",
            Stage1,
            130,
            2,
            1,
            Some("Cacnea"),
            &[(cost_c(1), 30), (grass, 10)],
        ),
        (
            "TEF",
            "5",
            Stage2,
            150,
            2,
            1,
            Some("Nuzleaf"),
            &[(grass, 0), (cost_c(2), 140)],
        ),
    ];
    assert_eq!(entries().len(), rows.len());
    for &(set, num, stage, hp, retreat, prizes, base, costs) in rows {
        let root = by_printing(set, num);
        let def = &pool.card_defs[usize::from(root.0.0)];
        assert_eq!(
            (def.stage, def.hp, def.retreat_cost),
            (Some(stage), hp, retreat)
        );
        assert_eq!(
            (def.element, def.weakness, def.resistance),
            (Element::Grass, Some(Element::Fire), None)
        );
        assert_eq!(
            (def.prize_value, def.has_rule_box, def.trait_mask),
            (prizes, prizes > 1, if prizes == 3 { TRAIT_MEGA } else { 0 })
        );
        assert!(!def.is_tera && !def.is_ace_spec);
        assert_eq!(
            def.attacks
                .iter()
                .flatten()
                .map(|a| (a.cost, a.base_damage))
                .collect::<Vec<_>>(),
            costs
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|s| pool.card_defs[usize::from(id(s).0)].species_id)
        );
        if let Some(parent) = base {
            let mut board = board_with(parent, "Latias ex");
            board[1] = slot_card(by_printing("PFL", "83"), &[]);
            let mut pos = position(board);
            pos.hand[0] = vec![root];
            let mut g = pos.game();
            assert!(!g.legal(Action::Evolve {
                def_id: root.0,
                slot: 1
            }));
            g.act(Action::Evolve {
                def_id: root.0,
                slot: 0,
            });
            assert_eq!(g.slot(0).under_evolutions, [id(parent)]);
        }
    }
    for (a, b) in [
        (("ASC", "8"), ("MEG", "8")),
        (("MEG", "9"), ("ASC", "9")),
        (("TWM", "20"), ("PBL", "5")),
        (("TWM", "22"), ("PBL", "6")),
    ] {
        assert_ne!(pid(a.0, a.1), pid(b.0, b.1));
    }
}

#[test]
fn growl_reduces_only_the_defenders_next_turn_and_seed_bomb_requires_two_grass() {
    let energies = [card("Grass Energy"); 2];
    let mut board = attacker("ASC", "8", &energies);
    board[OPP] = slot_card(by_printing("ASC", "8"), &energies);
    let mut g = position(board).game();
    g.act(ATTACK_0);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 10);
    g.act(Action::EndTurn);
    g.act_p1(ATTACK_1);
    assert_eq!(g.damage(0), 40);
    let off_type = [energies[0], card("Psychic Energy")];
    let g = position(attacker("ASC", "8", &off_type)).game();
    assert!(g.legal(ATTACK_0));
    assert!(!g.legal(ATTACK_1));
}

#[test]
fn push_down_has_the_opponent_choose_after_damage() {
    let energies = [card("Grass Energy"), card("Water Energy")];
    let mut board = attacker("MEG", "9", &energies);
    let mut solo = position(board).game();
    solo.act(ATTACK_0);
    assert_eq!(solo.damage(OPP), 50);
    board[OPP_BENCH] = basic("Smoliv");
    board[OPP_BENCH + 1] = slot_card(by_printing("TWM", "20"), &[]);
    let mut g = position(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 50);
    g.act_p1(target(OPP_BENCH + 1));
    assert_eq!(g.slot_def(OPP), Some(pid("TWM", "20")));
    assert_eq!(g.damage(OPP_BENCH + 1), 50);
}

#[test]
fn nutrients_heals_one_friendly_target_and_tackle_deals_damage() {
    let energies = [card("Grass Energy"); 2];
    let mut board = attacker("DRI", "22", &energies);
    board[0].damage = 60;
    board[1] = basic("Smoliv");
    board[1].damage = 20;
    for (slot, expected) in [(0, (20, 20)), (1, (60, 0))] {
        let mut g = position(board).game();
        g.act(ATTACK_0);
        assert!(!g.legal(target(OPP)));
        g.act(target(slot));
        assert_eq!((g.damage(0), g.damage(1)), expected);
    }
    let mut g = position(board).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 40);
}

#[test]
fn oil_salvo_and_cursed_drop_commit_all_picks_and_respect_bench_protection() {
    let energy = [card("Grass Energy")];
    for (set, num, picks, per_pick) in [("DRI", "207", 6, 20), ("TWM", "22", 4, 10)] {
        let mut board = attacker(set, num, &energy);
        board[OPP] = basic("Binacle"); // Grass weakness
        board[OPP_BENCH] = slot_card(by_printing("TWM", "171"), &[]);
        board[OPP_BENCH + 1] = basic("Latias ex");
        let mut g = position(board).game();
        g.act(ATTACK_0);
        for i in 0..picks {
            assert!(!g.legal(Action::Done));
            assert_eq!(g.damage(OPP), 0);
            g.act(target([OPP, OPP_BENCH, OPP_BENCH + 1][i % 3]));
        }
        assert_eq!(g.damage(OPP), 2 * per_pick);
        assert_eq!(g.damage(OPP_BENCH), 0);
        assert_eq!(g.damage(OPP_BENCH + 1), (picks / 3) as u16 * per_pick);
    }
    let mut board = attacker("TWM", "20", &energy);
    board[OPP] = slot_card(by_printing("TWM", "20"), &[]);
    let mut g = position(board).game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn aroma_shot_clears_the_attackers_poison_before_checkup() {
    let energies = [card("Psychic Energy"); 3];
    let mut board = attacker("DRI", "23", &energies);
    board[0].special_conditions = COND_POISONED;
    let mut g = position(board).game();
    g.act(ATTACK_1);
    assert_eq!(
        (g.damage(OPP), g.damage(0), g.slot(0).special_conditions),
        (160, 0, 0)
    );
}

#[test]
fn solar_transfer_requires_a_basic_grass_and_a_distinct_recipient_on_each_use() {
    let grass = card("Grass Energy");
    let prism = card("Prism Energy");
    let water = card("Water Energy");
    let basic_grass = [grass];
    let decoys = [prism, water];
    let mixed = [prism, grass, water];
    let mut board = attacker("MEP", "13", &basic_grass);
    let ability = Action::UseAbility { slot: 0 };
    assert!(!position(board).game().legal(ability)); // No second friendly host.
    board[0].attached_energy = &[];
    board[1] = slot("Smoliv", &decoys);
    assert!(!position(board).game().legal(ability)); // Prism supplies Grass on a Basic.
    board[1].attached_energy = &mixed;
    board[2] = slot_card(by_printing("PFL", "83"), &[]);
    let mut g = position(board).game();
    for (from, to) in [(1, 2), (2, 0)] {
        g.act(ability);
        assert_eq!(g.legal_actions(), [target(from)]);
        g.act(target(from));
        assert_eq!(g.legal_actions(), [choose_card(grass)]);
        g.act(choose_card(grass));
        assert!(!g.legal(target(from)) && !g.legal(target(OPP)));
        g.act(target(to));
        assert!(g.energy(to).contains(&grass.0));
    }
    assert_eq!(g.energy(1), sorted(vec![prism.0, water.0]));
    assert_eq!(g.energy(0), [grass.0]);
    // The Ability also works while the Mega itself is on the Bench.
    board.swap(0, 2);
    assert!(position(board).game().legal(Action::UseAbility { slot: 2 }));
}

#[test]
fn jungle_dump_heals_only_the_mega_and_needs_four_grass() {
    let energy = [card("Grass Energy"); 4];
    let mut board = attacker("MEG", "155", &energy);
    board[0].damage = 50;
    board[1] = basic("Smoliv");
    board[1].damage = 20;
    board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
    let mut g = position(board).game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0), g.damage(1)), (240, 20, 20));
    board[0].attached_energy = &energy[..3];
    assert!(!position(board).game().legal(ATTACK_0));
}

#[test]
fn spill_the_tea_counts_chosen_grass_providing_cards_across_hosts() {
    let grass = card("Grass Energy");
    let water = card("Water Energy");
    let prism = card("Prism Energy");
    let active = [grass, water, prism]; // Prism is Colorless on an Evolution.
    let bench = [grass, prism]; // Prism provides Grass on a Basic.
    let mut board = attacker("TWM", "22", &active);
    board[1] = slot("Smoliv", &bench);
    board[2] = slot_card(by_printing("PFL", "83"), &[]);
    board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
    for n in 0..=3 {
        let mut g = position(board).game();
        g.act(ATTACK_1);
        assert!(!g.legal(target(2)));
        if n >= 1 {
            g.act(target(1));
            g.act(choose_card(prism));
        }
        if n >= 2 {
            g.act(target(0));
        }
        if n == 3 {
            g.act(target(1));
        } else {
            g.act(Action::Done);
        }
        assert_eq!(g.damage(OPP), n * 70);
        assert_eq!(g.view().own_discard.len(), usize::from(n));
        assert!(g.energy(0).contains(&water.0) && g.energy(0).contains(&prism.0));
    }
}

#[test]
fn re_brew_counts_only_basic_grass_and_recycles_it_even_if_target_is_protected() {
    let grass = card("Grass Energy");
    let other = [card("Prism Energy"), card("Water Energy")];
    let active = [other[1]];
    let mut board = attacker("TWM", "189", &active);
    board[OPP_BENCH] = slot_card(by_printing("TWM", "20"), &[]);
    for (slot, damage) in [(OPP, 40), (OPP_BENCH, 0)] {
        let mut pos = position(board);
        pos.discard[0] = vec![grass, other[0], other[1], grass];
        let mut g = pos.game();
        let deck_size = g.view().own_deck_len;
        g.act(ATTACK_0);
        g.act(target(slot));
        for _ in 0..2 {
            assert_eq!(g.legal_actions(), [choose_card(grass)]);
            g.act(choose_card(grass));
        }
        g.shuffle();
        assert_eq!(g.damage(slot), damage);
        assert_eq!(g.view().own_deck_len, deck_size + 2);
        assert_eq!(
            sorted(g.view().own_discard),
            sorted(other.map(|c| c.0).to_vec())
        );
    }
    let mut pos = position(board);
    pos.discard[0] = other.to_vec();
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().active_seat, Seat::P1);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn matcha_splash_heals_every_friendly_creature() {
    let energy = [card("Grass Energy"), card("Water Energy")];
    let mut board = attacker("TWM", "210", &energy);
    board[0].damage = 50;
    board[1] = basic("Smoliv");
    board[1].damage = 10;
    board[OPP].damage = 10;
    let mut g = position(board).game();
    g.act(ATTACK_1);
    assert_eq!((g.damage(0), g.damage(1), g.damage(OPP)), (20, 0, 130));
}

#[test]
fn cacturne_snipes_with_active_weakness_and_counts_live_opposing_abilities() {
    let energy = [card("Grass Energy")];
    let mut board = attacker("DLR", "5", &energy);
    board[OPP] = basic("Binacle");
    board[OPP_BENCH] = basic("Binacle");
    for (slot, damage) in [(OPP, 60), (OPP_BENCH, 30)] {
        let mut g = position(board).game();
        g.act(ATTACK_0);
        g.act(target(slot));
        assert_eq!(g.damage(slot), damage);
    }
    board[OPP] = slot_card(by_printing("DRI", "23"), &[]);
    board[1] = basic("Latias ex");
    board[OPP_BENCH] = basic("Latias ex");
    board[OPP_BENCH + 1] = slot("Noctowl", &[]);
    for (stadium, damage) in [(None, 110), (Some(by_printing("DRI", "180")), 60)] {
        let mut pos = position(board);
        pos.stadium = stadium.map(|card| (card, Seat::P0));
        let mut g = pos.game();
        g.act(ATTACK_1);
        assert_eq!(g.damage(OPP), damage);
    }
}

#[test]
fn expelling_tornado_preserves_three_and_shuffles_the_other_stacks() {
    let energy = [card("Grass Energy")];
    let mut board = attacker("TEF", "163", &energy);
    for slot in &mut board[OPP_BENCH..OPP_BENCH + 3] {
        *slot = slot_card(by_printing("PFL", "83"), &[]);
    }
    let mut three = position(board).game();
    three.act(ATTACK_0);
    assert_eq!(three.view().active_seat, Seat::P1);
    let under = [card("Smoliv")];
    let tool = [card("Air Balloon")];
    let bounced = OPP_BENCH + 3;
    board[bounced] = slot("Dolliv", &energy);
    board[bounced].under_evolutions = &under;
    board[bounced].attached_tools = &tool;
    let mut g = position(board).game();
    let deck_size = g.opp_view().own_deck_len;
    g.act(ATTACK_0);
    for s in OPP_BENCH..OPP_BENCH + 3 {
        assert!(!g.legal(target(OPP)));
        g.act(target(s));
    }
    g.shuffle();
    assert_eq!(g.slot_def(bounced), None);
    assert_eq!(g.opp_view().own_deck_len, deck_size + 3); // Four cards returned, then P1 drew.
    for s in OPP_BENCH..OPP_BENCH + 3 {
        assert_eq!(g.slot_def(s), Some(pid("PFL", "83")));
    }
}

#[test]
fn energy_loop_returns_the_chosen_attachment_to_hand() {
    let energy = [card("Grass Energy"), card("Water Energy")];
    let mut g = position(attacker("TEF", "5", &energy)).game();
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 140);
    assert!(!g.legal(Action::Done));
    g.act(choose_card(energy[1]));
    assert_eq!(g.energy(0), [energy[0].0]);
    assert_eq!(g.view().own_hand, [energy[1].0]);
}
