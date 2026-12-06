//! `SFA` — Shrouded Fable: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, trigger};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{Comparison, DamageScale, HitKind, TargetedHits};
use prizeline_core::{
    BoardFilter, COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};

define_set! {
    "SFA";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Metal, Water};
        use PickDest::ActorHand;
        use PickZone::Deck;
        use RelSeat::Actor;
        let grass = EnergyCost::single(Grass, 1, 0);
    }

    "3" basic("Rowlet", Grass, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("One Colorless draws one card. One Grass deals 10 damage.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(grass, 10)?,
    ]);

    "6" basic("Tapu Bulu", Grass, 140).cats(&[ActiveAttackDamage])
        .verified("Deals 220 to the defender and 30 recoil to the attacker."),
        reprints [("SFA", "65")]
    => creature(Fire, 3).attacks(vec![attack(EnergyCost::single(Grass, 2, 2), 220, |b| {
        b.deal_active_damage(220).self_attack_damage(30);
    })?]);

    "36" basic("Okidogi ex", Darkness, 250).ex()
        .cats(&[DeckSearchAndShuffle, ApplySpecialCondition, ActiveAttackDamage])
        .verified("The first attack fetches zero to two basic Darkness Energy onto the attacker and randomizes the searched deck. A successful attachment poisons the attacker. Its other attack hits for 260 while poisoned or 130 otherwise.")
    => creature(Fighting, 3).attacks(vec![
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
    ]);

    "39" basic("Pecharunt ex", Darkness, 190).ex()
        .cats(&[SwitchActive, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Promote a Benched Darkness Pokémon of a different name and Poison it. All copies share one use per turn. The attack scales by 60 per Prize taken by the opponent. Equivalent printings: https://limitlesstcg.com/cards/SFA/85, https://limitlesstcg.com/cards/SFA/93, https://limitlesstcg.com/cards/SFA/95, and https://limitlesstcg.com/cards/PRE/163."),
        reprints [("PRE", "163"), ("SFA", "85"), ("SFA", "93"), ("SFA", "95")]
    => creature(Fighting, 1)
        .ability(ability(Some(10), false, |b| {
            let bench = BoardFilter::BenchOfElementExcludingSourceSpecies(Darkness);
            b.precondition(Condition::HasBoardMatching {
                seat: Actor,
                filter: bench,
            })
            .switch_own_matching_bench_to_active(bench, true);
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
            b.deal_scaled_damage(0, 60, DamageScale::OppPrizesTaken, false);
        })?]);

    "40" basic("Genesect", Metal, 110).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .draft("Continuous ACE SPEC hand-play lock while Tool attached")
    => creature(Fire, 1)
        .resist(Grass)
        .passive(PassiveEffect::LockOpponentAceSpecWhileToolAttached)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 2), 100)?]);

    "47" basic("Kyurem", Dragon, 130)
        .cats(&[ContinuousStatModifier, BenchSnipeDamage, EnergyRemoval])
        .verified("Plasma Bane replaces Trifrost's cost with one Colorless while a Colress-named card is in the opposing discard. Discard the user's entire Energy attachment pile, then deal 110 to each of three distinct opposing targets (all available if fewer).")
    => CardDraft {
        passive_when: Some(Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: PickZone::Discard,
            filter: CardFilter::HasSpecies(registry_species("Colress's Tenacity")),
            min: 1,
        }),
        passive: PassiveEffect::AttackCostOverride {
            attack_slot: 0,
            cost: cost_c(1),
        },
        ..no_weakness(2).attacks(vec![attack(EnergyCost::dual(Water, 2, Metal, 2, 1), 0, |b| {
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
        })?])
    };

    "50" basic("Eevee", Colorless, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless: find zero to three Basic Energy with pairwise distinct types, show them, take them, randomize the deck. Two Colorless for 20.")
    => creature(Fighting, 1).attacks(vec![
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
    ]);

    "54" stadium("Academy at Night")
        .verified("Stadium usable by whichever player is taking the turn, once in each of their turns: move one card of their choice from hand to the top of their own deck. Requires a non-empty hand; no shuffle.")
    => stadium_draft(|b| {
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
    })?;

    "57" supporter("Colress's Tenacity").cats(&[DeckSearchAndShuffle])
        .verified("Supporter: tutor one Stadium card and one Energy card from the deck, reveal them, take them into hand, then shuffle. Reprint https://limitlesstcg.com/cards/SFA/87 shares this text."),
        reprints [("SFA", "87")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .search_deck_pair_to_hand(CardFilter::Stadium, CardFilter::AnyEnergy);
    })?;

    "63" tool("Powerglass").cats(&[ReactiveTrigger, DiscardRecovery])
        .verified("Tool. When its owner's turn ends (after any attack, before Checkup), if the holder is in the Active Spot, the owner may move one Basic Energy from their discard onto the holder."),
        reprints [("SFA", "97")]
    => CardDraft::default().trigger(trigger(TriggerKind::OnOwnerEndOfTurn, true, None, |b| {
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
    })?);

    "64" supporter("Xerosic's Machinations")
        .verified("The opponent picks and discards hand cards until three remain; playable only while the opponent holds more than three cards."),
        reprints [("SFA", "89")]
    => trainer(|b| {
        b.precondition(Condition::HandSize {
            seat: Opponent,
            cmp: Comparison::Gt,
            n: 3,
        })
        .discard_hand_down_to(Opponent, 3);
    })?;
}

