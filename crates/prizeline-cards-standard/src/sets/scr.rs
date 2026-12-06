//! `SCR` — Stellar Crown: canonical printings, reprint aliases, and card authoring.

use super::{CREATURE, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_ANCIENT, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HitKind, TargetedHits, TopDeckRest};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat, Supertype, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, ProgramBuilder, TrainerKind,
    VerifyError,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "SCR",
        canonical_number: "12",
        element: Some(ElementType::Grass),
        hp: 40,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/12",
            "One Grass unit pays for 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hydrapple ex",
        canonical_set: "SCR",
        canonical_number: "14",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 330,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/14",
            "Each copy can attach a basic Grass card from hand and heal the recipient by 30. The attack adds 30 per friendly Grass Energy unit to its base 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lapras ex",
        canonical_set: "SCR",
        canonical_number: "32",
        element: Some(ElementType::Water),
        hp: 220,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::TopDeckSplit,
            EffectCategory::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/32",
            "Each Energy unit on the attacker contributes 40 damage. Its other attack inspects up to twenty cards, distributes chosen Energy among friendly creatures and shuffles the remainder back.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Slowpoke",
        canonical_set: "SCR",
        canonical_number: "57",
        element: Some(ElementType::Psychic),
        hp: 80,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/57",
            "Dangle Tail costs one Colorless and returns exactly one Pokemon from the attacker's discard to hand when any is there. Tackle costs Psychic plus Colorless for 30. Darkness weakness, Fighting resistance, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Slowking",
        canonical_set: "SCR",
        canonical_number: "58",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 120,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/58",
            "Evolves from Slowpoke. Psychic plus Colorless discards the top card of the user's deck and, if it is a non-Rule Box creature, lets the user execute any printed attack on that discarded card (including copy attacks). Two Psychic plus Colorless deal 120.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Comfey",
        canonical_set: "SCR",
        canonical_number: "63",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/63",
            "Basic Psychic, 70 HP, Metal weakness, retreat 1. One Psychic: both seats draw three. One Psychic: 20, or 40 on a heads flip.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Riolu",
        canonical_set: "SCR",
        canonical_number: "81",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/81",
            "Basic Fighting 70 HP, distinct from the MEG 76 and PRE 50 printings. Fighting plus Colorless attack for a flat 30. Weak Psychic, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Duraludon",
        canonical_set: "SCR",
        canonical_number: "106",
        element: Some(ElementType::Metal),
        hp: 130,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/106",
            "Basic Metal 130 HP. One-Metal attack for a flat 30. Two Metal plus one Colorless attack for 80 plus 10 per damage counter already on the attacker. Weak Fire, resists Grass, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Raging Bolt",
        canonical_set: "SCR",
        canonical_number: "111",
        element: Some(ElementType::Dragon),
        hp: 130,
        trait_mask: TRAIT_ANCIENT,
        categories: &[
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/111",
            "Lightning plus Fighting deals 30 per Energy unit attached to the attacker to one chosen opposing creature (Weakness and Resistance only on the Active). Lightning, Fighting, and Colorless deal 130.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hoothoot",
        canonical_set: "SCR",
        canonical_number: "114",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/114",
            "Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless: three coins, ten damage per heads.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Noctowl",
        canonical_set: "SCR",
        canonical_number: "115",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 100,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/115",
            "Stage 1 from Hoothoot, 100 HP, Lightning weakness, Fighting resistance, retreat 1. Optional evolve-from-hand trigger gated on a friendly Tera creature in play: find zero to two Trainers, show them, take them, randomize the deck. Two Colorless for 60.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Fan Rotom",
        canonical_set: "SCR",
        canonical_number: "118",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/118",
            "Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. On its owner's first turn only, an Ability finds up to three Colorless creatures of any Stage with printed HP of 100 or less, shows them, takes them, and randomizes the deck; one such Ability per turn across copies. One Colorless deals 70, but only while a Stadium is in play.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Wooloo",
        canonical_set: "SCR",
        canonical_number: "124",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/124",
            "Basic Colorless 70 HP. Two-Colorless attack for a flat 30, after which the attacker's player may choose to discard the Stadium in play. Weak Fighting, no Resistance, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Area Zero Underdepths",
        canonical_set: "SCR",
        canonical_number: "131",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:SCR/131; official-rulebook-2026-02",
            "Stadium: a player with a Tera Pokemon in play may have 8 Benched Pokemon; excess is discarded down to 5 when that stops applying",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Briar",
        canonical_set: "SCR",
        canonical_number: "132",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/132",
            "Requires two opposing Prizes remaining. For this turn a friendly Tera attacker earns a bonus Prize when its damage knocks out the opposing Active.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Crispin",
        canonical_set: "SCR",
        canonical_number: "133",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:SCR/133; official-rulebook-2026-02",
            "Search up to 2 different-type Basic Energy: 1 to hand, 1 attach",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Glass Trumpet",
        canonical_set: "SCR",
        canonical_number: "135",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/135",
            "Item, playable only while its user has a Tera creature in play. Pick 1 or 2 different Benched Colorless creatures of the user and attach one Basic Energy card from the user's discard pile to each. Aliases ASC/189, ASC/260, PRE/110 checked identical.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Grand Tree",
        canonical_set: "SCR",
        canonical_number: "136",
        trainer_kind: Some(TrainerKind::Stadium),
        is_ace_spec: true,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/136",
            "Once per player's turn, search for a Stage 1 for an eligible Basic. A successful evolution permits a second search for its Stage 2 on the same slot. Shuffle once at the end.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Gravity Gemstone",
        canonical_set: "SCR",
        canonical_number: "137",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/137",
            "An attachment on either Active raises each Active's Retreat Cost by one Colorless Energy.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Sparkling Crystal",
        canonical_set: "SCR",
        canonical_number: "142",
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec: true,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/SCR/142",
            "ACE SPEC Tool. A Tera host's attacks need one fewer Energy of any type.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "9", "SCR", "12"),
    alias("PRE", "11", "SCR", "14"),
    alias("SCR", "156", "SCR", "14"),
    alias("SCR", "167", "SCR", "14"),
    alias("PRE", "78", "SCR", "115"),
    alias("SVP", "141", "SCR", "115"),
    alias("ASC", "171", "SCR", "118"),
    alias("ASC", "250", "SCR", "118"),
    alias("PRE", "85", "SCR", "118"),
    alias("PRE", "94", "SCR", "131"),
    alias("SCR", "174", "SCR", "131"),
    alias("PRE", "100", "SCR", "132"),
    alias("SCR", "163", "SCR", "132"),
    alias("SCR", "171", "SCR", "132"),
    alias("SCR", "133", "SCR", "133"),
    alias("ASC", "189", "SCR", "135"),
    alias("ASC", "260", "SCR", "135"),
    alias("PRE", "110", "SCR", "135"),
    alias("PRE", "129", "SCR", "142"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::ActorHand;
    use PickZone::Deck;
    use RelSeat::Actor;
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let water = EnergyCost::single(Water, 1, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Applin
            "12" => CardDraft {
                attacks: vec![plain_attack(leaf, 20)?],
                ..fire_weak_creature(1, None)
            },
            // Hydrapple ex
            "14" => {
                let grass_card = CardFilter::BasicEnergyOfElement(Grass);
                CardDraft {
                    ability: Some(ability(None, false, |b| {
                        b.precondition(Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: grass_card,
                            min: 1,
                        })
                        .attach_to_distinct_targets(
                            PickZone::Hand,
                            grass_card,
                            BoardFilter::Any,
                            1,
                            1,
                            0,
                            false,
                            30,
                        );
                    })?),
                    attacks: vec![attack(cost_c(2), 30, |b| {
                        b.deal_scaled_damage(
                            30,
                            30,
                            DamageScale::OwnBoardEnergyOfElement(Some(Grass)),
                            false,
                        );
                    })?],
                    ..fire_weak_creature(3, Some("Dipplin"))
                }
            }
            // Lapras ex
            "32" => CardDraft {
                weakness: Some(Metal),
                retreat: 2,
                attacks: vec![
                    attack(water, 0, |b| {
                        b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
                    })?,
                    attack(
                        EnergyCost::triple(Water, 1, Psychic, 1, Metal, 1, 0),
                        0,
                        |b| {
                            b.top_deck_pick_to(
                                20,
                                0,
                                20,
                                CardFilter::AnyEnergy,
                                TopDeckRest::ShuffleIntoDeck,
                                true,
                                PickDest::AttachToChosenActorSlots,
                            );
                        },
                    )?,
                ],
                ..CardDraft::default()
            },
            // Slowpoke
            "57" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter: CardFilter::AnyCreature,
                                min: 1,
                            },
                            |b| {
                                pick(
                                    b,
                                    PickZone::Discard,
                                    CardFilter::AnyCreature,
                                    1,
                                    1,
                                    PickDest::ActorHand,
                                    true,
                                );
                            },
                        );
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 1, 1), 30)?,
                ],
                ..CardDraft::default()
            },
            // Slowking
            "58" => CardDraft {
                evolves_from: Some("Slowpoke"),
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                        b.discard_top_deck(Actor, 1)
                            .copy_last_discarded_attack(CardFilter::NonRuleBoxCreature);
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 2, 1), 120)?,
                ],
                ..CardDraft::default()
            },
            // Comfey
            "63" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        b.draw(Actor, 3).draw(Opponent, 3);
                    })?,
                    attack(cost_p(), 20, |b| {
                        b.coin_flip(
                            |b| {
                                b.deal_active_damage(40);
                            },
                            |b| {
                                b.deal_active_damage(20);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Riolu
            "81" => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?],
                ..CardDraft::default()
            },
            // Duraludon
            "106" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
                    attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
                        b.deal_scaled_damage(80, 10, DamageScale::HostDamageCounters, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Raging Bolt
            "111" => CardDraft {
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
                        b.targeted_hits(TargetedHits {
                            seat: Opponent,
                            filter: BoardFilter::Any,
                            picks: 1,
                            distinct: true,
                            all_matching: false,
                            per_slot_coin: false,
                            base: 0,
                            per_unit: 30,
                            scale: DamageScale::HostEnergyOfElement(None),
                            kind: HitKind::Damage {
                                apply_wr: true,
                                ignore_effects: false,
                            },
                        });
                    })?,
                    plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 1), 130)?,
                ],
                ..CardDraft::default()
            },
            // Hoothoot
            "114" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 0, |b| damage_per_heads(b, 3, 0, 10))?],
                ..CardDraft::default()
            },
            // Noctowl
            "115" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Hoothoot"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Tera,
                        },
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(b, Deck, CardFilter::AnyTrainer, 0, 2, ActorHand, true);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
                })?),
                attacks: vec![plain_attack(cost_c(2), 60)?],
                ..CardDraft::default()
            },
            // Fan Rotom
            "118" => CardDraft {
                with_predicates: Some(fan_rotom_ability),
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::colorless(1), ASSAULT_LANDING, |b| {
                    b.when(Condition::StadiumInPlay, |b| {
                        b.deal_active_damage(ASSAULT_LANDING);
                    });
                })?],
                ..CardDraft::default()
            },
            // Wooloo
            "124" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(2), 30, |b| {
                    b.deal_active_damage(30)
                        .when(Condition::StadiumInPlay, |b| {
                            let keep = b.declare_label();
                            let discard = b.declare_label();
                            let done = b.declare_label();
                            b.choose_mode_to(&[keep, discard])
                                .bind_label(keep)
                                .jump_to(done)
                                .bind_label(discard)
                                .discard_stadium()
                                .bind_label(done);
                        });
                })?],
                ..CardDraft::default()
            },
            // Area Zero Underdepths
            "131" => CardDraft {
                passive: PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 },
                ..CardDraft::default()
            },
            // Briar
            "132" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::OppPrizesEqual(2))
                        .add_seat_lock(EffectKind::ExtraPrizeOnActiveKoIfTera, 1);
                })?),
                ..CardDraft::default()
            },
            // Crispin
            "133" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .pick_from_zone(
                            Actor,
                            PickZone::Deck,
                            CardFilter::BasicEnergy,
                            0,
                            2,
                            true,
                            PickDest::SplitHandAndAttach,
                            true,
                        )
                        .shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Glass Trumpet
            "135" => CardDraft {
                trainer: Some(prog(|b| {
                    // A card that would do nothing cannot be played: besides the printed
                    // Tera gate, require a legal target and a Basic Energy to attach.
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Tera,
                        },
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::BenchOfElement(Element::Colorless),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                    ])
                    .attach_to_distinct_targets(
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        BoardFilter::BenchOfElement(Element::Colorless),
                        1,
                        2,
                        0,
                        false,
                        0,
                    );
                })?),
                ..CardDraft::default()
            },
            // Grand Tree
            "136" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::CanSearchAndEvolveFromDeck)
                        .search_and_evolve_from_deck();
                })?),
                ..Default::default()
            },
            // Gravity Gemstone
            "137" => CardDraft {
                passive: PassiveEffect::RetreatCostIncreaseWhileActive {
                    amount: 1,
                    both_actives: true,
                },
                ..CardDraft::default()
            },
            // Sparkling Crystal
            "142" => CardDraft::default().gated_passive(
                Some(Condition::HostMatches(BoardFilter::Tera)),
                PassiveEffect::AttackCostModifier {
                    scope: CostScope::Host,
                    colorless_delta: 0,
                    any_type_reduction: 1,
                    ignore_colorless: false,
                },
            ),
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

const ASSAULT_LANDING: u16 = 70;

/// Global named once-per-turn group for every "Fan Call" Ability (bits 0, 1, 4, 9, 10 are taken).
pub(super) const FAN_CALL_GROUP_BIT: u8 = 11;

const FAN_CALL_MAX: u8 = 3;

const FAN_CALL_MAX_HP: u16 = 100;

/// Flip `coins_left` more coins, then deal `per_heads` for each heads seen (none on zero heads).
fn damage_per_heads(b: &mut ProgramBuilder, coins_left: u8, heads: u16, per_heads: u16) {
    if coins_left == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * per_heads);
        }
        return;
    }
    b.coin_flip(
        |b| damage_per_heads(b, coins_left - 1, heads + 1, per_heads),
        |b| damage_per_heads(b, coins_left - 1, heads, per_heads),
    );
}

/// Colorless creature card of any Stage with printed HP at most 100.
fn fan_call_targets(predicates: &mut Predicates) -> Result<CardFilter, BuildError> {
    predicates
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            element: Some(Element::Colorless),
            max_hp: Some(FAN_CALL_MAX_HP),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

fn fan_rotom_ability(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let targets = fan_call_targets(predicates)?;
    let mut b = ProgramBuilder::new();
    b.preconditions([Condition::FirstTurnOnly, Condition::DeckNonEmpty(Actor)])
        .pick_from_zone(
            Actor,
            PickZone::Deck,
            targets,
            0,
            FAN_CALL_MAX,
            false,
            PickDest::ActorHand,
            true,
        )
        .shuffle_deck(Actor);
    draft.ability = Some(AbilityDraft {
        named_group_bit: Some(FAN_CALL_GROUP_BIT),
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        program: b.build_with_predicates(predicates)?,
    });
    Ok(draft)
}
