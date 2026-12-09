//! `MEP` — Mega Evolution Black Star Promos: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::attack;
use prizeline_core::{BoardFilter, CardFilter, Element, EnergyCost};

define_set! {
    "MEP";
    prelude {
        use Element::{Fighting, Fire, Psychic, Water};
    }

    "38" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Ember hits for 30 before its user discards one attached Energy of its choice.")
    => creature(Water, 2).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
        b.deal_active_damage(30)
            .move_host_energy(1, 1, CardFilter::AnyEnergy, false, false);
    })?]);

    "95" stage1("Lucario", Fighting, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fighting from Riolu, 120 HP, weak Psychic, retreat 2. Two Fighting plus Colorless deal 100 to the opposing Active and 60 to one opposing Benched creature (no Weakness or Resistance on the Bench). Equivalent printing: https://limitlesstcg.com/cards/30C/83."),
        reprints [("30C", "83")]
    => creature(Psychic, 2).evolves("Riolu").attacks(vec![attack(
        EnergyCost::single(Fighting, 2, 1),
        100,
        |b| {
            b.deal_active_damage(100)
                .bench_snipe_filtered(60, BoardFilter::BenchOnly, false, 1);
        },
    )?]);
}

