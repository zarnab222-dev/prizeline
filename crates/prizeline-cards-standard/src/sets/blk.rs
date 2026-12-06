//! `BLK` — Black Bolt: canonical printings, reprint aliases, and card authoring.

use super::shared::trainer_draft;
use super::{CREATURE, TRAINER};
use crate::author::{CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack};
use crate::{PrintingAlias, StandardCardEntry, alias, verified};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone};
use prizeline_dsl::{BuildError, EffectCategory, ElementType, TrainerKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Elgyem",
        canonical_set: "BLK",
        canonical_number: "40",
        element: Some(ElementType::Psychic),
        hp: 60,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/BLK/40",
            "Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. [P] relocates one Energy attached to an opposing creature onto a different opposing creature (mandatory when possible, no damage). [C][C][C] deals 40. Alias BLK/120 checked identical.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Genesect ex",
        canonical_set: "BLK",
        canonical_number: "67",
        element: Some(ElementType::Metal),
        hp: 220,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/BLK/67",
            "Basic Metal ex 220 HP. Per-copy once-per-turn ability: tutor up to 2 Metal Evolution creatures from the deck, reveal them, take them into hand, shuffle. Two Metal plus one Colorless attack for 150; through the opponent's next turn the attacker takes 30 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprints https://limitlesstcg.com/cards/BLK/161 and https://limitlesstcg.com/cards/BLK/169 share this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Plan",
        canonical_set: "BLK",
        canonical_number: "83",
        trainer_kind: Some(TrainerKind::Supporter),
        provenance: verified(
            "https://limitlesstcg.com/cards/BLK/83",
            "Needs at least one Energy that can move from a Benched creature to the Active. Move one or two attached Energy, one at a time, from the user's Benched creatures onto the Active.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("BLK", "120", "BLK", "40"),
    alias("BLK", "161", "BLK", "67"),
    alias("BLK", "169", "BLK", "67"),
    alias("BLK", "163", "BLK", "83"),
    alias("BLK", "170", "BLK", "83"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Elgyem
            "40" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        b.move_opp_energy_between_opp_slots();
                    })?,
                    plain_attack(cost_c(3), 40)?,
                ],
                ..CardDraft::default()
            },
            // Genesect ex
            "67" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionOfElement(Metal),
                        0,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![attack(EnergyCost::single(Metal, 2, 1), 150, |b| {
                    // Lasting effects expire at the start of turn `now + turns_ahead`, so 2
                    // covers exactly the opponent's next turn.
                    b.deal_active_damage(150)
                        .apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
                })?],
                ..CardDraft::default()
            },
            // N's Plan
            // Once played, at least one Energy must move (`Done` opens after the first move).
            "83" => trainer_draft(|b| {
                let (src, dst, energy) = (
                    BoardFilter::BenchOnly,
                    BoardFilter::ActiveOnly,
                    CardFilter::AnyEnergy,
                );
                b.precondition(Condition::CanMoveEnergy { src, dst, energy })
                    .move_energy_between(src, dst, energy, 2);
            })?,
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
