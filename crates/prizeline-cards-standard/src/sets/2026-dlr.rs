//! `DLR`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger};
use crate::traits::{TRAIT_LEGENDARY, TRAIT_MEGA};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, CardFilter, Condition,
    Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

define_set! {
    "DLR";
    prelude {
        use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};
        use PickZone::{Deck, Discard, Hand};
        use RelSeat::Actor;
    }

    "1" basic("Heracross", Grass, 130).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Grass, 130 HP, weak Fire, retreat 3. One Grass deals 20 and draws 2 cards. Two Grass plus Colorless deal 130 and deal 30 recoil damage to the attacker.")
    => creature(Fire, 3).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 2);
        })?,
        attack(EnergyCost::single(Grass, 2, 1), 130, |b| {
            b.deal_active_damage(130).self_attack_damage(30);
        })?,
    ]);

    "2" basic("Surskit", Grass, 50).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Colorless searches the deck for up to 2 copies of the same species onto the Bench and shuffles (no-op with an empty deck or full Bench). One Grass deals 10.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, CardFilter::SameSpeciesAsSource, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
    ]);

    "4" basic("Cacnea", Grass, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("One Colorless deals a single hit of 20 on heads or 10 on tails.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(1), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(20);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "5" stage1("Cacturne", Grass, 130).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("One Colorless deals 30 to a chosen enemy. One Grass deals 10 plus 50 per opposing creature with a functioning Ability.")
    => CardDraft {
        with_predicates: Some(cacturne_attacks),
        ..creature(Fire, 2).evolves("Cacnea")
    };

    "8" basic("Shaymin", Grass, 80).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 1. Distinct from DRI/10. One Grass deals 20 to the opposing Active and 20 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields).")
    => creature(Fire, 1).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 0),
        20,
        |b| {
            b.deal_active_damage(20)
                .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
        },
    )?]);

    "9" basic("Virizion", Grass, 120).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Grass, 120 HP, weak Fire, retreat 1. One Colorless draws 2 cards. Two Grass plus Colorless deal 110.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Grass, 2, 1), 110)?,
    ]);

    "10" basic("Wimpod", Grass, 70).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 3. Ability waives this creature's Retreat Cost while the opponent has any Pokémon ex in play (clamping to zero over increases). One Grass deals 10.")
    => creature(Fire, 3)
        .gated_passive(
            Some(opp_has(EX)),
            PassiveEffect::RetreatCostReduction { amount: u8::MAX },
        )
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 10)?]);

    "11" stage1("Mega Golisopod ex", Grass, 340).mega_ex()
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Grass Mega ex from Wimpod (3 Prizes), 340 HP, weak Fire, retreat 3. One Grass deals 60, or 220 if the opposing Active already bears damage. Three Colorless deal 160 and prevent the defending Active from retreating next turn. Equivalent printings: https://limitlesstcg.com/cards/DLR/118, https://limitlesstcg.com/cards/DLR/135."),
        reprints [("DLR", "118"), ("DLR", "135")]
    => creature(Fire, 3).evolves("Wimpod").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 60, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(220);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
        attack(cost_c(3), 160, |b| {
            b.deal_active_damage(160)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "12" basic("Sprigatito", Grass, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Grass flips a coin for a single hit of 30 on heads or 10 on tails. Equivalent printing: https://limitlesstcg.com/cards/DLR/105."),
        reprints [("DLR", "105")]
    => creature(Fire, 1).attacks(vec![attack(
        EnergyCost::single(Grass, 1, 0),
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

    "13" stage1("Floragato", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Sprigatito, 90 HP, weak Fire, retreat 1. Two Grass deal a flat 60.")
    => creature(Fire, 1)
        .evolves("Sprigatito")
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?]);

    "14" stage2("Meowscarada ex", Grass, 320).ex()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 2 Grass ex from Floragato (2 Prizes), 320 HP, weak Fire, retreat 2. Two Grass deal 120 to the opposing Active and 120 to one chosen damaged opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields).")
    => CardDraft {
        with_predicates: Some(dlr_14_meowscarada_ex_attacks),
        ..creature(Fire, 2).evolves("Floragato")
    };

    "15" basic("Smoliv", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Distinct from DRI/21. One Grass deals 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "16" stage1("Dolliv", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Smoliv, 90 HP, weak Fire, retreat 1. Distinct from DRI/22. One Grass deals 40.")
    => creature(Fire, 1)
        .evolves("Smoliv")
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 40)?]);

    "17" stage2("Arboliva", Grass, 150).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 2 Grass from Dolliv, 150 HP, weak Fire, retreat 2. Once per turn per copy, its Ability forces the opponent to swap their Active to the Bench with the opponent picking the replacement. Grass plus Colorless deals 100 and heals 30 on the attacker.")
    => creature(Fire, 2)
        .evolves("Dolliv")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
        })?)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 100, |b| {
            b.deal_active_damage(100).heal_active(30);
        })?]);

    "18" basic("Growlithe", Fire, 80).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Colorless forces the opponent to swap their Active to the Bench with the opponent picking the replacement. Fire plus two Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/DLR/106."),
        reprints [("DLR", "106")]
    => creature(Water, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 2), 50)?,
    ]);

    "19" stage1("Arcanine", Fire, 150).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Growlithe, 150 HP, weak Water, retreat 4. Fire plus two Colorless deal 90, or 180 when the opponent has 4 or fewer Prizes left. Two Fire plus two Colorless deal 200 and 50 recoil to the attacker.")
    => creature(Water, 4).evolves("Growlithe").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 2), 90, |b| {
            b.if_else(
                Condition::OppPrizesAtMost(4),
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
        attack(EnergyCost::single(Fire, 2, 2), 200, |b| {
            b.deal_active_damage(200).self_attack_damage(50);
        })?,
    ]);

    "20" basic("Magmar", Fire, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 90 HP, weak Water, retreat 2. One Colorless searches the deck for up to 2 Basic Energy cards, reveals them, puts them into hand, and shuffles (nothing happens with an empty deck). Fire plus Colorless deals 30.")
    => creature(Water, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::BasicEnergy, 0, 2, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 30)?,
    ]);

    "21" stage1("Magmortar", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Magmar, 140 HP, weak Water, retreat 3. Ability, once during its owner's turn per Magmortar: attach a Basic Fire Energy, a Basic Lightning Energy, or one of each from hand to the owner's Electivire and Magmortar in any combination (both may go to one creature). Two Fire plus Colorless deal 80. Equivalent printings: https://limitlesstcg.com/cards/MEP/112, https://limitlesstcg.com/cards/DLR/107."),
        reprints [("DLR", "107"), ("MEP", "112")]
    => creature(Water, 3)
        .evolves("Magmar")
        .ability(ability(None, false, |b| {
            let partners = PickDest::AttachToMatchingActorSlots(BoardFilter::TwoSpecies(
                registry_species("Electivire"),
                registry_species("Magmortar"),
            ));
            // One or two cards of distinct elements: Fire, Lightning, or one of each.
            let energy = CardFilter::BasicEnergyOfEitherElement(Fire, Lightning);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: Hand,
                filter: energy,
                min: 1,
            })
            .pick_from_zone(Actor, Hand, energy, 1, 2, true, partners, false);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 2, 1), 80)?]);

    "22" basic("Torkoal", Fire, 130).cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Basic Fire, 130 HP, weak Water, retreat 3. Fire plus Colorless deals 30 and Burns the opposing Active. Two Fire plus Colorless deal 120 and prevent this creature from using that same attack next turn.")
    => creature(Water, 3).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 1), 30, |b| {
            b.deal_active_damage(30)
                .apply_condition(Opponent, COND_BURNED);
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "23" basic("Heat Rotom ex", Fire, 190).ex().cats(&[ActiveAttackDamage, DiscardRecovery, EnergyRemoval])
        .verified("Basic Fire ex (2 Prizes), 190 HP, weak Water, retreat 1. Two Colorless deal 30 per Basic Fire Energy in the actor's discard pile, then shuffle all counted cards back into the deck. Two Fire plus Colorless deal 170 and discard 2 Energy units from the attacker. Equivalent printing: https://limitlesstcg.com/cards/DLR/119."),
        reprints [("DLR", "119")]
    => creature(Water, 1).attacks(vec![
        attack(cost_c(2), 0, |b| {
            let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::ZoneCount(Actor, PickZone::Discard, basic_fire),
                false,
            );
            pick(
                b,
                PickZone::Discard,
                basic_fire,
                ANY_AMOUNT,
                ANY_AMOUNT,
                PickDest::ActorDeck,
                true,
            );
            b.when(Condition::LastCountPositive, |b| {
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 170, |b| {
            b.deal_active_damage(170).discard_host_energy_by_units(2);
        })?,
    ]);

    "24" basic("Heatmor", Fire, 110).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Fire, 110 HP, weak Water, retreat 1. One Fire deals 30, then flips a coin; on heads discard 1 Energy card from the opposing Active (choosing type when multiple distinct Energy are attached).")
    => creature(Water, 1).attacks(vec![attack(
        EnergyCost::single(Fire, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.slot_op(
                    SlotTarget::OppActive,
                    SlotAction::DiscardEnergy {
                        special_only: false,
                    },
                );
            });
        },
    )?]);

    "25" basic("Mantine", Water, 110).cats(&[HandShuffleDraw, ActiveAttackDamage])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. One Colorless has each player shuffle their hand into their deck and draw 4 cards. Water plus Colorless deals 30 and heals 30 on the attacker.")
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.shuffle_hand_into_deck(Actor)
                .shuffle_hand_into_deck(Opponent)
                .draw(Actor, 4)
                .draw(Opponent, 4);
        })?,
        attack(EnergyCost::single(Water, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
    ]);

    "26" basic("Kyogre", Water, 150).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 150 HP, weak Lightning, retreat 3. Distinct from MEG/34. Water plus Colorless deals 40. Two Water plus Colorless deal 100 to the opposing Active, and when a Legendary Stadium is in play also deal 50 to every opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields).")
    => creature(Lightning, 3).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 1), 40)?,
        attack(EnergyCost::single(Water, 2, 1), 100, |b| {
            b.deal_active_damage(100).when(
                Condition::StadiumMatches(CardFilter::HasTrait(TRAIT_LEGENDARY)),
                |b| {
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
                },
            );
        })?,
    ]);

    "27" basic("Frillish", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. Distinct from WHT/44 (Psychic, Item lock). One Colorless deals 10.")
    => creature(Lightning, 2).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "29" basic("Wishiwashi ex", Water, 260).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Water ex (2 Prizes), 260 HP, weak Lightning, retreat 3. Once per turn per copy while Active, heal 50 damage from this creature (requires damage). Three Water plus Colorless deal 220. Same mechanics: https://limitlesstcg.com/cards/DLR/120."),
        reprints [("DLR", "120")]
    => creature(Lightning, 3)
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::HostDamaged])
                .heal_active(50);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Water, 3, 1), 220)?]);

    "30" basic("Electabuzz", Lightning, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning, 90 HP, weak Fighting, retreat 2. One Colorless searches the deck for up to 2 Basic creatures and puts them onto the Bench, then shuffles (nothing happens with an empty deck or a full Bench). Two Lightning plus Colorless deal 60.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 1), 60)?,
    ]);

    "31" stage1("Electivire", Lightning, 140)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition, EnergyRemoval])
        .verified("Stage 1 Lightning from Electabuzz, 140 HP, weak Fighting, retreat 3. Two Colorless deal 30, then heads Paralyzes the opposing Active. Two Lightning plus two Colorless discard any number of Basic Energy cards from the attacker (the attacker's choice, possibly zero) and deal 60 per discarded card. Equivalent printing: https://limitlesstcg.com/cards/DLR/108."),
        reprints [("DLR", "108")]
    => creature(Fighting, 3).evolves("Electabuzz").attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 2), 0, |b| {
            b.move_host_energy(0, VOLTAIC_HAMMER_MAX, CardFilter::BasicEnergy, false, false)
                .deal_scaled_damage(0, 60, DamageScale::LastCount, false);
        })?,
    ]);

    "32" stage1("Jolteon", Lightning, 110).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Lightning from Eevee, 110 HP, weak Fighting, free retreat. One Lightning deals 30. Three Lightning deal 220 and discard all Energy attached to this creature.")
    => creature(Fighting, 0).evolves("Eevee").attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 30)?,
        attack(EnergyCost::single(Lightning, 3, 0), 220, |b| {
            b.deal_active_damage(220)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "33" basic("Raikou ex", Lightning, 200).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Lightning ex (2 Prizes), 200 HP, weak Fighting, free retreat. Thunder-Clad may be used on the first player's opening turn: search the deck for one Energy card, reveal and attach it to this creature, then shuffle (does nothing on an empty deck). Two Lightning plus Colorless deal 200, then flip a coin; tails prevents this creature from attacking during its owner's next turn. Same mechanics: https://limitlesstcg.com/cards/DLR/121, https://limitlesstcg.com/cards/DLR/136."),
        reprints [("DLR", "121"), ("DLR", "136")]
    => {
        let mut thunder_clad = attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::AnyEnergy,
                    0,
                    1,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?;
        thunder_clad.usable_turn_one_going_first = true;
        creature(Fighting, 0).attacks(vec![
            thunder_clad,
            attack(EnergyCost::single(Lightning, 2, 1), 200, |b| {
                b.deal_active_damage(200).on_tails(|b| {
                    b.apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                });
            })?,
        ])
    };

    "34" basic("Rotom", Lightning, 80)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 1. Lightning plus Colorless deal 50, then flip a coin; heads Paralyzes the opposing Active.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        50,
        |b| {
            b.deal_active_damage(50).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        },
    )?]);

    "36" basic("Pincurchin", Lightning, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 1. Two Colorless deal 20 per Energy unit attached across all opposing creatures. Same mechanics: https://limitlesstcg.com/cards/DLR/109."),
        reprints [("DLR", "109")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 0, |b| {
        b.deal_scaled_damage(
            0,
            20,
            DamageScale::BoardEnergy {
                seat: Opponent,
                filter: BoardFilter::Any,
                element: None,
            },
            false,
        );
    })?]);

    "37" basic("Pawmi", Lightning, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Lightning flips a coin to deal 30 on heads or 10 on tails.")
    => creature(Fighting, 1).attacks(vec![attack(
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

    "38" stage1("Pawmo", Lightning, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning from Pawmi, 90 HP, weak Fighting, retreat 1. One Lightning deals 40.")
    => creature(Fighting, 1)
        .evolves("Pawmi")
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 0), 40)?]);

    "39" stage2("Pawmot", Lightning, 150).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Stage 2 Lightning from Pawmo (Limitless text misprints Pawmi), 150 HP, weak Fighting, retreat 1. Once per turn per copy, attach one Basic Lightning Energy from the discard pile to any friendly creature in play. Lightning plus Colorless deal 100.")
    => creature(Fighting, 1)
        .evolves("Pawmo")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: Discard,
                filter: BASIC_LIGHTNING,
                min: 1,
            });
            pick(
                b,
                Discard,
                BASIC_LIGHTNING,
                1,
                1,
                PickDest::AttachToChosenActorSlots,
                false,
            );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 100)?]);

    "40" basic("Wattrel", Lightning, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Lightning, 60 HP, weak Lightning, resist Fighting (-30), retreat 1. One Lightning deals 10, then flip a coin; heads prevents all attack damage and effects to this creature during the opponent's next turn.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.apply_host_lock(
                    HostLockKind::PreventDamageAndEffects,
                    DURING_OPP_NEXT_TURN,
                );
            });
        },
    )?]);

    "42" basic("Miraidon", Lightning, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. Lightning plus Colorless deal 50. Two Lightning plus Colorless deal 120 and bar this creature from using that attack slot during its owner's next turn.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 1), 50)?,
        attack(EnergyCost::single(Lightning, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "43" basic("Drowzee", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resist Fighting (-30), retreat 2. One Psychic deals 20.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 20)?]);

    "44" stage1("Hypno", Psychic, 120).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Drowzee, 120 HP, weak Darkness, resist Fighting (-30), retreat 2. One Psychic deals 20 per card in the opponent's hand. Psychic plus Colorless deal 50 and put the opposing Active to Sleep.")
    => creature(Darkness, 2).resist(Fighting).evolves("Drowzee").attacks(vec![
        attack(cost_p(), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::HandSize(Opponent), false);
        })?,
        attack(EnergyCost::single(Psychic, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .apply_condition(Opponent, COND_ASLEEP);
        })?,
    ]);

    "46" basic("Golett", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resist Fighting (-30), retreat 3. Two Psychic deal 50.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 2, 0), 50)?]);

    "49" basic("Sandshrew", Fighting, 60).cats(&[DeckSearchAndShuffle])
        .verified("Basic Fighting, 60 HP, weak Grass, retreat 1. One Fighting searches the deck for a card that evolves from this creature, evolves it immediately, and shuffles (does nothing on an empty deck).")
    => creature(Grass, 1).attacks(vec![attack(cost_f(1), 0, |b| {
        b.search_and_evolve_host_from_deck();
    })?]);

    "50" stage1("Sandslash", Fighting, 110)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Sandshrew, 110 HP, weak Grass, retreat 1. Ability: whenever this creature is Active and damaged by an opposing attack (even if Knocked Out), place 3 damage counters on the attacking creature. One Fighting deals 60 and discards the top card of the opponent's deck.")
    => creature(Grass, 1)
        .evolves("Sandshrew")
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::PlaceCounters(3));
            },
        )?)
        .attacks(vec![attack(cost_f(1), 60, |b| {
            b.deal_active_damage(60).discard_top_deck(Opponent, 1);
        })?]);

    "51" basic("Onix", Fighting, 120).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Basic Fighting, 120 HP, Grass weakness, retreat 4. Three Colorless deal 80 and reduce attack damage taken by this creature by 30 after Weakness and Resistance during the opponent's next turn.")
    => creature(Grass, 4).attacks(vec![attack(cost_c(3), 80, |b| {
        b.deal_active_damage(80)
            .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
    })?]);

    "52" stage1("Steelix", Fighting, 190).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Fighting evolving from Onix, 190 HP, Grass weakness, retreat 4. Passive Ability reduces incoming attack damage by 60 after Weakness and Resistance while undamaged. Two Fighting plus two Colorless deal 150 ignoring Resistance.")
    => CardDraft {
        with_predicates: Some(dlr_52_steelix_gate),
        ..creature(Grass, 4)
            .evolves("Onix")
            .passive(PassiveEffect::DamageReductionFromAttacks { amount: 60 })
            .attacks(vec![attack(EnergyCost::single(Fighting, 2, 2), 150, |b| {
                b.deal_active_damage_opts(150, true, false, false);
            })?])
    };

    "53" basic("Groudon", Fighting, 150).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 150 HP, weak Grass, retreat 4. Fighting plus Colorless deals 40. Two Fighting plus Colorless deal 100, or 270 while the Stadium in play has Legendary in its name. Equivalent printing: https://limitlesstcg.com/cards/DLR/111."),
        reprints [("DLR", "111")]
    => creature(Grass, 4).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 1, 1), 40)?,
        attack(EnergyCost::single(Fighting, 2, 1), 100, |b| {
            b.if_else(
                Condition::StadiumMatches(CardFilter::HasTrait(TRAIT_LEGENDARY)),
                |b| {
                    b.deal_active_damage(270);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "55" basic("Nidoran♀", Darkness, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, Fighting weakness, retreat 1. One Colorless searches the deck for a creature, reveals it, puts it into hand, and shuffles (no-op on empty deck). One Darkness deals 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::AnyCreature,
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Element::Darkness, 1, 0), 10)?,
    ]);

    "56" stage1("Nidorina", Darkness, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness evolving from Nidoran♀, 90 HP, Fighting weakness, retreat 2. Darkness plus Colorless deals 60.")
    => creature(Fighting, 2)
        .evolves("Nidoran♀")
        .attacks(vec![plain_attack(
            EnergyCost::single(Element::Darkness, 1, 1),
            60,
        )?]);

    "57" stage2("Nidoqueen", Darkness, 170)
        .cats(&[CoinFlipChance, SwitchActive, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 2 Darkness evolving from Nidorina (correcting Limitless text display), 170 HP, Fighting weakness, retreat 3. Once-per-turn-per-copy Ability flips a coin (requires an opposing Benched creature) and switches a chosen opposing Benched creature to Active on heads. Darkness plus two Colorless deal 150 and lock this creature out of attacking during its owner's next turn.")
    => creature(Fighting, 3)
        .evolves("Nidorina")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .on_heads(|b| {
                    b.switch_active(Opponent);
                });
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Element::Darkness, 1, 2),
            150,
            |b| {
                b.deal_active_damage(150)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            },
        )?]);

    "60" basic("Sableye", Darkness, 80).cats(&[DeckSearchAndShuffle, PlaceDamageCounters])
        .verified("Basic Darkness, 80 HP, Grass weakness, retreat 1. One Darkness reveals up to 5 top cards of the opponent's deck, lets the attacker bench any Basic creatures found there on the opponent's side, and shuffles the remaining cards back into that deck (no-op on empty opponent deck). Darkness plus Colorless places 5 damage counters on one chosen opposing creature.")
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Opponent), |b| {
                b.reveal_top_to_bench(Opponent, 5, 5, BASIC);
            });
        })?,
        attack(EnergyCost::single(Element::Darkness, 1, 1), 0, |b| {
            b.place_counters_on_chosen_opp_slot(5);
        })?,
    ]);

    "61" basic("Carvanha", Darkness, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 1 (distinct from PFL 60). Darkness plus Colorless deals 20, plus 20 more on a heads coin flip.")
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Element::Darkness, 1, 1),
        20,
        |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(40);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        },
    )?]);

    "62" stage1("Sharpedo", Darkness, 120).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Darkness evolving from Carvanha, 120 HP, Grass weakness, retreat 1. Darkness plus Colorless deals 60, then flips a coin and discards an Energy from the opposing Active on heads.")
    => creature(Grass, 1)
        .evolves("Carvanha")
        .attacks(vec![attack(
            EnergyCost::single(Element::Darkness, 1, 1),
            60,
            |b| {
                b.deal_active_damage(60).on_heads(|b| {
                    b.slot_op(
                        SlotTarget::OppActive,
                        SlotAction::DiscardEnergy {
                            special_only: false,
                        },
                    );
                });
            },
        )?]);

    "63" basic("Darkrai", Darkness, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Darkness, 120 HP, Grass weakness, retreat 2. One Darkness searches the deck for up to 2 Basic Darkness Energy cards, attaches them to this creature (revealed), and shuffles (no-op on empty deck). Two Darkness plus Colorless deal 110.")
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::BasicEnergyOfElement(Element::Darkness),
                    0,
                    2,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Element::Darkness, 2, 1), 110)?,
    ]);

    "64" basic("Purrloin", Darkness, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, Grass weakness, retreat 1. One Darkness deals 20.")
    => creature(Grass, 1).attacks(vec![plain_attack(
        EnergyCost::single(Element::Darkness, 1, 0),
        20,
    )?]);

    "65" stage1("Liepard", Darkness, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness evolving from Purrloin, 110 HP, Grass weakness, retreat 1. One Darkness deals 20 per damage counter on the opposing Active. Darkness plus two Colorless deal 90.")
    => creature(Grass, 1).evolves("Purrloin").attacks(vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::OppActiveDamageCounters, false);
        })?,
        plain_attack(EnergyCost::single(Element::Darkness, 1, 2), 90)?,
    ]);

    "66" basic("Zorua", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 1. One Darkness deals 10; Darkness plus Colorless deals 30. Equivalent printing: https://limitlesstcg.com/cards/DLR/112."),
        reprints [("DLR", "112")]
    => creature(Grass, 1).attacks(vec![
        plain_attack(EnergyCost::single(Element::Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Element::Darkness, 1, 1), 30)?,
    ]);

    "67" stage1("Zoroark ex", Darkness, 270).ex().cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness ex (2 Prizes) evolving from Zorua, 270 HP, Grass weakness, retreat 2. One Darkness deals 20 per friendly creature in play. Darkness plus two Colorless deal 210 and prevent this creature from using that attack slot during its owner's next turn.")
    => creature(Grass, 2).evolves("Zorua").attacks(vec![
        attack(EnergyCost::single(Element::Darkness, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
        })?,
        attack(EnergyCost::single(Element::Darkness, 1, 2), 210, |b| {
            b.deal_active_damage(210)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "68" basic("Inkay", Darkness, 60).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Basic Darkness, 60 HP, Grass weakness, retreat 1. One Darkness deals 10 and discards 1 random card from the opponent's hand (no-op if empty). Equivalent printing: https://limitlesstcg.com/cards/DLR/113."),
        reprints [("DLR", "113")]
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Element::Darkness, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10).discard_random_hand(Opponent, 1);
        },
    )?]);

    "69" stage1("Mega Malamar ex", Darkness, 320).mega_ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness Mega Evolution ex (3 Prizes) evolving from Inkay, 320 HP, Grass weakness, retreat 2. Two Darkness deal 70 per opposing Benched creature. Three Darkness deal 200 and Confuse the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/DLR/123."),
        reprints [("DLR", "123")]
    => creature(Grass, 2).evolves("Inkay").attacks(vec![
        attack(EnergyCost::single(Element::Darkness, 2, 0), 0, |b| {
            b.deal_scaled_damage(
                0,
                70,
                DamageScale::BoardCount(Opponent, BoardFilter::BenchOnly),
                false,
            );
        })?,
        attack(EnergyCost::single(Element::Darkness, 3, 0), 200, |b| {
            b.deal_active_damage(200)
                .apply_condition(Opponent, COND_CONFUSED);
        })?,
    ]);

    "70" basic("Morpeko", Darkness, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Darkness, 80 HP, Grass weakness, retreat 1. One Colorless searches the deck for up to 2 Basic creatures, puts them onto the Bench, and shuffles (no-op on empty deck or full Bench). One Darkness deals 30.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Element::Darkness, 1, 0), 30)?,
    ]);

    "71" basic("Zarude", Darkness, 130).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Darkness, 130 HP, Grass weakness, retreat 2. One Darkness deals 20. Darkness plus Colorless flips 2 coins and deals 200 if both are heads or 50 otherwise.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(EnergyCost::single(Element::Darkness, 1, 0), 20)?,
        attack(EnergyCost::single(Element::Darkness, 1, 1), 50, |b| {
            b.coin_flip(
                |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(200);
                        },
                        |b| {
                            b.deal_active_damage(50);
                        },
                    );
                },
                |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(50);
                        },
                        |b| {
                            b.deal_active_damage(50);
                        },
                    );
                },
            );
        })?,
    ]);

    "72" basic("Druddigon", Dragon, 120).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Dragon, 120 HP, no weakness, no resistance, retreat 2. Fire plus Water switches a chosen opposing Benched creature to Active and deals 40 damage to the new Active (does nothing if the opponent has no Bench per Drag Off rulings). Three Colorless deal 80.")
    => no_weakness(2).attacks(vec![
        attack(EnergyCost::dual(Fire, 1, Water, 1, 0), 0, |b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent).deal_active_damage(40);
            });
        })?,
        plain_attack(cost_c(3), 80)?,
    ]);

    "73" basic("Jangmo-o", Dragon, 70).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Basic Dragon, 70 HP, no weakness, no resistance, retreat 1. Lightning plus Fighting deals 30 and reduces attack damage taken by this creature by 30 after Weakness and Resistance during the opponent's next turn.")
    => no_weakness(1).attacks(vec![attack(
        EnergyCost::dual(Lightning, 1, Fighting, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        },
    )?]);

    "74" stage1("Hakamo-o", Dragon, 100).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Dragon from Jangmo-o, 100 HP, no Weakness or Resistance, retreat 2. Lightning plus Fighting flips two coins and deals 70 per heads to the defending Active (no attack hit on double tails).")
    => no_weakness(2)
        .evolves("Jangmo-o")
        .attacks(vec![attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 70, |b| {
            dlr_74_double_smash(b, 2, 0);
        })?]);

    "76" basic("Cyclizar", Dragon, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Dragon, 120 HP, no Weakness or Resistance, retreat 1. Two Colorless deal 30. Grass, Darkness, and Colorless deal 110 to the defending Active and 30 to one chosen opposing Benched creature without Weakness or Resistance.")
    => no_weakness(1).attacks(vec![
        plain_attack(cost_c(2), 30)?,
        attack(EnergyCost::dual(Grass, 1, Element::Darkness, 1, 1), 110, |b| {
            b.deal_active_damage(110)
                .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "77" basic("Tauros", Colorless, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 130 HP, Fighting weakness, retreat 2. Two Colorless deal 50 plus 10 for each damage counter on the attacker.")
    => creature(Fighting, 2).attacks(vec![attack(cost_c(2), 50, |b| {
        b.deal_scaled_damage(50, 10, DamageScale::HostDamageCounters, false);
    })?]);

    "78" basic("Eevee", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless heals 20 damage from the attacker. One Colorless deals 10. Equivalent printing: https://limitlesstcg.com/cards/DLR/114."),
        reprints [("DLR", "114")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(20);
        })?,
        plain_attack(cost_c(1), 10)?,
    ]);

    "79" basic("Delibird", Colorless, 90).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Basic Colorless, 90 HP, Lightning weakness, Fighting resistance, retreat 1. Once-per-turn Ability usable only while Active with a non-empty deck: look at the top 6 cards, optionally reveal one Energy card into hand, and shuffle the rest onto the bottom of the deck. One Colorless deals 10.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                .top_deck_pick_revealed(
                    6,
                    0,
                    1,
                    CardFilter::AnyEnergy,
                    TopDeckRest::ShuffleToBottom,
                );
        })?)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "80" basic("Azurill", Colorless, 30).cats(&[DeckSearchAndShuffle])
        .verified("The free attack fetches at most one Energy card of any kind from the deck onto a friendly Benched creature, then randomizes the deck. With no Bench no search or shuffle occurs. Equivalent printing: https://limitlesstcg.com/cards/DLR/115."),
        reprints [("DLR", "115")]
    => creature(Fighting, 0).attacks(vec![attack(EnergyCost::FREE, 0, |b| {
        let search = b.declare_label();
        let done = b.declare_label();
        b.jump_if_to(Condition::HasBenchCreature(Actor), search)
            .jump_to(done)
            .bind_label(search);
        pick(
            b,
            Deck,
            CardFilter::AnyEnergy,
            0,
            1,
            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
            false,
        );
        b.shuffle_deck(Actor).bind_label(done);
    })?]);

    "81" basic("Swablu", Colorless, 50).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless swaps the attacker with a chosen Benched ally (no-op with an empty Bench). Two Colorless deal 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active(Actor);
                });
            })?,
            plain_attack(cost_c(2), 20)?,
        ]);

    "82" stage1("Altaria", Colorless, 110).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Swablu, 110 HP, Lightning weakness, Fighting resistance, retreat 1. Continuous Ability sets the Retreat Cost of its owner's Basic creatures in play to 0. Three Colorless deal 80. Equivalent printing: https://limitlesstcg.com/cards/DLR/116."),
        reprints [("DLR", "116")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Swablu")
        .passive(PassiveEffect::ZeroRetreatForBoardFilter {
            filter: BoardFilter::Basic,
            both_players: false,
        })
        .attacks(vec![plain_attack(cost_c(3), 80)?]);

    "83" basic("Kecleon", Colorless, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 90 HP, Fighting weakness, retreat 2. Two Colorless reveal any number of creatures of pairwise distinct types from the attacker's hand and deal 30 per revealed type. Equivalent printing: https://limitlesstcg.com/cards/DLR/117."),
        reprints [("DLR", "117")]
    => creature(Fighting, 2).attacks(vec![attack(cost_c(2), 0, |b| {
        b.pick_from_zone(
            Actor,
            Hand,
            CardFilter::AnyCreature,
            0,
            ANY_AMOUNT,
            true,
            PickDest::RevealInHand,
            true,
        )
        .deal_scaled_damage(0, 30, DamageScale::LastCount, false);
    })?]);

    "84" basic("Mega Rayquaza ex", Colorless, 280).mega_ex()
        .cats(&[ReactiveTrigger, TopDeckSplit, ActiveAttackDamage])
        .verified("Benching from hand offers a private four-card look. Attach at most one Basic Energy to the new arrival and randomize the remainder at deck bottom. Count Fire and Lightning Energy across the attacking side at 50 per unit. Same mechanics: https://limitlesstcg.com/cards/DLR/138 and https://limitlesstcg.com/cards/DLR/141."),
        reprints [("DLR", "138"), ("DLR", "141")]
    => creature(Lightning, 2)
        .resist(Fighting)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_pick_to(
                    4,
                    0,
                    1,
                    CardFilter::BasicEnergy,
                    TopDeckRest::ShuffleToBottom,
                    true,
                    PickDest::AttachToHost,
                );
        })?)
        .attacks(vec![attack(
            EnergyCost::dual(Fire, 1, Lightning, 1, 1),
            0,
            |b| {
                b.deal_scaled_damage(
                    0,
                    50,
                    DamageScale::OwnBoardEnergyOfTwoElements(Fire, Lightning),
                    false,
                );
            },
        )?]);

    "86" basic("Fletchling", Colorless, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless flips a coin and deals 30 on heads or nothing on tails.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 30, |b| {
            b.on_heads(|b| {
                b.deal_active_damage(30);
            });
        })?]);

    "87" stage1("Fletchinder", Colorless, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Colorless from Fletchling, 80 HP, Lightning weakness, Fighting resistance, retreat 0. Two Colorless deal 40 and prevent the defending Active from retreating during the opponent's next turn.")
    => creature(Lightning, 0)
        .resist(Fighting)
        .evolves("Fletchling")
        .attacks(vec![attack(cost_c(2), 40, |b| {
            b.deal_active_damage(40)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?]);

    "88" stage2("Talonflame ex", Colorless, 280).ex()
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/DLR/88; official-rulebook-2026-02", "Stage 2 Colorless ex 280 HP (2 prizes); may be benched directly from hand while owner has a Colorless Mega ex in play; [C][C] 150 + optional unrevealed search for up to 2 cards and shuffle; weak Lightning, resist Fighting, retreat 0"),
        reprints [("DLR", "124")]
    => CardDraft {
        hand_bench_condition: Some(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Colorless),
        }),
        ..creature(Lightning, 0)
            .resist(Fighting)
            .attacks(vec![attack(cost_c(2), 150, |b| {
                b.deal_active_damage(150);
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    let skip = b.declare_label();
                    let search = b.declare_label();
                    let done = b.declare_label();
                    b.choose_mode_to(&[skip, search])
                        .bind_label(skip)
                        .jump_to(done)
                        .bind_label(search);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::Any,
                        1,
                        2,
                        PickDest::ActorHand,
                        false,
                    );
                    b.shuffle_deck(Actor).bind_label(done);
                });
            })?])
    };

    "89" supporter("Aarune").cats(&[DeckSearchAndShuffle])
        .verified("Supporter: look through the deck for up to 3 cards, each a Supporter or a Stadium in any mix, show them, add them to hand, and shuffle the deck. Aliases DLR/125, DLR/139 checked identical."),
        reprints [("DLR", "125"), ("DLR", "139")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::SupporterOrStadium,
            0,
            AARUNE_MAX_PICKS,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "90" item("Adventure Lantern").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for 1 Basic Fire Energy and 1 Basic Lightning Energy to hand, then shuffle"),
        reprints [("DLR", "126")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        for element in [Fire, Lightning] {
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(element),
                0,
                1,
                PickDest::ActorHand,
                true,
            );
        }
        b.shuffle_deck(Actor);
    })?;

    "91" tool("Custom Vest").cats(&[ContinuousStatModifier])
        .verified("Subtract 60 after type adjustments when an opposing Mega hits a non-Mega wearer. Same mechanics: https://limitlesstcg.com/cards/DLR/127."),
        reprints [("DLR", "127")]
    => passive(PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
        attacker_trait: TRAIT_MEGA,
        excluded_host_trait: TRAIT_MEGA,
        amount: 60,
    });

    "92" supporter("Emcee's Hype").cats(&[DrawCards])
        .verified("Supporter: requires a non-empty deck. Draws 2 cards, then draws 2 more if the opponent has 3 or fewer Prize cards left. Equivalent printing: https://limitlesstcg.com/cards/DLR/128."),
        reprints [("DLR", "128")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .draw(Actor, 2)
            .when(Condition::OppPrizesAtMost(3), |b| {
                b.draw(Actor, 2);
            });
    })?;

    "93" supporter("Grisham")
        .verified("Supporter: requires at least one damaged creature on either board. Heals 50 damage from every creature in play for both players.")
    => trainer(|b| {
        b.any_preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            },
            Condition::HasBoardMatching {
                seat: Opponent,
                filter: BoardFilter::Damaged,
            },
        ])
        .heal_board(Actor, 50)
        .heal_board(Opponent, 50);
    })?;

    "94" stadium("Legendary Pyroduct").traits(TRAIT_LEGENDARY).cats(&[PlayRestrictionLock])
        .verified("The left half pairs with DLR 95 in hand. The assembled Stadium suppresses Abilities on both players' Evolution creatures.")
    => CardDraft {
        is_combined_stadium: true,
        ..passive(PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Evolution,
        })
    };

    "95" stadium("Legendary Pyroduct").traits(TRAIT_LEGENDARY).cats(&[PlayRestrictionLock])
        .verified("The right half pairs with DLR 94. They occupy one Stadium position and leave play together.")
    => CardDraft {
        is_combined_stadium: true,
        ..passive(PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Evolution,
        })
    };

    "101" item("Tasty Rice Ball")
        .verified("The Active recovers 30 plus 30 for each earlier copy in its owner's discard. The resolving Item contributes only the base heal.")
    => trainer(|b| {
        b.precondition(Condition::OwnActiveMatches(BoardFilter::Damaged))
            .heal_active_per_discarded_copy(30, 30);
    })?;
}

/// Voltaic Hammer: the attacker picks any number of its Basic Energy cards (`u8::MAX` would
/// force discarding all of them).
const VOLTAIC_HAMMER_MAX: u8 = 60;

/// Cards Aarune may take from the deck.
const AARUNE_MAX_PICKS: u8 = 3;

fn cacturne_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let abilities = predicates
        .slot(SlotPred {
            live_ability: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks = vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_damage(30);
        })?,
        attack(EnergyCost::single(Element::Grass, 1, 0), 10, |b| {
            b.deal_scaled_damage(10, 50, DamageScale::BoardCount(Opponent, abilities), false);
        })?,
    ];
    Ok(draft)
}

fn dlr_14_meowscarada_ex_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = predicates
        .slot(SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks = vec![attack(EnergyCost::single(Element::Grass, 2, 0), 120, |b| {
        b.deal_active_damage(120)
            .bench_snipe_filtered(120, damaged_bench, false, 1);
    })?];
    Ok(draft)
}

fn dlr_52_steelix_gate(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let full_hp = slot_pred(
        predicates,
        SlotPred {
            damaged: Some(false),
            ..Default::default()
        },
    )?;
    draft.passive_when = Some(Condition::HostMatches(full_hp));
    Ok(draft)
}

fn dlr_74_double_smash(b: &mut ProgramBuilder, coins_left: u8, heads: u16) {
    if coins_left == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * 70);
        }
        return;
    }
    b.coin_flip(
        |b| dlr_74_double_smash(b, coins_left - 1, heads + 1),
        |b| dlr_74_double_smash(b, coins_left - 1, heads),
    );
}
