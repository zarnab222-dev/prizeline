//! `JTG`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "JTG";
    prelude {
        use Element::{
            Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
        use PickDest::ActorHand;
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
    }

    "1" basic("Caterpie", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Grass deals 20 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "6" basic("Petilil", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. Grass plus Colorless deals 30 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 30)?]);

    "7" stage1("Lilligant", Grass, 110).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Grass evolving from Petilil, 110 HP, weak Fire, retreat 2. Continuous ability stacks per copy: own Grass and Fire attackers add 20 damage against the opposing Active before Weakness and Resistance. Grass plus two Colorless deals 60.")
    => creature(Fire, 2)
        .evolves("Petilil")
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasElement(Grass),
            amount: 20,
            non_stacking: false,
            both_players: false,
        })
        .passive2(
            None,
            PassiveEffect::DamageBoostForBoardFilter {
                filter: BoardFilter::HasElement(Fire),
                amount: 20,
                non_stacking: false,
                both_players: false,
            },
        )
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 60)?]);

    "8" basic("Maractus", Grass, 110)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Grass, 110 HP, weak Fire, retreat 2. Ability fires when this creature is Active and knocked out by opposing attack damage, placing 6 damage counters on the attacking creature. One Colorless deals 20 and prevents the defending Active from retreating during the opponent's next turn. Identical printing: https://limitlesstcg.com/cards/JTG/160."),
        reprints [("JTG", "160")]
    => creature(Fire, 2)
        .trigger(trigger(
            TriggerKind::OnHostKnockedOutByOppAttack,
            false,
            None,
            |b| {
                b.precondition(Condition::HostIsActive)
                    .act_on_attacker(AttackerAction::PlaceCounters(6));
            },
        )?)
        .attacks(vec![attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?]);

    "9" basic("Karrablast", Grass, 60).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless deals 10 and forces the opponent to switch their Active to the Bench, choosing the replacement.")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10)
            .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
    })?]);

    "10" basic("Foongus", Grass, 50).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Grass deals 10 and puts the opposing Active to Sleep.")
    => creature(Fire, 1).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_condition(Opponent, COND_ASLEEP);
        },
    )?]);

    "11" stage1("Amoonguss ex", Grass, 260).ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, CoinFlipChance])
        .verified("Stage 1 Grass ex evolving from Foongus (2 Prizes), 260 HP, weak Fire, retreat 2. One Grass deals 30 and puts the opposing Active to Sleep. Grass plus Colorless flips a coin for a single hit of 180 on heads or 100 on tails.")
    => creature(Fire, 2).evolves("Foongus").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_condition(Opponent, COND_ASLEEP);
        })?,
        attack(EnergyCost::single(Grass, 1, 1), 100, |b| {
            flip_damage(b, 180, 100);
        })?,
    ]);

    "12" basic("Shelmet", Grass, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 3. Grass plus Colorless deals 20 and flips a coin; heads prevents all opposing attack damage to this creature during the opponent's next turn (non-damage effects still apply, and effects-ignoring attacks bypass it).")
    => creature(Fire, 3).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 1),
        20,
        |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_host_lock(
                    HostLockKind::ReduceDamageTaken(u16::MAX),
                    DURING_OPP_NEXT_TURN,
                );
            });
        },
    )?]);

    "13" stage1("Accelgor", Grass, 100)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, SwitchActive])
        .verified("Stage 1 Grass evolving from Shelmet, 100 HP, weak Fire, retreat 1. Grass plus Colorless deals 70, Confuses and Poisons the opposing Active, and switches this creature with one of its owner's Benched creatures.")
    => creature(Fire, 1).evolves("Shelmet").attacks(vec![attack(
        EnergyCost::single(Grass, 1, 1),
        70,
        |b| {
            b.deal_active_damage(70)
                .apply_condition(Opponent, COND_CONFUSED | COND_POISONED)
                .switch_active(Actor);
        },
    )?]);

    "14" basic("Durant", Grass, 90).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Grass, 90 HP, weak Fire, retreat 1. Grass plus Colorless deals 50 and flips a coin; heads discards one Energy from the opposing Active.")
    => creature(Fire, 1).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 1),
        50,
        |b| {
            b.deal_active_damage(50).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        },
    )?]);

    "15" basic("Virizion", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 120 HP, weak Fire, retreat 1. Distinct from DLR/9. Grass plus Colorless deals 30 and heals 30 from this creature. Grass plus two Colorless deals 100.")
    => creature(Fire, 1).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 2), 100)?,
    ]);

    "16" basic("Sprigatito", Grass, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Distinct from DLR/12. One Colorless flips three coins and deals a single hit of 10 per heads.")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        damage_per_heads(b, 3, 10);
    })?]);

    "17" stage1("Floragato", Grass, 90).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Grass evolving from Sprigatito, 90 HP, weak Fire, retreat 1. Distinct from DLR/13. Two Colorless flip a coin: heads deals a single hit of 60 and heals 30 from this creature; tails deals 30.")
    => creature(Fire, 1).evolves("Sprigatito").attacks(vec![attack(
        cost_c(2),
        30,
        |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(60).heal_active(30);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        },
    )?]);

    "19" basic("Nymble", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Colorless deals 20 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "20" basic("Magmar", Fire, 80).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. Distinct from DLR/20. Fire plus Colorless deals 30 and flips a coin; heads Burns the opposing Active.")
    => creature(Water, 2).attacks(vec![attack(fire_colorless, 30, |b| {
        b.deal_active_damage(30).on_heads(|b| {
            b.apply_condition(Opponent, COND_BURNED);
        });
    })?]);

    "22" basic("Torchic", Fire, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, weak Water, retreat 1. Distinct from DRI/40. Fire plus Colorless deals 30 damage.")
    => creature(Water, 1).attacks(vec![plain_attack(fire_colorless, 30)?]);

    "23" stage1("Combusken", Fire, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Torchic, 90 HP, weak Water, retreat 2. Distinct from DRI/41. Fire plus Colorless deals 50.")
    => creature(Water, 2)
        .evolves("Torchic")
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 50)?]);

    "24" stage2("Blaziken ex", Fire, 320).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage, PlayRestrictionLock])
        .draft("Recover a basic Energy onto any ally; the attack locks its user on its next turn.")
    => creature(Water, 2)
        .evolves("Combusken")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            });
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergy,
                1,
                1,
                PickDest::AttachToChosenActorSlots,
                true,
            );
        })?)
        .attacks(vec![attack(fire_colorless, 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?]);

    "25" basic("Torkoal", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Water, retreat 3. One Fire deals 20. Two Fire plus Colorless deal 110.")
    => creature(Water, 3).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 20)?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 110)?,
    ]);

    "26" basic("N's Darumaka", Fire, 80).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .verified("Basic Fire N's creature, 80 HP, weak Water, retreat 2. Two Colorless deal 20. Two Fire plus Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/ASC/32."),
        reprints [("ASC", "32")]
    => creature(Water, 2).attacks(vec![
        plain_attack(cost_c(2), 20)?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 50)?,
    ]);

    "27" stage1("N's Darmanitan", Fire, 140).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Stage 1 Fire N's creature from N's Darumaka, 140 HP, weak Water, retreat 3. Two Colorless deal 30 per Basic Energy card in the opponent's discard pile. Two Fire plus Colorless deal 90, discard every Energy from the attacker, and deal 90 to one opposing Benched creature (no Weakness or Resistance on the Bench). Equivalent printings: https://limitlesstcg.com/cards/SVP/181, https://limitlesstcg.com/cards/ASC/33."),
        reprints [("ASC", "33"), ("SVP", "181")]
    => creature(Water, 3).evolves("N's Darumaka").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::ZoneCount(Opponent, PickZone::Discard, CardFilter::BasicEnergy),
                false,
            );
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 90, |b| {
            b.deal_active_damage(90)
                .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bench_snipe_filtered(90, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "28" basic("Larvesta", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Colorless deals 10.")
    => creature(Water, 2).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "29" stage1("Volcarona", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Larvesta, 140 HP, weak Water, retreat 2. Fire plus Colorless deals 80.")
    => creature(Water, 2)
        .evolves("Larvesta")
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 80)?]);

    "30" basic("Reshiram ex", Fire, 220).ex().cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire ex (2 Prizes), 220 HP, weak Water, retreat 2. One Fire deals 40. Two Fire plus Colorless deal 200 and discard 1 Energy card attached to this creature.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 40)?,
        energy_discard_attack(EnergyCost::single(Fire, 2, 1), 200, 1, None)?,
    ]);

    "31" basic("Volcanion ex", Fire, 220).ex().cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Each Active copy can burn the defender once per turn. Its attack hits for 160 before transferring one of its Energy to its owner's Bench."),
        reprints [("JTG", "171"), ("JTG", "182")]
    => creature(Water, 3)
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .apply_condition(Opponent, COND_BURNED);
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
            b.deal_active_damage(160).move_host_energy_to_bench(false);
        })?]);

    "32" basic("Articuno", Water, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Water, 110 HP, weak Lightning, resist Fighting (-30), retreat 1. One Colorless searches the deck for up to 2 Basic Water Energy cards, reveals and attaches them to this creature, then shuffles (no-op on empty deck). Two Water plus Colorless deal 110. Equivalent printing: https://limitlesstcg.com/cards/JTG/161."),
        reprints [("JTG", "161")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::BasicEnergyOfElement(Water),
                    0,
                    2,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Water, 2, 1), 110)?,
    ]);

    "33" basic("Remoraid", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. One Water deals 10 per damage counter on this creature. Two Colorless deal 20.")
    => creature(Lightning, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 10, DamageScale::HostDamageCounters, false);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "35" basic("Lotad", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. One Water deals 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 0), 20)?]);

    "36" stage1("Lombre", Water, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Water from Lotad, 90 HP, weak Lightning, retreat 1. Two Water deal 70 and prevent this creature from attacking during its owner's next turn.")
    => creature(Lightning, 1)
        .evolves("Lotad")
        .attacks(vec![attack(EnergyCost::single(Water, 2, 0), 70, |b| {
            b.deal_active_damage(70)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "38" basic("Wingull", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, resist Fighting (-30), retreat 1. One Colorless deals 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 20)?]);

    "39" stage1("Pelipper", Water, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Wingull, 120 HP, weak Lightning, resist Fighting (-30), retreat 2. One Colorless deals 30. Water plus Colorless deals 70.")
    => creature(Lightning, 2)
        .resist(Fighting)
        .evolves("Wingull")
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            plain_attack(EnergyCost::single(Water, 1, 1), 70)?,
        ]);

    "40" basic("Wailmer", Water, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 130 HP, weak Lightning, retreat 3. Three Colorless deal 60.")
    => creature(Lightning, 3).attacks(vec![plain_attack(cost_c(3), 60)?]);

    "41" stage1("Wailord", Water, 240).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Wailmer, 240 HP, weak Lightning, retreat 4. Four Colorless deal 10 plus 50 per Water Energy unit attached to this creature. Equivalent printing: https://limitlesstcg.com/cards/JTG/162."),
        reprints [("JTG", "162")]
    => creature(Lightning, 4)
        .evolves("Wailmer")
        .attacks(vec![attack(cost_c(4), 10, |b| {
            b.deal_scaled_damage(10, 50, DamageScale::HostEnergyOfElement(Some(Water)), false);
        })?]);

    "42" basic("Regice", Water, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 120 HP, weak Metal, retreat 3. Water plus Colorless deals 30. Water plus two Colorless deal 90 to the opposing Active and 10 to every opposing Benched creature (no Weakness or Resistance on the Bench; respects bench damage shields).")
    => creature(Metal, 3).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 1), 30)?,
        attack(EnergyCost::single(Water, 1, 2), 90, |b| {
            b.deal_active_damage(90).targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::BenchOnly,
                picks: 0,
                distinct: false,
                all_matching: true,
                per_slot_coin: false,
                base: 10,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?,
    ]);

    "43" basic("Veluza ex", Water, 210).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Water ex (2 Prizes), 210 HP, weak Lightning, retreat 1. One Water deals 30. Two Water plus Colorless deal 120, or the actor may discard their entire non-empty hand first to deal 240 instead.")
    => creature(Lightning, 1).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 30)?,
        attack(EnergyCost::single(Water, 2, 1), 120, |b| {
            let decline = b.declare_label();
            let discard_all = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to_when(&[
                (None, decline),
                (Some(Condition::HandNonEmpty(Actor)), discard_all),
            ]);
            b.bind_label(decline)
                .deal_active_damage(120)
                .jump_to(done);
            b.bind_label(discard_all)
                .discard_hand_down_to(Actor, 0)
                .deal_active_damage(240);
            b.bind_label(done);
        })?,
    ]);

    "44" basic("Alolan Geodude", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 2. One Colorless deals 10. Lightning plus Colorless deals 30.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?,
    ]);

    "45" stage1("Alolan Graveler", Lightning, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning from Alolan Geodude, 100 HP, weak Fighting, retreat 3. One Colorless deals 30. Lightning plus Colorless deals 50.")
    => creature(Fighting, 3)
        .evolves("Alolan Geodude")
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            plain_attack(EnergyCost::single(Lightning, 1, 1), 50)?,
        ]);

    "46" stage2("Alolan Golem", Lightning, 180).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 2 Lightning from Alolan Graveler, 180 HP, weak Fighting, retreat 4. One Lightning flips until tails and deals 70 per heads. Lightning plus Colorless deals 160 and 40 recoil to the attacker.")
    => creature(Fighting, 4)
        .evolves("Alolan Graveler")
        .attacks(vec![
            attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
                b.flip_coins_until_tails()
                    .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
            })?,
            attack(EnergyCost::single(Lightning, 1, 1), 160, |b| {
                b.deal_active_damage(160).self_attack_damage(40);
            })?,
        ]);

    "47" basic("Iono's Voltorb", Lightning, 70).traits(TRAIT_IONO).cats(&[ActiveAttackDamage])
        .verified("Two Colorless deal 20 plus 20 per Lightning Energy unit attached across the attacker owner's Iono's creatures.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 20, |b| {
        b.deal_scaled_damage(
            20,
            20,
            DamageScale::BoardEnergy {
                seat: Actor,
                filter: BoardFilter::HasTrait(TRAIT_IONO),
                element: Some(Lightning),
            },
            false,
        );
    })?]);

    "48" stage1("Iono's Electrode", Lightning, 100).traits(TRAIT_IONO)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Lightning Iono's creature from Iono's Voltorb, 100 HP, weak Fighting, free retreat. Two Lightning deal 100 recoil to the attacker, then flip a coin; heads Knocks Out the opposing Active (effect KO). Two Lightning plus Colorless deal 100.")
    => creature(Fighting, 0)
        .evolves("Iono's Voltorb")
        .attacks(vec![
            attack(EnergyCost::single(Lightning, 2, 0), 0, |b| {
                b.self_attack_damage(100).on_heads(|b| {
                    b.ko_opp_active();
                });
            })?,
            plain_attack(EnergyCost::single(Lightning, 2, 1), 100)?,
        ]);

    "49" basic("N's Joltik", Lightning, 40).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Lightning N's creature, 40 HP, weak Fighting, retreat 1. Two Colorless discard every Tool attached to the opposing Active before dealing damage (under Standard's one-Tool-per-slot invariant), Paralyze the opposing Active if a Tool was discarded, then deal 30.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 30, |b| {
        // Legal play enforces at most 1 Tool per slot, and both `SlotOp` and `ApplyCondition`
        // honor `vm_effect_blocked` while Special-Condition shields still allow Tool discard.
        b.when(
            Condition::ActiveMatches {
                seat: Opponent,
                filter: BoardFilter::HasTool,
            },
            |b| {
                b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                    .apply_condition(Opponent, COND_PARALYZED);
            },
        )
        .deal_active_damage(30);
    })?]);

    "50" basic("Togedemaru", Lightning, 80).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 1. Lightning plus Colorless deals 40 and flips a coin; heads shields this creature from all opposing attack damage and effects during the opponent's next turn.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        40,
        |b| {
            b.deal_active_damage(40).on_heads(|b| {
                b.apply_host_lock(
                    HostLockKind::PreventDamageAndEffects,
                    DURING_OPP_NEXT_TURN,
                );
            });
        },
    )?]);

    "51" basic("Tapu Koko ex", Lightning, 200).ex().cats(&[ActiveAttackDamage])
        .verified_src("limitless:JTG/51; official-rulebook-2026-02", "Basic Lightning ex, 200 HP, weak Fighting, free retreat; [L][C] does 60 plus 20 per creature on its owner's Bench")
    => creature(Fighting, 0).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        60,
        |b| {
            b.deal_scaled_damage(
                60,
                20,
                DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                false,
            );
        },
    )?]);

    "52" basic("Iono's Tadbulb", Lightning, 60).traits(TRAIT_IONO).cats(&[ActiveAttackDamage])
        .verified("Tiny Charge hits for 30 and costs one Lightning plus one Colorless."),
        reprints [("ASC", "69")]
    => creature(Fighting, 2).attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?]);

    "53" stage1("Iono's Bellibolt ex", Lightning, 280).ex().traits(TRAIT_IONO)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 ex from Iono's Tadbulb. Ability with no per-turn cap moves one Basic Lightning from hand onto any Iono's creature of the owner. Three Lightning plus one Colorless hits for 230 and the user cannot attack on its next turn."),
        reprints [("ASC", "70"), ("ASC", "279"), ("JTG", "172"), ("JTG", "183"), ("JTG", "188"), ("SVP", "194")]
    => creature(Fighting, 2)
        .evolves("Iono's Tadbulb")
        .ability(AbilityDraft {
            unlimited_per_turn: true,
            ..ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: BASIC_LIGHTNING,
                    min: 1,
                });
                pick(
                    b,
                    PickZone::Hand,
                    BASIC_LIGHTNING,
                    1,
                    1,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_IONO)),
                    true,
                );
            })?
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 3, 1),
            230,
            |b| {
                b.deal_active_damage(230)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            },
        )?]);

    "54" basic("Iono's Wattrel", Lightning, 60).traits(TRAIT_IONO)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Quick Attack resolves one damage hit, 30 on heads or 10 on tails."),
        reprints [("ASC", "71"), ("ASC", "231")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(10);
                },
            );
        },
    )?]);

    "55" stage1("Iono's Kilowattrel", Lightning, 120).traits(TRAIT_IONO)
        .cats(&[EnergyRemoval, DrawCards, ActiveAttackDamage])
        .verified("Flashing Draw spends one Basic Lightning attached to its user to refill the hand to six. Each copy can use it once per turn. Mach Bolt hits for 70."),
        reprints [("ASC", "72"), ("JTG", "163"), ("SVP", "182")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Iono's Wattrel")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostAttachedEnergyCardsAtLeast {
                    filter: BASIC_LIGHTNING,
                    min: 1,
                },
                Condition::HandSizeBelow(6),
                Condition::DeckNonEmpty(Actor),
            ])
            .move_host_energy(1, 1, BASIC_LIGHTNING, false, false)
            .draw_until_hand_size(6);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 2), 70)?]);

    "56" basic("Lillie's Clefairy ex", Psychic, 190).ex().traits(TRAIT_LILLIE)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Its continuous ability changes opposing Dragons' Weakness to Psychic. Its attack deals 20 plus 20 for every occupied Bench slot across both sides."),
        reprints [("ASC", "76"), ("ASC", "280"), ("JTG", "173"), ("JTG", "184"), ("SVP", "195")]
    => creature(Metal, 1)
        .passive(PassiveEffect::OppWeaknessOverrideTo {
            target_element: Dragon,
            new_weakness: Psychic,
        })
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 20, |b| {
            b.deal_scaled_damage(20, 20, DamageScale::BothBenchCount, false);
        })?]);

    "57" stage1("Alolan Marowak", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Cubone, 120 HP, weak Darkness, resist Fighting (-30), retreat 2. One Psychic deals 30, or 120 if an opposing attack KO'd any friendly creature during the opponent's previous turn. Psychic plus two Colorless deal 90.")
    => creature(Darkness, 2).resist(Fighting).evolves("Cubone").attacks(vec![
        attack(cost_p(), 30, |b| {
            b.if_else(
                Condition::OppAttackDamageKoLastTurn,
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 90)?,
    ]);

    "58" basic("Mr. Mime", Psychic, 90)
        .cats(&[HandShuffleDraw, ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Psychic, 90 HP, weak Darkness, resist Fighting (-30), retreat 1. One Psychic shuffles the actor's hand into their deck and draws one card per card in the opponent's hand. Psychic plus Colorless deals 40 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.shuffle_hand_into_deck(Actor)
                .draw_until_scaled_hand_size(0, DamageScale::HandSize(Opponent));
        })?,
        attack(EnergyCost::single(Psychic, 1, 1), 40, |b| {
            b.deal_active_damage(40).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
    ]);

    "59" basic("Shuppet", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resist Fighting (-30), retreat 1. Distinct from PBL/33. One Psychic deals 20.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 20)?]);

    "61" basic("Beldum", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resist Fighting (-30), retreat 1. Distinct from TEF/113 and CRI/59. One Psychic deals 10; two Psychic deal 30.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        plain_attack(cost_p(), 10)?,
        plain_attack(EnergyCost::single(Psychic, 2, 0), 30)?,
    ]);

    "62" stage1("Metang", Psychic, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Beldum, 100 HP, weak Darkness, resist Fighting (-30), retreat 2. Distinct from TEF/114. One Psychic deals 30; two Psychic deal 50.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Beldum")
        .attacks(vec![
            plain_attack(cost_p(), 30)?,
            plain_attack(EnergyCost::single(Psychic, 2, 0), 50)?,
        ]);

    "63" stage2("Metagross", Psychic, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Psychic from Metang, 170 HP, weak Darkness, resist Fighting (-30), retreat 3. Distinct from CRI/61. One Psychic deals 60. Two Psychic deal 130, or 280 when both Beldum and Metang (any printing/species match) sit on the actor's Bench.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Metang")
        .attacks(vec![
            plain_attack(cost_p(), 60)?,
            attack(EnergyCost::single(Psychic, 2, 0), 130, |b| {
                let has_beldum = Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchHasSpecies(registry_species("Beldum")),
                };
                let has_metang = Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchHasSpecies(registry_species("Metang")),
                };
                b.if_else(
                    has_beldum,
                    |b| {
                        b.if_else(
                            has_metang,
                            |b| {
                                b.deal_active_damage(280);
                            },
                            |b| {
                                b.deal_active_damage(130);
                            },
                        );
                    },
                    |b| {
                        b.deal_active_damage(130);
                    },
                );
            })?,
        ]);

    "65" basic("Oricorio", Psychic, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resist Fighting (-30), retreat 1. One Colorless benches up to 2 Basic creatures from the deck and shuffles (no-op on empty deck or full Bench). One Psychic deals 20.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_p(), 20)?,
    ]);

    "66" basic("Lillie's Cutiefly", Psychic, 30).traits(TRAIT_LILLIE)
        .verified("Basic Psychic owner-trait creature, 30 HP, Metal weakness, free retreat. One Psychic removes 10 damage from the attacker; no damage dealt.")
    => creature(Metal, 0).attacks(vec![attack(cost_p(), 0, |b| {
        b.heal_active(10);
    })?]);

    "67" stage1("Lillie's Ribombee", Psychic, 70).traits(TRAIT_LILLIE)
        .cats(&[ReactiveTrigger, ActiveAttackDamage])
        .verified("Evolves from Lillie's Cutiefly. On evolving from hand its owner may reveal the opposing hand and move any Basic creatures there onto the opposing Bench. One Psychic deals 50. Equivalent printings: https://limitlesstcg.com/cards/SVP/183, https://limitlesstcg.com/cards/JTG/164."),
        reprints [("JTG", "164"), ("SVP", "183")]
    => creature(Metal, 0)
        .evolves("Lillie's Cutiefly")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.with_revealed_opp_hand(|b| {
                b.pick_from_zone(
                    Opponent,
                    PickZone::Hand,
                    CardFilter::BasicCreature { max_hp: None },
                    0,
                    u8::MAX,
                    false,
                    PickDest::ZoneOwnerBench,
                    true,
                );
            });
        })?)
        .attacks(vec![plain_attack(cost_p(), 50)?]);

    "68" basic("Lillie's Comfey", Psychic, 70).traits(TRAIT_LILLIE)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Psychic Lillie's creature, 70 HP, weak Metal, retreat 1. One Colorless searches the deck for any number of Basic Lillie's creatures onto the Bench (bounded by open Bench space) and shuffles. One Psychic deals 30, then returns this creature and all attached cards to the actor's hand.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        Deck,
                        CardFilter::BasicCreatureWithTrait(TRAIT_LILLIE),
                        0,
                        ANY_AMOUNT,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        attack(cost_p(), 30, |b| {
            b.deal_active_damage(30).bounce_or_shuffle_host(false);
        })?,
    ]);

    "69" basic("Mimikyu ex", Psychic, 190).ex()
        .cats(&[PlaceDamageCounters, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Psychic ex (2 Prizes), 190 HP, weak Darkness, resist Fighting (-30), retreat 1. Psychic plus Colorless places 3 damage counters on each of 2 distinct chosen opposing creatures (or the sole opposing creature if only 1 is in play; respects effect/bench-counter shields). Two Psychic plus Colorless deal 120 and Confuse the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 2,
                distinct: true,
                all_matching: false,
                per_slot_coin: false,
                base: 3,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Counters,
            });
        })?,
        attack(EnergyCost::single(Psychic, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_condition(Opponent, COND_CONFUSED);
        })?,
    ]);

    "70" basic("Dhelmise", Psychic, 130).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Psychic, 130 HP, weak Darkness, resist Fighting (-30), retreat 3. Distinct from PBL/39. Psychic plus two Colorless deal 60 and stop the defending Active from retreating during the opponent's next turn. Two Psychic plus two Colorless deal 130.")
    => creature(Darkness, 3).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 2), 60, |b| {
            b.deal_active_damage(60)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 2), 130)?,
    ]);

    "71" basic("Impidimp", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1. One Psychic deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(cost_p(), 20)?]);

    "72" stage1("Morgrem", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Impidimp, 90 HP, weak Metal, retreat 1. One Psychic deals 30; Psychic plus Colorless deals 50.")
    => creature(Metal, 1).evolves("Impidimp").attacks(vec![
        plain_attack(cost_p(), 30)?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 50)?,
    ]);

    "73" stage2("Grimmsnarl", Psychic, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Psychic from Morgrem, 170 HP, weak Metal, retreat 2. One Psychic deals 50 per Colorless symbol in the opposing Active's modified Retreat Cost. Psychic plus Colorless deals 120.")
    => creature(Metal, 2).evolves("Morgrem").attacks(vec![
        attack(cost_p(), 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::OppActiveRetreatCost, false);
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 120)?,
    ]);

    "74" basic("Milcery", Psychic, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 50 HP, weak Metal, retreat 1. One Colorless deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "75" stage1("Alcremie ex", Psychic, 250).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic ex (2 Prizes) from Milcery, 250 HP, weak Metal, retreat 2. Once per turn per copy, its Ability heals 30 damage from one chosen damaged friendly creature. Psychic plus two Colorless deal 160.")
    => creature(Metal, 2)
        .evolves("Milcery")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            })
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 2), 160)?]);

    "76" basic("Cubone", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Colorless deals 10; two Colorless deal 20.")
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "77" basic("Swinub", Fighting, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting 70 HP. One-Colorless attack with no damage: bench up to 2 Basic creatures found in the deck, then shuffle (skipped entirely with a full Bench or an empty deck). One-Fighting attack for a flat 10. Weak Grass, no Resistance, retreat 2."),
        reprints [("JTG", "165")]
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreature { max_hp: None },
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
    ]);

    "78" stage1("Piloswine", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from Swinub, Fighting 100 HP. One-Colorless attack for a flat 20; two-Fighting attack for a flat 50. Weak Grass, no Resistance, retreat 3.")
    => creature(Grass, 3).evolves("Swinub").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        plain_attack(EnergyCost::single(Fighting, 2, 0), 50)?,
    ]);

    "79" stage2("Mamoswine ex", Fighting, 340).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 2 ex from Piloswine, Fighting 340 HP. Per-copy once-per-turn ability: tutor one creature card from the deck, reveal it, take it into hand, shuffle. Two-Fighting attack for 180 plus 40 per Stage 2 creature on the attacker's own Bench. Weak Grass, no Resistance, retreat 4."),
        reprints [("JTG", "174")]
    => creature(Grass, 4)
        .evolves("Piloswine")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::AnyCreature,
                0,
                1,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 2, 0),
            180,
            |b| {
                // The attacker is this Stage 2 itself in the Active Spot, so counting every
                // own Stage 2 in play counts it exactly once: 140 + 40 * (bench Stage 2 + 1)
                // equals the printed 180 + 40 per benched Stage 2.
                b.deal_scaled_damage(
                    140,
                    40,
                    DamageScale::BoardCount(Actor, BoardFilter::Stage2),
                    false,
                );
            },
        )?]);

    "80" basic("Larvitar", Fighting, 70)
        .cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. Two Colorless deal 20 and flip a coin; heads discards one Energy from the opposing Active.")
    => creature(Grass, 1).attacks(vec![attack(cost_c(2), 20, |b| {
        b.deal_active_damage(20).on_heads(|b| {
            discard_opp_active_energy(b, false);
        });
    })?]);

    "81" stage1("Pupitar", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Larvitar, 90 HP, weak Grass, retreat 1. Two Colorless deal 60 and deal 20 recoil damage to this creature.")
    => creature(Grass, 1).evolves("Larvitar").attacks(vec![attack(
        cost_c(2),
        60,
        |b| {
            b.deal_active_damage(60).self_attack_damage(20);
        },
    )?]);

    "82" basic("Regirock", Fighting, 130).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Fighting, 130 HP, weak Grass, retreat 3. While this creature has any Energy attached, incoming attack damage is reduced by 30 after Weakness and Resistance. Three Fighting deal 120 ignoring Resistance (Weakness still applies).")
    => creature(Grass, 3)
        .gated_passive(
            Some(Condition::HostMatches(BoardFilter::HasAttachedEnergy {
                special_only: false,
            })),
            PassiveEffect::DamageReductionFromAttacks { amount: 30 },
        )
        .attacks(vec![attack(cost_f(3), 120, |b| {
            b.deal_active_damage_opts(120, true, false, false);
        })?]);

    "83" basic("Pancham", Fighting, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 60 HP, weak Psychic, retreat 1. One Colorless deals 10. Three Colorless flip a coin and deal 50 on heads or nothing on tails.")
    => creature(Psychic, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(3), 50, |b| {
            flip_damage(b, 50, 0);
        })?,
    ]);

    "86" basic("Hop's Silicobra", Fighting, 80).traits(TRAIT_HOP)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting Hop's creature, 80 HP, weak Grass, retreat 2. One Colorless searches the deck for up to one Stadium card, reveals it, puts it into hand, and shuffles (no-op with an empty deck). Fighting plus Colorless deals 20.")
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Stadium, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?,
    ]);

    "87" stage1("Hop's Sandaconda", Fighting, 140).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock, BenchSnipeDamage])
        .verified("Stage 1 Fighting Hop's creature from Hop's Silicobra, 140 HP, weak Grass, retreat 3. Fighting plus Colorless deals 30 and prevents the defending Active from retreating during the opponent's next turn. Fighting plus two Colorless deal 140 to the opposing Active and 20 to each of the attacker's own Benched creatures (no Weakness or Resistance on the Bench).")
    => creature(Grass, 3).evolves("Hop's Silicobra").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 1), 30, |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Fighting, 1, 2), 140, |b| {
            b.deal_active_damage(140).targeted_hits(TargetedHits {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                picks: 0,
                distinct: false,
                all_matching: true,
                per_slot_coin: false,
                base: 20,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?,
    ]);

    "88" basic("Toedscool", Fighting, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 60 HP, weak Grass, retreat 1. One Colorless deals 10.")
    => creature(Grass, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "90" basic("Klawf", Fighting, 120).cats(&[CoinFlipChance, EnergyRemoval, ActiveAttackDamage])
        .verified("Basic Fighting, 120 HP, weak Grass, retreat 3. Two Colorless flip two coins and discard one Energy card from the opposing Active for each heads. Fighting plus two Colorless deal 100.")
    => creature(Grass, 3).attacks(vec![
        attack(cost_c(2), 0, |b| {
            for _ in 0..2 {
                b.on_heads(|b| {
                    b.slot_op(
                        SlotTarget::OppActive,
                        SlotAction::DiscardEnergy { special_only: false },
                    );
                });
            }
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 2), 100)?,
    ]);

    "91" basic("Koffing", Darkness, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Colorless deals 10. Darkness plus Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "93" basic("Paldean Wooper", Darkness, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Darkness flips a coin for a single hit of 30 on heads or 10 on tails.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        10,
        |b| {
            flip_damage(b, 30, 10);
        },
    )?]);

    "94" stage1("Paldean Clodsire ex", Darkness, 280).ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Stage 1 Darkness ex (2 Prizes) from Paldean Wooper, 280 HP, weak Fighting, retreat 3. Darkness plus Colorless deals 60, Poisons the opposing Active, and stops it from retreating during the opponent's next turn. Two Darkness plus Colorless deal 220 and bar this creature from attacking on its owner's next turn.")
    => creature(Fighting, 3).evolves("Paldean Wooper").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_condition(Opponent, COND_POISONED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 220, |b| {
            b.deal_active_damage(220)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "96" basic("N's Purrloin", Darkness, 70).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("After dealing 30, reveal the opposing hand. The attacking player selects one card to place beneath the opponent's deck.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
        b.deal_active_damage(30).with_revealed_opp_hand(|b| {
            b.pick_from_zone(
                Opponent,
                PickZone::Hand,
                CardFilter::Any,
                1,
                1,
                false,
                PickDest::ZoneOwnerDeckBottom,
                false,
            );
        });
    })?]);

    "97" basic("N's Zorua", Darkness, 70).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .draft_src("https://limitlesstcg.com/cards/JTG/97", "One Darkness pays for a 20-damage attack."),
        reprints [("ASC", "136"), ("SVP", "189")]
    => creature(Grass, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?]);

    "98" stage1("N's Zoroark ex", Darkness, 280).ex().traits(TRAIT_N)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Each copy can pay one hand card for two draws once per turn. The two-Darkness attack executes a printed attack of a friendly Benched N's creature with Zoroark as attacker. Reprints: https://limitlesstcg.com/cards/JTG/175 https://limitlesstcg.com/cards/JTG/185 https://limitlesstcg.com/cards/JTG/189 https://limitlesstcg.com/cards/ASC/137 https://limitlesstcg.com/cards/ASC/286."),
        reprints [("ASC", "137"), ("ASC", "286"), ("JTG", "175"), ("JTG", "185"), ("JTG", "189")]
    => creature(Grass, 2)
        .evolves("N's Zorua")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasHandDiscardable(1),
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                1,
                1,
                PickDest::ActorDiscard,
                false,
            );
            b.draw(Actor, 2);
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
            b.copy_bench_attack(BoardFilter::BenchWithTrait(TRAIT_N));
        })?]);

    "99" stage1("Pangoro", Darkness, 140).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness from Pancham, 140 HP, weak Grass, retreat 3. One Darkness deals 30 and locks one chosen attack on the opposing Active for the opponent's next turn. Two Darkness plus Colorless deal 160 and bar this creature from attacking on its owner's next turn.")
    => creature(Grass, 3).evolves("Pancham").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
            b.deal_active_damage(30).lock_chosen_opp_attack_slot();
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 160, |b| {
            b.deal_active_damage(160)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "100" stage1("Lokix", Darkness, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Nymble, 120 HP, weak Grass, retreat 1. One Darkness deals 60.")
    => creature(Grass, 1)
        .evolves("Nymble")
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 60)?]);

    "101" basic("Bombirdier", Darkness, 120)
        .cats(&[ActiveAttackDamage, EnergyRemoval, BenchSnipeDamage])
        .verified("Basic Darkness, 120 HP, weak Lightning, resist Fighting, retreat 1. One Colorless deals 20. Two Darkness plus Colorless discard every Energy attached to the attacker and deal 120 to one chosen opposing creature (Weakness and Resistance apply only to the Active; respects bench damage shields).")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Darkness, 2, 1), 0, |b| {
            b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bench_snipe_filtered(120, BoardFilter::Any, false, 1);
        })?,
    ]);

    "102" stage1("Escavalier", Metal, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Metal from Karrablast, 120 HP, weak Fire, resist Grass, retreat 2. One Colorless deals 20. Metal plus Colorless deals 120 and bars this creature from attacking on its owner's next turn.")
    => creature(Fire, 2).resist(Grass).evolves("Karrablast").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Metal, 1, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "103" basic("N's Klink", Metal, 60).traits(TRAIT_N)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Metal N's creature, 60 HP, weak Fire, resist Grass, retreat 1. One Colorless flips two coins and deals a single hit of 10 per heads.")
    => creature(Fire, 1).resist(Grass).attacks(vec![attack(cost_c(1), 0, |b| {
        damage_per_heads(b, 2, 10);
    })?]);

    "104" stage1("N's Klang", Metal, 90).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Metal N's creature from N's Klink, 90 HP, weak Fire, resist Grass, retreat 3. One Colorless deals 20 and Confuses the opposing Active. Metal plus Colorless deals 40.")
    => creature(Fire, 3).resist(Grass).evolves("N's Klink").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).apply_condition(Opponent, COND_CONFUSED);
        })?,
        plain_attack(EnergyCost::single(Metal, 1, 1), 40)?,
    ]);

    "105" stage2("N's Klinklang", Metal, 160).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 2 Metal N's creature from N's Klang, 160 HP, weak Fire, resist Grass, retreat 3. One Colorless deals 50. Two Metal plus Colorless flip three coins and deal a single hit of 120 per heads.")
    => creature(Fire, 3).resist(Grass).evolves("N's Klang").attacks(vec![
        plain_attack(cost_c(1), 50)?,
        attack(EnergyCost::single(Metal, 2, 1), 0, |b| {
            damage_per_heads(b, 3, 120);
        })?,
    ]);

    "106" basic("Galarian Stunfisk", Metal, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 100 HP, weak Fire, resist Grass, retreat 2. Two Colorless deal 40. Three Colorless deal 100 and deal 30 recoil damage to the attacker.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        plain_attack(cost_c(2), 40)?,
        attack(cost_c(3), 100, |b| {
            b.deal_active_damage(100).self_attack_damage(30);
        })?,
    ]);

    "107" basic("Magearna", Metal, 90).cats(&[ReactiveTrigger, ActiveAttackDamage, DrawCards])
        .verified("While this host is Active, each Energy card attached from its controller's hand heals the recipient by 90. One unit pays for 20 damage followed by a two-card draw.")
    => creature(Fire, 1)
        .resist(Grass)
        .trigger(trigger(
            TriggerKind::OnOwnerAttachEnergyFromHand,
            false,
            None,
            |b| {
                b.precondition(Condition::HostIsActive)
                    .slot_op(SlotTarget::TriggerSubject, SlotAction::Heal(90));
            },
        )?)
        .attacks(vec![attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 2);
        })?]);

    "108" stage2("Hop's Corviknight", Metal, 170).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, PlayRestrictionLock])
        .verified("Stage 2 Metal Hop's creature from Hop's Corvisquire, 170 HP, weak Lightning, resist Fighting, retreat 2. One Colorless deals 50 to the opposing Active and 50 to one chosen opposing Benched creature (no Weakness or Resistance on the Bench). Two Metal plus Colorless deal 150 and reduce attack damage taken by this creature by 60 during the opponent's next turn (after Weakness and Resistance).")
    => creature(Lightning, 2).resist(Fighting).evolves("Hop's Corvisquire").attacks(vec![
        attack(cost_c(1), 50, |b| {
            b.deal_active_damage(50)
                .bench_snipe_filtered(50, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(EnergyCost::single(Metal, 2, 1), 150, |b| {
            b.deal_active_damage(150)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(60), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "109" basic("Cufant", Metal, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 100 HP, weak Fire, resists Grass, retreat 3. Two Metal plus Colorless deal 80.")
    => creature(Fire, 3)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 2, 1), 80)?]);

    "110" stage1("Copperajah", Metal, 190).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Cufant, 190 HP, weak Fire, resists Grass, retreat 4. Two Metal plus Colorless deal 100. Two Metal plus two Colorless deal 160.")
    => creature(Fire, 4)
        .resist(Grass)
        .evolves("Cufant")
        .attacks(vec![
            plain_attack(EnergyCost::single(Metal, 2, 1), 100)?,
            plain_attack(EnergyCost::single(Metal, 2, 2), 160)?,
        ]);

    "111" basic("Hop's Zacian ex", Metal, 230).ex().traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic ex. The one-Colorless strike hits the defender for 30 and one opposing reserve for 30 without Weakness or Resistance. The three-Metal-plus-one strike hits for 240 and is unusable on the user's following turn."),
        reprints [("JTG", "176"), ("JTG", "186"), ("SVP", "193")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1)
                .deal_active_damage(30);
        })?,
        attack(EnergyCost::single(Metal, 3, 1), 240, |b| {
            b.deal_active_damage(240)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "112" basic("Bagon", Dragon, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness or Resistance, retreat 2. One Colorless deals 10. Fire plus Water deals 50 and deals 10 recoil damage to the attacker.")
    => no_weakness(2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(EnergyCost::dual(Fire, 1, Water, 1, 0), 50, |b| {
            b.deal_active_damage(50).self_attack_damage(10);
        })?,
    ]);

    "113" stage1("Shelgon", Dragon, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Dragon from Bagon, 100 HP, no Weakness or Resistance, retreat 2. Two Colorless deal 30 and cut incoming attack damage on the attacker by 30 after Weakness and Resistance during the opponent's next turn. Fire plus Water plus Colorless deal 80.")
    => no_weakness(2)
        .evolves("Bagon")
        .attacks(vec![
            attack(cost_c(2), 30, |b| {
                b.deal_active_damage(30)
                    .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
            })?,
            plain_attack(EnergyCost::dual(Fire, 1, Water, 1, 1), 80)?,
        ]);

    "114" stage2("Salamence ex", Dragon, 320).ex()
        .cats(&[BenchSnipeDamage, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Dragon ex from Shelgon (2 Prizes), 320 HP, no Weakness or Resistance, retreat 2. Fire plus two Colorless deal 50 to every opposing Benched creature without Weakness or Resistance (respects bench shields). Fire plus Water plus two Colorless deal 300 and discard 2 Energy units from the attacker. Equivalent printings: https://limitlesstcg.com/cards/JTG/177, https://limitlesstcg.com/cards/JTG/187."),
        reprints [("JTG", "177"), ("JTG", "187")]
    => no_weakness(2)
        .evolves("Shelgon")
        .attacks(vec![
            attack(EnergyCost::single(Fire, 1, 2), 0, |b| {
                b.targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: BoardFilter::BenchOnly,
                    picks: 0,
                    distinct: false,
                    all_matching: true,
                    per_slot_coin: false,
                    base: 50,
                    per_unit: 0,
                    scale: DamageScale::None,
                    kind: HitKind::Damage {
                        apply_wr: false,
                        ignore_effects: false,
                    },
                });
            })?,
            attack(EnergyCost::dual(Fire, 1, Water, 1, 2), 300, |b| {
                b.deal_active_damage(300).discard_host_energy_by_units(2);
            })?,
        ]);

    "115" basic("Druddigon", Dragon, 120).cats(&[ActiveAttackDamage, DiscardRecovery])
        .verified("Basic Dragon, 120 HP, no Weakness or Resistance, retreat 2. One Colorless deals 20 and attaches a Basic Fire Energy card from the discard pile to one of the actor's Dragon creatures (skipped if none available). Fire plus Water plus Colorless deal 120.")
    => no_weakness(2).attacks(vec![
        attack(cost_c(1), 20, |b| {
            let fire = CardFilter::BasicEnergyOfElement(Fire);
            let dragon = BoardFilter::HasElement(Dragon);
            b.deal_active_damage(20).when(discarded(fire, 1), |b| {
                b.when(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: dragon,
                    },
                    |b| {
                        pick(
                            b,
                            Discard,
                            fire,
                            1,
                            1,
                            PickDest::AttachToMatchingActorSlots(dragon),
                            false,
                        );
                    },
                );
            });
        })?,
        plain_attack(EnergyCost::dual(Fire, 1, Water, 1, 1), 120)?,
    ]);

    "116" basic("N's Reshiram", Dragon, 130).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .verified("The first attack converts each damage counter on the attacker into 20 base damage. The second hits for a fixed 170."),
        reprints [("ASC", "154"), ("JTG", "167")]
    => no_weakness(2).attacks(vec![
        attack(EnergyCost::dual(Fire, 1, Lightning, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::HostDamageCounters, false);
        })?,
        plain_attack(EnergyCost::dual(Fire, 2, Lightning, 1, 1), 170)?,
    ]);

    "117" basic("Hop's Snorlax", Colorless, 150).traits(TRAIT_HOP)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Continuous ability: the owner's Hop's attackers add 30 against the opposing Active before Weakness and Resistance, and extra copies add nothing more. Three Colorless hits for 140 with 80 recoil."),
        reprints [("SVP", "184")]
    => creature(Fighting, 4)
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasTrait(TRAIT_HOP),
            amount: HOP_BOOST,
            non_stacking: true,
            both_players: false,
        })
        .attacks(vec![attack(cost_c(3), 140, |b| {
            b.deal_active_damage(140).self_attack_damage(80);
        })?]);

    "118" basic("Sentret", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "119" stage1("Furret", Colorless, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Sentret, 120 HP, weak Fighting, retreat 1. One Colorless deals 40. Two Colorless deal 70. Equivalent printing: https://limitlesstcg.com/cards/JTG/168."),
        reprints [("JTG", "168")]
    => creature(Fighting, 1)
        .evolves("Sentret")
        .attacks(vec![
            plain_attack(cost_c(1), 40)?,
            plain_attack(cost_c(2), 70)?,
        ]);

    "120" basic("Dunsparce", Colorless, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .draft("Self-switch attack and vanilla attack")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.switch_active(Actor);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "121" stage1("Dudunsparce ex", Colorless, 270).ex().cats(&[ActiveAttackDamage])
        .draft("First attack counts opposing ex in play; second bypasses defensive effects."),
        reprints [("JTG", "178")]
    => creature(Fighting, 3).evolves("Dunsparce").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardCount(Opponent, BoardFilter::RuleBox),
                false,
            );
        })?,
        attack(cost_c(3), 150, |b| {
            b.deal_scaled_damage(150, 0, DamageScale::None, true);
        })?,
    ]);

    "122" basic("Kecleon", Colorless, 80).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless, 80 HP, weak Fighting, retreat 1. Three Colorless deal 80 and flip a coin; on heads, prevent attack damage and effects on the attacker during the opponent's next turn.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(3), 80, |b| {
        b.deal_active_damage(80).on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "123" basic("Tropius", Colorless, 110).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Colorless, 110 HP, weak Lightning, resists Fighting, retreat 1. One Colorless discards 1 card from hand and, if so, draws 3 cards (no-op with an empty hand). Two Colorless deal 50.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::HandNonEmpty(Actor), |b| {
                    pick(b, Hand, CardFilter::Any, 1, 1, PickDest::ActorDiscard, false);
                    b.draw(Actor, 3);
                });
            })?,
            plain_attack(cost_c(2), 50)?,
        ]);

    "124" basic("Audino", Colorless, 110).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Colorless, 110 HP, weak Fighting, retreat 1. One Colorless returns a Supporter card from the discard pile to hand (no-op if none). Three Colorless deal 70.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(discarded(CardFilter::Supporter, 1), |b| {
                pick(
                    b,
                    Discard,
                    CardFilter::Supporter,
                    1,
                    1,
                    PickDest::ActorHand,
                    true,
                );
            });
        })?,
        plain_attack(cost_c(3), 70)?,
    ]);

    "125" basic("Minccino", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Distinct from CRI/72. One Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "126" stage1("Cinccino", Colorless, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Minccino, 100 HP, weak Fighting, retreat 1. One Colorless deals 50.")
    => creature(Fighting, 1)
        .evolves("Minccino")
        .attacks(vec![plain_attack(cost_c(1), 50)?]);

    "127" basic("Noibat", Colorless, 60).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Colorless, 60 HP, weak Lightning, resists Fighting, retreat 1. One Colorless deals 10 and draws 1 card. Equivalent printing: https://limitlesstcg.com/cards/JTG/169."),
        reprints [("JTG", "169")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 10, |b| {
            b.deal_active_damage(10).draw(Actor, 1);
        })?]);

    "128" stage1("Noivern", Colorless, 110)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Colorless from Noibat, 110 HP, weak Lightning, resists Fighting, free retreat. Continuous ability waives the printed Energy cost of its attack slot 0 while both players hold equal hand sizes. Three Colorless deal 110 and Confuse the opposing Active.")
    => creature(Lightning, 0)
        .resist(Fighting)
        .evolves("Noibat")
        .gated_passive(
            Some(Condition::HandSizesEqual),
            PassiveEffect::AttackCostOverride {
                attack_slot: 0,
                cost: EnergyCost::FREE,
            },
        )
        .attacks(vec![attack(cost_c(3), 110, |b| {
            b.deal_active_damage(110)
                .apply_condition(Opponent, COND_CONFUSED);
        })?]);

    "130" basic("Drampa", Colorless, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 120 HP, weak Fighting, retreat 2. One Colorless deals 30. Two Colorless deal 50.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(1), 30)?,
        plain_attack(cost_c(2), 50)?,
    ]);

    "131" basic("Skwovet", Colorless, 60).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless draws 1 card. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "132" stage1("Greedent", Colorless, 120).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Stage 1 Colorless from Skwovet, 120 HP, weak Fighting, retreat 2. Two Colorless deal 60 and draw 2 cards.")
    => creature(Fighting, 2)
        .evolves("Skwovet")
        .attacks(vec![attack(cost_c(2), 60, |b| {
            b.deal_active_damage(60).draw(Actor, 2);
        })?]);

    "133" basic("Hop's Rookidee", Colorless, 60).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless Hop's creature, 60 HP, weak Lightning, resists Fighting, retreat 1. One Colorless reduces damage from attacks used by the Defending creature by 20 before Weakness and Resistance during the opponent's next turn. Two Colorless deal 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.apply_host_lock(
                    HostLockKind::OppOutgoingDamagePenalty(20),
                    DURING_OPP_NEXT_TURN,
                );
            })?,
            plain_attack(cost_c(2), 20)?,
        ]);

    "134" stage1("Hop's Corvisquire", Colorless, 90).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless Hop's creature from Hop's Rookidee, 90 HP, weak Lightning, resists Fighting, retreat 1. One Colorless deals 30. Three Colorless deal 80.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Hop's Rookidee")
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            plain_attack(cost_c(3), 80)?,
        ]);

    "135" basic("Hop's Wooloo", Colorless, 70).traits(TRAIT_HOP).cats(&[ActiveAttackDamage])
        .verified("Smash Kick costs three Colorless and hits the defender for 50."),
        reprints [("JTG", "170")]
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(3), 50)?]);

    "136" stage1("Hop's Dubwool", Colorless, 120).traits(TRAIT_HOP)
        .cats(&[ReactiveTrigger, SwitchActive, ActiveAttackDamage])
        .verified("Defiant Horn lets the evolving player promote an opposing reserve when evolving from hand. Headbutt hits for 80.")
    => creature(Fighting, 2)
        .evolves("Hop's Wooloo")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .switch_active(Opponent);
        })?)
        .attacks(vec![plain_attack(cost_c(3), 80)?]);

    "137" basic("Cramorant", Colorless, 110).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 110 HP, weak Lightning, resists Fighting, retreat 1. Two Colorless flip a coin until tails and deal 50 damage per heads.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(2), 0, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(0, 50, DamageScale::LastCount, false);
        })?]);

    "138" basic("Hop's Cramorant", Colorless, 110).traits(TRAIT_HOP).cats(&[ActiveAttackDamage])
        .verified("Fickle Spitting deals 120 damage only when the opponent has three or four prizes left."),
        reprints [("ASC", "177")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 120, |b| {
            let hit = b.declare_label();
            b.jump_if_to(Condition::OppPrizesEqual(3), hit)
                .jump_if_to(Condition::OppPrizesEqual(4), hit)
                .halt()
                .bind_label(hit)
                .deal_active_damage(120);
        })?]);

    "139" basic("Lechonk", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "140" stage1("Oinkologne", Colorless, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Stage 1 Colorless from Lechonk, 120 HP, weak Fighting, retreat 2. Two Colorless deal 50 and flip a coin; heads prevents the defending creature from attacking during the opponent's next turn. Three Colorless deal 120.")
    => creature(Fighting, 2).evolves("Lechonk").attacks(vec![
        attack(cost_c(2), 50, |b| {
            b.deal_active_damage(50).on_heads(|b| {
                b.apply_slot_lock(
                    SlotTarget::OppActive,
                    HostLockKind::CantAttack,
                    DURING_OPP_NEXT_TURN,
                );
            });
        })?,
        plain_attack(cost_c(3), 120)?,
    ]);

    "141" basic("Squawkabilly", Colorless, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Lightning, resist Fighting (-30), retreat 1. One Colorless draws 2 cards. Two Colorless deal 40.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(cost_c(2), 40)?,
    ]);

    "142" supporter("Billy & O'Nare").cats(&[DrawCards])
        .verified("Supporter: draw 2 cards; if the actor then has 10 or more cards in hand, draw 2 more cards. Unplayable with an empty deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .draw(Actor, 2)
            .when(
                Condition::HandSize {
                    seat: Actor,
                    cmp: Comparison::Gt,
                    n: 9,
                },
                |b| {
                    b.draw(Actor, 2);
                },
            );
    })?;

    "143" supporter("Black Belt's Training").cats(&[ContinuousStatModifier])
        .verified("For the rest of this turn the user's attacks deal 40 extra damage to an opposing Active ex (V creatures excluded), added before Weakness/Resistance."),
        reprints [("ASC", "255"), ("JTG", "144"), ("JTG", "145"), ("PRE", "96"), ("PRE", "97"), ("PRE", "98"), ("PRE", "99"), ("SVP", "219"), ("SVP", "220")]
    => trainer(|b| {
        b.add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 40);
    })?;

    "146" supporter("Brock's Scouting").cats(&[DeckSearchAndShuffle])
        .draft_src("https://limitlesstcg.com/cards/JTG/146", "The deck search retrieves up to two Basics or a single Evolution. Show successful picks before shuffling."),
        reprints [("JTG", "179")]
    => trainer(|b| {
        let basics = b.declare_label();
        let evolution = b.declare_label();
        let shuffle = b.declare_label();
        b.precondition(Condition::DeckNonEmpty(Actor))
            .choose_mode_to(&[basics, evolution])
            .bind_label(basics);
        pick(b, Deck, BASIC, 0, 2, ActorHand, true);
        b.jump_to(shuffle).bind_label(evolution);
        pick(
            b,
            Deck,
            CardFilter::EvolutionCreature,
            0,
            1,
            ActorHand,
            true,
        );
        b.bind_label(shuffle).shuffle_deck(Actor);
    })?;

    "147" item("Hop's Bag").cats(&[DeckSearchAndShuffle])
        .verified("Item: bench zero to two Basic Hop's creatures found in the deck, then shuffle.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreatureWithTrait(TRAIT_HOP),
            0,
            2,
            PickDest::ActorBench,
            false,
        );
        b.shuffle_deck(Actor);
    })?;

    "148" tool("Hop's Choice Band").cats(&[ContinuousStatModifier])
        .verified("Tool: a Hop's host pays one fewer Colorless for its attacks and adds 30 against the opposing Active before Weakness and Resistance.")
    => passive(PassiveEffect::HostAttackModifiersForTrait {
        trait_mask: TRAIT_HOP,
        colorless: 1,
        damage: HOP_BOOST,
    });

    "149" supporter("Iris's Fighting Spirit").cats(&[DrawCards])
        .verified("Supporter: must discard 1 other card from hand to use, then draw until the hand holds 6 cards. Unplayable with an empty deck, no other card to discard, or when the discard would still leave 6 or more cards in hand. Equivalent printing: https://limitlesstcg.com/cards/JTG/180."),
        reprints [("JTG", "180")]
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
            Condition::HandSizeBelow(7),
        ]);
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            1,
            1,
            PickDest::ActorDiscard,
            false,
        );
        b.draw_until_hand_size(6);
    })?;

    "150" stadium("Levincia").cats(&[DiscardRecovery])
        .verified("The turn player can activate the Stadium once to recover one or two discarded Basic Lightning cards into hand."),
        reprints [("DRI", "244")]
    => stadium_draft(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: BASIC_LIGHTNING,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            BASIC_LIGHTNING,
            1,
            2,
            PickDest::ActorHand,
            true,
        );
    })?;

    "151" tool("Lillie's Pearl").cats(&[ContinuousStatModifier])
        .verified("Reduce the opponent's Prize award by one when their attack damage KOs the attached creature and it bears Lillie's affiliation.")
    => passive(PassiveEffect::ReducePrizeTakenByOneForTrait {
        trait_mask: TRAIT_LILLIE,
    });

    "152" stadium("N's Castle").cats(&[ContinuousStatModifier])
        .draft_src("https://limitlesstcg.com/cards/JTG/152", "A creature bearing the N affiliation retreats freely on either side.")
    => passive(PassiveEffect::ZeroRetreatForBoardFilter {
        filter: BoardFilter::HasTrait(TRAIT_N),
        both_players: true,
    });

    "153" item("N's PP Up").cats(&[DiscardRecovery])
        .verified("Move one Basic Energy from your discard pile to a Pokémon with the N trait on your Bench. Equivalent printings: https://limitlesstcg.com/cards/ASC/195 and https://limitlesstcg.com/cards/ASC/262."),
        reprints [("ASC", "195"), ("ASC", "262")]
    => trainer(|b| {
        let bench = BoardFilter::BenchWithTrait(TRAIT_N);
        b.preconditions([
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
            Condition::HasBoardMatching {
                seat: Actor,
                filter: bench,
            },
        ]);
        pick(
            b,
            PickZone::Discard,
            CardFilter::BasicEnergy,
            1,
            1,
            PickDest::AttachToMatchingActorSlots(bench),
            false,
        );
    })?;

    "154" stadium("Postwick").cats(&[ContinuousStatModifier])
        .verified("Stadium: every Hop's attacker on either side adds 30 against the opposing Active before Weakness and Resistance.")
    => passive(PassiveEffect::DamageBoostForBoardFilter {
        filter: BoardFilter::HasTrait(TRAIT_HOP),
        amount: HOP_BOOST,
        non_stacking: false,
        both_players: true,
    });

    "155" supporter("Professor's Research").cats(&[DrawCards])
        .verified("Supporter: discard the entire remaining hand and draw 7 cards. Unplayable only when both the deck is empty and no other card is in hand.")
    => trainer(|b| {
        b.any_preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
        ])
        .discard_hand_down_to(Actor, 0)
        .draw(Actor, 7);
    })?;

    "156" item("Redeemable Ticket")
        .verified("Randomize the remaining prizes as a group below the deck, then rebuild the same number of face-down prizes from the top.")
    => trainer(|b| {
        b.replace_prizes_from_deck();
    })?;

    "157" supporter("Ruffian").cats(&[EnergyRemoval])
        .verified("Pick one opposing creature carrying a Tool or a Special Energy; discard one Tool and one Special Energy from that same creature, as much as it has (both must come from one creature)."),
        reprints [("JTG", "181")]
    => predicate_draft(ruffian);

    "158" item("Super Potion").cats(&[EnergyRemoval])
        .verified("Item: pick 1 damaged friendly creature, heal up to 60 damage from it, then discard 1 Energy attached to it if any. Unplayable when no friendly creature has damage.")
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::Damaged,
        })
        .choose_board_slot(Actor, BoardFilter::Damaged)
        .slot_op(SlotTarget::Selected, SlotAction::Heal(60))
        .slot_op(
            SlotTarget::Selected,
            SlotAction::DiscardEnergy {
                special_only: false,
            },
        );
    })?;

    "159" special_energy("Spiky Energy").cats(&[ReactiveTrigger, PlaceDamageCounters])
        .draft("Special Energy, provides [C]; when its Active host is damaged by an opposing attack (even if knocked out), 2 counters on the attacker"),
        reprints [("JTG", "190")]
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.place_counters_on_seat_active(RelSeat::Opponent, 2);
        },
    )?);
}
const HOP_BOOST: u16 = 30;

fn ruffian(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let tool = BoardFilter::HasTool;
    let special = BoardFilter::HasAttachedEnergy { special_only: true };
    // Partition the eligible creatures (Tool, or Special Energy without a Tool) so each
    // target is reachable through exactly one mode.
    let special_without_tool = slot_pred(
        preds,
        SlotPred {
            has_tool: Some(false),
            has_special_energy: Some(true),
            ..SlotPred::default()
        },
    )?;
    d.trainer = Some(checked(preds, |b| {
        b.any_preconditions([opp_has(tool), opp_has(special)]);
        let (with_tool, without_tool, chosen) =
            (b.declare_label(), b.declare_label(), b.declare_label());
        b.choose_mode_to_when(&[
            (Some(opp_has(tool)), with_tool),
            (Some(opp_has(special_without_tool)), without_tool),
        ]);
        b.bind_label(with_tool);
        b.choose_board_slot(Opponent, tool).jump_to(chosen);
        b.bind_label(without_tool);
        b.choose_board_slot(Opponent, special_without_tool);
        b.bind_label(chosen);
        b.slot_op(SlotTarget::Selected, SlotAction::DiscardTool)
            .slot_op(
                SlotTarget::Selected,
                SlotAction::DiscardEnergy { special_only: true },
            );
    })?);
    Ok(d)
}

// Helper functions for JTG slice 1-22.
// Requires:
