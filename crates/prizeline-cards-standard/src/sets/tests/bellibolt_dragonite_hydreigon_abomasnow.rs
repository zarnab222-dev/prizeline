//! Card behavior tests for the `bellibolt_dragonite_hydreigon_abomasnow` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::StandardCardEntry;
use crate::compile_standard_card_pool;
use crate::test_harness::{by_printing as printing, *};
use crate::traits::TRAIT_IONO;
use prizeline_core::{Action, Phase, Seat, SettledBoardSlot, Stage};
use prizeline_core::{Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("JTG", "150"),
    ("JTG", "52"),
    ("ASC", "150"),
    ("ASC", "151"),
    ("30C", "56"),
    ("SSP", "117"),
    ("SSP", "118"),
    ("MEG", "35"),
    ("PBL", "23"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

#[derive(Default)]
struct Setup<'a> {
    energy: &'a [Card],
    base: &'a [Card],
    bench_energy: &'a [Card],
    deck: [&'a [Card]; 2],
    discard: [&'a [Card]; 2],
    stadium: Option<Card>,
}

/// Turn-3 P0 Main with a benched Dratini against Mega Kangaskhan ex; each seat holds six
/// Water Energy prizes and its unlisted cards in the Lost Zone.
fn new_game(active: Card, setup: Setup<'_>) -> Game {
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        root: Some(active),
        attached_energy: setup.energy,
        under_evolutions: setup.base,
        turn_entered: 1,
        ..Default::default()
    };
    board[1].root = Some(card("Dratini"));
    board[1].attached_energy = setup.bench_energy;
    board[OPP].root = Some(card("Mega Kangaskhan ex"));
    let water = card("Water Energy");
    let mut pos = Position::on(board);
    pos.filler = water;
    pos.pad = Pad::Lost;
    pos.prizes = [vec![water; 6], vec![water; 6]];
    pos.deck = setup.deck.map(<[Card]>::to_vec);
    pos.discard = setup.discard.map(<[Card]>::to_vec);
    pos.stadium = setup.stadium.map(|c| (c, Seat::P0));
    pos.game()
}

/// Applies `action` only after asserting the acting seat may legally take it.
fn act(game: &mut Game, action: Action) {
    assert!(
        game.state
            .player_view(&game.spec, game.state.active_seat())
            .legal_actions
            .contains(&action),
        "{action:?}"
    );
    game.act(action);
}

#[test]
fn compiled_printings_preserve_sources_stats_evolution_and_costs() {
    use Element::{Darkness, Dragon, Fighting, Grass, Lightning, Metal, Water};
    let l = |n, c| EnergyCost::single(Lightning, n, c);
    let d = |n, c| EnergyCost::single(Darkness, n, c);
    let w = |n| EnergyCost::single(Water, n, 0);
    let wl = EnergyCost::dual(Water, 1, Lightning, 1, 0);
    let pool = compile_standard_card_pool().unwrap();
    assert_eq!(entries().len(), 9);
    for entry in entries() {
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        prizeline_dsl::verify_ruling_ref(&entry.provenance.ruling).unwrap();
    }
    let stadium = &pool.card_defs[printing("JTG", "150").0.0 as usize];
    assert_eq!(
        stadium.trainer_kind,
        Some(prizeline_core::TrainerKind::Stadium)
    );
    assert!(stadium.stadium_ability.is_some() && stadium.attacks == [None; 2]);

    for (set, num, name, element, hp, weakness, retreat, base, attacks) in [
        (
            "JTG",
            "52",
            "Iono's Tadbulb",
            Lightning,
            60,
            Some(Fighting),
            2,
            None,
            [Some((l(1, 1), 30)), None],
        ),
        (
            "ASC",
            "150",
            "Dratini",
            Dragon,
            80,
            None,
            2,
            None,
            [Some((wl, 30)), None],
        ),
        (
            "ASC",
            "151",
            "Dragonair",
            Dragon,
            100,
            None,
            2,
            Some("Dratini"),
            [Some((wl, 60)), None],
        ),
        (
            "30C",
            "56",
            "Zekrom",
            Lightning,
            130,
            Some(Fighting),
            2,
            None,
            [Some((l(1, 1), 50)), Some((l(1, 2), 80))],
        ),
        (
            "SSP",
            "117",
            "Deino",
            Darkness,
            70,
            Some(Grass),
            1,
            None,
            [Some((d(1, 0), 0)), Some((d(1, 1), 20))],
        ),
        (
            "SSP",
            "118",
            "Zweilous",
            Darkness,
            100,
            Some(Grass),
            2,
            Some("Deino"),
            [Some((d(1, 0), 0)), Some((d(1, 2), 60))],
        ),
        (
            "MEG",
            "35",
            "Snover",
            Water,
            90,
            Some(Metal),
            3,
            None,
            [Some((w(1), 10)), Some((w(2), 30))],
        ),
        (
            "PBL",
            "23",
            "Electrike",
            Lightning,
            70,
            Some(Fighting),
            1,
            None,
            [Some((l(1, 0), 0)), Some((l(2, 0), 30))],
        ),
    ] {
        let idx = printing(set, num).0.0 as usize;
        let def = &pool.card_defs[idx];
        assert_eq!(crate::all_standard_cards()[idx].canonical_name, name);
        assert_eq!(
            (
                def.element,
                def.hp,
                def.weakness,
                def.resistance,
                def.retreat_cost
            ),
            (element, hp, weakness, None, retreat),
            "{name}"
        );
        assert_eq!(
            def.evolves_from_species,
            base.map(|s| pool.card_defs[card(s).0.0 as usize].species_id)
        );
        assert_eq!(
            def.stage,
            Some(if base.is_some() {
                Stage::Stage1
            } else {
                Stage::Basic
            })
        );
        assert_eq!(
            def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
            attacks,
            "{name}"
        );
        assert_eq!(
            def.trait_mask,
            if name == "Iono's Tadbulb" {
                TRAIT_IONO
            } else {
                0
            }
        );
        assert_eq!(def.prize_value, 1);
        assert!(!def.has_rule_box && !def.is_tera);
        assert_eq!(def.ability.is_some(), name == "Dragonair");
    }
    let old = &pool.card_defs[printing("MEG", "49").0.0 as usize];
    let new = &pool.card_defs[printing("PBL", "23").0.0 as usize];
    assert_ne!(old.id, new.id);
    assert_eq!(old.species_id, new.species_id);
}

#[test]
fn attacks_resolve_against_a_neutral_defender() {
    let lightning = card("Lightning Energy");
    let water = card("Water Energy");
    let dark = card("Darkness Energy");
    let fire = card("Fire Energy");
    for (set, num, base, energy, attack_idx, damage) in [
        ("JTG", "52", None, vec![lightning, water], 0, 30),
        ("ASC", "150", None, vec![lightning, water], 0, 30),
        ("ASC", "151", Some("Dratini"), vec![lightning, water], 0, 60),
        ("30C", "56", None, vec![lightning, water], 0, 50),
        ("30C", "56", None, vec![lightning, water, water], 1, 80),
        ("30C", "56", None, vec![lightning, water, fire], 1, 160),
        ("SSP", "117", None, vec![dark, water], 1, 20),
        ("SSP", "118", Some("Deino"), vec![dark, water, water], 1, 60),
        ("MEG", "35", None, vec![water], 0, 10),
        ("MEG", "35", None, vec![water, water], 1, 30),
        ("PBL", "23", None, vec![lightning, lightning], 1, 30),
    ] {
        let mut game = new_game(
            printing(set, num),
            Setup {
                base: base.map(card).as_slice(),
                energy: &energy,
                deck: [&[], &[water]],
                bench_energy: &[fire],
                ..Setup::default()
            },
        );
        act(&mut game, Action::Attack { attack_idx });
        assert_eq!(
            game.view().board[OPP].as_ref().unwrap().damage,
            damage,
            "{set}-{num} slot {attack_idx}"
        );
        assert_eq!(game.view().board[0].as_ref().unwrap().damage, 0);
    }
}

#[test]
fn collect_draws_one_and_stomp_off_discards_only_the_available_opposing_top_cards() {
    let lightning = card("Lightning Energy");
    let dark = card("Darkness Energy");
    let cards = [card("Snover"), card("Dratini"), card("Zekrom"), dark];
    let mut game = new_game(
        printing("PBL", "23"),
        Setup {
            energy: &[lightning],
            deck: [&cards, &cards],
            ..Setup::default()
        },
    );
    act(&mut game, Action::Attack { attack_idx: 0 });
    assert_eq!(game.view().own_hand, [cards[0].0]);
    assert_eq!(game.view().own_deck_len, 3);

    for (name, base, mill) in [("Deino", None, 1), ("Zweilous", Some("Deino"), 2)] {
        for len in 0..=cards.len() {
            let mut game = new_game(
                card(name),
                Setup {
                    base: base.map(card).as_slice(),
                    energy: &[dark],
                    deck: [&cards, &cards[..len]],
                    ..Setup::default()
                },
            );
            act(&mut game, Action::Attack { attack_idx: 0 });
            let mut expected: Vec<_> = cards[..len.min(mill)].iter().map(|c| c.0).collect();
            expected.sort();
            let mut actual = game.view().opp_discard;
            actual.sort();
            assert_eq!(actual, expected);
            assert_eq!(game.view().own_deck_len, 4);
            assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, 0);
        }
    }
}

#[test]
fn evolutionary_guidance_requires_an_energized_host_and_a_nonempty_deck() {
    let activate = Action::UseAbility { slot: 0 };
    let energy = [card("Water Energy")];
    let deck = [card("Zweilous"), card("Snover"), energy[0]];
    let base = [card("Dratini")];
    let setup = |energy, deck| Setup {
        base: &base,
        energy,
        deck: [deck, &[]],
        ..Setup::default()
    };
    for (host, pile) in [(&[][..], &deck[..]), (&energy, &[][..])] {
        let game = new_game(
            card("Dragonair"),
            Setup {
                bench_energy: &energy,
                ..setup(host, pile)
            },
        );
        assert!(!game.view().legal_actions.contains(&activate));
    }
    for take in [true, false] {
        let mut game = new_game(card("Dragonair"), setup(&energy, &deck));
        act(&mut game, activate);
        let get = Action::ChooseCardDef { def_id: deck[0].0 };
        let legal = game.view().legal_actions;
        assert_eq!(legal.len(), 2);
        assert!(legal.contains(&Action::Done) && legal.contains(&get));
        act(&mut game, if take { get } else { Action::Done });
        assert_eq!(game.state.phase(), Phase::AwaitChance);
        game.state.apply_chance(&game.spec, 0).unwrap();
        game.state.verify_invariants().unwrap();
        assert_eq!(game.view().own_hand.len(), usize::from(take));
        if take {
            assert_eq!(
                game.state
                    .player_view(&game.spec, Seat::P1)
                    .opp_revealed_hand,
                [deck[0].0]
            );
        }
        assert!(!game.view().legal_actions.contains(&activate));
    }
}

#[test]
fn stadium_recovers_one_or_two_basic_lightning_for_either_player_once_per_turn() {
    let l = card("Lightning Energy");
    let w = card("Water Energy");
    let other = [w, card("Ignition Energy")];
    let discarded = [l, other[0], other[1], l, l];
    let activate = Action::USE_STADIUM_ABILITY;
    let get = Action::ChooseCardDef { def_id: l.0 };
    let make_game = |own| {
        new_game(
            card("Dratini"),
            Setup {
                stadium: Some(card("Levincia")),
                discard: [own, &discarded],
                deck: [&[w], &[w]],
                ..Setup::default()
            },
        )
    };
    assert!(!make_game(&other).view().legal_actions.contains(&activate));
    let mut game = make_game(&discarded);
    for (seat, take) in [(Seat::P0, 1), (Seat::P1, 2)] {
        act(&mut game, activate);
        assert_eq!(
            game.state.player_view(&game.spec, seat).legal_actions,
            [get]
        );
        act(&mut game, get);
        act(&mut game, if take == 1 { Action::Done } else { get });
        let view = game.state.player_view(&game.spec, seat);
        assert_eq!(view.own_hand.iter().filter(|&&c| c == l.0).count(), take);
        assert_eq!(view.own_discard.len(), 5 - take);
        assert!(!view.legal_actions.contains(&activate));
        act(&mut game, Action::EndTurn);
    }
}
