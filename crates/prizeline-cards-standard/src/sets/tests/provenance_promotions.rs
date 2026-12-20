//! Behavior that justified promoting legacy `Draft` printings to `Verified`: printed stats,
//! costs, and effect filters checked against each printing's Limitless page.

use crate::test_harness::*;
use crate::{CardVerificationStatus, all_standard_cards, compile_standard_card_pool};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{EnergyCost, PublicEvent, Supertype};

const PROMOTED: &[(&str, &str)] = &[
    ("MEE", "9"),
    ("MEE", "10"),
    ("MEE", "11"),
    ("MEE", "12"),
    ("MEE", "13"),
    ("MEE", "14"),
    ("MEE", "15"),
    ("MEE", "16"),
    ("MEG", "8"),
    ("TWM", "126"),
    ("TWM", "128"),
    ("DRI", "176"),
    ("SVI", "171"),
    ("POR", "81"),
    ("TEF", "144"),
    ("TEF", "157"),
    ("TWM", "95"),
    ("TWM", "129"),
    ("TWM", "130"),
    ("DRI", "168"),
    ("MEG", "119"),
    ("ASC", "16"),
    ("ASC", "142"),
    ("CRI", "82"),
    ("POR", "62"),
    ("POR", "71"),
    ("POR", "84"),
];

#[test]
fn promoted_printings_stay_verified() {
    for &(set, number) in PROMOTED {
        let entry = all_standard_cards()
            .iter()
            .find(|e| e.canonical_set == set && e.canonical_number == number)
            .unwrap_or_else(|| panic!("{set} {number} registered"));
        assert_eq!(
            entry.provenance.status,
            CardVerificationStatus::Verified,
            "{set} {number}"
        );
    }
}

#[test]
fn attack_metadata_does_not_add_flat_damage_to_multipliers_or_targeted_hits() {
    // These printings supply the entire damage amount through the effect program.
    let pool = compile_standard_card_pool().unwrap();
    for (printing, index) in [
        ("DLR 74", 0),
        ("ASC 22", 0),
        ("ASC 38", 1),
        ("ASC 120", 0),
        ("ASC 139", 0),
        ("ASC 142", 0),
    ] {
        let def = pool.card_defs[printed(printing).0.0 as usize];
        let attack = def.attacks[index].expect("printed attack");
        assert_eq!(attack.base_damage, 0, "{printing} attack {index}");
    }
}

#[test]
fn mee_basic_energy_and_reprints_provide_one_unit_of_their_own_element() {
    let pool = compile_standard_card_pool().unwrap();
    let table = [
        ("9", Element::Grass),
        ("10", Element::Fire),
        ("11", Element::Water),
        ("12", Element::Lightning),
        ("13", Element::Psychic),
        ("14", Element::Fighting),
        ("15", Element::Darkness),
        ("16", Element::Metal),
    ];
    for (number, element) in table {
        let canonical = pid("MEE", number);
        let reprints = crate::sets::all_aliases()
            .filter(|a| a.canonical_set == "MEE" && a.canonical_number == number)
            .map(|a| pid(a.set, a.number));
        for def_id in std::iter::once(canonical).chain(reprints) {
            assert_eq!(def_id, canonical, "reprint of MEE {number} is the same def");
            let def = pool.card_defs[def_id.0 as usize];
            assert_eq!(def.supertype, Supertype::Energy, "MEE {number}");
            assert_eq!(
                def.energy_kind,
                Some(prizeline_core::EnergyKind::Basic),
                "MEE {number}"
            );
            assert_eq!(
                (def.energy_provides, def.energy_amount, def.energy_provision),
                (element, 1, EnergyProvision::Standard),
                "MEE {number}"
            );
            assert!(def.trainer_program.is_none() && def.trigger.is_none());
        }
    }
    // Basic Energy is exempt from the four-copy limit.
    assert!(parse_and_validate_standard_deck("4 Chikorita MEG 8\n56 Fire Energy MEE 10").is_ok());
    assert!(parse_and_validate_standard_deck("5 Chikorita MEG 8\n55 Fire Energy MEE 10").is_err());
}

#[test]
fn chikorita_applin_and_dreepy_match_their_printed_stats() {
    let pool = compile_standard_card_pool().unwrap();
    let def = |printing: &str| pool.card_defs[printed(printing).0.0 as usize];
    let attack =
        |d: prizeline_core::CardDef, i: usize| d.attacks[i].map(|a| (a.cost, a.base_damage));
    let chikorita = def("MEG 8");
    assert_eq!(
        (
            chikorita.element,
            chikorita.hp,
            chikorita.weakness,
            chikorita.resistance,
            chikorita.retreat_cost
        ),
        (Element::Grass, 70, Some(Element::Fire), None, 1)
    );
    assert_eq!(
        attack(chikorita, 0),
        Some((EnergyCost::single(Element::Grass, 1, 0), 20))
    );
    assert_eq!(attack(chikorita, 1), None);

    let applin = def("TWM 126");
    assert_eq!(
        (
            applin.element,
            applin.hp,
            applin.weakness,
            applin.resistance,
            applin.retreat_cost
        ),
        (Element::Dragon, 40, None, None, 1)
    );
    assert_eq!(attack(applin, 0), Some((EnergyCost::colorless(1), 0)));
    assert_eq!(
        attack(applin, 1),
        Some((EnergyCost::dual(Element::Grass, 1, Element::Fire, 1, 0), 30))
    );

    let dreepy = def("TWM 128");
    assert_eq!(
        (
            dreepy.element,
            dreepy.hp,
            dreepy.weakness,
            dreepy.resistance,
            dreepy.retreat_cost
        ),
        (Element::Dragon, 70, None, None, 1)
    );
    assert_eq!(
        attack(dreepy, 0),
        Some((EnergyCost::single(Element::Psychic, 1, 0), 10))
    );
    assert_eq!(
        attack(dreepy, 1),
        Some((
            EnergyCost::dual(Element::Fire, 1, Element::Psychic, 1, 0),
            40
        ))
    );
}

#[test]
fn chikorita_razor_leaf_deals_twenty() {
    let mut g = Position::vs(pmon("MEG 8", &["Grass Energy"]), mon("Weedle", &[])).game();
    g.act(ATTACK_0);
    g.settle();
    assert_eq!(g.damage(OPP), 20);
}

#[test]
fn applin_find_a_friend_offers_only_creatures_and_reveals_the_pick() {
    let mut pos = Position::vs(pmon("TWM 126", &["Grass Energy"]), mon("Weedle", &[]));
    pos.filler = card("Darkness Energy");
    pos.deck[0] = cards(&["Dragapult ex", "Ultra Ball", "Weedle"]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(ATTACK_0);
    assert_eq!(g.choices(), ids(&["Dragapult ex", "Weedle"]));
    g.act(choose("Dragapult ex"));
    g.settle();
    assert_eq!(g.hand(), [id("Dragapult ex")]);
    assert_eq!(g.deck_len(), deck - 1);
    assert_eq!(g.damage(OPP), 0);
}

#[test]
fn team_rockets_petrel_fetches_one_trainer_and_reveals_it() {
    let mut pos = Position::vs(mon("Weedle", &[]), mon("Weedle", &[]));
    pos.filler = card("Darkness Energy");
    pos.hand[0] = cards(&["Team Rocket's Petrel"]);
    pos.deck[0] = cards(&[
        "Ultra Ball",
        "Weedle",
        "Enriching Energy",
        "Energy Retrieval",
    ]);
    let mut g = pos.game();
    let deck = g.deck_len();
    g.act(play("Team Rocket's Petrel"));
    assert_eq!(g.choices(), ids(&["Ultra Ball", "Energy Retrieval"]));
    g.act(choose("Energy Retrieval"));
    g.shuffle();
    assert_eq!(g.view().phase, Phase::Main);
    assert_eq!(g.hand(), [id("Energy Retrieval")]);
    assert_eq!(g.deck_len(), deck - 1);
    let reveal = PublicEvent::SearchReveal {
        seat: Seat::P0,
        def_id: id("Energy Retrieval"),
    };
    assert!(g.opp_view().public_events.contains(&reveal));
}

#[test]
fn poke_pad_excludes_rule_box_creatures() {
    let mut pos = Position::vs(mon("Weedle", &[]), mon("Weedle", &[]));
    pos.filler = card("Darkness Energy");
    pos.hand[0] = cards(&["Poké Pad"]);
    pos.deck[0] = cards(&["Dragapult ex", "Dreepy", "Ultra Ball", "Weedle"]);
    let mut g = pos.game();
    g.act(play("Poké Pad"));
    assert_eq!(g.choices(), ids(&["Dreepy", "Weedle"]));
    assert!(!g.legal(choose("Dragapult ex")));
    g.act(choose("Dreepy"));
    g.shuffle();
    assert_eq!(g.hand(), [id("Dreepy")]);
}

#[test]
fn energy_retrieval_caps_at_two_and_never_offers_special_energy() {
    let mut pos = Position::vs(pmon("MEG 8", &[]), mon("Weedle", &[]));
    pos.hand[0] = cards(&["Energy Retrieval"]);
    pos.discard[0] = cards(&[
        "Grass Energy",
        "Fire Energy",
        "Water Energy",
        "Enriching Energy",
    ]);
    let mut g = pos.game();
    g.act(play("Energy Retrieval"));
    assert_eq!(
        g.choices(),
        ids(&["Grass Energy", "Fire Energy", "Water Energy"])
    );
    g.act(choose("Fire Energy"));
    g.act(choose("Water Energy"));
    if g.legal(Action::Done) {
        g.act(Action::Done);
    }
    assert_eq!(g.view().phase, Phase::Main, "no third pick");
    assert_eq!(sorted(g.hand()), ids(&["Fire Energy", "Water Energy"]));
    assert_eq!(
        sorted(g.discard()),
        ids(&["Grass Energy", "Enriching Energy", "Energy Retrieval"])
    );
}
