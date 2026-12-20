//! `DRI`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, Supertype, TriggerKind,
};
use prizeline_dsl::{BuildError, VerifyError};

define_set! {
    "DRI";
    prelude {
        use Element::{
            Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::Discard;
        use RelSeat::Actor;
        use PickDest::ActorDeck;
        let fire = EnergyCost::single(Fire, 1, 0);
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
    }

    "1" basic("Ethan's Pinsir", Grass, 120).traits(TRAIT_ETHAN).cats(&[ActiveAttackDamage])
        .verified("Basic Grass Ethan-trait creature, 120 HP, weak Fire, retreat 2. One Grass deals 20. Three Colorless deal 70, or 170 if any of the owner's Ethan-trait creatures was Knocked Out by opposing attack damage during the opponent's last turn.")
    => creature(Fire, 2).attacks(vec![
        plain_attack(grass, 20)?,
        attack(cost_c(3), 70, |b| {
            b.if_else(
                Condition::OppAttackDamageKoLastTurnWithTrait(TRAIT_ETHAN),
                |b| {
                    b.deal_active_damage(170);
                },
                |b| {
                    b.deal_active_damage(70);
                },
            );
        })?,
    ]);

    "2" basic("Yanma", Grass, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("One Colorless forces the opposing Active to the Bench with the opponent picking its replacement; Grass plus one more hits for 30."),
        reprints [("DRI", "183")]
    => creature(Element::Lightning, 1)
        .resist(Element::Fighting)
        .attacks(vec![
            attack(EnergyCost::colorless(1), 0, |b| {
                b.switch_active_filtered(RelSeat::Opponent, RelSeat::Opponent, BoardFilter::Any);
            })?,
            plain_attack(EnergyCost::single(Grass, 1, 1), 30)?,
        ]);

    "3" stage1("Yanmega ex", Grass, 280).ex()
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("ex (two Prizes). Once a turn, on moving up from its owner's Bench to Active, it may pull up to three Basic Grass Energy from the deck onto itself before a shuffle. Three Grass plus one more hit for 210 and shift three Energy units onto one Benched ally."),
        reprints [("DRI", "206"), ("DRI", "228")]
    => creature(Element::Lightning, 1)
        .resist(Element::Fighting)
        .evolves("Yanma")
        .trigger(trigger(
            TriggerKind::OnMoveBenchToActive,
            true,
            None,
            |b| {
                b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Grass),
                    0,
                    3,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(RelSeat::Actor);
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Grass, 3, 1), 210, |b| {
            b.deal_active_damage(210)
                .move_host_energy_units_to_chosen_bench(3);
        })?]);

    "4" basic("Pineco", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. One Colorless deals 10.")
    => creature(Fire, 2).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "5" basic("Shroomish", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Two Colorless deal 30.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "6" stage1("Breloom", Grass, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Grass from Shroomish, 120 HP, weak Fire, retreat 2. Two Colorless flip coins until tails for 30 plus 50 per heads. Grass plus two Colorless deal 90 and heal 30 on this creature.")
    => creature(Fire, 2).evolves("Shroomish").attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(30, 50, DamageScale::LastCount, false);
        })?,
        attack(EnergyCost::single(Grass, 1, 2), 90, |b| {
            b.deal_active_damage(90).heal_active(30);
        })?,
    ]);

    "7" basic("Cynthia's Roselia", Grass, 70).traits(TRAIT_CYNTHIA).cats(&[ActiveAttackDamage])
        .verified("Cynthia-trait Basic whose only attack is a one-Colorless hit for 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::colorless(1), 20)?]);

    "8" stage1("Cynthia's Roserade", Grass, 130).traits(TRAIT_CYNTHIA)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Evolves from Cynthia's Roselia. While it is in play and its Ability is active, attacks by the owner's Cynthia-trait creatures, itself included, add 30 against the opposing Active before Weakness and Resistance. Each copy adds its own 30. The attack hits for 80. Equivalent printing: https://limitlesstcg.com/cards/DRI/184."),
        reprints [("DRI", "184")]
    => creature(Fire, 1)
        .evolves("Cynthia's Roselia")
        .passive(PassiveEffect::DamageBoostForTrait {
            trait_mask: TRAIT_CYNTHIA,
            amount: 30,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 80)?]);

    "9" basic("Mow Rotom", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Grass deals 20 and discards the Stadium in play. Two Colorless deal 30 per Pokémon Tool attached across all friendly creatures.")
    => creature(Fire, 1).attacks(vec![
        attack(grass, 20, |b| {
            b.deal_active_damage(20).discard_stadium();
        })?,
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::BoardCount(Actor, BoardFilter::HasTool),
                false,
            );
        })?,
    ]);

    "10" basic("Shaymin", Grass, 80).cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 1. Ability prevents opposing attack damage (not damage counters) to friendly Benched creatures without a Rule Box. Two Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/DRI/185."),
        reprints [("DRI", "185")]
    => creature(Fire, 1)
        .passive(PassiveEffect::PreventBenchAttackDamageNonRuleBox)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "11" basic("Dwebble", Grass, 70).cats(&[DeckSearchAndShuffle])
        .verified("Basic Grass 70 HP. One-Colorless attack with no damage: find a card in the deck that evolves from this creature, evolve this creature with it, then shuffle. Weak Fire, retreat 2.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(1), 0, |b| {
        b.search_and_evolve_host_from_deck();
    })?]);

    "12" stage1("Crustle", Grass, 150).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 from Dwebble, Grass 150 HP. Passive ability: all damage done to this creature by attacks from opposing ex creatures is prevented. Grass plus two Colorless attack for 120 whose damage ignores every effect on the opponent's Active (Weakness/Resistance still apply). Weak Fire, retreat 3. Reprint https://limitlesstcg.com/cards/DRI/186 shares this text."),
        reprints [("DRI", "186")]
    => creature(Fire, 3)
        .evolves("Dwebble")
        .passive(PassiveEffect::PreventDamageFromOppRuleBox)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 2), 120, |b| {
            b.deal_active_damage_opts(120, true, true, true);
        })?]);

    "13" basic("Fomantis", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Grass deals 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(grass, 20)?]);

    "14" stage1("Lurantis", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Fomantis, 120 HP, weak Fire, retreat 1. One Colorless deals 30. One Grass discards 2 Basic Grass Energy from hand to deal 130; otherwise the attack does nothing.")
    => creature(Fire, 1).evolves("Fomantis").attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(grass, 130, |b| {
            let basic_grass = CardFilter::BasicEnergyOfElement(Grass);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: basic_grass,
                    min: 2,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Hand,
                        basic_grass,
                        2,
                        2,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.deal_active_damage(130);
                },
            );
        })?,
    ]);

    "16" basic("Applin", Grass, 40).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. Distinct from SCR/12 and TWM/17. One Grass deals 10 and heals 10 from this creature.")
    => creature(Fire, 1).attacks(vec![attack(grass, 10, |b| {
        b.deal_active_damage(10).heal_active(10);
    })?]);

    "17" stage1("Dipplin", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Applin, 90 HP, weak Fire, retreat 3. Distinct from TWM/18. One Grass deals 50 and returns 1 Energy attached to this creature to the owner's hand.")
    => creature(Fire, 3).evolves("Applin").attacks(vec![attack(grass, 50, |b| {
        b.deal_active_damage(50)
            .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
    })?]);

    "18" stage2("Hydrapple", Grass, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Grass from Dipplin, 170 HP, weak Fire, retreat 3. One Grass discards 6 Basic Grass Energy from hand and Knocks Out the opposing Active (otherwise does nothing; respects effect shields). Grass plus two Colorless deal 140. Equivalent printing: https://limitlesstcg.com/cards/DRI/188."),
        reprints [("DRI", "188")]
    => creature(Fire, 3).evolves("Dipplin").attacks(vec![
        attack(grass, 0, |b| {
            let basic_grass = CardFilter::BasicEnergyOfElement(Grass);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: basic_grass,
                    min: 6,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Hand,
                        basic_grass,
                        6,
                        6,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.ko_opp_active();
                },
            );
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 2), 140)?,
    ]);

    "19" basic("Team Rocket's Tarountula", Grass, 50).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Take Down hits the defender for 30 before type modifiers and the attacker for 10 recoil."),
        reprints [("ASC", "18")]
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "20" stage1("Team Rocket's Spidops", Grass, 130).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Each copy can recover one Basic Energy onto itself per turn. Rocket Rush counts friendly Team Rocket creatures, including the attacker, at 30 damage apiece."),
        reprints [("ASC", "19"), ("DRI", "187")]
    => CardDraft {
        ability: Some(ability(None, false, |b| {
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
                PickDest::AttachToHost,
                false,
            );
        })?),
        ..creature(Fire, 2).evolves(TAROUNTULA).attacks(vec![attack(
            EnergyCost::single(Grass, 1, 1),
            0,
            |b| {
                b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, ROCKET), false);
            },
        )?])
    };

    "21" basic("Smoliv", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("One Colorless pays for 10 damage to the defending Active.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "22" stage1("Dolliv", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("One Grass removes up to four damage counters from a friendly target. Two Colorless deal 40.")
    => creature(Fire, 1).evolves("Smoliv").attacks(vec![
        attack(grass, 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Any)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(40));
        })?,
        plain_attack(cost_c(2), 40)?,
    ]);

    "23" stage2("Arboliva ex", Grass, 310).ex().cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("One Grass allocates six shares of 20 damage across enemy targets, combining repeated choices and ignoring type modifiers. Three Colorless deal 160 and clear the attacker's conditions."),
        reprints [("DRI", "207")]
    => creature(Fire, 2).evolves("Dolliv").attacks(vec![
        attack(grass, 0, |b| {
            b.allocate_opp_damage(20, 6);
        })?,
        attack(cost_c(3), 160, |b| {
            b.deal_active_damage(160).clear_host_conditions();
        })?,
    ]);

    "26" basic("Teal Mask Ogerpon", Grass, 110)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Grass, 110 HP, weak Fire, retreat 1. One Colorless searches the deck for up to 1 Basic Grass Energy, reveals and attaches it to any friendly creature, and shuffles (no-op on empty deck). Two Grass plus Colorless deal 120 and bar this creature from using that attack slot during its owner's next turn.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Grass),
                    0,
                    1,
                    PickDest::AttachToChosenActorSlots,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Grass, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "27" basic("Growlithe", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire deals 10. Two Colorless deal 20.")
    => creature(Water, 2).attacks(vec![
        plain_attack(fire, 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "28" stage1("Arcanine", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Growlithe, 140 HP, weak Water, retreat 3. Two Colorless deal 50. Fire plus two Colorless deal 100, or 200 when the opposing Active is Darkness.")
    => creature(Water, 3).evolves("Growlithe").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Fire, 1, 2), 100, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::HasElement(Darkness),
                },
                |b| {
                    b.deal_active_damage(200);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "29" basic("Ponyta", Fire, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless flips 2 coins and deals 10 damage per heads.")
    => creature(Water, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.coin_flip(
            |b| {
                flip_damage(b, 20, 10);
            },
            |b| {
                flip_damage(b, 10, 0);
            },
        );
    })?]);

    "30" stage1("Rapidash", Fire, 110).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 1 Fire from Ponyta, 110 HP, weak Water, retreat 1. Once per turn per copy, its Ability draws 1 card (requires non-empty deck). Fire plus Colorless deals 60. Equivalent printing: https://limitlesstcg.com/cards/DRI/189."),
        reprints [("DRI", "189")]
    => creature(Water, 1)
        .evolves("Ponyta")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .draw(Actor, 1);
        })?)
        .attacks(vec![plain_attack(fire_colorless, 60)?]);

    "32" basic("Ethan's Cyndaquil", Fire, 70).traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Ethan-trait Basic. Its single attack hits the defending Active for 30, then the attacker puts one of its own attached Energy cards in the discard pile.")
    => creature(Water, 1).attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 1, 0), 30, 1, None)?]);

    "33" stage1("Ethan's Quilava", Fire, 100).traits(TRAIT_ETHAN)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can fetch one Ethan's Adventure per turn. Show the selected card, move it to hand, and shuffle. Its attack hits for 40.")
    => creature(Water, 1)
        .evolves("Ethan's Cyndaquil")
        .ability(search_ability(adventure_filter())?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 40)?]);

    "34" stage2("Ethan's Typhlosion", Fire, 170).traits(TRAIT_ETHAN).cats(&[ActiveAttackDamage])
        .verified("The cheaper attack starts at 40 and adds 60 per discarded copy of Ethan's Adventure on the attacker's side. The other attack hits for 160."),
        reprints [("DRI", "190")]
    => creature(Water, 2).evolves("Ethan's Quilava").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 40, |b| {
            b.deal_scaled_damage(
                40,
                60,
                DamageScale::ZoneCount(Actor, PickZone::Discard, adventure_filter()),
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 160)?,
    ]);

    "35" basic("Ethan's Slugma", Fire, 80).traits(TRAIT_ETHAN).cats(&[ActiveAttackDamage])
        .verified("Basic Fire Ethan-trait creature, 80 HP, weak Water, retreat 2. One Fire deals 20.")
    => creature(Water, 2).attacks(vec![plain_attack(fire, 20)?]);

    "36" stage1("Ethan's Magcargo", Fire, 130).traits(TRAIT_ETHAN)
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 1 Fire Ethan-trait creature from Ethan's Slugma, 130 HP, weak Water, retreat 3. Passive Ability waives its Retreat Cost while it has no Energy attached. Three Fire discard 0 to 5 attached Fire-providing Energy cards from this creature and deal 70 damage per card discarded.")
    => creature(Water, 3)
        .evolves("Ethan's Slugma")
        .passive(PassiveEffect::ZeroRetreatIfNoEnergy)
        .attacks(vec![attack(EnergyCost::single(Fire, 3, 0), 0, |b| {
            b.move_host_energy(0, 5, CardFilter::EnergyProviding(Fire), false, false)
                .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?]);

    "37" basic("Team Rocket's Houndour", Fire, 70).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Fire Team Rocket-trait creature, 70 HP, weak Water, retreat 1. One Fire deals 20.")
    => creature(Water, 1).attacks(vec![plain_attack(fire, 20)?]);

    "38" stage1("Team Rocket's Houndoom", Fire, 130).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ApplySpecialCondition, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fire Team Rocket-trait creature from Team Rocket's Houndour, 130 HP, weak Water, retreat 2. One Fire Burns and Confuses the opposing Active. Fire plus Colorless deals 120 and discards 1 attached Energy from this creature. Equivalent printing: https://limitlesstcg.com/cards/DRI/191."),
        reprints [("DRI", "191")]
    => creature(Water, 2).evolves("Team Rocket's Houndour").attacks(vec![
        attack(fire, 0, |b| {
            b.apply_condition(Opponent, COND_BURNED | COND_CONFUSED);
        })?,
        energy_discard_attack(fire_colorless, 120, 1, None)?,
    ]);

    "39" basic("Ethan's Ho-Oh ex", Fire, 230).ex().traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/DRI/39; official-rulebook-2026-02", "Basic Fire ex 230 HP (2 prizes, Ethan's trait); per-copy once-per-turn ability attaches 1-2 Basic Fire Energy from hand to 1 Benched Ethan's creature; [R][R][R][R] 160 + heal 50 from each friendly creature; weak Water, retreat 2"),
        reprints [("ASC", "26"), ("DRI", "209"), ("DRI", "230"), ("DRI", "239")]
    => creature(Water, 2)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchWithTrait(TRAIT_ETHAN),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::BasicEnergyOfElement(Fire),
                    min: 1,
                },
            ])
            .choose_board_slot(Actor, BoardFilter::BenchWithTrait(TRAIT_ETHAN));
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fire),
                1,
                2,
                PickDest::AttachToSelectedSlot,
                true,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 4, 0), 160, |b| {
            b.deal_active_damage(160).heal_board(Actor, 50);
        })?]);

    "40" basic("Torchic", Fire, 70).cats(&[DrawCards, ActiveAttackDamage])
        .draft("Choose between drawing one and dealing ten.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(fire, 10)?,
    ]);

    "41" stage1("Combusken", Fire, 100).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Second attack sums two independent flips before weakness and resistance.")
    => creature(Water, 2).evolves("Torchic").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(fire_colorless, 0, |b| {
            b.coin_flip(
                |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(80);
                        },
                        |b| {
                            b.deal_active_damage(40);
                        },
                    );
                },
                |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(40);
                    });
                },
            );
        })?,
    ]);

    "42" stage2("Blaziken", Fire, 170).cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Stage 2 Fire from Combusken, 170 HP, weak Water, retreat 2. Two Colorless deal 70. Two Fire plus one Colorless deal 120 to the opposing Active, discard 2 Energy units from the attacker, and deal 120 to 1 chosen opposing Benched creature (no Weakness/Resistance on the Bench). Equivalent printing: https://limitlesstcg.com/cards/DRI/192."),
        reprints [("DRI", "192")]
    => creature(Water, 2).evolves("Combusken").attacks(vec![
        plain_attack(cost_c(2), 70)?,
        attack(EnergyCost::single(Fire, 2, 1), 120, |b| {
            b.hit_with_energy_discard(120, 2, None, false)
                .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "43" basic("Heat Rotom", Fire, 80).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire Burns the opposing Active. Two Colorless deal 30 for each Tool attached across all friendly creatures (the engine limits each creature to 1 Tool, so BoardCount(Actor, HasTool) matches total Tools and still counts them under Tool-disabling Stadiums).")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_BURNED);
        })?,
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, BoardFilter::HasTool), false);
        })?,
    ]);

    "44" basic("Hearthflame Mask Ogerpon", Fire, 110)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fire, 110 HP, weak Water, retreat 1. One Colorless searches the deck for up to 1 Basic Fire Energy, reveals and attaches it to any 1 friendly creature, then shuffles (no-op on an empty deck). Two Fire plus one Colorless deal 80 and Burn the opposing Active.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Fire),
                    0,
                    1,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::Any),
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 80, |b| {
            b.deal_active_damage(80)
                .apply_condition(Opponent, COND_BURNED);
        })?,
    ]);

    "51" basic("Team Rocket's Articuno", Water, 120).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("While in play and its Ability is live, non-damage effects of opposing attacks cannot touch its owner's Basic Team Rocket creatures. Dark Frost hits for 60, doubled to 120 when any Team Rocket Energy card is attached to it.")
    => CardDraft {
        passive: PassiveEffect::PreventOppAttackEffectsForBoardFilter {
            filter: BoardFilter::BasicWithTrait(TRAIT_TEAM_ROCKET),
        },
        ..creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Water, 1, 2),
            60,
            |b| {
                b.if_else(
                    Condition::HostAttachedEnergyCardsAtLeast {
                        filter: CardFilter::HasTrait(TRAIT_TEAM_ROCKET),
                        min: 1,
                    },
                    |b| {
                        b.deal_active_damage(120);
                    },
                    |b| {
                        b.deal_active_damage(60);
                    },
                );
            },
        )?])
    };

    "52" basic("Cynthia's Feebas", Water, 30).traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Water with the Cynthia trait, 30 HP, weak Lightning, retreat 1. One Colorless deals 10 and flips a coin; heads shields this creature from opposing attack damage and effects through the next opposing turn.")
    => creature(Lightning, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "53" stage1("Cynthia's Milotic", Water, 130).traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Water with the Cynthia trait evolving from Cynthia's Feebas, 130 HP, weak Lightning, retreat 2. Water plus one Colorless deal 60 to the opposing Active and 30 each to up to 2 chosen opposing Benched creatures (no Weakness/Resistance on the Bench).")
    => creature(Lightning, 2)
        .evolves("Cynthia's Feebas")
        .attacks(vec![attack(EnergyCost::single(Water, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 2);
        })?]);

    "54" basic("Clamperl", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 2. One Water deals 10 and reduces opposing attack damage taken by this creature by 10 (after Weakness/Resistance) through the next opposing turn. Equivalent printing: https://limitlesstcg.com/cards/DRI/195."),
        reprints [("DRI", "195")]
    => creature(Lightning, 2).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 10, |b| {
        b.deal_active_damage(10)
            .apply_host_lock(HostLockKind::ReduceDamageTaken(10), DURING_OPP_NEXT_TURN);
    })?]);

    "56" stage1("Gorebyss", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Clamperl, 90 HP, weak Lightning, retreat 1. One Water lets its owner attach any number of Basic Water Energy from hand to this creature, then deals 30 per Water Energy unit attached to this creature.")
    => creature(Lightning, 1).evolves("Clamperl").attacks(vec![attack(
        EnergyCost::single(Water, 1, 0),
        0,
        |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Water),
                0,
                ANY_AMOUNT,
                PickDest::AttachToHost,
                false,
            );
            b.deal_scaled_damage(0, 30, DamageScale::HostEnergyOfElement(Some(Water)), false);
        },
    )?]);

    "57" basic("Buizel", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Colorless deals 10. Water plus two Colorless deal 30.")
    => creature(Lightning, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 30)?,
    ]);

    "58" stage1("Floatzel", Water, 120)
        .cats(&[ActiveAttackDamage, EnergyRemoval, PlayRestrictionLock])
        .verified("Stage 1 Water evolving from Buizel, 120 HP, weak Lightning, retreat 1. Two Colorless deal 30 and discard 1 Energy card from the opposing Active. Water plus two Colorless deal 140 and stop this creature from attacking during its owner's next turn.")
    => creature(Lightning, 1).evolves("Buizel").attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy {
                    special_only: false,
                },
            );
        })?,
        attack(EnergyCost::single(Water, 1, 2), 140, |b| {
            b.deal_active_damage(140)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "59" basic("Snover", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 90 HP, weak Metal, retreat 3. Distinct from MEG/35. Two Colorless deal 20. Water plus two Colorless deal 50.")
    => creature(Element::Metal, 3).attacks(vec![
        plain_attack(cost_c(2), 20)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 50)?,
    ]);

    "60" stage1("Abomasnow", Water, 150).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Snover, 150 HP, weak Metal, retreat 4. Three Colorless deal 90. Three Water plus one Colorless deal 120, or 240 when at least 2 Grass Energy units are attached to this creature.")
    => creature(Element::Metal, 4).evolves("Snover").attacks(vec![
        plain_attack(cost_c(3), 90)?,
        attack(EnergyCost::single(Water, 3, 1), 120, |b| {
            b.if_else(
                Condition::HostEnergyUnitsAtLeast {
                    element: Some(Grass),
                    min: 2,
                },
                |b| {
                    b.deal_active_damage(240);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "61" basic("Wash Rotom", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. One Water deals 20 and heals 10 damage from every friendly creature. Two Colorless deal 30 for each Tool attached across all friendly creatures (the engine limits each creature to 1 Tool, so BoardCount(Actor, HasTool) matches total Tools and still counts them under Tool-disabling Stadiums).")
    => creature(Lightning, 2).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 20, |b| {
            b.deal_active_damage(20).heal_board(Actor, 10);
        })?,
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, BoardFilter::HasTool), false);
        })?,
    ]);

    "62" basic("Arrokuda", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Water deals 30 to the opposing Active and 10 recoil attack damage to itself.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "63" stage1("Barraskewda", Water, 130).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Water evolving from Arrokuda, 130 HP, weak Lightning, retreat 1. One Water deals 40. Two Water deal 60 and flip a coin; heads shields this creature from opposing attack damage and effects through the next opposing turn.")
    => creature(Lightning, 1).evolves("Arrokuda").attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 40)?,
        attack(EnergyCost::single(Water, 2, 0), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
            });
        })?,
    ]);

    "64" basic("Cetoddle", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 100 HP, weak Metal, retreat 3. Water plus one Colorless deal 30. Three Water plus one Colorless deal 80.")
    => creature(Element::Metal, 3).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 1), 30)?,
        plain_attack(EnergyCost::single(Water, 3, 1), 80)?,
    ]);

    "66" basic("Dondozo ex", Water, 260).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Water ex (2 Prizes), 260 HP, weak Lightning, retreat 4. Water plus Colorless hits for 30 plus 10 per damage counter on this attacker. Two Water plus two Colorless hit for 120, or the attacker may boost the hit to 240 and take 50 recoil damage. Equivalent printing: https://limitlesstcg.com/cards/DRI/211."),
        reprints [("DRI", "211")]
    => creature(Lightning, 4).attacks(vec![
        attack(EnergyCost::single(Water, 1, 1), 30, |b| {
            b.deal_scaled_damage(30, 10, DamageScale::HostDamageCounters, false);
        })?,
        attack(EnergyCost::single(Water, 2, 2), 120, |b| {
            let normal = b.declare_label();
            let boosted = b.declare_label();
            let end = b.declare_label();
            b.choose_mode_to(&[normal, boosted])
                .bind_label(normal)
                .deal_active_damage(120)
                .jump_to(end)
                .bind_label(boosted)
                .deal_active_damage(240)
                .self_attack_damage(50)
                .bind_label(end);
        })?,
    ]);

    "67" basic("Wellspring Mask Ogerpon", Water, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. One Colorless searches the deck for up to 1 Basic Water Energy, reveals and attaches it to any friendly creature, then shuffles (no-op on empty deck). Two Water plus Colorless deal 100 and heal 30 on this attacker.")
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Water),
                    0,
                    1,
                    PickDest::AttachToChosenActorSlots,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Water, 2, 1), 100, |b| {
            b.deal_active_damage(100).heal_active(30);
        })?,
    ]);

    "68" basic("Electabuzz", Lightning, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 90 HP, weak Fighting, retreat 2. Distinct from DLR/30. Lightning plus Colorless deals a flat 50.")
    => creature(Fighting, 2).attacks(vec![plain_attack(
        EnergyCost::single(Lightning, 1, 1),
        50,
    )?]);

    "69" stage1("Electivire ex", Lightning, 280).ex()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Lightning ex (2 Prizes) evolving from Electabuzz, 280 HP, weak Fighting, retreat 4. Lightning plus Colorless hits up to 2 distinct opposing creatures for 50 each (Weakness and Resistance apply only to the Active; Bench shields still apply). Two Lightning plus Colorless hit for 180, plus 100 when at least 2 Energy units beyond this attack's effective cost are attached. Equivalent printing: https://limitlesstcg.com/cards/DRI/212."),
        reprints [("DRI", "212")]
    => creature(Fighting, 4).evolves("Electabuzz").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 2,
                distinct: true,
                all_matching: false,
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
        attack(EnergyCost::single(Lightning, 2, 1), 180, |b| {
            b.if_else(
                Condition::HostExtraEnergyAtLeast(2),
                |b| {
                    b.deal_active_damage(280);
                },
                |b| {
                    b.deal_active_damage(180);
                },
            );
        })?,
    ]);

    "70" basic("Team Rocket's Zapdos", Lightning, 120).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning Team Rocket creature, 120 HP, weak Lightning, resist Fighting (-30), retreat 1. Two Colorless deal 30 and optionally relocate one Energy card from the opposing Active to an opposing Benched creature (skipped when no bench or Energy exists; blocked by attack-effect shields). Lightning plus two Colorless deal 60, raised to 120 while any copy of Team Rocket's Energy is attached to this attacker.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30);
            b.when(
                Condition::HasBoardMatching {
                    seat: Opponent,
                    filter: BoardFilter::BenchOnly,
                },
                |b| {
                    b.when(
                        Condition::ActiveMatches {
                            seat: Opponent,
                            filter: BoardFilter::HasAttachedEnergy {
                                special_only: false,
                            },
                        },
                        |b| {
                            let skip = b.declare_label();
                            let move_energy = b.declare_label();
                            let done = b.declare_label();
                            b.choose_mode_to(&[skip, move_energy])
                                .bind_label(skip)
                                .jump_to(done)
                                .bind_label(move_energy)
                                .move_opp_active_energy_to_bench()
                                .bind_label(done);
                        },
                    );
                },
            );
        })?,
        attack(EnergyCost::single(Lightning, 1, 2), 60, |b| {
            b.if_else(
                Condition::HostAttachedEnergyCardsAtLeast {
                    filter: CardFilter::HasSpecies(registry_species("Team Rocket's Energy")),
                    min: 1,
                },
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
    ]);

    "71" basic("Ethan's Pichu", Lightning, 30).traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, DrawCards])
        .verified("Ethan-trait Basic with zero Retreat. Its attack costs no Energy, hits for 30, then draws one card.")
    => creature(Fighting, 0).attacks(vec![attack(EnergyCost::FREE, 30, |b| {
        b.deal_active_damage(30).draw(Actor, 1);
    })?]);

    "72" basic("Team Rocket's Mareep", Lightning, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning Team Rocket creature, 60 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to 1 Item card, reveals it to hand, and shuffles (no-op on empty deck). One Lightning deals 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::Item,
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?,
    ]);

    "73" stage1("Team Rocket's Flaaffy", Lightning, 90).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Lightning Team Rocket creature evolving from Team Rocket's Mareep, 90 HP, weak Fighting, retreat 2. Lightning plus Colorless deals 50, then flips a coin; heads Paralyzes the opposing Active.")
    => creature(Fighting, 2)
        .evolves("Team Rocket's Mareep")
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 1, 1),
            50,
            |b| {
                b.deal_active_damage(50).on_heads(|b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                });
            },
        )?]);

    "75" basic("Electrike", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. Distinct from MEG/49 and PBL/23. One Colorless deals 10; Lightning plus Colorless deals 30. Equivalent printing: https://limitlesstcg.com/cards/DRI/196."),
        reprints [("DRI", "196")]
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?,
    ]);

    "76" stage1("Manectric", Lightning, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Electrike, 120 HP, weak Fighting, retreat 1. Distinct from PBL/24. One Colorless deals 30. Lightning plus Colorless deals 120 to the opposing Active and 40 to one chosen friendly Benched creature without Weakness or Resistance (skipped when the attacker has no Bench).")
    => creature(Fighting, 1).evolves("Electrike").attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Lightning, 1, 1), 120, |b| {
            b.deal_active_damage(120).targeted_hits(TargetedHits {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                picks: 1,
                distinct: true,
                all_matching: false,
                per_slot_coin: false,
                base: 40,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?,
    ]);

    "78" basic("Zeraora", Lightning, 100)
        .cats(&[ActiveAttackDamage, EnergyRemoval, BenchSnipeDamage])
        .verified("Basic Lightning, 100 HP, weak Fighting, retreat 1. [C] deals 20. [L][L][L] discards every Energy attached to the attacker, then deals 210 to one chosen opposing Benched ex (no Weakness/Resistance on the Bench; Bench protection still applies). Every rule-box creature in the registered pool is an ex. No other English printing.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Lightning, 3, 0), 0, |b| {
            b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bench_snipe_filtered(210, BoardFilter::BenchAndRuleBox, false, 1);
        })?,
    ]);

    "79" basic("Team Rocket's Drowzee", Psychic, 80).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Psychic Team Rocket creature, 80 HP, weak Darkness, resist Fighting (-30), retreat 2. One Psychic deals 10 and puts the opposing Active to Sleep.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![attack(
            EnergyCost::single(Psychic, 1, 0),
            10,
            |b| {
                b.deal_active_damage(10)
                    .apply_condition(Opponent, COND_ASLEEP);
            },
        )?]);

    "81" basic("Team Rocket's Mewtwo ex", Psychic, 280).ex().traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Two-Prize Rule Box creature. Its Ability bars it from attacking until its owner has at least four Team Rocket creatures in play (itself included). Erasure Ball: optionally throw away as many as two Energy cards from friendly Benched creatures, then hit for 160 plus 60 per card thrown away."),
        reprints [("ASC", "79"), ("ASC", "281"), ("DRI", "213"), ("DRI", "231"), ("DRI", "240"), ("SVP", "205"), ("SVP", "216")]
    => CardDraft {
        passive: PassiveEffect::RequireBoardCountToAttack {
            filter: ROCKET,
            min: MEWTWO_MIN_ROCKETS,
        },
        ..creature(Darkness, 3).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Psychic, 2, 1),
            160,
            |b| {
                b.discard_own_board_energy_filtered(
                    CardFilter::AnyEnergy,
                    BoardFilter::BenchOnly,
                    0,
                    2,
                )
                .deal_scaled_damage(160, 60, DamageScale::LastCount, false);
            },
        )?])
    };

    "82" basic("Team Rocket's Wobbuffet", Psychic, 110).traits(TRAIT_TEAM_ROCKET)
        .cats(&[MoveDamageCounters, ActiveAttackDamage])
        .verified("Basic Psychic Team Rocket's creature, 110 HP, weak Darkness, resists Fighting, retreat 2. Psychic plus Colorless moves every damage counter from one chosen friendly Benched Team Rocket's creature to the opposing Active (moving counters is not damage; counter-movement locks and the defender's attack-effect shields stop it). Psychic plus two Colorless deal 70. Equivalent printing: https://limitlesstcg.com/cards/SVP/203."),
        reprints [("SVP", "203")]
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
            let rockets = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
            b.when(Condition::HasBoardMatching { seat: Actor, filter: rockets }, |b| {
                b.choose_board_slot(Actor, rockets)
                    .slot_op(SlotTarget::Selected, SlotAction::MoveAllCountersToOppActive);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 70)?,
    ]);

    "83" basic("Steven's Baltoy", Psychic, 60).traits(TRAIT_STEVEN)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic Steven creature, 60 HP, weak Darkness, resist Fighting (-30), retreat 1. One Colorless searches the deck for up to 2 Basic Steven creatures onto the Bench and shuffles (no-op on empty deck or full Bench). One Psychic deals 20.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreatureWithTrait(TRAIT_STEVEN),
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 0), 20)?,
    ]);

    "84" stage1("Steven's Claydol", Psychic, 120).traits(TRAIT_STEVEN)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, EnergyRemoval])
        .verified("Stage 1 Psychic Steven creature evolving from Steven's Baltoy, 120 HP, weak Darkness, resist Fighting (-30), retreat 2. One Psychic deals 20 and Confuses the opposing Active. Two Psychic plus Colorless deal 220 and discard all Energy attached to this attacker.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Steven's Baltoy")
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 0), 20, |b| {
                b.deal_active_damage(20)
                    .apply_condition(Opponent, COND_CONFUSED);
            })?,
            attack(EnergyCost::single(Psychic, 2, 1), 220, |b| {
                b.deal_active_damage(220)
                    .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
            })?,
        ]);

    "85" basic("Team Rocket's Chingling", Psychic, 30).traits(TRAIT_TEAM_ROCKET)
        .cats(&[OpponentHandRevealDiscard])
        .verified("Basic Team Rocket Psychic 30 HP. Zero-cost attack: one uniformly random card from the opponent's hand goes to their discard pile. Weak Darkness, resists Fighting, free retreat.")
    => creature(Darkness, 0)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::FREE, 0, |b| {
            b.discard_random_hand(Opponent, 1);
        })?]);

    "86" basic("Steven's Carbink", Psychic, 80).traits(TRAIT_STEVEN)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Psychic Steven creature, 80 HP, weak Metal, retreat 2. While Benched and its Ability is active, all friendly Steven creatures take 30 less damage from opposing attacks after Weakness and Resistance (non-stacking across copies). Psychic plus two Colorless deal 80.")
    => creature(Element::Metal, 2)
        .gated_passive(
            Some(Condition::HostMatches(BoardFilter::BenchOnly)),
            PassiveEffect::DamageReductionForOwnBoardFilter {
                filter: BoardFilter::HasTrait(TRAIT_STEVEN),
                amount: 30,
            },
        )
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 2), 80)?]);

    "87" basic("Team Rocket's Mimikyu", Psychic, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Gemstone Mimicry runs one chosen attack of the opposing Active as its own, without paying that attack's cost, only when that Active is a Tera creature; otherwise it does nothing."),
        reprints [("ASC", "97"), ("ASC", "238")]
    => creature(Darkness, 0).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        0,
        |b| {
            b.copy_opp_active_attack_if_tera();
        },
    )?]);

    "90" basic("Mankey", Fighting, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. Distinct from PBL/42. One Fighting flips a coin and deals 30 on heads or nothing on tails.")
    => creature(Psychic, 1).attacks(vec![attack(cost_f(1), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "91" stage1("Primeape", Fighting, 110).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Fighting evolving from Mankey, 110 HP, weak Psychic, retreat 2. Distinct from PBL/43. One Fighting forces a chosen opposing Benched creature into the Active Spot and deals 30 to that new Active (does nothing if the opponent has no Bench or if the switch is blocked by an attack-effect shield).")
    => creature(Psychic, 2)
        .evolves("Mankey")
        .attacks(vec![attack(cost_f(1), 0, |b| {
            b.switch_active_filtered(Opponent, Actor, BoardFilter::BenchOnly)
                .when(Condition::LastCountPositive, |b| {
                    b.deal_active_damage(30);
                });
        })?]);

    "92" stage2("Annihilape", Fighting, 150)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 2 Fighting evolving from Primeape, 150 HP, weak Psychic, retreat 2. Distinct from SSP/100 and PBL/41. While bearing 2 or more damage counters and its Ability is active, its attacks deal 120 more damage to the opposing Active before Weakness and Resistance. Two Fighting deal 160 and prevent this creature from using that attack slot during its owner's next turn.")
    => creature(Psychic, 2)
        .evolves("Primeape")
        .passive(PassiveEffect::ActiveDamageBoostWhileCondition {
            cond: Condition::HostDamageCountersAtLeast(2),
            amount: 120,
        })
        .attacks(vec![attack(cost_f(2), 160, |b| {
            b.deal_active_damage(160)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "93" basic("Ethan's Sudowoodo", Fighting, 110).traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock, CoinFlipChance])
        .verified("Ethan-trait Basic Fighting, 110 HP, weak Grass, retreat 1. One Fighting deals 20 and locks the opposing Active out of retreating during the opponent's next turn. Two Colorless flip a coin; heads copies one chosen attack of the opposing Active as this attack.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_f(1), 20, |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(cost_c(2), 0, |b| {
            b.on_heads(|b| {
                b.copy_opp_attack(BoardFilter::ActiveOnly);
            });
        })?,
    ]);

    "94" basic("Team Rocket's Larvitar", Fighting, 70).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Team Rocket-trait Basic Fighting, 70 HP, weak Grass, retreat 1. One Colorless deals 10 and discards the top card of the opponent's deck.")
    => creature(Grass, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).discard_top_deck(Opponent, 1);
    })?]);

    "95" stage1("Team Rocket's Pupitar", Fighting, 100).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Team Rocket-trait Stage 1 Fighting from Team Rocket's Larvitar, 100 HP, weak Grass, retreat 2. One Colorless deals 30, searches the deck for an evolution of this creature, evolves it immediately, and shuffles (no-op on an empty deck).")
    => creature(Grass, 2)
        .evolves("Team Rocket's Larvitar")
        .attacks(vec![attack(cost_c(1), 30, |b| {
            b.deal_active_damage(30).search_and_evolve_host_from_deck();
        })?]);

    "97" basic("Nosepass", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, weak Grass, retreat 3. One Fighting deals 20; three Colorless deal 40.")
    => creature(Grass, 3).attacks(vec![
        plain_attack(cost_f(1), 20)?,
        plain_attack(cost_c(3), 40)?,
    ]);

    "98" stage1("Probopass", Fighting, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Nosepass, 140 HP, weak Grass, retreat 3. One Fighting deals 40. Three Colorless deal 70, or 140 while any Stadium is in play.")
    => creature(Grass, 3).evolves("Nosepass").attacks(vec![
        plain_attack(cost_f(1), 40)?,
        attack(cost_c(3), 70, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(140);
                },
                |b| {
                    b.deal_active_damage(70);
                },
            );
        })?,
    ]);

    "99" basic("Meditite", Fighting, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. One Fighting flips a coin for a single hit of 30 on heads or 10 on tails.")
    => creature(Psychic, 1).attacks(vec![attack(cost_f(1), 10, |b| {
        flip_damage(b, 30, 10);
    })?]);

    "101" basic("Regirock ex", Fighting, 230).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Fighting ex (2 Prizes), 230 HP, weak Grass, retreat 3. One Colorless attaches up to 2 Basic Fighting Energy cards from the owner's discard pile to this creature (skipped if none are discarded). Fighting plus three Colorless deal 140, or 280 against an opposing Stage 2 Active. Equivalent printing: https://limitlesstcg.com/cards/DRI/214."),
        reprints [("DRI", "214")]
    => creature(Grass, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            let basic_fighting = CardFilter::BasicEnergyOfElement(Fighting);
            b.when(discarded(basic_fighting, 1), |b| {
                pick(
                    b,
                    PickZone::Discard,
                    basic_fighting,
                    0,
                    2,
                    PickDest::AttachToHost,
                    false,
                );
            });
        })?,
        attack(EnergyCost::single(Fighting, 1, 3), 140, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Stage2,
                },
                |b| {
                    b.deal_active_damage(280);
                },
                |b| {
                    b.deal_active_damage(140);
                },
            );
        })?,
    ]);

    "102" basic("Cynthia's Gible", Fighting, 70).traits(TRAIT_CYNTHIA).cats(&[ActiveAttackDamage])
        .verified("Its 20-damage attack keeps the Weakness multiplier and bypasses Resistance."),
        reprints [("ASC", "109")]
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 20, |b| {
        b.deal_active_damage_opts(20, true, false, false);
    })?]);

    "103" stage1("Cynthia's Gabite", Fighting, 100).traits(TRAIT_CYNTHIA)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can fetch one Cynthia-trait creature per turn. Show the selection, move it to hand, and shuffle. Its attack hits for 40."),
        reprints [("ASC", "110")]
    => creature(Grass, 1)
        .evolves("Cynthia's Gible")
        .ability(search_ability(CardFilter::CreatureWithTrait(
            TRAIT_CYNTHIA,
        ))?)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 40)?]);

    "104" stage2("Cynthia's Garchomp ex", Fighting, 330).ex().traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage, DrawCards, EnergyRemoval])
        .verified("After the 100-damage hit, the attacker can refill its hand to six. The 260-damage hit sends every Energy on the attacker to discard."),
        reprints [("ASC", "111"), ("DRI", "215"), ("DRI", "232"), ("DRI", "241")]
    => creature(Grass, 0).evolves("Cynthia's Gabite").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 100, |b| {
            b.deal_active_damage(100);
            b.unless(Condition::HandSizeBelow(6), |b| {
                b.halt();
            });
            b.unless(Condition::DeckNonEmpty(Actor), |b| {
                b.halt();
            });
            let draw = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to(&[done, draw])
                .bind_label(draw)
                .draw_until_hand_size(6)
                .bind_label(done);
        })?,
        attack(EnergyCost::single(Fighting, 2, 0), 260, |b| {
            b.deal_active_damage(260).move_host_energy(
                0,
                u8::MAX,
                CardFilter::AnyEnergy,
                false,
                false,
            );
        })?,
    ]);

    "105" basic("Hippopotas", Fighting, 90).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Fighting, 90 HP, weak Grass, retreat 3. One Fighting deals 10, then forces the opponent to switch their Active to the Bench with the opponent choosing the replacement.")
    => creature(Grass, 3).attacks(vec![attack(cost_f(1), 10, |b| {
        b.deal_active_damage(10)
            .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
    })?]);

    "107" basic("Mudbray", Fighting, 90).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 90 HP, weak Grass, retreat 3. Fighting plus Colorless flips coins until tails and deals 40 per heads.")
    => creature(Grass, 3).attacks(vec![attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(0, 40, DamageScale::LastCount, false);
    })?]);

    "108" stage1("Mudsdale", Fighting, 150).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Mudbray, 150 HP, weak Grass, retreat 3. Passive Ability cuts incoming attack damage by 30 after Weakness and Resistance. Two Fighting plus Colorless deal 130.")
    => creature(Grass, 3)
        .evolves("Mudbray")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 2, 1), 130)?]);

    "111" basic("Cornerstone Mask Ogerpon", Fighting, 110)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting, 110 HP, weak Grass, retreat 1. One Colorless searches the deck for up to 1 Basic Fighting Energy card, reveals and attaches it to any friendly creature, and shuffles (no-op on empty deck). Two Fighting plus Colorless deal 100 and discard the top card of the opponent's deck.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Fighting),
                    0,
                    1,
                    PickDest::AttachToChosenActorSlots,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Fighting, 2, 1), 100, |b| {
            b.deal_active_damage(100).discard_top_deck(Opponent, 1);
        })?,
    ]);

    "112" basic("Team Rocket's Ekans", Darkness, 70).traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Team Rocket-trait Basic Darkness, 70 HP, weak Fighting, retreat 1. One Colorless flips a coin and Paralyzes the opposing Active on heads. One Darkness deals 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
    ]);

    "114" basic("Team Rocket's Nidoran♀", Darkness, 70).traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Team Rocket-trait Basic Darkness, 70 HP, weak Fighting, retreat 1. One Darkness flips a coin; heads deals 30 and tails does nothing.")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "117" basic("Team Rocket's Nidoran♂", Darkness, 70).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Team Rocket-trait Basic Darkness, 70 HP, weak Fighting, retreat 1. One Darkness deals 10; Darkness plus Colorless deals 30.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 30)?,
    ]);

    "118" stage1("Team Rocket's Nidorino", Darkness, 100).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness with the Team Rocket trait evolving from Team Rocket's Nidoran♂, 100 HP, Fighting Weakness, retreat 2. Darkness plus Colorless hits for 30. Two Darkness plus Colorless hit for 60, or 120 if the opposing Active already has damage on it.")
    => creature(Fighting, 2).evolves("Team Rocket's Nidoran♂").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 1), 30)?,
        attack(EnergyCost::single(Darkness, 2, 1), 60, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
    ]);

    "120" basic("Team Rocket's Zubat", Darkness, 50).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ApplySpecialCondition])
        .verified("Basic Darkness with the Team Rocket trait, 50 HP, Lightning Weakness, Fighting Resistance, retreat 1. One Darkness Poisons the opposing Active with no damage.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        0,
        |b| {
            b.apply_condition(Opponent, COND_POISONED);
        },
    )?]);

    "121" stage1("Team Rocket's Golbat", Darkness, 80).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness with the Team Rocket trait evolving from Team Rocket's Zubat, 80 HP, Lightning Weakness, Fighting Resistance, retreat 1. Optional Ability on evolving from hand during its owner's turn places 2 damage counters on one chosen opposing creature (respects effect shields and bench counter protection). One Darkness hits for 30 and Confuses the opposing Active.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Team Rocket's Zubat")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.place_counters_on_chosen_opp_slot(2);
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_condition(Opponent, COND_CONFUSED);
        })?]);

    "127" basic("Team Rocket's Murkrow", Darkness, 80).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Deceit fetches one Supporter from the deck, shown to both players, and randomizes the deck. Torment hits for 30 and picks one attack of the opposing Active; that creature cannot use it during the opponent's next turn."),
        reprints [("ASC", "126"), ("DRI", "200")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::colorless(1), 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::Supporter,
                0,
                1,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?,
        attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
            b.deal_active_damage(30).lock_chosen_opp_attack_slot();
        })?,
    ]);

    "129" basic("Cynthia's Spiritomb", Darkness, 70).traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage])
        .verified("Each counter on a friendly Benched Cynthia-trait creature contributes 10 damage. Skip Weakness and apply Resistance normally."),
        reprints [("ASC", "133"), ("ASC", "244")]
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::colorless(1), 0, |b| {
        b.deal_scaled_damage_opts(
            0,
            10,
            DamageScale::BoardDamageCounters(Actor, BoardFilter::BenchWithTrait(TRAIT_CYNTHIA)),
            false,
            true,
            false,
        );
    })?]);

    "130" basic("Marnie's Purrloin", Darkness, 60).traits(TRAIT_MARNIE)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness with the Marnie trait, 60 HP, Grass Weakness, retreat 1. One Darkness hits for 20, or 60 when the opposing Active is a Pokémon ex (every Rule Box creature in the pool is an ex).")
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        20,
        |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(60);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        },
    )?]);

    "131" stage1("Marnie's Liepard", Darkness, 100).traits(TRAIT_MARNIE)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness with the Marnie trait evolving from Marnie's Purrloin, 100 HP, Grass Weakness, retreat 1. Two Darkness hit for 70, or 140 when the opposing Active is a Pokémon ex (every Rule Box creature in the pool is an ex).")
    => creature(Grass, 1).evolves("Marnie's Purrloin").attacks(vec![attack(
        EnergyCost::single(Darkness, 2, 0),
        70,
        |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(140);
                },
                |b| {
                    b.deal_active_damage(70);
                },
            );
        },
    )?]);

    "132" basic("Marnie's Scraggy", Darkness, 70).traits(TRAIT_MARNIE)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, retreat 1. Two Darkness plus Colorless hit for 50 and discard one Energy attached to the opposing Active.")
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Darkness, 2, 1),
        50,
        |b| {
            b.deal_active_damage(50).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy {
                    special_only: false,
                },
            );
        },
    )?]);

    "133" stage1("Marnie's Scrafty", Darkness, 120).traits(TRAIT_MARNIE)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness with the Marnie trait evolving from Marnie's Scraggy, 120 HP, Grass Weakness, retreat 2. One Darkness hits for 40. Two Darkness plus Colorless hit for 160 and deal 30 recoil damage to the attacker.")
    => creature(Grass, 2).evolves("Marnie's Scraggy").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 40)?,
        attack(EnergyCost::single(Darkness, 2, 1), 160, |b| {
            b.deal_active_damage(160).self_attack_damage(30);
        })?,
    ]);

    "134" basic("Marnie's Impidimp", Darkness, 70).traits(TRAIT_MARNIE)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, retreat 1. A one-Colorless attack draws one card with no damage; a one-Darkness attack deals 10.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
    ]);

    "135" stage1("Marnie's Morgrem", Darkness, 100).traits(TRAIT_MARNIE).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from the Marnie-trait Impidimp, Darkness with the Marnie trait, 100 HP, Grass Weakness, retreat 1. Its two-Darkness attack deals a flat 60.")
    => creature(Grass, 1)
        .evolves("Marnie's Impidimp")
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?]);

    "136" stage2("Marnie's Grimmsnarl ex", Darkness, 320).ex().traits(TRAIT_MARNIE)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 2 ex from Marnie's Morgrem, Darkness 320 HP (2 prizes), Marnie trait. Optional trigger when evolved from hand on its owner's turn: pull up to 5 basic Darkness Energy from the deck, attach them among own Marnie-trait creatures in any split, then shuffle. Two-Darkness attack for 180 that also hits one opposing Benched creature for 30 (no Weakness/Resistance on the Bench). Weak Grass, retreat 2. Reprint https://limitlesstcg.com/cards/ASC/287 shares this text."),
        reprints [("ASC", "287")]
    => creature(Grass, 2)
        .evolves("Marnie's Morgrem")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Darkness),
                0,
                5,
                PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_MARNIE)),
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Darkness, 2, 0),
            180,
            |b| {
                b.deal_active_damage(180).bench_snipe_filtered(
                    30,
                    BoardFilter::BenchOnly,
                    false,
                    1,
                );
            },
        )?]);

    "137" basic("Marnie's Morpeko", Darkness, 70).traits(TRAIT_MARNIE)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, free retreat. Three Colorless hit for 20 plus 40 per Darkness Energy unit attached to the attacker.")
    => creature(Grass, 0).attacks(vec![attack(cost_c(3), 20, |b| {
        b.deal_scaled_damage(
            20,
            40,
            DamageScale::HostEnergyOfElement(Some(Darkness)),
            false,
        );
    })?]);

    "138" basic("Arven's Maschiff", Darkness, 70).traits(TRAIT_ARVEN)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness with the Arven trait, 70 HP, Grass Weakness, retreat 2. One Colorless hits for 10. Three Colorless hit for 50.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(3), 50)?,
    ]);

    "139" stage1("Arven's Mabosstiff ex", Darkness, 270).ex().traits(TRAIT_ARVEN)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness ex (2 Prizes) with the Arven trait evolving from Arven's Maschiff, 270 HP, Grass Weakness, retreat 3. One Colorless hits for 150 while undamaged or 30 once damaged. Three Colorless hit for 210 and prevent this creature from using that attack slot during its owner's next turn. Equivalent printings: https://limitlesstcg.com/cards/DRI/218, https://limitlesstcg.com/cards/DRI/235."),
        reprints [("DRI", "218"), ("DRI", "235")]
    => creature(Grass, 3).evolves("Arven's Maschiff").attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.if_else(
                Condition::HostDamaged,
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(150);
                },
            );
        })?,
        attack(cost_c(3), 210, |b| {
            b.deal_active_damage(210)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "140" stage1("Forretress", Metal, 130)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Metal evolving from Pineco, 130 HP, Fire Weakness, Grass Resistance, retreat 2. One Colorless hits for 20, then optionally moves any number of attached Metal-providing Energy cards among friendly creatures (skip option allows moving zero). Metal plus three Colorless flips four fair coins and deals 80 per heads as one hit.")
    => creature(Fire, 2).resist(Grass).evolves("Pineco").attacks(vec![
        attack(cost_c(1), 20, |b| {
            let metal = CardFilter::EnergyProviding(Metal);
            b.deal_active_damage(20).when(
                Condition::CanMoveEnergy {
                    src: BoardFilter::Any,
                    dst: BoardFilter::Any,
                    energy: metal,
                },
                |b| {
                    let skip = b.declare_label();
                    let go = b.declare_label();
                    b.choose_mode_to(&[skip, go])
                        .bind_label(go)
                        .move_energy_between(
                            BoardFilter::Any,
                            BoardFilter::Any,
                            metal,
                            ANY_AMOUNT,
                        )
                        .bind_label(skip);
                },
            );
        })?,
        attack(EnergyCost::single(Metal, 1, 3), 0, |b| {
            damage_per_heads(b, 4, 80);
        })?,
    ]);

    "141" basic("Skarmory", Metal, 110)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal, 110 HP, Lightning Weakness, Fighting Resistance, retreat 1. One Colorless heals 50 damage from the attacker and stops it from retreating during its owner's next turn. Metal plus Colorless hits for 60.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(50).apply_slot_lock(
                SlotTarget::Host,
                HostLockKind::CantRetreatOppActive,
                UNTIL_END_OF_NEXT_OWN_TURN,
            );
        })?,
        plain_attack(EnergyCost::single(Metal, 1, 1), 60)?,
    ]);

    "142" basic("Steven's Skarmory", Metal, 120).traits(TRAIT_STEVEN)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Metal with the Steven trait, 120 HP, Lightning Weakness, Fighting Resistance, retreat 1. Two Colorless hit for 30. Two Metal plus Colorless deal 50 damage to two distinct opposing creatures (capped by availability; Weakness and Resistance apply only to the Active).")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        plain_attack(cost_c(2), 30)?,
        attack(EnergyCost::single(Metal, 2, 1), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 2,
                distinct: true,
                all_matching: false,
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
    ]);

    "143" basic("Steven's Beldum", Metal, 70).traits(TRAIT_STEVEN)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Metal with the Steven trait, 70 HP, Fire Weakness, Grass Resistance, retreat 1. Metal plus Colorless hits for 30.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 1), 30)?]);

    "144" stage1("Steven's Metang", Metal, 100).traits(TRAIT_STEVEN)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Metal with the Steven trait evolving from Steven's Beldum, 100 HP, Fire Weakness, Grass Resistance, retreat 2. Metal plus Colorless hits for 70 and stops this creature from attacking during its owner's next turn.")
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Steven's Beldum")
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 1), 70, |b| {
            b.deal_active_damage(70)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "147" basic("Team Rocket's Rattata", Colorless, 50).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Colorless Team Rocket's creature, 50 HP, weak Fighting, retreat 1. One Colorless deals 10 and Poisons the opposing Active.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10)
            .apply_condition(Opponent, COND_POISONED);
    })?]);

    "148" stage1("Team Rocket's Raticate", Colorless, 90).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Colorless Team Rocket's creature evolving from Team Rocket's Rattata, 90 HP, weak Fighting, retreat 1. One Colorless deals 90 and flips 2 coins; if both are tails, the attacker also takes 90 self-damage. Equivalent printing: https://limitlesstcg.com/cards/DRI/202."),
        reprints [("DRI", "202")]
    => creature(Fighting, 1)
        .evolves("Team Rocket's Rattata")
        .attacks(vec![attack(cost_c(1), 90, |b| {
            b.deal_active_damage(90).coin_flip(
                |b| {
                    b.on_heads(|_| {});
                },
                |b| {
                    b.on_tails(|b| {
                        b.self_attack_damage(90);
                    });
                },
            );
        })?]);

    "151" basic("Kangaskhan", Colorless, 120).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless, 120 HP, weak Fighting, retreat 2. Two Colorless deal 50. Three Colorless flip 2 coins and deal 90 per heads (no hit on double tails). Equivalent printing: https://limitlesstcg.com/cards/DRI/204."),
        reprints [("DRI", "204")]
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(cost_c(3), 0, |b| damage_per_heads(b, 2, 90))?,
    ]);

    "152" basic("Tauros", Colorless, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 130 HP, weak Fighting, retreat 2. One Colorless deals 30. Two Colorless deal 50, or 100 when the opposing Active is an Evolution creature.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(cost_c(2), 50, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Evolution,
                },
                |b| {
                    b.deal_active_damage(100);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        })?,
    ]);

    "153" basic("Team Rocket's Porygon", Colorless, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[OpponentHandRevealDiscard])
        .verified("One unit pays for an attack with no damage. The attacker discards one hand card if possible. Only after that discard does the defender's controller choose a discard from their own hand.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.discard_hand_exactly(Actor, 1)
            .when(Condition::LastCountPositive, |b| {
                b.discard_hand_exactly(Opponent, 1);
            });
    })?]);

    "154" stage1("Team Rocket's Porygon2", Colorless, 90).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("For three units, count the attacking player's discarded Team Rocket Supporters, including duplicates. Each contributes 20 damage.")
    => creature(Fighting, 1)
        .evolves("Team Rocket's Porygon")
        .attacks(vec![attack(cost_c(3), 0, |b| {
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::ZoneCount(
                    Actor,
                    PickZone::Discard,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                ),
                false,
            );
        })?]);

    "155" stage2("Team Rocket's Porygon-Z", Colorless, 140).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 2 Colorless Team Rocket's creature evolving from Team Rocket's Porygon2, 140 HP, weak Fighting, retreat 1. Once-per-turn-per-copy Ability discards 2 cards from hand to draw 1 (requires at least 2 discardable hand cards and a non-empty deck). Two Colorless deal 20 per Supporter with Team Rocket in its name in the attacker's discard pile.")
    => creature(Fighting, 1)
        .evolves("Team Rocket's Porygon2")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasHandDiscardable(2),
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                2,
                2,
                PickDest::ActorDiscard,
                false,
            );
            b.draw(Actor, 1);
        })?)
        .attacks(vec![attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::ZoneCount(
                    Actor,
                    PickZone::Discard,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                ),
                false,
            );
        })?]);

    "156" basic("Taillow", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Lightning, resist Fighting (-30), retreat 1. One Colorless deals 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 20)?]);

    "157" stage1("Swellow", Colorless, 100).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 1 Colorless evolving from Taillow, 100 HP, weak Lightning, resist Fighting (-30), free retreat. One Colorless draws 3 cards. Two Colorless deal 70.")
    => creature(Lightning, 0)
        .resist(Fighting)
        .evolves("Taillow")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.draw(Actor, 3);
            })?,
            plain_attack(cost_c(2), 70)?,
        ]);

    "160" basic("Squawkabilly", Colorless, 70).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Colorless, 70 HP, weak Lightning, resist Fighting (-30), retreat 1. One Colorless deals 20 and lets the attacker optionally force the opponent to switch their Active with an opponent-chosen Benched creature (no prompt when the opponent has no Bench).")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).when(
                Condition::HasBenchCreature(Opponent),
                |b| {
                    let skip = b.declare_label();
                    let swap = b.declare_label();
                    let done = b.declare_label();
                    b.choose_mode_to(&[skip, swap])
                        .bind_label(skip)
                        .jump_to(done)
                        .bind_label(swap)
                        .switch_active_filtered(Opponent, Opponent, BoardFilter::BenchOnly)
                        .bind_label(done);
                },
            );
        })?]);

    "162" tool("Cynthia's Power Weight").cats(&[ContinuousStatModifier])
        .verified("This Tool raises its holder's maximum HP by 70 while the holder has the Cynthia trait.")
    => passive(PassiveEffect::MaxHpBonusIfTrait {
        trait_mask: TRAIT_CYNTHIA,
        amount: 70,
    });

    "164" item("Energy Recycler").cats(&[DiscardRecovery])
        .draft_src("https://limitlesstcg.com/cards/DRI/164", "Return one through five basic Energy from the public discard to the deck, then randomize it."),
        reprints [("POR", "108")]
    => trainer(|b| {
        b.precondition(discarded(CardFilter::BasicEnergy, 1));
        pick(b, Discard, CardFilter::BasicEnergy, 1, 5, ActorDeck, false);
        b.shuffle_deck(Actor);
    })?;

    "165" supporter("Ethan's Adventure").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/DRI/165; official-rulebook-2026-02", "This Supporter finds at most three cards in the deck. Each may be a Basic Fire Energy or one of Ethan's creatures. Show the selections, add them to hand and shuffle."),
        reprints [("DRI", "221"), ("DRI", "236")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::CreatureWithTraitOrBasicEnergyOfElement(TRAIT_ETHAN, Fire),
            0,
            3,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "168" item("Sacred Ash").cats(&[DiscardRecovery])
        .verified_src("limitless:DRI/168; official-errata-2026-01", "The January 2026 correction permits a partial return. Choose one to five creatures in your discard pile and shuffle them into your deck."),
        reprints [("POR", "115")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: CardFilter::AnyCreature,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            CardFilter::AnyCreature,
            1,
            5,
            PickDest::ActorDeck,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "169" stadium("Spikemuth Gym").cats(&[DeckSearchAndShuffle])
        .verified("Stadium usable by whichever player is taking the turn, once in each of their turns: find up to one Marnie-trait Pokémon in the deck, show it, take it into hand, and randomize the deck.")
    => stadium_draft(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::HasTrait(TRAIT_MARNIE),
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "170" supporter("Team Rocket's Archer").traits(TRAIT_TEAM_ROCKET).cats(&[HandShuffleDraw])
        .verified("Only playable right after the opponent's turn in which a friendly Team Rocket creature was Knocked Out. Both hands go back into their decks and are randomized; the user then draws five and the opponent three."),
        reprints [("ASC", "201"), ("DRI", "223")]
    => trainer(|b| {
        b.precondition(Condition::OppKoLastTurnWithTrait(TRAIT_TEAM_ROCKET))
            .any_preconditions([
                Condition::HandNonEmpty(Actor),
                Condition::DeckNonEmpty(Actor),
                Condition::HandNonEmpty(Opponent),
                Condition::DeckNonEmpty(Opponent),
            ])
            .shuffle_hand_into_deck(Actor)
            .shuffle_hand_into_deck(Opponent)
            .draw(Actor, 5)
            .draw(Opponent, 3);
    })?;

    "171" supporter("Team Rocket's Ariana").traits(TRAIT_TEAM_ROCKET).cats(&[DrawCards])
        .verified("Refills the hand to five cards, or to eight when every friendly creature in play is a Team Rocket creature. Unplayable with an empty deck or when it would draw nothing."),
        reprints [("ASC", "202"), ("DRI", "224"), ("DRI", "237")]
    => trainer(|b| {
        let all_rocket = Condition::AllOwnBoardMatch(ROCKET);
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HandSizeBelow(ARIANA_FULL),
        ])
        .any_preconditions([Condition::HandSizeBelow(ARIANA_BASE), all_rocket])
        .if_else(
            all_rocket,
            |b| {
                b.draw_until_hand_size(ARIANA_FULL);
            },
            |b| {
                b.draw_until_hand_size(ARIANA_BASE);
            },
        );
    })?;

    "173" stadium("Team Rocket's Factory").traits(TRAIT_TEAM_ROCKET).cats(&[DrawCards])
        .verified("Stadium usable once in each player's own turn, by whichever player's turn it is, only after that player has played a Team Rocket's Supporter from hand this turn: they may draw two cards."),
        reprints [("ASC", "203")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::SupporterPlayedThisTurn {
                trait_mask: TRAIT_TEAM_ROCKET,
            },
            Condition::DeckNonEmpty(Actor),
        ])
        .draw(Actor, 2);
    })?;

    "174" supporter("Team Rocket's Giovanni").traits(TRAIT_TEAM_ROCKET).cats(&[SwitchActive])
        .verified("Needs a Team Rocket Active and a Team Rocket on the Bench; the user swaps them, then picks which opposing Benched creature becomes the opposing Active (skipped if that Bench is empty)."),
        reprints [("ASC", "204"), ("DRI", "225"), ("DRI", "238")]
    => trainer(|b| {
        let rocket_bench = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
        b.preconditions([
            Condition::OwnActiveMatches(ROCKET),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: rocket_bench,
            },
        ])
        .switch_active_filtered(Actor, Actor, rocket_bench)
        .switch_active(Opponent);
    })?;

    "175" item("Team Rocket's Great Ball").traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, DeckSearchAndShuffle])
        .verified("Team Rocket Item requiring a non-empty deck. Flips a coin: heads searches the deck for up to 1 Evolution Team Rocket creature and reveals it into hand; tails does the same for a Basic Team Rocket creature; then shuffles the deck.")
    => predicate_draft(dri_175_team_rockets_great_ball);

    "176" supporter("Team Rocket's Petrel").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Supporter fetching one Trainer of any kind from the deck, shown to the opponent, then the deck is randomized."),
        reprints [("ASC", "207"), ("DRI", "226")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::AnyTrainer,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "177" supporter("Team Rocket's Proton").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Exempt from the first-player opening-turn Supporter ban. Fetch as many as three Basic Team Rocket creatures from the deck, shown to both players, then randomize the deck."),
        reprints [("ASC", "208"), ("DRI", "227")]
    => CardDraft {
        allow_turn_one_first_supporter: true,
        ..trainer(|b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicCreatureWithTrait(TRAIT_TEAM_ROCKET),
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?
    };

    "178" item("Team Rocket's Transceiver").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Search the deck for up to one Team Rocket Supporter, reveal it to hand, then shuffle."),
        reprints [("ASC", "209"), ("ASC", "263")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.shuffle_deck(Actor);
        });
    })?;

    "179" item("Team Rocket's Venture Bomb").traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, PlaceDamageCounters])
        .verified("Team Rocket Item. Flips a coin: heads puts 2 damage counters on 1 chosen opposing creature (respecting counter shields); tails puts 2 damage counters on the user's Active creature.")
    => trainer(|b| {
        b.coin_flip(
            |b| {
                b.place_counters_on_chosen_opp_slot(2);
            },
            |b| {
                b.place_counters_on_seat_active(Actor, 2);
            },
        );
    })?;

    "180" stadium("Team Rocket's Watchtower").traits(TRAIT_TEAM_ROCKET).cats(&[PlayRestrictionLock])
        .draft("Suppress abilities of in-play Colorless creatures on either side."),
        reprints [("ASC", "210")]
    => passive(PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::HasElement(Colorless),
    });

    "182" special_energy("Team Rocket's Energy").traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier])
        .verified("Only a Rocket host can keep this attachment. Its two units can pay Psychic, Darkness, or a mix of both."),
        reprints [("ASC", "217")]
    => energy(EnergyProvision::TraitRestrictedDual {
        trait_mask: TRAIT_TEAM_ROCKET,
        elem_a: Psychic,
        elem_b: Darkness,
    });
}
/// Ariana's default and all-Team-Rocket hand-size targets.
const ARIANA_BASE: u8 = 5;

const ARIANA_FULL: u8 = 8;

/// Team Rocket's creatures needed in play before Mewtwo ex may attack.
const MEWTWO_MIN_ROCKETS: u8 = 4;

const ROCKET: BoardFilter = BoardFilter::HasTrait(TRAIT_TEAM_ROCKET);

pub(super) const TAROUNTULA: &str = "Team Rocket's Tarountula";

fn adventure_filter() -> CardFilter {
    CardFilter::HasSpecies(registry_species("Ethan's Adventure"))
}

fn search_ability(filter: CardFilter) -> Result<AbilityDraft, BuildError> {
    ability(None, false, |b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
        b.shuffle_deck(Actor);
    })
}

// No additional helpers required for slice DRI_02_42_64.

// No extra slice-local helpers required for DRI_04_93_117.

// Requires `use prizeline_dsl::ProgramBuilder;` in scope.

fn dri_175_team_rockets_great_ball(
    draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let evolution_rocket = predicates
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            stage_mask: (1 << Stage::Stage1 as u8) | (1 << Stage::Stage2 as u8),
            trait_any: TRAIT_TEAM_ROCKET,
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    predicated_trainer(draft, predicates, |b| {
        b.precondition(Condition::DeckNonEmpty(Actor)).coin_flip(
            |b| {
                pick(
                    b,
                    PickZone::Deck,
                    evolution_rocket,
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
            },
            |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicCreatureWithTrait(TRAIT_TEAM_ROCKET),
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
            },
        );
        b.shuffle_deck(Actor);
    })
}
