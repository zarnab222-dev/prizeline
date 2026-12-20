//! `30C`: canonical printings, reprint aliases, and card authoring.
use super::shared::*;
use crate::author::{AttackDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
    CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat,
    TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder};

define_set! {
    "30C";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
        let dark2 = EnergyCost::single(Darkness, 2, 0);
    }

    "1" basic("Exeggcute", Grass, 60).cats(&[ApplySpecialCondition])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless puts the opposing Active to sleep.")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.apply_condition(Opponent, COND_ASLEEP);
    })?]);

    "2" stage1("Alolan Exeggutor", Grass, 150).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Grass from Exeggcute, 150 HP, weak Fire, retreat 4. Ability adds 250 max HP while this creature has at least 6 Grass Energy units attached. Grass plus three Colorless deal 150 and heal 50 from itself. Equivalent printing: https://limitlesstcg.com/cards/30C/129."),
        reprints [("30C", "129")]
    => creature(Fire, 4)
        .evolves("Exeggcute")
        .gated_passive(
            Some(Condition::HostEnergyUnitsAtLeast {
                element: Some(Grass),
                min: 6,
            }),
            PassiveEffect::MaxHpBonus { amount: 250 },
        )
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 3), 150, |b| {
            b.deal_active_damage(150).heal_active(50);
        })?]);

    "3" basic("Volbeat", Grass, 80).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 1. One Grass forces a chosen opposing Benched creature into the Active slot. Three Colorless deal 90.")
    => creature(Fire, 1).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent);
            });
        })?,
        plain_attack(cost_c(3), 90)?,
    ]);

    "5" basic("Tropius", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 120 HP, weak Fire, retreat 2. Grass plus Colorless deals 30, or 120 if an opposing attack's damage Knocked Out any friendly creature during the opponent's last turn. Grass plus two Colorless deal 90.")
    => creature(Fire, 2).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 30, |b| {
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
        plain_attack(EnergyCost::single(Grass, 1, 2), 90)?,
    ]);

    "6" basic("Cherubi", Grass, 40).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. One Colorless flips a coin; heads shields this creature from opposing attack damage and effects during the opponent's next turn. One Grass deals 10.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
    ]);

    "7" stage1("Cherrim", Grass, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Grass from Cherubi, 80 HP, weak Fire, retreat 1. One Colorless searches the deck for up to 2 Basic Energy cards, attaches them to friendly creatures in any distribution, and shuffles (no-op on empty deck). Grass plus Colorless deals 50.")
    => creature(Fire, 1).evolves("Cherubi").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::BasicEnergy,
                    0,
                    2,
                    PickDest::AttachToChosenActorSlots,
                    false,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 50)?,
    ]);

    "8" stage2("Vivillon", Grass, 120).cats(&[CoinFlipChance, DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Grass from Spewpa, 120 HP, weak Fire, retreat 1. Once-per-turn Ability per copy: flip a coin; heads searches the deck for 1 creature, reveals it into hand, and shuffles. Grass plus Colorless deals 60 and Poisons the opposing Active. Distinct from POR 9.")
    => creature(Fire, 1)
        .evolves("Spewpa")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .on_heads(|b| {
                    pick(b, Deck, CardFilter::AnyCreature, 0, 1, PickDest::ActorHand, true);
                    b.shuffle_deck(Actor);
                });
        })?)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_condition(Opponent, COND_POISONED);
        })?]);

    "9" basic("Vulpix", Fire, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire flips a coin; heads deals 30 and tails deals nothing.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "10" stage1("Ninetales", Fire, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Vulpix, 110 HP, weak Water, retreat 1. One Fire deals 60.")
    => creature(Water, 1)
        .evolves("Vulpix")
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 60)?]);

    "11" basic("Moltres", Fire, 120).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 120 HP, weak Water, retreat 1. Once-per-turn Ability per copy: when Articuno and Zapdos are both on the owner's board, attach 1 Basic Fire Energy from hand to this creature. Two Fire plus Colorless deal 130 and discard 2 Energy units from itself. Distinct from PFL 14. Equivalent printing: https://limitlesstcg.com/cards/30C/130."),
        reprints [("30C", "130")]
    => creature(Water, 1)
        .ability(ability(None, false, |b| {
            let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Articuno")),
                },
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Zapdos")),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Hand,
                    filter: basic_fire,
                    min: 1,
                },
            ]);
            pick(b, Hand, basic_fire, 1, 1, PickDest::AttachToHost, false);
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 130, |b| {
            b.deal_active_damage(130).discard_host_energy_by_units(2);
        })?]);

    "12" basic("Ho-Oh", Fire, 130).cats(&[EnergyRemoval, ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. Two Fire discard all Energy attached to this creature, then heal all damage from 1 damaged friendly Benched creature. Three Fire deal 100.")
    => CardDraft {
        with_predicates: Some(c30_12_ho_oh_attacks),
        ..creature(Water, 2)
    };

    "13" basic("Victini", Fire, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 1. One Colorless searches the deck for up to 2 Basic creatures onto the Bench and shuffles (no-op on empty deck or full Bench). Fire plus Colorless deals 50. Distinct from SSP 21.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 50)?,
    ]);

    "14" basic("Reshiram", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. Fire plus Colorless deals 50. Fire plus two Colorless deal 80, or 160 when Lightning Energy is attached to itself.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 1), 50)?,
        attack(EnergyCost::single(Fire, 1, 2), 80, |b| {
            b.if_else(
                Condition::HostHasEnergy(Lightning),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ]);

    "16" basic("Slowpoke", Water, 80).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. One Colorless flips a coin; heads shields this creature from opposing attack damage and effects during the opponent's next turn. Water plus Colorless deals 20. Distinct from SCR 57.")
    => creature(Lightning, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
            });
        })?,
        plain_attack(EnergyCost::single(Water, 1, 1), 20)?,
    ]);

    "17" basic("Lapras", Water, 130).cats(&[DeckSearchAndShuffle, ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Water, 130 HP, weak Metal, retreat 2. One Colorless searches the deck for 1 Supporter, reveals it into hand, and shuffles (no-op on empty deck). Water plus two Colorless deal 80 and flip a coin; heads Paralyzes the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/30C/131."),
        reprints [("30C", "131")]
    => creature(Metal, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Supporter, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Water, 1, 2), 80, |b| {
            b.deal_active_damage(80).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
    ]);

    "18" basic("Articuno", Water, 120).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Water, 120 HP, weak Metal, retreat 1. Once-per-turn Ability per copy: when Moltres and Zapdos are both on the owner's board, attach 1 Basic Water Energy from hand to this creature. Two Water plus Colorless deal 30 to every opposing creature, applying Weakness and Resistance only to the Active. Equivalent printing: https://limitlesstcg.com/cards/30C/132."),
        reprints [("30C", "132")]
    => creature(Metal, 1)
        .ability(ability(None, false, |b| {
            let basic_water = CardFilter::BasicEnergyOfElement(Water);
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Moltres")),
                },
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Zapdos")),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Hand,
                    filter: basic_water,
                    min: 1,
                },
            ]);
            pick(b, Hand, basic_water, 1, 1, PickDest::AttachToHost, false);
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 2, 1), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: true,
                per_slot_coin: false,
                base: 30,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            });
        })?]);

    "19" basic("Kyogre", Water, 140).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 140 HP, weak Lightning, retreat 4. Four Colorless deal 60 plus 30 per Water Energy unit attached to itself. Distinct from MEG 34.")
    => creature(Lightning, 4).attacks(vec![attack(cost_c(4), 60, |b| {
        b.deal_scaled_damage(60, 30, DamageScale::HostEnergyOfElement(Some(Water)), false);
    })?]);

    "20" basic("Palkia", Water, 130).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Water, 130 HP, weak Lightning, retreat 2. Two Water plus Colorless deal 100, then switch this creature with 1 friendly Benched creature; if that swap happens, the opponent switches out their Active with a Benched creature of their choice.")
    => creature(Lightning, 2).attacks(vec![attack(EnergyCost::single(Water, 2, 1), 100, |b| {
        b.deal_active_damage(100)
            .switch_active_filtered(Actor, Actor, BoardFilter::BenchOnly)
            .when(Condition::LastCountPositive, |b| {
                b.switch_active_filtered(Opponent, Opponent, BoardFilter::BenchOnly);
            });
    })?]);

    "23" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. Lightning plus Colorless deals 20 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Lightning, 1, 1), 20, |b| {
        b.deal_active_damage(20).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "24" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. Lightning plus two Colorless deals 80 and inflicts 30 recoil damage on the attacker (no W/R).")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Lightning, 1, 2), 80, |b| {
        b.deal_active_damage(80).self_attack_damage(30);
    })?]);

    "25" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Lightning plus Colorless deals 20 to the opposing Active and 20 to one opposing Benched creature (no W/R on the Bench).")
    => creature(Fighting, 2).attacks(vec![attack(EnergyCost::single(Lightning, 1, 1), 20, |b| {
        b.deal_active_damage(20)
            .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
    })?]);

    "27" basic("Pikachu", Lightning, 80)
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 3. One Colorless removes 30 damage from the attacker.")
    => creature(Fighting, 3).attacks(vec![attack(cost_c(1), 0, |b| {
        b.heal_active(30);
    })?]);

    "29" basic("Pikachu", Lightning, 60).cats(&[DeckSearchAndShuffle])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to one creature, reveals it, puts it into hand, and shuffles (no-op if deck is empty).")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            pick(b, Deck, CardFilter::AnyCreature, 0, 1, PickDest::ActorHand, true);
            b.shuffle_deck(Actor);
        });
    })?]);

    "30" basic("Pikachu", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Lightning deals 30.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 0), 30)?]);

    "31" basic("Pikachu", Lightning, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 50 HP, weak Fighting, free retreat. One Colorless deals 10.")
    => creature(Fighting, 0).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "32" basic("Pikachu", Lightning, 50).cats(&[SwitchActive])
        .verified("Basic Lightning, 50 HP, weak Fighting, retreat 1. One Colorless swaps the attacker with one of its owner's Benched creatures when a Bench exists.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::HasBenchCreature(Actor), |b| {
            b.switch_active(Actor);
        });
    })?]);

    "33" basic("Pikachu", Lightning, 60)
        .cats(&[PreventBenchAttackDamage, PreventBenchCounters, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. While Benched, its passive shields only itself from damage and effects of opposing attacks. One Lightning deals 10.")
    => creature(Fighting, 1)
        .passive(PassiveEffect::PreventBenchDamageAndEffectsToSelf)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?]);

    "34" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Three Lightning deal 40 per friendly Pikachu and Pikachu ex in play, counting the attacker.")
    => creature(Fighting, 2).attacks(vec![attack(EnergyCost::single(Lightning, 3, 0), 0, |b| {
        let pikas = c30_34_pikachu_filter(crate::worlds_2026::card_def_id);
        b.deal_scaled_damage(0, 40, DamageScale::BoardCount(Actor, pikas), false);
    })?]);

    "35" basic("Pikachu", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. Two Colorless deal 30.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "36" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Lightning plus Colorless deals 40 and inflicts 10 recoil damage on the attacker (no W/R).")
    => creature(Fighting, 2).attacks(vec![attack(EnergyCost::single(Lightning, 1, 1), 40, |b| {
        b.deal_active_damage(40).self_attack_damage(10);
    })?]);

    "37" basic("Pikachu", Lightning, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to one Energy card, reveals it, adds it to hand, and shuffles (no-op if deck is empty). Lightning plus Colorless deals 30.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::AnyEnergy, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?,
    ]);

    "38" basic("Pikachu", Lightning, 60).cats(&[BenchSnipeDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Lightning deals 20 to any one opposing creature (no W/R on the Bench; W/R applies to Active).")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
        b.bench_snipe_damage(20);
    })?]);

    "39" basic("Pikachu", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless flips coins until tails and deals 20 per heads.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(0, 20, DamageScale::LastCount, false);
    })?]);

    "41" basic("Pikachu", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless deals 10. Lightning plus two Colorless deal 40.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 2), 40)?,
    ]);

    "43" basic("Pikachu", Lightning, 70).cats(&[ApplySpecialCondition, DrawCards])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Two Colorless put the attacker to Sleep and draw until its owner holds six cards.")
    => creature(Fighting, 2).attacks(vec![attack(cost_c(2), 0, |b| {
        b.apply_condition(Actor, COND_ASLEEP)
            .draw_until_hand_size(6);
    })?]);

    "44" basic("Pikachu", Lightning, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless deals 10 and flips a coin; heads shields the attacker from damage and effects of opposing attacks during the opponent's next turn.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "45" basic("Pikachu", Lightning, 60).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless draws a card. Lightning plus Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 20)?,
    ]);

    "46" basic("Pikachu", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless clears all Special Conditions from this creature. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.clear_host_conditions();
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "47" basic("Pikachu", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless deals 10, or 30 on a heads coin flip (single hit before Weakness/Resistance).")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        flip_damage(b, 30, 10);
    })?]);

    "48" basic("Pikachu", Lightning, 70).cats(&[DiscardRecovery])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless recovers up to 2 Basic Energy cards from the owner's public discard pile into hand.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(discarded(CardFilter::BasicEnergy, 1), |b| {
            pick(
                b,
                Discard,
                CardFilter::BasicEnergy,
                0,
                2,
                PickDest::ActorHand,
                true,
            );
        });
    })?]);

    "49" basic("Pikachu", Lightning, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 3. Lightning plus two Colorless deal 20, or 100 when the opposing Active is a Pokémon ex (every registered Rule Box creature is an ex).")
    => creature(Fighting, 3).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 2),
        20,
        |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(100);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        },
    )?]);

    "50" basic("Pikachu", Lightning, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 3. Two Lightning plus two Colorless deal 100.")
    => creature(Fighting, 3).attacks(vec![plain_attack(
        EnergyCost::single(Lightning, 2, 2),
        100,
    )?]);

    "51" basic("Pikachu", Lightning, 70).cats(&[EnergyRemoval, BenchSnipeDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Three Lightning discard every Energy card attached to this creature that provides Lightning, then deal 90 attack damage to one chosen opposing creature (Weakness/Resistance apply only on the Active slot; Bench damage shields apply).")
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::single(Lightning, 3, 0),
        0,
        |b| {
            b.move_host_energy(
                0,
                ANY_AMOUNT,
                CardFilter::EnergyProviding(Lightning),
                false,
                false,
            )
            .bench_snipe_damage(90);
        },
    )?]);

    "52" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Lightning deals 10 plus 10 for each damage counter on the attacker.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            b.deal_scaled_damage(10, 10, DamageScale::HostDamageCounters, false);
        },
    )?]);

    "53" basic("Pikachu ex", Lightning, 190).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning ex (two Prizes), 190 HP, weak Fighting, retreat 1. One Colorless searches the deck for any number of Basic creatures onto open Bench slots and shuffles (does nothing on an empty deck or full Bench). Two Lightning plus Colorless deal 200 and discard all Energy attached to the attacker. Equivalent printing: https://limitlesstcg.com/cards/30C/149."),
        reprints [("30C", "149")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, ANY_AMOUNT, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 200, |b| {
            b.deal_active_damage(200).move_host_energy(
                0,
                ANY_AMOUNT,
                CardFilter::AnyEnergy,
                false,
                false,
            );
        })?,
    ]);

    "54" basic("Pikachu ex", Lightning, 190).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Lightning ex (two Prizes), 190 HP, weak Fighting, retreat 1. One Lightning attaches any number of Basic Energy cards from hand to any friendly creatures in any split (optional; empty or declined hand choice finishes immediately). Two Lightning plus Colorless deal 200 and 30 recoil to the attacker. Equivalent printing: https://limitlesstcg.com/cards/30C/150."),
        reprints [("30C", "150")]
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            pick(
                b,
                Hand,
                CardFilter::BasicEnergy,
                0,
                ANY_AMOUNT,
                PickDest::AttachToChosenActorSlots,
                false,
            );
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 200, |b| {
            b.deal_active_damage(200).self_attack_damage(30);
        })?,
    ]);

    "55" basic("Zapdos", Lightning, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. Once per turn per copy, while its owner has both Moltres and Articuno in play, attach one Basic Lightning Energy card from hand to this creature. Three Lightning plus Colorless deal 210 and 60 recoil to the attacker. Equivalent printing: https://limitlesstcg.com/cards/30C/133."),
        reprints [("30C", "133")]
    => creature(Fighting, 1)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Moltres")),
                },
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Articuno")),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Hand,
                    filter: BASIC_LIGHTNING,
                    min: 1,
                },
            ]);
            pick(b, Hand, BASIC_LIGHTNING, 1, 1, PickDest::AttachToHost, false);
        })?)
        .attacks(vec![attack(EnergyCost::single(Lightning, 3, 1), 210, |b| {
            b.deal_active_damage(210).self_attack_damage(60);
        })?]);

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

    "57" basic("Zeraora", Lightning, 110)
        .cats(&[ActiveAttackDamage, DrawCards, BenchSnipeDamage])
        .verified("Basic Lightning, 110 HP, weak Fighting, retreat 1. One Colorless deals 20 and draws a card. Lightning plus Colorless deals 50 to the opposing Active and 20 to one chosen opposing Benched creature (no Weakness/Resistance on the Bench; Bench shields apply).")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 1);
        })?,
        attack(EnergyCost::single(Lightning, 1, 1), 50, |b| {
            b.deal_active_damage(50).bench_snipe_filtered(
                20,
                BoardFilter::BenchOnly,
                false,
                1,
            );
        })?,
    ]);

    "58" basic("Toxel", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "59" stage1("Toxtricity", Lightning, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Toxel, 130 HP, weak Fighting, retreat 2. Lightning plus Colorless deals 80.")
    => creature(Fighting, 2)
        .evolves("Toxel")
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 80)?]);

    "60" stage1("Toxtricity", Lightning, 140).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Lightning evolving from Toxel, 140 HP, weak Fighting, retreat 2. One Lightning deals 40. Lightning plus two Colorless deal 150 and prevent this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/30C/134."),
        reprints [("30C", "134")]
    => creature(Fighting, 2)
        .evolves("Toxel")
        .attacks(vec![
            plain_attack(EnergyCost::single(Lightning, 1, 0), 40)?,
            attack(EnergyCost::single(Lightning, 1, 2), 150, |b| {
                b.deal_active_damage(150)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?,
        ]);

    "61" basic("Morpeko", Lightning, 70).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless takes the top 3 cards of the owner's deck (all available if fewer than 3), publicly moves 1 chosen card into hand, and discards the rest. One Lightning deals 30. Equivalent printing: https://limitlesstcg.com/cards/30C/135."),
        reprints [("30C", "135")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.top_deck_pick_to(
                3,
                1,
                1,
                CardFilter::Any,
                TopDeckRest::Discard,
                true,
                PickDest::ActorHand,
            );
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 0), 30)?,
    ]);

    "62" basic("Miraidon", Lightning, 120).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. One Lightning deals 20. Two Lightning plus Colorless deal 140 and discard 2 Lightning Energy units from the attacker.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 20)?,
        attack(EnergyCost::single(Lightning, 2, 1), 140, |b| {
            b.deal_active_damage(140)
                .discard_host_element_energy_by_units(2, Lightning);
        })?,
    ]);

    "63" basic("Mewtwo", Psychic, 130).cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Psychic, 130 HP, weak Darkness, resists Fighting, retreat 2. One Psychic chooses one friendly creature and attaches up to 2 Basic Energy cards from the owner's discard pile to it (does nothing with no Basic Energy in discard). Two Psychic plus Colorless deal 120 and discard 1 Energy card from the attacker.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.when(discarded(CardFilter::BasicEnergy, 1), |b| {
                    b.choose_board_slot(Actor, BoardFilter::Any);
                    pick(
                        b,
                        Discard,
                        CardFilter::BasicEnergy,
                        0,
                        2,
                        PickDest::AttachToSelectedSlot,
                        false,
                    );
                });
            })?,
            attack(EnergyCost::single(Psychic, 2, 1), 120, |b| {
                b.deal_active_damage(120).move_host_energy(
                    1,
                    1,
                    CardFilter::AnyEnergy,
                    false,
                    false,
                );
            })?,
        ]);

    "64" basic("Mewtwo ex", Psychic, 230).ex()
        .cats(&[BenchSnipeDamage, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Psychic ex (two Prizes), 230 HP, weak Darkness, resists Fighting, retreat 2. Two Psychic deal 50 attack damage to every opposing Pokémon ex (Weakness/Resistance apply only on the Active slot; Bench shields apply). Three Psychic deal 230 and prevent this creature from attacking during its owner's next turn. Equivalent printings: https://limitlesstcg.com/cards/30C/151, https://limitlesstcg.com/cards/30C/157."),
        reprints [("30C", "151"), ("30C", "157")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 2, 0), 0, |b| {
                b.targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: EX,
                    picks: 1,
                    distinct: false,
                    all_matching: true,
                    per_slot_coin: false,
                    base: 50,
                    per_unit: 0,
                    scale: DamageScale::None,
                    kind: HitKind::Damage {
                        apply_wr: true,
                        ignore_effects: false,
                    },
                });
            })?,
            attack(EnergyCost::single(Psychic, 3, 0), 230, |b| {
                b.deal_active_damage(230)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?,
        ]);

    "65" basic("Mew", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. Two Psychic deal 10 plus 40 per Energy unit attached to the opposing Active. Equivalent printings: https://limitlesstcg.com/cards/30C/G, https://limitlesstcg.com/cards/30C/R, https://limitlesstcg.com/cards/30C/B."),
        reprints [("30C", "G"), ("30C", "R"), ("30C", "B")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 10, |b| {
            b.deal_scaled_damage(10, 40, DamageScale::OppActiveAttachedEnergy, false);
        })?]);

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

    "67" basic("Marill", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1. Psychic plus Colorless deals 30.")
    => creature(Metal, 1).attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 1), 30)?]);

    "68" stage1("Azumarill", Psychic, 130).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Psychic evolving from Marill, 130 HP, weak Metal, retreat 2. Two Psychic plus Colorless deal 90 and flip a coin; heads Paralyzes the opposing Active.")
    => creature(Metal, 2)
        .evolves("Marill")
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 1), 90, |b| {
            b.deal_active_damage(90).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?]);

    "70" stage1("Espeon ex", Psychic, 260).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic ex (two Prizes) from Eevee, 260 HP, weak Darkness, resists Fighting, retreat 1. Psychic plus Colorless deal 30 damage per friendly creature currently in play (Active plus Bench).")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Eevee")
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
        })?]);

    "73" basic("Drifloon", Psychic, 70).cats(&[ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals 20, after which its owner may shuffle this creature and every attached card back into their deck. Equivalent printing: https://limitlesstcg.com/cards/30C/136."),
        reprints [("30C", "136")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_p(), 20, |b| {
            let skip = b.declare_label();
            let shuffle = b.declare_label();
            let done = b.declare_label();
            b.deal_active_damage(20)
                .choose_mode_to(&[skip, shuffle])
                .bind_label(skip)
                .jump_to(done)
                .bind_label(shuffle)
                .bounce_or_shuffle_host(true)
                .shuffle_deck(Actor)
                .bind_label(done);
        })?]);

    "74" basic("Cresselia", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 120 HP, weak Darkness, resists Fighting, retreat 1. Psychic plus Colorless deal 30 and heal 30 damage from the attacker. Psychic plus two Colorless deal a plain 100.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 1), 30, |b| {
                b.deal_active_damage(30)
                    .slot_op(SlotTarget::Host, SlotAction::Heal(30));
            })?,
            plain_attack(EnergyCost::single(Psychic, 1, 2), 100)?,
        ]);

    "75" stage2("Chandelure", Psychic, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Psychic from Lampent (distinct from TWM 38), 140 HP, weak Darkness, resists Fighting, retreat 2. Two Psychic deal 130 and leave the defending Active both Burned and Confused. Equivalent printing: https://limitlesstcg.com/cards/30C/137."),
        reprints [("30C", "137")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Lampent")
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 130, |b| {
            b.deal_active_damage(130)
                .apply_condition(Opponent, COND_BURNED | COND_CONFUSED);
        })?]);

    "76" basic("Xerneas", Psychic, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 120 HP, weak Metal, retreat 2. One Colorless searches the deck for up to two Stadium cards, reveals them into hand, and shuffles (no-op on an empty deck). Two Psychic plus Colorless deal a plain 100.")
    => creature(Metal, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Stadium, 0, 2, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 1), 100)?,
    ]);

    "77" basic("Comfey", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1 (distinct from SCR 63). One Colorless heals up to 80 damage from one chosen friendly Benched creature. One Psychic deals a plain 30.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HasBenchCreature(Actor), |b| {
                b.choose_board_slot(Actor, BoardFilter::BenchOnly)
                    .slot_op(SlotTarget::Selected, SlotAction::Heal(80));
            });
        })?,
        plain_attack(cost_p(), 30)?,
    ]);

    "78" basic("Cosmog", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. One Colorless deals a plain 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "79" stage1("Cosmoem", Psychic, 100).cats(&[ContinuousStatModifier])
        .verified("Stage 1 Psychic from Cosmog, 100 HP, weak Darkness, resists Fighting, retreat 3. Two Colorless apply a shield reducing incoming attack damage to this creature by 60 after Weakness and Resistance during the opponent's next turn.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Cosmog")
        .attacks(vec![attack(cost_c(2), 0, |b| {
            b.apply_host_lock(HostLockKind::ReduceDamageTaken(60), DURING_OPP_NEXT_TURN);
        })?]);

    "80" stage2("Lunala", Psychic, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Psychic from Cosmoem, 160 HP, weak Darkness, resists Fighting, retreat 2. One Psychic deals 20 plus 20 per Energy card (Basic or Special) in its owner's discard pile. Psychic plus two Colorless deal a plain 120.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Cosmoem")
        .attacks(vec![
            attack(cost_p(), 20, |b| {
                b.deal_scaled_damage(
                    20,
                    20,
                    DamageScale::ZoneCount(Actor, PickZone::Discard, CardFilter::AnyEnergy),
                    false,
                );
            })?,
            plain_attack(EnergyCost::single(Psychic, 1, 2), 120)?,
        ]);

    "81" basic("Gimmighoul", Psychic, 60).cats(&[CoinFlipChance, DeckSearchAndShuffle])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. One Colorless flips a coin; heads privately fetches one card of any kind from the deck into hand (mandatory while deck is nonempty) and shuffles the deck.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(b, Deck, CardFilter::Any, 1, 1, PickDest::ActorHand, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?]);

    "82" basic("Groudon", Fighting, 140).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Fighting, 140 HP, weak Grass, retreat 4 (distinct from DLR 53). Five Fighting deal 250 to the defending Active and 20 damage to each friendly Benched creature without Weakness or Resistance on the Bench.")
    => creature(Grass, 4).attacks(vec![attack(
        EnergyCost::single(Fighting, 5, 0),
        250,
        |b| {
            b.deal_active_damage(250).targeted_hits(TargetedHits {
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
        },
    )?]);

    "86" basic("Koraidon", Fighting, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fighting, 130 HP, weak Psychic, retreat 2. Two Fighting deal a plain 50. Two Fighting plus Colorless deal 140 and discard 2 Fighting Energy units from the attacker.")
    => creature(Psychic, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 2, 0), 50)?,
        attack(EnergyCost::single(Fighting, 2, 1), 140, |b| {
            b.deal_active_damage(140)
                .discard_host_element_energy_by_units(2, Fighting);
        })?,
    ]);

    "87" basic("Nidoran♀", Darkness, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Colorless reduces attacks used by the defending Active by 30 before Weakness and Resistance during the opponent's next turn. One Darkness deals a plain 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_host_lock(
                HostLockKind::OppOutgoingDamagePenalty(30),
                DURING_OPP_NEXT_TURN,
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
    ]);

    "88" stage1("Nidorina", Darkness, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Nidoran♀, 90 HP, weak Fighting, retreat 2. Once-per-turn per-copy Ability heals up to 30 damage from one damaged friendly creature (playable only while at least one friendly creature has damage). Two Colorless deal a plain 30.")
    => creature(Fighting, 2)
        .evolves("Nidoran♀")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            })
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "89" basic("Alolan Meowth", Darkness, 60).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Darkness, 60 HP, weak Grass, retreat 1. Zero-cost attack deals 10 to the defending Active and draws one card. Equivalent printing: https://limitlesstcg.com/cards/30C/139."),
        reprints [("30C", "139")]
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::FREE, 10, |b| {
        b.deal_active_damage(10).draw(Actor, 1);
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

    "91" stage1("Umbreon", Darkness, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Eevee, 110 HP, weak Grass, retreat 1. One Darkness deals 30, rising to 130 when any friendly creature was Knocked Out by opposing attack damage during the opponent's last turn. Darkness plus two Colorless deal a plain 100.")
    => creature(Grass, 1)
        .evolves("Eevee")
        .attacks(vec![
            attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
                b.if_else(
                    Condition::OppAttackDamageKoLastTurn,
                    |b| {
                        b.deal_active_damage(130);
                    },
                    |b| {
                        b.deal_active_damage(30);
                    },
                );
            })?,
            plain_attack(EnergyCost::single(Darkness, 1, 2), 100)?,
        ]);

    "92" stage1("Umbreon ex", Darkness, 270).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness ex (two Prizes) from Eevee, 270 HP, weak Grass, retreat 2. Darkness plus Colorless deal 100, rising to 240 when the defending Active already has any damage counters.")
    => creature(Grass, 2)
        .evolves("Eevee")
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 100, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(240);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?]);

    "93" basic("Murkrow", Darkness, 80)
        .cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Basic Darkness, 80 HP, Lightning weakness, Fighting resistance, retreat 1. One Darkness hits for 20; on a heads flip, the defending creature may not retreat during its owner's next turn.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        20,
        |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
            });
        },
    )?]);

    "94" basic("Scraggy", Darkness, 80)
        .cats(&[HandShuffleDraw, ActiveAttackDamage])
        .verified("Basic Darkness, 80 HP, Grass weakness, retreat 2. One Darkness forces the opponent to shuffle their hand back into their deck and draw four cards. Darkness plus Colorless deals 30. Equivalent printing: https://limitlesstcg.com/cards/30C/140."),
        reprints [("30C", "140")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.shuffle_hand_into_deck(Opponent).draw(Opponent, 4);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 30)?,
    ]);

    "95" basic("Zorua", Darkness, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 1. Two Darkness deal 40.")
    => creature(Grass, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 2, 0), 40)?]);

    "97" basic("Deino", Darkness, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 2. One Darkness deals 10; Darkness plus Colorless deals 20. Distinct from SSP/117.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "98" stage1("Zweilous", Darkness, 100)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Deino, 100 HP, Grass weakness, retreat 2. One Darkness deals 20; Darkness plus Colorless deals 50. Distinct from SSP/118.")
    => creature(Grass, 2).evolves("Deino").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 50)?,
    ]);

    "99" stage2("Hydreigon", Darkness, 170)
        .cats(&[CoinFlipChance, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 2 Darkness from Zweilous, 170 HP, Grass weakness, retreat 2. One Darkness flips three coins before discarding one Energy card from the opposing Active per heads outcome. Darkness plus Colorless deals 140.")
    => creature(Grass, 2).evolves("Zweilous").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, c30_99_three_headed_bite)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 140)?,
    ]);

    "101" basic("Galarian Meowth", Metal, 70)
        .cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Metal, 70 HP, Fire weakness, Grass resistance, retreat 1. One Colorless deals 10 and draws one card. One Metal hits for 10 times the number of cards in its owner's hand. Equivalent printing: https://limitlesstcg.com/cards/30C/141."),
        reprints [("30C", "141")]
    => creature(Fire, 1).resist(Grass).attacks(vec![
        attack(cost_c(1), 10, |b| {
            b.deal_active_damage(10).draw(Actor, 1);
        })?,
        attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 10, DamageScale::HandSize(Actor), false);
        })?,
    ]);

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

    "103" basic("Dialga", Metal, 130)
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Metal, 130 HP, Fire weakness, Grass resistance, retreat 2. One Colorless returns up to three creatures and Basic Energy cards in any mix from discard to deck and shuffles when at least one card moves. Two Metal plus Colorless deal 110.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                Discard,
                CardFilter::CreatureOrBasicEnergy,
                0,
                3,
                PickDest::ActorDeck,
                true,
            );
            b.when(Condition::LastCountPositive, |b| {
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Metal, 2, 1), 110)?,
    ]);

    "104" stage1("Ferrothorn", Metal, 130)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Metal from Ferroseed, 130 HP, Fire weakness, Grass resistance, retreat 3. Two Colorless deal 50. Two Metal deal 50 to every opposing creature (Weakness and Resistance apply only to the Active) and 130 recoil attack damage to itself.")
    => creature(Fire, 3).resist(Grass).evolves("Ferroseed").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Metal, 2, 0), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: true,
                per_slot_coin: false,
                base: 50,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            })
            .self_attack_damage(130);
        })?,
    ]);

    "105" stage2("Solgaleo", Metal, 170)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Metal from Cosmoem, 170 HP, Fire weakness, Grass resistance, retreat 2. Once per turn per copy while Benched, search the deck for up to two Basic Metal Energy cards, attach them to this creature, and shuffle. Two Metal plus two Colorless deal 220 and discard all Energy attached to the attacker.")
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Cosmoem")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostMatches(BoardFilter::BenchOnly),
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                Deck,
                CardFilter::BasicEnergyOfElement(Metal),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 2), 220, |b| {
            b.deal_active_damage(220)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?]);

    "106" basic("Zacian", Metal, 130)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal, 130 HP, Fire weakness, Grass resistance, retreat 2. One Metal hits for 20, or 60 when the attacker carries a Tool. Two Metal plus Colorless hit for 120 and prevent this creature from using that same attack during its owner's next turn.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 20, |b| {
            b.if_else(
                Condition::HostMatches(BoardFilter::HasTool),
                |b| {
                    b.deal_active_damage(60);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        attack(EnergyCost::single(Metal, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "107" basic("Zamazenta", Metal, 130)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Basic Metal, 130 HP, Fire weakness, Grass resistance, retreat 2. One Metal discards Tools from the opposing Active before dealing 20 (Standard limits each creature to one attached Tool). Two Metal plus Colorless deal 100 and reduce attack damage taken by 50 after Weakness and Resistance during the opponent's next turn.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 20, |b| {
            b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                .deal_active_damage(20);
        })?,
        attack(EnergyCost::single(Metal, 2, 1), 100, |b| {
            b.deal_active_damage(100)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(50), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "110" basic("Jangmo-o", Dragon, 70)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness or Resistance, retreat 1. One Colorless makes the defending Active take 30 more attack damage after Weakness and Resistance during its attacker's next turn. Lightning plus Fighting deals 40.")
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_slot_lock(
                SlotTarget::OppActive,
                HostLockKind::IncreaseDamageTaken(30),
                UNTIL_END_OF_NEXT_OWN_TURN,
            );
        })?,
        plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 40)?,
    ]);

    "111" stage1("Hakamo-o", Dragon, 90)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Dragon from Jangmo-o, 90 HP, no Weakness or Resistance, retreat 2. One Colorless deals 20; Lightning plus Fighting deals 70.")
    => no_weakness(2).evolves("Jangmo-o").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 70)?,
    ]);

    "112" stage2("Kommo-o", Dragon, 180)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 2 Dragon from Hakamo-o, 180 HP, no Weakness or Resistance, retreat 2. Lightning, Fighting, and Colorless deal 250. Equivalent printing: https://limitlesstcg.com/cards/30C/143."),
        reprints [("30C", "143")]
    => no_weakness(2).evolves("Hakamo-o").attacks(vec![
        plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 1), 250)?,
    ]);

    "113" basic("Meowth", Colorless, 60)
        .cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Colorless, 60 HP, Fighting weakness, retreat 1. Two Colorless deal 30 and draw one card. Equivalent printing: https://limitlesstcg.com/cards/30C/144."),
        reprints [("30C", "144")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 30, |b| {
        b.deal_active_damage(30).draw(Actor, 1);
    })?]);

    "114" basic("Kangaskhan", Colorless, 130)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 130 HP, Fighting weakness, retreat 2. Two Colorless deal 20 plus 10 per damage counter on the attacker. Three Colorless deal 100.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(2), 20, |b| {
            b.deal_scaled_damage(20, 10, DamageScale::HostDamageCounters, false);
        })?,
        plain_attack(cost_c(3), 100)?,
    ]);


    "116" basic("Eevee", Colorless, 70)
        .cats(&[OpponentHandRevealDiscard, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. One Colorless reveals the opposing hand (when non-empty) and puts 1 Item card found there on the bottom of the opponent's deck. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HandNonEmpty(Opponent), |b| {
                b.with_revealed_opp_hand(|b| {
                    b.pick_from_zone(
                        Opponent,
                        PickZone::Hand,
                        CardFilter::Item,
                        1,
                        1,
                        false,
                        PickDest::ZoneOwnerDeckBottom,
                        true,
                    );
                });
            });
        })?,
        plain_attack(cost_c(1), 10)?,
    ]);

    "117" basic("Eevee", Colorless, 70)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Two Colorless deal 20, or 40 on a heads coin flip. Equivalent printing: https://limitlesstcg.com/cards/30C/118."),
        reprints [("30C", "118")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 20, |b| {
        flip_damage(b, 40, 20);
    })?]);

    "122" basic("Hisuian Zorua", Colorless, 60)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/30C/145."),
        reprints [("30C", "145")]
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "124" basic("Minior", Colorless, 90)
        .cats(&[EnergyRemoval, BenchSnipeDamage])
        .verified("Basic Colorless, 90 HP, weak Lightning, resists Fighting, retreat 2. Three Colorless discard every Energy attached to this creature, then deal 120 to any one opposing creature (no Weakness or Resistance on the Bench).")
    => creature(Lightning, 2)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(3), 0, |b| {
            b.move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false)
                .bench_snipe_damage(120);
        })?]);

    "CC1" basic("Pikachu", Lightning, 40)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Lightning, 40 HP, weak Fighting, retreat 1. One Colorless deals 10. Lightning plus Colorless deals 30, and tails inflicts 10 recoil damage to itself (no Weakness or Resistance).")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(EnergyCost::single(Lightning, 1, 1), 30, |b| {
            b.deal_active_damage(30).on_tails(|b| {
                b.self_attack_damage(10);
            });
        })?,
    ]);

    "CC4" basic("Erika's Jigglypuff", Colorless, 50)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, weak Fighting, resists Psychic, retreat 1. One Colorless heals 10 from every creature on both boards (respecting opposing attack-effect shields). Two Colorless deal 40 if the opposing Active is undamaged, or 10 if it already has damage counters.")
    => creature(Fighting, 1)
        .resist(Psychic)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.heal_board(Actor, 10).heal_board(Opponent, 10);
            })?,
            attack(cost_c(2), 40, |b| {
                b.if_else(
                    Condition::ActiveMatches {
                        seat: Opponent,
                        filter: BoardFilter::Damaged,
                    },
                    |b| {
                        b.deal_active_damage(10);
                    },
                    |b| {
                        b.deal_active_damage(40);
                    },
                );
            })?,
        ]);

    "CC27" basic("Raikou", Lightning, 110).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Lightning (Amazing Rare, no Rule Box, 1 Prize), 110 HP, weak Fighting, retreat 2. Grass plus Lightning plus Metal deals 120 to the opposing Active (with Weakness/Resistance) and 120 to one chosen opposing Benched creature (no Weakness/Resistance on Bench).")
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::triple(Grass, 1, Lightning, 1, Element::Metal, 1, 0),
        120,
        |b| {
            b.deal_active_damage(120)
                .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1);
        },
    )?]);

    "CC30" basic("Magikarp", Water, 30).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Water, 30 HP, weak Lightning, retreat 1. One Water flips two coins unconditionally; two heads deal 30 total, otherwise 10.")
    => creature(Lightning, 1).attacks(vec![attack(
        EnergyCost::single(Element::Water, 1, 0),
        10,
        |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 30, 10);
                },
                |b| {
                    flip_damage(b, 10, 10);
                },
            );
        },
    )?]);
}

/// Hand size Wish Granter draws up to.
const WISH_GRANTER_HAND_SIZE: u8 = 7;

fn c30_12_ho_oh_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = slot_pred(
        preds,
        SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..Default::default()
        },
    )?;
    let sacred_breath = AttackDraft {
        usable_turn_one_going_first: false,
        cost: EnergyCost::single(Element::Fire, 2, 0),
        base_damage: 0,
        program: checked(preds, |b| {
            b.move_host_energy(ANY_AMOUNT, ANY_AMOUNT, CardFilter::AnyEnergy, false, false)
                .choose_board_slot(RelSeat::Actor, damaged_bench)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(u16::MAX));
        })?,
    };
    draft.attacks = vec![
        sacred_breath,
        plain_attack(EnergyCost::single(Element::Fire, 3, 0), 100)?,
    ];
    Ok(draft)
}

pub(super) fn c30_34_pikachu_filter(
    lookup: impl Fn(&str) -> Option<prizeline_core::CardDefId>,
) -> prizeline_core::BoardFilter {
    let species = |name| lookup(name).map_or(0, |id| id.0 + 1);
    prizeline_core::BoardFilter::TwoSpecies(species("Pikachu"), species("Pikachu ex"))
}

fn c30_99_three_headed_bite(b: &mut ProgramBuilder) {
    let [t, ht, tt, three, two, one, done] = [(); 7].map(|()| b.declare_label());
    b.flip_coin_jump_to(t) // first coin
        .flip_coin_jump_to(ht)
        .flip_coin_jump_to(two) // H H T
        .jump_to(three) // H H H
        .bind_label(ht)
        .flip_coin_jump_to(one) // H T T
        .jump_to(two) // H T H
        .bind_label(t)
        .flip_coin_jump_to(tt)
        .flip_coin_jump_to(one) // T H T
        .jump_to(two) // T H H
        .bind_label(tt)
        .flip_coin_jump_to(done) // T T T
        .jump_to(one); // T T H
    for (label, count) in [(three, 3), (two, 2), (one, 1)] {
        b.bind_label(label);
        for _ in 0..count {
            discard_opp_active_energy(b, false);
        }
        if count > 1 {
            b.jump_to(done);
        }
    }
    b.bind_label(done);
}
