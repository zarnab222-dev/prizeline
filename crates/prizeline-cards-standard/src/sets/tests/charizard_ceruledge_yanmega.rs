//! Card behavior tests for the `charizard_ceruledge_yanmega` card family (printings span several sets).

use crate::CardVerificationStatus;
use crate::StandardCardEntry;
use crate::compile_standard_card_pool;
use crate::test_harness::*;
use crate::traits::{TRAIT_MEGA, TRAIT_TERA};
use prizeline_core::{
    Action, CardDefId, ChanceSpec, Phase, PublicEvent, Seat, SettledBoardSlot, StepOutcome,
};
use prizeline_core::{Element, EnergyCost, PassiveEffect, TriggerKind};
use prizeline_dsl::{verify_program, verify_ruling_ref};

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("ASC", "20"),
    ("PFL", "12"),
    ("PFL", "89"),
    ("SSP", "32"),
    ("PBL", "11"),
    ("PFL", "11"),
    ("PFL", "13"),
    ("ASC", "22"),
    ("PFL", "18"),
    ("SSP", "36"),
    ("TWM", "145"),
    ("DRI", "2"),
    ("DRI", "3"),
    ("MEG", "26"),
    ("MEG", "27"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

const M7B_PRINTINGS: [(&str, &str); 8] = [
    ("PFL", "11"),
    ("PFL", "13"),
    ("ASC", "22"),
    ("PFL", "18"),
    ("SSP", "36"),
    ("TWM", "145"),
    ("DRI", "2"),
    ("DRI", "3"),
];

fn tagged(defs: &[CardDefId]) -> Vec<Card> {
    defs.iter().map(|&def| (def, 0)).collect()
}

#[test]
fn standard_pool_verifies_and_renders_each_printing() {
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
        let program = def
            .trainer_program
            .or_else(|| def.attacks[0]?.program)
            .unwrap();
        verify_program(&pool.programs[program.0 as usize]).unwrap();
        let text = &pool.card_text[idx];
        match (entry.canonical_set, entry.canonical_number) {
            ("PFL", "89") => {
                for fragment in [
                    "Supporter",
                    "up to 7 Basic Fire Energy",
                    "reveal",
                    "hand",
                    "Shuffle",
                ] {
                    assert!(text.contains(fragment), "{text}");
                }
            }
            id if M7B_PRINTINGS.contains(&id) => {}
            id => {
                let (stage, hp, retreat, damage, coin) = match id {
                    ("ASC", "20") => ("Basic", 80, 1, 30, false),
                    ("PFL", "12") => ("Stage 1", 110, 2, 40, false),
                    ("SSP", "32") => ("Basic", 70, 1, 20, false),
                    ("PBL", "11") => ("Basic", 80, 2, 40, true),
                    ("MEG", "26") => ("Basic", 70, 1, 30, true),
                    ("MEG", "27") => ("Stage 1", 100, 1, 40, false),
                    _ => panic!("unexpected printing {id:?}"),
                };
                assert!(
                    text.contains(&format!("{stage} Fire creature, {hp} HP.")),
                    "{text}"
                );
                assert!(
                    text.contains(&format!(
                        "Weakness: Water. Resistance: none. Retreat Cost: {retreat}."
                    )),
                    "{text}"
                );
                assert!(text.contains(&format!("Deal {damage} damage")), "{text}");
                assert_eq!(text.contains("If heads"), coin, "{text}");
            }
        }
    }
    let ssp = &pool.card_defs[pid("SSP", "32").0 as usize];
    let pbl = &pool.card_defs[pid("PBL", "11").0 as usize];
    assert_ne!(ssp.id, pbl.id);
    assert_eq!(ssp.species_id, pbl.species_id);
}

/// Turn-3 P0 Main against a bare Latias ex with explicit play and hidden zones. Spare
/// cards are in discard so the requested deck can also model an empty or no-hit search.
fn new_game(
    active: CardDefId,
    energy: &[CardDefId],
    hand: &[CardDefId],
    deck: &[CardDefId],
) -> Game {
    let attached = tagged(energy);
    let mut board = empty_board();
    board[0] = slot_card((active, 0), &attached);
    board[OPP] = basic("Latias ex");
    let mut pos = Position::on(board);
    pos.run_seed = 1;
    pos.pad = Pad::Discard;
    pos.hand[0] = tagged(hand);
    pos.deck = [tagged(deck), vec![pos.filler; 53]];
    pos.game()
}

#[test]
fn charmander_and_charmeleon_have_distinct_costs_and_can_evolve_in_play() {
    let basic = pid("ASC", "20");
    let evolution = pid("PFL", "12");
    let fire = id("Fire Energy");
    let psychic = id("Psychic Energy");
    let mut game = new_game(basic, &[fire], &[evolution], &[]);
    assert!(!game.view().legal_actions.contains(&ATTACK_0));
    game.act(Action::Evolve {
        def_id: evolution,
        slot: 0,
    });
    assert_eq!(
        game.view().board[0].as_ref().unwrap().under_evolutions,
        [basic]
    );
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 40);

    let mut game = new_game(basic, &[fire, psychic], &[], &[]);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 30);
    let mut game = new_game(basic, &[psychic, psychic], &[evolution], &[]);
    assert!(!game.view().legal_actions.contains(&ATTACK_0));
    game.act(Action::Evolve {
        def_id: evolution,
        slot: 0,
    });
    assert!(!game.view().legal_actions.contains(&ATTACK_0));
}

#[test]
fn charcadet_printings_attack_with_different_damage_and_chance() {
    let fire = id("Fire Energy");
    let ssp = pid("SSP", "32");
    let pbl = pid("PBL", "11");
    let mut game = new_game(ssp, &[fire], &[], &[]);
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 20);
    for (coin, expected) in [(0, 0), (1, 40)] {
        let mut game = new_game(pbl, &[fire], &[], &[]);
        assert_eq!(
            game.act(ATTACK_0),
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                outcomes: 2
            }
        );
        game.chance(coin);
        assert_eq!(game.damage(OPP), expected);
    }
    for active in [ssp, pbl] {
        let game = new_game(active, &[id("Psychic Energy")], &[], &[]);
        assert!(!game.view().legal_actions.contains(&ATTACK_0));
    }
}

#[test]
fn firebreather_reveals_only_chosen_basic_fire_then_shuffles_even_when_declined() {
    let active = pid("SSP", "32");
    let supporter = pid("PFL", "89");
    let fire = id("Fire Energy");
    let play = Action::PlayTrainer { def_id: supporter };
    let choose = Action::ChooseCardDef { def_id: fire };
    let mut deck = vec![fire; 8];
    deck.extend([active, id("Psychic Energy"), id("Ignition Energy")]);
    for count in [0, 3, 7] {
        let mut game = new_game(active, &[], &[supporter, supporter], &deck);
        let mut outcome = game.act(play);
        for _ in 0..count {
            assert_eq!(game.view().legal_actions, [Action::Done, choose]);
            outcome = game.act(choose);
        }
        if count < 7 {
            outcome = game.act(Action::Done);
        }
        assert!(matches!(outcome, StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle { seat: Seat::P0, pile_len }, ..
        } if usize::from(pile_len) == deck.len() - count));
        game.chance(0);
        let view = game.view();
        assert_eq!(view.own_hand.len(), 1 + count);
        assert_eq!(
            view.own_hand.iter().filter(|&&id| id == fire).count(),
            count
        );
        assert_eq!(usize::from(view.own_deck_len), deck.len() - count);
        assert!(!view.legal_actions.contains(&play));
        let opp = game.state.player_view(&game.spec, Seat::P1);
        assert_eq!(
            opp.public_events,
            vec![
                PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id: fire
                };
                count
            ]
        );
    }
}

#[test]
fn firebreather_needs_a_nonempty_deck_but_no_public_guarantee_of_a_hit() {
    let supporter = pid("PFL", "89");
    let active = pid("SSP", "32");
    let play = Action::PlayTrainer { def_id: supporter };
    let game = new_game(active, &[], &[supporter], &[]);
    assert!(!game.view().legal_actions.contains(&play));
    let mut game = new_game(active, &[], &[supporter], &[active, id("Psychic Energy")]);
    game.act(play);
    assert_eq!(game.view().legal_actions, [Action::Done]);
    game.act(Action::Done);
    game.chance(0);
    assert_eq!(game.view().phase, Phase::Main);
    assert!(game.view().own_hand.is_empty());
    assert_eq!(game.view().own_deck_len, 2);
}

// --- M7b printings -------------------------------------------------------------------

/// One creature row: root, cards underneath, attached Energy.
#[derive(Clone)]
struct Row {
    root: CardDefId,
    under: Vec<CardDefId>,
    energy: Vec<CardDefId>,
}

fn row(root: CardDefId, under: &[CardDefId], energy: &[CardDefId]) -> Row {
    Row {
        root,
        under: under.to_vec(),
        energy: energy.to_vec(),
    }
}

/// Settled Main position with Bench rows for both seats. Unlisted own cards are a
/// non-Energy Supporter in the discard, so discard-pile Energy counts stay exact.
struct Table {
    ours: Vec<Row>,
    theirs: Vec<Row>,
    hand: Vec<CardDefId>,
    deck: Vec<CardDefId>,
    discard: Vec<CardDefId>,
    turn: u16,
    first_seat: Seat,
}

impl Table {
    fn new(active: Row) -> Self {
        Self {
            ours: vec![active],
            theirs: vec![row(pid("ASC", "22"), &[], &[])],
            hand: Vec::new(),
            deck: Vec::new(),
            discard: Vec::new(),
            turn: 3,
            first_seat: Seat::P0,
        }
    }

    fn start(self) -> Game {
        let attached = |rows: &[Row]| {
            rows.iter()
                .map(|r| (tagged(&r.under), tagged(&r.energy)))
                .collect::<Vec<_>>()
        };
        let (ours, theirs) = (attached(&self.ours), attached(&self.theirs));
        let mut board = empty_board();
        for (base, rows, cards) in [(0, &self.ours, &ours), (OPP, &self.theirs, &theirs)] {
            for (i, (r, (under, energy))) in rows.iter().zip(cards).enumerate() {
                board[base + i] = SettledBoardSlot {
                    root: Some((r.root, 0)),
                    under_evolutions: under,
                    attached_energy: energy,
                    turn_entered: 1,
                    ..SettledBoardSlot::default()
                };
            }
        }
        let opp_filler = card("Psychic Energy");
        let mut pos = Position::on(board);
        pos.run_seed = 7;
        pos.turn = self.turn;
        pos.first_seat = self.first_seat;
        pos.pad = Pad::Discard;
        pos.filler = by_printing("PFL", "89");
        pos.opp_filler = Some(opp_filler);
        pos.prizes = [vec![pos.filler; 6], vec![opp_filler; 6]];
        pos.hand[0] = tagged(&self.hand);
        pos.deck = [tagged(&self.deck), vec![opp_filler; 20]];
        // The opposing list needs a Basic creature even when its board is all evolved.
        pos.discard = [tagged(&self.discard), vec![by_printing("ASC", "20")]];
        pos.game()
    }
}

fn slots(slots: &[usize]) -> Vec<Action> {
    slots.iter().map(|&slot| target(slot)).collect()
}

#[test]
fn m7b_printings_compile_with_printed_profiles_and_verified_programs() {
    use Element::*;
    let pool = compile_standard_card_pool().unwrap();
    let def = |set, number| &pool.card_defs[pid(set, number).0 as usize];
    let species = |name| pool.card_defs[id(name).0 as usize].species_id;
    let single = EnergyCost::single;
    type Profile = (
        (&'static str, &'static str),
        u16,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        Option<&'static str>,
        Vec<EnergyCost>,
    );
    // (printing, hp, weakness, resistance, retreat, prizes, evolves from, attack costs)
    let profiles: [Profile; 7] = [
        (
            ("PFL", "11"),
            80,
            Some(Water),
            None,
            2,
            1,
            None,
            vec![single(Fire, 1, 0)],
        ),
        (
            ("PFL", "13"),
            360,
            Some(Water),
            None,
            2,
            3,
            Some("Charmeleon"),
            vec![single(Fire, 2, 0)],
        ),
        (
            ("ASC", "22"),
            360,
            Some(Water),
            None,
            1,
            3,
            Some("Charmeleon"),
            vec![single(Fire, 2, 1)],
        ),
        (
            ("PFL", "18"),
            190,
            Some(Water),
            None,
            1,
            2,
            None,
            vec![single(Fire, 2, 1)],
        ),
        (
            ("SSP", "36"),
            270,
            Some(Water),
            None,
            2,
            2,
            Some("Charcadet"),
            vec![
                single(Fire, 1, 0),
                EnergyCost::triple(Fire, 1, Psychic, 1, Metal, 1, 0),
            ],
        ),
        (
            ("DRI", "2"),
            70,
            Some(Lightning),
            Some(Fighting),
            1,
            1,
            None,
            vec![EnergyCost::colorless(1), single(Grass, 1, 1)],
        ),
        (
            ("DRI", "3"),
            280,
            Some(Lightning),
            Some(Fighting),
            1,
            2,
            Some("Yanma"),
            vec![single(Grass, 3, 1)],
        ),
    ];
    for ((set, number), hp, weakness, resistance, retreat, prizes, base, costs) in profiles {
        let d = def(set, number);
        assert_eq!(d.hp, hp, "{set}-{number}");
        assert_eq!(
            (d.weakness, d.resistance),
            (weakness, resistance),
            "{set}-{number}"
        );
        assert_eq!(d.retreat_cost, retreat, "{set}-{number}");
        assert_eq!(d.prize_value, prizes, "{set}-{number}");
        assert_eq!(d.has_rule_box, prizes > 1, "{set}-{number}");
        assert_eq!(d.evolves_from_species, base.map(species), "{set}-{number}");
        let printed: Vec<_> = d.attacks.iter().flatten().map(|a| a.cost).collect();
        assert_eq!(printed, costs, "{set}-{number}");
        assert!(!d.allow_turn_one_first_supporter);
    }
    assert_eq!(def("PFL", "11").species_id, def("ASC", "20").species_id);
    assert_ne!(def("PFL", "11").id, def("ASC", "20").id);
    assert_eq!(
        def("PFL", "11").passive,
        PassiveEffect::ZeroRetreatIfNoEnergy
    );
    for mega in [def("PFL", "13"), def("ASC", "22")] {
        assert_eq!(mega.trait_mask, TRAIT_MEGA);
        assert!(!mega.is_tera);
    }
    let ceruledge = def("SSP", "36");
    assert!(ceruledge.is_tera && ceruledge.trait_mask == TRAIT_TERA);
    let oricorio = def("PFL", "18").ability.unwrap();
    assert!(oricorio.unlimited_per_turn && oricorio.named_group_bit.is_none());
    let buzz = def("DRI", "3").trigger.unwrap();
    assert_eq!(buzz.kind, TriggerKind::OnMoveBenchToActive);
    assert!(buzz.optional && buzz.named_group_bit.is_none());
    let carmine = def("TWM", "145");
    assert!(carmine.allow_turn_one_first_supporter);
    assert_eq!(
        carmine.trainer_kind,
        Some(prizeline_core::TrainerKind::Supporter)
    );

    for (set, number) in M7B_PRINTINGS {
        let entry = entries()
            .iter()
            .find(|e| (e.canonical_set, e.canonical_number) == (set, number))
            .unwrap();
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert_eq!(
            entry.provenance.ruling.source,
            format!("https://limitlesstcg.com/cards/{set}/{number}")
        );
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        let d = def(set, number);
        let programs = d
            .attacks
            .iter()
            .flatten()
            .filter_map(|a| a.program)
            .chain(d.ability.and_then(|a| a.program))
            .chain(d.trainer_program)
            .chain(d.trigger.map(|t| t.program))
            .collect::<Vec<_>>();
        assert!(!programs.is_empty(), "{set}-{number}");
        for program in programs {
            verify_program(&pool.programs[program.0 as usize]).unwrap();
        }
        assert!(!pool.card_text[pid(set, number).0 as usize].is_empty());
    }
}

#[test]
fn agile_charmander_retreats_free_only_without_energy_and_evolves_like_its_reprint() {
    let charmander = pid("PFL", "11");
    let fire = id("Fire Energy");
    let bench = pid("SSP", "32");
    let retreat = Action::Retreat { bench_slot: 1 };
    let with_bench = |energy: &[CardDefId]| {
        let mut table = Table::new(row(charmander, &[], energy));
        table.ours.push(row(bench, &[], &[]));
        table.start()
    };

    let mut game = with_bench(&[]);
    assert!(game.view().legal_actions.contains(&retreat));
    game.act(retreat);
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.slot(0).root_def, Some(bench));
    assert_eq!(game.slot(1).root_def, Some(charmander));
    // One attached Energy restores the printed cost of two, which one card cannot pay.
    assert!(!with_bench(&[fire]).view().legal_actions.contains(&retreat));
    assert!(
        with_bench(&[fire, fire])
            .view()
            .legal_actions
            .contains(&retreat)
    );

    let mut table = Table::new(row(charmander, &[], &[fire]));
    table.hand = vec![pid("PFL", "12")];
    let mut game = table.start();
    game.act(ATTACK_0);
    assert_eq!(game.damage(OPP), 20);
    let mut table = Table::new(row(charmander, &[], &[fire]));
    table.hand = vec![pid("PFL", "12")];
    let mut game = table.start();
    game.act(Action::Evolve {
        def_id: pid("PFL", "12"),
        slot: 0,
    });
    assert_eq!(game.slot(0).under_evolutions, [charmander]);
}

#[test]
fn inferno_x_discards_chosen_fire_from_any_own_slot_and_scores_ninety_each() {
    let mega = pid("PFL", "13");
    let (fire, psychic) = (id("Fire Energy"), id("Psychic Energy"));
    let lineage = [pid("PFL", "11"), pid("PFL", "12")];
    let setup = || {
        let mut table = Table::new(row(mega, &lineage, &[fire, fire, psychic]));
        table
            .ours
            .push(row(pid("PFL", "11"), &[], &[fire, psychic]));
        table.ours.push(row(pid("DRI", "2"), &[], &[psychic]));
        table.start()
    };

    let mut game = setup();
    game.act(ATTACK_0);
    let mut expected = slots(&[0, 1]);
    expected.push(Action::Done);
    assert_eq!(sorted(game.view().legal_actions), sorted(expected));
    game.act(target(0));
    game.act(target(1));
    game.act(target(0));
    // Every Fire is gone, so the loop closes on its own and the Psychic stays put.
    assert_eq!(
        game.view().phase,
        Phase::Main,
        "{:?}",
        game.view().legal_actions
    );
    assert_eq!(game.damage(OPP), 270);
    for slot in 0..3 {
        assert_eq!(game.slot(slot).attached_energy, [psychic]);
    }
    let view = game.view();
    assert_eq!(view.own_discard.iter().filter(|&&c| c == fire).count(), 3);

    for picks in [0u16, 1] {
        let mut game = setup();
        game.act(ATTACK_0);
        for _ in 0..picks {
            game.act(target(1));
        }
        game.act(Action::Done);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.damage(OPP), 90 * picks);
        assert_eq!(game.slot(0).attached_energy.len(), 3);
    }
}

#[test]
fn explosion_y_pays_three_units_with_one_ignition_card_and_snipes_without_bench_wr() {
    let mega = pid("ASC", "22");
    let (fire, ignition) = (id("Fire Energy"), id("Ignition Energy"));
    let lineage = [pid("ASC", "20"), pid("PFL", "12")];
    let pool = compile_standard_card_pool().unwrap();
    let fire_weak = pool
        .card_defs
        .iter()
        .find(|d| d.weakness == Some(Element::Fire) && d.hp > 280)
        .expect("a Fire-weak creature that survives 280")
        .id;

    // Ignition Energy alone pays all three units on an Evolution host.
    let mut table = Table::new(row(mega, &lineage, &[fire, fire, ignition]));
    table.theirs.push(row(fire_weak, &[], &[]));
    let mut game = table.start();
    assert!(game.view().legal_actions.contains(&ATTACK_0));
    game.act(ATTACK_0);
    assert_eq!(
        sorted(game.view().legal_actions),
        sorted(slots(&[OPP, OPP + 1]))
    );
    game.act(target(OPP + 1));
    assert_eq!(game.view().remaining_energy_units, Some(3));
    assert_eq!(
        sorted(game.view().legal_actions),
        sorted(vec![
            Action::ChooseCardDef { def_id: fire },
            Action::ChooseCardDef { def_id: ignition }
        ])
    );
    game.act(choose_def(ignition));
    assert_eq!(game.view().remaining_energy_units, Some(0));
    assert!(game.view().legal_actions.contains(&Action::Done));
    game.act(Action::Done);
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.slot(OPP + 1).damage, 280);
    assert_eq!(game.damage(OPP), 0);
    assert_eq!(game.slot(0).attached_energy, [fire, fire]);
    assert!(game.view().own_discard.contains(&ignition));

    // Three single-unit cards close the payment without a Done prompt.
    let mut game = Table::new(row(mega, &lineage, &[fire, fire, fire])).start();
    game.act(ATTACK_0);
    assert_eq!(game.view().legal_actions, slots(&[OPP]));
    game.act(target(OPP));
    game.act(choose_def(fire));
    assert_eq!(game.view().remaining_energy_units, Some(2));
    game.act(choose_def(fire));
    game.act(choose_def(fire));
    assert_eq!(game.damage(OPP), 280);
    assert!(game.slot(0).attached_energy.is_empty());

    // Two units can never reach the three-unit cost.
    let game = Table::new(row(mega, &lineage, &[fire, fire])).start();
    assert!(!game.view().legal_actions.contains(&ATTACK_0));
}

#[test]
fn explosion_y_cannot_damage_a_benched_tera_creature() {
    let mega = pid("ASC", "22");
    let fire = id("Fire Energy");
    let lineage = [pid("ASC", "20"), pid("PFL", "12")];
    let mut table = Table::new(row(mega, &lineage, &[fire, fire, fire]));
    table
        .theirs
        .push(row(pid("SSP", "36"), &[pid("SSP", "32")], &[]));
    let mut game = table.start();
    game.act(ATTACK_0);
    game.act(target(OPP + 1));
    for _ in 0..3 {
        game.act(choose_def(fire));
    }
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.slot(OPP + 1).damage, 0);
    assert_eq!(game.damage(OPP), 0);
}

#[test]
fn oricorio_attaches_basic_fire_to_benched_fire_as_often_as_a_fire_mega_allows() {
    let oricorio = pid("PFL", "18");
    let mega = pid("PFL", "13");
    let lineage = [pid("PFL", "11"), pid("PFL", "12")];
    let (fire, grass) = (id("Fire Energy"), id("Grass Energy"));
    let ability = Action::UseAbility { slot: 0 };
    let setup = |with_mega: bool| {
        let mut table = Table::new(row(oricorio, &[], &[]));
        if with_mega {
            table.ours.push(row(mega, &lineage, &[]));
        }
        table.ours.push(row(pid("PFL", "11"), &[], &[]));
        table.ours.push(row(pid("DRI", "2"), &[], &[]));
        table.hand = vec![fire, fire, fire, grass, id("Ignition Energy")];
        table.start()
    };
    let attach = |game: &mut Game, host: usize| {
        game.act(ability);
        if game.view().legal_actions == [Action::ChooseCardDef { def_id: fire }] {
            game.act(choose_def(fire));
        }
        let hosts = game.view().legal_actions;
        assert!(
            hosts.contains(&Action::ChooseSlot { slot: host as u8 }),
            "{hosts:?}"
        );
        game.act(target(host));
        assert_eq!(game.view().phase, Phase::Main);
        hosts
    };

    assert!(!setup(false).view().legal_actions.contains(&ability));
    let mut game = setup(true);
    for host in [1, 2, 1] {
        assert!(game.view().legal_actions.contains(&ability));
        assert_eq!(sorted(attach(&mut game, host)), sorted(slots(&[1, 2])));
    }
    assert_eq!(game.slot(1).attached_energy, [fire, fire]);
    assert_eq!(game.slot(2).attached_energy, [fire]);
    assert!(game.slot(0).attached_energy.is_empty());
    assert!(game.slot(3).attached_energy.is_empty());
    // No Basic Fire left in hand: Grass and the Special Energy never qualify.
    assert!(!game.view().legal_actions.contains(&ability));

    // The Benched Fire Mega is itself a legal Fire recipient.
    let mut table = Table::new(row(oricorio, &[], &[]));
    table.ours.push(row(mega, &lineage, &[]));
    table.hand = vec![fire];
    let mut game = table.start();
    assert_eq!(attach(&mut game, 1), slots(&[1]));
    assert_eq!(game.slot(1).attached_energy, [fire]);

    // A Fire Mega in the Active Spot still unlocks a Benched Oricorio ex.
    let mut table = Table::new(row(mega, &lineage, &[]));
    table.ours.push(row(oricorio, &[], &[]));
    table.ours.push(row(pid("PFL", "11"), &[], &[]));
    table.hand = vec![fire];
    let mut game = table.start();
    let benched = Action::UseAbility { slot: 1 };
    assert!(game.view().legal_actions.contains(&benched));
    game.act(benched);
    if game.view().legal_actions == [Action::ChooseCardDef { def_id: fire }] {
        game.act(choose_def(fire));
    }
    assert_eq!(sorted(game.view().legal_actions), sorted(slots(&[1, 2])));

    // A non-Fire Mega does not unlock the Ability.
    let mut table = Table::new(row(oricorio, &[], &[]));
    table.ours.push(row(id("Mega Audino ex"), &[], &[]));
    table.ours.push(row(pid("PFL", "11"), &[], &[]));
    table.hand = vec![fire];
    assert!(!table.start().view().legal_actions.contains(&ability));
}

#[test]
fn ceruledge_scales_with_discarded_energy_cards_and_strips_itself_after_its_big_hit() {
    let ceruledge = pid("SSP", "36");
    let under = [pid("SSP", "32")];
    let (fire, psychic, metal) = (id("Fire Energy"), id("Psychic Energy"), id("Metal Energy"));
    let ignition = id("Ignition Energy");
    for (discard, expected) in [
        (vec![], 30),
        (vec![fire, psychic, ignition, pid("PFL", "89")], 90),
    ] {
        let mut table = Table::new(row(ceruledge, &under, &[fire]));
        table.discard = discard;
        let mut game = table.start();
        game.act(ATTACK_0);
        assert_eq!(game.damage(OPP), expected);
        assert_eq!(game.slot(0).attached_energy, [fire]);
    }

    let big = Action::Attack { attack_idx: 1 };
    let mut game = Table::new(row(ceruledge, &under, &[fire, psychic, metal])).start();
    assert!(game.view().legal_actions.contains(&big));
    game.act(big);
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.damage(OPP), 280);
    assert!(game.slot(0).attached_energy.is_empty());
    let game = Table::new(row(ceruledge, &under, &[fire, psychic, psychic])).start();
    assert!(!game.view().legal_actions.contains(&big));
}

#[test]
fn carmine_is_playable_on_the_starting_players_first_turn_and_redraws_five() {
    let carmine = pid("TWM", "145");
    let firebreather = pid("PFL", "89");
    let (fire, psychic) = (id("Fire Energy"), id("Psychic Energy"));
    let play = Action::PlayTrainer { def_id: carmine };
    let setup = |turn: u16, first_seat: Seat| {
        let mut table = Table::new(row(pid("PFL", "11"), &[], &[]));
        table.hand = vec![carmine, firebreather, fire, psychic];
        table.deck = vec![fire; 7];
        table.turn = turn;
        table.first_seat = first_seat;
        table.start()
    };

    let mut game = setup(1, Seat::P0);
    let legal = game.view().legal_actions;
    assert!(legal.contains(&play), "{legal:?}");
    assert!(!legal.contains(&Action::PlayTrainer {
        def_id: firebreather
    }));
    game.act(play);
    while game.view().phase != Phase::Main {
        let next = game.view().legal_actions[0];
        assert!(matches!(next, Action::ChooseCardDef { .. }), "{next:?}");
        game.act(next);
    }
    let view = game.view();
    assert_eq!(view.own_hand, vec![fire; 5]);
    assert_eq!(view.own_deck_len, 2);
    for discarded in [carmine, firebreather, fire, psychic] {
        assert!(view.own_discard.contains(&discarded));
    }
    assert!(!view.legal_actions.contains(&play));

    let game = setup(2, Seat::P1);
    assert!(game.view().legal_actions.contains(&play));
    assert!(game.view().legal_actions.contains(&Action::PlayTrainer {
        def_id: firebreather
    }));

    // With only itself in hand it still draws; with an empty deck as well it does nothing.
    let mut table = Table::new(row(pid("PFL", "11"), &[], &[]));
    table.hand = vec![carmine];
    table.deck = vec![psychic; 3];
    let mut game = table.start();
    game.act(play);
    assert_eq!(game.view().own_hand, vec![psychic; 3]);
    let mut table = Table::new(row(pid("PFL", "11"), &[], &[]));
    table.hand = vec![carmine];
    assert!(!table.start().view().legal_actions.contains(&play));
}

#[test]
fn yanma_whirlwind_lets_the_opponent_pick_the_replacement() {
    let yanma = pid("DRI", "2");
    let grass = id("Grass Energy");
    let defender = pid("ASC", "22");
    let mut table = Table::new(row(yanma, &[], &[grass]));
    table.theirs.push(row(pid("PFL", "11"), &[], &[]));
    table.theirs.push(row(pid("DRI", "2"), &[], &[]));
    let mut game = table.start();
    game.act(ATTACK_0);
    assert_eq!(game.view().chooser, Seat::P1);
    assert!(game.view().legal_actions.is_empty());
    let opp = game.state.player_view(&game.spec, Seat::P1).legal_actions;
    assert_eq!(sorted(opp), sorted(slots(&[OPP + 1, OPP + 2])));
    game.act(target(OPP + 2));
    assert_eq!(game.slot(OPP).root_def, Some(pid("DRI", "2")));
    assert_eq!(game.slot(OPP + 2).root_def, Some(defender));
    assert_eq!(game.slot(OPP + 2).damage, 0);

    // No opposing Bench: the switch fizzles.
    let mut game = Table::new(row(yanma, &[], &[grass])).start();
    game.act(ATTACK_0);
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.slot(OPP).root_def, Some(defender));

    let razor = Action::Attack { attack_idx: 1 };
    let game = Table::new(row(yanma, &[], &[grass])).start();
    assert!(!game.view().legal_actions.contains(&razor));
    let mut game = Table::new(row(yanma, &[], &[grass, id("Psychic Energy")])).start();
    game.act(razor);
    assert_eq!(game.damage(OPP), 30);
}

#[test]
fn yanmega_boost_fires_once_on_bench_to_active_then_jet_cyclone_moves_three_units() {
    let yanmega = pid("DRI", "3");
    let yanma = pid("DRI", "2");
    let charmander = pid("PFL", "11");
    let (grass, psychic) = (id("Grass Energy"), id("Psychic Energy"));
    let switch = id("Switch");
    let setup = |hand: Vec<CardDefId>| {
        let mut table = Table::new(row(charmander, &[], &[]));
        table.ours.push(row(yanmega, &[yanma], &[psychic]));
        table.hand = hand;
        table.deck = vec![grass, grass, grass, grass, psychic];
        table.start()
    };
    let confirm = Action::ChooseCount { count: 1 };

    // Retreating the free-retreat Charmander promotes Yanmega ex and offers the boost.
    let mut game = setup(vec![switch, switch]);
    game.act(Action::Retreat { bench_slot: 1 });
    assert_eq!(game.slot(0).root_def, Some(yanmega));
    let offer = game.view().legal_actions;
    assert!(offer.contains(&confirm), "{offer:?}");
    game.act(confirm);
    let mut outcome = None;
    for _ in 0..3 {
        assert_eq!(
            sorted(game.view().legal_actions),
            sorted(vec![Action::Done, Action::ChooseCardDef { def_id: grass }])
        );
        outcome = Some(game.act(choose_def(grass)));
    }
    assert!(matches!(
        outcome,
        Some(StepOutcome::Chance {
            spec: ChanceSpec::MacroShuffle { seat: Seat::P0, .. },
            ..
        })
    ));
    game.chance(0);
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(
        sorted(game.slot(0).attached_energy),
        sorted(vec![psychic, grass, grass, grass])
    );
    assert_eq!(game.view().own_deck_len, 2);

    // Switching out and back in during the same turn does not offer it again.
    for expected in [charmander, yanmega] {
        game.act(Action::PlayTrainer { def_id: switch });
        game.act(target(1));
        assert_eq!(game.slot(0).root_def, Some(expected));
        assert_eq!(
            game.view().phase,
            Phase::Main,
            "{:?}",
            game.view().legal_actions
        );
    }

    // Jet Cyclone: 210, then three Energy units go to the chosen Benched ally.
    game.act(ATTACK_0);
    assert_eq!(game.view().legal_actions, slots(&[1]));
    game.act(target(1));
    assert_eq!(game.view().remaining_energy_units, Some(3));
    game.act(choose_def(grass));
    game.act(choose_def(grass));
    game.act(choose_def(psychic));
    assert_eq!(
        game.view().phase,
        Phase::Main,
        "{:?}",
        game.view().legal_actions
    );
    assert_eq!(game.damage(OPP), 210);
    assert_eq!(game.slot(0).attached_energy, [grass]);
    assert_eq!(
        sorted(game.slot(1).attached_energy),
        sorted(vec![psychic, grass, grass])
    );

    // Declining leaves the deck untouched.
    let mut game = setup(vec![]);
    game.act(Action::Retreat { bench_slot: 1 });
    game.act(Action::ChooseCount { count: 0 });
    assert_eq!(game.view().phase, Phase::Main);
    assert_eq!(game.slot(0).attached_energy, [psychic]);
    assert_eq!(game.view().own_deck_len, 5);
}

#[test]
fn yanmega_boost_ignores_evolving_in_the_active_spot_and_an_empty_deck() {
    let yanmega = pid("DRI", "3");
    let yanma = pid("DRI", "2");
    let mut table = Table::new(row(yanma, &[], &[]));
    table.hand = vec![yanmega];
    table.deck = vec![id("Grass Energy")];
    let mut game = table.start();
    game.act(Action::Evolve {
        def_id: yanmega,
        slot: 0,
    });
    assert_eq!(game.view().phase, Phase::Main);
    assert!(game.slot(0).attached_energy.is_empty());

    let mut table = Table::new(row(pid("PFL", "11"), &[], &[]));
    table.ours.push(row(yanmega, &[yanma], &[]));
    let mut game = table.start();
    game.act(Action::Retreat { bench_slot: 1 });
    assert_eq!(game.slot(0).root_def, Some(yanmega));
    assert_eq!(
        game.view().phase,
        Phase::Main,
        "{:?}",
        game.view().legal_actions
    );
}

#[test]
fn scorbunny_and_raboot_pre_evos_resolve_coin_flip_and_snipe() {
    let scorbunny = pid("MEG", "26");
    let raboot = pid("MEG", "27");
    let energy = id("Fire Energy");
    let pool = compile_standard_card_pool().unwrap();
    let sc_def = &pool.card_defs[scorbunny.0 as usize];
    let rb_def = &pool.card_defs[raboot.0 as usize];
    assert_eq!((sc_def.hp, sc_def.retreat_cost), (70, 1));
    assert_eq!((rb_def.hp, rb_def.retreat_cost), (100, 1));
    assert_eq!(rb_def.evolves_from_species, Some(sc_def.species_id));

    for (outcome, expected) in [(1, 30), (0, 0)] {
        let mut game = Table::new(row(scorbunny, &[], &[energy])).start();
        game.act(ATTACK_0);
        game.chance(outcome);
        assert_eq!(game.damage(OPP), expected);
    }

    let mut table = Table::new(row(raboot, &[scorbunny], &[energy]));
    table.theirs.push(row(pid("PFL", "11"), &[], &[]));
    let mut game = table.start();
    let opp_bench = OPP + 1;
    game.act(ATTACK_0);
    game.act(target(opp_bench));
    assert_eq!(game.slot(opp_bench).damage, 40);
    assert_eq!(game.damage(OPP), 0);
}
