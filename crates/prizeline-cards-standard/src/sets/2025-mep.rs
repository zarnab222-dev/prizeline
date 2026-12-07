//! `MEP` — Mega Evolution Black Star Promos: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::attack;
use prizeline_core::{CardFilter, Element, EnergyCost};

define_set! {
    "MEP";
    prelude {
        use Element::{Fire, Water};
    }

    "38" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Ember hits for 30 before its user discards one attached Energy of its choice.")
    => creature(Water, 2).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
        b.deal_active_damage(30)
            .move_host_energy(1, 1, CardFilter::AnyEnergy, false, false);
    })?]);
}

