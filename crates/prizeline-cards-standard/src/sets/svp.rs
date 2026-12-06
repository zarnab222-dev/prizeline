//! `SVP` — Scarlet & Violet Black Star Promos: canonical printings, reprint aliases, and card authoring.

use super::CREATURE;
use crate::author::{CardDraft, attack};
use crate::{PrintingAlias, StandardCardEntry, verified};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{COND_POISONED, Element, EnergyCost, PassiveEffect};
use prizeline_dsl::{BuildError, EffectCategory, ElementType};

pub(super) const ENTRIES: &[StandardCardEntry] = &[StandardCardEntry {
    canonical_name: "Pecharunt",
    canonical_set: "SVP",
    canonical_number: "149",
    element: Some(ElementType::Darkness),
    hp: 80,
    categories: &[
        EffectCategory::ActiveAttackDamage,
        EffectCategory::ApplySpecialCondition,
        EffectCategory::PlaceDamageCounters,
        EffectCategory::PlayRestrictionLock,
    ],
    provenance: verified(
        "https://limitlesstcg.com/cards/SVP/149",
        "While Active, increases the opposing Poison checkup by five counters. Its attack hits for 10, inflicts Poison and bars the defender from retreating on the following turn.",
    ),
    ..CREATURE
}];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Pecharunt
            "149" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                passive: PassiveEffect::ExtraPoisonCheckupWhileActive { counters: 5 },
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 1), 10, |b| {
                    b.deal_active_damage(10)
                        .apply_condition(Opponent, COND_POISONED)
                        .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                })?],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
