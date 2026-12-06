//! Card behavior tests for the `special_energy_and_checkup_m7b` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::test_harness::*;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, all_standard_cards, compile_standard_card_pool, parse_and_validate_standard_deck,
    resolve_printing,
    worlds_2026::{render_card_text, resolved_deck_def_ids},
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    Action, COND_CONFUSED, COND_POISONED, CardDefId, EnergyKind as CoreEnergyKind, FormatConfig,
    MatchSpec, Phase, Seat, SettledBoardSlot, Supertype, TrainerKind as CoreTrainerKind,
};
use prizeline_core::{Element, EnergyCost, PassiveEffect};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("CRI", "84"),
    ("PBL", "84"),
    ("CRI", "85"),
    ("PBL", "83"),
    ("ASC", "216"),
    ("TWM", "166"),
    ("TWM", "53"),
    ("WHT", "80"),
    ("TEF", "154"),
    ("SSP", "169"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("DLR", "132", "CRI", "84"),
    alias("BLK", "86", "ASC", "216"),
    alias("TWM", "174", "TWM", "53"),
    alias("SVP", "117", "TWM", "53"),
    alias("PBL", "104", "WHT", "80"),
    alias("PRE", "117", "TEF", "154"),
    alias("SSP", "249", "SSP", "169"),
    alias("ASC", "186", "SSP", "169"),
    alias("ASC", "259", "SSP", "169"),
];

struct Setup<'a> {
    hand: &'a [&'a str],
    /// Prize cards remaining per seat.
    prizes: [usize; 2],
}

impl Default for Setup<'_> {
    fn default() -> Self {
        Self {
            hand: &[],
            prizes: [6, 6],
        }
    }
}

fn new_game(board: &Board<'_>) -> Game {
    new_game_with(board, &Setup::default())
}

/// Settled turn-3 Main phase for P0; decks are padded with Psychic Energy.
fn new_game_with(board: &Board<'_>, setup: &Setup<'_>) -> Game {
    let mut pos = Position::on(*board);
    pos.run_seed = 23;
    pos.hand[0] = cards(setup.hand);
    pos.prizes = setup.prizes.map(|n| vec![pos.filler; n]);
    pos.game()
}

fn retreat(game: &Game, slot: usize) -> u8 {
    game.state.effective_retreat_cost(&game.spec, slot)
}

#[test]
fn every_printing_is_verified_compiles_renders_and_resolves_aliases() {
    let pool = compile_standard_card_pool().unwrap();
    let rellors = [id("Rellor"); 60];
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs.clone(),
        pool.programs.clone(),
        pool.predicates.clone(),
        &rellors,
        &rellors,
    )
    .unwrap();
    assert_eq!(entries().len(), 10);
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
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap();
        assert_eq!(
            id(entry.canonical_name).0 as usize,
            idx,
            "{}",
            entry.canonical_name
        );
        let def = spec.def(CardDefId(idx as u16));
        let text = render_card_text(entry, def, spec.programs());
        assert_eq!(text, pool.card_text[idx]);
        assert!(
            !text.trim().is_empty() && !text.contains("No effect."),
            "{text}"
        );
        for atk in def.attacks.iter().flatten() {
            let program = spec.program(atk.program.unwrap());
            verify_program(program).unwrap();
            assert!(!render_program_text(program).trim().is_empty());
        }
    }
    for a in PRINTING_ALIASES {
        let canonical =
            resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number)).unwrap();
        assert_eq!(
            resolve_printing(&PrintingId::new(a.set, a.number)),
            Some(canonical)
        );
    }
    let deck = parse_and_validate_standard_deck(
        "4 Snorunt ASC 46\n2 Froslass TWM 53\n1 Froslass TWM 174\n1 Froslass SVP 117\n\
         2 Bubbly Water Energy CRI 84\n2 Bubbly Water Energy DLR 132\n\
         2 Prism Energy ASC 216\n2 Prism Energy BLK 86\n4 Boomerang Energy TWM 166\n\
         1 Counter Gain SSP 169\n1 Counter Gain SSP 249\n1 Counter Gain ASC 186\n1 Counter Gain ASC 259\n\
         2 Brave Bangle WHT 80\n2 Brave Bangle PBL 104\n1 Maximum Belt PRE 117\n\
         4 Voltaic Lightning Energy PBL 84\n4 Magnetic Metal Energy CRI 85\n\
         4 Shadowy Darkness Energy PBL 83\n19 Water Energy SVE 3",
    )
    .unwrap();
    let deck = resolved_deck_def_ids(&deck);
    assert!(deck[4..8].iter().all(|&d| d == id("Froslass")));
    assert!(deck[8..12].iter().all(|&d| d == id("Bubbly Water Energy")));
    assert!(deck[12..16].iter().all(|&d| d == id("Prism Energy")));
    assert!(deck[20..24].iter().all(|&d| d == id("Counter Gain")));
    assert!(deck[24..28].iter().all(|&d| d == id("Brave Bangle")));
    assert_eq!(deck[28], id("Maximum Belt"));
}

#[test]
fn maximum_belt_is_the_only_ace_spec_and_counts_against_the_limit() {
    let deck = |belts: &str| {
        parse_and_validate_standard_deck(&format!(
            "4 Snorunt ASC 46\n{belts}\n54 Water Energy SVE 3"
        ))
    };
    assert!(deck("1 Maximum Belt TEF 154\n1 Brave Bangle WHT 80").is_ok());
    assert_eq!(
        deck("1 Maximum Belt TEF 154\n1 Maximum Belt PRE 117"),
        Err(crate::DecklistError::TooManyAceSpecs { count: 2 })
    );
}

#[test]
fn compiled_faces_match_the_printings() {
    let pool = compile_standard_card_pool().unwrap();
    let def = |name: &str| pool.card_defs[id(name).0 as usize];
    for (name, element, provision) in [
        (
            "Bubbly Water Energy",
            Element::Water,
            EnergyProvision::ElementConditionShield(Element::Water),
        ),
        (
            "Voltaic Lightning Energy",
            Element::Lightning,
            EnergyProvision::ElementActiveDamageBonus {
                element: Element::Lightning,
                amount: 20,
            },
        ),
        (
            "Magnetic Metal Energy",
            Element::Metal,
            EnergyProvision::ElementFreeRetreat(Element::Metal),
        ),
        (
            "Shadowy Darkness Energy",
            Element::Darkness,
            EnergyProvision::ElementBenchDamageShield(Element::Darkness),
        ),
        (
            "Prism Energy",
            Element::Colorless,
            EnergyProvision::BasicHostAnyElement,
        ),
        (
            "Boomerang Energy",
            Element::Colorless,
            EnergyProvision::ReturnAfterHostAttackDiscard,
        ),
    ] {
        let d = def(name);
        assert_eq!(d.supertype, Supertype::Energy, "{name}");
        assert_eq!(d.energy_kind, Some(CoreEnergyKind::Special), "{name}");
        assert_eq!(d.element, element, "{name}");
        assert_eq!(d.energy_provision, provision, "{name}");
        assert_eq!(d.energy_amount, 1, "{name}");
    }
    for name in ["Brave Bangle", "Maximum Belt", "Counter Gain"] {
        let d = def(name);
        assert_eq!(d.trainer_kind, Some(CoreTrainerKind::Tool), "{name}");
        assert_eq!(d.is_ace_spec, name == "Maximum Belt", "{name}");
        assert!(d.trainer_program.is_none(), "{name}");
    }
    let froslass = def("Froslass");
    assert_eq!(froslass.stage, Some(prizeline_core::Stage::Stage1));
    assert_eq!(
        froslass.evolves_from_species,
        Some(def("Snorunt").species_id)
    );
    assert_eq!((froslass.hp, froslass.element), (90, Element::Water));
    assert_eq!(
        (froslass.weakness, froslass.resistance),
        (Some(Element::Metal), None)
    );
    assert_eq!(froslass.retreat_cost, 1);
    assert_eq!(
        froslass.passive,
        PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 }
    );
    let atk = froslass.attacks[0].unwrap();
    assert_eq!(
        (atk.cost, atk.base_damage),
        (EnergyCost::single(Element::Water, 1, 1), 60)
    );
    assert!(froslass.attacks[1].is_none() && froslass.ability.is_none());
    // Alternate Froslass printings share the canonical species and definition.
    assert_eq!(pid("TWM", "174"), id("Froslass"));
    assert_eq!(pid("SVP", "117"), id("Froslass"));
}

#[test]
fn every_rule_box_creature_in_the_pool_is_an_ex() {
    for entry in all_standard_cards().iter().filter(|e| e.has_rule_box) {
        assert!(
            entry.canonical_name.ends_with(" ex"),
            "{} has a Rule Box but is not an ex: `EX = RuleBox` is no longer exact",
            entry.canonical_name
        );
    }
}

#[test]
fn bubbly_water_cures_a_water_host_but_not_other_types() {
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        special_conditions: COND_POISONED | COND_CONFUSED,
        ..basic("Snorunt")
    };
    board[OWN_BENCH] = SettledBoardSlot {
        special_conditions: COND_POISONED,
        ..basic("Rellor")
    };
    board[OPP] = basic("Dhelmise");
    let setup = Setup {
        hand: &["Bubbly Water Energy"],
        ..Setup::default()
    };
    let mut g = new_game_with(&board, &setup);
    g.act(Action::AttachEnergy {
        def_id: id("Bubbly Water Energy"),
        slot: 0,
    });
    assert_eq!(g.slot(0).special_conditions, 0);
    // It alone pays Snorunt's [W] attack.
    assert!(g.legal(ATTACK_0));
    // Poison is gone, so Checkup places nothing on the Water Active.
    g.act(Action::EndTurn);
    assert_eq!(g.damage(0), 0);

    // A Grass host keeps its conditions.
    let mut g = new_game_with(&board, &setup);
    g.act(Action::AttachEnergy {
        def_id: id("Bubbly Water Energy"),
        slot: OWN_BENCH as u8,
    });
    assert_eq!(g.slot(OWN_BENCH).special_conditions, COND_POISONED);
}

#[test]
fn voltaic_lightning_adds_20_before_weakness_for_lightning_hosts_only() {
    let volt = [card("Voltaic Lightning Energy"), card("Lightning Energy")];
    let plain = [card("Lightning Energy"), card("Lightning Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &volt,
        ..basic("Tapu Koko ex")
    };
    board[OPP] = basic("Dhelmise");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60 + 20);

    board[0].attached_energy = &plain;
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);

    // Voltaic alone pays the Lightning requirement (it provides Lightning while attached).
    let only = [card("Voltaic Lightning Energy"), card("Psychic Energy")];
    board[0].attached_energy = &only;
    assert!(new_game(&board).legal(ATTACK_0));

    // A Grass host gains nothing even though the card is attached.
    let rellor = [card("Voltaic Lightning Energy")];
    board[0] = SettledBoardSlot {
        attached_energy: &rellor,
        ..basic("Rellor")
    };
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    // Applied before Weakness: Lightning into a Lightning-weak Active doubles 60 + 20.
    board[0] = SettledBoardSlot {
        attached_energy: &volt,
        ..basic("Tapu Koko ex")
    };
    board[OPP] = basic("Mega Skarmory ex");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), (60 + 20) * 2);
}

#[test]
fn magnetic_metal_zeroes_retreat_only_on_metal_hosts() {
    let metal = [card("Magnetic Metal Energy")];
    let mut board = empty_board();
    board[0] = basic("Beldum");
    board[OWN_BENCH] = SettledBoardSlot {
        attached_energy: &metal,
        ..basic("Rellor")
    };
    board[OPP] = basic("Dhelmise");
    let g = new_game(&board);
    assert_eq!((retreat(&g, 0), retreat(&g, OWN_BENCH)), (1, 1));

    board[0].attached_energy = &metal;
    board[OWN_BENCH].attached_energy = &[];
    let mut g = new_game(&board);
    assert_eq!(retreat(&g, 0), 0);
    g.act(Action::Retreat {
        bench_slot: OWN_BENCH as u8,
    });
    let moved = g.slot(OWN_BENCH);
    assert_eq!(moved.root_def, Some(id("Beldum")));
    assert_eq!(moved.attached_energy, [id("Magnetic Metal Energy")]);
    assert!(
        g.view().own_discard.is_empty(),
        "free retreat discards nothing"
    );
}

#[test]
fn shadowy_darkness_shields_benched_darkness_hosts_from_attack_damage() {
    let three = [card("Psychic Energy"); 3];
    let shadow = [card("Shadowy Darkness Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &three,
        ..basic("Fezandipiti ex")
    };
    board[OPP] = SettledBoardSlot {
        attached_energy: &shadow,
        ..basic("Yveltal")
    };
    board[OPP_BENCH] = SettledBoardSlot {
        attached_energy: &shadow,
        ..basic("Yveltal")
    };
    board[OPP_BENCH + 1] = SettledBoardSlot {
        attached_energy: &shadow,
        ..basic("Dhelmise")
    };
    board[OPP_BENCH + 2] = basic("Yveltal");
    for (target, expected) in [
        (OPP_BENCH, Some(0)),
        (OPP_BENCH + 1, Some(100)),
        (OPP_BENCH + 2, Some(100)),
        (OPP, Some(100)),
    ] {
        let mut g = new_game(&board);
        g.act(ATTACK_0);
        g.act(Action::ChooseSlot { slot: target as u8 });
        assert_eq!(
            g.view().board[target].as_ref().map(|s| s.damage),
            expected,
            "target slot {target}"
        );
    }
}

#[test]
fn prism_energy_is_any_type_on_basics_and_colorless_on_evolutions() {
    let prism = [card("Prism Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &prism,
        ..basic("Ethan's Cyndaquil")
    };
    board[OPP] = basic("Dhelmise");
    assert!(
        new_game(&board).legal(ATTACK_0),
        "Prism pays [R] on a Basic"
    );

    // Froslass needs [W][C]: Prism counts only as Colorless on a Stage 1.
    let snorunt = [card("Snorunt")];
    let two_prism = [card("Prism Energy"); 2];
    let water_prism = [card("Water Energy"), card("Prism Energy")];
    board[0] = SettledBoardSlot {
        under_evolutions: &snorunt,
        attached_energy: &two_prism,
        ..basic("Froslass")
    };
    assert!(!new_game(&board).legal(ATTACK_0));
    board[0].attached_energy = &water_prism;
    let mut g = new_game(&board);
    assert!(g.legal(ATTACK_0));
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn boomerang_energy_returns_only_after_its_hosts_own_attack_discard() {
    let energy = [card("Fire Energy"), card("Boomerang Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &energy,
        ..basic("Ethan's Cyndaquil")
    };
    board[OPP] = basic("Dhelmise");

    // Discarding Boomerang through the attack's own effect: it comes straight back.
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert!(g.legal(choose("Boomerang Energy")) && g.legal(choose("Fire Energy")));
    g.act(choose("Boomerang Energy"));
    let v = g.view();
    assert_eq!(v.active_seat, Seat::P1);
    assert!(v.own_discard.is_empty());
    let mut attached = g.slot(0).attached_energy;
    attached.sort();
    let mut expected = vec![id("Fire Energy"), id("Boomerang Energy")];
    expected.sort();
    assert_eq!(attached, expected);
    assert_eq!(g.damage(OPP), 30);

    // Discarding the other card leaves Boomerang attached and the Fire Energy discarded.
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    g.act(choose("Fire Energy"));
    assert_eq!(g.view().own_discard, [id("Fire Energy")]);
    assert_eq!(g.slot(0).attached_energy, [id("Boomerang Energy")]);

    // Paying a Retreat Cost is not an attack effect: Boomerang stays in the discard.
    let boomerang = [card("Boomerang Energy")];
    board[0] = SettledBoardSlot {
        attached_energy: &boomerang,
        ..basic("Snorunt")
    };
    board[OWN_BENCH] = basic("Rellor");
    let mut g = new_game(&board);
    g.act(Action::Retreat {
        bench_slot: OWN_BENCH as u8,
    });
    if g.view().phase == Phase::AwaitPrompt {
        g.act(choose("Boomerang Energy"));
    }
    assert_eq!(g.view().own_discard, [id("Boomerang Energy")]);
    assert!(g.slot(OWN_BENCH).attached_energy.is_empty());
}

#[test]
fn froslass_checkup_counters_hit_every_ability_holder_except_froslass() {
    let snorunt = [card("Snorunt")];
    let froslass = SettledBoardSlot {
        under_evolutions: &snorunt,
        ..basic("Froslass")
    };
    let mut board = empty_board();
    board[0] = froslass;
    board[OWN_BENCH] = basic("Munkidori"); // activated Ability
    board[OWN_BENCH + 1] = basic("Psyduck"); // passive Ability
    board[OWN_BENCH + 2] = basic("Rellor"); // no Ability
    board[OPP] = basic("Fezandipiti ex"); // activated Ability, opposing Active
    board[OPP_BENCH] = SettledBoardSlot {
        root: Some((pid("MEG", "54"), 0)),
        turn_entered: 1,
        ..SettledBoardSlot::default()
    }; // Abra (MEG/54): no Ability
    board[OPP_BENCH + 1] = SettledBoardSlot {
        root: Some((pid("TWM", "80"), 0)),
        turn_entered: 1,
        ..SettledBoardSlot::default()
    }; // Abra (TWM/80): has an Ability
    board[OPP_BENCH + 2] = basic("Snorunt");

    let expect = |g: &Game, per: u16| {
        assert_eq!(g.damage(0), 0, "Froslass never counts itself");
        assert_eq!(g.damage(OWN_BENCH), 10 * per);
        assert_eq!(g.damage(OWN_BENCH + 1), 10 * per);
        assert_eq!(g.damage(OWN_BENCH + 2), 0);
        assert_eq!(g.damage(OPP), 10 * per);
        assert_eq!(g.damage(OPP_BENCH), 0);
        assert_eq!(g.damage(OPP_BENCH + 1), 10 * per);
        assert_eq!(g.damage(OPP_BENCH + 2), 0);
    };
    let mut g = new_game(&board);
    g.act(Action::EndTurn);
    expect(&g, 1);

    // A second Froslass adds its own counter; neither Froslass is hit by the other.
    board[OWN_BENCH + 3] = froslass;
    let mut g = new_game(&board);
    g.act(Action::EndTurn);
    expect(&g, 2);
    assert_eq!(g.damage(OWN_BENCH + 3), 0);
}

#[test]
fn froslass_attack_needs_water_plus_one_and_hits_for_60() {
    let snorunt = [card("Snorunt")];
    let water = [card("Water Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        under_evolutions: &snorunt,
        attached_energy: &water,
        ..basic("Froslass")
    };
    board[OPP] = basic("Dhelmise");
    assert!(!new_game(&board).legal(ATTACK_0));
    let two = [card("Water Energy"), card("Psychic Energy")];
    board[0].attached_energy = &two;
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn brave_bangle_boosts_non_rule_box_hosts_against_an_ex_only() {
    let bangle = [card("Brave Bangle")];
    let one = [card("Psychic Energy")];
    let two = [card("Lightning Energy"); 2];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &one,
        attached_tools: &bangle,
        ..basic("Rellor")
    };
    board[OPP] = basic("Mega Kangaskhan ex");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30 + 30);

    // Not an ex: no bonus.
    board[OPP] = basic("Dhelmise");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    // A Rule Box host gains nothing even against an ex.
    board[0] = SettledBoardSlot {
        attached_energy: &two,
        attached_tools: &bangle,
        ..basic("Tapu Koko ex")
    };
    board[OPP] = basic("Mega Kangaskhan ex");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}

#[test]
fn maximum_belt_boosts_any_host_against_an_ex_only() {
    let belt = [card("Maximum Belt")];
    let one = [card("Psychic Energy")];
    let two = [card("Lightning Energy"); 2];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        attached_energy: &one,
        attached_tools: &belt,
        ..basic("Rellor")
    };
    board[OPP] = basic("Mega Kangaskhan ex");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30 + 50);

    board[OPP] = basic("Dhelmise");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 30);

    board[0] = SettledBoardSlot {
        attached_energy: &two,
        attached_tools: &belt,
        ..basic("Tapu Koko ex")
    };
    board[OPP] = basic("Mega Kangaskhan ex");
    let mut g = new_game(&board);
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60 + 50);
}

#[test]
fn counter_gain_discounts_one_colorless_only_while_behind_on_prizes_taken() {
    let snorunt = [card("Snorunt")];
    let gain = [card("Counter Gain")];
    let water = [card("Water Energy")];
    let mut board = empty_board();
    board[0] = SettledBoardSlot {
        under_evolutions: &snorunt,
        attached_energy: &water,
        attached_tools: &gain,
        ..basic("Froslass")
    };
    board[OPP] = basic("Dhelmise");
    for (prizes, legal) in [
        ([6, 6], false),
        ([6, 5], true),
        ([4, 5], false),
        ([2, 1], true),
    ] {
        let g = new_game_with(
            &board,
            &Setup {
                prizes,
                ..Setup::default()
            },
        );
        assert_eq!(g.legal(ATTACK_0), legal, "prizes left {prizes:?}");
    }

    // The typed [W] requirement is never discounted.
    board[0].attached_energy = &[];
    let g = new_game_with(
        &board,
        &Setup {
            prizes: [6, 1],
            ..Setup::default()
        },
    );
    assert!(!g.legal(ATTACK_0));
    let cost = g
        .state
        .effective_attack_cost(&g.spec, 0, EnergyCost::single(Element::Water, 1, 1));
    assert_eq!(cost, EnergyCost::single(Element::Water, 1, 0));

    // Attacking with the discount still deals the printed 60.
    board[0].attached_energy = &water;
    let mut g = new_game_with(
        &board,
        &Setup {
            prizes: [6, 5],
            ..Setup::default()
        },
    );
    g.act(ATTACK_0);
    assert_eq!(g.damage(OPP), 60);
}
