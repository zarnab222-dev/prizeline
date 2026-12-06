//! `30C`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{attack, cost_c, cost_p, plain_attack, trigger};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::AttackerAction;
use prizeline_core::{Condition, Element, EnergyCost, PassiveEffect, TriggerKind};

define_set! {
    "30C";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning};
        let dark2 = EnergyCost::single(Darkness, 2, 0);
    }

    "56" basic("Zekrom", Lightning, 130).cats(&[ActiveAttackDamage])
        .verified("Slash deals 50. Nitro Thunder hits for 80, rising to 160 when its user has Fire Energy.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 1), 50)?,
        attack(EnergyCost::single(Lightning, 1, 2), 80, |b| {
            b.if_else(
                Condition::HostHasEnergy(Fire),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ]);

    "66" basic("Mew ex", Psychic, 160).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, SwitchActive])
        .verified("ex (two Prizes). It may use any attack printed on its owner's Benched creatures, still paying that attack's Energy itself. One Psychic deals 30 and then optionally swaps it with a Benched ally. Equivalent printings: https://limitlesstcg.com/cards/30C/152, https://limitlesstcg.com/cards/30C/158."),
        reprints [("30C", "152"), ("30C", "158")]
    => creature(Darkness, 0)
        .resist(Fighting)
        .passive(PassiveEffect::CanUseOwnBenchAttacks)
        .attacks(vec![attack(cost_p(), 30, |b| {
            b.deal_active_damage(30);
            b.when(Condition::HasBenchCreature(Actor), |b| {
                let stay = b.declare_label();
                let swap = b.declare_label();
                let done = b.declare_label();
                b.choose_mode_to(&[stay, swap])
                    .bind_label(stay)
                    .jump_to(done)
                    .bind_label(swap)
                    .switch_active(Actor)
                    .bind_label(done);
            });
        })?]);

    "90" stage2("Gengar ex", Darkness, 280).ex()
        .cats(&[ReactiveTrigger, CoinFlipChance, PlaceDamageCounters])
        .verified("ex (two Prizes), evolving from Haunter. When attack damage from the opponent knocks it out, its owner flips once and heads knocks out the creature that attacked. Two Darkness put thirteen counters on any one opposing creature. Equivalent printing: https://limitlesstcg.com/cards/30C/154."),
        reprints [("30C", "154")]
    => creature(Fighting, 2)
        .evolves("Haunter")
        .trigger(trigger(
            TriggerKind::OnHostKnockedOutByOppAttack,
            false,
            None,
            |b| {
                b.on_heads(|b| {
                    b.act_on_attacker(AttackerAction::KnockOut);
                });
            },
        )?)
        .attacks(vec![attack(dark2, 0, |b| {
            b.place_counters_on_chosen_opp_slot(13);
        })?]);

    "102" basic("Jirachi ex", Metal, 160).ex().cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Metal ex, 160 HP, weak Fire, resists Grass, retreat 1. [C] draws until the attacker's hand holds 7 cards. [C][C][C] deals 150 to the defending Active without Weakness, Resistance, or any effects on that defender. Alias 30C/155 checked identical."),
        reprints [("30C", "155")]
    => creature(Fire, 1).resist(Grass).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw_until_hand_size(WISH_GRANTER_HAND_SIZE);
        })?,
        attack(cost_c(3), 150, |b| {
            b.deal_raw_active_damage(150, true);
        })?,
    ]);
}


/// Hand size Wish Granter draws up to.
const WISH_GRANTER_HAND_SIZE: u8 = 7;
