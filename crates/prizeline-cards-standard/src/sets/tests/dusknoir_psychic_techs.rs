//! Card behavior tests for the `dusknoir_psychic_techs` card family (printings span several sets).

use crate::author::{cost_c, cost_p};
use crate::traits::{TRAIT_ANCIENT, TRAIT_LILLIE};
use crate::{CardVerificationStatus, StandardCardEntry};
use crate::{
    DecklistError, PrintingId, compile_standard_card_pool, parse_and_validate_standard_deck,
    resolve_printing,
    worlds_2026::{CompiledCardPool, card_def_id, resolved_deck_def_ids},
};
use prizeline_core::{
    AbilityDef, Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchOutcome, MatchSpec,
    MatchState, Phase, PlayerView, ProgramId, RngDomain, Seat, SettledBoardSlot,
    SettledMainSnapshot, SimpleEffect, Stage, Supertype, active_slot, deterministic_shuffle,
};
use prizeline_core::{COND_CONFUSED, Element, EnergyCost, PassiveEffect};
use prizeline_dsl::verify_ruling_ref;

/// Printings this suite covers, in their original authoring order.
const PRINTINGS: &[(&str, &str)] = &[
    ("JTG", "151"),
    ("TEF", "78"),
    ("TWM", "80"),
    ("TWM", "93"),
    ("SCR", "137"),
    ("PRE", "35"),
    ("PRE", "36"),
    ("PRE", "37"),
    ("JTG", "56"),
    ("TWM", "82"),
];

fn entries() -> &'static [StandardCardEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<StandardCardEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| super::suite_entries(PRINTINGS))
}

const P0_ACTIVE: u8 = active_slot(Seat::P0) as u8;
const P0_BENCH: u8 = P0_ACTIVE + 1;
const P1_ACTIVE: u8 = active_slot(Seat::P1) as u8;
const P1_BENCH: u8 = P1_ACTIVE + 1;

fn id(set: &str, number: &str) -> CardDefId {
    CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
}

fn named(name: &str) -> CardDefId {
    card_def_id(name).unwrap()
}

#[test]
fn verified_cards_have_printed_stats_and_enter_a_standard_deck() {
    let input = entries()
        .iter()
        .map(|e| {
            format!(
                "1 {} {} {}\n",
                e.canonical_name, e.canonical_set, e.canonical_number
            )
        })
        .collect::<String>()
        + &format!("{} Psychic Energy MEE 13\n", 60 - entries().len());
    let deck = resolved_deck_def_ids(&parse_and_validate_standard_deck(&input).unwrap());
    let pool = compile_standard_card_pool().unwrap();
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &deck,
        &deck,
    )
    .unwrap();
    for entry in entries() {
        let def_id = id(entry.canonical_set, entry.canonical_number);
        assert!(deck.contains(&def_id));
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        verify_ruling_ref(&entry.provenance.ruling).unwrap();
        assert_eq!(
            entry.provenance.ruling.source,
            format!(
                "https://limitlesstcg.com/cards/{}/{}",
                entry.canonical_set, entry.canonical_number
            )
        );
        assert!(!pool.card_text[usize::from(def_id.0)].trim().is_empty());
    }
    let abra = id("TWM", "80");
    let flutter = id("TEF", "78");
    for (def_id, hp, weakness, resistance, attacks) in [
        (
            flutter,
            90,
            Element::Metal,
            None,
            [Some((cost_c(3), 90)), None],
        ),
        (
            abra,
            40,
            Element::Darkness,
            Some(Element::Fighting),
            [Some((cost_p(), 10)), None],
        ),
        (
            id("TWM", "93"),
            120,
            Element::Metal,
            None,
            [
                Some((cost_c(1), 30)),
                Some((EnergyCost::single(Element::Psychic, 1, 2), 80)),
            ],
        ),
    ] {
        let def = spec.def(def_id);
        assert_eq!(def.supertype, Supertype::Creature);
        assert_eq!(def.stage, Some(Stage::Basic));
        assert_eq!(def.hp, hp);
        assert_eq!(def.element, Element::Psychic);
        assert_eq!(def.weakness, Some(weakness));
        assert_eq!(def.resistance, resistance);
        assert_eq!(def.retreat_cost, 1);
        assert_eq!(def.prize_value, 1);
        assert!(!def.has_rule_box);
        assert_eq!(
            def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
            attacks
        );
    }
    assert_eq!(spec.def(flutter).trait_mask, TRAIT_ANCIENT);
    let ability = spec.def(abra).ability.unwrap();
    assert_eq!(ability.named_group_bit, None);
    assert!(!ability.is_self_ko);
    for (def_id, passive) in [
        (
            id("JTG", "151"),
            PassiveEffect::ReducePrizeTakenByOneForTrait {
                trait_mask: TRAIT_LILLIE,
            },
        ),
        (
            id("SCR", "137"),
            PassiveEffect::RetreatCostIncreaseWhileActive {
                amount: 1,
                both_actives: true,
            },
        ),
    ] {
        let def = spec.def(def_id);
        assert_eq!(def.supertype, Supertype::Trainer);
        assert_eq!(def.trainer_kind, Some(prizeline_core::TrainerKind::Tool));
        assert_eq!(def.passive, passive);
    }
    assert_ne!(abra, id("MEG", "54"));
    assert_eq!(
        spec.def(abra).species_id,
        spec.def(id("MEG", "54")).species_id
    );
    assert!(matches!(
        parse_and_validate_standard_deck(
            "2 Abra TWM 80\n3 Abra MEG 54\n55 Psychic Energy MEE 13\n"
        ),
        Err(DecklistError::TooManyCopies { count: 5, .. })
    ));
}

struct Game {
    spec: MatchSpec,
    state: MatchState,
}

impl Game {
    fn new(hands: [&[CardDefId]; 2]) -> Self {
        Self::with_pool(hands, compile_standard_card_pool().unwrap())
    }

    // Invert the actual setup shuffle to deal the selected opening cards.
    fn with_pool(hands: [&[CardDefId]; 2], pool: CompiledCardPool) -> Self {
        let energy = named("Psychic Energy");
        let mut counter = 0;
        let decks = hands.map(|hand| {
            assert!((1..=7).contains(&hand.len()));
            let mut order: [usize; 60] = std::array::from_fn(|i| i);
            deterministic_shuffle(&mut order, 17, 0, RngDomain::SetupShuffle, &mut counter);
            let mut deck = [energy; 60];
            for (index, &card) in order.into_iter().zip(hand) {
                deck[index] = card;
            }
            deck
        });
        let spec = MatchSpec::with_predicates(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            pool.predicates,
            &decks[0],
            &decks[1],
        )
        .unwrap();
        let state = MatchState::new_initial(&spec, 17, 0, Seat::P0);
        let mut game = Self { state, spec };
        game.state.advance(&game.spec);
        game.shuffle();
        assert_eq!(game.state.mulligan_counts(), [0, 0]);
        for hand in hands {
            game.act(Action::SetupPlaceActive { def_id: hand[0] });
            game.act(Action::Done);
        }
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
            .unwrap_or_else(|err| panic!("{action:?} on turn {}: {err:?}", self.state.turn()));
        self.state.verify_invariants().unwrap();
    }

    fn shuffle(&mut self) {
        assert_eq!(self.state.phase(), Phase::AwaitChance);
        self.state.apply_chance(&self.spec, 0).unwrap();
        self.state.verify_invariants().unwrap();
    }

    fn bench(&mut self, def_id: CardDefId) {
        self.act(Action::PlayBasicToBench { def_id });
    }

    fn evolve(&mut self, def_id: CardDefId, slot: u8) {
        self.act(Action::Evolve { def_id, slot });
    }

    fn candy(&mut self, def_id: CardDefId, slot: u8) {
        self.act(Action::PlayTrainer {
            def_id: named("Rare Candy"),
        });
        self.slot(slot);
        self.pick_card(def_id);
    }

    fn pick_card(&mut self, def_id: CardDefId) {
        self.act(Action::ChooseCardDef { def_id });
    }

    fn energy(&mut self, slot: u8) {
        self.act(Action::AttachEnergy {
            def_id: named("Psychic Energy"),
            slot,
        });
    }

    fn hit(&mut self, attack_idx: u8) {
        self.act(Action::Attack { attack_idx });
    }

    fn slot(&mut self, slot: u8) {
        self.act(Action::ChooseSlot { slot });
    }

    fn damage(&self, slot: u8) -> u16 {
        self.view().board[usize::from(slot)]
            .as_ref()
            .unwrap()
            .damage
    }
}

#[test]
fn damp_blocks_the_counter_then_self_ko_sequence_on_a_synthetic_host() {
    let host = named("Dhelmise");
    let pivot = id("TWM", "80");
    let target = named("Fezandipiti ex");
    let psyduck = id("ASC", "39");
    for (counters, damp) in [(5, false), (5, true), (13, false), (13, true)] {
        let mut pool = compile_standard_card_pool().unwrap();
        let program = ProgramId(u16::try_from(pool.programs.len()).unwrap());
        pool.programs.push(
            crate::author::prog(|b| {
                b.place_counters_on_chosen_opp_slot(counters).self_ko_host();
            })
            .unwrap(),
        );
        pool.card_defs[usize::from(host.0)].ability = Some(AbilityDef {
            program: Some(program),
            is_self_ko: true,
            ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
        });
        let mut game = Game::with_pool([&[pivot, host], &[target, psyduck]], pool);
        game.bench(host);
        game.act(Action::EndTurn);
        if damp {
            game.bench(psyduck);
        }
        game.act(Action::EndTurn);
        let action = Action::UseAbility { slot: P0_BENCH };
        assert_eq!(game.legal(action), !damp);
        if !damp {
            game.act(action);
            game.slot(P1_ACTIVE);
            assert_eq!(game.damage(P1_ACTIVE), 10 * u16::from(counters));
            assert!(game.view().own_discard.contains(&host));
            assert_eq!(game.view().opp_prizes_len, 5);
        }
    }
}

#[test]
fn teleporter_only_works_from_active_and_shuffles_attachments_without_a_prize() {
    let abra = id("TWM", "80");
    let gem = id("SCR", "137");
    let mut game = Game::new([&[abra, abra, gem], &[named("Dhelmise")]]);
    game.bench(abra);
    game.energy(P0_ACTIVE);
    game.act(Action::AttachTool {
        def_id: gem,
        slot: P0_ACTIVE,
    });
    assert!(!game.legal(Action::UseAbility { slot: P0_BENCH }));
    let before = game.view().own_deck_len;
    game.act(Action::UseAbility { slot: P0_ACTIVE });
    game.shuffle();
    game.slot(P0_BENCH);
    let after = game.view();
    assert_eq!(after.own_deck_len, before + 3);
    let active = after.board[usize::from(P0_ACTIVE)].as_ref().unwrap();
    assert!(active.attached_energy.is_empty() && active.attached_tools.is_empty());
    assert_eq!(after.opp_prizes_len, 6);
    assert!(game.legal(Action::UseAbility { slot: P0_ACTIVE }));
    game.act(Action::UseAbility { slot: P0_ACTIVE });
    game.shuffle();
    assert_eq!(game.state.outcome(), Some(MatchOutcome::Winner(Seat::P1)));
}

#[test]
fn midnight_fluttering_leaves_the_opposing_bench_abilities_available() {
    let flutter = id("TEF", "78");
    let abra = id("TWM", "80");
    let dunsparce = named("Dunsparce");
    let dudunsparce = named("Dudunsparce");
    let pivot = named("Dhelmise");
    let mut game = Game::new([&[flutter, pivot], &[abra, dunsparce, dudunsparce]]);
    game.energy(P0_ACTIVE);
    game.bench(pivot);
    game.act(Action::EndTurn);
    game.bench(dunsparce);
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    game.act(Action::Evolve {
        def_id: dudunsparce,
        slot: P1_BENCH,
    });
    assert!(!game.legal(Action::UseAbility { slot: P1_ACTIVE }));
    assert!(game.legal(Action::UseAbility { slot: P1_BENCH }));
    game.act(Action::EndTurn);
    game.act(Action::Retreat {
        bench_slot: P0_BENCH,
    });
    game.act(Action::EndTurn);
    assert!(game.legal(Action::UseAbility { slot: P1_ACTIVE }));
}

#[test]
fn hex_hurl_deals_active_damage_and_can_split_its_two_bench_counters() {
    let flutter = id("TEF", "78");
    let bench = named("Dhelmise");
    let mut game = Game::new([&[flutter], &[named("Fezandipiti ex"), bench, bench]]);
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.bench(bench);
    game.bench(bench);
    game.act(Action::EndTurn);
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    game.energy(P0_ACTIVE);
    game.hit(0);
    assert!(!game.legal(Action::ChooseSlot { slot: P1_ACTIVE }));
    game.slot(P1_BENCH);
    game.slot(P1_BENCH + 1);
    assert_eq!(game.damage(P1_ACTIVE), 90);
    assert_eq!(game.damage(P1_BENCH), 10);
    assert_eq!(game.damage(P1_BENCH + 1), 10);
}

#[test]
fn love_resonance_counts_a_type_shared_only_by_the_two_benches() {
    let enamorus = id("TWM", "93");
    let zekrom = named("N's Zekrom");
    for shared in [false, true] {
        let mut game = Game::new([&[enamorus, zekrom], &[named("Fezandipiti ex"), zekrom]]);
        if shared {
            game.bench(zekrom);
        }
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.bench(zekrom);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.hit(1);
        assert_eq!(game.damage(P1_ACTIVE), if shared { 200 } else { 80 });
    }
}

#[test]
fn pearl_only_reduces_prizes_for_a_matching_host_knocked_out_by_attack_damage() {
    let abra = id("TWM", "80");
    let flutter = id("TEF", "78");
    let fezandipiti = named("Fezandipiti ex");
    let pearl = id("JTG", "151");
    for (matching, attack_damage, prizes_left) in
        [(true, true, 5), (false, true, 4), (true, false, 4)]
    {
        let opposing = if attack_damage {
            [abra, fezandipiti, pearl]
        } else {
            [fezandipiti, abra, pearl]
        };
        // Give a synthetic host two Prizes to isolate the trait and KO cause.
        let mut pool = compile_standard_card_pool().unwrap();
        let host = &mut pool.card_defs[usize::from(abra.0)];
        host.prize_value = 2;
        if matching {
            host.trait_mask = TRAIT_LILLIE;
        }
        let mut game = Game::with_pool([&[flutter], &opposing], pool);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.bench(opposing[1]);
        game.act(Action::AttachTool {
            def_id: pearl,
            slot: if attack_damage { P1_ACTIVE } else { P1_BENCH },
        });
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.act(Action::EndTurn);
        game.energy(P0_ACTIVE);
        game.hit(0);
        game.slot(P1_BENCH);
        game.slot(P1_BENCH);
        if attack_damage {
            game.slot(P1_BENCH);
        } else {
            game.act(Action::EndTurn);
            game.hit(0);
            game.slot(P1_BENCH);
            game.slot(P1_BENCH);
        }
        assert_eq!(game.view().own_prizes_len, prizes_left);
        assert!(game.view().opp_discard.contains(&pearl));
    }
}

#[test]
fn gravity_gemstone_applies_to_both_actives_and_turns_off_on_the_bench() {
    let abra = id("TWM", "80");
    let air_balloon = named("Air Balloon");
    let gem = id("SCR", "137");
    let mut game = Game::new([&[abra, abra, gem], &[abra, abra, air_balloon]]);
    game.bench(abra);
    game.act(Action::AttachTool {
        def_id: gem,
        slot: P0_BENCH,
    });
    let costs = |game: &Game| {
        [P0_ACTIVE, P1_ACTIVE, P0_BENCH, P1_BENCH].map(|slot| {
            game.state
                .effective_retreat_cost(&game.spec, usize::from(slot))
        })
    };
    assert_eq!(costs(&game), [1, 1, 1, 0]);
    game.energy(P0_ACTIVE);
    game.act(Action::Retreat {
        bench_slot: P0_BENCH,
    });
    assert_eq!(costs(&game), [2, 2, 1, 0]);
    game.act(Action::EndTurn);
    game.bench(abra);
    game.act(Action::AttachTool {
        def_id: air_balloon,
        slot: P1_ACTIVE,
    });
    assert_eq!(costs(&game), [2, 0, 1, 1]);
    game.act(Action::EndTurn);
    game.energy(P0_ACTIVE);
    assert!(!game.legal(Action::Retreat {
        bench_slot: P0_BENCH
    }));
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    game.energy(P0_ACTIVE);
    game.act(Action::Retreat {
        bench_slot: P0_BENCH,
    });
    assert_eq!(costs(&game), [1, 0, 1, 1]);
}

#[test]
fn wave_2a_printings_compile_with_verified_stats_and_aliases() {
    let pool = compile_standard_card_pool().unwrap();
    let def = |id: CardDefId| &pool.card_defs[usize::from(id.0)];
    let duskull = id("PRE", "35");
    let dusclops = id("PRE", "36");
    let dusknoir = id("PRE", "37");
    let clefairy = id("JTG", "56");
    let alakazam = id("TWM", "82");
    let pp = EnergyCost::single(Element::Psychic, 2, 0);
    let ppc = EnergyCost::single(Element::Psychic, 2, 1);
    let pc = EnergyCost::single(Element::Psychic, 1, 1);
    for (card, stage, from, hp, retreat, attacks) in [
        (
            duskull,
            Stage::Basic,
            None,
            60,
            1,
            [Some((cost_p(), 0)), Some((pp, 30))],
        ),
        (
            dusclops,
            Stage::Stage1,
            Some(duskull),
            90,
            2,
            [Some((pp, 50)), None],
        ),
        (
            dusknoir,
            Stage::Stage2,
            Some(dusclops),
            160,
            3,
            [Some((ppc, 150)), None],
        ),
        (clefairy, Stage::Basic, None, 190, 1, [Some((pc, 20)), None]),
        (
            alakazam,
            Stage::Stage2,
            Some(named("Kadabra")),
            140,
            1,
            [Some((cost_p(), 0)), Some((cost_p(), 10))],
        ),
    ] {
        let card_def = def(card);
        let is_clefairy = card == clefairy;
        assert_eq!(card_def.supertype, Supertype::Creature);
        assert_eq!(card_def.stage, Some(stage));
        assert_eq!(
            card_def.evolves_from_species,
            from.map(|id| def(id).species_id)
        );
        assert_eq!(card_def.hp, hp);
        assert_eq!(card_def.element, Element::Psychic);
        assert_eq!(card_def.retreat_cost, retreat);
        assert_eq!(
            card_def.weakness,
            Some(if is_clefairy {
                Element::Metal
            } else {
                Element::Darkness
            })
        );
        assert_eq!(
            card_def.resistance,
            (!is_clefairy).then_some(Element::Fighting)
        );
        assert_eq!(card_def.has_rule_box, is_clefairy);
        assert_eq!(card_def.prize_value, if is_clefairy { 2 } else { 1 });
        assert_eq!(
            card_def.trait_mask,
            if is_clefairy { TRAIT_LILLIE } else { 0 }
        );
        assert_eq!(
            card_def.attacks.map(|a| a.map(|a| (a.cost, a.base_damage))),
            attacks
        );
    }

    for card in [dusclops, dusknoir] {
        let ability = def(card).ability.unwrap();
        assert!(ability.is_self_ko);
        assert_eq!(ability.named_group_bit, None);
    }
    assert!(def(alakazam).ability.is_none());
    let meg_alakazam = id("MEG", "56");
    assert_ne!(alakazam, meg_alakazam);
    assert_eq!(def(alakazam).species_id, def(meg_alakazam).species_id);

    for (set, numbers, canonical) in [
        ("SFA", &["18", "68"][..], duskull),
        ("SFA", &["19", "69"][..], dusclops),
        ("SFA", &["20", "70"][..], dusknoir),
        ("JTG", &["173", "184"][..], clefairy),
        ("SVP", &["195"][..], clefairy),
        ("ASC", &["76", "280"][..], clefairy),
    ] {
        for number in numbers {
            assert_eq!(id(set, number), canonical);
        }
    }
}

#[test]
fn come_and_get_you_benches_up_to_three_duskull_from_discard() {
    let duskull = id("PRE", "35");
    let reprint = id("SFA", "18");
    let abra = id("TWM", "80");
    let ultra_ball = named("Ultra Ball");
    let fez = named("Fezandipiti ex");
    let mut game = Game::new([
        &[
            duskull, reprint, duskull, duskull, abra, ultra_ball, ultra_ball,
        ],
        &[fez],
    ]);
    for cards in [[reprint, duskull], [duskull, abra]] {
        game.act(Action::PlayTrainer { def_id: ultra_ball });
        for card in cards {
            game.pick_card(card);
        }
        if game.legal(Action::Done) {
            game.act(Action::Done);
        }
        game.shuffle();
    }
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(!game.legal(Action::Attack { attack_idx: 1 }));
    game.hit(0);
    assert!(!game.legal(Action::ChooseCardDef { def_id: abra }));
    game.act(Action::Done);
    assert!(game.view().board[usize::from(P0_BENCH)].is_none());

    game.act(Action::EndTurn);
    game.hit(0);
    for _ in 0..3 {
        game.pick_card(duskull);
    }
    let view = game.view();
    for slot in P0_BENCH..P0_BENCH + 3 {
        assert_eq!(
            view.board[usize::from(slot)].as_ref().unwrap().root_def,
            Some(duskull)
        );
    }
    assert!(view.board[usize::from(P0_BENCH + 3)].is_none());
    assert!(!view.own_discard.contains(&duskull));
    assert!(view.own_discard.contains(&abra));
    game.act(Action::EndTurn);
    game.energy(P0_ACTIVE);
    game.hit(1);
    assert_eq!(game.damage(P1_ACTIVE), 30);
}

#[test]
fn cursed_blast_self_kos_both_evolutions_unless_damp_is_in_play() {
    let duskull = id("PRE", "35");
    let dusclops = id("PRE", "36");
    let dusknoir = id("PRE", "37");
    let psyduck = id("ASC", "39");
    let fez = named("Fezandipiti ex");
    let pivot = id("TWM", "80");
    for (host, damage, target) in [(dusclops, 50, P1_ACTIVE), (dusknoir, 130, P1_BENCH)] {
        for damp_owner in [None, Some(Seat::P0), Some(Seat::P1)] {
            let mut game = Game::new([
                &[pivot, duskull, dusclops, dusknoir, psyduck],
                &[fez, fez, psyduck],
            ]);
            game.bench(duskull);
            if damp_owner == Some(Seat::P0) {
                game.bench(psyduck);
            }
            game.act(Action::EndTurn);
            game.bench(fez);
            if damp_owner == Some(Seat::P1) {
                game.bench(psyduck);
            }
            game.act(Action::EndTurn);
            game.evolve(dusclops, P0_BENCH);
            if host == dusknoir {
                game.act(Action::EndTurn);
                game.act(Action::EndTurn);
                game.evolve(dusknoir, P0_BENCH);
            }

            let action = Action::UseAbility { slot: P0_BENCH };
            assert_eq!(game.legal(action), damp_owner.is_none());
            if damp_owner.is_none() {
                game.act(action);
                assert!(!game.legal(Action::ChooseSlot { slot: P0_ACTIVE }));
                game.slot(target);
                assert_eq!(game.damage(target), damage);
            } else {
                assert_eq!(game.damage(target), 0);
            }
            let view = game.view();
            assert_eq!(
                view.board[usize::from(P0_BENCH)].is_none(),
                damp_owner.is_none()
            );
            assert_eq!(
                view.opp_prizes_len,
                if damp_owner.is_none() { 5 } else { 6 }
            );
            for card in [duskull, host] {
                assert_eq!(view.own_discard.contains(&card), damp_owner.is_none());
            }
        }
    }
}

#[test]
fn shadow_bind_locks_the_defender_for_one_turn() {
    let duskull = id("PRE", "35");
    let dusclops = id("PRE", "36");
    let dusknoir = id("PRE", "37");
    let fez = named("Fezandipiti ex");
    let pivot = id("TWM", "80");
    let mut game = Game::new([&[duskull, dusclops, dusknoir], &[fez, pivot]]);
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.bench(pivot);
    game.energy(P1_ACTIVE);
    game.act(Action::EndTurn);
    game.evolve(dusclops, P0_ACTIVE);
    game.energy(P0_ACTIVE);
    game.hit(0);
    assert_eq!(game.damage(P1_ACTIVE), 50);
    let retreat = Action::Retreat {
        bench_slot: P1_BENCH,
    };
    assert!(game.legal(retreat));
    game.act(Action::EndTurn);
    game.evolve(dusknoir, P0_ACTIVE);
    assert!(!game.legal(Action::Attack { attack_idx: 0 }));
    game.energy(P0_ACTIVE);
    game.hit(0);
    assert_eq!(game.damage(P1_ACTIVE), 200);
    assert!(!game.legal(retreat));
    game.act(Action::EndTurn);
    game.act(Action::EndTurn);
    assert!(game.legal(retreat));
}

#[test]
fn fairy_zone_doubles_full_moon_rondo_against_opposing_dragapult_only() {
    let clefairy = id("JTG", "56");
    let dreepy = named("Dreepy");
    let dragapult = named("Dragapult ex");
    let candy = named("Rare Candy");
    let boss = named("Boss's Orders");
    let abra = id("TWM", "80");
    let mut game = Game::new([
        &[clefairy, dreepy, candy, dragapult],
        &[dreepy, abra, candy, dragapult, boss],
    ]);
    game.bench(dreepy);
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.bench(abra);
    game.energy(P1_ACTIVE);
    game.act(Action::EndTurn);
    game.candy(dragapult, P0_BENCH);
    game.energy(P0_ACTIVE);
    game.act(Action::EndTurn);
    game.candy(dragapult, P1_ACTIVE);
    game.energy(P1_BENCH);
    game.act(Action::EndTurn);

    game.hit(0);
    assert_eq!(game.damage(P1_ACTIVE), 120);
    game.act(Action::Retreat {
        bench_slot: P1_BENCH,
    });
    game.act(Action::PlayTrainer { def_id: boss });
    game.slot(P0_BENCH);
    game.hit(0);
    assert_eq!(game.damage(P0_ACTIVE), 10);
}

#[test]
fn lillies_pearl_reduces_the_attack_ko_award_on_lillies_clefairy_ex() {
    let clefairy = id("JTG", "56");
    let pearl = id("JTG", "151");
    let dreepy = named("Dreepy");
    let dragapult = named("Dragapult ex");
    let candy = named("Rare Candy");
    let fire = named("Fire Energy");
    let fez = named("Fezandipiti ex");
    for attach_pearl in [false, true] {
        let mut game = Game::new([&[dreepy, dragapult, candy, fire], &[clefairy, fez, pearl]]);
        game.act(Action::AttachEnergy {
            def_id: fire,
            slot: P0_ACTIVE,
        });
        game.act(Action::EndTurn);
        game.bench(fez);
        if attach_pearl {
            game.act(Action::AttachTool {
                def_id: pearl,
                slot: P1_ACTIVE,
            });
        }
        game.act(Action::EndTurn);
        game.candy(dragapult, P0_ACTIVE);
        game.energy(P0_ACTIVE);
        game.hit(1);
        for _ in 0..6 {
            game.slot(P1_BENCH);
        }
        game.slot(P1_BENCH);
        let view = game.view();
        assert_eq!(view.own_prizes_len, if attach_pearl { 5 } else { 4 });
        assert!(view.opp_discard.contains(&clefairy));
        assert_eq!(view.opp_discard.contains(&pearl), attach_pearl);
    }
}

#[test]
fn strange_hacking_confuses_and_redistributes_counters_then_psychic_uses_active_energy() {
    let abra = id("TWM", "80");
    let kadabra = named("Kadabra");
    let alakazam = id("TWM", "82");
    let dreepy = named("Dreepy");
    let dragapult = named("Dragapult ex");
    let candy = named("Rare Candy");
    let neo_upper = id("TEF", "162");
    let pivot = named("Dhelmise");
    for move_counters in [false, true] {
        let mut game = Game::new([
            &[abra, kadabra, alakazam],
            &[dreepy, dragapult, candy, pivot, pivot, neo_upper],
        ]);
        game.energy(P0_ACTIVE);
        game.act(Action::EndTurn);
        game.bench(pivot);
        game.bench(pivot);
        game.energy(P1_BENCH);
        game.act(Action::EndTurn);
        game.evolve(kadabra, P0_ACTIVE);
        game.act(Action::ChooseCount { count: 0 });
        game.hit(0);
        game.candy(dragapult, P1_ACTIVE);
        if move_counters {
            game.act(Action::AttachEnergy {
                def_id: neo_upper,
                slot: P1_ACTIVE,
            });
        }
        game.act(Action::EndTurn);
        game.evolve(alakazam, P0_ACTIVE);
        assert!(!game.legal(Action::UseAbility { slot: P0_ACTIVE }));
        game.hit(0);
        assert_eq!(
            game.view().board[usize::from(P1_ACTIVE)]
                .as_ref()
                .unwrap()
                .special_conditions,
            COND_CONFUSED
        );
        assert!(!game.legal(Action::ChooseSlot { slot: P0_ACTIVE }));
        if move_counters {
            for target in [P1_BENCH, P1_BENCH + 1] {
                game.slot(P1_ACTIVE);
                assert!(!game.legal(Action::ChooseSlot { slot: P1_ACTIVE }));
                game.slot(target);
                assert_eq!(game.damage(target), 10);
            }
        }
        game.act(Action::Done);
        let prior_damage = if move_counters { 10 } else { 30 };
        assert_eq!(game.damage(P1_ACTIVE), prior_damage);
        game.act(Action::EndTurn);
        game.hit(1);
        assert_eq!(
            game.damage(P1_ACTIVE),
            prior_damage + if move_counters { 110 } else { 10 }
        );
    }
}

#[test]
fn strange_hacking_can_move_all_256_counters_from_an_expanded_bench() {
    let alakazam = id("TWM", "82");
    let abra = id("TWM", "80");
    let fez = named("Fezandipiti ex");
    let dragapult = named("Dragapult ex");
    let dreepy = named("Dreepy");
    let lucario = named("Mega Lucario ex");
    let riolu = id("PRE", "50");
    let stadium = named("Area Zero Underdepths");
    let energy = named("Psychic Energy");

    // Synthetic position with four 310-damage and four 330-damage sources.
    let alakazam_stack = [(abra, 0)];
    let attack_energy = [(energy, 0)];
    let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
    board[usize::from(P0_ACTIVE)] = SettledBoardSlot {
        root: Some((alakazam, 0)),
        under_evolutions: &alakazam_stack,
        attached_energy: &attack_energy,
        turn_entered: 1,
        ..SettledBoardSlot::default()
    };
    board[usize::from(P1_ACTIVE)].root = Some((fez, 0));
    let dragapult_stack = [(dreepy, 0)];
    let lucario_stack = [(riolu, 0)];
    for (index, slot) in board[usize::from(P1_BENCH)..].iter_mut().enumerate() {
        let (def, stack, damage) = if index < 4 {
            (dragapult, &dragapult_stack, 310)
        } else {
            (lucario, &lucario_stack, 330)
        };
        *slot = SettledBoardSlot {
            root: Some((def, 0)),
            under_evolutions: stack,
            damage,
            turn_entered: 2,
            ..SettledBoardSlot::default()
        };
    }

    let mut p0 = [energy; 60];
    p0[..2].copy_from_slice(&[alakazam, abra]);
    let mut p1 = [energy; 60];
    p1[..2].copy_from_slice(&[fez, stadium]);
    p1[2..6].fill(dragapult);
    p1[6..10].fill(dreepy);
    p1[10..14].fill(lucario);
    p1[14..18].fill(riolu);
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
    let prizes = [(energy, 0); 6];
    let snapshot = SettledMainSnapshot {
        run_seed: 17,
        episode_id: 0,
        turn: 15,
        first_seat: Seat::P0,
        active_seat: Seat::P0,
        flags: [0; 2],
        bench_limit: [5, 8],
        ability_group_used: [0; 2],
        effects: &[],
        stadium: Some((stadium, 0, Seat::P1)),
        stadium_partner: None,
        second_attack_only: false,
        board_slots: &board,
        hand: [&[]; 2],
        discard: [&[]; 2],
        lost: [&[]; 2],
        deck: [&[(energy, 0); 51], &[(energy, 0); 36]],
        prizes: [&prizes; 2],
    };
    let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
    let mut game = Game { spec, state };
    game.hit(0);
    for slot in P1_BENCH..P1_BENCH + 8 {
        for _ in 0..board[usize::from(slot)].damage / 10 {
            game.slot(slot);
            game.slot(P1_ACTIVE);
        }
        assert_eq!(game.damage(slot), 0);
    }
    assert_eq!(game.damage(P1_ACTIVE), 2560);
    game.act(Action::Done);
    game.slot(P1_BENCH);
    assert_eq!(game.view().own_prizes_len, 4);
}
