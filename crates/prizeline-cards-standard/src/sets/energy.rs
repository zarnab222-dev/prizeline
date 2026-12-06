//! `MEE` — Mega Evolution Basic Energy: canonical printings, reprint aliases, and card authoring.

use super::ENERGY;
use crate::author::CardDraft;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref};
use prizeline_dsl::{BuildError, ElementType, EnergyKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Grass Energy",
        canonical_set: "MEE",
        canonical_number: "9",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Grass),
        provenance: card_ref(
            "limitless:MEE/9; official-rulebook-2026-02",
            "Basic Grass Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Fire Energy",
        canonical_set: "MEE",
        canonical_number: "10",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Fire),
        provenance: card_ref(
            "limitless:MEE/10; official-rulebook-2026-02",
            "Basic Fire Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Water Energy",
        canonical_set: "MEE",
        canonical_number: "11",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Water),
        provenance: card_ref(
            "limitless:MEE/11; official-rulebook-2026-02",
            "Basic Water Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Lightning Energy",
        canonical_set: "MEE",
        canonical_number: "12",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Lightning),
        provenance: card_ref(
            "limitless:MEE/12; official-rulebook-2026-02",
            "Basic Lightning Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Psychic Energy",
        canonical_set: "MEE",
        canonical_number: "13",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Psychic),
        provenance: card_ref(
            "limitless:MEE/13; official-rulebook-2026-02",
            "Basic Psychic Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Fighting Energy",
        canonical_set: "MEE",
        canonical_number: "14",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Fighting),
        provenance: card_ref(
            "limitless:MEE/14; official-rulebook-2026-02",
            "Basic Fighting Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Darkness Energy",
        canonical_set: "MEE",
        canonical_number: "15",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Darkness),
        provenance: card_ref(
            "limitless:MEE/15; official-rulebook-2026-02",
            "Basic Darkness Energy",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Metal Energy",
        canonical_set: "MEE",
        canonical_number: "16",
        energy_kind: Some(EnergyKind::Basic),
        element: Some(ElementType::Metal),
        provenance: card_ref(
            "limitless:MEE/16; official-rulebook-2026-02",
            "Basic Metal Energy",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("MEE", "1", "MEE", "9"),
    alias("SVE", "1", "MEE", "9"),
    alias("SVE", "9", "MEE", "9"),
    alias("MEE", "3", "MEE", "11"),
    alias("SVE", "3", "MEE", "11"),
    alias("SVE", "11", "MEE", "11"),
    alias("MEE", "4", "MEE", "12"),
    alias("SVE", "4", "MEE", "12"),
    alias("SVE", "12", "MEE", "12"),
    alias("MEE", "6", "MEE", "14"),
    alias("SVE", "6", "MEE", "14"),
    alias("SVE", "14", "MEE", "14"),
    alias("SVE", "22", "MEE", "14"),
    alias("MEE", "8", "MEE", "16"),
    alias("SVE", "8", "MEE", "16"),
    alias("SVE", "16", "MEE", "16"),
    alias("SVE", "24", "MEE", "16"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Grass Energy / Water Energy / Lightning Energy
            "9" | "11" | "12" => CardDraft::default(),
            // Fire Energy / Psychic Energy / Darkness Energy
            "10" | "13" | "15" => CardDraft::default(),
            // Fighting Energy / Metal Energy
            "14" | "16" => CardDraft::default(),
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
