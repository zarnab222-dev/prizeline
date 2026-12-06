//! Card behavior tests for the `dark_psychic_techs` card family (printings span several sets).

use crate::traits::TRAIT_HIDE_N_SNEAK;
use crate::{PrintingAlias, StandardCardEntry, alias};
use crate::{
    PrintingId, compile_standard_card_pool, resolve_printing,
    worlds_2026::{card_def_id, render_card_text},
};
use prizeline_core::PassiveEffect;
use prizeline_core::{
    Action, CardDefId, FormatConfig, MatchSpec, MatchState, Phase, PlayerView, PublicEvent,
    RngDomain, Seat, deterministic_shuffle,
};
use prizeline_dsl::{render_program_text, verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("PBL", "39"),
    ("CRI", "80"),
    ("TEF", "147"),
    ("JTG", "97"),
    ("ASC", "155"),
    ("JTG", "152"),
    ("MEG", "88"),
    ("TEF", "157"),
    ("SSP", "185"),
    ("DRI", "164"),
    ("JTG", "146"),
    ("PFL", "94"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

/// Reprint aliases this suite covers.
const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("MEP", "84", "PBL", "39"),
    alias("PBL", "91", "PBL", "39"),
    alias("CRI", "111", "CRI", "80"),
    alias("TEF", "200", "TEF", "147"),
    alias("PRE", "107", "TEF", "147"),
    alias("SVP", "189", "JTG", "97"),
    alias("ASC", "136", "JTG", "97"),
    alias("MEP", "31", "ASC", "155"),
    alias("PRE", "119", "TEF", "157"),
    alias("POR", "108", "DRI", "164"),
    alias("JTG", "179", "JTG", "146"),
    alias("POR", "117", "PFL", "94"),
];

fn id(name: &str) -> CardDefId {
    card_def_id(name).unwrap()
}

#[test]
fn every_printing_verifies_renders_and_enters_a_standard_match() {
    let pool = compile_standard_card_pool().unwrap();
    let basics = [id("Dhelmise"); 60];
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &basics,
        &basics,
    )
    .unwrap();
    for entry in entries() {
        let printing = PrintingId::new(entry.canonical_set, entry.canonical_number);
        let idx = resolve_printing(&printing).unwrap();
        let def = spec.def(CardDefId(idx as u16));
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        assert!(entry.provenance.ruling.source.contains(&format!(
            "{}/{}",
            printing.set_code, printing.collector_number
        )));
        let text = render_card_text(entry, def, spec.programs());
        assert_eq!(text, pool.card_text[idx]);
        assert!(
            !text.contains("No effect.") && !text.trim().is_empty(),
            "{printing:?}"
        );
        assert!(entries().iter().all(|e| !text.contains(e.canonical_name)));
        let programs = def
            .attacks
            .iter()
            .flatten()
            .map(|a| a.program.unwrap())
            .chain(def.stadium_ability.map(|a| a.program.unwrap()))
            .chain(def.trainer_program);
        assert!(programs.clone().count() > 0 || def.passive != PassiveEffect::None);
        for pid in programs {
            verify_program(spec.program(pid)).unwrap();
            assert!(!render_program_text(spec.program(pid)).trim().is_empty());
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
}

struct Game {
    spec: MatchSpec,
    state: MatchState,
}

impl Game {
    // Script the post-shuffle order while exercising real setup, action legality and the VM.
    // P0 has the named opening hand and starts turn two with the given cards atop its deck.
    fn new(hand: &[&str], top: &[&str], opponent_bench: bool) -> Self {
        assert!(!hand.is_empty() && hand.len() <= 7 && top.len() <= 46);
        let energy = id("Psychic Energy");
        let mut friendly = [energy; 60];
        for (dest, name) in friendly.iter_mut().zip(hand) {
            *dest = id(name);
        }
        for (dest, name) in friendly[14..].iter_mut().zip(top) {
            *dest = id(name);
        }
        let mut opposing = [energy; 60];
        opposing[0] = id("N's Zekrom");
        opposing[1] = id("Dhelmise");

        let mut counter = 0;
        let [p0, p1] = [friendly, opposing].map(|desired| {
            let mut order: [usize; 60] = std::array::from_fn(|i| i);
            deterministic_shuffle(&mut order, 17, 0, RngDomain::SetupShuffle, &mut counter);
            let mut deck = [energy; 60];
            for (i, card) in order.into_iter().zip(desired) {
                deck[i] = card;
            }
            deck
        });
        let pool = compile_standard_card_pool().unwrap();
        let spec = MatchSpec::with_predicates(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            pool.predicates,
            &p0,
            &p1,
        )
        .unwrap();
        let state = MatchState::new_initial(&spec, 17, 0, Seat::P1);
        let mut game = Self { spec, state };
        game.state.advance(&game.spec);
        game.chance();
        game.act(Action::SetupPlaceActive {
            def_id: id("N's Zekrom"),
        });
        if opponent_bench {
            game.act(Action::SetupPlaceBench {
                def_id: id("Dhelmise"),
            });
        }
        game.act(Action::Done);
        game.act(Action::SetupPlaceActive {
            def_id: id(hand[0]),
        });
        game.act(Action::Done);
        game.act(Action::EndTurn);
        game
    }

    fn view(&self) -> PlayerView {
        self.state.player_view(&self.spec, Seat::P0)
    }
    fn legal(&self, action: Action) -> bool {
        self.state.legal_actions(&self.spec).contains(&action)
    }
    fn act(&mut self, action: Action) {
        self.state
            .apply_action(&self.spec, action)
            .unwrap_or_else(|err| panic!("{action:?}: {err:?}"));
        self.state.verify_invariants().unwrap();
    }
    fn chance(&mut self) {
        assert_eq!(self.state.phase(), Phase::AwaitChance);
        self.state.apply_chance(&self.spec, 0).unwrap();
        self.state.verify_invariants().unwrap();
    }
    fn play(&mut self, name: &str) {
        self.act(Action::PlayTrainer { def_id: id(name) });
    }
    fn pick(&mut self, name: &str) {
        self.act(Action::ChooseCardDef { def_id: id(name) });
    }
    fn bench(&mut self, name: &str) {
        self.act(Action::PlayBasicToBench { def_id: id(name) });
    }
}

#[test]
fn prime_catcher_requires_only_the_opposing_bench_and_switches_in_order() {
    let hand = ["N's Zorua", "Prime Catcher", "Yveltal"];
    let mut g = Game::new(&hand, &[], true);
    let mut alone = g.state.snapshot();
    let play = Action::PlayTrainer {
        def_id: id("Prime Catcher"),
    };
    let promote_opp = Action::ChooseSlot { slot: 10 };
    alone.apply_action(&g.spec, play).unwrap();
    alone.apply_action(&g.spec, promote_opp).unwrap();
    assert_eq!(alone.phase(), Phase::Main);
    g.bench("Yveltal");
    g.act(play);
    assert_eq!(g.view().legal_actions, [promote_opp]);
    g.act(promote_opp);
    assert_eq!(
        g.view().board[9].as_ref().unwrap().root_def,
        Some(id("Dhelmise"))
    );
    g.act(Action::ChooseSlot { slot: 1 });
    assert_eq!(
        g.view().board[0].as_ref().unwrap().root_def,
        Some(id("Yveltal"))
    );
    assert!(!Game::new(&hand, &[], false).legal(play));
    assert!(g.spec.def(id("Prime Catcher")).is_ace_spec);
}

#[test]
fn trolley_offers_only_basics_and_stops_at_bench_capacity() {
    let mut g = Game::new(
        &["Dhelmise", "Precious Trolley", "Precious Trolley"],
        &[
            "N's Zorua",
            "N's Zorua",
            "Yveltal",
            "N's Zekrom",
            "Dhelmise",
            "N's Zorua",
            "Drakloak",
        ],
        false,
    );
    assert!(g.spec.def(id("Precious Trolley")).is_ace_spec);
    g.play("Precious Trolley");
    assert!(g.legal(Action::Done));
    assert!(!g.legal(Action::ChooseCardDef {
        def_id: id("Drakloak")
    }));
    for name in [
        "N's Zorua",
        "N's Zorua",
        "Yveltal",
        "N's Zekrom",
        "Dhelmise",
    ] {
        g.pick(name);
    }
    g.chance();
    assert_eq!(g.view().board[1..=5].iter().flatten().count(), 5);
    assert!(!g.legal(Action::PlayTrainer {
        def_id: id("Precious Trolley")
    }));
}

#[test]
fn guidance_keeps_two_private_choices_and_discards_the_other_four() {
    let mut g = Game::new(
        &["Dhelmise", "Explorer's Guidance"],
        &[
            "Yveltal",
            "Psychic Energy",
            "N's Zorua",
            "Darkness Energy",
            "Fire Energy",
            "Wondrous Patch",
            "N's Zekrom",
        ],
        false,
    );
    g.play("Explorer's Guidance");
    assert_eq!(g.view().own_revealed.len(), 6);
    assert!(!g.legal(Action::ChooseCardDef {
        def_id: id("N's Zekrom")
    }));
    g.pick("Wondrous Patch");
    assert!(!g.legal(Action::Done));
    g.pick("N's Zorua");
    let v = g.view();
    for name in ["N's Zorua", "Wondrous Patch"] {
        assert!(v.own_hand.contains(&id(name)));
    }
    for name in [
        "Yveltal",
        "Psychic Energy",
        "Darkness Energy",
        "Fire Energy",
    ] {
        assert!(v.own_discard.contains(&id(name)));
    }
    assert_eq!(v.own_discard.len(), 5); // includes the played Supporter
    assert_eq!(v.own_deck_len, 40);
    assert!(v.public_events.is_empty());
}

#[test]
fn scouting_modes_have_disjoint_targets_and_a_shared_shuffle() {
    for (mode, chosen, forbidden) in [(0, "Yveltal", "Drakloak"), (1, "Drakloak", "Yveltal")] {
        let mut g = Game::new(
            &["Dhelmise", "Brock's Scouting"],
            &["Drakloak", "Yveltal", "N's Zorua"],
            false,
        );
        g.play("Brock's Scouting");
        g.act(Action::ChooseCount { count: mode });
        assert!(g.legal(Action::Done));
        assert!(!g.legal(Action::ChooseCardDef {
            def_id: id(forbidden)
        }));
        g.pick(chosen);
        if mode == 0 {
            g.pick("N's Zorua");
        }
        g.chance();
        let v = g.view();
        assert!(v.own_hand.contains(&id(chosen)));
        assert!(v.public_events.contains(&PublicEvent::SearchReveal {
            seat: Seat::P0,
            def_id: id(chosen)
        }));
        assert_eq!(v.own_deck_len, if mode == 0 { 44 } else { 45 });
    }
}

#[test]
fn prism_tower_pays_twice_and_patch_attaches_only_to_a_psychic_bench() {
    let mut g = Game::new(
        &[
            "Dhelmise",
            "Prism Tower",
            "Wondrous Patch",
            "Dhelmise",
            "Yveltal",
            "Fire Energy",
            "Psychic Energy",
        ],
        &[],
        false,
    );
    let patch = Action::PlayTrainer {
        def_id: id("Wondrous Patch"),
    };
    g.bench("Yveltal");
    g.play("Prism Tower");
    g.act(Action::USE_STADIUM_ABILITY);
    g.pick("Psychic Energy");
    assert!(!g.legal(Action::Done));
    g.pick("Fire Energy");
    assert!(!g.legal(Action::USE_STADIUM_ABILITY));
    assert!(!g.legal(patch));
    g.bench("Dhelmise");
    g.act(patch);
    assert_eq!(
        g.view().legal_actions,
        [Action::ChooseCardDef {
            def_id: id("Psychic Energy")
        }]
    );
    g.pick("Psychic Energy");
    assert_eq!(g.view().legal_actions, [Action::ChooseSlot { slot: 2 }]);
    g.act(Action::ChooseSlot { slot: 2 });
    assert_eq!(
        g.view().board[2].as_ref().unwrap().attached_energy,
        [id("Psychic Energy")]
    );
    assert_eq!(g.view().own_discard.len(), 2);
}

#[test]
fn recycler_requires_an_energy_and_returns_at_most_five() {
    let mut g = Game::new(
        &[
            "Dhelmise",
            "Energy Recycler",
            "Explorer's Guidance",
            "Prism Tower",
        ],
        &[],
        false,
    );
    let play = Action::PlayTrainer {
        def_id: id("Energy Recycler"),
    };
    assert!(!g.legal(play));
    g.play("Prism Tower");
    g.act(Action::USE_STADIUM_ABILITY);
    g.pick("Psychic Energy");
    g.pick("Psychic Energy");
    g.play("Explorer's Guidance");
    g.pick("Psychic Energy");
    g.pick("Psychic Energy");
    let before = g.view().own_deck_len;
    g.act(play);
    assert!(!g.legal(Action::Done));
    g.pick("Psychic Energy");
    assert!(g.legal(Action::Done));
    for _ in 1..5 {
        g.pick("Psychic Energy");
    }
    g.chance();
    assert_eq!(g.view().own_deck_len, before + 5);
    assert_eq!(
        g.view()
            .own_discard
            .iter()
            .filter(|&&d| d == id("Psychic Energy"))
            .count(),
        1
    );
}

#[test]
fn castle_grants_free_retreat_to_affiliated_creatures_on_both_sides() {
    let mut g = Game::new(&["N's Zorua", "N's Castle", "Dhelmise"], &[], true);
    g.bench("Dhelmise");
    let retreat = Action::Retreat { bench_slot: 1 };
    assert!(!g.legal(retreat));
    g.play("N's Castle");
    assert!(g.legal(retreat));
    g.act(retreat);
    g.act(Action::EndTurn);
    assert!(g.legal(Action::Retreat { bench_slot: 10 }));
    g.act(Action::EndTurn);
    assert!(!g.legal(retreat));
}

#[test]
fn anchor_counts_only_tagged_discards_and_applies_one_damage_packet() {
    for (fourth, damage) in [("Fire Energy", 30), ("Yveltal", 170)] {
        let mut g = Game::new(
            &["Dhelmise", "Explorer's Guidance", "Psychic Energy"],
            &[
                "Psychic Energy",
                "Psychic Energy",
                "Yveltal",
                "Yveltal",
                "Yveltal",
                fourth,
            ],
            false,
        );
        // Synthetic stand-ins for unavailable tagged printings and a defender that survives either hit.
        g.spec.card_defs[id("Yveltal").0 as usize].trait_mask = TRAIT_HIDE_N_SNEAK;
        g.spec.card_defs[id("N's Zekrom").0 as usize].hp = 200;
        g.play("Explorer's Guidance");
        g.pick("Psychic Energy");
        g.pick("Psychic Energy");
        g.act(Action::AttachEnergy {
            def_id: id("Psychic Energy"),
            slot: 0,
        });
        g.act(Action::Attack { attack_idx: 0 });
        assert_eq!(g.view().board[9].as_ref().unwrap().damage, damage);
    }
}

#[test]
fn clutch_prevents_an_otherwise_free_retreat_for_one_opposing_turn() {
    let mut g = Game::new(&["Yveltal", "Darkness Energy", "N's Castle"], &[], true);
    g.play("N's Castle");
    g.act(Action::AttachEnergy {
        def_id: id("Darkness Energy"),
        slot: 0,
    });
    g.act(Action::Attack { attack_idx: 0 });
    let retreat = Action::Retreat { bench_slot: 10 };
    assert!(!g.legal(retreat));
    assert_eq!(g.view().board[9].as_ref().unwrap().damage, 20);
    g.act(Action::EndTurn);
    g.act(Action::EndTurn);
    assert!(g.legal(retreat));
}
