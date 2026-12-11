//! `SVI` — Scarlet & Violet: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::pick;
use prizeline_core::bytecode::TopDeckRest;
use prizeline_core::{CardFilter, Condition, PickDest, PickZone, RelSeat};

define_set! {
    "SVI";
    prelude {
        use RelSeat::Actor;
    }

    "171" item("Energy Retrieval").cats(&[DiscardRecovery])
        .verified("Item moving one or two Basic Energy cards from the discard to hand; Special Energy never qualifies."),
        reprints [("CRI", "108"), ("CRZ", "127"), ("SSH", "160"), ("WHT", "82")]
    => trainer(|b| {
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
    })?;

    "186" item("Pokégear 3.0").cats(&[DeckSearchAndShuffle])
        .verified_src("limitless:SVI/186; limitless:BLK/84; official-rulebook-2026-02", "Item: look at the top 7 cards of your deck; you may reveal a Supporter found there and put it into your hand; shuffle the other cards back into the deck"),
        reprints [("BLK", "84")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_revealed(7, 0, 1, CardFilter::Supporter, TopDeckRest::ShuffleIntoDeck);
    })?;
}

