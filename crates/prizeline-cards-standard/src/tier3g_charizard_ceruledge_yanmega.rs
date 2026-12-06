//! Verified Standard printings for the Charizard / Ceruledge / Yanmega shard.

use crate::{
    CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry,
    author::{CardDraft, attack, pick, plain_attack, prog},
};
use prizeline_core::{CardFilter, Condition, Element, EnergyCost, PickDest, PickZone, RelSeat};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
};

const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const fn fire_creature(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    stage: CreatureStage,
    hp: u16,
    categories: &'static [EffectCategory],
    provenance: CardProvenance,
) -> StandardCardEntry {
    StandardCardEntry {
        canonical_name: name,
        canonical_set: set,
        canonical_number: number,
        supertype: CardSupertype::Creature,
        stage: Some(stage),
        element: Some(ElementType::Fire),
        hp,
        trainer_kind: None,
        energy_kind: None,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_tera: false,
        is_ace_spec: false,
        categories,
        provenance,
    }
}

pub const ENTRIES: &[StandardCardEntry] = &[
    fire_creature(
        "Charmander",
        "ASC",
        "20",
        CreatureStage::Basic,
        80,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/ASC/20",
            "Fire Claws hits for 30 with one Fire and one additional Energy.",
        ),
    ),
    fire_creature(
        "Charmeleon",
        "PFL",
        "12",
        CreatureStage::Stage1,
        110,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/PFL/12",
            "The evolution of Charmander needs one Fire for its 40-damage attack.",
        ),
    ),
    StandardCardEntry {
        canonical_name: "Firebreather",
        canonical_set: "PFL",
        canonical_number: "89",
        supertype: CardSupertype::Trainer,
        stage: None,
        trainer_kind: Some(TrainerKind::Supporter),
        energy_kind: None,
        element: None,
        hp: 0,
        prize_value: 1,
        trait_mask: 0,
        has_rule_box: false,
        is_ace_spec: false,
        is_tera: false,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/89",
            "Choose zero to seven Basic Fire Energy from the deck for the hand. Show each selection and shuffle after the search.",
        ),
    },
    fire_creature(
        "Charcadet",
        "SSP",
        "32",
        CreatureStage::Basic,
        70,
        &[EffectCategory::ActiveAttackDamage],
        verified(
            "https://limitlesstcg.com/cards/SSP/32",
            "Will-O-Wisp hits for 20 with one Fire.",
        ),
    ),
    fire_creature(
        "Charcadet",
        "PBL",
        "11",
        CreatureStage::Basic,
        80,
        &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        verified(
            "https://limitlesstcg.com/cards/PBL/11",
            "Best Punch hits for 40 on heads and has no effect on tails.",
        ),
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let fire = EnergyCost::single(Element::Fire, 1, 0);
    let (retreat, evolves_from, attack) = match (entry.canonical_set, entry.canonical_number) {
        ("ASC", "20") => (
            1,
            None,
            plain_attack(EnergyCost::single(Element::Fire, 1, 1), 30),
        ),
        ("PFL", "12") => (2, Some("Charmander"), plain_attack(fire, 40)),
        ("SSP", "32") => (1, None, plain_attack(fire, 20)),
        ("PBL", "11") => (
            2,
            None,
            attack(fire, 40, |b| {
                b.on_heads(|b| {
                    b.deal_active_damage(40);
                });
            }),
        ),
        ("PFL", "89") => {
            let trainer = prog(|b| {
                b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Element::Fire),
                    0,
                    7,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(RelSeat::Actor);
            });
            return Some(trainer.map(|program| CardDraft {
                trainer: Some(program),
                ..CardDraft::default()
            }));
        }
        _ => return None,
    };
    Some(attack.map(|a| CardDraft {
        retreat,
        weakness: Some(Element::Water),
        evolves_from,
        attacks: vec![a],
        ..CardDraft::default()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        PrintingId, compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
    };
    use prizeline_core::{
        Action, CardDefId, ChanceSpec, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase,
        PlayerView, PublicEvent, Seat, SettledBoardSlot, SettledMainSnapshot, StepOutcome,
        active_slot,
    };
    use prizeline_dsl::{verify_program, verify_ruling_ref};

    const ATTACK: Action = Action::Attack { attack_idx: 0 };

    fn printing(set: &str, number: &str) -> CardDefId {
        CardDefId(resolve_printing(&PrintingId::new(set, number)).unwrap() as u16)
    }

    #[test]
    fn standard_pool_verifies_and_renders_each_printing() {
        let pool = compile_standard_card_pool().unwrap();
        for entry in ENTRIES {
            assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
            verify_ruling_ref(&entry.provenance.ruling).unwrap();
            assert_eq!(
                entry.provenance.ruling.source,
                format!(
                    "https://limitlesstcg.com/cards/{}/{}",
                    entry.canonical_set, entry.canonical_number
                )
            );
            let idx = printing(entry.canonical_set, entry.canonical_number).0 as usize;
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
                id => {
                    let (stage, hp, retreat, damage, coin) = match id {
                        ("ASC", "20") => ("Basic", 80, 1, 30, false),
                        ("PFL", "12") => ("Stage 1", 110, 2, 40, false),
                        ("SSP", "32") => ("Basic", 70, 1, 20, false),
                        ("PBL", "11") => ("Basic", 80, 2, 40, true),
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
        let ssp = &pool.card_defs[printing("SSP", "32").0 as usize];
        let pbl = &pool.card_defs[printing("PBL", "11").0 as usize];
        assert_ne!(ssp.id, pbl.id);
        assert_eq!(ssp.species_id, pbl.species_id);
    }

    fn card(name: &str) -> CardDefId {
        card_def_id(name).unwrap()
    }

    struct Game {
        spec: MatchSpec,
        state: MatchState,
    }

    impl Game {
        // Start in Main with explicit play and hidden zones. Spare cards are in
        // discard so the requested deck can also model an empty or no-hit search.
        fn new(
            active: CardDefId,
            energy: &[CardDefId],
            hand: &[CardDefId],
            deck: &[CardDefId],
        ) -> Self {
            let basic = card("Psychic Energy");
            let defender = card("Latias ex");
            let prizes = [(basic, 0); 6];
            let discards =
                vec![(basic, 0); 60 - 1 - energy.len() - hand.len() - deck.len() - prizes.len()];
            let opp_deck = [(basic, 0); 53];
            let zone = |defs: &[CardDefId]| defs.iter().map(|&id| (id, 0)).collect::<Vec<_>>();
            let (attached, hand, deck) = (zone(energy), zone(hand), zone(deck));
            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
            board[0] = SettledBoardSlot {
                root: Some((active, 0)),
                attached_energy: &attached,
                turn_entered: 1,
                ..SettledBoardSlot::default()
            };
            board[active_slot(Seat::P1)] = SettledBoardSlot {
                root: Some((defender, 0)),
                turn_entered: 1,
                ..SettledBoardSlot::default()
            };
            let mut p0 = vec![active];
            p0.extend(
                attached
                    .iter()
                    .chain(&hand)
                    .chain(&deck)
                    .chain(&prizes)
                    .chain(&discards)
                    .map(|&(id, _)| id),
            );
            let mut p1 = vec![basic; 60];
            p1[0] = defender;
            let pool = compile_standard_card_pool().unwrap();
            let spec = MatchSpec::with_programs(
                FormatConfig::STANDARD_2026_02,
                pool.card_defs,
                pool.programs,
                &p0,
                &p1,
            )
            .unwrap();
            let snapshot = SettledMainSnapshot {
                run_seed: 1,
                episode_id: 0,
                turn: 3,
                first_seat: Seat::P0,
                active_seat: Seat::P0,
                flags: [0; 2],
                bench_limit: [5; 2],
                ability_group_used: [0; 2],
                effects: &[],
                stadium: None,
                stadium_partner: None,
                second_attack_only: false,
                board_slots: &board,
                hand: [&hand, &[]],
                discard: [&discards, &[]],
                lost: [&[]; 2],
                deck: [&deck, &opp_deck],
                prizes: [&prizes; 2],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Self { spec, state }
        }

        fn view(&self) -> PlayerView {
            self.state.player_view(&self.spec, Seat::P0)
        }

        fn act(&mut self, action: Action) -> StepOutcome {
            let result = self.state.apply_action(&self.spec, action).unwrap();
            self.state.verify_invariants().unwrap();
            result
        }

        fn chance(&mut self, outcome: u16) {
            self.state.apply_chance(&self.spec, outcome).unwrap();
            self.state.verify_invariants().unwrap();
        }

        fn damage(&self) -> u16 {
            self.view().board[active_slot(Seat::P1)]
                .as_ref()
                .unwrap()
                .damage
        }
    }

    #[test]
    fn charmander_and_charmeleon_have_distinct_costs_and_can_evolve_in_play() {
        let basic = printing("ASC", "20");
        let evolution = printing("PFL", "12");
        let fire = card("Fire Energy");
        let psychic = card("Psychic Energy");
        let mut game = Game::new(basic, &[fire], &[evolution], &[]);
        assert!(!game.view().legal_actions.contains(&ATTACK));
        game.act(Action::Evolve {
            def_id: evolution,
            slot: 0,
        });
        assert_eq!(
            game.view().board[0].as_ref().unwrap().under_evolutions,
            [basic]
        );
        game.act(ATTACK);
        assert_eq!(game.damage(), 40);

        let mut game = Game::new(basic, &[fire, psychic], &[], &[]);
        game.act(ATTACK);
        assert_eq!(game.damage(), 30);
        let mut game = Game::new(basic, &[psychic, psychic], &[evolution], &[]);
        assert!(!game.view().legal_actions.contains(&ATTACK));
        game.act(Action::Evolve {
            def_id: evolution,
            slot: 0,
        });
        assert!(!game.view().legal_actions.contains(&ATTACK));
    }

    #[test]
    fn charcadet_printings_attack_with_different_damage_and_chance() {
        let fire = card("Fire Energy");
        let ssp = printing("SSP", "32");
        let pbl = printing("PBL", "11");
        let mut game = Game::new(ssp, &[fire], &[], &[]);
        game.act(ATTACK);
        assert_eq!(game.damage(), 20);
        for (coin, expected) in [(0, 0), (1, 40)] {
            let mut game = Game::new(pbl, &[fire], &[], &[]);
            assert_eq!(
                game.act(ATTACK),
                StepOutcome::Chance {
                    spec: ChanceSpec::FairCoin,
                    outcomes: 2
                }
            );
            game.chance(coin);
            assert_eq!(game.damage(), expected);
        }
        for active in [ssp, pbl] {
            let game = Game::new(active, &[card("Psychic Energy")], &[], &[]);
            assert!(!game.view().legal_actions.contains(&ATTACK));
        }
    }

    #[test]
    fn firebreather_reveals_only_chosen_basic_fire_then_shuffles_even_when_declined() {
        let active = printing("SSP", "32");
        let supporter = printing("PFL", "89");
        let fire = card("Fire Energy");
        let play = Action::PlayTrainer { def_id: supporter };
        let choose = Action::ChooseCardDef { def_id: fire };
        let mut deck = vec![fire; 8];
        deck.extend([active, card("Psychic Energy"), card("Ignition Energy")]);
        for count in [0, 3, 7] {
            let mut game = Game::new(active, &[], &[supporter, supporter], &deck);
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
        let supporter = printing("PFL", "89");
        let active = printing("SSP", "32");
        let play = Action::PlayTrainer { def_id: supporter };
        let game = Game::new(active, &[], &[supporter], &[]);
        assert!(!game.view().legal_actions.contains(&play));
        let mut game = Game::new(active, &[], &[supporter], &[active, card("Psychic Energy")]);
        game.act(play);
        assert_eq!(game.view().legal_actions, [Action::Done]);
        game.act(Action::Done);
        game.chance(0);
        assert_eq!(game.view().phase, Phase::Main);
        assert!(game.view().own_hand.is_empty());
        assert_eq!(game.view().own_deck_len, 2);
    }
}
