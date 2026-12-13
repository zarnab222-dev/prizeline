//! `CRI`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{ability, attack, cost_c, pick, plain_attack};
use prizeline_core::RelSeat::Actor;
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_PARALYZED, COND_POISON_HEAVY, COND_POISONED, CardFilter, Condition,
    EffectKind, Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat,
};

define_set! {
    "CRI";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Water};
        use PickDest::{ActorDeck, ActorDiscard};
        use PickZone::{Discard, Hand};
        use RelSeat::{Actor, Opponent};
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let two_water = EnergyCost::single(Water, 2, 0);
        let lightning_colorless = EnergyCost::single(Lightning, 1, 1);
    }

    "1" basic("Weedle", Grass, 50).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, Fire Weakness, retreat 1. Its single-Grass attack flips one coin and deals 30 only on heads; tails deals nothing.")
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
        b.on_heads(|b| {
            b.deal_active_damage(30);
        });
    })?]);

    "2" stage1("Kakuna", Grass, 80).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Reduce incoming attack damage by 20 after type modifiers. A single Grass pays for 20 damage.")
    => creature(Fire, 3)
        .evolves("Weedle")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 20 })
        .attacks(vec![plain_attack(leaf, 20)?]);

    "3" stage2("Beedrill ex", Grass, 310).ex().cats(&[ActiveAttackDamage])
        .verified("One Grass pays for 110 damage per friendly Beedrill or Beedrill ex in play, including the attacker.")
    => creature(Fire, 1)
        .evolves("Kakuna")
        .attacks(vec![attack(leaf, 0, |b| {
            let bees = beedrill_filter(crate::worlds_2026::card_def_id);
            b.deal_scaled_damage(0, 110, DamageScale::BoardCount(Actor, bees), false);
        })?]);

    "20" basic("Froakie", Water, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Its Colorless attack draws one. Its Water attack deals 10.")
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(water, 10)?,
    ]);

    "21" stage1("Frogadier", Water, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Searches for zero to three creatures, publicly identifies the picks, then shuffles. Its second attack deals 50.")
    => creature(Lightning, 1).evolves("Froakie").attacks(vec![
        attack(water, 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::AnyCreature,
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?,
        plain_attack(two_water, 50)?,
    ]);

    "22" stage2("Mega Greninja ex", Water, 350).mega_ex()
        .cats(&[PlaceDamageCounters, EnergyRemoval, ActiveAttackDamage])
        .verified("While Active, each copy may pay a Basic Water from hand to place six counters once per turn. Returning one attached Water adds 80 to its 120 damage.")
    => creature(Lightning, 1)
        .evolves("Frogadier")
        .ability(ability(None, false, |b| {
            let cost = CardFilter::BasicEnergyOfElement(Water);
            b.preconditions([
                Condition::HostIsActive,
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: cost,
                    min: 1,
                },
            ]);
            pick(b, PickZone::Hand, cost, 1, 1, PickDest::ActorDiscard, false);
            b.place_counters_on_chosen_opp_slot(6);
        })?)
        .attacks(vec![attack(two_water, 120, |b| {
            b.move_host_energy(0, 1, CardFilter::EnergyProviding(Water), true, false)
                .deal_scaled_damage(120, 80, DamageScale::LastCount, false);
        })?]);

    "27" basic("Mareep", Lightning, 70)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Lightning plus Colorless deals 20, then heads inflicts Paralysis on the defender.")
    => creature(Fighting, 2).attacks(vec![attack(lightning_colorless, 20, |b| {
        b.deal_active_damage(20).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "28" stage1("Flaaffy", Lightning, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Lightning plus Colorless deals 40 and bars the opponent from playing Items from hand for their next turn.")
    => creature(Fighting, 2).evolves("Mareep").attacks(vec![attack(
        lightning_colorless,
        40,
        |b| {
            b.deal_active_damage(40)
                .add_seat_lock(EffectKind::ItemLock, 2);
        },
    )?]);

    "29" stage2("Ampharos", Lightning, 160)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .verified("While both hands hold the same number of cards, its attacks deal 80 more to the opposing Active before Weakness and Resistance. Lightning plus Colorless deals 140 and that attack is unusable during its owner's next turn."),
        reprints [("CRI", "90"), ("MEP", "75")]
    => creature(Fighting, 2)
        .evolves("Flaaffy")
        .passive(PassiveEffect::ActiveDamageBoostWhileCondition {
            cond: Condition::HandSizesEqual,
            amount: 80,
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 1, 1),
            140,
            |b| {
                b.deal_active_damage(140)
                    .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
            },
        )?]);

    "58" basic("Skrelp", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Fighting, retreat 1. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "59" basic("Beldum", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 70 HP, distinct from the TEF 113 printing. One-Metal attack for a flat 10; Metal plus Colorless attack for a flat 20. Weak Fire, resists Grass, retreat 1.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Metal, 1, 1), 20)?,
    ]);

    "61" stage2("Metagross", Metal, 180).cats(&[ActiveAttackDamage, SwitchActive, EnergyRemoval])
        .verified("One Metal deals 60, then the opponent switches their Active with a Bench choice. Three Metal plus one other unit deal 150. Choosing 300 instead discards as many as possible of the required three Metal units. The bonus still applies to a copied attack with too little Metal (Chaos Rising FAQ, https://professorprogram.pokemon.com/news/11518400).")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Metang")
        .attacks(vec![
            attack(EnergyCost::single(Metal, 1, 0), 60, |b| {
                b.deal_active_damage(60).switch_active_filtered(
                    Opponent,
                    Opponent,
                    BoardFilter::BenchOnly,
                );
            })?,
            attack(EnergyCost::single(Metal, 3, 1), 150, |b| {
                let normal = b.declare_label();
                let boosted = b.declare_label();
                let end = b.declare_label();
                b.choose_mode_to(&[normal, boosted])
                    .bind_label(normal)
                    .deal_active_damage(150)
                    .jump_to(end)
                    .bind_label(boosted)
                    .deal_active_damage(300)
                    .discard_host_element_energy_by_units(3, Metal)
                    .bind_label(end);
            })?,
        ]);

    "65" stage1("Mega Dragalge ex", Dragon, 330).mega_ex()
        .cats(&[EnergyRemoval, ApplySpecialCondition, PlaceDamageCounters])
        .verified("Mega Evolution ex Stage 1 from Skrelp (3 Prizes), 330 HP, no Weakness, no Resistance, retreat 2. Two Colorless discard every Tool and every Special Energy attached to each opposing creature (creatures shielded from attack effects keep theirs). Water plus Darkness Poisons the opposing Active with a Poison that places 16 damage counters instead of 1 at each Pokemon Checkup; other Checkup bonuses still add, and a later ordinary Poison replaces it. Equivalent printings: https://limitlesstcg.com/cards/CRI/104, https://limitlesstcg.com/cards/CRI/118."),
        reprints [("CRI", "104"), ("CRI", "118")]
    => no_weakness(2).evolves("Skrelp").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.discard_all_attachments(Opponent, true, true);
        })?,
        attack(EnergyCost::dual(Water, 1, Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED | COND_POISON_HEAVY);
        })?,
    ]);

    "70" basic("Patrat", Colorless, 70).cats(&[MoveDamageCounters, ActiveAttackDamage])
        .draft("Prevent transfers of existing damage counters on either side.")
    => creature(Fighting, 1)
        .passive(PassiveEffect::BlockDamageCounterMovement)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "72" basic("Minccino", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless 70 HP. One-Colorless attack for 30 that also deals 10 recoil to the attacker. Weak Fighting, no Resistance, retreat 1.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "73" stage1("Cinccino ex", Colorless, 240).ex().cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Smooth Coat checks each incoming attack-damage event and cancels the damage on heads. Energized Slap counts units of every Energy type at 40 damage per unit. CRI 105 and 119 share this printing's mechanics."),
        reprints [("CRI", "105"), ("CRI", "119")]
    => creature(Fighting, 1)
        .evolves("Minccino")
        .passive(PassiveEffect::CoinFlipPreventAttackDamage)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
        })?]);

    "76" supporter("AZ's Tranquility").cats(&[SwitchActive])
        .verified("Needs a friendly Benched creature. Swap the user's Active with a Benched creature they pick; when the creature sent to the Bench is an ex, remove up to 80 damage from it."),
        reprints [("CRI", "106"), ("CRI", "120")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Actor))
            .switch_active(Actor)
            .slot_op(SlotTarget::Selected, SlotAction::HealIfRuleBox(80));
    })?;

    "78" item("Great Haul Net").cats(&[DiscardRecovery])
        .verified("Pick one or both modes: return up to three Water creatures and/or up to three Basic Water Energy from the discard into the deck (at least one card overall), then randomize the deck.")
    => trainer(|b| {
        let creatures = CardFilter::CreatureOfElement(Element::Water);
        let energy = CardFilter::BasicEnergyOfElement(Element::Water);
        b.any_preconditions([discarded(creatures), discarded(energy)]);
        // Every (creatures, energy) split with each side <= 3 and at least 1 card overall.
        b.if_else(
            discarded(energy),
            |b| {
                pick(b, Discard, creatures, 0, 3, ActorDeck, true);
                b.if_else(
                    Condition::LastCountPositive,
                    |b| pick(b, Discard, energy, 0, 3, ActorDeck, true),
                    |b| pick(b, Discard, energy, 1, 3, ActorDeck, true),
                );
            },
            |b| pick(b, Discard, creatures, 1, 3, ActorDeck, true),
        );
        b.shuffle_deck(Actor);
    })?;

    "79" supporter("Philippe").cats(&[DiscardRecovery])
        .verified("Supporter: select one own Metal creature, then move up to 2 basic Metal Energy from the discard pile onto it. Reprint https://limitlesstcg.com/cards/CRI/110 shares this text."),
        reprints [("CRI", "110")]
    => trainer(|b| {
        let metal = CardFilter::BasicEnergyOfElement(Metal);
        b.preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasElement(Metal),
            },
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: metal,
                min: 1,
            },
        ])
        .choose_board_slot(Actor, BoardFilter::HasElement(Metal));
        pick(
            b,
            PickZone::Discard,
            metal,
            1,
            2,
            PickDest::AttachToSelectedSlot,
            true,
        );
    })?;

    "80" stadium("Prism Tower").cats(&[DrawCards])
        .draft_src("https://limitlesstcg.com/cards/CRI/80", "Each seat can pay two hand cards for one draw during its turn. Both payment and draw must be possible (https://professorprogram.pokemon.com/news/11518400)."),
        reprints [("CRI", "111")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(2),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(b, Hand, CardFilter::Any, 2, 2, ActorDiscard, false);
        b.draw(Actor, 1);
    })?;

    "81" supporter("Roxie's Performance").cats(&[PlayRestrictionLock])
        .verified("Supporter. During the opponent's next turn, their Poisoned creatures cannot retreat, including creatures that become Poisoned during that turn (checked when retreating). Equivalent printings: https://limitlesstcg.com/cards/CRI/112, https://limitlesstcg.com/cards/CRI/121."),
        reprints [("CRI", "112"), ("CRI", "121")]
    => trainer(|b| {
        b.add_seat_lock(EffectKind::PoisonedCantRetreat, DURING_OPP_NEXT_TURN);
    })?;

    "82" item("Special Red Card").cats(&[HandShuffleDraw])
        .draft("Non-ACE-SPEC Item; gated on opp <=3 prizes; opp shuffles hand to deck bottom, if >=1 draws 3")
    => trainer(|b| {
        b.preconditions([
            Condition::OppPrizesAtMost(3),
            Condition::HandNonEmpty(Opponent),
        ])
        .shuffle_hand_to_bottom_deck(Opponent)
        .when(Condition::LastCountPositive, |b| {
            b.draw(Opponent, 3);
        });
    })?;

    "83" item("Transformation Tome").cats(&[DiscardRecovery])
        .verified_src(
            "https://limitlesstcg.com/cards/CRI/83; https://www.pokemon-card.com/rules/faq/search.php?freeword=%E5%A4%89%E5%8C%96%E3%81%AE%E6%9B%B8&regulation_header_search_item1=all",
            "Play a pair to exchange a friendly Basic in play with one in discard. Attachments, damage, conditions, turns in play and lasting effects carry over. A used Ability stays spent for the turn while a different Ability remains eligible. Check for a knockout against the incoming HP.",
        )
    => trainer(|b| {
        b.preconditions([
            Condition::HasZoneMatching {
                seat: Actor,
                zone: Hand,
                filter: CardFilter::SameSpeciesAsSource,
                min: 1,
            },
            discarded(BASIC),
            Condition::HasBoardMatching { seat: Actor, filter: BoardFilter::Basic },
        ]);
        pick(b, Hand, CardFilter::SameSpeciesAsSource, 1, 1, ActorDiscard, false);
        b.choose_board_slot(Actor, BoardFilter::Basic);
        pick(b, Discard, BASIC, 1, 1, PickDest::SwapSelectedSlotRoot, false);
    })?;

    "84" special_energy("Bubbly Water Energy").typed(Water).cats(&[ContinuousStatModifier])
        .verified("Counts as one Water unit while attached. A Water host is cured of every Special Condition and is immune to new ones while it carries this card."),
        reprints [("DLR", "132")]
    => energy(EnergyProvision::ElementConditionShield(Water));

    "85" special_energy("Magnetic Metal Energy").typed(Metal).cats(&[ContinuousStatModifier])
        .verified("Counts as one Metal unit while attached. A Metal host retreats for nothing.")
    => energy(EnergyProvision::ElementFreeRetreat(Metal));
}


// The compiler assigns species IDs from each name's first printing. An absent
// species resolves to zero, which belongs to no creature in the Standard pool.
pub(super) fn beedrill_filter(
    lookup: impl Fn(&str) -> Option<prizeline_core::CardDefId>,
) -> BoardFilter {
    let species = |name| lookup(name).map_or(0, |id| id.0 + 1);
    BoardFilter::TwoSpecies(species("Beedrill"), species("Beedrill ex"))
}

const fn discarded(filter: CardFilter) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min: 1,
    }
}
