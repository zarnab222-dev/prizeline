//! Verified Standard printings for the Charizard / Ceruledge / Yanmega shard.

use crate::{verified};
use crate::{
    CardProvenance, PrintingAlias, StandardCardEntry,
    author::{AbilityDraft, CardDraft, attack, pick, plain_attack, prog, trigger},
    traits::{TRAIT_MEGA, TRAIT_TERA},
};
use prizeline_core::bytecode::DamageScale;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, TrainerKind,
};


const fn fire_creature(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    stage: CreatureStage,
    hp: u16,
    categories: &'static [EffectCategory],
    provenance: CardProvenance,
) -> StandardCardEntry {
    creature(
        name,
        set,
        number,
        stage,
        ElementType::Fire,
        hp,
        categories,
        provenance,
    )
}

#[allow(clippy::too_many_arguments)]
const fn creature(
    name: &'static str,
    set: &'static str,
    number: &'static str,
    stage: CreatureStage,
    element: ElementType,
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
        element: Some(element),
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

const FIREBREATHER: StandardCardEntry = StandardCardEntry {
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
};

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
    FIREBREATHER,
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
    fire_creature(
        "Charmander",
        "PFL",
        "11",
        CreatureStage::Basic,
        80,
        &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        verified(
            "https://limitlesstcg.com/cards/PFL/11",
            "Retreats for free while no Energy is attached; one Fire pays for a 20-damage hit.",
        ),
    ),
    StandardCardEntry {
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        ..fire_creature(
            "Mega Charizard X ex",
            "PFL",
            "13",
            CreatureStage::Stage2,
            360,
            &[
                EffectCategory::ActiveAttackDamage,
                EffectCategory::EnergyRemoval,
            ],
            verified(
                "https://limitlesstcg.com/cards/PFL/13",
                "Mega Evolution ex (three Prizes). Two Fire: the attacker may throw away any number of Fire-providing Energy cards from anywhere on its own board, scoring 90 per card thrown away.",
            ),
        )
    },
    StandardCardEntry {
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        ..fire_creature(
            "Mega Charizard Y ex",
            "ASC",
            "22",
            CreatureStage::Stage2,
            360,
            &[
                EffectCategory::ActiveAttackDamage,
                EffectCategory::BenchSnipeDamage,
                EffectCategory::EnergyRemoval,
            ],
            verified(
                "https://limitlesstcg.com/cards/ASC/22",
                "Mega Evolution ex (three Prizes). Two Fire plus one more: pay three Energy units off the attacker, then hit any single opposing creature for 280; Weakness and Resistance only count against the Active.",
            ),
        )
    },
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..fire_creature(
            "Oricorio ex",
            "PFL",
            "18",
            CreatureStage::Basic,
            190,
            &[EffectCategory::ActiveAttackDamage],
            verified(
                "https://limitlesstcg.com/cards/PFL/18",
                "ex (two Prizes). With a Fire Mega Evolution ex on its owner's board, its Ability may be used any number of times a turn to put one Basic Fire Energy from hand on a Benched Fire creature. Two Fire plus one more hit for 110.",
            ),
        )
    },
    StandardCardEntry {
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        ..fire_creature(
            "Ceruledge ex",
            "SSP",
            "36",
            CreatureStage::Stage1,
            270,
            &[
                EffectCategory::PreventBenchAttackDamage,
                EffectCategory::ActiveAttackDamage,
                EffectCategory::EnergyRemoval,
            ],
            verified(
                "https://limitlesstcg.com/cards/SSP/36",
                "Tera ex (two Prizes), shielded from all attack damage on the Bench. One Fire scores 30 plus 20 per Energy card in its owner's discard; Fire, Psychic and Metal score 280 and then strip every Energy off the attacker.",
            ),
        )
    },
    StandardCardEntry {
        canonical_name: "Carmine",
        canonical_set: "TWM",
        canonical_number: "145",
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/145",
            "Supporter that is legal on the very first turn of the player who starts. Its player throws away the rest of their hand, then draws five.",
        ),
        ..FIREBREATHER
    },
    creature(
        "Yanma",
        "DRI",
        "2",
        CreatureStage::Basic,
        ElementType::Grass,
        70,
        &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        verified(
            "https://limitlesstcg.com/cards/DRI/2",
            "One Colorless forces the opposing Active to the Bench with the opponent picking its replacement; Grass plus one more hits for 30.",
        ),
    ),
    StandardCardEntry {
        prize_value: 2,
        has_rule_box: true,
        ..creature(
            "Yanmega ex",
            "DRI",
            "3",
            CreatureStage::Stage1,
            ElementType::Grass,
            280,
            &[
                EffectCategory::ReactiveTrigger,
                EffectCategory::DeckSearchAndShuffle,
                EffectCategory::ActiveAttackDamage,
            ],
            verified(
                "https://limitlesstcg.com/cards/DRI/3",
                "ex (two Prizes). Once a turn, on moving up from its owner's Bench to Active, it may pull up to three Basic Grass Energy from the deck onto itself before a shuffle. Three Grass plus one more hit for 210 and shift three Energy units onto one Benched ally.",
            ),
        )
    },
    fire_creature(
        "Scorbunny",
        "MEG",
        "26",
        CreatureStage::Basic,
        70,
        &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        verified(
            "https://limitlesstcg.com/cards/MEG/26",
            "Basic Fire creature (70 HP, Water weakness, retreat 1). One Colorless flips a coin and deals 30 to the opposing Active only on heads.",
        ),
    ),
    fire_creature(
        "Raboot",
        "MEG",
        "27",
        CreatureStage::Stage1,
        100,
        &[EffectCategory::BenchSnipeDamage],
        verified(
            "https://limitlesstcg.com/cards/MEG/27",
            "Stage 1 Fire creature evolving from Scorbunny (100 HP, Water weakness, retreat 1). One Colorless deals 40 damage to one chosen opposing creature (applying Weakness/Resistance only to the Active).",
        ),
    ),
];

pub const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    if let Some(draft) = author_m7b_printing(entry) {
        return Some(draft);
    }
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
        ("MEG", "26") => (
            1,
            None,
            attack(EnergyCost::colorless(1), 30, |b| {
                b.on_heads(|b| {
                    b.deal_active_damage(30);
                });
            }),
        ),
        ("MEG", "27") => (
            1,
            Some("Scorbunny"),
            attack(EnergyCost::colorless(1), 40, |b| {
                b.bench_snipe_damage(40);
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

/// Discarding "any amount" is bounded only by the board, so the loop ceiling is the VM maximum.
const ANY_AMOUNT: u8 = u8::MAX;

/// Printings that depend on the `M7b` primitives (energy units, bench-to-active triggers,
/// unlimited abilities, first-turn Supporters, and three-element costs).
fn author_m7b_printing(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fire, Grass, Metal, Psychic};
    let build = || -> Result<Option<CardDraft>, BuildError> {
        let fire_mega = BoardFilter::HasTraitAndElement(TRAIT_MEGA, Fire);
        let draft = match (entry.canonical_set, entry.canonical_number) {
            ("PFL", "11") => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                passive: PassiveEffect::ZeroRetreatIfNoEnergy,
                attacks: vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?],
                ..CardDraft::default()
            },
            ("PFL", "13") => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                evolves_from: Some("Charmeleon"),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 0), 0, |b| {
                    b.discard_own_board_energy_filtered(
                        CardFilter::EnergyProviding(Fire),
                        BoardFilter::Any,
                        0,
                        ANY_AMOUNT,
                    )
                    .deal_scaled_damage(0, 90, DamageScale::LastCount, false);
                })?],
                ..CardDraft::default()
            },
            ("ASC", "22") => CardDraft {
                weakness: Some(Element::Water),
                retreat: 1,
                evolves_from: Some("Charmeleon"),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 1), 280, |b| {
                    b.bench_snipe_filtered(280, BoardFilter::Any, false, 1)
                        .discard_host_energy_by_units(3);
                })?],
                ..CardDraft::default()
            },
            ("PFL", "18") => {
                let bench_fire = BoardFilter::BenchOfElement(Fire);
                let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
                CardDraft {
                    weakness: Some(Element::Water),
                    retreat: 1,
                    ability: Some(AbilityDraft {
                        named_group_bit: None,
                        unlimited_per_turn: true,
                        requires_opp_ko_last_turn: false,
                        program: prog(|b| {
                            b.preconditions([
                                Condition::HasBoardMatching {
                                    seat: RelSeat::Actor,
                                    filter: fire_mega,
                                },
                                Condition::HasBoardMatching {
                                    seat: RelSeat::Actor,
                                    filter: bench_fire,
                                },
                                Condition::HasZoneMatching {
                                    seat: RelSeat::Actor,
                                    zone: PickZone::Hand,
                                    filter: basic_fire,
                                    min: 1,
                                },
                            ]);
                            pick(
                                b,
                                PickZone::Hand,
                                basic_fire,
                                1,
                                1,
                                PickDest::AttachToMatchingActorSlots(bench_fire),
                                false,
                            );
                        })?,
                    }),
                    attacks: vec![plain_attack(EnergyCost::single(Fire, 2, 1), 110)?],
                    ..CardDraft::default()
                }
            }
            ("SSP", "36") => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                evolves_from: Some("Charcadet"),
                attacks: vec![
                    attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                        b.deal_scaled_damage(
                            30,
                            20,
                            DamageScale::ZoneCount(
                                RelSeat::Actor,
                                PickZone::Discard,
                                CardFilter::AnyEnergy,
                            ),
                            false,
                        );
                    })?,
                    attack(
                        EnergyCost::triple(Fire, 1, Psychic, 1, Metal, 1, 0),
                        280,
                        |b| {
                            b.deal_active_damage(280).move_host_energy(
                                0,
                                ANY_AMOUNT,
                                CardFilter::AnyEnergy,
                                false,
                                false,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            ("TWM", "145") => CardDraft {
                allow_turn_one_first_supporter: true,
                trainer: Some(prog(|b| {
                    b.any_preconditions([
                        Condition::DeckNonEmpty(RelSeat::Actor),
                        Condition::HasHandDiscardable(1),
                    ])
                    .discard_hand_down_to(RelSeat::Actor, 0)
                    .draw(RelSeat::Actor, 5);
                })?),
                ..CardDraft::default()
            },
            ("DRI", "2") => CardDraft {
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::colorless(1), 0, |b| {
                        b.switch_active_filtered(
                            RelSeat::Opponent,
                            RelSeat::Opponent,
                            BoardFilter::Any,
                        );
                    })?,
                    plain_attack(EnergyCost::single(Grass, 1, 1), 30)?,
                ],
                ..CardDraft::default()
            },
            ("DRI", "3") => CardDraft {
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                evolves_from: Some("Yanma"),
                trigger: Some(trigger(
                    TriggerKind::OnMoveBenchToActive,
                    true,
                    None,
                    |b| {
                        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::BasicEnergyOfElement(Grass),
                            0,
                            3,
                            PickDest::AttachToHost,
                            true,
                        );
                        b.shuffle_deck(RelSeat::Actor);
                    },
                )?),
                attacks: vec![attack(EnergyCost::single(Grass, 3, 1), 210, |b| {
                    b.deal_active_damage(210)
                        .move_host_energy_units_to_chosen_bench(3);
                })?],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        };
        Ok(Some(draft))
    };
    build().transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CardVerificationStatus;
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
                theirs: vec![row(printing("ASC", "22"), &[], &[])],
                hand: Vec::new(),
                deck: Vec::new(),
                discard: Vec::new(),
                turn: 3,
                first_seat: Seat::P0,
            }
        }

        fn start(self) -> Game {
            let filler = printing("PFL", "89");
            let opp_filler = card("Psychic Energy");
            let tagged = |defs: &[CardDefId]| defs.iter().map(|&id| (id, 0)).collect::<Vec<_>>();
            let attached = |rows: &[Row]| {
                rows.iter()
                    .map(|r| (tagged(&r.under), tagged(&r.energy)))
                    .collect::<Vec<_>>()
            };
            let flat = |rows: &[Row]| {
                rows.iter()
                    .flat_map(|r| std::iter::once(&r.root).chain(&r.under).chain(&r.energy))
                    .copied()
                    .collect::<Vec<_>>()
            };
            let (ours, theirs) = (attached(&self.ours), attached(&self.theirs));
            let prizes = [(filler, 0); 6];
            let opp_prizes = [(opp_filler, 0); 6];
            let opp_deck = [(opp_filler, 0); 20];
            let (hand, deck) = (tagged(&self.hand), tagged(&self.deck));
            let mut p0 = flat(&self.ours);
            p0.extend(self.hand.iter().chain(&self.deck).chain(&self.discard));
            p0.extend(prizes.iter().map(|c| c.0));
            let mut discard = tagged(&self.discard);
            discard.resize(discard.len() + 60 - p0.len(), (filler, 0));
            p0.resize(60, filler);
            let mut p1 = flat(&self.theirs);
            p1.extend(opp_prizes.iter().chain(&opp_deck).map(|c| c.0));
            // The opposing list needs a Basic creature even when its board is all evolved.
            let opp_basic = printing("ASC", "20");
            let mut opp_discard = vec![(opp_basic, 0)];
            p1.push(opp_basic);
            opp_discard.resize(opp_discard.len() + 60 - p1.len(), (opp_filler, 0));
            p1.resize(60, opp_filler);

            let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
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
                run_seed: 7,
                episode_id: 0,
                turn: self.turn,
                first_seat: self.first_seat,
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
                discard: [&discard, &opp_discard],
                lost: [&[]; 2],
                deck: [&deck, &opp_deck],
                prizes: [&prizes, &opp_prizes],
            };
            let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
            Game { spec, state }
        }
    }

    impl Game {
        fn legal(&self) -> Vec<Action> {
            self.view().legal_actions
        }

        fn slot(&self, slot: usize) -> prizeline_core::BoardSlotView {
            self.view().board[slot].clone().unwrap()
        }

        fn pick(&mut self, def_id: CardDefId) -> StepOutcome {
            self.act(Action::ChooseCardDef { def_id })
        }

        fn choose(&mut self, slot: usize) -> StepOutcome {
            self.act(Action::ChooseSlot { slot: slot as u8 })
        }
    }

    const OPP: usize = active_slot(Seat::P1);

    fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
        items.sort();
        items
    }

    fn slots(slots: &[usize]) -> Vec<Action> {
        slots
            .iter()
            .map(|&slot| Action::ChooseSlot { slot: slot as u8 })
            .collect()
    }

    #[test]
    fn m7b_printings_compile_with_printed_profiles_and_verified_programs() {
        use Element::*;
        let pool = compile_standard_card_pool().unwrap();
        let def = |set, number| &pool.card_defs[printing(set, number).0 as usize];
        let species = |name| pool.card_defs[card(name).0 as usize].species_id;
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
            let entry = ENTRIES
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
            assert!(!pool.card_text[printing(set, number).0 as usize].is_empty());
        }
    }

    #[test]
    fn agile_charmander_retreats_free_only_without_energy_and_evolves_like_its_reprint() {
        let charmander = printing("PFL", "11");
        let fire = card("Fire Energy");
        let bench = printing("SSP", "32");
        let retreat = Action::Retreat { bench_slot: 1 };
        let with_bench = |energy: &[CardDefId]| {
            let mut table = Table::new(row(charmander, &[], energy));
            table.ours.push(row(bench, &[], &[]));
            table.start()
        };

        let mut game = with_bench(&[]);
        assert!(game.legal().contains(&retreat));
        game.act(retreat);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot(0).root_def, Some(bench));
        assert_eq!(game.slot(1).root_def, Some(charmander));
        // One attached Energy restores the printed cost of two, which one card cannot pay.
        assert!(!with_bench(&[fire]).legal().contains(&retreat));
        assert!(with_bench(&[fire, fire]).legal().contains(&retreat));

        let mut table = Table::new(row(charmander, &[], &[fire]));
        table.hand = vec![printing("PFL", "12")];
        let mut game = table.start();
        game.act(ATTACK);
        assert_eq!(game.damage(), 20);
        let mut table = Table::new(row(charmander, &[], &[fire]));
        table.hand = vec![printing("PFL", "12")];
        let mut game = table.start();
        game.act(Action::Evolve {
            def_id: printing("PFL", "12"),
            slot: 0,
        });
        assert_eq!(game.slot(0).under_evolutions, [charmander]);
    }

    #[test]
    fn inferno_x_discards_chosen_fire_from_any_own_slot_and_scores_ninety_each() {
        let mega = printing("PFL", "13");
        let (fire, psychic) = (card("Fire Energy"), card("Psychic Energy"));
        let lineage = [printing("PFL", "11"), printing("PFL", "12")];
        let setup = || {
            let mut table = Table::new(row(mega, &lineage, &[fire, fire, psychic]));
            table
                .ours
                .push(row(printing("PFL", "11"), &[], &[fire, psychic]));
            table.ours.push(row(printing("DRI", "2"), &[], &[psychic]));
            table.start()
        };

        let mut game = setup();
        game.act(ATTACK);
        let mut expected = slots(&[0, 1]);
        expected.push(Action::Done);
        assert_eq!(sorted(game.legal()), sorted(expected));
        game.choose(0);
        game.choose(1);
        game.choose(0);
        // Every Fire is gone, so the loop closes on its own and the Psychic stays put.
        assert_eq!(game.view().phase, Phase::Main, "{:?}", game.legal());
        assert_eq!(game.damage(), 270);
        for slot in 0..3 {
            assert_eq!(game.slot(slot).attached_energy, [psychic]);
        }
        let view = game.view();
        assert_eq!(view.own_discard.iter().filter(|&&c| c == fire).count(), 3);

        for picks in [0u16, 1] {
            let mut game = setup();
            game.act(ATTACK);
            for _ in 0..picks {
                game.choose(1);
            }
            game.act(Action::Done);
            assert_eq!(game.view().phase, Phase::Main);
            assert_eq!(game.damage(), 90 * picks);
            assert_eq!(game.slot(0).attached_energy.len(), 3);
        }
    }

    #[test]
    fn explosion_y_pays_three_units_with_one_ignition_card_and_snipes_without_bench_wr() {
        let mega = printing("ASC", "22");
        let (fire, ignition) = (card("Fire Energy"), card("Ignition Energy"));
        let lineage = [printing("ASC", "20"), printing("PFL", "12")];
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
        assert!(game.legal().contains(&ATTACK));
        game.act(ATTACK);
        assert_eq!(sorted(game.legal()), sorted(slots(&[OPP, OPP + 1])));
        game.choose(OPP + 1);
        assert_eq!(game.view().remaining_energy_units, Some(3));
        assert_eq!(
            sorted(game.legal()),
            sorted(vec![
                Action::ChooseCardDef { def_id: fire },
                Action::ChooseCardDef { def_id: ignition }
            ])
        );
        game.pick(ignition);
        assert_eq!(game.view().remaining_energy_units, Some(0));
        assert!(game.legal().contains(&Action::Done));
        game.act(Action::Done);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot(OPP + 1).damage, 280);
        assert_eq!(game.damage(), 0);
        assert_eq!(game.slot(0).attached_energy, [fire, fire]);
        assert!(game.view().own_discard.contains(&ignition));

        // Three single-unit cards close the payment without a Done prompt.
        let mut game = Table::new(row(mega, &lineage, &[fire, fire, fire])).start();
        game.act(ATTACK);
        assert_eq!(game.legal(), slots(&[OPP]));
        game.choose(OPP);
        game.pick(fire);
        assert_eq!(game.view().remaining_energy_units, Some(2));
        game.pick(fire);
        game.pick(fire);
        assert_eq!(game.damage(), 280);
        assert!(game.slot(0).attached_energy.is_empty());

        // Two units can never reach the three-unit cost.
        let game = Table::new(row(mega, &lineage, &[fire, fire])).start();
        assert!(!game.legal().contains(&ATTACK));
    }

    #[test]
    fn explosion_y_cannot_damage_a_benched_tera_creature() {
        let mega = printing("ASC", "22");
        let fire = card("Fire Energy");
        let lineage = [printing("ASC", "20"), printing("PFL", "12")];
        let mut table = Table::new(row(mega, &lineage, &[fire, fire, fire]));
        table
            .theirs
            .push(row(printing("SSP", "36"), &[printing("SSP", "32")], &[]));
        let mut game = table.start();
        game.act(ATTACK);
        game.choose(OPP + 1);
        for _ in 0..3 {
            game.pick(fire);
        }
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot(OPP + 1).damage, 0);
        assert_eq!(game.damage(), 0);
    }

    #[test]
    fn oricorio_attaches_basic_fire_to_benched_fire_as_often_as_a_fire_mega_allows() {
        let oricorio = printing("PFL", "18");
        let mega = printing("PFL", "13");
        let lineage = [printing("PFL", "11"), printing("PFL", "12")];
        let (fire, grass) = (card("Fire Energy"), card("Grass Energy"));
        let ability = Action::UseAbility { slot: 0 };
        let setup = |with_mega: bool| {
            let mut table = Table::new(row(oricorio, &[], &[]));
            if with_mega {
                table.ours.push(row(mega, &lineage, &[]));
            }
            table.ours.push(row(printing("PFL", "11"), &[], &[]));
            table.ours.push(row(printing("DRI", "2"), &[], &[]));
            table.hand = vec![fire, fire, fire, grass, card("Ignition Energy")];
            table.start()
        };
        let attach = |game: &mut Game, host: usize| {
            game.act(ability);
            if game.legal() == [Action::ChooseCardDef { def_id: fire }] {
                game.pick(fire);
            }
            let hosts = game.legal();
            assert!(
                hosts.contains(&Action::ChooseSlot { slot: host as u8 }),
                "{hosts:?}"
            );
            game.choose(host);
            assert_eq!(game.view().phase, Phase::Main);
            hosts
        };

        assert!(!setup(false).legal().contains(&ability));
        let mut game = setup(true);
        for host in [1, 2, 1] {
            assert!(game.legal().contains(&ability));
            assert_eq!(sorted(attach(&mut game, host)), sorted(slots(&[1, 2])));
        }
        assert_eq!(game.slot(1).attached_energy, [fire, fire]);
        assert_eq!(game.slot(2).attached_energy, [fire]);
        assert!(game.slot(0).attached_energy.is_empty());
        assert!(game.slot(3).attached_energy.is_empty());
        // No Basic Fire left in hand: Grass and the Special Energy never qualify.
        assert!(!game.legal().contains(&ability));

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
        table.ours.push(row(printing("PFL", "11"), &[], &[]));
        table.hand = vec![fire];
        let mut game = table.start();
        let benched = Action::UseAbility { slot: 1 };
        assert!(game.legal().contains(&benched));
        game.act(benched);
        if game.legal() == [Action::ChooseCardDef { def_id: fire }] {
            game.pick(fire);
        }
        assert_eq!(sorted(game.legal()), sorted(slots(&[1, 2])));

        // A non-Fire Mega does not unlock the Ability.
        let mut table = Table::new(row(oricorio, &[], &[]));
        table.ours.push(row(card("Mega Audino ex"), &[], &[]));
        table.ours.push(row(printing("PFL", "11"), &[], &[]));
        table.hand = vec![fire];
        assert!(!table.start().legal().contains(&ability));
    }

    #[test]
    fn ceruledge_scales_with_discarded_energy_cards_and_strips_itself_after_its_big_hit() {
        let ceruledge = printing("SSP", "36");
        let under = [printing("SSP", "32")];
        let (fire, psychic, metal) = (
            card("Fire Energy"),
            card("Psychic Energy"),
            card("Metal Energy"),
        );
        let ignition = card("Ignition Energy");
        for (discard, expected) in [
            (vec![], 30),
            (vec![fire, psychic, ignition, printing("PFL", "89")], 90),
        ] {
            let mut table = Table::new(row(ceruledge, &under, &[fire]));
            table.discard = discard;
            let mut game = table.start();
            game.act(ATTACK);
            assert_eq!(game.damage(), expected);
            assert_eq!(game.slot(0).attached_energy, [fire]);
        }

        let big = Action::Attack { attack_idx: 1 };
        let mut game = Table::new(row(ceruledge, &under, &[fire, psychic, metal])).start();
        assert!(game.legal().contains(&big));
        game.act(big);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.damage(), 280);
        assert!(game.slot(0).attached_energy.is_empty());
        let game = Table::new(row(ceruledge, &under, &[fire, psychic, psychic])).start();
        assert!(!game.legal().contains(&big));
    }

    #[test]
    fn carmine_is_playable_on_the_starting_players_first_turn_and_redraws_five() {
        let carmine = printing("TWM", "145");
        let firebreather = printing("PFL", "89");
        let (fire, psychic) = (card("Fire Energy"), card("Psychic Energy"));
        let play = Action::PlayTrainer { def_id: carmine };
        let setup = |turn: u16, first_seat: Seat| {
            let mut table = Table::new(row(printing("PFL", "11"), &[], &[]));
            table.hand = vec![carmine, firebreather, fire, psychic];
            table.deck = vec![fire; 7];
            table.turn = turn;
            table.first_seat = first_seat;
            table.start()
        };

        let mut game = setup(1, Seat::P0);
        let legal = game.legal();
        assert!(legal.contains(&play), "{legal:?}");
        assert!(!legal.contains(&Action::PlayTrainer {
            def_id: firebreather
        }));
        game.act(play);
        while game.view().phase != Phase::Main {
            let next = game.legal()[0];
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
        assert!(game.legal().contains(&play));
        assert!(game.legal().contains(&Action::PlayTrainer {
            def_id: firebreather
        }));

        // With only itself in hand it still draws; with an empty deck as well it does nothing.
        let mut table = Table::new(row(printing("PFL", "11"), &[], &[]));
        table.hand = vec![carmine];
        table.deck = vec![psychic; 3];
        let mut game = table.start();
        game.act(play);
        assert_eq!(game.view().own_hand, vec![psychic; 3]);
        let mut table = Table::new(row(printing("PFL", "11"), &[], &[]));
        table.hand = vec![carmine];
        assert!(!table.start().legal().contains(&play));
    }

    #[test]
    fn yanma_whirlwind_lets_the_opponent_pick_the_replacement() {
        let yanma = printing("DRI", "2");
        let grass = card("Grass Energy");
        let defender = printing("ASC", "22");
        let mut table = Table::new(row(yanma, &[], &[grass]));
        table.theirs.push(row(printing("PFL", "11"), &[], &[]));
        table.theirs.push(row(printing("DRI", "2"), &[], &[]));
        let mut game = table.start();
        game.act(ATTACK);
        assert_eq!(game.view().chooser, Seat::P1);
        assert!(game.legal().is_empty());
        let opp = game.state.player_view(&game.spec, Seat::P1).legal_actions;
        assert_eq!(sorted(opp), sorted(slots(&[OPP + 1, OPP + 2])));
        game.choose(OPP + 2);
        assert_eq!(game.slot(OPP).root_def, Some(printing("DRI", "2")));
        assert_eq!(game.slot(OPP + 2).root_def, Some(defender));
        assert_eq!(game.slot(OPP + 2).damage, 0);

        // No opposing Bench: the switch fizzles.
        let mut game = Table::new(row(yanma, &[], &[grass])).start();
        game.act(ATTACK);
        assert_eq!(game.view().phase, Phase::Main);
        assert_eq!(game.slot(OPP).root_def, Some(defender));

        let razor = Action::Attack { attack_idx: 1 };
        let game = Table::new(row(yanma, &[], &[grass])).start();
        assert!(!game.legal().contains(&razor));
        let mut game = Table::new(row(yanma, &[], &[grass, card("Psychic Energy")])).start();
        game.act(razor);
        assert_eq!(game.damage(), 30);
    }

    #[test]
    fn yanmega_boost_fires_once_on_bench_to_active_then_jet_cyclone_moves_three_units() {
        let yanmega = printing("DRI", "3");
        let yanma = printing("DRI", "2");
        let charmander = printing("PFL", "11");
        let (grass, psychic) = (card("Grass Energy"), card("Psychic Energy"));
        let switch = card("Switch");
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
        let offer = game.legal();
        assert!(offer.contains(&confirm), "{offer:?}");
        game.act(confirm);
        let mut outcome = None;
        for _ in 0..3 {
            assert_eq!(
                sorted(game.legal()),
                sorted(vec![Action::Done, Action::ChooseCardDef { def_id: grass }])
            );
            outcome = Some(game.pick(grass));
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
            game.choose(1);
            assert_eq!(game.slot(0).root_def, Some(expected));
            assert_eq!(game.view().phase, Phase::Main, "{:?}", game.legal());
        }

        // Jet Cyclone: 210, then three Energy units go to the chosen Benched ally.
        game.act(ATTACK);
        assert_eq!(game.legal(), slots(&[1]));
        game.choose(1);
        assert_eq!(game.view().remaining_energy_units, Some(3));
        game.pick(grass);
        game.pick(grass);
        game.pick(psychic);
        assert_eq!(game.view().phase, Phase::Main, "{:?}", game.legal());
        assert_eq!(game.damage(), 210);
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
        let yanmega = printing("DRI", "3");
        let yanma = printing("DRI", "2");
        let mut table = Table::new(row(yanma, &[], &[]));
        table.hand = vec![yanmega];
        table.deck = vec![card("Grass Energy")];
        let mut game = table.start();
        game.act(Action::Evolve {
            def_id: yanmega,
            slot: 0,
        });
        assert_eq!(game.view().phase, Phase::Main);
        assert!(game.slot(0).attached_energy.is_empty());

        let mut table = Table::new(row(printing("PFL", "11"), &[], &[]));
        table.ours.push(row(yanmega, &[yanma], &[]));
        let mut game = table.start();
        game.act(Action::Retreat { bench_slot: 1 });
        assert_eq!(game.slot(0).root_def, Some(yanmega));
        assert_eq!(game.view().phase, Phase::Main, "{:?}", game.legal());
    }

    #[test]
    fn scorbunny_and_raboot_pre_evos_resolve_coin_flip_and_snipe() {
        let scorbunny = printing("MEG", "26");
        let raboot = printing("MEG", "27");
        let energy = card("Fire Energy");
        let pool = compile_standard_card_pool().unwrap();
        let sc_def = &pool.card_defs[scorbunny.0 as usize];
        let rb_def = &pool.card_defs[raboot.0 as usize];
        assert_eq!((sc_def.hp, sc_def.retreat_cost), (70, 1));
        assert_eq!((rb_def.hp, rb_def.retreat_cost), (100, 1));
        assert_eq!(rb_def.evolves_from_species, Some(sc_def.species_id));

        for (outcome, expected) in [(1, 30), (0, 0)] {
            let mut game = Table::new(row(scorbunny, &[], &[energy])).start();
            game.act(ATTACK);
            game.chance(outcome);
            assert_eq!(game.damage(), expected);
        }

        let mut table = Table::new(row(raboot, &[scorbunny], &[energy]));
        table.theirs.push(row(printing("PFL", "11"), &[], &[]));
        let mut game = table.start();
        let opp_bench = active_slot(Seat::P1) + 1;
        game.act(ATTACK);
        game.choose(opp_bench);
        assert_eq!(game.slot(opp_bench).damage, 40);
        assert_eq!(game.damage(), 0);
    }
}
