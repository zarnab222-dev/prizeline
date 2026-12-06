//! `SVI` — Scarlet & Violet: canonical printings, reprint aliases, and card authoring.

use super::TRAINER;
use crate::author::{CardDraft, pick, prog};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::bytecode::TopDeckRest;
use prizeline_core::{CardFilter, Condition, PickDest, PickZone, RelSeat};
use prizeline_dsl::{BuildError, EffectCategory, TrainerKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Energy Retrieval",
        canonical_set: "SVI",
        canonical_number: "171",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:SVI/171; official-rulebook-2026-02",
            "Recover up to 2 Basic Energy from discard pile to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Pokégear 3.0",
        canonical_set: "SVI",
        canonical_number: "186",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "limitless:SVI/186; limitless:BLK/84; official-rulebook-2026-02",
            "Item: look at the top 7 cards of your deck; you may reveal a Supporter found there and put it into your hand; shuffle the other cards back into the deck",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("CRI", "108", "SVI", "171"),
    alias("CRZ", "127", "SVI", "171"),
    alias("SSH", "160", "SVI", "171"),
    alias("WHT", "82", "SVI", "171"),
    alias("BLK", "84", "SVI", "186"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use RelSeat::Actor;

    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Energy Retrieval
            "171" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Pokégear 3.0
            "186" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_revealed(
                            7,
                            0,
                            1,
                            CardFilter::Supporter,
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
