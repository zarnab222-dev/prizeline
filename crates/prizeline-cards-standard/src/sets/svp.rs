//! `SVP` — Scarlet & Violet Black Star Promos: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::attack;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{COND_POISONED, Element, EnergyCost, PassiveEffect};

define_set! {
    "SVP";
    prelude {
        use Element::{Darkness, Fighting};
    }

    "149" basic("Pecharunt", Darkness, 80)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, PlaceDamageCounters, PlayRestrictionLock])
        .verified("While Active, increases the opposing Poison checkup by five counters. Its attack hits for 10, inflicts Poison and bars the defender from retreating on the following turn.")
    => creature(Fighting, 1)
        .passive(PassiveEffect::ExtraPoisonCheckupWhileActive { counters: 5 })
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 10, |b| {
            b.deal_active_damage(10)
                .apply_condition(Opponent, COND_POISONED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
        })?]);
}

