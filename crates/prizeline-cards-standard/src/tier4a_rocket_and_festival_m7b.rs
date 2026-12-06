//! Standard printings for the Rocket and Festival M7b shard.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog},
    traits::{TRAIT_FESTIVAL, TRAIT_TEAM_ROCKET},
};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat::Actor, spec::EnergyProvision,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory as Effect, ElementType, EnergyKind,
    RulingRef, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const BASE: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: None,
    element: None,
    trainer_kind: None,
    energy_kind: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: verified("", ""),
};
const TRAINER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    ..BASE
};

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_set: "DRI",
        canonical_number: "182",
        canonical_name: "Team Rocket's Energy",
        supertype: CardSupertype::Energy,
        energy_kind: Some(EnergyKind::Special),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[Effect::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/182",
            "Only a Rocket host can keep this attachment. Its two units can pay Psychic, Darkness, or a mix of both.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_set: "TWM",
        canonical_number: "15",
        canonical_name: "Thwackey",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[Effect::DeckSearchAndShuffle, Effect::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/15",
            "Each copy can privately tutor one card per turn while its Active has a working Festival Lead. Two Grass pay for a 50-damage hit.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_set: "POR",
        canonical_number: "77",
        canonical_name: "Lumiose City",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/77",
            "Either player may use their turn's Stadium action to recruit a Basic into an open Bench slot. The search shuffles and ends the turn even on a miss.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_set: "DLR",
        canonical_number: "101",
        canonical_name: "Tasty Rice Ball",
        trainer_kind: Some(TrainerKind::Item),
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/101",
            "The Active recovers 30 plus 30 for each earlier copy in its owner's discard. The resolving Item contributes only the base heal.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_set: "SCR",
        canonical_number: "136",
        canonical_name: "Grand Tree",
        trainer_kind: Some(TrainerKind::Stadium),
        is_ace_spec: true,
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/136",
            "Once per player's turn, search for a Stage 1 for an eligible Basic. A successful evolution permits a second search for its Stage 2 on the same slot. Shuffle once at the end.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_set: "JTG",
        canonical_number: "156",
        canonical_name: "Redeemable Ticket",
        trainer_kind: Some(TrainerKind::Item),
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/156",
            "Randomize the remaining prizes as a group below the deck, then rebuild the same number of face-down prizes from the top.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_set: "WHT",
        canonical_number: "45",
        canonical_name: "Jellicent ex",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        prize_value: 2,
        has_rule_box: true,
        categories: &[Effect::ActiveAttackDamage, Effect::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/WHT/45",
            "Its Active ability bars opposing hand plays of Items and Tools. Two surplus Energy units increase its attack from 80 to 160.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_set: "PFL",
        canonical_number: "25",
        canonical_name: "Mamoswine",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Water),
        hp: 180,
        categories: &[Effect::ActiveAttackDamage, Effect::EnergyRemoval],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/25",
            "The first attack hits for 120, doubled if it removes a Stadium. The second hits for 200 and sheds attachments covering two Energy units.",
        ),
        ..BASE
    },
    StandardCardEntry {
        canonical_set: "DRI",
        canonical_number: "178",
        canonical_name: "Team Rocket's Transceiver",
        trainer_kind: Some(TrainerKind::Item),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[Effect::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/178",
            "Search the deck for up to one Team Rocket Supporter, reveal it to hand, then shuffle.",
        ),
        ..TRAINER
    },
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    build(entry).transpose()
}

fn build(entry: &StandardCardEntry) -> Result<Option<CardDraft>, BuildError> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal, Psychic, Water};
    let draft = match (entry.canonical_set, entry.canonical_number) {
        ("DRI", "182") => CardDraft {
            energy_provision: EnergyProvision::TraitRestrictedDual {
                trait_mask: TRAIT_TEAM_ROCKET,
                elem_a: Psychic,
                elem_b: Darkness,
            },
            ..Default::default()
        },
        ("TWM", "15") => CardDraft {
            evolves_from: Some("Grookey"),
            weakness: Some(Fire),
            retreat: 2,
            ability: Some(ability(None, false, |b| {
                b.preconditions([
                    Condition::OwnActiveHasAbilityWithTrait(TRAIT_FESTIVAL),
                    Condition::DeckNonEmpty(Actor),
                ]);
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::Any,
                    1,
                    1,
                    PickDest::ActorHand,
                    false,
                );
                b.shuffle_deck(Actor);
            })?),
            attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 50)?],
            ..Default::default()
        },
        ("POR", "77") => CardDraft {
            stadium_ability: Some(ability(None, false, |b| {
                b.preconditions([
                    Condition::HasBenchSpace(Actor),
                    Condition::DeckNonEmpty(Actor),
                ]);
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicCreature { max_hp: None },
                    0,
                    1,
                    PickDest::ActorBench,
                    false,
                );
                b.shuffle_deck(Actor).end_turn_after_effect();
            })?),
            ..Default::default()
        },
        ("DLR", "101") => CardDraft {
            trainer: Some(prog(|b| {
                b.precondition(Condition::OwnActiveMatches(BoardFilter::Damaged))
                    .heal_active_per_discarded_copy(30, 30);
            })?),
            ..Default::default()
        },
        ("SCR", "136") => CardDraft {
            stadium_ability: Some(ability(None, false, |b| {
                b.precondition(Condition::CanSearchAndEvolveFromDeck)
                    .search_and_evolve_from_deck();
            })?),
            ..Default::default()
        },
        ("JTG", "156") => CardDraft {
            trainer: Some(prog(|b| {
                b.replace_prizes_from_deck();
            })?),
            ..Default::default()
        },
        ("WHT", "45") => CardDraft {
            evolves_from: Some("Frillish"),
            weakness: Some(Darkness),
            resistance: Some(Fighting),
            retreat: 3,
            passive: PassiveEffect::LockOppItemsAndToolsWhileActive,
            attacks: vec![attack(EnergyCost::single(Psychic, 1, 1), 80, |b| {
                b.if_else(
                    Condition::HostExtraEnergyAtLeast(2),
                    |b| {
                        b.deal_active_damage(160);
                    },
                    |b| {
                        b.deal_active_damage(80);
                    },
                );
            })?],
            ..Default::default()
        },
        ("PFL", "25") => CardDraft {
            evolves_from: Some("Piloswine"),
            weakness: Some(Metal),
            retreat: 4,
            attacks: vec![
                attack(cost_c(3), 120, |b| {
                    b.if_else(
                        Condition::StadiumInPlay,
                        |b| {
                            b.deal_active_damage(240).discard_stadium();
                        },
                        |b| {
                            b.deal_active_damage(120);
                        },
                    );
                })?,
                attack(EnergyCost::single(Water, 1, 3), 200, |b| {
                    b.deal_active_damage(200).discard_host_energy_by_units(2);
                })?,
            ],
            ..Default::default()
        },
        ("DRI", "178") => CardDraft {
            trainer: Some(prog(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor));
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    b.shuffle_deck(Actor);
                });
            })?),
            ..Default::default()
        },
        _ => return Ok(None),
    };
    Ok(Some(draft))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
        Seat, SettledBoardSlot, SettledMainSnapshot, active_slot,
    };

    const OPP: usize = active_slot(Seat::P1);
    const STADIUM_ACTION: Action = Action::UseAbility { slot: u8::MAX };
    type Card = (CardDefId, i32);

    fn card(name: &str) -> Card {
        (
            card_def_id(name).unwrap_or_else(|| panic!("missing fixture card {name}")),
            0,
        )
    }
    fn slot<'a>(name: &str, energies: &'a [Card]) -> SettledBoardSlot<'a> {
        SettledBoardSlot {
            root: Some(card(name)),
            attached_energy: energies,
            turn_entered: 1,
            ..Default::default()
        }
    }
    fn play(name: &str) -> Action {
        Action::PlayTrainer {
            def_id: card(name).0,
        }
    }
    fn choose(name: &str) -> Action {
        Action::ChooseCardDef {
            def_id: card(name).0,
        }
    }

    struct Position<'a> {
        board: [SettledBoardSlot<'a>; MAX_BOARD_SLOTS],
        hand: Vec<Card>,
        deck: Vec<Card>,
        discard: Vec<Card>,
        prizes: Vec<Card>,
        stadium: Option<Card>,
        turn: u16,
    }

    impl<'a> Position<'a> {
        fn new(active: &str, opponent: &str) -> Self {
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            board[0] = slot(active, &[]);
            board[OPP] = slot(opponent, &[]);
            Self {
                board,
                turn: 3,
                stadium: None,
                hand: vec![],
                discard: vec![],
                deck: vec![
                    card("Water Energy"),
                    card("Grass Energy"),
                    card("Psychic Energy"),
                ],
                prizes: vec![card("Grookey"), card("Smoliv")],
            }
        }

        fn game(&self) -> Game {
            let pool = compile_standard_card_pool().unwrap();
            let format = FormatConfig::STANDARD_2026_02;
            let filler = card("Psychic Energy");
            let opp_deck = [filler; 5];
            let mut discard = [self.discard.clone(), vec![]];
            let decks: [Vec<CardDefId>; 2] = std::array::from_fn(|i| {
                let slots = &self.board[i * OPP..(i + 1) * OPP];
                let mut cards: Vec<Card> = slots
                    .iter()
                    .flat_map(|s| s.root.iter().chain(s.attached_energy))
                    .copied()
                    .collect();
                if i == 0 {
                    cards.extend(&self.hand);
                    cards.extend(&self.deck);
                } else {
                    cards.extend(opp_deck);
                    cards.extend(self.stadium);
                }
                cards.extend(&self.prizes);
                // Keep the supplied deck order and length exact, including short decks.
                discard[i].resize(format.deck_size_per_seat as usize - cards.len(), filler);
                cards.extend(&discard[i]);
                cards.into_iter().map(|c| c.0).collect()
            });
            let spec = MatchSpec::with_programs(
                format,
                pool.card_defs,
                pool.programs,
                &decks[0],
                &decks[1],
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 19,
                episode_id: 0,
                turn: self.turn,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: self.stadium.map(|c| (c.0, c.1, Seat::P1)),
                stadium_partner: None,
                second_attack_only: false,
                board_slots: &self.board,
                hand: [&self.hand, &[]],
                discard: [&discard[0], &discard[1]],
                lost: [&[]; 2],
                deck: [&self.deck, &opp_deck],
                prizes: [&self.prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Game { state, spec }
        }
    }

    struct Game {
        state: MatchState,
        spec: MatchSpec,
    }
    impl Game {
        fn act(&mut self, action: Action) {
            self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }
        fn legal(&self, action: Action) -> bool {
            self.state.legal_actions(&self.spec).contains(&action)
        }
        fn shuffle(&mut self) {
            assert_eq!(self.state.phase(), Phase::AwaitChance);
            self.state.apply_chance(&self.spec, 0).unwrap();
            self.state.verify_invariants().unwrap();
        }
        fn damage(&self, index: usize) -> u16 {
            self.view().board[index].as_ref().unwrap().damage
        }
    }

    #[test]
    fn printings_are_verified_and_resolve_to_the_existing_evolution_bases() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            let id = resolve_printing(&PrintingId::new(
                entry.canonical_set,
                entry.canonical_number,
            ))
            .unwrap();
            assert_eq!(card(entry.canonical_name).0, pool.card_defs[id].id);
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
        }
        let def = |name| &pool.card_defs[usize::from(card(name).0.0)];
        for (evolved, base) in [
            ("Thwackey", "Grookey"),
            ("Mamoswine", "Piloswine"),
            ("Jellicent ex", "Frillish"),
        ] {
            assert_eq!(
                def(evolved).evolves_from_species,
                Some(def(base).species_id)
            );
        }
        assert!(def("Grand Tree").is_ace_spec);
        assert!(def("Jellicent ex").has_rule_box);
        assert_eq!(def("Jellicent ex").prize_value, 2);
    }

    #[test]
    fn rocket_energy_restricts_attachment_and_shares_two_units() {
        use Element::{Darkness, Psychic, Water};
        let mut pos = Position::new("Team Rocket's Chingling", "Grookey");
        pos.board[1] = slot("Frillish", &[]);
        let energy = card("Team Rocket's Energy");
        pos.hand.push(energy);
        let attach = |slot| Action::AttachEnergy {
            def_id: energy.0,
            slot,
        };
        let mut game = pos.game();
        assert!(!game.legal(attach(1)));
        game.act(attach(0));
        let pool = game.state.attached_energy_pool(&game.spec, 0);
        for cost in [
            EnergyCost::dual(Psychic, 1, Darkness, 1, 0),
            EnergyCost::single(Darkness, 2, 0),
            EnergyCost::single(Psychic, 2, 0),
            cost_c(2),
        ] {
            assert!(cost.is_satisfied_by_pool(&pool));
        }
        for cost in [
            cost_c(3),
            EnergyCost::single(Water, 1, 0),
            EnergyCost::dual(Darkness, 1, Psychic, 1, 1),
        ] {
            assert!(!cost.is_satisfied_by_pool(&pool));
        }
    }

    #[test]
    fn thwackey_tutor_requires_a_working_festival_active_and_is_once_per_copy() {
        let mut pos = Position::new("Grookey", "Grookey");
        pos.board[1] = slot("Thwackey", &[]);
        pos.board[2] = slot("Thwackey", &[]);
        pos.board[3] = slot("Dipplin", &[]);
        let first = Action::UseAbility { slot: 1 };
        let second = Action::UseAbility { slot: 2 };
        assert!(!pos.game().legal(first));
        pos.board[0] = slot("Seaking", &[]);
        pos.board[OPP] = slot("Flutter Mane", &[]);
        assert!(!pos.game().legal(first));
        pos.board[OPP] = slot("Grookey", &[]);
        let mut game = pos.game();
        game.act(first);
        assert!(!game.legal(Action::Done));
        game.act(choose("Psychic Energy"));
        game.shuffle();
        assert_eq!(game.view().own_hand, [card("Psychic Energy").0]);
        assert!(
            game.state
                .player_view(&game.spec, Seat::P1)
                .opp_revealed_hand
                .is_empty()
        );
        assert!(!game.legal(first));
        assert!(game.legal(second));
        pos.deck.clear();
        assert!(!pos.game().legal(first));
    }

    #[test]
    fn lumiose_benches_only_a_basic_and_ends_the_searchers_turn_even_on_a_miss() {
        let mut pos = Position::new("Grookey", "Frillish");
        pos.stadium = Some(card("Lumiose City"));
        pos.deck = vec![card("Smoliv"), card("Thwackey")];
        for recruit in [false, true] {
            let mut game = pos.game();
            game.act(STADIUM_ACTION);
            assert!(!game.legal(choose("Thwackey")));
            game.act(if recruit {
                choose("Smoliv")
            } else {
                Action::Done
            });
            game.shuffle();
            let view = game.view();
            assert_eq!(view.active_seat, Seat::P1);
            assert_eq!(
                view.board[1].as_ref().and_then(|s| s.root_def),
                recruit.then(|| card("Smoliv").0)
            );
            assert_eq!(view.own_deck_len, 2 - u8::from(recruit));
            assert!(game.legal(STADIUM_ACTION));
        }
        pos.board[1..=5].fill(slot("Smoliv", &[]));
        assert!(!pos.game().legal(STADIUM_ACTION));
    }

    #[test]
    fn rice_ball_counts_only_prior_copies_and_never_heals_the_bench() {
        let rice = card("Tasty Rice Ball");
        let mut pos = Position::new("Mamoswine", "Grookey");
        pos.board[1] = slot("Thwackey", &[]);
        pos.board[1].damage = 40;
        pos.hand = vec![rice; 2];
        assert!(!pos.game().legal(play("Tasty Rice Ball")));
        pos.board[0].damage = 100;
        for (prior, remaining) in [(0, 70), (1, 40), (2, 10), (3, 0)] {
            pos.discard = vec![rice; prior];
            pos.hand = vec![rice; (4 - prior).min(2)];
            let mut game = pos.game();
            game.act(play("Tasty Rice Ball"));
            assert_eq!(game.damage(0), remaining);
            assert_eq!(game.damage(1), 40);
            assert_eq!(
                game.view()
                    .own_discard
                    .iter()
                    .filter(|&&d| d == rice.0)
                    .count(),
                prior + 1
            );
        }
    }

    #[test]
    fn grand_tree_searches_one_eligible_lineage_and_allows_stopping_at_either_stage() {
        let mut pos = Position::new("Swinub", "Grookey");
        pos.board[1] = slot("Swinub", &[]);
        pos.board[1].turn_entered = 3;
        pos.stadium = Some(card("Grand Tree"));
        pos.deck = vec![card("Piloswine"), card("Mamoswine"), card("Thwackey")];
        for depth in 0..=2 {
            let mut game = pos.game();
            game.act(STADIUM_ACTION);
            assert!(!game.legal(choose("Thwackey")));
            assert!(!game.legal(choose("Mamoswine")));
            if depth > 0 {
                game.act(choose("Piloswine"));
                assert_eq!(game.view().legal_actions, [Action::ChooseSlot { slot: 0 }]);
                game.act(Action::ChooseSlot { slot: 0 });
            }
            game.act(if depth == 2 {
                choose("Mamoswine")
            } else {
                Action::Done
            });
            game.shuffle();
            let view = game.view();
            assert_eq!(
                view.board[0].as_ref().unwrap().root_def,
                Some(card(["Swinub", "Piloswine", "Mamoswine"][depth]).0)
            );
            assert_eq!(
                view.board[0].as_ref().unwrap().under_evolutions.len(),
                depth
            );
            assert_eq!(
                view.board[1].as_ref().unwrap().root_def,
                Some(card("Swinub").0)
            );
            assert!(!game.legal(STADIUM_ACTION));
        }
        pos.board[0].turn_entered = 3;
        assert!(!pos.game().legal(STADIUM_ACTION));
        pos.turn = 1;
        pos.board[0].turn_entered = 0;
        pos.board[1] = SettledBoardSlot::default();
        assert!(!pos.game().legal(STADIUM_ACTION));
    }

    #[test]
    fn ticket_splits_known_old_prizes_between_short_deck_and_new_prizes_privately() {
        let mut pos = Position::new("Seaking", "Grookey");
        pos.board[1] = slot("Thwackey", &[]);
        pos.deck = vec![card("Redeemable Ticket"), card("Water Energy")];
        let mut game = pos.game();
        game.act(Action::UseAbility { slot: 1 });
        game.act(choose("Redeemable Ticket"));
        game.shuffle();
        assert_eq!(
            game.view().own_deck_known_multiset,
            [card("Water Energy").0]
        );
        game.act(play("Redeemable Ticket"));
        game.shuffle();
        let view = game.view();
        assert_eq!((view.own_deck_len, view.own_prizes_len), (1, 2));
        assert_eq!(view.active_seat, Seat::P0);
        let groups = &view.mixed_prize_groups[0];
        assert_eq!(groups.len(), 1);
        assert_eq!((groups[0].deck, groups[0].prizes), ((0, 1), (1, 1)));
        let mut old_prizes = pos.prizes.iter().map(|c| c.0).collect::<Vec<_>>();
        old_prizes.sort();
        assert_eq!(groups[0].members, old_prizes);
        assert!(view.own_deck_known_multiset.is_empty());
        let opponent = game.state.player_view(&game.spec, Seat::P1);
        assert!(opponent.known_prizes[0].is_empty() && opponent.mixed_prize_groups[0].is_empty());
    }

    #[test]
    fn jellicent_lock_follows_the_active_and_power_press_counts_surplus_units() {
        let mut pos = Position::new("Grookey", "Jellicent ex");
        pos.hand = vec![
            card("Redeemable Ticket"),
            card("Hero's Cape"),
            card("Grand Tree"),
        ];
        let tool = Action::AttachTool {
            def_id: card("Hero's Cape").0,
            slot: 0,
        };
        let game = pos.game();
        assert!(!game.legal(play("Redeemable Ticket")));
        assert!(!game.legal(tool));
        assert!(game.legal(play("Grand Tree")));
        pos.board.swap(OPP, OPP + 1);
        pos.board[OPP] = slot("Mamoswine", &[]);
        let game = pos.game();
        assert!(game.legal(play("Redeemable Ticket")) && game.legal(tool));
        let psychic = card("Psychic Energy");
        for (energy, damage) in [
            (vec![psychic; 2], 80),
            (vec![psychic; 3], 80),
            (vec![psychic, card("Ignition Energy")], 160),
        ] {
            let mut pos = Position::new("Jellicent ex", "Mamoswine");
            pos.board[0].attached_energy = &energy;
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), damage);
        }
    }

    #[test]
    fn mamoswine_wreck_checks_the_stadium_before_discarding_it() {
        let energy = [card("Ignition Energy")];
        let mut pos = Position::new("Mamoswine", "Jellicent ex");
        pos.board[0].attached_energy = &energy;
        for stadium in [None, Some(card("Grand Tree"))] {
            pos.stadium = stadium;
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 0 });
            assert_eq!(game.damage(OPP), if stadium.is_some() { 240 } else { 120 });
            assert!(game.view().stadium.is_none());
            assert_eq!(
                game.view().opp_discard.contains(&card("Grand Tree").0),
                stadium.is_some()
            );
        }
    }

    #[test]
    fn blizzard_edge_spends_two_units_with_one_multi_unit_card_or_two_singles() {
        let water = card("Water Energy");
        let ignition = card("Ignition Energy");
        for (energy, payment, left) in [
            (vec![water, ignition], vec![ignition], vec![water.0]),
            (vec![water; 4], vec![water; 2], vec![water.0; 2]),
        ] {
            let mut pos = Position::new("Mamoswine", "Jellicent ex");
            pos.board[0].attached_energy = &energy;
            let mut game = pos.game();
            game.act(Action::Attack { attack_idx: 1 });
            assert_eq!(game.damage(OPP), 200);
            for (i, energy) in payment.iter().enumerate() {
                assert_eq!(game.view().remaining_energy_units, Some(2 - i as u8));
                assert!(!game.legal(Action::Done));
                game.act(Action::ChooseCardDef { def_id: energy.0 });
            }
            if payment == [ignition] {
                assert_eq!(game.view().remaining_energy_units, Some(0));
                game.act(Action::Done);
            }
            assert_eq!(game.view().active_seat, Seat::P1);
            assert_eq!(game.view().board[0].as_ref().unwrap().attached_energy, left);
        }
    }

    #[test]
    fn rocket_transceiver_fetches_rocket_supporters_and_skips_others() {
        let transceiver = card("Team Rocket's Transceiver");
        let petrel = card("Team Rocket's Petrel");
        let boss = card("Boss's Orders");
        let mut pos = Position::new("Grookey", "Grookey");
        pos.hand = vec![transceiver];
        pos.deck = vec![petrel, boss];
        let mut game = pos.game();
        game.act(Action::PlayTrainer { def_id: transceiver.0 });
        assert!(game.legal(Action::ChooseCardDef { def_id: petrel.0 }));
        assert!(!game.legal(Action::ChooseCardDef { def_id: boss.0 }));
        assert!(game.legal(Action::Done));
        game.act(Action::ChooseCardDef { def_id: petrel.0 });
        assert_eq!(game.view().own_hand, vec![petrel.0]);
    }
}
