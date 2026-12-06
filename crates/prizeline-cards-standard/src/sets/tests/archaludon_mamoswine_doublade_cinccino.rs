//! Card behavior tests for the `archaludon_mamoswine_doublade_cinccino` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::sets::author_card;
use crate::test_harness::*;
use crate::{PrintingAlias, StandardCardEntry};
use crate::{
    compile_standard_card_pool, parse_and_validate_standard_deck,
    worlds_2026::resolved_deck_def_ids,
};
use prizeline_core::{
    Action, CardDefId, FormatConfig, MatchSpec, Phase, Seat, SettledBoardSlot, Stage, Supertype,
};
use prizeline_core::{Element, EnergyCost};
use prizeline_dsl::verify_ruling_ref;

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("SCR", "106"),
    ("JTG", "77"),
    ("JTG", "78"),
    ("JTG", "79"),
    ("POR", "56"),
    ("CRI", "59"),
    ("CRI", "72"),
    ("SCR", "124"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[];

fn c(def: CardDefId) -> Card {
    (def, 0)
}

fn slot(def: CardDefId) -> SettledBoardSlot<'static> {
    slot_card(c(def), &[])
}

fn duraludon() -> CardDefId {
    pid("SCR", "106")
}
fn swinub() -> CardDefId {
    pid("JTG", "77")
}
fn piloswine() -> CardDefId {
    pid("JTG", "78")
}
fn mamoswine_ex() -> CardDefId {
    pid("JTG", "79")
}
fn honedge() -> CardDefId {
    pid("POR", "56")
}
fn beldum() -> CardDefId {
    pid("CRI", "59")
}
fn minccino() -> CardDefId {
    pid("CRI", "72")
}
fn wooloo() -> CardDefId {
    pid("SCR", "124")
}
fn metal() -> CardDefId {
    pid("MEE", "16")
}
fn fighting() -> CardDefId {
    pid("MEE", "14")
}
fn water() -> CardDefId {
    id("Water Energy")
}
fn psychic() -> CardDefId {
    id("Psychic Energy")
}
/// Metal defender with no Weakness or Resistance to any attacker in this shard.
fn genesect() -> CardDefId {
    pid("BLK", "67")
}
/// 340 HP Metal defender (weak Fire, resists Grass) for large hits.
fn excadrill() -> CardDefId {
    pid("PBL", "65")
}
fn drilbur() -> CardDefId {
    pid("TEF", "85")
}
/// Stadium with no damage interaction for the attacks under test.
fn ruins() -> CardDefId {
    id("Risky Ruins")
}

#[derive(Default)]
struct Zones<'a> {
    deck_top: [&'a [Card]; 2],
    hand: [&'a [Card]; 2],
    discard: [&'a [Card]; 2],
    stadium: Option<CardDefId>,
}

fn new_game(board: &Board<'_>, zones: &Zones<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 17;
    pos.deck = zones.deck_top.map(<[Card]>::to_vec);
    pos.hand = zones.hand.map(<[Card]>::to_vec);
    pos.discard = zones.discard.map(<[Card]>::to_vec);
    pos.stadium = zones.stadium.map(|d| (c(d), Seat::P0));
    pos.game()
}

/// Legal actions of whichever seat must choose next.
fn legal(game: &Game) -> Vec<Action> {
    let chooser = game.view().chooser;
    game.state.player_view(&game.spec, chooser).legal_actions
}

fn can(game: &Game, action: Action) -> bool {
    legal(game).contains(&action)
}

fn fork(game: &Game) -> Game {
    Game {
        spec: game.spec.clone(),
        state: game.state.snapshot(),
    }
}

fn choose(def: CardDefId) -> Action {
    Action::ChooseCardDef { def_id: def }
}

#[test]
fn every_entry_is_verified_with_a_printing_specific_source() {
    assert_eq!(entries().len(), 8);
    assert!(PRINTING_ALIASES.is_empty());
    for entry in entries() {
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        assert!(author_card(entry).unwrap().is_ok());
    }
    // The CRI printing of Beldum shares a species with TEF 113 but keeps its own definition,
    // so the registered Metang evolves from either printing.
    let pool = compile_standard_card_pool().unwrap();
    let mine = &pool.card_defs[beldum().0 as usize];
    let other = &pool.card_defs[pid("TEF", "113").0 as usize];
    assert_ne!(mine.id, other.id);
    assert_eq!(mine.species_id, other.species_id);
    assert_eq!(
        pool.card_defs[pid("TEF", "114").0 as usize].evolves_from_species,
        Some(mine.species_id)
    );
}

#[test]
fn printings_enter_a_valid_standard_deck() {
    let deck = parse_and_validate_standard_deck(
        "2 Duraludon SCR 106\n4 Swinub JTG 77\n3 Piloswine JTG 78\n3 Mamoswine ex JTG 79\n\
         2 Honedge POR 56\n2 Beldum CRI 59\n2 Minccino CRI 72\n\
         2 Wooloo SCR 124\n20 Basic {F} Energy SVE 6\n10 Basic {M} Energy MEE 16\n\
         10 Basic {W} Energy SVE 3",
    )
    .unwrap();
    assert_eq!(deck.total_cards(), 60);
    let ids = resolved_deck_def_ids(&deck);
    assert_eq!(ids.iter().filter(|&&d| d == swinub()).count(), 4);
    assert_eq!(ids.iter().filter(|&&d| d == water()).count(), 10);
    let pool = compile_standard_card_pool().unwrap();
    MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &ids,
        &ids,
    )
    .unwrap();
}

#[test]
fn compiled_creature_stats_and_attack_costs_match_the_printings() {
    use Element::{Colorless, Fighting, Fire, Grass, Metal};
    let pool = compile_standard_card_pool().unwrap();
    let def = |d: CardDefId| &pool.card_defs[d.0 as usize];
    let m = |n, x| EnergyCost::single(Metal, n, x);
    let f = |n| EnergyCost::single(Fighting, n, 0);
    let cc = EnergyCost::colorless;
    #[allow(clippy::type_complexity)]
    let rows: [(
        CardDefId,
        Stage,
        Element,
        u16,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        [Option<(EnergyCost, u16)>; 2],
    ); 8] = [
        (
            duraludon(),
            Stage::Basic,
            Metal,
            130,
            Some(Fire),
            Some(Grass),
            2,
            1,
            [Some((m(1, 0), 30)), Some((m(2, 1), 80))],
        ),
        (
            swinub(),
            Stage::Basic,
            Fighting,
            70,
            Some(Grass),
            None,
            2,
            1,
            [Some((cc(1), 0)), Some((f(1), 10))],
        ),
        (
            piloswine(),
            Stage::Stage1,
            Fighting,
            100,
            Some(Grass),
            None,
            3,
            1,
            [Some((cc(1), 20)), Some((f(2), 50))],
        ),
        (
            mamoswine_ex(),
            Stage::Stage2,
            Fighting,
            340,
            Some(Grass),
            None,
            4,
            2,
            [Some((f(2), 180)), None],
        ),
        (
            honedge(),
            Stage::Basic,
            Metal,
            70,
            Some(Fire),
            Some(Grass),
            2,
            1,
            [Some((cc(1), 10)), None],
        ),
        (
            beldum(),
            Stage::Basic,
            Metal,
            70,
            Some(Fire),
            Some(Grass),
            1,
            1,
            [Some((m(1, 0), 10)), Some((m(1, 1), 20))],
        ),
        (
            minccino(),
            Stage::Basic,
            Colorless,
            70,
            Some(Fighting),
            None,
            1,
            1,
            [Some((cc(1), 30)), None],
        ),
        (
            wooloo(),
            Stage::Basic,
            Colorless,
            70,
            Some(Fighting),
            None,
            1,
            1,
            [Some((cc(2), 30)), None],
        ),
    ];
    let text = &pool.card_text;
    for (d, stage, element, hp, weak, resist, retreat, prizes, attacks) in rows {
        let def = def(d);
        assert_eq!(def.supertype, Supertype::Creature);
        assert_eq!(def.stage, Some(stage), "{d:?}");
        assert_eq!(def.element, element);
        assert_eq!(def.hp, hp);
        assert_eq!(def.weakness, weak);
        assert_eq!(def.resistance, resist);
        assert_eq!(def.retreat_cost, retreat);
        assert_eq!(def.prize_value, prizes);
        assert_eq!(def.has_rule_box, prizes > 1);
        assert_eq!(def.trait_mask, 0);
        assert!(!def.is_tera && !def.is_ace_spec);
        assert!(def.trigger.is_none());
        assert_eq!(def.ability.is_some(), d == mamoswine_ex());
        assert_eq!(
            def.attacks.map(|a| a.map(|a| {
                assert!(a.program.is_some());
                (a.cost, a.base_damage)
            })),
            attacks
        );
        assert!(!text[d.0 as usize].trim().is_empty());
    }
    let ability = def(mamoswine_ex()).ability.unwrap();
    assert_eq!(ability.named_group_bit, None);
    assert!(ability.program.is_some());
    assert_eq!(
        def(piloswine()).evolves_from_species,
        Some(def(swinub()).species_id)
    );
    assert_eq!(
        def(mamoswine_ex()).evolves_from_species,
        Some(def(piloswine()).species_id)
    );
    for d in [
        duraludon(),
        swinub(),
        honedge(),
        beldum(),
        minccino(),
        wooloo(),
    ] {
        assert_eq!(def(d).evolves_from_species, None);
    }
}

#[test]
fn duraludon_hammer_in_is_flat_and_raging_hammer_scales_with_own_damage_counters() {
    let energy = [c(metal()), c(metal()), c(psychic())];
    let mut board = empty_board();
    board[OPP] = slot(excadrill());
    let under = [c(drilbur())];
    board[OPP].under_evolutions = &under;
    for (own_damage, idx, expected) in [
        (0, 0, 30),
        (60, 0, 30),
        (0, 1, 80),
        (50, 1, 130),
        (120, 1, 200),
    ] {
        board[0] = SettledBoardSlot {
            attached_energy: &energy,
            damage: own_damage,
            ..slot(duraludon())
        };
        // Damage on a benched creature never feeds Raging Hammer.
        board[1] = SettledBoardSlot {
            damage: 50,
            ..slot(honedge())
        };
        let mut g = new_game(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: idx });
        assert_eq!(g.damage(OPP), expected, "{own_damage} {idx}");
        assert_eq!(g.damage(0), own_damage);
    }
}

#[test]
fn swinub_benches_up_to_two_basics_from_the_deck_and_shuffles_only_after_searching() {
    let top = [
        c(honedge()),
        c(piloswine()),
        c(beldum()),
        c(metal()),
        c(wooloo()),
    ];
    let energy = [c(fighting())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(swinub())
    };
    board[1] = slot(minccino());
    board[OPP] = slot(genesect());
    let zones = Zones {
        deck_top: [&top, &[]],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck = g.view().own_deck_len;
    g.act(ATTACK_0);
    // Only Basic creatures are offered; the Stage 1 and the Energy are not.
    let legal = legal(&g);
    assert_eq!(legal.len(), 4);
    assert!(legal.contains(&Action::Done));
    for basic in [honedge(), beldum(), wooloo()] {
        assert!(legal.contains(&choose(basic)));
    }
    assert!(!legal.contains(&choose(piloswine())));
    assert!(g.opp_view().legal_actions.is_empty());

    // Finding nothing still shuffles the searched deck.
    let mut declined = fork(&g);
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.view().own_deck_len, deck);
    assert_eq!(declined.view().active_seat, Seat::P1);

    g.act(choose(honedge()));
    g.act(choose(wooloo()));
    g.shuffle();
    let view = g.view();
    assert_eq!(view.active_seat, Seat::P1);
    assert_eq!(view.own_deck_len, deck - 2);
    let mut benched = (2..=3)
        .map(|s| view.board[s].as_ref().unwrap().root_def.unwrap())
        .collect::<Vec<_>>();
    benched.sort();
    assert_eq!(benched, sorted(vec![honedge(), wooloo()]));
    assert_eq!(g.damage(OPP), 0);

    // With a full Bench there is no search and therefore no shuffle.
    board[1..=5].fill(slot(minccino()));
    let mut full = new_game(&board, &zones);
    let full_deck = full.view().own_deck_len;
    full.act(ATTACK_0);
    assert_ne!(full.state.phase(), Phase::AwaitChance);
    assert_eq!(full.view().active_seat, Seat::P1);
    assert_eq!(full.view().own_deck_len, full_deck);

    // Lunge Out.
    board[1..=5].fill(SettledBoardSlot::default());
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_1);
    assert_eq!(g.damage(OPP), 10);
}

#[test]
fn piloswine_evolves_from_swinub_and_hits_for_twenty_and_fifty() {
    let hand = [c(piloswine())];
    let energy = [c(fighting()), c(fighting())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(swinub())
    };
    board[1] = slot(honedge());
    board[OPP] = slot(genesect());
    let zones = Zones {
        hand: [&hand, &[]],
        ..Zones::default()
    };
    let g = new_game(&board, &zones);
    assert!(!can(
        &g,
        Action::Evolve {
            def_id: piloswine(),
            slot: 1
        }
    ));
    for (idx, expected) in [(0, 20), (1, 50)] {
        let mut g = fork(&g);
        g.act(Action::Evolve {
            def_id: piloswine(),
            slot: 0,
        });
        let active = g.view().board[0].clone().unwrap();
        assert_eq!(active.root_def, Some(piloswine()));
        assert_eq!(active.under_evolutions, [swinub()]);
        g.act(Action::Attack { attack_idx: idx });
        assert_eq!(g.damage(OPP), expected);
    }
}

#[test]
fn mamoswine_ex_tutors_one_creature_once_per_turn_and_reveals_it() {
    let top = [
        c(metal()),
        c(honedge()),
        c(fighting()),
        c(swinub()),
        c(piloswine()),
    ];
    let stack = [c(piloswine()), c(swinub())];
    let mut board = empty_board();
    board[0] = slot(honedge());
    board[1] = SettledBoardSlot {
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    board[2] = SettledBoardSlot {
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    board[OPP] = slot(genesect());
    let zones = Zones {
        deck_top: [&top, &[]],
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    let deck = g.view().own_deck_len;
    let first = Action::UseAbility { slot: 1 };
    let second = Action::UseAbility { slot: 2 };
    assert!(can(&g, first) && can(&g, second));
    g.act(first);
    let legal = legal(&g);
    assert_eq!(legal.len(), 4);
    assert!(legal.contains(&Action::Done));
    for creature in [honedge(), swinub(), piloswine()] {
        assert!(legal.contains(&choose(creature)));
    }
    assert!(!legal.contains(&choose(metal())));

    let mut declined = fork(&g);
    declined.act(Action::Done);
    declined.shuffle();
    assert_eq!(declined.view().phase, Phase::Main);
    assert_eq!(declined.view().own_deck_len, deck);
    assert!(declined.view().own_hand.is_empty());
    assert!(!can(&declined, first));

    g.act(choose(swinub()));
    g.shuffle();
    let view = g.view();
    assert_eq!(view.phase, Phase::Main);
    assert_eq!(view.own_deck_len, deck - 1);
    assert_eq!(view.own_hand, [swinub()]);
    assert_eq!(g.opp_view().opp_revealed_hand, [swinub()]);
    assert!(!can(&g, first));
    assert!(can(&g, second));
}

#[test]
fn rumbling_march_adds_forty_per_own_benched_stage_two_only() {
    let stack = [c(piloswine()), c(swinub())];
    let pilo_under = [c(swinub())];
    let energy = [c(fighting()), c(fighting())];
    let drill_under = [c(drilbur())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    board[OPP] = SettledBoardSlot {
        under_evolutions: &drill_under,
        ..slot(excadrill())
    };
    // Opposing Stage 2s on the opponent's Bench never count.
    board[OPP + 1] = SettledBoardSlot {
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 180);

    // A benched Stage 1 does not count; each benched Stage 2 adds 40.
    board[1] = SettledBoardSlot {
        under_evolutions: &pilo_under,
        ..slot(piloswine())
    };
    board[2] = SettledBoardSlot {
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 220);

    board[3] = SettledBoardSlot {
        under_evolutions: &stack,
        ..slot(mamoswine_ex())
    };
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 260);
}

#[test]
fn honedge_beldum_and_minccino_basic_attacks() {
    let drill_under = [c(drilbur())];
    let metal_c = [c(metal()), c(psychic())];
    let mut board = empty_board();
    board[OPP] = SettledBoardSlot {
        under_evolutions: &drill_under,
        ..slot(excadrill())
    };
    for (attacker, idx, expected, recoil) in [
        (honedge(), 0, 10, 0),
        (beldum(), 0, 10, 0),
        (beldum(), 1, 20, 0),
        (minccino(), 0, 30, 10),
    ] {
        board[0] = SettledBoardSlot {
            attached_energy: &metal_c,
            ..slot(attacker)
        };
        let mut g = new_game(&board, &Zones::default());
        g.act(Action::Attack { attack_idx: idx });
        assert_eq!(g.damage(OPP), expected, "{attacker:?} {idx}");
        assert_eq!(g.damage(0), recoil, "{attacker:?} {idx}");
    }
    // Beldum's first attack needs Metal specifically.
    let psychic_only = [c(psychic()), c(psychic())];
    board[0] = SettledBoardSlot {
        attached_energy: &psychic_only,
        ..slot(beldum())
    };
    let g = new_game(&board, &Zones::default());
    assert!(!can(&g, ATTACK_0) && !can(&g, ATTACK_1));
}

#[test]
fn wooloo_may_discard_the_stadium_after_damage() {
    let energy = [c(psychic()), c(psychic())];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..slot(wooloo())
    };
    board[OPP] = slot(genesect());

    // No Stadium: no choice is offered.
    let mut g = new_game(&board, &Zones::default());
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(g.view().active_seat, Seat::P1);

    let zones = Zones {
        stadium: Some(ruins()),
        ..Zones::default()
    };
    let mut g = new_game(&board, &zones);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);
    assert_eq!(
        legal(&g),
        [
            Action::ChooseCount { count: 0 },
            Action::ChooseCount { count: 1 }
        ]
    );
    let mut kept = fork(&g);
    kept.act(Action::ChooseCount { count: 0 });
    assert_eq!(kept.view().stadium, Some((ruins(), Seat::P0)));
    assert_eq!(kept.view().active_seat, Seat::P1);

    g.act(Action::ChooseCount { count: 1 });
    let view = g.view();
    assert_eq!(view.stadium, None);
    assert_eq!(view.own_discard, [ruins()]);
    assert_eq!(view.active_seat, Seat::P1);
}
