//! `MEP` — Mega Evolution Black Star Promos: canonical printings, reprint aliases, and card authoring.

use super::CREATURE;
use crate::author::{CardDraft, attack};
use crate::{PrintingAlias, StandardCardEntry, verified};
use prizeline_core::{CardFilter, Element, EnergyCost};
use prizeline_dsl::{BuildError, EffectCategory, ElementType};

pub(super) const ENTRIES: &[StandardCardEntry] = &[StandardCardEntry {
    canonical_name: "Charmander",
    canonical_set: "MEP",
    canonical_number: "38",
    element: Some(ElementType::Fire),
    hp: 80,
    categories: &[
        EffectCategory::ActiveAttackDamage,
        EffectCategory::EnergyRemoval,
    ],
    provenance: verified(
        "https://limitlesstcg.com/cards/MEP/38",
        "Ember hits for 30 before its user discards one attached Energy of its choice.",
    ),
    ..CREATURE
}];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fire, Water};

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Charmander
            "38" => CardDraft {
                weakness: Some(Water),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                    b.deal_active_damage(30).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
