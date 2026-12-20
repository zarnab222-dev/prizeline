//! `SSP`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AttackDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{CardPred, Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, Supertype, TrainerKind, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

define_set! {
    "SSP";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
        use PickDest::{ActorBench, ActorDiscard, ActorHand};
        let fire = EnergyCost::single(Element::Fire, 1, 0);
    }

    "1" basic("Exeggcute", Grass, 30).cats(&[DeckSearchAndShuffle])
        .verified("Basic Grass, 30 HP, weak Fire, retreat 1. Attack may be used on the first player's opening turn: search the deck for an evolution of this creature, evolve it immediately, and shuffle (does nothing with an empty deck). Equivalent printing: https://limitlesstcg.com/cards/SSP/192."),
        reprints [("SSP", "192")]
    => {
        let mut precocious_evolution = attack(cost_c(1), 0, |b| {
            b.search_and_evolve_host_from_deck();
        })?;
        precocious_evolution.usable_turn_one_going_first = true;
        creature(Fire, 1).attacks(vec![precocious_evolution])
    };

    "2" basic("Exeggcute", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. Distinct from 30C 1. One Colorless deals 10 to the opposing Active and heals 10 damage from the attacker.")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).heal_active(10);
    })?]);

    "4" basic("Durant ex", Grass, 190).ex().cats(&[ReactiveTrigger, ActiveAttackDamage])
        .verified("Basic Grass ex (2 Prizes), 190 HP, weak Fire, retreat 2. Optional trigger when played from hand onto the Bench during its owner's turn: discard the top card of the opponent's deck (offered only while that deck is non-empty). Grass plus two Colorless deal 120 plus 30 per Prize card the opponent has taken. Equivalent printings: https://limitlesstcg.com/cards/SSP/215, https://limitlesstcg.com/cards/SSP/236."),
        reprints [("SSP", "215"), ("SSP", "236")]
    => creature(Fire, 2)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Opponent))
                .discard_top_deck(Opponent, 1);
        })?)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 2), 120, |b| {
            b.deal_scaled_damage(120, 30, DamageScale::OppPrizesTaken, false);
        })?]);

    "5" basic("Scatterbug", Grass, 40).cats(&[DeckSearchAndShuffle])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. Distinct from POR 7. One Colorless searches the deck for up to 1 Basic creature onto the Bench and shuffles (no-op with an empty deck or full Bench).")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                pick(b, Deck, BASIC, 0, 1, ActorBench, false);
                b.shuffle_deck(Actor);
            });
        });
    })?]);

    "6" stage1("Spewpa", Grass, 80).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Grass from Scatterbug, 80 HP, weak Fire, retreat 3. Distinct from POR 8. One Colorless switches the attacker with a chosen friendly Benched creature (no-op with an empty Bench). One Grass deals 30.")
    => creature(Fire, 3).evolves("Scatterbug").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HasBenchCreature(Actor), |b| {
                b.switch_active(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
    ]);

    "8" basic("Morelull", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless deals 10.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "9" stage1("Shiinotic", Grass, 110)
        .cats(&[ApplySpecialCondition, CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Grass from Morelull, 110 HP, weak Fire, retreat 2. Once per turn per copy while Active, its Ability puts the opposing Active to Sleep. Grass plus Colorless deals 60 plus 30 per heads flipping coins until tails. Equivalent printing: https://limitlesstcg.com/cards/SSP/194."),
        reprints [("SSP", "194")]
    => creature(Fire, 2)
        .evolves("Morelull")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .apply_condition(Opponent, COND_ASLEEP);
        })?)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 60, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(60, 30, DamageScale::LastCount, false);
        })?]);

    "10" basic("Dhelmise", Grass, 130).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Grass, 130 HP, weak Fire, retreat 3. Distinct from PBL 39. One Colorless returns up to 2 creature cards from the owner's discard pile to hand (no-op when discard holds no creatures). Grass plus two Colorless discard Tools from the opposing Active before dealing 80 (Standard limits each creature to one attached Tool).")
    => creature(Fire, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Discard,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                },
                |b| {
                    pick(b, Discard, CardFilter::AnyCreature, 0, 2, ActorHand, true);
                },
            );
        })?,
        attack(EnergyCost::single(Grass, 1, 2), 80, |b| {
            b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                .deal_active_damage(80);
        })?,
    ]);

    "11" basic("Zarude", Grass, 120).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Grass, 120 HP, weak Fire, retreat 1. Distinct from DLR 71. One Grass deals 20 and heals 20 damage from the attacker. Two Grass plus Colorless deal 80, or optionally return all Energy attached to the attacker to its owner's hand to deal 160 instead.")
    => creature(Fire, 1).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 20, |b| {
            b.deal_active_damage(20).heal_active(20);
        })?,
        attack(EnergyCost::single(Grass, 2, 1), 80, |b| {
            let keep = b.declare_label();
            let bounce = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to_when(&[
                (None, keep),
                (
                    Some(Condition::HostEnergyUnitsAtLeast {
                        element: None,
                        min: 1,
                    }),
                    bounce,
                ),
            ])
            .bind_label(keep)
            .deal_active_damage(80)
            .jump_to(done)
            .bind_label(bounce)
            .deal_active_damage(160)
            .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, true, false)
            .bind_label(done);
        })?,
    ]);

    "12" basic("Capsakid", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Two Colorless deal 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 20)?]);

    "13" basic("Rellor", Grass, 40).cats(&[DrawCards, ActiveAttackDamage])
        .verified("A different card from the TEF 23 Rellor. Basic Grass, 40 HP, weak Fire, retreat 1. One Colorless draws one card. One Grass deals 10. Equivalent printing: https://limitlesstcg.com/cards/DRI/24."),
        reprints [("DRI", "24")]
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
    ]);

    "16" basic("Vulpix", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Distinct from 30C 9 and CRI 8. One Fire deals 30 to the opposing Active and 10 recoil damage to the attacker.")
    => creature(Water, 1).attacks(vec![attack(fire, 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "17" stage1("Ninetales", Fire, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fire from Vulpix, 120 HP, weak Water, retreat 1. Distinct from 30C 10 and CRI 9. One Fire deals 50 to the opposing Active and 30 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields).")
    => creature(Water, 1).evolves("Vulpix").attacks(vec![attack(fire, 50, |b| {
        b.deal_active_damage(50)
            .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
    })?]);

    "18" basic("Paldean Tauros", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. One Fire deals 30. Fire plus two Colorless deal 90, or 180 if the opposing Active is a Stage 1 creature.")
    => creature(Water, 2).attacks(vec![
        plain_attack(fire, 30)?,
        attack(EnergyCost::single(Fire, 1, 2), 90, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Stage1,
                },
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
    ]);

    "19" basic("Ho-Oh", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Lightning, resist Fighting (-30), retreat 2. Distinct from 30C 12 and CRI 10. Fire plus Colorless deals 50. Two Fire plus Colorless deal 100, or 200 while the attacker has a Tera creature on its Bench.")
    => creature(Lightning, 2).resist(Fighting).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 1), 50)?,
        attack(EnergyCost::single(Fire, 2, 1), 100, |b| {
            b.if_else(
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchWithTrait(TRAIT_TERA),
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

    "21" basic("Victini", Fire, 70).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Each copy adds 10 before type modifiers when a friendly Fire Evolution hits the defending Active. Its own attack hits for 30.")
    => creature(Water, 1)
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::EvolutionOfElement(Fire),
            amount: 10,
            non_stacking: false,
            both_players: false,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?]);

    "22" basic("Pansear", Fire, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, weak Water, retreat 1. One Fire deals 20.")
    => creature(Water, 1).attacks(vec![plain_attack(fire, 20)?]);

    "23" stage1("Simisear", Fire, 90).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Fire from Pansear, 90 HP, weak Water, retreat 1. One Fire flips 2 coins and deals 70 per heads to the opposing Active (no hit on double tails).")
    => creature(Water, 1)
        .evolves("Pansear")
        .attacks(vec![attack(fire, 70, |b| {
            damage_per_heads(b, 2, 70);
        })?]);

    "24" basic("Larvesta", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 2. One Colorless deals 10. Fire plus Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/SSP/196."),
        reprints [("SSP", "196")]
    => creature(Water, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 20)?,
    ]);

    "26" basic("Oricorio", Fire, 90).cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 90 HP, weak Water, retreat 1. One Fire chooses one friendly Benched creature and attaches 0 to 2 Basic Energy cards from the owner's discard pile to it (no-op with no Basic Energy in discard or no Bench). One Fire deals 30 and discards 1 attached Energy card from this creature.")
    => creature(Water, 1).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(discarded(CardFilter::BasicEnergy, 1), |b| {
                b.when(Condition::HasBenchCreature(Actor), |b| {
                    b.choose_board_slot(Actor, BoardFilter::BenchOnly);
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
            });
        })?,
        energy_discard_attack(EnergyCost::single(Fire, 1, 0), 30, 1, None)?,
    ]);

    "27" basic("Sizzlipede", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire deals 10. Three Colorless deal 30.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        plain_attack(cost_c(3), 30)?,
    ]);

    "28" stage1("Centiskorch", Fire, 130).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fire evolving from Sizzlipede, 130 HP, weak Water, retreat 2. One Fire deals 130 to the opposing Active and 30 damage to each friendly Benched creature (no Weakness/Resistance on Bench; respects bench damage shields). Three Colorless deal 80.")
    => creature(Water, 2).evolves("Sizzlipede").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 130, |b| {
            b.deal_active_damage(130).targeted_hits(TargetedHits {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                picks: 0,
                distinct: false,
                all_matching: true,
                per_slot_coin: false,
                base: 30,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?,
        plain_attack(cost_c(3), 80)?,
    ]);

    "29" basic("Fuecoco", Fire, 80).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. Fire plus Colorless deals 20 and Burns the opposing Active.")
    => creature(Water, 2).attacks(vec![attack(
        EnergyCost::single(Fire, 1, 1),
        20,
        |b| {
            b.deal_active_damage(20)
                .apply_condition(Opponent, COND_BURNED);
        },
    )?]);

    "30" stage1("Crocalor", Fire, 110).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Fire evolving from Fuecoco, 110 HP, weak Water, retreat 3. Fire plus Colorless flips a coin to deal 80 on heads or 30 on tails.")
    => creature(Water, 3).evolves("Fuecoco").attacks(vec![attack(
        EnergyCost::single(Fire, 1, 1),
        30,
        |b| {
            flip_damage(b, 80, 30);
        },
    )?]);

    "31" stage2("Skeledirge", Fire, 180).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 2 Fire evolving from Crocalor, 180 HP, weak Water, retreat 3. Ability prevents all effects of opposing attacks done to this creature (damage is not an effect). Fire plus Colorless deals 60 plus 20 per Benched creature across both players.")
    => creature(Water, 3)
        .evolves("Crocalor")
        .passive(PassiveEffect::PreventOppAttackEffects)
        .attacks(vec![attack(EnergyCost::single(Fire, 1, 1), 60, |b| {
            b.deal_scaled_damage(60, 20, DamageScale::BothBenchCount, false);
        })?]);

    "32" basic("Charcadet", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Will-O-Wisp hits for 20 with one Fire.")
    => creature(Element::Water, 1).attacks(vec![plain_attack(fire, 20)?]);

    "33" basic("Charcadet", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Distinct from SSP/32 and PBL/11. Basic Fire, 80 HP, weak Water, retreat 2. One Fire deals 10. Two Fire plus Colorless deal 70 and discard 1 attached Energy card from this creature.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        energy_discard_attack(EnergyCost::single(Fire, 2, 1), 70, 1, None)?,
    ]);

    "34" stage1("Armarouge", Fire, 140).cats(&[ActiveAttackDamage, EnergyRemoval, BenchSnipeDamage])
        .verified("Stage 1 Fire evolving from Charcadet, 140 HP, weak Water, retreat 2. Two Colorless deal 50. Two Fire plus Colorless discard all Energy cards providing Fire attached to this creature, then deal 180 damage to 1 chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields).")
    => creature(Water, 2).evolves("Charcadet").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Fire, 2, 1), 0, |b| {
            b.bench_snipe_filtered(180, BoardFilter::BenchOnly, false, 1)
                .move_host_energy(
                    0,
                    ANY_AMOUNT,
                    CardFilter::EnergyProviding(Fire),
                    false,
                    false,
                );
        })?,
    ]);

    "35" stage1("Ceruledge", Fire, 140).cats(&[EnergyRemoval, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Fire evolving from Charcadet, 140 HP, weak Water, retreat 2. One Colorless discards all Special Energy from all opposing creatures (respecting effect shields). Two Fire plus Colorless deal 160 and prevent this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/SSP/197."),
        reprints [("SSP", "197")]
    => creature(Water, 2).evolves("Charcadet").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.discard_all_attachments(Opponent, false, true);
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
            b.deal_active_damage(160)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "36" stage1("Ceruledge ex", Fire, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, EnergyRemoval])
        .verified("Tera ex (two Prizes), shielded from all attack damage on the Bench. One Fire scores 30 plus 20 per Energy card in its owner's discard; Fire, Psychic and Metal score 280 and then strip every Energy off the attacker."),
        reprints [("PRE", "147")]
    => creature(Element::Water, 2)
        .evolves("Charcadet")
        .attacks(vec![
            attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                b.deal_scaled_damage(
                    30,
                    20,
                    DamageScale::ZoneCount(
                        RelSeat::Actor,
                        PickZone::Discard,
                        CardFilter::AnyEnergy,
                    ),
                    false,
                );
            })?,
            attack(
                EnergyCost::triple(Fire, 1, Psychic, 1, Metal, 1, 0),
                280,
                |b| {
                    b.deal_active_damage(280).move_host_energy(
                        0,
                        ANY_AMOUNT,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                },
            )?,
        ]);

    "38" basic("Gouging Fire", Fire, 130).traits(TRAIT_ANCIENT).cats(&[ActiveAttackDamage])
        .verified("Basic Fire Ancient, 130 HP, weak Water, retreat 2. One Fire deals 30. Two Fire plus Colorless deal 100, or 170 when the opponent has 4 or fewer Prize cards remaining.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 30)?,
        attack(EnergyCost::single(Fire, 2, 1), 100, |b| {
            b.if_else(
                Condition::OppPrizesAtMost(4),
                |b| {
                    b.deal_active_damage(170);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "40" basic("Mantine", Water, 110).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Distinct from DLR/25. Basic Water, 110 HP, weak Lightning, retreat 1. One Water deals 30. Water plus Colorless deals 50 damage to 1 chosen opposing creature (Weakness/Resistance apply only on Active; respects bench damage shields).")
    => creature(Lightning, 1).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 30)?,
        attack(EnergyCost::single(Water, 1, 1), 0, |b| {
            b.bench_snipe_damage(50);
        })?,
    ]);

    "41" basic("Feebas", Water, 30).cats(&[SwitchActive])
        .verified("Basic Water, 30 HP, weak Lightning, retreat 1. One Colorless switches this creature with 1 friendly Benched creature if one is present. Equivalent printing: https://limitlesstcg.com/cards/SSP/198."),
        reprints [("SSP", "198")]
    => creature(Lightning, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::HasBenchCreature(Actor), |b| {
            b.switch_active(Actor);
        });
    })?]);

    "43" basic("Spheal", Water, 70).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Water, 70 HP, weak Metal, retreat 2. One Water deals 10 and puts the opposing Active to Sleep. Equivalent printing: https://limitlesstcg.com/cards/SSP/199."),
        reprints [("SSP", "199")]
    => creature(Metal, 2).attacks(vec![attack(
        EnergyCost::single(Water, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_condition(Opponent, COND_ASLEEP);
        },
    )?]);

    "44" stage1("Sealeo", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Spheal, 100 HP, weak Metal, retreat 3. One Water deals 30. Two Water deal 60.")
    => creature(Metal, 3).evolves("Spheal").attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Water, 2, 0), 60)?,
    ]);

    "46" basic("Shellos", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 2. Two Colorless deal 30.")
    => creature(Lightning, 2).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "47" basic("Cryogonal", Water, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Water, 90 HP, weak Metal, retreat 1. One Water searches the deck for up to 1 creature, reveals it, puts it into hand, and shuffles (no-op on empty deck). One Water deals 30 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Metal, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::AnyCreature,
                    0,
                    1,
                    ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Water, 1, 0), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
    ]);

    "48" basic("Black Kyurem ex", Water, 230).ex().cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Water ex (2 Prizes), 230 HP, weak Metal, retreat 3. Three Colorless deal 90 and Paralyze the opposing Active if it is a Dragon creature. Two Water plus two Colorless deal 250 and deal 30 recoil damage to this creature. Equivalent printing: https://limitlesstcg.com/cards/SSP/218."),
        reprints [("SSP", "218")]
    => creature(Metal, 3).attacks(vec![
        attack(cost_c(3), 90, |b| {
            b.deal_active_damage(90).when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::HasElement(Element::Dragon),
                },
                |b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                },
            );
        })?,
        attack(EnergyCost::single(Water, 2, 2), 250, |b| {
            b.deal_active_damage(250).self_attack_damage(30);
        })?,
    ]);

    "49" basic("Bruxish", Water, 110)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. While Active, whenever opposing attack damage hits it (even if Knocked Out), place 3 damage counters on the attacker. Water plus Colorless deal 50 and block the defending Active from retreating during the opponent's next turn. Identical printing: https://limitlesstcg.com/cards/SSP/200."),
        reprints [("SSP", "200")]
    => creature(Lightning, 1)
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::PlaceCounters(3));
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Water, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?]);

    "50" basic("Quaxly", Water, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. One Water flips a coin for a single hit of 30 on heads or 10 on tails.")
    => creature(Lightning, 1).attacks(vec![attack(
        EnergyCost::single(Water, 1, 0),
        10,
        |b| {
            flip_damage(b, 30, 10);
        },
    )?]);

    "51" stage1("Quaxwell", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Quaxly, 100 HP, weak Lightning, retreat 1. One Water deals 40.")
    => creature(Lightning, 1)
        .evolves("Quaxly")
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 0), 40)?]);

    "52" stage2("Quaquaval", Water, 170).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 2 Water evolving from Quaxwell, 170 HP, weak Lightning, retreat 2. Once per turn per copy (only with 1 to 5 cards in hand), its Ability moves one chosen hand card to the bottom of the deck and draws until the hand holds 5 cards. Water plus Colorless deal 120.")
    => creature(Lightning, 2)
        .evolves("Quaxwell")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HandNonEmpty(Actor),
                Condition::HandSizeBelow(SSP_52_QUAQUAVAL_HAND_TARGET + 1),
            ]);
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                1,
                1,
                PickDest::ZoneOwnerDeckBottom,
                false,
            );
            b.draw_until_hand_size(SSP_52_QUAQUAVAL_HAND_TARGET);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 120)?]);

    "53" basic("Cetoddle", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 100 HP, weak Metal, retreat 3. Water plus Colorless deal 20 and heal 20 damage from the attacker.")
    => creature(Metal, 3).attacks(vec![attack(
        EnergyCost::single(Water, 1, 1),
        20,
        |b| {
            b.deal_active_damage(20).heal_active(20);
        },
    )?]);

    "54" stage1("Cetitan", Water, 180).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Cetoddle, 180 HP, weak Metal, retreat 3. Passive Ability cuts incoming attack damage by 30 after Weakness and Resistance. Water plus three Colorless deal 150. Identical printing: https://limitlesstcg.com/cards/SSP/201."),
        reprints [("SSP", "201")]
    => creature(Metal, 3)
        .evolves("Cetoddle")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 3), 150)?]);

    "56" basic("Chien-Pao", Water, 120)
        .cats(&[ReactiveTrigger, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Water, 120 HP, weak Metal, retreat 1. Optional on-bench-from-hand trigger discards whichever Stadium is in play (offered only while one is). [W][W][C] deals 120, then returns one Energy card attached to the attacker to its owner's hand. Alias SVP/152 checked identical."),
        reprints [("SVP", "152")]
    => creature(Metal, 1)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::StadiumInPlay).discard_stadium();
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
        })?]);

    "58" basic("Magnemite", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Lightning deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 0), 20)?]);

    "59" stage1("Magneton", Lightning, 100).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Magnemite, 100 HP, weak Fighting, retreat 1. Once per turn per copy (needs at least 1 Basic Energy in discard), its Ability attaches 1 to 3 Basic Energy cards from the discard pile to friendly Lightning creatures in any split and then Knocks Out Magneton. Lightning plus Colorless deal 40.")
    => creature(Fighting, 1)
        .evolves("Magnemite")
        .ability(ability(None, false, |b| {
            b.precondition(discarded(CardFilter::BasicEnergy, 1));
            pick(
                b,
                Discard,
                CardFilter::BasicEnergy,
                1,
                3,
                PickDest::AttachToMatchingActorSlots(BoardFilter::HasElement(Lightning)),
                false,
            );
            b.self_ko_host();
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 40)?]);

    "60" stage2("Magnezone", Lightning, 170)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Stage 2 Lightning evolving from Magneton, 170 HP, weak Fighting, retreat 3. Lightning plus two Colorless deal 80, Confuse the opposing Active, and block it from retreating during the opponent's next turn. Lightning plus three Colorless deal 180 and bar this creature from using that attack slot during its owner's next turn.")
    => creature(Fighting, 3).evolves("Magneton").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 2), 80, |b| {
            b.deal_active_damage(80)
                .apply_condition(Opponent, COND_CONFUSED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Lightning, 1, 3), 180, |b| {
            b.deal_active_damage(180)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "61" basic("Rotom", Lightning, 80).cats(&[OpponentHandRevealDiscard, ActiveAttackDamage])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 1. Distinct from DLR/34. One Lightning reveals the opposing hand (when non-empty) and discards every Item and Pokémon Tool card there. One Lightning deals 20 per Energy unit attached to the opposing Active.")
    => CardDraft {
        with_predicates: Some(ssp_61_rotom_attacks),
        ..creature(Fighting, 1)
    };

    "62" basic("Blitzle", Lightning, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Colorless draws 1 card. Lightning plus Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 20)?,
    ]);

    "63" stage1("Zebstrika", Lightning, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Blitzle, 130 HP, weak Fighting, retreat 1. One Lightning deals 30. Two Lightning plus Colorless deal 120.")
    => creature(Fighting, 1).evolves("Blitzle").attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Lightning, 2, 1), 120)?,
    ]);

    "64" basic("Stunfisk", Lightning, 110)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition, EnergyRemoval])
        .verified("Basic Lightning, 110 HP, weak Fighting, retreat 2. Distinct from ASC/62. Lightning plus Colorless deal 50, then flip a coin; heads Paralyzes the opposing Active and discards 1 Energy from it. Identical printing: https://limitlesstcg.com/cards/SSP/202."),
        reprints [("SSP", "202")]
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        50,
        |b| {
            b.deal_active_damage(50).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED).slot_op(
                    SlotTarget::OppActive,
                    SlotAction::DiscardEnergy {
                        special_only: false,
                    },
                );
            });
        },
    )?]);

    "65" basic("Tapu Koko", Lightning, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. Distinct from ASC/67. One Colorless searches the deck for up to 2 Lightning creatures, reveals them to hand, and shuffles (no-op on empty deck). Two Lightning plus Colorless deal 90, or 180 if the actor has strictly more Prizes remaining than the opponent.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::CreatureOfElement(Lightning),
                    0,
                    2,
                    ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 90, |b| {
            b.if_else(
                Condition::MorePrizesThanOpp,
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
    ]);

    "66" basic("Wattrel", Lightning, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Lightning, resist Fighting (-30), retreat 1. Distinct from DLR/40. One Lightning flips a coin for a single hit of 30 on heads or 10 on tails.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            flip_damage(b, 30, 10);
        },
    )?]);

    "68" stage1("Kilowattrel ex", Lightning, 260).ex()
        .cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Lightning ex (2 Prizes) evolving from Wattrel, 260 HP, weak Lightning, resist Fighting (-30), free retreat. One Lightning swaps this creature with a friendly Benched creature; if swapped, attach up to 2 Basic Lightning Energy cards from hand to this creature on the Bench. Two Colorless deal 40 plus 40 per Lightning Energy unit attached to the attacker.")
    => creature(Lightning, 0)
        .resist(Fighting)
        .evolves("Wattrel")
        .attacks(vec![
            attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
                b.when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active_filtered(Actor, Actor, BoardFilter::Any);
                    b.when(Condition::LastCountPositive, |b| {
                        pick(
                            b,
                            PickZone::Hand,
                            BASIC_LIGHTNING,
                            0,
                            2,
                            PickDest::AttachToHost,
                            false,
                        );
                    });
                });
            })?,
            attack(cost_c(2), 40, |b| {
                b.deal_scaled_damage(
                    40,
                    40,
                    DamageScale::HostEnergyOfElement(Some(Lightning)),
                    false,
                );
            })?,
        ]);

    "73" basic("Marill", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Distinct from 30C/67 and ASC/83. Basic Psychic, 60 HP, weak Metal, retreat 1. One Psychic deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(cost_p(), 20)?]);

    "74" stage1("Azumarill", Psychic, 120).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Distinct from 30C/68. Stage 1 Psychic evolving from Marill, 120 HP, weak Metal, retreat 2. Ability replaces Double-Edge's cost with one Psychic while its owner has any Tera creature in play. Four Psychic deal 230 and 50 recoil damage to the attacker.")
    => creature(Metal, 2)
        .evolves("Marill")
        .gated_passive(
            Some(Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Tera,
            }),
            PassiveEffect::AttackCostOverride {
                attack_slot: 0,
                cost: cost_p(),
            },
        )
        .attacks(vec![attack(EnergyCost::single(Psychic, 4, 0), 230, |b| {
            b.deal_active_damage(230).self_attack_damage(50);
        })?]);

    "75" basic("Smoochum", Psychic, 30).cats(&[DeckSearchAndShuffle])
        .verified("Delightful Kiss requires no Energy. Select zero, one or two basic Psychic Energy from the deck for a single friendly benched recipient, then shuffle.")
    => creature(Darkness, 0)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(0), 0, |b| {
            b.attach_all_to_one_chosen_slot(
                CardFilter::BasicEnergyOfElement(Psychic),
                2,
                BoardFilter::BenchOnly,
            );
        })?]);

    "76" basic("Latias ex", Psychic, 210).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .draft("Owner's Basic Pokemon retreat for free; 200 damage then this Pokemon cannot attack on its owner's next turn"),
        reprints [("SSP", "220"), ("SSP", "239")]
    => CardDraft {
        // Lasting effects expire at the start of turn `now + turns_ahead`, so 3
        // spans the owner's next turn and is gone by the one after it.
        attacks: vec![attack(EnergyCost::single(Psychic, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?],
        ..creature(Darkness, 2)
            .resist(Fighting)
            .passive(PassiveEffect::ZeroRetreatForBoardFilter {
                filter: BoardFilter::Basic,
                both_players: false,
            })
    };

    "77" basic("Latios", Psychic, 120).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Psychic, 120 HP, weak Darkness, resists Fighting, retreat 2. Psychic plus Colorless deal 50 to one chosen opposing creature (Weakness/Resistance apply only on Active; respects bench damage shields). Two Psychic plus Colorless deal 110. Equivalent printing: https://limitlesstcg.com/cards/SSP/203."),
        reprints [("SSP", "203")]
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 1), 50, |b| {
            b.bench_snipe_damage(50);
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 1), 110)?,
    ]);

    "78" basic("Uxie", Psychic, 70).cats(&[PlaceDamageCounters])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Psychic puts 2 damage counters on each opposing creature in play (respecting effect shields and bench counter shields).")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_p(), 0, |b| {
        b.place_counters_on_each_opp_slot(2);
    })?]);

    "79" basic("Mesprit", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Colorless attaches up to 2 Basic Psychic Energy cards from hand to any friendly creatures in play in any combination. Two Psychic deal 160 only if both Uxie and Azelf are on the actor's Bench (otherwise no damage). Equivalent printing: https://limitlesstcg.com/cards/SSP/204."),
        reprints [("SSP", "204")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Psychic),
                0,
                2,
                PickDest::AttachToChosenActorSlots,
                false,
            );
        })?,
        attack(EnergyCost::single(Psychic, 2, 0), 160, |b| {
            let uxie = BoardFilter::BenchHasSpecies(registry_species("Uxie"));
            let azelf = BoardFilter::BenchHasSpecies(registry_species("Azelf"));
            b.when(Condition::HasBoardMatching { seat: Actor, filter: uxie }, |b| {
                b.when(Condition::HasBoardMatching { seat: Actor, filter: azelf }, |b| {
                    b.deal_active_damage(160);
                });
            });
        })?,
    ]);

    "80" basic("Azelf", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. Psychic plus Colorless deal 10 plus 10 per damage counter across all opposing creatures in play.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        10,
        |b| {
            b.deal_scaled_damage(
                10,
                10,
                DamageScale::BoardDamageCounters(Opponent, BoardFilter::Any),
                false,
            );
        },
    )?]);

    "81" basic("Sigilyph", Psychic, 110)
        .cats(&[DrawCards, ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Psychic, 110 HP, weak Lightning, resists Fighting, retreat 1. One Colorless draws 2 cards. Psychic plus two Colorless deal 60 and flip a coin; heads Paralyzes the opposing Active.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        attack(EnergyCost::single(Psychic, 1, 2), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
    ]);

    "82" basic("Yamask", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 2. One Psychic deals 10. Psychic plus Colorless deal 20.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        plain_attack(cost_p(), 10)?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?,
    ]);

    "86" stage1("Sylveon ex", Psychic, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, PlayRestrictionLock, ActiveAttackDamage])
        .verified("Stage 1 Psychic Tera ex from Eevee, 270 HP, Metal weakness, retreat 2. Psychic plus two Colorless deal 160 and the Defending creature's attacks deal 100 less, before Weakness and Resistance, next turn. Water, Lightning and Psychic shuffle two chosen opposing Benched creatures with their attachments into that deck, unless a friendly creature used this attack during the previous own turn."),
        reprints [("PRE", "41"), ("PRE", "156")]
    => creature(Metal, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 2), 160, |b| {
            b.deal_active_damage(160).apply_host_lock(
                HostLockKind::OppOutgoingDamagePenalty(100),
                DURING_OPP_NEXT_TURN,
            );
        })?,
        attack(
            EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0),
            0,
            |b| {
                b.precondition(Condition::AttackUnusedLastOwnTurn {
                    def: def_of("SSP", "86"),
                    slot: 1,
                })
                .bounce_slots(Opponent, BoardFilter::BenchOnly, 2, false, true);
            },
        )?,
    ]);

    "87" basic("Dedenne", Psychic, 70).cats(&[DiscardRecovery, ActiveAttackDamage])
        .draft("Attack recovering 1 Trainer from discard to hand + vanilla attack")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::AnyTrainer,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyTrainer,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        plain_attack(cost_p(), 30)?,
    ]);

    "88" basic("Xerneas", Psychic, 130).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Distinct from 30C/76. Basic Psychic, 130 HP, weak Metal, retreat 2. Psychic plus Colorless deal 30 and heal 30 on the attacker. Two Psychic plus Colorless deal 130 and prevent this creature from attacking during its owner's next turn.")
    => creature(Metal, 2).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
        attack(EnergyCost::single(Psychic, 2, 1), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "90" basic("Sandygast", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 3. Three Colorless deal 50.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(3), 50)?]);

    "92" basic("Tapu Lele", Psychic, 110).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Psychic, 110 HP, weak Metal, retreat 1. Two Colorless deal 20 and Confuse the opposing Active. Psychic plus two Colorless deal 90, or 180 if the opposing Active is Confused.")
    => CardDraft {
        with_predicates: Some(ssp_92_tapu_lele_attacks),
        ..creature(Metal, 1)
    };

    "94" basic("Flittle", Psychic, 40).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Psychic, 40 HP, weak Darkness, resists Fighting, retreat 1. One Colorless deals 10, then flips a coin; heads prevents all damage and effects of opposing attacks done to this creature during the opponent's next turn.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "96" basic("Flutter Mane", Psychic, 90).traits(TRAIT_ANCIENT)
        .cats(&[MoveDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified_src("https://limitlesstcg.com/cards/SSP/96; https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv08/96/ (Ancient tag)", "Distinct from TEF/78. Ancient Basic Psychic, 90 HP, weak Metal, retreat 1. Two Colorless move all damage counters from one chosen friendly Benched Ancient creature to the opposing Active (respects counter-movement locks and attack-effect shields). Two Psychic deal 70 and reduce the defending Active's attack damage by 30 before Weakness and Resistance during the opponent's next turn.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(2), 0, |b| {
            let ancients = BoardFilter::BenchWithTrait(TRAIT_ANCIENT);
            b.when(Condition::HasBoardMatching { seat: Actor, filter: ancients }, |b| {
                b.choose_board_slot(Actor, ancients)
                    .slot_op(SlotTarget::Selected, SlotAction::MoveAllCountersToOppActive);
            });
        })?,
        attack(EnergyCost::single(Psychic, 2, 0), 70, |b| {
            b.deal_active_damage(70).apply_host_lock(
                HostLockKind::OppOutgoingDamagePenalty(30),
                DURING_OPP_NEXT_TURN,
            );
        })?,
    ]);

    "97" basic("Gimmighoul", Psychic, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Distinct from 30C/81. Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 2. One Colorless searches the deck for up to 2 Basic Energy cards, reveals them into hand, and shuffles (no-op on an empty deck). Three Colorless deal 50.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::BasicEnergy, 0, 2, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(cost_c(3), 50)?,
    ]);

    "98" basic("Mankey", Fighting, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Distinct from PBL/42. Basic Fighting, 60 HP, weak Psychic, retreat 1. One Colorless flips two coins and deals a single hit of 10 per heads.")
    => creature(Psychic, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.coin_flip(
            |b| {
                flip_damage(b, 20, 10);
            },
            |b| {
                flip_damage(b, 10, 0);
            },
        );
    })?]);

    "99" stage1("Primeape", Fighting, 110).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Distinct from PBL/43. Stage 1 Fighting from Mankey, 110 HP, weak Psychic, retreat 2. One Fighting deals 30 and flips a coin; heads discards one Energy from the opposing Active. Fighting plus Colorless deals 70.")
    => creature(Psychic, 2)
        .evolves("Mankey")
        .attacks(vec![
            attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
                b.deal_active_damage(30).on_heads(|b| {
                    discard_opp_active_energy(b, false);
                });
            })?,
            plain_attack(EnergyCost::single(Fighting, 1, 1), 70)?,
        ]);

    "100" stage2("Annihilape", Fighting, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("A different card from the PBL 41 Annihilape. Stage 2 Fighting from Primeape, 140 HP, weak Psychic, retreat 2. One Fighting deals 130, then the attacker is Confused. Fighting plus Colorless knocks out both Active creatures; an opposing Active shielded from attack effects survives while the attacker is still knocked out.")
    => creature(Psychic, 2).evolves("Primeape").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 130, |b| {
            b.deal_active_damage(130).apply_condition(Actor, COND_CONFUSED);
        })?,
        attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
            b.ko_opp_active().self_ko_host();
        })?,
    ]);

    "101" basic("Paldean Tauros", Fighting, 130).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Fighting, 130 HP, weak Psychic, retreat 2. Fighting plus Colorless deals 40. Fighting plus two Colorless deals 90 and, if the defending Active is a Basic, prevents it from attacking during the opponent's next turn.")
    => creature(Psychic, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 1, 1), 40)?,
        attack(EnergyCost::single(Fighting, 1, 2), 90, |b| {
            b.deal_active_damage(90).when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Basic,
                },
                |b| {
                    b.apply_slot_lock(
                        SlotTarget::OppActive,
                        HostLockKind::CantAttack,
                        DURING_OPP_NEXT_TURN,
                    );
                },
            );
        })?,
    ]);

    "102" basic("Phanpy", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, weak Grass, retreat 2. One Fighting deals 20. Equivalent printing: https://limitlesstcg.com/cards/SSP/205."),
        reprints [("SSP", "205")]
    => creature(Grass, 2).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 20)?]);

    "103" stage1("Donphan", Fighting, 150).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fighting from Phanpy, 150 HP, weak Grass, retreat 4. One Fighting deals 40 ignoring effects on the opposing Active (Weakness and Resistance still apply). Fighting plus two Colorless deals 120, discards 2 Energy units from the attacker, and reduces attack damage taken by 100 after Weakness and Resistance during the opponent's next turn.")
    => creature(Grass, 4)
        .evolves("Phanpy")
        .attacks(vec![
            attack(EnergyCost::single(Fighting, 1, 0), 40, |b| {
                b.deal_active_damage_opts(40, true, true, true);
            })?,
            attack(EnergyCost::single(Fighting, 1, 2), 120, |b| {
                b.hit_with_energy_discard(120, 2, None, false)
                    .apply_host_lock(HostLockKind::ReduceDamageTaken(100), DURING_OPP_NEXT_TURN);
            })?,
        ]);

    "104" basic("Trapinch", Fighting, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting, 60 HP, weak Grass, retreat 1. One Colorless searches the deck for up to 2 Basic creatures onto the Bench and shuffles (no-op when deck is empty or Bench is full). Fighting plus Colorless deals 20.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?,
    ]);

    "105" stage1("Vibrava", Fighting, 90).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Trapinch, 90 HP, weak Grass, retreat 1. One Colorless increases attack damage taken by the defending Active by 50 after Weakness and Resistance during the attacker's next turn. Fighting plus Colorless deals 50. Equivalent printing: https://limitlesstcg.com/cards/SSP/206."),
        reprints [("SSP", "206")]
    => creature(Grass, 1)
        .evolves("Trapinch")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.apply_slot_lock(
                    SlotTarget::OppActive,
                    HostLockKind::IncreaseDamageTaken(50),
                    UNTIL_END_OF_NEXT_OWN_TURN,
                );
            })?,
            plain_attack(EnergyCost::single(Fighting, 1, 1), 50)?,
        ]);

    "106" stage2("Flygon ex", Fighting, 310).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, SwitchActive, BenchSnipeDamage])
        .verified("Stage 2 Fighting Tera ex from Vibrava (2 Prizes), 310 HP, weak Grass, retreat 1. Tera shields from attack damage while Benched. One Fighting deals 130 with an optional switch to a friendly Benched creature. Water, Fighting, and Metal deal 100 to each opposing Pokémon ex (Rule Box) without Weakness or Resistance while respecting effects such as Tera bench shields. Equivalent printing: https://limitlesstcg.com/cards/SSP/222."),
        reprints [("SSP", "222")]
    => creature(Grass, 1)
        .evolves("Vibrava")
        .attacks(vec![
            attack(EnergyCost::single(Fighting, 1, 0), 130, |b| {
                b.deal_active_damage(130);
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
            })?,
            attack(
                EnergyCost::triple(Water, 1, Fighting, 1, Metal, 1, 0),
                0,
                |b| {
                    b.targeted_hits(TargetedHits {
                        seat: Opponent,
                        filter: EX,
                        picks: 0,
                        distinct: false,
                        all_matching: true,
                        per_slot_coin: false,
                        base: 100,
                        per_unit: 0,
                        scale: DamageScale::None,
                        kind: HitKind::Damage {
                            apply_wr: false,
                            ignore_effects: false,
                        },
                    });
                },
            )?,
        ]);

    "108" basic("Drilbur", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Distinct from TEF/85 and PBL/46. Basic Fighting, 70 HP, weak Grass, retreat 2. One Colorless discards the top card of the opponent's deck. One Fighting deals 10.")
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.discard_top_deck(Opponent, 1);
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
    ]);

    "109" stage1("Excadrill", Fighting, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Drilbur, 120 HP, weak Grass, retreat 2. One Colorless deals 20 and discards the top card of the opponent's deck. Fighting plus Colorless deals 60, or 140 if the actor has any Metal creature on the Bench.")
    => creature(Grass, 2)
        .evolves("Drilbur")
        .attacks(vec![
            attack(cost_c(1), 20, |b| {
                b.deal_active_damage(20).discard_top_deck(Opponent, 1);
            })?,
            attack(EnergyCost::single(Fighting, 1, 1), 60, |b| {
                b.if_else(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::BenchOfElement(Metal),
                    },
                    |b| {
                        b.deal_active_damage(140);
                    },
                    |b| {
                        b.deal_active_damage(60);
                    },
                );
            })?,
        ]);

    "110" basic("Landorus", Fighting, 130).cats(&[ActiveAttackDamage, DiscardRecovery])
        .verified("Distinct from POR/41. Basic Fighting, 130 HP, weak Grass, retreat 2. One Fighting deals 30 and attaches 1 Energy card from the actor's discard pile to this attacker if available. Fighting plus three Colorless deals 130 ignoring Resistance (Weakness still applies).")
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
            b.deal_active_damage(30).when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: Discard,
                    filter: CardFilter::AnyEnergy,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        Discard,
                        CardFilter::AnyEnergy,
                        1,
                        1,
                        PickDest::AttachToHost,
                        true,
                    );
                },
            );
        })?,
        attack(EnergyCost::single(Fighting, 1, 3), 130, |b| {
            b.deal_active_damage_opts(130, true, false, false);
        })?,
    ]);

    "111" basic("Passimian", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified_src("limitless:SSP/111; official-rulebook-2026-02", "Basic Fighting, 110 HP, weak Psychic, retreat 1; [F][C] does 20 damage per Basic creature its owner has in play")
    => creature(Psychic, 1).attacks(vec![attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
        b.deal_scaled_damage(
            0,
            20,
            DamageScale::BoardCount(Actor, BoardFilter::Basic),
            false,
        );
    })?]);

    "112" basic("Clobbopus", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 2. One Fighting deals 30 and 10 recoil damage to the attacker. Equivalent printing: https://limitlesstcg.com/cards/SSP/207."),
        reprints [("SSP", "207")]
    => creature(Psychic, 2).attacks(vec![attack(
        EnergyCost::single(Fighting, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        },
    )?]);

    "113" stage1("Grapploct", Fighting, 140).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Fighting from Clobbopus, 140 HP, weak Psychic, retreat 3. One Fighting deals 40. Two Fighting plus Colorless deals 130, and costs one Fighting while this creature has any damage counters on it.")
    => creature(Psychic, 3)
        .evolves("Clobbopus")
        .gated_passive(
            Some(Condition::HostDamaged),
            PassiveEffect::AttackCostOverride {
                attack_slot: 1,
                cost: EnergyCost::single(Fighting, 1, 0),
            },
        )
        .attacks(vec![
            plain_attack(EnergyCost::single(Fighting, 1, 0), 40)?,
            plain_attack(EnergyCost::single(Fighting, 2, 1), 130)?,
        ]);

    "114" basic("Glimmet", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 2. One Fighting deals 10 ignoring Resistance (Weakness still applies).")
    => creature(Grass, 2).attacks(vec![attack(
        EnergyCost::single(Fighting, 1, 0),
        10,
        |b| {
            b.deal_active_damage_opts(10, true, false, false);
        },
    )?]);

    "117" basic("Deino", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Stomp Off mills one opposing card. Bite hits for 20.")
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.discard_top_deck(Opponent, 1);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "118" stage1("Zweilous", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("Stomp Off mills two opposing cards. Darkness Fang hits for 60.")
    => creature(Grass, 2).evolves("Deino").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.discard_top_deck(Opponent, 2);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 60)?,
    ]);

    "119" stage2("Hydreigon ex", Darkness, 330).ex().tera()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, PreventBenchAttackDamage])
        .verified("The 200 hit mills three opposing cards. The other attack assigns 130 to the defender and 130 apiece to two distinct opposing Bench members, or as many as are present. Tera protects this creature from attack damage while Benched."),
        reprints [("SSP", "223"), ("SSP", "240")]
    => creature(Grass, 3).evolves("Zweilous").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 200, |b| {
            b.deal_active_damage(200).discard_top_deck(Opponent, 3);
        })?,
        attack(
            EnergyCost::triple(Psychic, 1, Darkness, 1, Metal, 1, 1),
            130,
            |b| {
                b.deal_active_damage(130).bench_snipe_filtered(
                    130,
                    BoardFilter::BenchOnly,
                    false,
                    2,
                );
            },
        )?,
    ]);

    "120" basic("Shroodle", Darkness, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Darkness deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?]);

    "122" basic("Alolan Diglett", Metal, 50).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Metal, 50 HP, weak Fire, resists Grass, retreat 1. Free attack flips a coin and deals 30 on heads or nothing on tails.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![attack(cost_c(0), 30, |b| {
            flip_damage(b, 30, 0);
        })?]);

    "123" stage1("Alolan Dugtrio", Metal, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Alolan Diglett, 110 HP, weak Fire, resists Grass, retreat 2. Free attack deals 120 only when the actor has exactly 3 cards in hand, otherwise nothing. Equivalent printing: https://limitlesstcg.com/cards/SSP/208."),
        reprints [("SSP", "208")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Alolan Diglett")
        .attacks(vec![attack(cost_c(0), 120, |b| {
            b.when(
                Condition::HandSize {
                    seat: Actor,
                    cmp: Comparison::Eq,
                    n: 3,
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?]);

    "124" basic("Skarmory", Metal, 110).cats(&[ActiveAttackDamage])
        .verified("Distinct from PBL/60. Basic Metal, 110 HP, weak Lightning, resists Fighting, retreat 1. Metal plus Colorless deals 50 and reduces attack damage taken by 30 after Weakness and Resistance during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/SSP/209."),
        reprints [("SSP", "209")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        })?]);

    "125" basic("Registeel", Metal, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 130 HP, weak Fire, resists Grass, retreat 3. Metal plus Colorless deal 60 plus 10 for each damage counter on the attacker.")
    => creature(Fire, 3).resist(Grass).attacks(vec![attack(
        EnergyCost::single(Metal, 1, 1),
        60,
        |b| {
            b.deal_scaled_damage(60, 10, DamageScale::HostDamageCounters, false);
        },
    )?]);

    "126" basic("Bronzor", Metal, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Distinct from TEF 68 and PBL 63. Basic Metal, 60 HP, weak Fire, resists Grass, retreat 1. Metal plus Colorless flip a coin for a single hit of 40 on heads or 20 on tails.")
    => creature(Fire, 1).resist(Grass).attacks(vec![attack(
        EnergyCost::single(Metal, 1, 1),
        20,
        |b| {
            flip_damage(b, 40, 20);
        },
    )?]);

    "127" stage1("Bronzong", Metal, 130).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Distinct from TEF 69. Stage 1 Metal from Bronzor, 130 HP, weak Fire, resists Grass, retreat 3. Metal plus Colorless deal a plain 50. Metal plus two Colorless flip two coins and deal a single hit of 100 per heads (no hit on zero heads).")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Bronzor")
        .attacks(vec![
            plain_attack(EnergyCost::single(Metal, 1, 1), 50)?,
            attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
                damage_per_heads(b, 2, 100);
            })?,
        ]);

    "128" basic("Klefki", Metal, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Distinct from POR 59. Basic Metal, 70 HP, weak Fire, resists Grass, retreat 1. One Colorless discards one card from hand and draws 2 only if a card was discarded (no-op on empty hand). One Colorless deals a plain 20.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HandNonEmpty(Actor), |b| {
                pick(b, PickZone::Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
                b.when(Condition::LastCountPositive, |b| {
                    b.draw(Actor, 2);
                });
            });
        })?,
        plain_attack(cost_c(1), 20)?,
    ]);

    "129" basic("Duraludon", Metal, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Distinct from SCR 106. Basic Metal, 130 HP, weak Fire, resists Grass, retreat 2. Two Metal deal a plain 50. Three Metal deal 130 and discard Energy cards totaling at least 2 Energy units from the attacker.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 2, 0), 50)?,
        energy_discard_attack(EnergyCost::single(Metal, 3, 0), 130, 2, None)?,
    ]);

    "130" stage1("Archaludon ex", Metal, 300).ex()
        .cats(&[ReactiveTrigger, DiscardRecovery, ActiveAttackDamage, ContinuousStatModifier])
        .verified("Evolution from hand permits attaching zero to two discarded basic Metal Energy, with a friendly Metal recipient chosen for each. Three Metal units pay for 220 and suppress the attacker's Weakness through the opponent's next turn."),
        reprints [("SSP", "224"), ("SSP", "241")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Duraludon")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            let metal = CardFilter::BasicEnergyOfElement(Metal);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: metal,
                min: 1,
            });
            pick(
                b,
                PickZone::Discard,
                metal,
                0,
                2,
                PickDest::AttachToMatchingActorSlots(BoardFilter::HasElement(Metal)),
                true,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 3, 0), 220, |b| {
            b.deal_active_damage(220)
                .apply_host_lock(HostLockKind::NoWeakness, 2);
        })?]);

    "132" basic("Iron Crown", Metal, 130).traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Metal Future creature, 130 HP, weak Fire, resists Grass, retreat 2. Metal plus Colorless deal 40, or 120 when the opponent has 3 or more Benched creatures. Metal plus two Colorless deal a plain 100.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 1), 40, |b| {
            b.if_else(
                Condition::BoardCountAtLeast {
                    seat: Opponent,
                    filter: BoardFilter::BenchOnly,
                    min: 3,
                },
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(40);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Metal, 1, 2), 100)?,
    ]);

    "135" basic("Dialga", Dragon, 130).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Distinct from 30C 103. Basic Dragon, 130 HP, no Weakness/Resistance, retreat 2. One Colorless privately searches the deck for 2 cards, shuffles the remaining deck, and places those cards on top in chosen order (no-op on empty deck). Psychic, Metal, and Colorless deal a plain 160.")
    => no_weakness(2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::Any,
                    2,
                    2,
                    PickDest::ActorTopDeckOrdered,
                    false,
                );
            });
        })?,
        plain_attack(EnergyCost::dual(Psychic, 1, Metal, 1, 1), 160)?,
    ]);

    "137" basic("Turtonator", Dragon, 120).cats(&[EnergyRemoval, ActiveAttackDamage])
        .verified("Distinct from POR 17. Basic Dragon, 120 HP, no Weakness/Resistance, retreat 3. One Fire discards 1 Energy card from the opponent's Active only if it is a Rule Box ex (choosing type when multiple distinct Energy are attached). Fighting plus two Colorless deal a plain 100.")
    => no_weakness(3).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: ACTIVE_EX,
                },
                |b| {
                    discard_opp_active_energy(b, false);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 2), 100)?,
    ]);

    "138" basic("Applin", Dragon, 40).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Distinct from SCR 12, TWM 17, and TWM 126. Basic Dragon, 40 HP, no Weakness/Resistance, retreat 1. One Colorless heals up to 30 damage from 1 chosen damaged friendly creature (no-op when none are damaged). Grass plus Fire flip a coin for a single hit of 50 on heads or 20 on tails.")
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Damaged)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?,
        attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 20, |b| {
            flip_damage(b, 50, 20);
        })?,
    ]);

    "139" stage1("Flapple", Dragon, 80).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Dragon from Applin, 80 HP, no Weakness/Resistance, retreat 1. One Colorless deals 20 per damage counter on the opposing Active. Grass plus Fire deal a plain 70. Equivalent printing: https://limitlesstcg.com/cards/SSP/210."),
        reprints [("SSP", "210")]
    => no_weakness(1).evolves("Applin").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::OppActiveDamageCounters, false);
        })?,
        plain_attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 70)?,
    ]);

    "140" stage1("Appletun", Dragon, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Dragon from Applin, 90 HP, no Weakness/Resistance, retreat 3. Two Colorless deal 50 and bar the defending Active from attacking during the opponent's next turn (unless shielded from effects or it switches/evolves). Grass plus Fire deal 130 and inflict 20 recoil damage on the attacker. Equivalent printing: https://limitlesstcg.com/cards/SSP/211."),
        reprints [("SSP", "211")]
    => no_weakness(3).evolves("Applin").attacks(vec![
        attack(cost_c(2), 50, |b| {
            b.deal_active_damage(50).apply_slot_lock(
                SlotTarget::OppActive,
                HostLockKind::CantAttack,
                DURING_OPP_NEXT_TURN,
            );
        })?,
        attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 130, |b| {
            b.deal_active_damage(130).self_attack_damage(20);
        })?,
    ]);

    "141" basic("Eternatus", Dragon, 150).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 150 HP, no Weakness/Resistance, retreat 2. One Darkness deals 10, or 90 when the opposing Active is a Rule Box ex. Fire plus two Darkness discard the Stadium in play and then deal 230; if no Stadium is in play, the attack does nothing.")
    => no_weakness(2).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 10, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: ACTIVE_EX,
                },
                |b| {
                    b.deal_active_damage(90);
                },
                |b| {
                    b.deal_active_damage(10);
                },
            );
        })?,
        attack(EnergyCost::dual(Fire, 1, Darkness, 2, 0), 230, |b| {
            b.when(Condition::StadiumInPlay, |b| {
                b.discard_stadium().deal_active_damage(230);
            });
        })?,
    ]);

    "143" basic("Eevee", Colorless, 50).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, Fighting weakness, retreat 1. While Active it may evolve on its owner's first turn or the turn it came into play. Two Colorless deal 30 and 10 to itself."),
        reprints [("PRE", "74"), ("SVP", "173")]
    => CardDraft {
        weakness: Some(Fighting),
        retreat: 1,
        attacks: vec![attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        })?],
        ..CardDraft::default()
    }
    .gated_passive(None, PassiveEffect::EvolveIgnoringTimingWhileActive);

    "144" basic("Snorlax", Colorless, 150).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Colorless, 150 HP, weak Fighting, retreat 3. One Colorless deals 20 and draws 1 card. Three Colorless deal a plain 100.")
    => creature(Fighting, 3).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 1);
        })?,
        plain_attack(cost_c(3), 100)?,
    ]);

    "145" basic("Slakoth", Colorless, 60).cats(&[PlayRestrictionLock])
        .verified("Take It Easy removes up to six damage counters from its user and prevents that user from retreating on its next turn. SSP 212 is the alternate art."),
        reprints [("SSP", "212")]
    => creature(Fighting, 2).attacks(vec![attack(cost_c(1), 0, |b| {
        b.heal_active(60)
            .apply_slot_lock(SlotTarget::Host, HostLockKind::CantRetreatOppActive, 3);
    })?]);

    "146" stage1("Vigoroth", Colorless, 90).cats(&[ActiveAttackDamage])
        .verified("Slakoth evolves into this Stage 1. Slashing Claw hits the opposing Active for 50 at a cost of two Colorless.")
    => creature(Fighting, 2)
        .evolves("Slakoth")
        .attacks(vec![plain_attack(cost_c(2), 50)?]);

    "147" stage2("Slaking ex", Colorless, 340).ex()
        .cats(&[PlayRestrictionLock, ActiveAttackDamage, EnergyRemoval])
        .verified("Born to Slack restricts attacks to opponents with an ex or V on the field. Great Swing hits for 280, then the attacker discards one of its Energy. SSP 227 has the same mechanics."),
        reprints [("SSP", "227")]
    => CardDraft {
        // The Standard pool's rule-box creatures are exactly its ex creatures.
        passive: PassiveEffect::RequireRelativeBoardCountToAttack {
            seat: RelSeat::Opponent,
            filter: BoardFilter::RuleBox,
            min: 1,
        },
        ..creature(Fighting, 4)
            .evolves("Vigoroth")
            .attacks(vec![energy_discard_attack(cost_c(2), 280, 1, None)?])
    };

    "148" basic("Swablu", Colorless, 50).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Distinct from DLR 81. Basic Colorless, 50 HP, weak Lightning, resists Fighting, retreat 1. One Colorless deals 10 and Confuses the opposing Active.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        cost_c(1),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_condition(Opponent, COND_CONFUSED);
        },
    )?]);

    "149" basic("Zangoose", Colorless, 90).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless, 90 HP, weak Fighting, retreat 1. One Colorless flips 3 coins for a single hit of 10 on zero heads, 30 on one head, 60 on two heads, or 90 on three heads.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, ssp_149_fury_cutter)?]);

    "150" basic("Kecleon", Colorless, 70).cats(&[CoinFlipChance, BenchSnipeDamage])
        .verified("Distinct from DLR 83. Basic Colorless, 70 HP, weak Fighting, retreat 1. Passive Ability flips a coin whenever this creature would take attack damage and prevents that damage on heads. Two Colorless deal 30 damage to one chosen opposing creature (no Weakness/Resistance on Bench; respects bench damage shields). Equivalent printing: https://limitlesstcg.com/cards/SSP/213."),
        reprints [("SSP", "213")]
    => creature(Fighting, 1)
        .passive(PassiveEffect::CoinFlipPreventAttackDamage)
        .attacks(vec![attack(cost_c(2), 0, |b| {
            b.bench_snipe_damage(30);
        })?]);

    "151" basic("Bouffalant", Colorless, 130).cats(&[ActiveAttackDamage, ReactiveTrigger, EnergyRemoval])
        .verified("A different card from the SCR 119 Bouffalant. Basic Colorless, 130 HP, weak Fighting, retreat 2. Two Colorless deal 40; during the opponent's next turn, each time attack damage from an opposing creature hits this creature (even if it is Knocked Out) put 6 damage counters on the attacking creature. The effect ends if this creature leaves the Active Spot or evolves. Four Colorless deal 150 and discard 2 Energy from the attacker.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(2), 40, |b| {
            b.deal_active_damage(40)
                .apply_host_lock(HostLockKind::RetaliateCounters(6), DURING_OPP_NEXT_TURN);
        })?,
        energy_discard_attack(cost_c(4), 150, 2, None)?,
    ]);

    "152" basic("Rufflet", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Lightning, resists Fighting, retreat 1. Two Colorless deal a plain 30.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "153" stage1("Braviary", Colorless, 130).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Rufflet, 130 HP, weak Lightning, resist Fighting, retreat 1. Two Colorless force a chosen opposing Benched creature into the Active Spot and hit the newly Active creature for 40 (nothing happens without a Bench target). Three Colorless deal 120. Equivalent printing: https://limitlesstcg.com/cards/SSP/214."),
        reprints [("SSP", "214")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Rufflet")
        .attacks(vec![
            attack(cost_c(2), 0, |b| {
                b.switch_active_filtered(Opponent, Actor, BoardFilter::Any);
                b.when(Condition::LastCountPositive, |b| {
                    b.deal_active_damage(40);
                });
            })?,
            plain_attack(cost_c(3), 120)?,
        ]);

    "154" basic("Helioptile", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Distinct from ASC/63 (Lightning). One Colorless deals 10. Three Colorless deal 40 and inflict 10 recoil damage on the attacker.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(3), 40, |b| {
            b.deal_active_damage(40).self_attack_damage(10);
        })?,
    ]);

    "155" stage1("Heliolisk", Colorless, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Helioptile, 110 HP, weak Fighting, retreat 1. One Colorless publicly fetches zero through four Energy cards (Basic or Special) from deck into hand and shuffles (no-op when deck is empty). Three Colorless deal 80.")
    => creature(Fighting, 1)
        .evolves("Helioptile")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(b, Deck, CardFilter::AnyEnergy, 0, 4, ActorHand, true);
                    b.shuffle_deck(Actor);
                });
            })?,
            plain_attack(cost_c(3), 80)?,
        ]);

    "157" basic("Tandemaus", Colorless, 40).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 40 HP, weak Fighting, retreat 1. One Colorless flips a coin for a single hit of 20 on heads or 10 on tails.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        flip_damage(b, 20, 10);
    })?]);

    "159" basic("Cyclizar ex", Colorless, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, BenchSnipeDamage, DrawCards])
        .verified("Basic Colorless Tera ex (2 Prizes), 210 HP, weak Fighting, retreat 1. Tera shields this creature from all attack damage while Benched. Three Colorless deal 130 to the opposing Active and 30 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench shields). Grass, Fire, and Psychic deal 180 and offer the option to draw 5 cards (skipped automatically when deck is empty). Equivalent printing: https://limitlesstcg.com/cards/SSP/228."),
        reprints [("SSP", "228")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(3), 130, |b| {
            b.deal_active_damage(130)
                .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(
            EnergyCost::triple(Grass, 1, Fire, 1, Psychic, 1, 0),
            180,
            |b| {
                b.deal_active_damage(180);
                b.unless(Condition::DeckNonEmpty(Actor), |b| {
                    b.halt();
                });
                let skip = b.declare_label();
                let draw = b.declare_label();
                b.choose_mode_to(&[skip, draw])
                    .bind_label(draw)
                    .draw(Actor, 5)
                    .bind_label(skip);
            },
        )?,
    ]);

    "162" tool("Amulet of Hope").ace_spec().cats(&[ReactiveTrigger, DeckSearchAndShuffle])
        .verified("ACE SPEC Tool. When the holder is Knocked Out by damage from an opposing attack, its owner takes up to three cards of their choice from the deck into hand, then randomizes the deck.")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnHostKnockedOutByOppAttack,
        false,
        None,
        |b| {
            b.pick_from_zone(
                Actor,
                PickZone::Deck,
                CardFilter::Any,
                1,
                3,
                false,
                PickDest::ActorHand,
                false,
            )
            .shuffle_deck(Actor);
        },
    )?);

    "164" item("Brilliant Blender").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("ACE SPEC. Privately search the deck, send one through five chosen cards to the discard pile, then randomize the deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, Deck, CardFilter::Any, 1, 5, ActorDiscard, false);
        b.shuffle_deck(Actor);
    })?;

    "167" supporter("Clemont's Quick Wit")
        .verified("Remove up to 60 damage from every Lightning creature the user has in play; needs at least one damaged friendly Lightning creature."),
        reprints [("SSP", "229"), ("SSP", "243")]
    => CardDraft {
        with_predicates: Some(clemonts_quick_wit),
        ..CardDraft::default()
    };

    "169" tool("Counter Gain").cats(&[ContinuousStatModifier])
        .verified("While its owner has strictly more Prize cards left than the opponent, the host's attacks need one fewer Colorless; typed requirements never shrink. Same mechanics: https://limitlesstcg.com/cards/SSP/249, https://limitlesstcg.com/cards/ASC/186, https://limitlesstcg.com/cards/ASC/259."),
        reprints [("ASC", "186"), ("ASC", "259"), ("SSP", "249")]
    => passive(PassiveEffect::AttackCostReductionIfMorePrizes { colorless: 1 });

    "170" supporter("Cyrano").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for up to 3 Pokemon ex to hand, then shuffle"),
        reprints [("SSP", "230")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::RuleBoxCreature,
            0,
            3,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "172" item("Dragon Elixir")
        .verified("Item. Removes up to 60 damage from the owner's Active Dragon creature; playable only while the owner's Active is a damaged Dragon creature.")
    => trainer(|b| {
        b.preconditions([
            Condition::OwnActiveMatches(BoardFilter::HasElement(Element::Dragon)),
            Condition::OwnActiveMatches(BoardFilter::Damaged),
        ])
        .heal_active(60);
    })?;

    "173" supporter("Drasna").cats(&[HandShuffleDraw, CoinFlipChance])
        .verified("Supporter. Shuffles the owner's hand into deck, flips a coin, and draws 8 on heads or 3 on tails. Playable with an empty remaining hand if the deck is non-empty. Equivalent printing: https://limitlesstcg.com/cards/SSP/231."),
        reprints [("SSP", "231")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ])
        .shuffle_hand_into_deck(Actor)
        .coin_flip(
            |b| {
                b.draw(Actor, 8);
            },
            |b| {
                b.draw(Actor, 3);
            },
        );
    })?;

    "175" item("Dusk Ball").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/SSP/175; official-rulebook-2026-02", "Item: inspect bottom 7 cards of deck, optionally move 1 creature to hand, and shuffle remaining cards back into deck")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .bottom_deck_pick_revealed(
                7,
                0,
                1,
                CardFilter::AnyCreature,
                TopDeckRest::ShuffleIntoDeck,
            );
    })?;

    "176" item("Energy Search Pro").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("ACE SPEC Item. With a non-empty deck, searches deck for any number of Basic Energy cards of distinct elements, publicly reveals them, moves them to hand, and shuffles the deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .pick_from_zone(
                Actor,
                Deck,
                CardFilter::BasicEnergy,
                0,
                ANY_AMOUNT,
                true,
                ActorHand,
                true,
            )
            .shuffle_deck(Actor);
    })?;

    "177" stadium("Gravity Mountain").cats(&[ContinuousStatModifier])
        .draft("Stadium: every Stage 2 creature in play (both sides) has -30 max HP"),
        reprints [("SSP", "250")]
    => passive(PassiveEffect::Stage2HpModifierStadium { delta: -30 });

    "179" supporter("Lisia's Appeal").cats(&[SwitchActive, ApplySpecialCondition])
        .verified("Needs a Basic on the opposing Bench. The user picks one to swap into the opposing Active spot; only if that swap happens does the new Active become Confused."),
        reprints [("SSP", "234"), ("SSP", "246")]
    => predicate_draft(lisias_appeal);

    "180" stadium("Lively Stadium").cats(&[ContinuousStatModifier])
        .verified("While in play, every Basic creature on both sides has 30 more maximum HP.")
    => passive(PassiveEffect::MaxHpModifierStadium {
        filter: BoardFilter::Basic,
        delta: 30,
    });

    "182" item("Megaton Blower").ace_spec().cats(&[EnergyRemoval])
        .verified("ACE SPEC Item. Playable while any Stadium is in play or the opponent has an attached Tool or Special Energy. Discards every Tool and Special Energy from opposing creatures (respecting effect shields) and discards any Stadium in play.")
    => trainer(|b| {
        b.any_preconditions([
            opp_has(BoardFilter::HasTool),
            opp_has(BoardFilter::HasAttachedEnergy { special_only: true }),
            Condition::StadiumInPlay,
        ])
        .discard_all_attachments(Opponent, true, true)
        .discard_stadium();
    })?;

    "183" item("Miracle Headset").ace_spec().cats(&[DiscardRecovery])
        .verified("ACE SPEC. Return one or two Supporters from the public discard pile to hand; playable only while the discard holds a Supporter.")
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: Discard,
            filter: CardFilter::Supporter,
            min: 1,
        });
        pick(b, Discard, CardFilter::Supporter, 1, 2, ActorHand, true);
    })?;

    "185" item("Precious Trolley").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("ACE SPEC Item requiring a non-empty deck and Bench space: searches the deck for any number of Basic creatures up to available Bench space, puts them onto the Bench, and shuffles.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(b, Deck, BASIC, 0, 8, ActorBench, false);
        b.shuffle_deck(Actor);
    })?;

    "187" supporter("Surfer").cats(&[SwitchActive, DrawCards])
        .verified("Needs a friendly Benched creature. Swap the user's Active for a Benched creature they pick; only after that swap, draw until the hand holds five cards."),
        reprints [("ASC", "200"), ("ASC", "293"), ("SSP", "235")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Actor))
            .switch_active(Actor)
            .draw_until_hand_size(5);
    })?;

    "189" item("Tera Orb").cats(&[DeckSearchAndShuffle])
        .verified("Item. Restricted search for at most one Tera creature, shown publicly and taken to hand, then the deck is randomized.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            Deck,
            CardFilter::HasTrait(TRAIT_TERA),
            0,
            1,
            ActorHand,
            true,
        );
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.shuffle_deck(Actor);
        });
    })?;

    "190" supporter("Tyme").cats(&[DrawCards])
        .verified("Needs a creature card in hand. The user secretly sets one aside and names it; the opponent guesses its printed HP, then it is shown and kept in hand. A right guess lets the opponent draw four, a wrong one lets the user draw four."),
        reprints [("PRE", "143")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: CardFilter::AnyCreature,
            min: 1,
        })
        .guess_hidden_stat()
        .if_else(
            Condition::LastCountPositive,
            |b| {
                b.draw(Opponent, TYME_DRAW);
            },
            |b| {
                b.draw(Actor, TYME_DRAW);
            },
        );
    })?;

    "191" special_energy("Enriching Energy").typed(Colorless).ace_spec()
        .cats(&[SpecialEnergyAttachTrigger, DrawCards])
        .draft("ACE SPEC Special Energy; provides [C]; on attach from hand draw 4")
    => CardDraft::default().trigger(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
        b.draw(Actor, 4);
    })?);
}
const TYME_DRAW: u8 = 4;

fn clemonts_quick_wit(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let damaged_lightning = slot_pred(
        preds,
        SlotPred {
            element: Some(Element::Lightning),
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: damaged_lightning,
        })
        .heal_board_filtered(BoardFilter::HasElement(Element::Lightning), 60);
    })
}

fn def_of(set: &str, number: &str) -> prizeline_core::CardDefId {
    prizeline_core::CardDefId(
        crate::resolve_printing(&crate::PrintingId::new(set, number)).expect("registered printing")
            as u16,
    )
}

fn lisias_appeal(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let benched_basic = slot_pred(
        preds,
        SlotPred {
            position: SlotPosition::Bench,
            stage_mask: 1 << Stage::Basic as u8,
            ..SlotPred::default()
        },
    )?;
    d.trainer = Some(checked(preds, |b| {
        b.precondition(opp_has(benched_basic))
            .switch_active_filtered(Opponent, Actor, BoardFilter::Basic);
        // `SwitchActiveFiltered` reports a completed swap through `last_count`.
        b.when(Condition::LastCountPositive, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        });
    })?);
    Ok(d)
}

// All authored cards use existing `shared.rs` / `author.rs` / `ProgramBuilder` helpers directly


// Needs:
//   use crate::author::AttackDraft;
//   use prizeline_core::predicates::CardPred;
//   use prizeline_core::{Supertype, TrainerKind};
//   use prizeline_dsl::VerifyError;

/// Target hand size for SSP 52 Quaquaval's Up-Tempo Ability.
const SSP_52_QUAQUAVAL_HAND_TARGET: u8 = 5;

fn ssp_61_rotom_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let item_or_tool = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Trainer as u8,
            trainer_kind_mask: (1 << TrainerKind::Item as u8) | (1 << TrainerKind::Tool as u8),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))?;
    draft.attacks = vec![
        AttackDraft {
            usable_turn_one_going_first: false,
            cost: EnergyCost::single(Element::Lightning, 1, 0),
            base_damage: 0,
            program: checked(preds, |b| {
                b.when(Condition::HandNonEmpty(Opponent), |b| {
                    b.with_revealed_opp_hand(|b| {
                        b.pick_from_zone(
                            Opponent,
                            PickZone::Hand,
                            item_or_tool,
                            ANY_AMOUNT,
                            ANY_AMOUNT,
                            false,
                            PickDest::ZoneOwnerDiscard,
                            true,
                        );
                    });
                });
            })?,
        },
        AttackDraft {
            usable_turn_one_going_first: false,
            cost: EnergyCost::single(Element::Lightning, 1, 0),
            base_damage: 0,
            program: checked(preds, |b| {
                b.deal_scaled_damage(0, 20, DamageScale::OppActiveAttachedEnergy, false);
            })?,
        },
    ];
    Ok(draft)
}


fn ssp_92_tapu_lele_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_confused = slot_pred(
        preds,
        SlotPred {
            position: SlotPosition::Active,
            missing_condition_mask: COND_CONFUSED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(cost_c(2), 20, |b| {
            b.deal_active_damage(20)
                .apply_condition(Opponent, COND_CONFUSED);
        })?,
        attack(EnergyCost::single(Element::Psychic, 1, 2), 90, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: not_confused,
                },
                |b| {
                    b.deal_active_damage(90);
                },
                |b| {
                    b.deal_active_damage(180);
                },
            );
        })?,
    ];
    Ok(draft)
}

/// Flips 3 coins and deals a single hit: 10 (0 heads), 30 (1), 60 (2), or 90 (3).
fn ssp_149_fury_cutter(b: &mut ProgramBuilder) {
    b.coin_flip(
        |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 90, 60);
                },
                |b| {
                    flip_damage(b, 60, 30);
                },
            );
        },
        |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 60, 30);
                },
                |b| {
                    flip_damage(b, 30, 10);
                },
            );
        },
    );
}
