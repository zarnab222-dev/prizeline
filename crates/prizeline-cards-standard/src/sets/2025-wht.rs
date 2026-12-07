//! `WHT` — White Flare: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{attack, pick};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat,
};

define_set! {
    "WHT";
    prelude {
        use Element::{Darkness, Fighting, Psychic};
        use RelSeat::Actor;
    }

    "44" basic("Frillish", Psychic, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its attack hits for 20 and stops the opponent from playing Item cards from hand during their next turn. Printed Fighting resistance is -30. Equivalent printing: https://limitlesstcg.com/cards/WHT/126."),
        reprints [("WHT", "126")]
    => creature(Darkness, 3).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 0),
        20,
        |b| {
            b.deal_active_damage(20)
                .add_seat_lock(EffectKind::ItemLock, 2);
        },
    )?]);

    "45" stage1("Jellicent ex", Psychic, 270).ex().cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its Active ability bars opposing hand plays of Items and Tools. Two surplus Energy units increase its attack from 80 to 160.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Frillish")
        .passive(PassiveEffect::LockOppItemsAndToolsWhileActive)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 80, |b| {
            b.if_else(
                Condition::HostExtraEnergyAtLeast(2),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?]);

    "80" tool("Brave Bangle").cats(&[ContinuousStatModifier])
        .verified("A host lacking a Rule Box adds 30 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PBL/104."),
        reprints [("PBL", "104")]
    => passive(PassiveEffect::HostDamageBoostVsFilter {
        defender: EX,
        require_non_rule_box: true,
        amount: 30,
    });

    "84" supporter("Hilda").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for 1 Evolution Pokemon and 1 Energy card to hand")
    => trainer(|b| {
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
    })?;

    "86" special_energy("Ignition Energy").typed(Colorless).cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/WHT/86; official-rulebook-2026-02", "Special Energy: provides [C] on a Basic or [C][C][C] on an Evolution host; discarded at the end of its owner's turn"),
        reprints [("PFL", "124")]
    => energy(EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard);
}

