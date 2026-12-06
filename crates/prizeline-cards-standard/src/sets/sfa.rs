//! `SFA` — Shrouded Fable: canonical printings, reprint aliases, and card authoring.

use super::shared::trainer_draft;
use super::{CREATURE, TRAINER};
use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{Comparison, DamageScale, HitKind, TargetedHits};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, EffectCategory, ElementType, TrainerKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Rowlet",
        canonical_set: "SFA",
        canonical_number: "3",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/3",
            "One Colorless draws one card. One Grass deals 10 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tapu Bulu",
        canonical_set: "SFA",
        canonical_number: "6",
        element: Some(ElementType::Grass),
        hp: 140,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/6",
            "Deals 220 to the defender and 30 recoil to the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Okidogi ex",
        canonical_set: "SFA",
        canonical_number: "36",
        element: Some(ElementType::Darkness),
        hp: 250,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ApplySpecialCondition,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/36",
            "The first attack fetches zero to two basic Darkness Energy onto the attacker and randomizes the searched deck. A successful attachment poisons the attacker. Its other attack hits for 260 while poisoned or 130 otherwise.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Pecharunt ex",
        canonical_set: "SFA",
        canonical_number: "39",
        element: Some(ElementType::Darkness),
        hp: 190,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ApplySpecialCondition,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/39",
            "Promote a Benched Darkness Pokémon of a different name and Poison it. All copies share one use per turn. The attack scales by 60 per Prize taken by the opponent. Equivalent printings: https://limitlesstcg.com/cards/SFA/85, https://limitlesstcg.com/cards/SFA/93, https://limitlesstcg.com/cards/SFA/95, and https://limitlesstcg.com/cards/PRE/163.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Genesect",
        canonical_set: "SFA",
        canonical_number: "40",
        element: Some(ElementType::Metal),
        hp: 110,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:SFA/40; official-rulebook-2026-02",
            "Continuous ACE SPEC hand-play lock while Tool attached",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Kyurem",
        canonical_set: "SFA",
        canonical_number: "47",
        element: Some(ElementType::Dragon),
        hp: 130,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/47",
            "Plasma Bane replaces Trifrost's cost with one Colorless while a Colress-named card is in the opposing discard. Discard the user's entire Energy attachment pile, then deal 110 to each of three distinct opposing targets (all available if fewer).",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Eevee",
        canonical_set: "SFA",
        canonical_number: "50",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/50",
            "Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless: find zero to three Basic Energy with pairwise distinct types, show them, take them, randomize the deck. Two Colorless for 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Academy at Night",
        canonical_set: "SFA",
        canonical_number: "54",
        trainer_kind: Some(TrainerKind::Stadium),
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/54",
            "Stadium usable by whichever player is taking the turn, once in each of their turns: move one card of their choice from hand to the top of their own deck. Requires a non-empty hand; no shuffle.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Colress's Tenacity",
        canonical_set: "SFA",
        canonical_number: "57",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/57",
            "Supporter: tutor one Stadium card and one Energy card from the deck, reveal them, take them into hand, then shuffle. Reprint https://limitlesstcg.com/cards/SFA/87 shares this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Powerglass",
        canonical_set: "SFA",
        canonical_number: "63",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DiscardRecovery,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/63",
            "Tool. When its owner's turn ends (after any attack, before Checkup), if the holder is in the Active Spot, the owner may move one Basic Energy from their discard onto the holder.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Xerosic's Machinations",
        canonical_set: "SFA",
        canonical_number: "64",
        trainer_kind: Some(TrainerKind::Supporter),
        provenance: verified(
            "https://limitlesstcg.com/cards/SFA/64",
            "The opponent picks and discards hand cards until three remain; playable only while the opponent holds more than three cards.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("SFA", "65", "SFA", "6"),
    alias("PRE", "163", "SFA", "39"),
    alias("SFA", "85", "SFA", "39"),
    alias("SFA", "93", "SFA", "39"),
    alias("SFA", "95", "SFA", "39"),
    alias("SFA", "87", "SFA", "57"),
    alias("SFA", "97", "SFA", "63"),
    alias("SFA", "89", "SFA", "64"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Metal, Water};
    use PickDest::ActorHand;
    use PickZone::Deck;
    use RelSeat::Actor;
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let grass = EnergyCost::single(Grass, 1, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Rowlet
            "3" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(grass, 10)?,
                ],
                ..CardDraft::default()
            },
            // Tapu Bulu
            "6" => CardDraft {
                attacks: vec![attack(EnergyCost::single(Grass, 2, 2), 220, |b| {
                    b.deal_active_damage(220).self_attack_damage(30);
                })?],
                ..fire_weak_creature(3, None)
            },
            // Okidogi ex
            "36" => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::BasicEnergyOfElement(Darkness),
                                0,
                                2,
                                PickDest::AttachToHost,
                                true,
                            );
                            b.shuffle_deck(Actor)
                                .when(Condition::LastCountPositive, |b| {
                                    b.apply_condition(Actor, COND_POISONED);
                                });
                        });
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 1), 130, |b| {
                        b.if_else(
                            Condition::HostHasCondition(COND_POISONED),
                            |b| {
                                b.deal_active_damage(260);
                            },
                            |b| {
                                b.deal_active_damage(130);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Pecharunt ex
            "39" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                ability: Some(ability(Some(10), false, |b| {
                    let bench = BoardFilter::BenchOfElementExcludingSourceSpecies(Darkness);
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: bench,
                    })
                    .switch_own_matching_bench_to_active(bench, true);
                })?),
                attacks: vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
                    b.deal_scaled_damage(0, 60, DamageScale::OppPrizesTaken, false);
                })?],
                ..CardDraft::default()
            },
            // Genesect
            "40" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                passive: PassiveEffect::LockOpponentAceSpecWhileToolAttached,
                attacks: vec![plain_attack(EnergyCost::single(Metal, 1, 2), 100)?],
                ..CardDraft::default()
            },
            // Kyurem
            "47" => {
                // The first definition index plus one identifies all printings with this name.
                let colress = crate::worlds_2026::card_def_id("Colress's Tenacity")
                    .expect("registered Colress Supporter");
                CardDraft {
                    retreat: 2,
                    passive_when: Some(Condition::HasZoneMatching {
                        seat: RelSeat::Opponent,
                        zone: PickZone::Discard,
                        filter: CardFilter::HasSpecies(colress.0 + 1),
                        min: 1,
                    }),
                    passive: PassiveEffect::AttackCostOverride {
                        attack_slot: 0,
                        cost: cost_c(1),
                    },
                    attacks: vec![attack(EnergyCost::dual(Water, 2, Metal, 2, 1), 0, |b| {
                        b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                            .targeted_hits(TargetedHits {
                                seat: RelSeat::Opponent,
                                filter: BoardFilter::Any,
                                picks: 3,
                                distinct: true,
                                all_matching: false,
                                per_slot_coin: false,
                                base: 110,
                                per_unit: 0,
                                scale: DamageScale::None,
                                kind: HitKind::Damage {
                                    apply_wr: true,
                                    ignore_effects: false,
                                },
                            });
                    })?],
                    ..CardDraft::default()
                }
            }
            // Eevee
            "50" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            b.pick_from_zone(
                                Actor,
                                Deck,
                                CardFilter::BasicEnergy,
                                0,
                                3,
                                true,
                                ActorHand,
                                true,
                            );
                            b.when(Condition::DeckNonEmpty(Actor), |b| {
                                b.shuffle_deck(Actor);
                            });
                        });
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            // Academy at Night
            "54" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HandNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        1,
                        1,
                        PickDest::ActorTopDeckOrdered,
                        false,
                    );
                })?),
                ..CardDraft::default()
            },
            // Colress's Tenacity
            "57" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .search_deck_pair_to_hand(CardFilter::Stadium, CardFilter::AnyEnergy);
                })?),
                ..CardDraft::default()
            },
            // Powerglass
            "63" => CardDraft {
                trigger: Some(trigger(TriggerKind::OnOwnerEndOfTurn, true, None, |b| {
                    b.preconditions([
                        Condition::HostIsActive,
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: CardFilter::BasicEnergy,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        1,
                        PickDest::AttachToHost,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Xerosic's Machinations
            "64" => trainer_draft(|b| {
                b.precondition(Condition::HandSize {
                    seat: Opponent,
                    cmp: Comparison::Gt,
                    n: 3,
                })
                .discard_hand_down_to(Opponent, 3);
            })?,
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
