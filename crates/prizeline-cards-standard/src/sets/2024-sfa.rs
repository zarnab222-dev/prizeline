//! `SFA`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AttackDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::predicates::{CardPred, Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Supertype, TriggerKind,
};
use prizeline_dsl::{BuildError, VerifyError};

define_set! {
    "SFA";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
        use PickDest::ActorHand;
        let grass = EnergyCost::single(Grass, 1, 0);
    }

    "1" basic("Joltik", Grass, 40).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. One Grass deals 10 and flips a coin; on heads, prevents all damage from and effects of opponent's attacks to this creature during the opponent's next turn.")
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.deal_active_damage(10).on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "2" stage1("Galvantula", Grass, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Grass from Joltik, 100 HP, weak Fire, retreat 1. Ability adds 50 damage (before Weakness and Resistance) to this creature's attacks against an opposing Active that has a functioning Ability. Grass plus Colorless deals 50, or 130 if this creature has any Lightning Energy attached.")
    => CardDraft {
        with_predicates: Some(sfa_2_galvantula_passive),
        ..creature(Fire, 1)
            .evolves("Joltik")
            .attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 50, |b| {
                b.if_else(
                    Condition::HostHasEnergy(Lightning),
                    |b| {
                        b.deal_active_damage(130);
                    },
                    |b| {
                        b.deal_active_damage(50);
                    },
                );
            })?])
    };

    "3" basic("Rowlet", Grass, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("One Colorless draws one card. One Grass deals 10 damage.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(grass, 10)?,
    ]);

    "5" stage2("Decidueye", Grass, 150).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 2 Grass from Dartrix, 150 HP, weak Fire, retreat 2. One Colorless draws until the owner holds 7 cards. One Grass requires discarding one Basic Grass Energy from hand; if unable, the attack does nothing, otherwise it deals 170.")
    => creature(Fire, 2).evolves("Dartrix").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw_until_hand_size(7);
        })?,
        attack(EnergyCost::single(Grass, 1, 0), 170, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Grass),
                1,
                1,
                PickDest::ActorDiscard,
                true,
            );
            b.when(Condition::LastCountPositive, |b| {
                b.deal_active_damage(170);
            });
        })?,
    ]);

    "6" basic("Tapu Bulu", Grass, 140).cats(&[ActiveAttackDamage])
        .verified("Deals 220 to the defender and 30 recoil to the attacker."),
        reprints [("SFA", "65")]
    => creature(Fire, 3).attacks(vec![attack(EnergyCost::single(Grass, 2, 2), 220, |b| {
        b.deal_active_damage(220).self_attack_damage(30);
    })?]);

    "7" basic("Houndour", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Two Colorless deal 20. Fire plus two Colorless deal 50.")
    => creature(Water, 1).attacks(vec![
        plain_attack(cost_c(2), 20)?,
        plain_attack(EnergyCost::single(Fire, 1, 2), 50)?,
    ]);

    "8" stage1("Houndoom", Fire, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Fire from Houndour, 120 HP, weak Water, retreat 2. Two Colorless deal 50. Fire plus two Colorless deal 100 and reduce the defending Active's attack damage by 100 (before Weakness and Resistance) during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/SFA/66."),
        reprints [("SFA", "66")]
    => creature(Water, 2).evolves("Houndour").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Fire, 1, 2), 100, |b| {
            b.deal_active_damage(100)
                .apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(100), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "10" basic("Horsea", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. One Water heals 30 damage from this creature. Two Colorless deal 20. Equivalent printing: https://limitlesstcg.com/cards/SFA/67."),
        reprints [("SFA", "67")]
    => creature(Lightning, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.slot_op(SlotTarget::Host, SlotAction::Heal(30));
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "11" stage1("Seadra", Water, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Water from Horsea, 90 HP, weak Lightning, retreat 1. One Water searches the deck for up to 3 creatures, reveals them into hand, and shuffles (no-op on empty deck). Two Colorless deal 40.")
    => creature(Lightning, 1).evolves("Horsea").attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::AnyCreature, 0, 3, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(cost_c(2), 40)?,
    ]);

    "12" stage2("Kingdra ex", Water, 310).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Stage 2 Water ex from Seadra (2 Prizes), 310 HP, weak Lightning, retreat 1. One Water puts up to 3 Water creatures of any stage from the owner's discard pile directly onto their Bench. Two Colorless deal 50 plus 50 per attached Water Energy unit on this creature. Equivalent printing: https://limitlesstcg.com/cards/SFA/80."),
        reprints [("SFA", "80")]
    => CardDraft {
        with_predicates: Some(sfa_12_kingdra_ex_draft),
        ..creature(Lightning, 1).evolves("Seadra").attacks(vec![
            attack(cost_c(2), 50, |b| {
                b.deal_scaled_damage(50, 50, DamageScale::HostEnergyOfElement(Some(Water)), false);
            })?,
        ])
    };

    "22" stage1("Sylveon", Psychic, 120).cats(&[CoinFlipChance, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Eevee, 120 HP, weak Metal, retreat 1. One Psychic flips a coin; on heads, chooses one opposing Benched creature and shuffles it and all attached cards into the opponent's deck. Psychic plus two Colorless deal 90 and Confuse the opposing Active.")
    => creature(Metal, 1).evolves("Eevee").attacks(vec![
        attack(cost_p(), 0, |b| {
            b.on_heads(|b| {
                b.bounce_slots(Opponent, BoardFilter::BenchOnly, 1, false, true);
            });
        })?,
        attack(EnergyCost::single(Psychic, 1, 2), 90, |b| {
            b.deal_active_damage(90)
                .apply_condition(Opponent, COND_CONFUSED);
        })?,
    ]);

    "23" basic("Croagunk", Fighting, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. One Fighting deals 10. Fighting plus Colorless deals 40 on heads or 20 on tails.")
    => creature(Psychic, 1).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        attack(EnergyCost::single(Fighting, 1, 1), 20, |b| {
            flip_damage(b, 40, 20);
        })?,
    ]);

    "24" stage1("Toxicroak", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Croagunk, 130 HP, weak Psychic, retreat 1. Two Colorless deal 50. Fighting plus two Colorless deal 90, or 180 if the opposing Active is an Evolution creature.")
    => creature(Psychic, 1).evolves("Croagunk").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Fighting, 1, 2), 90, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Evolution,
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

    "26" basic("Slither Wing", Fighting, 140).traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Ancient Fighting, 140 HP, weak Psychic, retreat 3. Fighting plus Colorless deals 20, or 140 if the opponent has any Future creature in play. Two Fighting plus Colorless deal 130 and discard 2 Energy units from this creature.")
    => creature(Psychic, 3).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 1), 20, |b| {
            b.if_else(
                opp_has(BoardFilter::HasTrait(TRAIT_FUTURE)),
                |b| {
                    b.deal_active_damage(140);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        energy_discard_attack(EnergyCost::single(Fighting, 2, 1), 130, 2, None)?,
    ]);

    "27" basic("Zubat", Darkness, 50).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Darkness, 50 HP, weak Lightning, resist Fighting, retreat 1. One Darkness searches the deck for up to one Supporter, reveals it into hand, and shuffles (no-op on empty deck). One Darkness deals 10.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Supporter, 0, 1, PickDest::ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
    ]);

    "28" stage1("Golbat", Darkness, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness evolving from Zubat, 80 HP, weak Lightning, resists Fighting, retreat 1. One Darkness deals 30. Darkness plus Colorless deals 80 and prevents this creature from attacking during its owner's next turn.")
    => creature(Lightning, 1).resist(Fighting).evolves("Zubat").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 30)?,
        attack(EnergyCost::single(Darkness, 1, 1), 80, |b| {
            b.deal_active_damage(80)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "31" basic("Zorua", Darkness, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. Distinct from 30C/95 and DLR/66. One Colorless deals 10. Darkness plus Colorless flips two coins and deals 20 damage per heads. Equivalent printing: https://limitlesstcg.com/cards/SFA/75."),
        reprints [("SFA", "75")]
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(EnergyCost::single(Darkness, 1, 1), 0, |b| {
            damage_per_heads(b, 2, 20);
        })?,
    ]);

    "32" stage1("Zoroark", Darkness, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness evolving from Zorua, 120 HP, weak Grass, retreat 1. Two Colorless deal 60 damage per opposing Rule Box Pokémon (Pokémon ex and V; only ex exist in 2026-02 Standard). Darkness plus two Colorless deal 110.")
    => creature(Grass, 1).evolves("Zorua").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardCount(Opponent, BoardFilter::RuleBox),
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 110)?,
    ]);

    "35" basic("Yveltal", Darkness, 120).cats(&[PlaceDamageCounters, ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Darkness, 120 HP, weak Lightning, resists Fighting, retreat 1. Distinct from MEG/88. One Darkness puts 2 damage counters on each opposing creature that already has damage counters on it (respects effect shields and bench counter protection). Two Darkness plus Colorless deal 100 and flip a coin; on heads, discard one Energy from the opposing Active.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Damaged,
                picks: 0,
                distinct: true,
                all_matching: true,
                per_slot_coin: false,
                base: 2,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Counters,
            });
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 100, |b| {
            b.deal_active_damage(100).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        })?,
    ]);

    "36" basic("Okidogi ex", Darkness, 250).ex()
        .cats(&[DeckSearchAndShuffle, ApplySpecialCondition, ActiveAttackDamage])
        .verified("The first attack fetches zero to two basic Darkness Energy onto the attacker and randomizes the searched deck. A successful attachment poisons the attacker. Its other attack hits for 260 while poisoned or 130 otherwise."),
        reprints [("SFA", "82"), ("SFA", "90")]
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

    "41" basic("Cufant", Metal, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 100 HP, weak Fire, resists Grass, retreat 3. Metal plus Colorless deals 30. Two Metal plus Colorless deal 70. Equivalent printing: https://limitlesstcg.com/cards/SFA/76."),
        reprints [("SFA", "76")]
    => creature(Fire, 3).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 1), 30)?,
        plain_attack(EnergyCost::single(Metal, 2, 1), 70)?,
    ]);

    "43" basic("Varoom", Metal, 70).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Basic Metal, 70 HP, weak Fire, resists Grass, retreat 1. One Metal reduces attack damage this creature takes by 30 during the opponent's next turn (after Weakness and Resistance). Two Metal deal 20.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
            b.apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Metal, 2, 0), 20)?,
    ]);

    "44" basic("Axew", Dragon, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness or Resistance, retreat 2. One Fighting deals 10. Fighting plus Metal deals 30.")
    => no_weakness(2).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
        plain_attack(EnergyCost::dual(Fighting, 1, Metal, 1, 0), 30)?,
    ]);

    "46" stage2("Haxorus", Dragon, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Dragon evolving from Fraxure, 170 HP, no Weakness or Resistance, retreat 2. One Fighting Knocks Out the opposing Active if it has any Special Energy attached (respects effect shields). Fighting plus Metal deals 230 and discards the top 3 cards of the owner's deck.")
    => no_weakness(2).evolves("Fraxure").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
            b.when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::HasAttachedEnergy { special_only: true },
                },
                |b| {
                    b.ko_opp_active();
                },
            );
        })?,
        attack(EnergyCost::dual(Fighting, 1, Metal, 1, 0), 230, |b| {
            b.deal_active_damage(230).discard_top_deck(Actor, 3);
        })?,
    ]);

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
            b.targeted_hits(TargetedHits {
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
                })
                .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false);
        })?])
    };

    "48" basic("Meowth", Colorless, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Distinct from 30C/113. Two Colorless flip three coins and deal 20 damage per heads.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 0, |b| {
        damage_per_heads(b, 3, 20);
    })?]);

    "49" stage1("Persian", Colorless, 110).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Colorless evolving from Meowth, 110 HP, weak Fighting, retreat 1. Two Colorless flip three coins and deal 50 damage per heads. Three Colorless deal 100. Equivalent printing: https://limitlesstcg.com/cards/SFA/78."),
        reprints [("SFA", "78")]
    => creature(Fighting, 1).evolves("Meowth").attacks(vec![
        attack(cost_c(2), 0, |b| {
            damage_per_heads(b, 3, 50);
        })?,
        plain_attack(cost_c(3), 100)?,
    ]);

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

    "51" basic("Furfrou", Colorless, 100).cats(&[ActiveAttackDamage, DiscardRecovery])
        .verified("Basic Colorless, 100 HP, weak Fighting, retreat 1. Distinct from POR/67. One Colorless deals 30 and attaches one Basic Energy card from the owner's discard pile to one of their Benched creatures (when both are available).")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 30, |b| {
        b.deal_active_damage(30)
            .when(Condition::HasBenchCreature(Actor), |b| {
                b.when(
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: Discard,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    },
                    |b| {
                        pick(
                            b,
                            Discard,
                            CardFilter::BasicEnergy,
                            1,
                            1,
                            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                            true,
                        );
                    },
                );
            });
    })?]);

    "52" basic("Stufful", Colorless, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 80 HP, weak Fighting, retreat 2. One Colorless deals 30 to the opposing Active and 10 recoil damage to itself.")
    => creature(Fighting, 2).attacks(vec![attack(cost_c(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "53" stage1("Bewear", Colorless, 130).cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Stage 1 Colorless evolving from Stufful, 130 HP, weak Fighting, retreat 3. One Colorless deals 30, searches the owner's deck for up to one Basic Energy card to attach to itself, and shuffles (no-op on an empty deck). Three Colorless deal 130. Equivalent printing: https://limitlesstcg.com/cards/SFA/79."),
        reprints [("SFA", "79")]
    => creature(Fighting, 3).evolves("Stufful").attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.deal_active_damage(30).when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    Deck,
                    CardFilter::BasicEnergy,
                    0,
                    1,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(cost_c(3), 130)?,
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

    "56" supporter("Cassiopeia").cats(&[DeckSearchAndShuffle])
        .verified("Supporter. Playable only as the last card in hand (and when the deck is non-empty). Searches the deck for 1 to 2 cards without revealing them, puts them into hand, and shuffles (Compendium 2301). Equivalent printings: https://limitlesstcg.com/cards/SFA/86, https://limitlesstcg.com/cards/SFA/94."),
        reprints [("SFA", "86"), ("SFA", "94")]
    => trainer(|b| {
        b.preconditions([
            Condition::HandSizeExactExcludingSelf(0),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(b, Deck, CardFilter::Any, 1, 2, ActorHand, false);
        b.shuffle_deck(Actor);
    })?;

    "57" supporter("Colress's Tenacity").cats(&[DeckSearchAndShuffle])
        .verified("Supporter: tutor one Stadium card and one Energy card from the deck, reveal them, take them into hand, then shuffle. Reprint https://limitlesstcg.com/cards/SFA/87 shares this text."),
        reprints [("SFA", "87")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .search_deck_pair_to_hand(CardFilter::Stadium, CardFilter::AnyEnergy);
    })?;

    "58" item("Dangerous Laser").ace_spec().cats(&[ApplySpecialCondition])
        .verified("ACE SPEC Item. Leaves the opposing Active both Burned and Confused; playable only while it is missing at least one of those Special Conditions.")
    => predicate_draft(sfa_58_dangerous_laser);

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
fn sfa_2_galvantula_passive(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let opp_active_with_ability = slot_pred(
        predicates,
        SlotPred {
            position: Position::Active,
            live_ability: Some(true),
            ..Default::default()
        },
    )?;
    draft.passive = PassiveEffect::HostDamageBoostVsFilter {
        defender: opp_active_with_ability,
        require_non_rule_box: false,
        amount: 50,
    };
    Ok(draft)
}

fn sfa_12_kingdra_ex_draft(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let water_creature = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            element: Some(Element::Water),
            ..CardPred::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    let king_order = AttackDraft {
        cost: EnergyCost::single(Element::Water, 1, 0),
        base_damage: 0,
        usable_turn_one_going_first: false,
        program: checked(preds, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                pick(
                    b,
                    PickZone::Discard,
                    water_creature,
                    0,
                    3,
                    PickDest::ActorBenchAnyStage,
                    true,
                );
            });
        })?,
    };
    draft.attacks.insert(0, king_order);
    Ok(draft)
}

fn sfa_58_dangerous_laser(
    draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_burned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_BURNED,
            ..SlotPred::default()
        },
    )?;
    let not_confused = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_CONFUSED,
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.any_preconditions([
            Condition::ActiveMatches {
                seat: Opponent,
                filter: not_burned,
            },
            Condition::ActiveMatches {
                seat: Opponent,
                filter: not_confused,
            },
        ])
        .apply_condition(Opponent, COND_BURNED | COND_CONFUSED);
    })
}
