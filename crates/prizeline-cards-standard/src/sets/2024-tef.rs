//! `TEF`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{CardPred, Position, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, Supertype, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

define_set! {
    "TEF";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
        use PickDest::ActorDiscard;
        let leaf = EnergyCost::single(Grass, 1, 0);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
    }

    "1" basic("Scyther", Grass, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Grass, 90 HP, weak Fire, retreat 1. One Colorless deals 10. Two Colorless deal 60 and lock this creature out of that same attack during its owner's next turn.")
    => creature(Fire, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(2), 60, |b| {
            b.deal_active_damage(60)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "2" basic("Pineco", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. Three Colorless deal 50.")
    => creature(Fire, 2).attacks(vec![plain_attack(cost_c(3), 50)?]);

    "3" basic("Seedot", Grass, 60).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("The Grass attack reduces incoming attack damage by 30 after type modifiers for the opponent's next turn. Two Colorless pay for 20 damage.")
    => creature(Fire, 1).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "4" stage1("Nuzleaf", Grass, 90).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Grass from Seedot, 90 HP, weak Fire, retreat 1. Distinct from MEG/14. One Grass deals 20. Two Colorless flip 3 coins and deal a single hit of 30 per heads (0 on all tails).")
    => creature(Fire, 1).evolves("Seedot").attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 20)?,
        attack(cost_c(2), 0, |b| {
            damage_per_heads(b, 3, 30);
        })?,
    ]);

    "5" stage2("Shiftry", Grass, 150).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("For one Grass, the attacker selects three opposing Bench occupants to stay. Shuffle the other Bench stacks into their owner's deck. Two Colorless deal 140 and return one attached Energy to hand."),
        reprints [("TEF", "163")]
    => creature(Fire, 2).evolves("Nuzleaf").attacks(vec![
        attack(grass, 0, |b| {
            b.bounce_slots(Opponent, BoardFilter::BenchOnly, 3, true, true);
        })?,
        attack(cost_c(2), 140, |b| {
            b.deal_active_damage(140)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
        })?,
    ]);

    "6" basic("Shroomish", Grass, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless flips 2 coins and deals a single hit of 10 per heads (0 on double tails). Grass plus Colorless deals 20.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            damage_per_heads(b, 2, 10);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 20)?,
    ]);

    "7" stage1("Breloom", Grass, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Grass from Shroomish, 120 HP, weak Fire, retreat 1. One Colorless deals 30. Grass plus Colorless deals 120 and stops this creature from attacking during its owner's next turn.")
    => creature(Fire, 1).evolves("Shroomish").attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Grass, 1, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "8" basic("Roselia", Grass, 60).cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Ability triggers whenever this creature is Active and damaged by an opposing attack (even if Knocked Out), Poisoning the attacker. One Colorless deals 10.")
    => creature(Fire, 1)
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::ApplyCondition(COND_POISONED));
            },
        )?)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "9" stage1("Roserade", Grass, 130).cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Grass from Roselia, 130 HP, weak Fire, retreat 2. Ability triggers whenever this creature is Active and damaged by an opposing attack (even if Knocked Out), Poisoning the attacker. Two Colorless deal 70 and prevent the defending Active from retreating next turn.")
    => creature(Fire, 2)
        .evolves("Roselia")
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::ApplyCondition(COND_POISONED));
            },
        )?)
        .attacks(vec![attack(cost_c(2), 70, |b| {
            b.deal_active_damage(70)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?]);

    "10" basic("Turtwig", Grass, 80).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 3. Ability lowers incoming attack damage to this creature by 20 after Weakness and Resistance. Grass plus two Colorless deal 30.")
    => creature(Fire, 3)
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 20 })
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 30)?]);

    "11" stage1("Grotle", Grass, 120).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Grass from Turtwig, 120 HP, weak Fire, retreat 4. One Grass deals 20. Grass plus two Colorless deal 50 and reduce incoming attack damage to this creature by 20 after Weakness and Resistance during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/TEF/164."),
        reprints [("TEF", "164")]
    => creature(Fire, 4).evolves("Turtwig").attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 20)?,
        attack(EnergyCost::single(Grass, 1, 2), 50, |b| {
            b.deal_active_damage(50)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(20), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "12" stage2("Torterra ex", Grass, 340).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 2 Grass ex from Grotle (2 Prizes), 340 HP, weak Fire, retreat 4. One Grass deals 30 per Grass creature on the actor's side of the board. Grass plus two Colorless deal 150 and heal 50 damage from the attacker. Equivalent printing: https://limitlesstcg.com/cards/TEF/185."),
        reprints [("TEF", "185")]
    => creature(Fire, 4).evolves("Grotle").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::BoardCount(Actor, BoardFilter::HasElement(Grass)),
                false,
            );
        })?,
        attack(EnergyCost::single(Grass, 1, 2), 150, |b| {
            b.deal_active_damage(150)
                .slot_op(SlotTarget::Host, SlotAction::Heal(50));
        })?,
    ]);

    "13" basic("Shaymin", Grass, 70).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, free retreat. Distinct from DRI/10, DLR/8, and POR/3. One Grass deals 60 to one chosen opposing Benched ex (or V; none is registered) ignoring Weakness and Resistance on the Bench while respecting Bench shields. Two Colorless deal 50.")
    => creature(Fire, 0).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.bench_snipe_filtered(60, BoardFilter::BenchAndRuleBox, false, 1);
        })?,
        plain_attack(cost_c(2), 50)?,
    ]);

    "16" basic("Deerling", Grass, 70).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Colorless deals 10. Grass plus two Colorless deal 40 and discard one Grass Energy unit from the attacker. Equivalent printing: https://limitlesstcg.com/cards/TEF/165."),
        reprints [("TEF", "165")]
    => creature(Fire, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        energy_discard_attack(EnergyCost::single(Grass, 1, 2), 40, 1, Some(Grass))?,
    ]);

    "17" stage1("Sawsbuck", Grass, 130).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Grass from Deerling, 130 HP, weak Fire, retreat 2. Once per turn per copy, its Ability searches the deck for up to 1 Stadium card, reveals it to hand, and shuffles (requires a non-empty deck). Grass plus two Colorless deal 110. Equivalent printing: https://limitlesstcg.com/cards/TEF/166."),
        reprints [("TEF", "166")]
    => creature(Fire, 2)
        .evolves("Deerling")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(b, PickZone::Deck, CardFilter::Stadium, 0, 1, PickDest::ActorHand, true);
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 110)?]);

    "18" basic("Grubbin", Grass, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Distinct from ASC/17 and PBL/2. One Colorless searches the deck for up to 2 copies of the same species onto the Bench and shuffles (no-op with an empty deck or full Bench). Two Colorless deal 10.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::SameSpeciesAsSource,
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_c(2), 10)?,
    ]);

    "19" basic("Dhelmise", Grass, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 130 HP, weak Fire, retreat 3. Distinct from PBL/39. Two Colorless deal 30. Two Grass plus Colorless deal 80, or 160 while the actor has at least one Metal creature on the Bench.")
    => creature(Fire, 3).attacks(vec![
        plain_attack(cost_c(2), 30)?,
        attack(EnergyCost::single(Grass, 2, 1), 80, |b| {
            b.if_else(
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchOfElement(Element::Metal),
                },
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ]);

    "20" basic("Bramblin", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. Two Colorless deal 30.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "22" stage1("Scovillain ex", Grass, 260).ex().cats(&[ApplySpecialCondition, PlayRestrictionLock, ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 1 Grass ex from Capsakid (2 Prizes), 260 HP, weak Fire, retreat 2. One Colorless Burns the opposing Active and prevents it from retreating next turn. Two Grass deal 140, discard one random card from the opponent's hand, and discard the top card of the opponent's deck.")
    => creature(Fire, 2).evolves("Capsakid").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_condition(Opponent, COND_BURNED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Grass, 2, 0), 140, |b| {
            b.deal_active_damage(140)
                .discard_random_hand(Opponent, 1)
                .discard_top_deck(Opponent, 1);
        })?,
    ]);

    "23" basic("Rellor", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, Fire weakness, retreat 1. One Colorless pays for 30 to the defender plus 10 recoil to the attacker.")
    => creature(Element::Fire, 1).attacks(vec![attack(EnergyCost::colorless(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "24" stage1("Rabsca", Grass, 70)
        .cats(&[ActiveAttackDamage, PreventBenchAttackDamage, PreventBenchCounters])
        .verified("Opposing attacks cannot damage or apply effects to the friendly Bench. For one Grass, deal 10 plus 30 per Energy unit on the defender.")
    => creature(Fire, 1)
        .evolves("Rellor")
        .passive(PassiveEffect::PreventBenchDamageAndEffectsAll)
        .attacks(vec![attack(leaf, 10, |b| {
            b.deal_scaled_damage(10, 30, DamageScale::OppActiveAttachedEnergy, false);
        })?]);

    "25" basic("Iron Leaves ex", Grass, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ReactiveTrigger, SwitchActive, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/25; https://pkmncards.com/card/iron-leaves-ex-temporal-forces-tef-025/ (Future tag)", "Future Basic Grass ex, 220 HP, weak Fire, retreat 1. Optional on-bench-from-hand trigger: swap it into the Active Spot, then optionally pull any number of attached Energy cards from the owner's other creatures onto it. [G][G][C] deals 180 and locks this creature out of attacking during its owner's next turn. Aliases SVP/128, TEF/186, TEF/203, TEF/213, PRE/176 checked identical."),
        reprints [("PRE", "176"), ("SVP", "128"), ("TEF", "186"), ("TEF", "203"), ("TEF", "213")]
    => CardDraft {
        // Accepting the trigger is the "switch"; the Energy pull after it is
        // optional per pick (`Done`), and only reads the owner's other creatures.
        trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.move_own_energy_to_host(true);
        })?),
        ..creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 2, 1), 180, |b| {
            b.deal_active_damage(180)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?])
    };

    "26" basic("Ponyta", Fire, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless searches the deck for up to 1 Basic Energy card, reveals it to hand, and shuffles (no-op with an empty deck). Fire plus Colorless deals 20.")
    => creature(Element::Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, PickZone::Deck, CardFilter::BasicEnergy, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 20)?,
    ]);

    "27" stage1("Rapidash", Fire, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Ponyta, 110 HP, weak Water, free retreat. One Colorless deals 20. Fire plus Colorless deals 120 and inflicts 30 recoil damage to the attacker.")
    => creature(Element::Water, 0).evolves("Ponyta").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Fire, 1, 1), 120, |b| {
            b.deal_active_damage(120).self_attack_damage(30);
        })?,
    ]);

    "28" basic("Slugma", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire hits for 10, boosted to 50 when the opposing Active is Burned.")
    => CardDraft {
        with_predicates: Some(tef_28_slugma_attacks),
        ..creature(Water, 2)
    };

    "30" basic("Victini", Fire, 80).cats(&[HandShuffleDraw, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 80 HP, weak Water, retreat 1; distinct from SSP 21 and 30C 13. One Colorless shuffles the actor's hand into its deck and draws 6 cards. One Fire deals 30 and discards one Special Energy attached to the opposing Active.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.shuffle_hand_into_deck(Actor).draw(Actor, 6);
        })?,
        attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
            b.deal_active_damage(30).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy { special_only: true },
            );
        })?,
    ]);

    "31" basic("Heatmor", Fire, 110).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Fire, 110 HP, weak Water, retreat 1; distinct from DLR 24. One Fire deals 20. Two Fire plus Colorless deal 130, flip 3 coins, and discard one attached Energy card from this attacker per tails (all attached Energy if fewer remain).")
    => creature(Water, 1).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 20)?,
        attack(EnergyCost::single(Fire, 2, 1), 130, tef_31_licking_flames)?,
    ]);

    "32" basic("Litten", Fire, 70).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Fire, 70 HP, weak Water, retreat 2. One Fire deals 10 and flips a coin; heads Paralyzes the opposing Active. Same-set reprint: https://limitlesstcg.com/cards/TEF/167."),
        reprints [("TEF", "167")]
    => creature(Water, 2).attacks(vec![attack(
        EnergyCost::single(Fire, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        },
    )?]);

    "33" stage1("Torracat", Fire, 100).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Fire from Litten, 100 HP, weak Water, retreat 2. One Fire deals 30. Fire plus two Colorless deal 80 and bar this attacker from using that same attack during its owner's next turn.")
    => creature(Water, 2).evolves("Litten").attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 30)?,
        attack(EnergyCost::single(Fire, 1, 2), 80, |b| {
            b.deal_active_damage(80)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "35" basic("Turtonator", Fire, 120).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Fire, 120 HP, weak Water, retreat 2; distinct from POR 17. Fire plus Colorless deals 40 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench shields). Two Fire plus Colorless deal 100.")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 1), 0, |b| {
            b.bench_snipe_filtered(40, BoardFilter::BenchOnly, false, 1);
        })?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 100)?,
    ]);

    "36" basic("Sizzlipede", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire deals 30 to the opposing Active and 10 recoil damage to the attacker.")
    => creature(Water, 2).attacks(vec![attack(
        EnergyCost::single(Fire, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        },
    )?]);

    "37" stage1("Centiskorch", Fire, 140).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Fire from Sizzlipede, 140 HP, weak Water, retreat 3. One Fire Burns the opposing Active. Two Fire deal 180 only when the opposing Active is Burned (otherwise nothing).")
    => CardDraft {
        with_predicates: Some(tef_37_centiskorch_attacks),
        ..creature(Water, 3).evolves("Sizzlipede")
    };

    "39" basic("Totodile", Water, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1; distinct from ASC 41. One Water deals 10 and stops the defending Active from retreating during the opponent's next turn.")
    => creature(Lightning, 1).attacks(vec![attack(
        EnergyCost::single(Water, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        },
    )?]);

    "40" stage1("Croconaw", Water, 90).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 1 Water from Totodile, 90 HP, weak Lightning, retreat 2; distinct from ASC 42. One Water deals 30 and swaps the attacker with one of its owner's Benched creatures (no-op if Bench is empty).")
    => creature(Lightning, 2)
        .evolves("Totodile")
        .attacks(vec![attack(
            EnergyCost::single(Water, 1, 0),
            30,
            |b| {
                b.deal_active_damage(30).switch_active(Actor);
            },
        )?]);

    "42" basic("Carvanha", Water, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 50 HP, weak Lightning, retreat 1; distinct from PFL 60 and DLR 61. Two Colorless deal a flat 30.")
    => creature(Lightning, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "43" stage1("Sharpedo", Water, 120).cats(&[ActiveAttackDamage, CoinFlipChance, OpponentHandRevealDiscard])
        .verified("Stage 1 Water from Carvanha, 120 HP, weak Lightning, retreat 1; distinct from DLR 62. Two Colorless deal 50, flip 3 coins, and discard one random card from the opposing hand per heads. Water plus two Colorless deal 100.")
    => creature(Lightning, 1).evolves("Carvanha").attacks(vec![
        attack(cost_c(2), 50, tef_43_chew_off)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 100)?,
    ]);

    "44" basic("Keldeo", Water, 110).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1; distinct from CRI 19. One Water deals 20 and draws 2 cards. Two Water plus Colorless deal 110.")
    => creature(Lightning, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Water, 2, 1), 110)?,
    ]);

    "45" basic("Snom", Water, 50).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Water, 50 HP, weak Metal, retreat 2; distinct from ASC 52. One Water deals 10 and puts the opposing Active to Sleep. Same-set reprint: https://limitlesstcg.com/cards/TEF/168."),
        reprints [("TEF", "168")]
    => creature(Metal, 2).attacks(vec![attack(
        EnergyCost::single(Water, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_condition(Opponent, COND_ASLEEP);
        },
    )?]);

    "46" stage1("Frosmoth", Water, 110).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Water from Snom, 110 HP, weak Metal, retreat 2; distinct from ASC 53. Two Water deal 100 and prevent the defending Active from attacking during the opponent's next turn.")
    => creature(Metal, 2)
        .evolves("Snom")
        .attacks(vec![attack(
            EnergyCost::single(Water, 2, 0),
            100,
            |b| {
                b.deal_active_damage(100).apply_slot_lock(
                    SlotTarget::OppActive,
                    HostLockKind::CantAttack,
                    DURING_OPP_NEXT_TURN,
                );
            },
        )?]);

    "47" basic("Wiglett", Water, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. One Water searches the deck for an Item card, reveals it, adds it to hand, and shuffles (no-op on an empty deck). Two Water deal 40 and deal 20 recoil damage to the attacker.")
    => creature(Lightning, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Item, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Water, 2, 0), 40, |b| {
            b.deal_active_damage(40).self_attack_damage(20);
        })?,
    ]);

    "48" basic("Finizen", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2; distinct from TWM 59 and PBL 21. One Water deals 10. Water plus two Colorless deal 50.")
    => creature(Lightning, 2).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 50)?,
    ]);

    "49" stage1("Palafin", Water, 150).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Water from Finizen, 150 HP, weak Lightning, retreat 2; distinct from TWM 60 and PBL 22. One Water deals 130 plus 10 recoil damage to itself for each damage counter on it. Water plus two Colorless flip 2 coins for 90 damage per heads.")
    => creature(Lightning, 2).evolves("Finizen").attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 130, tef_49_vanguard_punch)?,
        attack(EnergyCost::single(Water, 1, 2), 0, |b| {
            damage_per_heads(b, 2, 90);
        })?,
    ]);

    "51" basic("Pikachu", Lightning, 70).cats(&[BenchSnipeDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Lightning deals 10 attack damage to any single opposing creature; Weakness and Resistance apply only on the Active spot, and bench damage shields apply.")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
        b.bench_snipe_damage(10);
    })?]);

    "53" basic("Electabuzz", Lightning, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 90 HP, weak Fighting, retreat 2. One Lightning deals 20. Lightning plus two Colorless deal 50.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 20)?,
        plain_attack(EnergyCost::single(Lightning, 1, 2), 50)?,
    ]);

    "54" stage1("Electivire", Lightning, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning from Electabuzz, 140 HP, weak Fighting, retreat 3. Two Colorless deal 40, or 160 while the opponent has any Water creature in play. Two Lightning plus two Colorless deal 140.")
    => creature(Fighting, 3).evolves("Electabuzz").attacks(vec![
        attack(cost_c(2), 40, |b| {
            b.if_else(
                opp_has(BoardFilter::HasElement(Water)),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(40);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 2), 140)?,
    ]);

    "56" stage2("Vikavolt", Lightning, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Lightning from Charjabug, 160 HP, weak Fighting, retreat 2. One Lightning deals 50. Two Lightning deal 120 plus 80 for each friendly Benched Charjabug.")
    => creature(Fighting, 2).evolves("Charjabug").attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 50)?,
        attack(EnergyCost::single(Lightning, 2, 0), 120, |b| {
            b.deal_scaled_damage(
                120,
                80,
                DamageScale::BoardCount(Actor, BoardFilter::BenchHasSpecies(registry_species("Charjabug"))),
                false,
            );
        })?,
    ]);

    "57" basic("Zeraora", Lightning, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition, EnergyRemoval])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. One Colorless deals 20 and flips a coin; heads Paralyzes the opposing Active. Two Lightning plus Colorless deal 120 and discard one Energy card attached to the attacker.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        energy_discard_attack(EnergyCost::single(Lightning, 2, 1), 120, 1, None)?,
    ]);

    "58" basic("Yamper", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless flips a coin and deals 20 on heads or does nothing on tails.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 20, |b| {
        flip_damage(b, 20, 0);
    })?]);

    "59" stage1("Boltund", Lightning, 120).cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Stage 1 Lightning from Yamper, 120 HP, weak Fighting, retreat 1. One Colorless deals 50, then searches the deck for up to two Basic Lightning Energy cards, reveals them, attaches them to friendly Benched creatures in any split, and shuffles (no search or shuffle when the deck or Bench is empty).")
    => creature(Fighting, 1).evolves("Yamper").attacks(vec![attack(cost_c(1), 50, |b| {
        b.deal_active_damage(50)
            .when(Condition::HasBenchCreature(Actor), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        Deck,
                        BASIC_LIGHTNING,
                        0,
                        2,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        true,
                    );
                    b.shuffle_deck(Actor);
                });
            });
    })?]);

    "60" stage1("Wugtrio ex", Lightning, 250).ex().tera()
        .cats(&[PreventBenchAttackDamage, EnergyRemoval, BenchSnipeDamage, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Tera Stage 1 Lightning ex from Wiglett (2 Prizes, bench damage shield), 250 HP, weak Fighting, retreat 1. One Water lets the owner discard up to three Energy cards from hand and deals 60 per discarded card to one chosen opposing creature (no Weakness or Resistance on Bench; discarding zero skips the hit). Two Water deal 120 and prevent the defending Active from retreating during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/TEF/190."),
        reprints [("TEF", "190")]
    => creature(Fighting, 1).evolves("Wiglett").attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Hand,
                    filter: CardFilter::AnyEnergy,
                    min: 1,
                },
                |b| {
                    pick(b, Hand, CardFilter::AnyEnergy, 0, 3, ActorDiscard, false);
                    b.when(Condition::LastCountPositive, |b| {
                        b.targeted_hits(TargetedHits {
                            seat: Opponent,
                            filter: BoardFilter::Any,
                            picks: 1,
                            distinct: false,
                            all_matching: false,
                            per_slot_coin: false,
                            base: 0,
                            per_unit: 60,
                            scale: DamageScale::LastCount,
                            kind: HitKind::Damage {
                                apply_wr: true,
                                ignore_effects: false,
                            },
                        });
                    });
                },
            );
        })?,
        attack(EnergyCost::single(Water, 2, 0), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "61" basic("Iron Hands", Lightning, 140).traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Future Basic Lightning, 140 HP, weak Fighting, retreat 3. Lightning plus Colorless deals 30 and flips a coin; heads Paralyzes the opposing Active. Two Lightning plus Colorless deal 80, or 160 against an opposing Active Pokemon ex (every registered Rule Box creature is an ex; no Pokemon V is registered).")
    => creature(Fighting, 3).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 80, |b| {
            b.if_else(
                opp_has(ACTIVE_EX),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ]);

    "64" basic("Marill", Psychic, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 2. One Colorless flips coins until tails and deals 10 per heads. Psychic plus two Colorless deal 40.")
    => creature(Metal, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(0, 10, DamageScale::LastCount, false);
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 40)?,
    ]);

    "65" stage1("Azumarill", Psychic, 130)
        .cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Stage 1 Psychic from Marill, 130 HP, weak Metal, retreat 2. One Colorless deals 30, or 60 on heads (single hit). Psychic plus two Colorless deal 140 and prevent this creature from attacking during its owner's next turn.")
    => creature(Metal, 2).evolves("Marill").attacks(vec![
        attack(cost_c(1), 30, |b| {
            flip_damage(b, 60, 30);
        })?,
        attack(EnergyCost::single(Psychic, 1, 2), 140, |b| {
            b.deal_active_damage(140)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "66" basic("Girafarig", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 1. Psychic plus Colorless deals 20 plus 10 per damage counter on the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        20,
        |b| {
            b.deal_scaled_damage(20, 10, DamageScale::OppActiveDamageCounters, false);
        },
    )?]);

    "67" basic("Latias", Psychic, 110).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Psychic, 110 HP, weak Darkness, resists Fighting, retreat 1. One Colorless draws 2 cards. Psychic plus Colorless deals 60.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 60)?,
    ]);

    "68" basic("Bronzor", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 10, plus 30 more while the opposing Active is a Psychic creature. Equivalent printing: https://limitlesstcg.com/cards/TEF/170."),
        reprints [("TEF", "170")]
    => creature(Darkness, 3).resist(Fighting).attacks(vec![attack(cost_p(), 10, |b| {
        b.if_else(
            Condition::ActiveMatches { seat: Opponent, filter: BoardFilter::HasElement(Psychic) },
            |b| {
                b.deal_active_damage(40);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "69" stage1("Bronzong", Psychic, 110).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 from Bronzor, 110 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 30 and, during the opponent's next turn, bars them from playing creatures from hand to evolve (Items that put an evolution onto a creature and deck evolutions are not plays from hand to evolve). Psychic plus two Colorless deals 100.")
    => creature(Darkness, 3).resist(Fighting).evolves("Bronzor").attacks(vec![
        attack(cost_p(), 30, |b| {
            b.deal_active_damage(30)
                .add_seat_lock(EffectKind::EvolveFromHandLock, DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 100)?,
    ]);

    "70" basic("Solosis", Psychic, 40).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 40 HP, weak Darkness, resists Fighting, retreat 1. One Colorless flips a coin and deals 30 on heads or does nothing on tails.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_c(1), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "71" stage1("Duosion", Psychic, 80).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Solosis, 80 HP, weak Darkness, resists Fighting, retreat 2. One Colorless flips two coins and deals 30 per heads (no attack hit on double tails).")
    => creature(Darkness, 2).resist(Fighting).evolves("Solosis").attacks(vec![attack(
        cost_c(1),
        0,
        |b| {
            damage_per_heads(b, 2, 30);
        },
    )?]);

    "73" basic("Elgyem", Psychic, 60).cats(&[CoinFlipChance])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. One Psychic flips a coin; heads prevents all damage from and effects of opposing attacks done to this creature during the opponent's next turn.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_p(), 0, |b| {
        b.on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "74" stage1("Beheeyem", Psychic, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Elgyem, 100 HP, weak Darkness, resists Fighting, retreat 1. One Psychic hits for 20 multiplied by the count of its owner's creatures in play (Active plus Bench).")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Elgyem")
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
        })?]);

    "75" basic("Cutiefly", Psychic, 30).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 30 HP, weak Metal, retreat 1. One Colorless hits for 10 and heals 10 from the attacker. Equivalent printing: https://limitlesstcg.com/cards/TEF/172."),
        reprints [("TEF", "172")]
    => creature(Metal, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).heal_active(10);
    })?]);

    "77" basic("Scream Tail", Psychic, 90).traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/77; official-rulebook-2026-02 (Ancient tag)", "Ancient Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 1. One Colorless removes up to 100 damage from one chosen friendly Benched Ancient creature (no-op when none is Benched). Two Colorless hit for 40.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::BenchWithTrait(TRAIT_ANCIENT),
                    },
                    |b| {
                        b.choose_board_slot(Actor, BoardFilter::BenchWithTrait(TRAIT_ANCIENT))
                            .slot_op(SlotTarget::Selected, SlotAction::Heal(100));
                    },
                );
            })?,
            plain_attack(cost_c(2), 40)?,
        ]);

    "78" basic("Flutter Mane", Psychic, 90).traits(TRAIT_ANCIENT)
        .cats(&[PlayRestrictionLock, ActiveAttackDamage, PlaceDamageCounters])
        .verified("In the Active Spot, this Ancient creature suppresses the opposing Active's other abilities and leaves Midnight Fluttering in effect. Its attack deals 90 and distributes two counters among opposing Bench slots."),
        reprints [("PRE", "43")]
    => creature(Metal, 1)
        .passive(PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::Any,
            opp_active_only: true,
        })
        .attacks(vec![attack(cost_c(3), 90, |b| {
            b.deal_active_damage(90).distribute_bench_counters(2);
        })?]);

    "79" basic("Iron Valiant", Psychic, 130).traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, PlayRestrictionLock])
        .verified_src("https://limitlesstcg.com/cards/TEF/79; official-rulebook-2026-02 (Future tag)", "Future Basic Psychic, 130 HP, weak Metal, retreat 2. One Colorless hits the opposing Active for 20 and one chosen opposing Benched creature for 20 (no Weakness/Resistance on Bench; respects bench damage shields). Two Psychic plus Colorless hit for 120 and bar this creature from using that same attack slot during its owner's next turn.")
    => creature(Metal, 2).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20)
                .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(EnergyCost::single(Psychic, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "81" basic("Iron Crown ex", Psychic, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ContinuousStatModifier, BenchSnipeDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/81; https://pkmncards.com/card/iron-crown-ex-temporal-forces-tef-191/ (Future tag)", "Future Basic Psychic ex, 220 HP, weak Darkness, resists Fighting, retreat 2. Ability: attacks by the owner's Future creatures other than any copy of this card deal 20 more to the opposing Active before Weakness/Resistance (each copy in play adds its own 20). [P][C][C] deals 50 to each of 2 different chosen opposing creatures, ignoring Weakness, Resistance, and every effect on those targets. Aliases SVP/146, TEF/191, TEF/206, TEF/216, PRE/158 checked identical."),
        reprints [("PRE", "158"), ("SVP", "146"), ("TEF", "191"), ("TEF", "206"), ("TEF", "216")]
    => CardDraft {
        // Excluding the source's species skips every copy of this card.
        passive: PassiveEffect::DamageBoostForTraitExcludingSelf {
            trait_mask: TRAIT_FUTURE,
            amount: 20,
        },
        ..creature(Darkness, 2).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Psychic, 1, 2),
            0,
            |b| {
                b.bench_snipe_filtered(50, BoardFilter::Any, true, 2);
            },
        )?])
    };

    "82" basic("Meditite", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. Distinct from ASC/103. One Fighting deals 10. Two Colorless deal 30.")
    => creature(Psychic, 1).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(cost_c(2), 30)?,
    ]);

    "83" stage1("Medicham", Fighting, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Meditite, 120 HP, weak Psychic, retreat 1. Distinct from ASC/104. One Fighting deals 40. Three Colorless deal 110.")
    => creature(Psychic, 1)
        .evolves("Meditite")
        .attacks(vec![
            plain_attack(cost_f(1), 40)?,
            plain_attack(cost_c(3), 110)?,
        ]);

    "84" basic("Relicanth", Fighting, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Fighting 100 HP. Passive ability: each of its owner's evolved creatures may also use the attacks printed on the cards beneath it, still paying their Energy costs. Fighting plus Colorless attack for a flat 30. Weak Grass, retreat 1. Reprint https://limitlesstcg.com/cards/TEF/173 shares this text."),
        reprints [("TEF", "173")]
    => creature(Grass, 1)
        .passive(PassiveEffect::CanUsePreEvolutionAttacks)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?]);

    "85" basic("Drilbur", Fighting, 70)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting 70 HP, distinct from the PBL 46 printing. Optional trigger when benched from hand on its owner's turn: pick up to 3 basic Fighting Energy from the deck, send them to the discard pile, shuffle. Fighting plus Colorless attack for 20. Weak Grass, retreat 1.")
    => creature(Grass, 1)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                3,
                PickDest::ActorDiscard,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?]);

    "86" stage1("Excadrill", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Drilbur, 130 HP, weak Grass, retreat 2. One Colorless deals 20. Two Fighting plus Colorless deal 180 and 50 recoil damage to the attacker. Equivalent printing: https://limitlesstcg.com/cards/TEF/174."),
        reprints [("TEF", "174")]
    => creature(Grass, 2)
        .evolves("Drilbur")
        .attacks(vec![
            plain_attack(cost_c(1), 20)?,
            attack(EnergyCost::single(Fighting, 2, 1), 180, |b| {
                b.deal_active_damage(180).self_attack_damage(50);
            })?,
        ]);

    "89" basic("Rockruff", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Colorless deals 10.")
    => creature(Grass, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "90" stage1("Lycanroc", Fighting, 120).cats(&[ActiveAttackDamage, DiscardRecovery])
        .verified("Stage 1 Fighting from Rockruff, 120 HP, weak Grass, retreat 1. One Colorless deals 50, then lets its owner attach zero to two Basic Fighting Energy cards from discard to friendly Benched creatures in any split (no-op with empty Bench or no matching Energy in discard).")
    => creature(Grass, 1)
        .evolves("Rockruff")
        .attacks(vec![attack(cost_c(1), 50, |b| {
            b.deal_active_damage(50).when(Condition::HasBenchCreature(Actor), |b| {
                b.when(discarded(CardFilter::BasicEnergyOfElement(Fighting), 1), |b| {
                    pick(
                        b,
                        Discard,
                        CardFilter::BasicEnergyOfElement(Fighting),
                        0,
                        2,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                });
            });
        })?]);

    "91" basic("Mudbray", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, weak Grass, retreat 2. One Fighting deals 10. Fighting plus two Colorless deal 50.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(EnergyCost::single(Fighting, 1, 2), 50)?,
    ]);

    "92" stage1("Mudsdale", Fighting, 150).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Mudbray, 150 HP, weak Grass, retreat 3. One Fighting attaches one Basic Fighting Energy card from discard to each friendly Benched creature (stopping when either all Bench slots are covered or discard runs out). Fighting plus two Colorless deal 140 and 40 recoil damage to the attacker. Equivalent printing: https://limitlesstcg.com/cards/TEF/175."),
        reprints [("TEF", "175")]
    => creature(Grass, 3)
        .evolves("Mudbray")
        .attacks(vec![
            attack(cost_f(1), 0, |b| {
                b.attach_to_distinct_targets(
                    Discard,
                    CardFilter::BasicEnergyOfElement(Fighting),
                    BoardFilter::BenchOnly,
                    MAX_BENCH,
                    MAX_BENCH,
                    0,
                    false,
                    0,
                );
            })?,
            attack(EnergyCost::single(Fighting, 1, 2), 140, |b| {
                b.deal_active_damage(140).self_attack_damage(40);
            })?,
        ]);

    "93" basic("Rolycoly", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, weak Grass, retreat 3. Distinct from ASC/118. One Fighting deals 10. Fighting plus Colorless deals 30.")
    => creature(Grass, 3).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?,
    ]);

    "94" stage1("Carkol", Fighting, 110).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Rolycoly, 110 HP, weak Grass, retreat 4. Distinct from ASC/119. One Fighting flips a coin for a single hit of 60 on heads or 20 on tails. Fighting plus three Colorless deal 80.")
    => creature(Grass, 4)
        .evolves("Rolycoly")
        .attacks(vec![
            attack(cost_f(1), 20, |b| {
                flip_damage(b, 60, 20);
            })?,
            plain_attack(EnergyCost::single(Fighting, 1, 3), 80)?,
        ]);

    "95" stage2("Coalossal", Fighting, 180).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Fighting from Carkol, 180 HP, weak Grass, retreat 4. Distinct from ASC/120. One Fighting hits for 40 plus 80 per Fire Energy unit attached to this creature. Fighting plus three Colorless hit for 150 and discard the top two cards of the opponent's deck.")
    => creature(Grass, 4)
        .evolves("Carkol")
        .attacks(vec![
            attack(cost_f(1), 40, |b| {
                b.deal_scaled_damage(40, 80, DamageScale::HostEnergyOfElement(Some(Fire)), false);
            })?,
            attack(EnergyCost::single(Fighting, 1, 3), 150, |b| {
                b.deal_active_damage(150).discard_top_deck(Opponent, 2);
            })?,
        ]);

    "96" basic("Great Tusk", Fighting, 140).traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/96; official-rulebook-2026-02 (Ancient tag)", "Ancient Basic Fighting, 140 HP, weak Psychic, retreat 4. Fighting plus Colorless deals 30. Fighting plus two Colorless deal 80, or 160 while any friendly Benched creature bears damage counters.")
    => CardDraft {
        with_predicates: Some(tef_96_great_tusk_attacks),
        ..creature(Psychic, 4)
    };

    "99" basic("Iron Boulder ex", Fighting, 240).ex().traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, ReactiveTrigger, EnergyRemoval])
        .verified_src("https://limitlesstcg.com/cards/TEF/99; official-rulebook-2026-02 (Future tag)", "Future Basic Fighting ex (two Prizes), 240 HP, weak Grass, retreat 3. Fighting plus Colorless deals 60 and marks this creature so that during the opponent's next turn, any opposing attack damage hitting it (even a KO) puts 8 damage counters on the attacker. Two Fighting plus Colorless deal 200 and discard two Energy units from this creature. Equivalent printings: https://limitlesstcg.com/cards/TEF/192, https://limitlesstcg.com/cards/TEF/207, https://limitlesstcg.com/cards/TEF/217."),
        reprints [("TEF", "192"), ("TEF", "207"), ("TEF", "217")]
    => creature(Grass, 3).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_host_lock(HostLockKind::RetaliateCounters(8), DURING_OPP_NEXT_TURN);
        })?,
        energy_discard_attack(EnergyCost::single(Fighting, 2, 1), 200, 2, None)?,
    ]);

    "100" basic("Ekans", Darkness, 60).cats(&[CoinFlipChance, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Darkness flips a coin and on heads both Confuses and Poisons the opposing Active. Two Darkness deal 30.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.on_heads(|b| {
                b.apply_condition(Opponent, COND_CONFUSED)
                    .apply_condition(Opponent, COND_POISONED);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 30)?,
    ]);

    "101" stage1("Arbok", Darkness, 130).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Ekans, 130 HP, weak Fighting, retreat 2. One Darkness inflicts Burn, Confusion, and Poison on the opposing Active. Two Darkness deal 70. Equivalent printing: https://limitlesstcg.com/cards/TEF/176."),
        reprints [("TEF", "176")]
    => creature(Fighting, 2).evolves("Ekans").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_BURNED)
                .apply_condition(Opponent, COND_CONFUSED)
                .apply_condition(Opponent, COND_POISONED);
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 70)?,
    ]);

    "102" basic("Gastly", Darkness, 60).cats(&[CoinFlipChance, EnergyRemoval, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. Distinct from ASC/123 and POR/48. One Darkness flips a coin and discards an Energy card from the opposing Active on heads. Two Darkness deal 30. Equivalent printing: https://limitlesstcg.com/cards/TEF/177."),
        reprints [("TEF", "177")]
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 30)?,
    ]);

    "103" stage1("Haunter", Darkness, 90).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness from Gastly, 90 HP, weak Fighting, retreat 1. Distinct from PFL/55 and POR/49. Two Darkness deal 30 and Poison the opposing Active.")
    => creature(Fighting, 1).evolves("Gastly").attacks(vec![attack(
        EnergyCost::single(Darkness, 2, 0),
        30,
        |b| {
            b.deal_active_damage(30)
                .apply_condition(Opponent, COND_POISONED);
        },
    )?]);

    "108" stage1("Farigiraf ex", Darkness, 260).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Darkness Tera ex from Girafarig (2 Prizes), 260 HP, weak Grass, retreat 2. Tera rule prevents all attack damage from either player while Benched. Passive Ability blocks attack damage from opposing Basic Rule Box (ex) creatures. Psychic plus two Colorless deal 160 to the opposing Active and 30 to one chosen opposing Benched creature (no Weakness/Resistance on Bench). Equivalent printing: https://limitlesstcg.com/cards/TEF/194."),
        reprints [("TEF", "194")]
    => CardDraft {
        with_predicates: Some(tef_108_farigiraf_ex_passive),
        ..creature(Grass, 2).evolves("Girafarig").attacks(vec![attack(
            EnergyCost::single(Psychic, 1, 2),
            160,
            |b| {
                b.deal_active_damage(160)
                    .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
            },
        )?])
    };

    "110" stage1("Forretress", Metal, 130).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Metal from Pineco, 130 HP, weak Fire, resist Grass (-30), retreat 3. One Metal flips 3 coins and deals 30 per heads. Three Colorless deal 130 plus 40 recoil damage to the attacker.")
    => creature(Fire, 3).resist(Grass).evolves("Pineco").attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
            damage_per_heads(b, 3, 30);
        })?,
        attack(cost_c(3), 130, |b| {
            b.deal_active_damage(130).self_attack_damage(40);
        })?,
    ]);

    "111" stage1("Scizor ex", Metal, 270).ex()
        .cats(&[ActiveAttackDamage, ContinuousStatModifier, EnergyRemoval])
        .verified("Stage 1 Metal ex from Scyther (2 Prizes), 270 HP, weak Fire, resist Grass (-30), retreat 2. Two Colorless deal 70 and reduce incoming attack damage to this creature by 50 after Weakness/Resistance during the opponent's next turn. Two Metal discard up to 2 Energy cards providing Metal from this creature and deal 120 per discarded card. Equivalent printing: https://limitlesstcg.com/cards/TEF/195."),
        reprints [("TEF", "195")]
    => creature(Fire, 2).resist(Grass).evolves("Scyther").attacks(vec![
        attack(cost_c(2), 70, |b| {
            b.deal_active_damage(70)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(50), DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Metal, 2, 0), 0, |b| {
            b.move_host_energy(0, 2, CardFilter::EnergyProviding(Metal), false, false)
                .deal_scaled_damage(0, 120, DamageScale::LastCount, false);
        })?,
    ]);

    "112" basic("Mawile", Metal, 90).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Metal, 90 HP, weak Fire, resist Grass (-30), retreat 1. Distinct from ASC/144 and POR/32. Two Colorless switch a chosen opposing Benched creature to Active and deal 30 damage to the new Active (no-op if opponent has no Bench). Two Metal plus Colorless deal 100.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent).deal_active_damage(30);
            });
        })?,
        plain_attack(EnergyCost::single(Metal, 2, 1), 100)?,
    ]);

    "113" basic("Beldum", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 70 HP. One-Metal attack for 10; Metal plus two Colorless attack for 50 that also puts 10 recoil on the attacker. Weak Fire, resists Grass, retreat 1.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
        attack(EnergyCost::single(Metal, 1, 2), 50, |b| {
            b.deal_active_damage(50).self_attack_damage(10);
        })?,
    ]);

    "114" stage1("Metang", Metal, 100).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Stage 1 from Beldum, Metal 100 HP. Per-copy once-per-turn ability: inspect the top 4 of the deck, attach any of the basic Metal Energy seen there to own creatures in any split, then shuffle the remainder and place it under the deck. Metal plus two Colorless attack for 60. Weak Fire, resists Grass, retreat 2. Promo reprint https://limitlesstcg.com/cards/SVP/90 shares this text."),
        reprints [("SVP", "90")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Beldum")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_pick_to(
                    4,
                    0,
                    4,
                    CardFilter::BasicEnergyOfElement(Metal),
                    TopDeckRest::ShuffleToBottom,
                    false,
                    PickDest::AttachToChosenActorSlots,
                );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 2), 60)?]);

    "116" basic("Meltan", Metal, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 80 HP, weak Fire, resist Grass (-30), retreat 3. Two Metal deal 50. Equivalent printing: https://limitlesstcg.com/cards/TEF/179."),
        reprints [("TEF", "179")]
    => creature(Fire, 3)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 2, 0), 50)?]);

    "117" stage1("Melmetal", Metal, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Meltan, 160 HP, weak Fire, resist Grass (-30), retreat 4. Two Metal plus Colorless deal 120. Four Metal plus Colorless deal 230.")
    => creature(Fire, 4).resist(Grass).evolves("Meltan").attacks(vec![
        plain_attack(EnergyCost::single(Metal, 2, 1), 120)?,
        plain_attack(EnergyCost::single(Metal, 4, 1), 230)?,
    ]);

    "119" basic("Koraidon", Dragon, 140).traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified("Ancient Basic Dragon, 140 HP, no Weakness/Resistance, retreat 2. Distinct from 30C/86 and PBL/47. Fighting plus Colorless deals 30 per friendly Ancient creature in play. Fire, Fighting, and Colorless deal 130 ignoring effects on the opposing Active.")
    => no_weakness(2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::BoardCount(Actor, BoardFilter::HasTrait(TRAIT_ANCIENT)),
                false,
            );
        })?,
        attack(EnergyCost::dual(Fire, 1, Fighting, 1, 1), 130, |b| {
            b.deal_active_damage_opts(130, true, true, true);
        })?,
    ]);

    "120" basic("Koraidon ex", Dragon, 230).ex().traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified("Ancient Basic Dragon ex (2 Prizes), 230 HP, no Weakness/Resistance, retreat 2. Distinct from ASC/121. Two Colorless deal 20 plus 10 per damage counter on this creature. Fire plus two Fighting deal 280 and deal 60 recoil damage to the attacker.")
    => no_weakness(2).attacks(vec![
        attack(cost_c(2), 20, |b| {
            b.deal_scaled_damage(20, 10, DamageScale::HostDamageCounters, false);
        })?,
        attack(EnergyCost::dual(Fire, 1, Fighting, 2, 0), 280, |b| {
            b.deal_active_damage(280).self_attack_damage(60);
        })?,
    ]);

    "121" basic("Miraidon", Dragon, 110).traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Future Basic Dragon, 110 HP, no Weakness/Resistance, retreat 2. Distinct from 30C/62 and DLR/42. One Colorless deals 40, then (when deck is non-empty) searches the deck for up to 2 Basic Energy cards, attaches them to friendly Future creatures in any split (revealed), and shuffles. Two Lightning plus Psychic deal 160.")
    => no_weakness(2).attacks(vec![
        attack(cost_c(1), 40, |b| {
            b.deal_active_damage(40)
                .when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergy,
                        0,
                        2,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_FUTURE)),
                        true,
                    );
                    b.shuffle_deck(Actor);
                });
        })?,
        plain_attack(EnergyCost::dual(Lightning, 2, Psychic, 1, 0), 160)?,
    ]);

    "122" basic("Miraidon ex", Dragon, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Future Basic Dragon ex (2 Prizes), 220 HP, no Weakness/Resistance, retreat 1. Distinct from ASC/73. Lightning plus Psychic deals 60, or 160 if the opposing Active already has damage. Lightning, Psychic, and Colorless deal 220 and bar this creature from using that attack slot during its owner's next turn.")
    => no_weakness(1).attacks(vec![
        attack(EnergyCost::dual(Lightning, 1, Psychic, 1, 0), 60, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
        attack(EnergyCost::dual(Lightning, 1, Psychic, 1, 1), 220, |b| {
            b.deal_active_damage(220)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "123" basic("Raging Bolt ex", Dragon, 240).ex().traits(TRAIT_ANCIENT)
        .cats(&[DrawCards, EnergyRemoval, ActiveAttackDamage])
        .verified_src("limitless:TEF/123; pkmncards:raging-bolt-ex-temporal-forces-tef-123 (Ancient tag); official-rulebook-2026-02", "Ancient Basic Dragon ex, 240 HP, no Weakness, retreat 3; [C] discards the whole hand then draws 6; [L][F] lets the attacker discard any number of Basic Energy from its own board for 70 damage each"),
        reprints [("PRE", "166"), ("SVP", "145"), ("TEF", "196"), ("TEF", "208"), ("TEF", "218")]
    => no_weakness(3).attacks(vec![
        attack(EnergyCost::colorless(1), 0, |b| {
            // Discarding the hand is mandatory: min == max == hand size.
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                ANY_AMOUNT,
                ANY_AMOUNT,
                PickDest::ActorDiscard,
                true,
            );
            b.draw(Actor, 6);
        })?,
        attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
            b.discard_own_board_energy(ANY_AMOUNT, true)
                .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?,
    ]);

    "124" basic("Lickitung", Colorless, 100).cats(&[OpponentHandRevealDiscard, ActiveAttackDamage])
        .verified("Basic Colorless, 100 HP, weak Fighting, retreat 3. One Colorless reveals the opponent's hand and puts up to 2 Basic creatures found there onto the opponent's Bench. Three Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/TEF/180."),
        reprints [("TEF", "180")]
    => creature(Fighting, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.with_revealed_opp_hand(|b| {
                b.pick_from_zone(
                    Opponent,
                    Hand,
                    BASIC,
                    0,
                    2,
                    false,
                    PickDest::ZoneOwnerBench,
                    true,
                );
            });
        })?,
        plain_attack(cost_c(3), 50)?,
    ]);

    "125" stage1("Lickilicky", Colorless, 150)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Colorless from Lickitung, 150 HP, weak Fighting, retreat 4. Two Colorless deal 50 and flip a coin; heads Paralyzes the opposing Active. Four Colorless flip 4 coins and deal 70 per heads as one hit.")
    => creature(Fighting, 4)
        .evolves("Lickitung")
        .attacks(vec![
            attack(cost_c(2), 50, |b| {
                b.deal_active_damage(50).on_heads(|b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                });
            })?,
            attack(cost_c(4), 0, |b| {
                damage_per_heads(b, 4, 70);
            })?,
        ]);

    "127" stage1("Noctowl", Colorless, 110)
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Stage 1 Colorless from Hoothoot, 110 HP, weak Lightning, resists Fighting, retreat 1. Distinct from SCR/115. Two Colorless deal 70 and let the actor optionally search the deck privately for 1 to 2 cards of any kind into hand and shuffle (declining skips viewing and shuffling; skipped when the deck is empty; Compendium 2301).")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Hoothoot")
        .attacks(vec![attack(cost_c(2), 70, |b| {
            b.deal_active_damage(70).when(Condition::DeckNonEmpty(Actor), |b| {
                let skip = b.declare_label();
                let search = b.declare_label();
                b.choose_mode_to(&[skip, search]).bind_label(search);
                pick(b, PickZone::Deck, CardFilter::Any, 1, 2, PickDest::ActorHand, false);
                b.shuffle_deck(Actor).bind_label(skip);
            });
        })?]);

    "128" basic("Dunsparce", Colorless, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Free retreat; second attack grants the attacker protection on heads."),
        reprints [("PRE", "79")]
    => creature(Fighting, 0).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?,
    ]);

    "129" stage1("Dudunsparce", Colorless, 140)
        .cats(&[DrawCards, SelfBounceOrShuffle, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Dunsparce, 140 HP, weak Fighting, retreat 3. Once per turn per copy (requiring a non-empty deck), its Ability draws 3 cards and then shuffles this creature and all attached cards into its owner's deck. Three Colorless deal 90. Equivalent printing: https://limitlesstcg.com/cards/PRE/80."),
        reprints [("PRE", "80")]
    => creature(Fighting, 3)
        .evolves("Dunsparce")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .draw(Actor, 3)
                .when(Condition::LastCountPositive, |b| {
                    b.bounce_or_shuffle_host(true).shuffle_deck(Actor);
                });
        })?)
        .attacks(vec![plain_attack(cost_c(3), 90)?]);

    "130" basic("Skitty", Colorless, 60)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. Distinct from ASC/165. One Colorless searches the deck for up to 1 Basic creature onto the Bench and shuffles (no-op if deck is empty or Bench is full). Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, PickZone::Deck, BASIC, 0, 1, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "131" stage1("Delcatty", Colorless, 110)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Colorless from Skitty, 110 HP, weak Fighting, retreat 1. Distinct from ASC/166. One Colorless deals 30 and Confuses the opposing Active. Three Colorless deal 110 and optionally move any amount of attached Energy among friendly creatures in any arrangement (may choose to move 0).")
    => creature(Fighting, 1)
        .evolves("Skitty")
        .attacks(vec![
            attack(cost_c(1), 30, |b| {
                b.deal_active_damage(30)
                    .apply_condition(Opponent, COND_CONFUSED);
            })?,
            attack(cost_c(3), 110, |b| {
                b.deal_active_damage(110).when(
                    Condition::CanMoveEnergy {
                        src: BoardFilter::Any,
                        dst: BoardFilter::Any,
                        energy: CardFilter::AnyEnergy,
                    },
                    |b| {
                        let skip = b.declare_label();
                        let move_energy = b.declare_label();
                        b.choose_mode_to(&[skip, move_energy])
                            .bind_label(move_energy)
                            .move_energy_between(
                                BoardFilter::Any,
                                BoardFilter::Any,
                                CardFilter::AnyEnergy,
                                ANY_AMOUNT,
                            )
                            .bind_label(skip);
                    },
                );
            })?,
        ]);

    "132" basic("Chatot", Colorless, 70)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Lightning, resists Fighting, retreat 1. One Colorless searches the deck for up to 3 Basic creatures onto the Bench and shuffles (no-op if deck is empty or Bench is full). One Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/TEF/181."),
        reprints [("TEF", "181")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    b.when(Condition::HasBenchSpace(Actor), |b| {
                        pick(b, PickZone::Deck, BASIC, 0, 3, PickDest::ActorBench, false);
                        b.shuffle_deck(Actor);
                    });
                });
            })?,
            plain_attack(cost_c(1), 20)?,
        ]);

    "136" basic("Minccino", Colorless, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Distinct from CRI/72. One Colorless deals 10. Two Colorless discard up to 2 Tools attached to opposing creatures (respecting effect shields). Equivalent printing: https://limitlesstcg.com/cards/TEF/182."),
        reprints [("TEF", "182")]
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(2), 0, |b| {
            b.discard_tools(Opponent, false, 2);
        })?,
    ]);

    "137" stage1("Cinccino", Colorless, 110)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Minccino, 110 HP, weak Fighting, retreat 1. One Colorless deals 30. Two Colorless deal 70 per Special Energy card attached to this creature as one hit (exact descending ladder over every possible card count in a 60-card deck). Equivalent printing: https://limitlesstcg.com/cards/TEF/183."),
        reprints [("TEF", "183")]
    => creature(Fighting, 1)
        .evolves("Minccino")
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            attack(cost_c(2), 0, tef_137_special_roll)?,
        ]);

    "138" basic("Drampa", Colorless, 120)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 120 HP, weak Fighting, retreat 2. Distinct from ASC/176. One Colorless deals 20. Three Colorless deal 100, plus 120 more when the actor has at least 1 Benched creature and every friendly Benched creature bears damage (0 Bench deals 100). Equivalent printing: https://limitlesstcg.com/cards/TEF/184."),
        reprints [("TEF", "184")]
    => CardDraft {
        with_predicates: Some(tef_138_drampa_attacks),
        ..creature(Fighting, 2)
    };

    "139" basic("Iron Jugulis", Colorless, 130).traits(TRAIT_FUTURE)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/139; official-rulebook-2026-02", "Future Basic Colorless, 130 HP, weak Lightning, resists Fighting, retreat 2. Ability triggers while Active whenever damaged by an opposing attack (even if Knocked Out), putting 3 damage counters on the attacker (suppressed by ability locks). Three Colorless deal 110.")
    => creature(Lightning, 2)
        .resist(Fighting)
        .trigger(trigger(TriggerKind::OnActiveDamagedByOppAttack, false, None, |b| {
            b.act_on_attacker(AttackerAction::PlaceCounters(3));
        })?)
        .attacks(vec![plain_attack(cost_c(3), 110)?]);

    "141" item("Awakening Drum").ace_spec().traits(TRAIT_ANCIENT)
        .cats(&[DrawCards])
        .verified_src("https://limitlesstcg.com/cards/TEF/141; official-rulebook-2026-02", "ACE SPEC Ancient Item: draws 1 card for each friendly Ancient creature in play (unplayable with an empty deck or 0 friendly Ancient creatures).")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasTrait(TRAIT_ANCIENT),
            },
        ]);
        let end = b.declare_label();
        for n in (1..=TEF_141_MAX_OWN_SLOTS).rev() {
            b.when(
                Condition::BoardCountAtLeast {
                    seat: Actor,
                    filter: BoardFilter::HasTrait(TRAIT_ANCIENT),
                    min: n,
                },
                |b| {
                    b.draw(Actor, n).jump_to(end);
                },
            );
        }
        b.bind_label(end);
    })?;

    "143" item("Boxed Order")
        .cats(&[DeckSearchAndShuffle])
        .verified("Item: requires a nonempty deck. Searches the deck for 0 to 2 Item cards, reveals them into hand, shuffles the deck, and ends the player's turn even if 0 cards were taken.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, PickZone::Deck, CardFilter::Item, 0, 2, PickDest::ActorHand, true);
        b.shuffle_deck(Actor).end_turn_after_effect();
    })?;

    "144" item("Buddy-Buddy Poffin").cats(&[DeckSearchAndShuffle])
        .verified("With deck cards and Bench space, search for zero to two Basics of at most 70 HP. Bench the selections within capacity and shuffle the deck."),
        reprints [("ASC", "184"), ("MEG", "167"), ("PRE", "101"), ("TWM", "223")]
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreature { max_hp: Some(70) },
            0,
            2,
            PickDest::ActorBench,
            false,
        );
        b.shuffle_deck(Actor);
    })?;

    "145" supporter("Ciphermaniac's Codebreaking").traits(TRAIT_FUTURE).cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/TEF/145; official-rulebook-2026-02", "Supporter: search deck for 2 cards privately, shuffle remaining deck, and place those 2 cards on top in chosen order"),
        reprints [("PRE", "104"), ("TEF", "198")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::Any,
            2,
            2,
            PickDest::ActorTopDeckOrdered,
            false,
        );
    })?;

    "146" supporter("Eri").cats(&[OpponentHandRevealDiscard])
        .verified("Supporter requiring a non-empty opposing hand: opponent reveals their hand and the caster discards one to two Item cards found there (or zero if none are present). Equivalent printings: https://limitlesstcg.com/cards/PRE/136, https://limitlesstcg.com/cards/TEF/199, https://limitlesstcg.com/cards/TEF/210."),
        reprints [("PRE", "136"), ("TEF", "199"), ("TEF", "210")]
    => trainer(|b| {
        b.precondition(Condition::HandNonEmpty(Opponent));
        b.with_revealed_opp_hand(|b| {
            b.pick_from_zone(
                Opponent,
                PickZone::Hand,
                CardFilter::Item,
                1,
                2,
                false,
                PickDest::ZoneOwnerDiscard,
                true,
            );
        });
    })?;

    "147" supporter("Explorer's Guidance").traits(TRAIT_ANCIENT).cats(&[TopDeckSplit])
        .verified_src("https://limitlesstcg.com/cards/TEF/147; official-rulebook-2026-02", "Ancient Supporter requiring a non-empty deck: looks at the top 6 cards of the deck, puts 2 into hand (or all remaining if fewer), and discards the rest."),
        reprints [("PRE", "107"), ("TEF", "200")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick(6, 2, 2, CardFilter::Any, TopDeckRest::Discard);
    })?;

    "148" stadium("Full Metal Lab").cats(&[ContinuousStatModifier])
        .verified("Stadium: every Metal creature on either side takes 30 less damage from opposing attacks, applied after Weakness/Resistance.")
    => passive(PassiveEffect::DamageReductionForElementStadium {
        element: Metal,
        amount: 30,
    });

    "149" tool("Future Booster Energy Capsule").traits(TRAIT_FUTURE)
        .cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/TEF/149; official-rulebook-2026-02", "Future Tool: while attached to a Future creature, reduces its Retreat Cost to 0 (clamping over increases) and adds 20 damage to its attacks against the opposing Active before Weakness and Resistance.")
    => CardDraft::default()
        .gated_passive(
            Some(Condition::HostMatches(BoardFilter::HasTrait(TRAIT_FUTURE))),
            PassiveEffect::RetreatCostReduction { amount: u8::MAX },
        )
        .passive2(
            Some(Condition::HostMatches(BoardFilter::HasTrait(TRAIT_FUTURE))),
            PassiveEffect::HostDamageBoostVsFilter {
                defender: BoardFilter::Any,
                require_non_rule_box: false,
                amount: 20,
            },
        );

    "150" item("Hand Trimmer").cats(&[OpponentHandRevealDiscard])
        .verified("Each player with more than five cards in hand chooses and discards down to five, the opponent first. Unplayable when neither hand exceeds five (the played Item excluded).")
    => trainer(|b| {
        b.any_preconditions([
            Condition::HandSize {
                seat: Opponent,
                cmp: Comparison::Gt,
                n: HAND_TRIMMER_SIZE,
            },
            Condition::HandSize {
                seat: Actor,
                cmp: Comparison::Gt,
                n: HAND_TRIMMER_SIZE + 1,
            },
        ])
        .discard_hand_down_to(Opponent, HAND_TRIMMER_SIZE)
        .discard_hand_down_to(Actor, HAND_TRIMMER_SIZE);
    })?;

    "152" tool("Hero's Cape").ace_spec().cats(&[ContinuousStatModifier])
        .draft("ACE SPEC Tool: the attached Pokemon has 100 more maximum HP")
    => passive(PassiveEffect::MaxHpBonus { amount: 100 });

    "153" item("Master Ball").ace_spec()
        .cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/TEF/153; official-rulebook-2026-02", "ACE SPEC Item: requires a nonempty deck. Searches the deck for up to 1 creature of any stage or rule box, reveals it into hand, and shuffles the deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, PickZone::Deck, CardFilter::AnyCreature, 0, 1, PickDest::ActorHand, true);
        b.shuffle_deck(Actor);
    })?;

    "154" tool("Maximum Belt").ace_spec().cats(&[ContinuousStatModifier])
        .verified("ACE SPEC Tool (printed ACE SPEC banner). Any host adds 50 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PRE/117."),
        reprints [("PRE", "117")]
    => passive(PassiveEffect::HostDamageBoostVsFilter {
        defender: EX,
        require_non_rule_box: false,
        amount: 50,
    });

    "155" supporter("Morty's Conviction").cats(&[DrawCards])
        .verified("Cost: discard one other hand card. Then draw as many cards as the opponent has Benched creatures; unplayable when that count or the deck is zero."),
        reprints [("TEF", "201"), ("TEF", "211")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchCreature(Opponent),
        ]);
        pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
        // One draw of exactly the opposing Bench size (largest matching rung wins).
        let end = b.declare_label();
        for n in (1..=MAX_BENCH).rev() {
            b.when(opp_bench_at_least(n), |b| {
                b.draw(Actor, n).jump_to(end);
            });
        }
        b.bind_label(end);
    })?;

    "156" stadium("Perilous Jungle").cats(&[PlaceDamageCounters, ContinuousStatModifier])
        .verified("Stadium. During each Pokemon Checkup, every Poisoned creature in play (both players) that is not a Darkness creature takes 2 more damage counters from Poison.")
    => passive(PassiveEffect::ExtraPoisonCheckupStadium { counters: 2, exempt: Darkness });

    "157" item("Prime Catcher").ace_spec().cats(&[SwitchActive])
        .verified("ACE SPEC Item. The user chooses a replacement from the opposing Bench first, then switches their own Active if possible."),
        reprints [("PRE", "119")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Opponent))
            .switch_active(Opponent)
            .switch_active(Actor);
    })?;

    "158" item("Reboot Pod").ace_spec().traits(TRAIT_FUTURE)
        .cats(&[DiscardRecovery])
        .verified_src("https://limitlesstcg.com/cards/TEF/158; official-rulebook-2026-02", "ACE SPEC Future Item: requires at least 1 friendly Future creature in play and 1 Basic Energy in the discard pile. Attaches 1 Basic Energy card from the discard pile to each friendly Future creature (mandatory up to available Basic Energy and distinct Future targets).")
    => trainer(|b| {
        b.preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasTrait(TRAIT_FUTURE),
            },
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
        ])
        .attach_to_distinct_targets(
            PickZone::Discard,
            CardFilter::BasicEnergy,
            BoardFilter::HasTrait(TRAIT_FUTURE),
            TEF_141_MAX_OWN_SLOTS,
            TEF_141_MAX_OWN_SLOTS,
            0,
            false,
            0,
        );
    })?;

    "159" tool("Rescue Board").cats(&[ContinuousStatModifier])
        .verified("Host's Retreat Cost drops by one Colorless; while the host has 30 or less HP remaining, it retreats for free."),
        reprints [("PRE", "126"), ("TWM", "225")]
    => CardDraft {
        passive: PassiveEffect::RetreatCostReduction { amount: 1 },
        ..CardDraft::default()
    }
    .passive2(
        Some(Condition::HostRemainingHpAtMost(30)),
        PassiveEffect::RetreatCostReduction { amount: u8::MAX },
    );

    "160" supporter("Salvatore").cats(&[DeckSearchAndShuffle])
        .verified("Search your deck for a creature with no printed Ability that evolves from one of your creatures in play and evolve it, then shuffle. Works during a player's first turn or on a creature put into play this turn, but not on a creature that already evolved or devolved this turn."),
        reprints [("TEF", "202"), ("TEF", "212")]
    => predicate_draft(salvatore_program);

    "161" special_energy("Mist Energy").cats(&[ContinuousStatModifier])
        .draft("Special Energy, provides [C]; prevents effects (not damage) of opposing attacks on its host")
    => passive(PassiveEffect::PreventOppAttackEffects);

    "162" special_energy("Neo Upper Energy").typed(Colorless).ace_spec()
        .draft("Stage 2 hosts receive two flexible units; other hosts receive one colorless unit.")
    => energy(EnergyProvision::Stage2AnyDual);
}
const HAND_TRIMMER_SIZE: u8 = 5;

/// `PickFromZone` bound that clamps to every eligible card (forced whole-hand discard).
/// Largest Bench a seat can ever hold (board slots per seat minus the Active slot).
pub(super) const MAX_BENCH: u8 = (prizeline_core::MAX_BOARD_SLOTS / 2 - 1) as u8;

const fn opp_bench_at_least(min: u8) -> Condition {
    Condition::BoardCountAtLeast {
        seat: Opponent,
        filter: BoardFilter::BenchOnly,
        min,
    }
}

fn salvatore_program(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let no_ability = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            has_ability: Some(false),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))?;
    d.trainer = Some(checked(preds, |b| {
        b.precondition(Condition::CanSearchEvolution {
            target: BoardFilter::Any,
            card: no_ability,
            ignore_timing: true,
        })
        .search_evolution(BoardFilter::Any, no_ability, true, false);
    })?);
    Ok(d)
}

/// Upper bound for Palafin's self-damage counter dispatch ladder (covers 600+ HP).
const TEF_49_MAX_COUNTERS: u8 = 60;

fn tef_28_slugma_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_burned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_BURNED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![attack(EnergyCost::single(Element::Fire, 1, 0), 10, |b| {
        b.if_else(
            Condition::ActiveMatches {
                seat: Opponent,
                filter: not_burned,
            },
            |b| {
                b.deal_active_damage(10);
            },
            |b| {
                b.deal_active_damage(50);
            },
        );
    })?];
    Ok(draft)
}

fn tef_31_licking_flames(b: &mut ProgramBuilder) {
    b.deal_active_damage(130);

    // Flip all 3 coins first via a forward-only DAG indexed by tails count.
    let r1 = [b.declare_label(), b.declare_label()];
    let r2 = [b.declare_label(), b.declare_label(), b.declare_label()];
    let r3 = [
        b.declare_label(),
        b.declare_label(),
        b.declare_label(),
        b.declare_label(),
    ];
    let done = b.declare_label();

    // Coin 1: heads -> r1[0], tails -> r1[1].
    b.flip_coin_jump_to(r1[1]).jump_to(r1[0]);

    // Coin 2: (t) -> heads r2[t], tails r2[t + 1].
    for (t, &lbl) in r1.iter().enumerate() {
        b.bind_label(lbl).flip_coin_jump_to(r2[t + 1]).jump_to(r2[t]);
    }

    // Coin 3: (t) -> heads r3[t], tails r3[t + 1].
    for (t, &lbl) in r2.iter().enumerate() {
        b.bind_label(lbl).flip_coin_jump_to(r3[t + 1]).jump_to(r3[t]);
    }

    // 0 tails: discard nothing.
    b.bind_label(r3[0]).jump_to(done);

    // 1..=3 tails: discard `t` Energy units from the attacker (all attached if fewer remain).
    for t in 1..=3u8 {
        b.bind_label(r3[usize::from(t)])
            .discard_host_energy_by_units(t);
        if t < 3 {
            b.jump_to(done);
        }
    }
    b.bind_label(done);
}

fn tef_37_centiskorch_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_burned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_BURNED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Fire, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_BURNED);
        })?,
        attack(EnergyCost::single(Element::Fire, 2, 0), 180, |b| {
            b.unless(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: not_burned,
                },
                |b| {
                    b.deal_active_damage(180);
                },
            );
        })?,
    ];
    Ok(draft)
}

fn tef_43_chew_off(b: &mut ProgramBuilder) {
    b.deal_active_damage(50);

    // Flip all 3 coins first via a forward-only DAG indexed by heads count.
    let r1 = [b.declare_label(), b.declare_label()];
    let r2 = [b.declare_label(), b.declare_label(), b.declare_label()];
    let r3 = [
        b.declare_label(),
        b.declare_label(),
        b.declare_label(),
        b.declare_label(),
    ];
    let done = b.declare_label();

    // Coin 1: tails -> r1[0], heads -> r1[1].
    b.flip_coin_jump_to(r1[0]).jump_to(r1[1]);

    // Coin 2: (h) -> tails r2[h], heads r2[h + 1].
    for (h, &lbl) in r1.iter().enumerate() {
        b.bind_label(lbl).flip_coin_jump_to(r2[h]).jump_to(r2[h + 1]);
    }

    // Coin 3: (h) -> tails r3[h], heads r3[h + 1].
    for (h, &lbl) in r2.iter().enumerate() {
        b.bind_label(lbl).flip_coin_jump_to(r3[h]).jump_to(r3[h + 1]);
    }

    b.bind_label(r3[0]).jump_to(done);
    for h in 1..=3u8 {
        b.bind_label(r3[usize::from(h)]);
        b.discard_random_hand(Opponent, h);
        if h < 3 {
            b.jump_to(done);
        }
    }
    b.bind_label(done);
}

fn tef_49_vanguard_punch(b: &mut ProgramBuilder) {
    b.deal_active_damage(130);
    // Exact dispatch over damage counters on the attacker (recoil ignores outgoing damage boosts).
    for k in (1..=TEF_49_MAX_COUNTERS).rev() {
        b.when(Condition::HostDamageCountersAtLeast(k), |b| {
            b.self_attack_damage(u16::from(k) * 10).halt();
        });
    }
}

fn tef_96_great_tusk_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = slot_pred(
        predicates,
        SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        plain_attack(EnergyCost::single(Element::Fighting, 1, 1), 30)?,
        attack(EnergyCost::single(Element::Fighting, 1, 2), 80, |b| {
            b.if_else(
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: damaged_bench,
                },
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ];
    Ok(draft)
}

fn tef_108_farigiraf_ex_passive(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let opp_basic_ex = slot_pred(
        predicates,
        SlotPred {
            stage_mask: 1 << Stage::Basic as u8,
            rule_box: Some(true),
            ..Default::default()
        },
    )?;
    draft.passive = PassiveEffect::PreventDamageFromOppBoardFilter(opp_basic_ex);
    Ok(draft)
}

/// Maximum board slots a single seat can occupy (Active + up to 8 Bench with expanded Bench).
const TEF_141_MAX_OWN_SLOTS: u8 = (prizeline_core::MAX_BOARD_SLOTS / 2) as u8;

/// Maximum Special Energy cards a single creature can hold in a 60-card deck (leaving >= 1 card for the host).
const TEF_137_MAX_SPECIAL_ENERGY_CARDS: u8 = (prizeline_core::MAX_CARDS / 2 - 1) as u8;

/// Cinccino (TEF 137) Special Roll: 70 damage per Special Energy card attached to the host,
/// emitted as one hit via an exact descending ladder over every possible card count in a 60-card deck.
fn tef_137_special_roll(b: &mut ProgramBuilder) {
    let end = b.declare_label();
    for n in (1..=TEF_137_MAX_SPECIAL_ENERGY_CARDS).rev() {
        b.when(
            Condition::HostAttachedEnergyCardsAtLeast {
                filter: CardFilter::SpecialEnergy,
                min: n,
            },
            |b| {
                b.deal_active_damage(70 * u16::from(n)).jump_to(end);
            },
        );
    }
    b.bind_label(end);
}

/// Drampa (TEF 138): Gentle Slap 20; Raging Cannon 100, or 220 when at least one friendly Benched
/// creature is in play and every friendly Benched creature has at least 1 damage counter.
fn tef_138_drampa_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let undamaged_bench = slot_pred(
        preds,
        SlotPred {
            position: Position::Bench,
            damaged: Some(false),
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        plain_attack(cost_c(1), 20)?,
        attack(cost_c(3), 100, |b| {
            let bonus = b.declare_label();
            let base = b.declare_label();
            let end = b.declare_label();
            b.jump_if_to(
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: undamaged_bench,
                },
                base,
            )
            .jump_if_to(
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: BoardFilter::BenchOnly,
                },
                bonus,
            )
            .bind_label(base)
            .deal_active_damage(100)
            .jump_to(end)
            .bind_label(bonus)
            .deal_active_damage(220)
            .bind_label(end);
        })?,
    ];
    Ok(draft)
}
