//! `WHT` — White Flare: canonical printings, reprint aliases, and card authoring.

use super::shared::{EX, passive};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{CardDraft, attack, pick, prog};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Frillish",
        canonical_set: "WHT",
        canonical_number: "44",
        element: Some(ElementType::Psychic),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/WHT/44",
            "Its attack hits for 20 and stops the opponent from playing Item cards from hand during their next turn. Printed Fighting resistance is -30. Equivalent printing: https://limitlesstcg.com/cards/WHT/126.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Jellicent ex",
        canonical_set: "WHT",
        canonical_number: "45",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/WHT/45",
            "Its Active ability bars opposing hand plays of Items and Tools. Two surplus Energy units increase its attack from 80 to 160.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Brave Bangle",
        canonical_set: "WHT",
        canonical_number: "80",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/WHT/80",
            "A host lacking a Rule Box adds 30 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PBL/104.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hilda",
        canonical_set: "WHT",
        canonical_number: "84",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:WHT/84; official-rulebook-2026-02",
            "Search deck for 1 Evolution Pokemon and 1 Energy card to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Ignition Energy",
        canonical_set: "WHT",
        canonical_number: "86",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/WHT/86; official-rulebook-2026-02",
            "Special Energy: provides [C] on a Basic or [C][C][C] on an Evolution host; discarded at the end of its owner's turn",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("WHT", "126", "WHT", "44"),
    alias("PBL", "104", "WHT", "80"),
    alias("PFL", "124", "WHT", "86"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Psychic};
    use RelSeat::Actor;

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Frillish
            "44" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 3,
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 0), 20, |b| {
                    b.deal_active_damage(20)
                        .add_seat_lock(EffectKind::ItemLock, 2);
                })?],
                ..CardDraft::default()
            },
            // Jellicent ex
            "45" => CardDraft {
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
            // Brave Bangle
            "80" => passive(PassiveEffect::HostDamageBoostVsFilter {
                defender: EX,
                require_non_rule_box: true,
                amount: 30,
            }),
            // Hilda
            "84" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyEnergy,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Ignition Energy
            "86" => CardDraft {
                energy_provision: EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard,
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
