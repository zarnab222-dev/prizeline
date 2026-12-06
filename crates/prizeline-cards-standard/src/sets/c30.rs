//! `30C`: canonical printings, reprint aliases, and card authoring.

use super::CREATURE;
use crate::author::{CardDraft, attack, cost_c, cost_p, plain_attack, trigger};
use crate::{PrintingAlias, StandardCardEntry, alias, verified};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::AttackerAction;
use prizeline_core::{Condition, Element, EnergyCost, PassiveEffect, TriggerKind};
use prizeline_dsl::{BuildError, CreatureStage, EffectCategory, ElementType};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Zekrom",
        canonical_set: "30C",
        canonical_number: "56",
        element: Some(ElementType::Lightning),
        hp: 130,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/56",
            "Slash deals 50. Nitro Thunder hits for 80, rising to 160 when its user has Fire Energy.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mew ex",
        canonical_set: "30C",
        canonical_number: "66",
        element: Some(ElementType::Psychic),
        hp: 160,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SwitchActive,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/66",
            "ex (two Prizes). It may use any attack printed on its owner's Benched creatures, still paying that attack's Energy itself. One Psychic deals 30 and then optionally swaps it with a Benched ally. Equivalent printings: https://limitlesstcg.com/cards/30C/152, https://limitlesstcg.com/cards/30C/158.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Gengar ex",
        canonical_set: "30C",
        canonical_number: "90",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::CoinFlipChance,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/90",
            "ex (two Prizes), evolving from Haunter. When attack damage from the opponent knocks it out, its owner flips once and heads knocks out the creature that attacked. Two Darkness put thirteen counters on any one opposing creature. Equivalent printing: https://limitlesstcg.com/cards/30C/154.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Jirachi ex",
        canonical_set: "30C",
        canonical_number: "102",
        element: Some(ElementType::Metal),
        hp: 160,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/30C/102",
            "Basic Metal ex, 160 HP, weak Fire, resists Grass, retreat 1. [C] draws until the attacker's hand holds 7 cards. [C][C][C] deals 150 to the defending Active without Weakness, Resistance, or any effects on that defender. Alias 30C/155 checked identical.",
        ),
        ..CREATURE
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("30C", "152", "30C", "66"),
    alias("30C", "158", "30C", "66"),
    alias("30C", "154", "30C", "90"),
    alias("30C", "155", "30C", "102"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning};
    let dark2 = EnergyCost::single(Darkness, 2, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Zekrom
            "56" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Mew ex
            "66" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 0,
                passive: PassiveEffect::CanUseOwnBenchAttacks,
                attacks: vec![attack(cost_p(), 30, |b| {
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
                })?],
                ..CardDraft::default()
            },
            // Gengar ex
            "90" => CardDraft {
                evolves_from: Some("Haunter"),
                weakness: Some(Fighting),
                retreat: 2,
                trigger: Some(trigger(
                    TriggerKind::OnHostKnockedOutByOppAttack,
                    false,
                    None,
                    |b| {
                        b.on_heads(|b| {
                            b.act_on_attacker(AttackerAction::KnockOut);
                        });
                    },
                )?),
                attacks: vec![attack(dark2, 0, |b| {
                    b.place_counters_on_chosen_opp_slot(13);
                })?],
                ..CardDraft::default()
            },
            // Jirachi ex
            "102" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw_until_hand_size(WISH_GRANTER_HAND_SIZE);
                    })?,
                    attack(cost_c(3), 150, |b| {
                        b.deal_raw_active_damage(150, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Hand size Wish Granter draws up to.
const WISH_GRANTER_HAND_SIZE: u8 = 7;
