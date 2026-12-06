//! Card behavior tests for the `meganium_hydrapple_grass` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::author::cost_c;
use crate::compile_standard_card_pool;
use crate::sets::cri::beedrill_filter;
use crate::test_harness::*;
use crate::traits::{TRAIT_FESTIVAL, TRAIT_MEGA};
use crate::{PrintingAlias, StandardCardEntry, alias};
use prizeline_core::{Action, CardDefId, ChanceSpec, PublicEvent, Seat, StepOutcome};
use prizeline_core::{BoardFilter, Element, EnergyCost};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("ASC", "9"),
    ("MEG", "10"),
    ("SCR", "12"),
    ("TWM", "18"),
    ("SCR", "14"),
    ("MEG", "12"),
    ("TWM", "143"),
    ("SCR", "132"),
    ("SFA", "6"),
    ("ASC", "10"),
    ("CRI", "2"),
    ("CRI", "3"),
    ("TEF", "24"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("MEP", "1", "MEG", "10"),
    alias("PRE", "9", "SCR", "12"),
    alias("PRE", "10", "TWM", "18"),
    alias("TWM", "170", "TWM", "18"),
    alias("PRE", "11", "SCR", "14"),
    alias("SCR", "156", "SCR", "14"),
    alias("SCR", "167", "SCR", "14"),
    alias("PRE", "102", "TWM", "143"),
    alias("PRE", "100", "SCR", "132"),
    alias("SCR", "163", "SCR", "132"),
    alias("SCR", "171", "SCR", "132"),
    alias("SFA", "65", "SFA", "6"),
];

/// Deterministic public position with a conserved multiset and known deck prefix.
struct Setup<'a> {
    board: Board<'a>,
    hand: &'a [Card],
    top: &'a [Card],
    opp_prizes: usize,
    festival: bool,
}

impl<'a> Setup<'a> {
    fn new(attacker: Card, energy: &'a [Card]) -> Self {
        let mut board = empty_board();
        board[0] = slot_card(attacker, energy);
        board[OPP] = slot_card(card("Hydrapple ex"), &[]);
        Self {
            board,
            hand: &[],
            top: &[],
            opp_prizes: 6,
            festival: false,
        }
    }

    /// Turn-3 P0 Main. Opposing prizes already taken sit in P1's hand, and each deck
    /// holds a Latias ex (both original decks require a Basic) below `top`.
    fn game(&self) -> Game {
        let latias = card("Latias ex");
        let mut pos = Position::on(self.board);
        pos.run_seed = 71;
        pos.stadium = self.festival.then(|| (card("Festival Grounds"), Seat::P0));
        pos.hand = [self.hand.to_vec(), vec![pos.filler; 6 - self.opp_prizes]];
        pos.prizes[1].truncate(self.opp_prizes);
        pos.deck = [[self.top, &[latias]].concat(), vec![latias]];
        pos.game()
    }
}

/// Assert `out` is P0's macro shuffle of `pile_len` cards, then resolve it.
fn assert_shuffle(g: &mut Game, out: StepOutcome, pile_len: u8) {
    assert_eq!(
        out,
        StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle {
                seat: Seat::P0,
                pile_len
            },
            outcomes: 1
        }
    );
    g.shuffle();
}

#[test]
fn verified_pool_renders_programs_and_resolves_printings_and_evolutions() {
    let pool = compile_standard_card_pool().unwrap();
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
        let i = pid(entry.canonical_set, entry.canonical_number).0 as usize;
        let def = &pool.card_defs[i];
        let text = &pool.card_text[i];
        let programs = def
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .chain(def.trainer_program)
            .chain(def.ability.and_then(|a| a.program));
        for pid in programs {
            let program = &pool.programs[pid.0 as usize];
            prizeline_dsl::verify_program(program).unwrap();
            assert!(text.contains(&prizeline_dsl::render_program_text(program)));
        }
        assert!(!text.contains("No effect."));
    }
    for alias in PRINTING_ALIASES {
        assert_eq!(
            pid(alias.set, alias.number),
            pid(alias.canonical_set, alias.canonical_number)
        );
    }
    let def = |set, num| &pool.card_defs[pid(set, num).0 as usize];
    for ((set, num), (base_set, base_num)) in [
        (("ASC", "9"), ("MEG", "8")),
        (("MEG", "10"), ("ASC", "9")),
        (("TWM", "18"), ("SCR", "12")),
        (("SCR", "14"), ("TWM", "18")),
    ] {
        assert_eq!(
            def(set, num).evolves_from_species,
            Some(def(base_set, base_num).species_id)
        );
    }
    assert_ne!(pid("TWM", "17"), pid("SCR", "12"));
    assert_eq!(def("TWM", "17").species_id, def("SCR", "12").species_id);
    assert_eq!(def("TWM", "18").trait_mask, TRAIT_FESTIVAL);
    assert_eq!(def("SCR", "14").prize_value, 2);
    assert!(def("SCR", "14").has_rule_box && !def("SCR", "14").is_tera);
}

#[test]
fn wave_five_evolutions_match_printed_stats_costs_and_rule_boxes() {
    let pool = compile_standard_card_pool().unwrap();
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    for (set, number, base, stage, hp, retreat, prizes, traits, cost) in [
        (
            "ASC",
            "10",
            "Bayleef",
            prizeline_core::Stage::Stage2,
            360,
            2,
            3,
            TRAIT_MEGA,
            cost_c(3),
        ),
        (
            "CRI",
            "2",
            "Weedle",
            prizeline_core::Stage::Stage1,
            80,
            3,
            1,
            0,
            grass,
        ),
        (
            "CRI",
            "3",
            "Kakuna",
            prizeline_core::Stage::Stage2,
            310,
            1,
            2,
            0,
            grass,
        ),
        (
            "TEF",
            "24",
            "Rellor",
            prizeline_core::Stage::Stage1,
            70,
            1,
            1,
            0,
            grass,
        ),
    ] {
        let def = &pool.card_defs[pid(set, number).0 as usize];
        let parent = &pool.card_defs[card(base).0.0 as usize];
        assert_eq!(
            (def.evolves_from_species, def.stage),
            (Some(parent.species_id), Some(stage))
        );
        assert_eq!(
            (def.hp, def.retreat_cost, def.prize_value),
            (hp, retreat, prizes)
        );
        assert_eq!((def.has_rule_box, def.trait_mask), (prizes > 1, traits));
        assert_eq!(
            (def.element, def.weakness, def.resistance),
            (Element::Grass, Some(Element::Fire), None)
        );
        assert_eq!(def.attacks[0].unwrap().cost, cost);
        assert!(def.attacks[1].is_none());
    }
}

#[test]
fn giant_bouquet_counts_only_grass_units_on_the_attacker() {
    let grass = card("Grass Energy");
    let water = card("Water Energy");
    let off_type = [water; 3];
    let mixed = [grass, water];
    let wildcard = [(pid("TWM", "167"), 0), water, water];
    let bench = [grass; 2];
    let mut pos = Setup::new(card("Mega Meganium ex"), &off_type);
    pos.board[1] = slot_card(card("Meganium"), &bench);
    pos.board[OPP].attached_energy = &bench;
    for (attached, expected) in [(&off_type[..], 70), (&mixed[..], 170), (&wildcard[..], 120)] {
        pos.board[0].attached_energy = attached;
        let mut game = pos.game();
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), expected);
    }
    pos.board[1] = slot_card(card("Tapu Bulu"), &bench);
    pos.board[0].attached_energy = &mixed;
    assert!(!pos.game().view().legal_actions.contains(&ATTACK_0));
}

#[test]
fn exoskeleton_reduces_damage_after_weakness_and_floors_at_zero() {
    let fire = [card("Fire Energy")];
    let mut pos = Setup::new((pid("MEP", "38"), 0), &fire);
    pos.board[OPP] = slot_card(card("Kakuna"), &[]);
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 40); // 30 doubled for Fire weakness, then reduced by 20.

    let grass = [card("Grass Energy")];
    pos.board[0] = slot_card(card("Kakuna"), &grass);
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 0);
    pos.board[OPP] = slot_card(card("Hydrapple ex"), &[]);
    pos.board[OPP + 1] = slot_card(card("Kakuna"), &[]);
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 20);
}

#[test]
fn rumbling_bees_counts_friendly_matching_roots_including_the_attacker() {
    let bee = card("Beedrill ex");
    let grass = [card("Grass Energy")];
    let mut pos = Setup::new(bee, &grass);
    pos.board[OPP + 1] = slot_card(bee, &[]);
    pos.board[1] = slot_card(card("Kakuna"), &[]);
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 110);

    pos.board[2] = slot_card(bee, &[]);
    let mut game = pos.game();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 220);
    assert!(game.spec.card_defs.iter().all(|def| def.species_id != 0));

    // Synthetic catalog with an ordinary printing as well as the ex.
    let names = ["Weedle", "Beedrill ex", "Kakuna", "Beedrill", "Beedrill ex"];
    let both = beedrill_filter(|name| {
        names
            .iter()
            .position(|&n| n == name)
            .map(|i| CardDefId(i as u16))
    });
    assert_eq!(both, BoardFilter::TwoSpecies(4, 2));
}

#[test]
fn psychic_counts_units_on_the_defending_active_only() {
    let grass = [card("Grass Energy")];
    let mixed = [grass[0], card("Psychic Energy")];
    let mut pos = Setup::new(card("Rabsca"), &grass);
    pos.board[OPP + 1] = slot_card(card("Meganium"), &grass);
    for (attached, expected) in [(&[][..], 10), (&mixed[..], 100)] {
        pos.board[OPP].attached_energy = attached;
        let mut game = pos.game();
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), expected);
    }
}

#[test]
fn spherical_shield_covers_bench_attack_damage_and_effects_including_rule_boxes() {
    let energy = [
        card("Fire Energy"),
        card("Psychic Energy"),
        card("Grass Energy"),
    ];
    let mut pos = Setup::new(card("Dartrix"), &energy);
    let target = Action::ChooseSlot {
        slot: (OPP + 1) as u8,
    };
    pos.board[OPP + 1] = slot_card(card("Beedrill ex"), &[]);
    for (provider, snipe, counters) in [("Kakuna", 90, 60), ("Rabsca", 0, 0)] {
        pos.board[OPP + 2] = slot_card(card(provider), &[]);
        pos.board[0] = slot_card(card("Dartrix"), &energy);
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 1 });
        game.act(target);
        assert_eq!(game.damage(OPP + 1), snipe);

        pos.board[0] = slot_card(card("Dragapult ex"), &energy);
        let mut game = pos.game();
        game.act(Action::Attack { attack_idx: 1 });
        for _ in 0..6 {
            game.act(target);
        }
        assert_eq!((game.damage(OPP), game.damage(OPP + 1)), (200, counters));
    }
    // Ability effects still reach the Bench.
    pos.board[1] = slot_card(card("Dusclops"), &[]);
    let mut game = pos.game();
    game.act(Action::UseAbility { slot: 1 });
    game.act(target);
    assert_eq!(game.damage(OPP + 1), 50);
}

#[test]
fn plain_attacks_require_printed_grass_costs_and_deal_printed_damage() {
    let grass = [card("Grass Energy"); 2];
    let water = [card("Water Energy"); 2];
    for (id, cost, index, damage) in [
        (pid("ASC", "9"), 2, 0, 60),
        (pid("SCR", "12"), 1, 0, 20),
        (pid("MEG", "12"), 1, 1, 30),
    ] {
        let attack = Action::Attack { attack_idx: index };
        let mut pos = Setup::new((id, 0), &water[..cost]);
        assert!(!pos.game().view().legal_actions.contains(&attack));
        pos.board[0].attached_energy = &grass[..cost - 1];
        assert!(!pos.game().view().legal_actions.contains(&attack));
        pos.board[0].attached_energy = &grass[..cost];
        let mut game = pos.game();
        game.act(attack);
        assert_eq!(game.damage(OPP), damage);
    }
}

#[test]
fn wild_growth_supplies_two_units_per_basic_grass_only_on_its_own_side() {
    let grass = [card("Grass Energy"); 2];
    let mixed = [card("Grass Energy"), card("Water Energy")];
    let mut pos = Setup::new(card("Meganium"), &grass[..1]);
    pos.board[1] = slot_card(card("Meganium"), &mixed);
    pos.board[OPP].attached_energy = &grass;
    let g = pos.game();
    let pool = |slot| g.state.attached_energy_pool(&g.spec, slot);
    assert_eq!(pool(0)[Element::Grass as usize], 2);
    assert_eq!(pool(1)[Element::Grass as usize], 2);
    assert_eq!(pool(1)[Element::Water as usize], 1);
    assert_eq!(pool(OPP)[Element::Grass as usize], 2);
    assert!(!g.view().legal_actions.contains(&ATTACK_0));
    pos.board[0].attached_energy = &grass;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 140);
}

#[test]
fn ripening_charge_is_per_copy_heals_the_recipient_and_feeds_syrup_storm() {
    let grass = card("Grass Energy");
    let energy = [card("Water Energy"); 2];
    let hand = [grass, grass, energy[0]];
    let mut pos = Setup::new(card("Hydrapple ex"), &energy);
    pos.board[1] = slot_card(card("Hydrapple ex"), &[]);
    pos.board[2] = slot_card(card("Meganium"), &[]);
    pos.board[2].damage = 50;
    pos.board[0].damage = 40;
    pos.board[OPP].attached_energy = &hand[..1];
    assert!(
        !pos.game()
            .view()
            .legal_actions
            .contains(&Action::UseAbility { slot: 0 })
    );
    pos.hand = &hand;
    let mut g = pos.game();
    for (source, target, remaining) in [(0, 2, 20), (1, 2, 0)] {
        let ability = Action::UseAbility { slot: source };
        g.act(ability);
        g.act(Action::ChooseSlot { slot: target });
        assert_eq!(g.view().legal_actions, [choose_card(grass)]);
        g.act(choose_card(grass));
        assert!(!g.view().legal_actions.contains(&ability));
        assert_eq!(g.damage(target as usize), remaining);
        assert_eq!(g.damage(0), 40);
    }
    assert_eq!(
        g.view().board[2].as_ref().unwrap().attached_energy,
        [grass.0, grass.0]
    );
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 150); // 30 + four friendly Grass units times 30.
}

#[test]
fn festival_lead_counts_own_bench_and_allows_exactly_one_more_attack_after_promotion() {
    let grass = [card("Grass Energy")];
    let mut pos = Setup::new(card("Dipplin"), &grass);
    pos.board[1] = slot_card(card("Celebi"), &[]);
    pos.board[2] = slot_card(card("Tapu Bulu"), &[]);
    pos.board[OPP + 1] = slot_card(card("Meganium"), &[]);
    let mut control = pos.game();
    control.act(ATTACK_0);
    assert_eq!(control.damage(OPP), 40);
    assert_eq!(control.view().active_seat, Seat::P1);

    pos.festival = true;
    pos.board[OPP] = slot_card((pid("SCR", "12"), 0), &[]);
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!(g.view().own_prizes_len, 5);
    g.act(Action::ChooseSlot {
        slot: (OPP + 1) as u8,
    });
    let view = g.view();
    assert!(view.second_attack_only);
    assert_eq!(view.legal_actions, [ATTACK_0, Action::EndTurn]);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 40);
    assert_eq!(g.view().active_seat, Seat::P1);
}

#[test]
fn wood_hammer_deals_attack_damage_and_recoil() {
    let energy = [
        card("Grass Energy"),
        card("Grass Energy"),
        card("Water Energy"),
        card("Water Energy"),
    ];
    let mut pos = Setup::new(card("Tapu Bulu"), &energy[..3]);
    assert!(!pos.game().view().legal_actions.contains(&ATTACK_0));
    pos.board[0].attached_energy = &energy;
    let mut g = pos.game();
    g.act(ATTACK_0);
    assert_eq!((g.damage(OPP), g.damage(0)), (220, 30));
}

#[test]
fn traverse_time_reveals_any_mix_of_up_to_three_creatures_and_stadiums() {
    let grass = [card("Grass Energy")];
    let top = [
        by_printing("ASC", "9"),
        card("Forest of Vitality"),
        card("Meganium"),
        grass[0],
        card("Latias ex"),
    ];
    let mut pos = Setup::new(card("Celebi"), &grass);
    pos.top = &top;
    for picks in [0, 3] {
        let mut g = pos.game();
        let before = g.view().own_deck_len;
        g.act(ATTACK_0);
        let options = g.view().legal_actions;
        assert_eq!(options.len(), 4);
        for c in &top[..3] {
            assert!(options.contains(&choose_card(*c)));
        }
        assert!(options.contains(&Action::Done));
        let mut out = None;
        for c in &top[..picks] {
            out = Some(g.act(choose_card(*c)));
        }
        let out = out.unwrap_or_else(|| g.act(Action::Done));
        assert_shuffle(&mut g, out, before - picks as u8);
        for c in &top[..picks] {
            assert!(g.view().own_hand.contains(&c.0));
            assert!(g.view().public_events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: c.0
            }));
        }
    }
}

#[test]
fn bug_catching_set_privately_inspects_seven_reveals_picks_and_shuffles_the_whole_deck() {
    let hand = [card("Bug Catching Set")];
    let top = [
        by_printing("ASC", "9"),
        card("Water Energy"),
        card("Latias ex"),
        card("Forest of Vitality"),
        card("Psychic Energy"),
        card("Legacy Energy"),
        card("Grass Energy"),
        card("Celebi"),
    ];
    let mut pos = Setup::new(card("Tapu Bulu"), &[]);
    pos.hand = &hand;
    pos.top = &top;
    for picks in [0, 1, 2] {
        let mut g = pos.game();
        let before = g.view().own_deck_len;
        g.act(Action::PlayTrainer { def_id: hand[0].0 });
        let view = g.view();
        assert_eq!(view.own_revealed.len(), 7);
        let opp = g.state.player_view(&g.spec, Seat::P1);
        assert!(opp.own_revealed.is_empty() && opp.public_events.is_empty());
        let legal = view.legal_actions;
        assert_eq!(legal.len(), 3);
        for action in [choose_card(top[0]), choose_card(top[6]), Action::Done] {
            assert!(legal.contains(&action));
        }
        let selected = [top[0], top[6]];
        let mut out = None;
        for c in &selected[..picks] {
            out = Some(g.act(choose_card(*c)));
        }
        let out = if picks < 2 {
            g.act(Action::Done)
        } else {
            out.unwrap()
        };
        assert_shuffle(&mut g, out, before - picks as u8);
        assert_eq!(g.view().own_hand.len(), picks);
        let events = g.state.player_view(&g.spec, Seat::P1).public_events;
        assert_eq!(events.len(), picks);
        for c in &selected[..picks] {
            assert!(g.view().own_hand.contains(&c.0));
            assert!(events.contains(&PublicEvent::SearchReveal {
                seat: Seat::P0,
                def_id: c.0
            }));
        }
    }
}

#[test]
fn briar_requires_exactly_two_opposing_prizes_and_a_tera_damage_ko_for_the_bonus() {
    let hand = [card("Briar")];
    let grass = [card("Grass Energy"); 3];
    let mut pos = Setup::new(card("Teal Mask Ogerpon ex"), &grass);
    pos.hand = &hand;
    pos.board[OPP] = slot_card((pid("SCR", "12"), 0), &[]);
    pos.board[OPP + 1] = slot_card(card("Tapu Bulu"), &[]);
    let play = Action::PlayTrainer { def_id: hand[0].0 };
    for count in [1, 3] {
        pos.opp_prizes = count;
        assert!(!pos.game().view().legal_actions.contains(&play));
    }
    pos.opp_prizes = 2;
    for (attacker, earned) in [
        (card("Teal Mask Ogerpon ex"), 2),
        (by_printing("ASC", "9"), 1),
    ] {
        pos.board[0] = slot_card(attacker, &grass);
        let mut g = pos.game();
        g.act(play);
        g.act(ATTACK_0);
        assert_eq!(g.view().own_prizes_len, 6 - earned);
        assert!(
            g.state
                .legal_actions(&g.spec)
                .contains(&Action::ChooseSlot {
                    slot: (OPP + 1) as u8
                })
        );
    }
}
