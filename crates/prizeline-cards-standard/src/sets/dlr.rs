//! `DLR`: canonical printings, reprint aliases, and card authoring.

use super::{CREATURE, TRAINER};
use crate::author::{CardDraft, attack, cost_c, pick, prog, trigger};
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{DamageScale, TopDeckRest};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, TrainerKind, VerifyError,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Cacnea",
        canonical_set: "DLR",
        canonical_number: "4",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/4",
            "One Colorless deals a single hit of 20 on heads or 10 on tails.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cacturne",
        canonical_set: "DLR",
        canonical_number: "5",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 130,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/5",
            "One Colorless deals 30 to a chosen enemy. One Grass deals 10 plus 50 per opposing creature with a functioning Ability.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Azurill",
        canonical_set: "DLR",
        canonical_number: "80",
        element: Some(ElementType::Colorless),
        hp: 30,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/80",
            "The free attack fetches at most one Energy card of any kind from the deck onto a friendly Benched creature, then randomizes the deck. With no Bench no search or shuffle occurs. Equivalent printing: https://limitlesstcg.com/cards/DLR/115.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Rayquaza ex",
        canonical_set: "DLR",
        canonical_number: "84",
        element: Some(ElementType::Colorless),
        hp: 280,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::TopDeckSplit,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/84",
            "Benching from hand offers a private four-card look. Attach at most one Basic Energy to the new arrival and randomize the remainder at deck bottom. Count Fire and Lightning Energy across the attacking side at 50 per unit. Same mechanics: https://limitlesstcg.com/cards/DLR/138 and https://limitlesstcg.com/cards/DLR/141.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Talonflame ex",
        canonical_set: "DLR",
        canonical_number: "88",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Colorless),
        hp: 280,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/88; official-rulebook-2026-02",
            "Stage 2 Colorless ex 280 HP (2 prizes); may be benched directly from hand while owner has a Colorless Mega ex in play; [C][C] 150 + optional unrevealed search for up to 2 cards and shuffle; weak Lightning, resist Fighting, retreat 0",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Aarune",
        canonical_set: "DLR",
        canonical_number: "89",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/89",
            "Supporter: look through the deck for up to 3 cards, each a Supporter or a Stadium in any mix, show them, add them to hand, and shuffle the deck. Aliases DLR/125, DLR/139 checked identical.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Adventure Lantern",
        canonical_set: "DLR",
        canonical_number: "90",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:DLR/90; official-rulebook-2026-02",
            "Search deck for 1 Basic Fire Energy and 1 Basic Lightning Energy to hand, then shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Custom Vest",
        canonical_set: "DLR",
        canonical_number: "91",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/91",
            "Subtract 60 after type adjustments when an opposing Mega hits a non-Mega wearer. Same mechanics: https://limitlesstcg.com/cards/DLR/127.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Legendary Pyroduct",
        canonical_set: "DLR",
        canonical_number: "94",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/94",
            "The left half pairs with DLR 95 in hand. The assembled Stadium suppresses Abilities on both players' Evolution creatures.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Legendary Pyroduct",
        canonical_set: "DLR",
        canonical_number: "95",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/95",
            "The right half pairs with DLR 94. They occupy one Stadium position and leave play together.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tasty Rice Ball",
        canonical_set: "DLR",
        canonical_number: "101",
        trainer_kind: Some(TrainerKind::Item),
        provenance: verified(
            "https://limitlesstcg.com/cards/DLR/101",
            "The Active recovers 30 plus 30 for each earlier copy in its owner's discard. The resolving Item contributes only the base heal.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("DLR", "115", "DLR", "80"),
    alias("DLR", "138", "DLR", "84"),
    alias("DLR", "141", "DLR", "84"),
    alias("DLR", "124", "DLR", "88"),
    alias("DLR", "125", "DLR", "89"),
    alias("DLR", "139", "DLR", "89"),
    alias("DLR", "126", "DLR", "90"),
    alias("DLR", "127", "DLR", "91"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Fighting, Fire, Lightning};
    use PickZone::Deck;
    use RelSeat::Actor;
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Cacnea
            "4" => CardDraft {
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 10, |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(20);
                        },
                        |b| {
                            b.deal_active_damage(10);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Cacturne
            "5" => CardDraft {
                evolves_from: Some("Cacnea"),
                retreat: 2,
                with_predicates: Some(cacturne_attacks),
                ..base
            },
            // Azurill
            "80" => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(EnergyCost::FREE, 0, |b| {
                    let search = b.declare_label();
                    let done = b.declare_label();
                    b.jump_if_to(Condition::HasBenchCreature(Actor), search)
                        .jump_to(done)
                        .bind_label(search);
                    pick(
                        b,
                        Deck,
                        CardFilter::AnyEnergy,
                        0,
                        1,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                    b.shuffle_deck(Actor).bind_label(done);
                })?],
                ..CardDraft::default()
            },
            // Mega Rayquaza ex
            "84" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 2,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_to(
                            4,
                            0,
                            1,
                            CardFilter::BasicEnergy,
                            TopDeckRest::ShuffleToBottom,
                            true,
                            PickDest::AttachToHost,
                        );
                })?),
                attacks: vec![attack(
                    EnergyCost::dual(Fire, 1, Lightning, 1, 1),
                    0,
                    |b| {
                        b.deal_scaled_damage(
                            0,
                            50,
                            DamageScale::OwnBoardEnergyOfTwoElements(Fire, Lightning),
                            false,
                        );
                    },
                )?],
                ..CardDraft::default()
            },
            // Talonflame ex
            "88" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 0,
                hand_bench_condition: Some(Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Colorless),
                }),
                attacks: vec![attack(cost_c(2), 150, |b| {
                    b.deal_active_damage(150);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        let skip = b.declare_label();
                        let search = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[skip, search])
                            .bind_label(skip)
                            .jump_to(done)
                            .bind_label(search);
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            2,
                            PickDest::ActorHand,
                            false,
                        );
                        b.shuffle_deck(Actor).bind_label(done);
                    });
                })?],
                ..CardDraft::default()
            },
            // Aarune
            "89" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::SupporterOrStadium,
                        0,
                        AARUNE_MAX_PICKS,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Adventure Lantern
            "90" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    for element in [Fire, Lightning] {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::BasicEnergyOfElement(element),
                            0,
                            1,
                            PickDest::ActorHand,
                            true,
                        );
                    }
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Custom Vest
            "91" => CardDraft {
                passive: PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
                    attacker_trait: TRAIT_MEGA,
                    excluded_host_trait: TRAIT_MEGA,
                    amount: 60,
                },
                ..CardDraft::default()
            },
            // Legendary Pyroduct
            "94" | "95" => CardDraft {
                is_combined_stadium: true,
                passive: PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::Evolution,
                },
                ..CardDraft::default()
            },
            // Tasty Rice Ball
            "101" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::OwnActiveMatches(BoardFilter::Damaged))
                        .heal_active_per_discarded_copy(30, 30);
                })?),
                ..Default::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Cards Aarune may take from the deck.
const AARUNE_MAX_PICKS: u8 = 3;

fn cacturne_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let abilities = predicates
        .slot(SlotPred {
            live_ability: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks = vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_damage(30);
        })?,
        attack(EnergyCost::single(Element::Grass, 1, 0), 10, |b| {
            b.deal_scaled_damage(10, 50, DamageScale::BoardCount(Opponent, abilities), false);
        })?,
    ];
    Ok(draft)
}
