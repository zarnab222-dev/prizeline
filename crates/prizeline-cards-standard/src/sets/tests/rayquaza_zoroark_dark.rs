//! Card behavior tests for the `rayquaza_zoroark_dark` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::test_harness::*;
use crate::traits::{TRAIT_MEGA, TRAIT_N};
use crate::{DecklistError, compile_standard_card_pool, parse_and_validate_standard_deck};
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::{Action, Seat, SettledBoardSlot};
use prizeline_core::{COND_POISONED, Element, EnergyCost};
use prizeline_dsl::{verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("DLR", "84"),
    ("DLR", "94"),
    ("DLR", "95"),
    ("PFL", "86"),
    ("JTG", "98"),
    ("DLR", "91"),
    ("SVP", "149"),
    ("PFL", "68"),
    ("JTG", "96"),
    ("TWM", "118"),
    ("PBL", "59"),
    ("PBL", "35"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("DLR", "138", "DLR", "84"),
    alias("DLR", "141", "DLR", "84"),
    alias("PFL", "117", "PFL", "86"),
    alias("JTG", "175", "JTG", "98"),
    alias("JTG", "185", "JTG", "98"),
    alias("JTG", "189", "JTG", "98"),
    alias("ASC", "137", "JTG", "98"),
    alias("ASC", "286", "JTG", "98"),
    alias("DLR", "127", "DLR", "91"),
];

/// Turn-3 P0 Main with an exact top-first `deck`. Filler pads the discard so one-card
/// draws, exhausted decks and the top-four boundary are observable.
fn new_game(board: &Board<'_>, hand: &[Card], deck: &[Card]) -> Game {
    game_with_zones(board, [hand, &[]], deck, &[])
}

fn game_with_zones(
    board: &Board<'_>,
    hands: [&[Card]; 2],
    deck: &[Card],
    own_discard: &[Card],
) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 24;
    pos.pad = Pad::Discard;
    pos.hand = hands.map(<[Card]>::to_vec);
    pos.deck = [deck.to_vec(), vec![pos.filler; 6]];
    pos.discard[0] = own_discard.to_vec();
    pos.game()
}

#[test]
fn verified_pool_renders_and_resolves_printings_with_correct_species_and_stats() {
    let pool = compile_standard_card_pool().unwrap();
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
        let idx = pid(entry.canonical_set, entry.canonical_number).0 as usize;
        let def = &pool.card_defs[idx];
        let rendering = &pool.card_text[idx];
        assert!(!rendering.is_empty());
        assert!(!rendering.contains(entry.canonical_name));
        for pid in def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .chain(def.ability.and_then(|a| a.program))
            .chain(def.trigger.map(|t| t.program))
            .chain(def.trainer_program)
        {
            verify_program(&pool.programs[pid.0 as usize]).unwrap();
        }
    }
    for alias in PRINTING_ALIASES {
        assert_eq!(
            pid(alias.set, alias.number),
            pid(alias.canonical_set, alias.canonical_number)
        );
    }
    let def = |name| &pool.card_defs[id(name).0 as usize];
    let ray = def("Mega Rayquaza ex");
    assert_eq!(
        (
            ray.element,
            ray.hp,
            ray.retreat_cost,
            ray.prize_value,
            ray.trait_mask
        ),
        (Element::Colorless, 280, 2, 3, TRAIT_MEGA)
    );
    assert_eq!(
        (ray.weakness, ray.resistance),
        (Some(Element::Lightning), Some(Element::Fighting))
    );
    assert!(ray.has_rule_box && ray.is_basic_creature());
    assert_eq!(
        ray.attacks[0].unwrap().cost,
        EnergyCost::dual(Element::Fire, 1, Element::Lightning, 1, 1)
    );
    let z = def("N's Zoroark ex");
    assert_eq!(z.evolves_from_species, Some(def("N's Zorua").species_id));
    assert_eq!(
        (z.element, z.hp, z.retreat_cost, z.prize_value, z.trait_mask),
        (Element::Darkness, 280, 2, 2, TRAIT_N)
    );
    assert_eq!((z.weakness, z.resistance), (Some(Element::Grass), None));
    assert_eq!(
        z.attacks[0].unwrap().cost,
        EnergyCost::single(Element::Darkness, 2, 0)
    );
    assert!(z.has_rule_box);
    let left = pid("DLR", "94");
    let right = pid("DLR", "95");
    assert_ne!(left, right);
    assert_eq!(
        pool.card_defs[left.0 as usize].species_id,
        pool.card_defs[right.0 as usize].species_id
    );
    assert_eq!(
        parse_and_validate_standard_deck(
            "1 Mega Rayquaza ex DLR 84\n2 Legendary Pyroduct DLR 94\n3 Legendary Pyroduct DLR 95\n54 Fire Energy MEE 2"
        ),
        Err(DecklistError::TooManyCopies {
            card_name: "Legendary Pyroduct".into(),
            count: 5
        })
    );
}

#[test]
fn sinister_surge_selects_energy_before_host_and_counts_only_successful_attachments() {
    let mut b = board_with("Toxtricity", "Mega Rayquaza ex");
    let toxin_base = [card("Toxel")];
    b[0].under_evolutions = &toxin_base;
    b[1] = basic("N's Reshiram");
    let deck = ["Darkness Energy", "Fire Energy", "Ignition Energy"].map(card);
    let surge = Action::UseAbility { slot: 0 };
    assert!(!new_game(&b, &[], &deck).legal(surge));
    b[2] = basic("Toxel");
    b[3] = basic("Toxtricity");
    b[3].under_evolutions = &toxin_base;
    assert!(!new_game(&b, &[], &[]).legal(surge));
    let mut g = new_game(&b, &[], &deck);
    assert_eq!(
        g.spec.def(id("Toxtricity")).evolves_from_species,
        Some(g.spec.def(id("Toxel")).species_id)
    );
    g.act(surge);
    let pick_dark = Action::ChooseCardDef { def_id: deck[0].0 };
    assert!(g.legal(pick_dark) && g.legal(Action::Done));
    for other in &deck[1..] {
        assert!(!g.legal(Action::ChooseCardDef { def_id: other.0 }));
    }
    g.act(pick_dark);
    assert_eq!(
        g.view().legal_actions,
        [
            Action::ChooseSlot { slot: 2 },
            Action::ChooseSlot { slot: 3 }
        ]
    );
    g.act(Action::ChooseSlot { slot: 2 });
    assert_eq!(g.view().board[2].as_ref().unwrap().damage, 0);
    g.chance(0);
    let view = g.view();
    let recipient = view.board[2].as_ref().unwrap();
    assert_eq!(recipient.attached_energy, [deck[0].0]);
    assert_eq!(recipient.damage, 20);
    assert!(!g.legal(surge));
    g.act(Action::UseAbility { slot: 3 });
    assert_eq!(g.view().legal_actions, [Action::Done]);
    g.act(Action::Done);
    g.chance(0);
    assert_eq!(g.view().own_deck_len, 2);
    assert_eq!(g.view().board[2].as_ref().unwrap().damage, 20);
    assert_eq!(g.view().board[3].as_ref().unwrap().damage, 0);
    let energy = [
        card("Darkness Energy"),
        card("Darkness Energy"),
        card("Fire Energy"),
    ];
    b[0].attached_energy = &energy;
    let mut g = new_game(&b, &[], &[]);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 100);
}

#[test]
fn thieving_swipe_requires_one_revealed_card_and_preserves_its_known_bottom_position() {
    let mut b = board_with("N's Purrloin", "Mega Rayquaza ex");
    let energy = ["Darkness Energy", "Fire Energy"].map(card);
    b[0].attached_energy = &energy;
    let opp_hand = ["Blowtorch", "Custom Vest"].map(card);
    let mut g = game_with_zones(&b, [&[], &opp_hand], &[], &[]);
    g.act(Action::Attack { attack_idx: 0 });
    let mut revealed = opp_hand.map(|c| c.0);
    revealed.sort();
    assert_eq!(g.view().opp_revealed_hand, revealed);
    assert!(!g.legal(Action::Done));
    g.act(Action::ChooseCardDef {
        def_id: opp_hand[0].0,
    });
    let v = g.view();
    assert_eq!(v.board[OPP].as_ref().unwrap().damage, 30);
    // The defender has since drawn one card to begin their turn.
    assert_eq!(v.opp_hand_len, 2);
    assert_eq!(
        v.opp_deck_known_bottom_groups,
        [(5, 1, vec![opp_hand[0].0])]
    );
    assert!(!v.opp_discard.contains(&opp_hand[0].0));
    let mut g = new_game(&b, &[], &[]);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.view().opp_deck_len, 5);
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 30);
}

#[test]
fn brute_bonnet_poisons_or_scales_from_the_defenders_existing_counters() {
    let mut b = board_with("Brute Bonnet", "Mega Rayquaza ex");
    let energy = [card("Darkness Energy"); 3];
    b[0].attached_energy = &energy[..1];
    b[0].damage = 30;
    let mut g = new_game(&b, &[], &[]);
    assert!(!g.legal(Action::Attack { attack_idx: 1 }));
    g.act(Action::Attack { attack_idx: 0 });
    let v = g.view();
    let defender = v.board[OPP].as_ref().unwrap();
    assert_eq!(
        (defender.damage, defender.special_conditions),
        (10, COND_POISONED)
    );
    b[0].attached_energy = &energy;
    for (prior, total) in [(0, 50), (20, 170)] {
        b[OPP].damage = prior;
        let mut g = new_game(&b, &[], &[]);
        g.act(Action::Attack { attack_idx: 1 });
        assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, total);
    }
}

#[test]
fn pecharunt_increases_only_opposing_poison_while_active_and_locks_one_turn_of_retreat() {
    let mut b = board_with("Pecharunt", "Mega Rayquaza ex");
    let energy = ["Darkness Energy", "Psychic Energy"].map(card);
    b[0].attached_energy = &energy;
    b[0].special_conditions = COND_POISONED;
    b[OPP].attached_energy = &energy;
    b[OPP + 1] = basic("Toxel");
    let retreat = Action::Retreat {
        bench_slot: (OPP + 1) as u8,
    };
    let mut g = new_game(&b, &[], &energy);
    g.act(Action::Attack { attack_idx: 0 });
    let v = g.view();
    assert_eq!(v.board[0].as_ref().unwrap().damage, 10);
    let defender = v.board[OPP].as_ref().unwrap();
    assert_eq!(
        (defender.damage, defender.special_conditions),
        (70, COND_POISONED)
    );
    assert!(!g.legal(retreat));
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat));
    b[1] = basic("Pecharunt");
    b[0] = basic("Brute Bonnet");
    b[OPP].special_conditions = COND_POISONED;
    let mut g = new_game(&b, &[], &energy);
    g.act(Action::EndTurn);
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 10);
    assert!(g.legal(retreat));
}

#[test]
fn chi_yu_shares_species_and_ignores_weakness_on_both_sides_of_its_threshold() {
    let mut b = board_with("Chi-Yu", "Dhelmise");
    let chi_yu = pid("PBL", "59");
    b[0].root = Some((chi_yu, 0));
    let energy = [card("Darkness Energy")];
    b[0].attached_energy = &energy;
    for (prior, expected) in [(0, 20), (10, 20), (20, 110), (30, 110)] {
        b[0].damage = prior;
        let mut g = new_game(&b, &[], &[]);
        assert_eq!(
            g.spec.def(chi_yu).species_id,
            g.spec.def(pid("TWM", "39")).species_id
        );
        assert_eq!(g.spec.def(id("Dhelmise")).weakness, Some(Element::Darkness));
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, expected);
    }
    let mut g = new_game(&b, &[], &[]);
    // Synthetic defender isolates Resistance, which the printed attack retains.
    g.spec.card_defs[id("Dhelmise").0 as usize].resistance = Some(Element::Darkness);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 80);
}

#[test]
fn spiritomb_checks_the_discard_threshold_and_requires_distinct_targets() {
    let mut b = board_with("Spiritomb", "Mega Rayquaza ex");
    let energy = [card("Psychic Energy")];
    b[0].attached_energy = &energy;
    b[OPP].damage = 30;
    b[OPP + 1] = basic("Brute Bonnet");
    b[OPP + 1].damage = 20;
    b[OPP + 2] = basic("Toxel");
    let discard: Vec<_> = [
        card("Shuppet"),
        by_printing("PBL", "5"),
        card("Banette"),
        by_printing("PBL", "6"),
    ]
    .into_iter()
    .cycle()
    .take(13)
    .collect();
    let mut g = game_with_zones(&b, [&[], &[]], &[], &discard[..12]);
    g.act(Action::Attack { attack_idx: 0 });
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 30);
    assert_eq!(g.view().opp_deck_len, 5);
    let mut g = game_with_zones(&b, [&[], &[]], &[], &discard);
    g.act(Action::Attack { attack_idx: 0 });
    let active = Action::ChooseSlot { slot: OPP as u8 };
    assert!(!g.legal(Action::Done));
    g.act(active);
    assert!(!g.legal(active) && !g.legal(Action::Done));
    g.act(Action::ChooseSlot {
        slot: (OPP + 1) as u8,
    });
    let v = g.view();
    assert_eq!(v.board[OPP].as_ref().unwrap().damage, 120);
    assert_eq!(v.board[OPP + 1].as_ref().unwrap().damage, 80);
    assert_eq!(v.board[OPP + 2].as_ref().unwrap().damage, 0);
    b[OPP + 1] = SettledBoardSlot::default();
    b[OPP + 2] = SettledBoardSlot::default();
    let mut g = game_with_zones(&b, [&[], &[]], &[], &discard);
    g.act(Action::Attack { attack_idx: 0 });
    g.act(active);
    assert_eq!(g.view().board[OPP].as_ref().unwrap().damage, 120);
    assert_eq!(g.view().opp_deck_len, 5);
}

#[test]
fn roar_only_sees_four_cards_and_attaches_to_the_new_arrival() {
    let b = board_with("Toxel", "N's Zorua");
    let deck = [
        "Fire Energy",
        "Ignition Energy",
        "Blowtorch",
        "Darkness Energy",
        "Lightning Energy",
    ]
    .map(card);
    let hand = [card("Mega Rayquaza ex")];
    let mut game = new_game(&b, &hand, &deck);
    let bench = Action::PlayBasicToBench { def_id: hand[0].0 };
    game.act(bench);
    game.act(Action::ChooseCount { count: 0 });
    assert_eq!(game.view().own_deck_len, 5);
    assert!(
        game.view().board[1]
            .as_ref()
            .unwrap()
            .attached_energy
            .is_empty()
    );
    let mut game = new_game(&b, &hand, &deck);
    game.act(bench);
    game.act(Action::ChooseCount { count: 1 });
    assert_eq!(game.view().own_revealed.len(), 4);
    assert!(game.legal(Action::Done));
    let pick = |name| Action::ChooseCardDef { def_id: id(name) };
    assert!(game.legal(pick("Darkness Energy")));
    assert!(!game.legal(pick("Ignition Energy")));
    assert!(!game.legal(pick("Lightning Energy")));
    game.act(pick("Fire Energy"));
    game.chance(0);
    assert_eq!(
        game.view().board[1].as_ref().unwrap().attached_energy,
        [id("Fire Energy")]
    );
    assert_eq!(game.view().own_deck_len, 4);
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(game.view().own_hand.contains(&id("Lightning Energy")));
}

#[test]
fn storm_emerald_counts_only_friendly_fire_and_lightning_and_checks_vest_host() {
    let energy = ["Fire Energy", "Lightning Energy", "Darkness Energy"].map(card);
    let bench_energy = [card("Fire Energy")];
    let vest = [card("Custom Vest")];
    for (defender, wears_vest, expected) in [
        ("N's Zoroark ex", false, 150),
        ("N's Zoroark ex", true, 90),
        ("Mega Rayquaza ex", true, 150),
    ] {
        let zorua = [card("N's Zorua")];
        let mut b = board_with("Mega Rayquaza ex", defender);
        if defender == "N's Zoroark ex" {
            b[OPP].under_evolutions = &zorua;
        }
        b[0].attached_energy = &energy;
        b[1] = basic("Toxel");
        b[1].attached_energy = &bench_energy;
        b[OPP].attached_energy = &bench_energy;
        if wears_vest {
            b[OPP].attached_tools = &vest;
        }
        let mut game = new_game(&b, &[], &[]);
        game.act(Action::Attack { attack_idx: 0 });
        assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, expected);
    }
}

#[test]
fn vest_reduces_mega_attack_damage_after_weakness() {
    let mut b = board_with("Mega Sharpedo ex", "Dhelmise");
    let carvanha = [card("Carvanha")];
    let energy = [card("Darkness Energy")];
    let tool = [card("Custom Vest")];
    b[0].under_evolutions = &carvanha;
    b[0].attached_energy = &energy;
    b[OPP].attached_tools = &tool;
    let mut game = new_game(&b, &[], &[]);
    game.act(Action::Attack { attack_idx: 0 });
    assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, 80);
}

#[test]
fn trade_needs_a_discard_and_a_draw_and_tracks_each_copy_separately() {
    let mut b = board_with("N's Zoroark ex", "Toxel");
    b[1] = basic("N's Zoroark ex");
    let zorua = [card("N's Zorua")];
    b[0].under_evolutions = &zorua;
    b[1].under_evolutions = &zorua;
    let top = ["Fire Energy", "Darkness Energy", "Lightning Energy"].map(card);
    let hand = [card("Blowtorch")];
    let use_trade = Action::UseAbility { slot: 0 };
    assert!(!new_game(&b, &[], &top).legal(use_trade));
    assert!(!new_game(&b, &hand, &[]).legal(use_trade));
    let mut game = new_game(&b, &hand, &top);
    game.act(use_trade);
    assert!(!game.legal(Action::Done));
    game.act(Action::ChooseCardDef { def_id: hand[0].0 });
    assert!(game.view().own_discard.contains(&hand[0].0));
    assert_eq!(game.view().own_hand.len(), 2);
    assert!(!game.legal(use_trade));
    game.act(Action::UseAbility { slot: 1 });
    game.act(Action::ChooseCardDef {
        def_id: id("Fire Energy"),
    });
    assert_eq!(game.view().own_deck_len, 0);
    assert_eq!(game.view().own_hand.len(), 2);
}

#[test]
fn night_joker_uses_the_attackers_counters_and_type_and_only_friendly_n_bench() {
    let mut b = board_with("N's Zoroark ex", "Dhelmise");
    let zorua = [card("N's Zorua")];
    b[0].under_evolutions = &zorua;
    let dark = [card("Darkness Energy"); 2];
    let vest = [card("Custom Vest")];
    b[0].attached_energy = &dark;
    b[0].damage = 30;
    b[1] = basic("N's Reshiram");
    b[1].damage = 10;
    b[2] = basic("Toxel");
    b[OPP].attached_tools = &vest;
    b[OPP + 1] = basic("N's Reshiram");
    let mut game = new_game(&b, &[], &[]);
    game.act(Action::Attack { attack_idx: 0 });
    assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 1 }]);
    game.act(Action::ChooseSlot { slot: 1 });
    game.act(Action::ChooseCount { count: 0 });
    // 3 counters on Zoroark x 20, doubled by Dhelmise's Darkness weakness.
    assert_eq!(game.view().board[OPP].as_ref().unwrap().damage, 120);
}

#[test]
fn pyroduct_needs_different_halves_and_blowtorch_discards_both_to_restore_trade() {
    let mut b = board_with("N's Zoroark ex", "Mega Kangaskhan ex");
    let zorua = [card("N's Zorua")];
    b[0].under_evolutions = &zorua;
    b[OPP + 1] = basic("N's Zoroark ex");
    b[OPP + 1].under_evolutions = &zorua;
    let left = (pid("DLR", "94"), 0);
    let right = (pid("DLR", "95"), 0);
    let play_left = Action::PlayTrainer { def_id: left.0 };
    let play_right = Action::PlayTrainer { def_id: right.0 };
    let top = [card("Darkness Energy"); 2];
    for hand in [[left, left], [right, right]] {
        let g = new_game(&b, &hand, &top);
        assert!(!g.legal(play_left) && !g.legal(play_right));
    }
    let hand = [
        right,
        left,
        card("Blowtorch"),
        card("Fire Energy"),
        card("Toxel"),
    ];
    let mut g = new_game(&b, &hand, &top);
    assert!(!g.legal(play_right));
    assert!(g.legal(Action::UseAbility { slot: 0 }));
    g.act(play_left);
    assert_eq!(g.view().stadium, Some((left.0, Seat::P0)));
    assert_eq!(g.view().stadium_partner, Some(right.0));
    assert!(!g.legal(Action::UseAbility { slot: 0 }));
    g.act(Action::EndTurn);
    assert!(g.legal(Action::UseAbility { slot: OPP as u8 }));
    assert!(!g.legal(Action::UseAbility {
        slot: (OPP + 1) as u8
    }));
    g.act(Action::EndTurn);
    g.act(Action::PlayTrainer {
        def_id: id("Blowtorch"),
    });
    g.act(Action::ChooseCardDef {
        def_id: id("Fire Energy"),
    });
    assert!(g.view().stadium.is_none() && g.view().stadium_partner.is_none());
    assert!(g.view().own_discard.contains(&left.0) && g.view().own_discard.contains(&right.0));
    assert!(g.legal(Action::UseAbility { slot: 0 }));
}

#[test]
fn blowtorch_requires_fire_and_an_opposing_target_and_removes_exactly_one_attachment() {
    let mut b = board_with("Toxel", "Toxel");
    let tool = [card("Custom Vest")];
    let energy = [card("Fire Energy"), card("Ignition Energy")];
    b[0].attached_tools = &tool;
    b[OPP].attached_energy = &energy[..1];
    let hand = [
        card("Blowtorch"),
        card("Fire Energy"),
        card("Darkness Energy"),
    ];
    let play = Action::PlayTrainer { def_id: hand[0].0 };
    assert!(!new_game(&b, &hand, &[]).legal(play));
    b[OPP + 1] = basic("N's Zorua");
    b[OPP + 1].attached_tools = &tool;
    b[OPP].attached_energy = &energy;
    assert!(!new_game(&b, &[hand[0], hand[2]], &[]).legal(play));
    for mode in [0, 1] {
        let mut game = new_game(&b, &hand, &[]);
        game.act(play);
        assert_eq!(
            game.view().legal_actions,
            [Action::ChooseCardDef {
                def_id: id("Fire Energy")
            }]
        );
        game.act(Action::ChooseCardDef {
            def_id: id("Fire Energy"),
        });
        assert_eq!(
            game.view().legal_actions,
            [
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );
        game.act(Action::ChooseCount { count: mode });
        let target = if mode == 0 { OPP + 1 } else { OPP };
        assert_eq!(
            game.view().legal_actions,
            [Action::ChooseSlot { slot: target as u8 }]
        );
        game.act(Action::ChooseSlot { slot: target as u8 });
        let v = game.view();
        assert!(
            v.opp_discard
                .contains(&if mode == 0 { tool[0].0 } else { energy[1].0 })
        );
        assert_eq!(
            v.board[OPP].as_ref().unwrap().attached_energy.len(),
            if mode == 0 { 2 } else { 1 }
        );
        assert_eq!(
            v.board[OPP + 1].as_ref().unwrap().attached_tools.len(),
            usize::from(mode != 0)
        );
        assert_eq!(v.board[0].as_ref().unwrap().attached_tools, [tool[0].0]);
    }
}
