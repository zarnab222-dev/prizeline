//! `BLK` — Black Bolt: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{ability, attack, cost_c, cost_p, pick, plain_attack};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{BoardFilter, CardFilter, Condition, Element, EnergyCost, PickDest, PickZone};

define_set! {
    "BLK";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Metal};
    }

    "40" basic("Elgyem", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. [P] relocates one Energy attached to an opposing creature onto a different opposing creature (mandatory when possible, no damage). [C][C][C] deals 40. Alias BLK/120 checked identical."),
        reprints [("BLK", "120")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.move_opp_energy_between_opp_slots();
        })?,
        plain_attack(cost_c(3), 40)?,
    ]);

    "67" basic("Genesect ex", Metal, 220).ex().cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Metal ex 220 HP. Per-copy once-per-turn ability: tutor up to 2 Metal Evolution creatures from the deck, reveal them, take them into hand, shuffle. Two Metal plus one Colorless attack for 150; through the opponent's next turn the attacker takes 30 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprints https://limitlesstcg.com/cards/BLK/161 and https://limitlesstcg.com/cards/BLK/169 share this text."),
        reprints [("BLK", "161"), ("BLK", "169")]
    => creature(Fire, 2)
        .resist(Grass)
        .ability(ability(None, false, |b| {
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
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 1), 150, |b| {
            // Lasting effects expire at the start of turn `now + turns_ahead`, so 2
            // covers exactly the opponent's next turn.
            b.deal_active_damage(150)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
        })?]);

    // Once played, at least one Energy must move (`Done` opens after the first move).
    "83" supporter("N's Plan")
        .verified("Needs at least one Energy that can move from a Benched creature to the Active. Move one or two attached Energy, one at a time, from the user's Benched creatures onto the Active."),
        reprints [("BLK", "163"), ("BLK", "170")]
    => trainer(|b| {
        let (src, dst, energy) = (
            BoardFilter::BenchOnly,
            BoardFilter::ActiveOnly,
            CardFilter::AnyEnergy,
        );
        b.precondition(Condition::CanMoveEnergy { src, dst, energy })
            .move_energy_between(src, dst, energy, 2);
    })?;
}

