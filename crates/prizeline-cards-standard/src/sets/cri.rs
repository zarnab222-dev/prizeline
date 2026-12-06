//! `CRI`: canonical printings, reprint aliases, and card authoring.

use super::shared::{UNTIL_END_OF_NEXT_OWN_TURN, energy, trainer_draft};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog};
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_PARALYZED, CardFilter, Condition, EffectKind, Element, EnergyCost,
    PassiveEffect, PickDest, PickZone, RelSeat,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Weedle",
        canonical_set: "CRI",
        canonical_number: "1",
        element: Some(ElementType::Grass),
        hp: 50,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/1",
            "Basic Grass, 50 HP, Fire Weakness, retreat 1. Its single-Grass attack flips one coin and deals 30 only on heads; tails deals nothing.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Kakuna",
        canonical_set: "CRI",
        canonical_number: "2",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/2",
            "Reduce incoming attack damage by 20 after type modifiers. A single Grass pays for 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Beedrill ex",
        canonical_set: "CRI",
        canonical_number: "3",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 310,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/3",
            "One Grass pays for 110 damage per friendly Beedrill or Beedrill ex in play, including the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Froakie",
        canonical_set: "CRI",
        canonical_number: "20",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/20",
            "Its Colorless attack draws one. Its Water attack deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Frogadier",
        canonical_set: "CRI",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 100,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/21",
            "Searches for zero to three creatures, publicly identifies the picks, then shuffles. Its second attack deals 50.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Greninja ex",
        canonical_set: "CRI",
        canonical_number: "22",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Water),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/22",
            "While Active, each copy may pay a Basic Water from hand to place six counters once per turn. Returning one attached Water adds 80 to its 120 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mareep",
        canonical_set: "CRI",
        canonical_number: "27",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/27",
            "Lightning plus Colorless deals 20, then heads inflicts Paralysis on the defender.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Flaaffy",
        canonical_set: "CRI",
        canonical_number: "28",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 90,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/28",
            "Lightning plus Colorless deals 40 and bars the opponent from playing Items from hand for their next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ampharos",
        canonical_set: "CRI",
        canonical_number: "29",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Lightning),
        hp: 160,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/29",
            "While both hands hold the same number of cards, its attacks deal 80 more to the opposing Active before Weakness and Resistance. Lightning plus Colorless deals 140 and that attack is unusable during its owner's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Beldum",
        canonical_set: "CRI",
        canonical_number: "59",
        element: Some(ElementType::Metal),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/59",
            "Basic Metal 70 HP, distinct from the TEF 113 printing. One-Metal attack for a flat 10; Metal plus Colorless attack for a flat 20. Weak Fire, resists Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Metagross",
        canonical_set: "CRI",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Metal),
        hp: 180,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SwitchActive,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/61",
            "One Metal deals 60, then the opponent switches their Active with a Bench choice. Three Metal plus one other unit deal 150. Choosing 300 instead discards as many as possible of the required three Metal units. The bonus still applies to a copied attack with too little Metal (Chaos Rising FAQ, https://professorprogram.pokemon.com/news/11518400).",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Patrat",
        canonical_set: "CRI",
        canonical_number: "70",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::MoveDamageCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:CRI/70; official-rulebook-2026-02",
            "Prevent transfers of existing damage counters on either side.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Minccino",
        canonical_set: "CRI",
        canonical_number: "72",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/72",
            "Basic Colorless 70 HP. One-Colorless attack for 30 that also deals 10 recoil to the attacker. Weak Fighting, no Resistance, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cinccino ex",
        canonical_set: "CRI",
        canonical_number: "73",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 240,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/73",
            "Smooth Coat checks each incoming attack-damage event and cancels the damage on heads. Energized Slap counts units of every Energy type at 40 damage per unit. CRI 105 and 119 share this printing's mechanics.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "AZ's Tranquility",
        canonical_set: "CRI",
        canonical_number: "76",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/76",
            "Needs a friendly Benched creature. Swap the user's Active with a Benched creature they pick; when the creature sent to the Bench is an ex, remove up to 80 damage from it.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Great Haul Net",
        canonical_set: "CRI",
        canonical_number: "78",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/78",
            "Pick one or both modes: return up to three Water creatures and/or up to three Basic Water Energy from the discard into the deck (at least one card overall), then randomize the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Philippe",
        canonical_set: "CRI",
        canonical_number: "79",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/79",
            "Supporter: select one own Metal creature, then move up to 2 basic Metal Energy from the discard pile onto it. Reprint https://limitlesstcg.com/cards/CRI/110 shares this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Prism Tower",
        canonical_set: "CRI",
        canonical_number: "80",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::DrawCards],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/CRI/80",
            "Each seat can pay two hand cards for one draw during its turn. Both payment and draw must be possible (https://professorprogram.pokemon.com/news/11518400).",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Special Red Card",
        canonical_set: "CRI",
        canonical_number: "82",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:CRI/82; official-rulebook-2026-02",
            "Non-ACE-SPEC Item; gated on opp <=3 prizes; opp shuffles hand to deck bottom, if >=1 draws 3",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Bubbly Water Energy",
        canonical_set: "CRI",
        canonical_number: "84",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Water),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/84",
            "Counts as one Water unit while attached. A Water host is cured of every Special Condition and is immune to new ones while it carries this card.",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Magnetic Metal Energy",
        canonical_set: "CRI",
        canonical_number: "85",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Metal),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/CRI/85",
            "Counts as one Metal unit while attached. A Metal host retreats for nothing.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("CRI", "90", "CRI", "29"),
    alias("MEP", "75", "CRI", "29"),
    alias("CRI", "105", "CRI", "73"),
    alias("CRI", "119", "CRI", "73"),
    alias("CRI", "106", "CRI", "76"),
    alias("CRI", "120", "CRI", "76"),
    alias("CRI", "110", "CRI", "79"),
    alias("CRI", "111", "CRI", "80"),
    alias("DLR", "132", "CRI", "84"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fighting, Fire, Grass, Lightning, Metal, Water};
    use PickDest::{ActorDeck, ActorDiscard};
    use PickZone::{Discard, Hand};
    use RelSeat::{Actor, Opponent};
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let water = EnergyCost::single(Water, 1, 0);
    let two_water = EnergyCost::single(Water, 2, 0);
    let lightning_colorless = EnergyCost::single(Lightning, 1, 1);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Weedle
            "1" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(30);
                    });
                })?],
                ..CardDraft::default()
            },
            // Kakuna
            "2" => CardDraft {
                passive: PassiveEffect::DamageReductionFromAttacks { amount: 20 },
                attacks: vec![plain_attack(leaf, 20)?],
                ..fire_weak_creature(3, Some("Weedle"))
            },
            // Beedrill ex
            "3" => CardDraft {
                attacks: vec![attack(leaf, 0, |b| {
                    let bees = beedrill_filter(crate::worlds_2026::card_def_id);
                    b.deal_scaled_damage(0, 110, DamageScale::BoardCount(Actor, bees), false);
                })?],
                ..fire_weak_creature(1, Some("Kakuna"))
            },
            // Froakie
            "20" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(water, 10)?,
                ],
                ..CardDraft::default()
            },
            // Frogadier
            "21" => CardDraft {
                evolves_from: Some("Froakie"),
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(water, 0, |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::AnyCreature,
                            0,
                            3,
                            PickDest::ActorHand,
                            true,
                        );
                        b.shuffle_deck(Actor);
                    })?,
                    plain_attack(two_water, 50)?,
                ],
                ..CardDraft::default()
            },
            // Mega Greninja ex
            "22" => CardDraft {
                evolves_from: Some("Frogadier"),
                weakness: Some(Lightning),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    let cost = CardFilter::BasicEnergyOfElement(Water);
                    b.preconditions([
                        Condition::HostIsActive,
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: cost,
                            min: 1,
                        },
                    ]);
                    pick(b, PickZone::Hand, cost, 1, 1, PickDest::ActorDiscard, false);
                    b.place_counters_on_chosen_opp_slot(6);
                })?),
                attacks: vec![attack(two_water, 120, |b| {
                    b.move_host_energy(0, 1, CardFilter::EnergyProviding(Water), true, false)
                        .deal_scaled_damage(120, 80, DamageScale::LastCount, false);
                })?],
                ..CardDraft::default()
            },
            // Mareep
            "27" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(lightning_colorless, 20, |b| {
                    b.deal_active_damage(20).on_heads(|b| {
                        b.apply_condition(Opponent, COND_PARALYZED);
                    });
                })?],
                ..CardDraft::default()
            },
            // Flaaffy
            "28" => CardDraft {
                evolves_from: Some("Mareep"),
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(lightning_colorless, 40, |b| {
                    b.deal_active_damage(40)
                        .add_seat_lock(EffectKind::ItemLock, 2);
                })?],
                ..CardDraft::default()
            },
            // Ampharos
            "29" => CardDraft {
                evolves_from: Some("Flaaffy"),
                weakness: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::ActiveDamageBoostWhileCondition {
                    cond: Condition::HandSizesEqual,
                    amount: 80,
                },
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 1), 140, |b| {
                    b.deal_active_damage(140).apply_host_lock(
                        HostLockKind::CantUseAttackSlot,
                        UNTIL_END_OF_NEXT_OWN_TURN,
                    );
                })?],
                ..CardDraft::default()
            },
            // Beldum
            "59" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Metal, 1, 1), 20)?,
                ],
                ..CardDraft::default()
            },
            // Metagross
            "61" => CardDraft {
                evolves_from: Some("Metang"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Metal, 1, 0), 60, |b| {
                        b.deal_active_damage(60).switch_active_filtered(
                            Opponent,
                            Opponent,
                            BoardFilter::BenchOnly,
                        );
                    })?,
                    attack(EnergyCost::single(Metal, 3, 1), 150, |b| {
                        let normal = b.declare_label();
                        let boosted = b.declare_label();
                        let end = b.declare_label();
                        b.choose_mode_to(&[normal, boosted])
                            .bind_label(normal)
                            .deal_active_damage(150)
                            .jump_to(end)
                            .bind_label(boosted)
                            .deal_active_damage(300)
                            .discard_host_element_energy_by_units(3, Metal)
                            .bind_label(end);
                    })?,
                ],
                ..Default::default()
            },
            // Patrat
            "70" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                passive: PassiveEffect::BlockDamageCounterMovement,
                attacks: vec![plain_attack(cost_c(1), 10)?],
                ..CardDraft::default()
            },
            // Minccino
            "72" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            // Cinccino ex
            "73" => CardDraft {
                evolves_from: Some("Minccino"),
                weakness: Some(Fighting),
                retreat: 1,
                passive: PassiveEffect::CoinFlipPreventAttackDamage,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
                })?],
                ..CardDraft::default()
            },
            // AZ's Tranquility
            "76" => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Actor))
                    .switch_active(Actor)
                    .slot_op(SlotTarget::Selected, SlotAction::HealIfRuleBox(80));
            })?,
            // Great Haul Net
            "78" => trainer_draft(|b| {
                let creatures = CardFilter::CreatureOfElement(Element::Water);
                let energy = CardFilter::BasicEnergyOfElement(Element::Water);
                b.any_preconditions([discarded(creatures), discarded(energy)]);
                // Every (creatures, energy) split with each side <= 3 and at least 1 card overall.
                b.if_else(
                    discarded(energy),
                    |b| {
                        pick(b, Discard, creatures, 0, 3, ActorDeck, true);
                        b.if_else(
                            Condition::LastCountPositive,
                            |b| pick(b, Discard, energy, 0, 3, ActorDeck, true),
                            |b| pick(b, Discard, energy, 1, 3, ActorDeck, true),
                        );
                    },
                    |b| pick(b, Discard, creatures, 1, 3, ActorDeck, true),
                );
                b.shuffle_deck(Actor);
            })?,
            // Philippe
            "79" => CardDraft {
                trainer: Some(prog(|b| {
                    let metal = CardFilter::BasicEnergyOfElement(Metal);
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::HasElement(Metal),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: metal,
                            min: 1,
                        },
                    ])
                    .choose_board_slot(Actor, BoardFilter::HasElement(Metal));
                    pick(
                        b,
                        PickZone::Discard,
                        metal,
                        1,
                        2,
                        PickDest::AttachToSelectedSlot,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Prism Tower
            "80" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(2),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(b, Hand, CardFilter::Any, 2, 2, ActorDiscard, false);
                    b.draw(Actor, 1);
                })?),
                ..CardDraft::default()
            },
            // Special Red Card
            "82" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::OppPrizesAtMost(3),
                        Condition::HandNonEmpty(Opponent),
                    ])
                    .shuffle_hand_to_bottom_deck(Opponent)
                    .when(Condition::LastCountPositive, |b| {
                        b.draw(Opponent, 3);
                    });
                })?),
                ..CardDraft::default()
            },
            // Bubbly Water Energy
            "84" => energy(EnergyProvision::ElementConditionShield(Water)),
            // Magnetic Metal Energy
            "85" => energy(EnergyProvision::ElementFreeRetreat(Metal)),
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

// The compiler assigns species IDs from each name's first printing. An absent
// species resolves to zero, which belongs to no creature in the Standard pool.
pub(super) fn beedrill_filter(
    lookup: impl Fn(&str) -> Option<prizeline_core::CardDefId>,
) -> BoardFilter {
    let species = |name| lookup(name).map_or(0, |id| id.0 + 1);
    BoardFilter::TwoSpecies(species("Beedrill"), species("Beedrill ex"))
}

const fn discarded(filter: CardFilter) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min: 1,
    }
}
