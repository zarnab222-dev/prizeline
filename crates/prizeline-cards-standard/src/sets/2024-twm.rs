//! `TWM`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p, cost_rp,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder};

define_set! {
    "TWM";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use RelSeat::Actor;
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
        let gc = EnergyCost::single(Element::Grass, 1, 1);
    }

    "1" basic("Tangela", Grass, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 2. One Colorless deals 10; Grass plus Colorless deals 30.")
    => creature(Fire, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(gc, 30)?,
    ]);

    "2" stage1("Tangrowth", Grass, 150).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Grass from Tangela, 150 HP, weak Fire, retreat 4. Continuous Ability reduces incoming attack damage by 30 after Weakness and Resistance. Grass plus two Colorless deal 150 minus 10 per damage counter on this attacker (minimum 0).")
    => creature(Fire, 4)
        .evolves("Tangela")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![attack(
            EnergyCost::single(Grass, 1, 2),
            150,
            twm_2_loom_over,
        )?]);

    "4" basic("Spinarak", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Distinct from POR 1. One Grass deals 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(grass, 20)?]);

    "6" basic("Sunkern", Grass, 40).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. One Grass flips four coins and deals a single hit of 10 per heads.")
    => creature(Fire, 1).attacks(vec![attack(grass, 0, |b| {
        damage_per_heads(b, 4, 10);
    })?]);

    "7" stage1("Sunflora", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Sunkern, 100 HP, weak Fire, retreat 1. One Grass deals 60 per Fire Energy unit attached across the opponent's board. Grass plus Colorless deals 50 and heals 30 on this attacker. Equivalent printing: https://limitlesstcg.com/cards/TWM/169."),
        reprints [("TWM", "169")]
    => creature(Fire, 1).evolves("Sunkern").attacks(vec![
        attack(grass, 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardEnergy {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    element: Some(Fire),
                },
                false,
            );
        })?,
        attack(gc, 50, |b| {
            b.deal_active_damage(50).heal_active(30);
        })?,
    ]);

    "8" basic("Heracross", Grass, 120).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Grass, 120 HP, weak Fire, retreat 2. Distinct from DLR 1. Grass plus two Colorless deal 60 and flip a coin; heads Paralyzes the opposing Active. Grass plus three Colorless deal 130.")
    => creature(Fire, 2).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 2), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 3), 130)?,
    ]);

    "9" basic("Volbeat", Grass, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Distinct from 30C 3. One Colorless is usable on the first turn going first and searches the deck for up to two Basics onto the Bench before shuffling (no-op on empty deck or full Bench). Two Colorless deal 20, or 80 while Illumise is on the actor's Bench.")
    => {
        let mut quick_sign = attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        BASIC,
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?;
        quick_sign.usable_turn_one_going_first = true;
        let illumise = registry_species("Illumise");
        CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            attacks: vec![
                quick_sign,
                attack(cost_c(2), 20, |b| {
                    b.if_else(
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::BenchHasSpecies(illumise),
                        },
                        |b| {
                            b.deal_active_damage(80);
                        },
                        |b| {
                            b.deal_active_damage(20);
                        },
                    );
                })?,
            ],
            ..CardDraft::default()
        }
    };

    "10" basic("Illumise", Grass, 70).cats(&[SelfBounceOrShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Colorless is usable only on the second player's first turn (turn 2) and shuffles one chosen opposing Benched creature with all attached cards into its owner's deck (no-op with no opposing Bench). Grass plus Colorless deals 30.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.precondition(Condition::FirstTurnOnly)
                .bounce_slots(Opponent, BoardFilter::BenchOnly, 1, false, true);
        })?,
        plain_attack(gc, 30)?,
    ]);

    "12" basic("Phantump", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. Grass plus Colorless deals 20 and heals 20 on this attacker.")
    => creature(Fire, 2).attacks(vec![attack(gc, 20, |b| {
        b.deal_active_damage(20).heal_active(20);
    })?]);

    "14" basic("Grookey", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("One Grass pays for 10 damage. Two Grass pay for 30.")
    => creature(Fire, 1).attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Grass, 2, 0), 30)?,
    ]);

    "15" stage1("Thwackey", Grass, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can privately tutor one card per turn while its Active has a working Festival Lead. Two Grass pay for a 50-damage hit.")
    => creature(Fire, 2)
        .evolves("Grookey")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::OwnActiveHasAbilityWithTrait(TRAIT_FESTIVAL),
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                PickZone::Deck,
                CardFilter::Any,
                1,
                1,
                PickDest::ActorHand,
                false,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 50)?]);

    "17" basic("Applin", Grass, 40).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Grass printing: 10 damage, plus 20 more on a heads coin flip")
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(30);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "18" stage1("Dipplin", Grass, 80).traits(TRAIT_FESTIVAL)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Each friendly bench slot occupied adds 20 damage. Festival Grounds permits a second attack, including after a replacement is promoted."),
        reprints [("PRE", "10"), ("TWM", "170")]
    => creature(Fire, 2)
        .evolves("Applin")
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(leaf, 0, |b| {
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                false,
            );
        })?]);

    "19" basic("Iron Leaves", Grass, 120).traits(TRAIT_FUTURE)
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Grass Future, 120 HP, weak Fire, retreat 1. One Grass recovers 0 to 2 creatures from the actor's discard pile into hand (revealed publicly). Grass plus two Colorless deal 100, or 160 if an opposing attack's damage Knocked Out any friendly creature on the opponent's last turn.")
    => creature(Fire, 1).attacks(vec![
        attack(grass, 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::AnyCreature,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyCreature,
                        0,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        attack(EnergyCost::single(Grass, 1, 2), 100, |b| {
            b.if_else(
                Condition::OppAttackDamageKoLastTurn,
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "20" basic("Poltchageist", Grass, 30)
        .cats(&[PreventBenchAttackDamage, PreventBenchCounters, ActiveAttackDamage])
        .verified("On the Bench, its Ability shields only itself against damage and effects from opposing attacks. One Grass deals 10."),
        reprints [("TWM", "171")]
    => creature(Fire, 1)
        .passive(PassiveEffect::PreventBenchDamageAndEffectsToSelf)
        .attacks(vec![plain_attack(grass, 10)?]);

    "21" basic("Poltchageist", Grass, 40).cats(&[DiscardRecovery, CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 40 HP, weak Fire, retreat 1. Distinct from TWM 20 and PBL 5. One Grass retrieves one Basic Grass Energy from discard to hand (revealed). One Grass flips a coin for 30 on heads or nothing on tails.")
    => creature(Fire, 1).attacks(vec![
        attack(grass, 0, |b| {
            let basic_grass = CardFilter::BasicEnergyOfElement(Grass);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: basic_grass,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        basic_grass,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        attack(grass, 30, |b| {
            flip_damage(b, 30, 0);
        })?,
    ]);

    "22" stage1("Sinistcha", Grass, 70)
        .cats(&[PlaceDamageCounters, EnergyRemoval, ActiveAttackDamage])
        .verified("Either attack costs one Grass. Divide four counters across the opposing board, or discard zero to three attached Grass-providing cards from friendly hosts for 70 damage apiece.")
    => creature(Fire, 1).evolves("Poltchageist").attacks(vec![
        attack(grass, 0, |b| {
            b.targeted_hits(counters(4, 1, 0, DamageScale::None));
        })?,
        attack(grass, 0, |b| {
            b.discard_own_board_energy_filtered(
                CardFilter::EnergyProviding(Element::Grass),
                BoardFilter::Any,
                0,
                3,
            )
            .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?,
    ]);

    "23" stage1("Sinistcha ex", Grass, 240).ex()
        .cats(&[PlaceDamageCounters, DiscardRecovery, ActiveAttackDamage])
        .verified("One Colorless places two counters per discarded Basic Grass on a single enemy, then recycles all counted cards into the deck. Grass plus Colorless deals 120 and heals 30 on every friendly creature."),
        reprints [("TWM", "189"), ("TWM", "210")]
    => creature(Fire, 1).evolves("Poltchageist").attacks(vec![
        attack(cost_c(1), 0, |b| {
            let filter = CardFilter::BasicEnergyOfElement(Element::Grass);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter,
                    min: 1,
                },
                |b| {
                    b.targeted_hits(counters(
                        1,
                        0,
                        2,
                        DamageScale::ZoneCount(Actor, PickZone::Discard, filter),
                    ));
                    pick(
                        b,
                        PickZone::Discard,
                        filter,
                        u8::MAX,
                        u8::MAX,
                        PickDest::ActorDeck,
                        true,
                    );
                    b.shuffle_deck(Actor);
                },
            );
        })?,
        attack(gc, 120, |b| {
            b.deal_active_damage(120).heal_board(Actor, 30);
        })?,
    ]);

    "24" basic("Teal Mask Ogerpon", Grass, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 110 HP, weak Fire, retreat 1. One Colorless searches the deck for up to two Basic Energy cards, reveals them to hand, and shuffles (no-op on empty deck). Grass plus Colorless deals 20 plus 20 per opposing Benched creature.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergy,
                    0,
                    2,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        attack(gc, 20, |b| {
            b.deal_scaled_damage(
                20,
                20,
                DamageScale::BoardCount(Opponent, BoardFilter::BenchOnly),
                false,
            );
        })?,
    ]);

    "25" basic("Teal Mask Ogerpon ex", Grass, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, DrawCards, ActiveAttackDamage])
        .verified_src("limitless:TWM/25; limitless:TWM/190; limitless:TWM/211; limitless:TWM/221; limitless:PRE/12; limitless:PRE/145; limitless:PRE/177; limitless:SVP/166; official-rulebook-2026-02", "Basic Grass Tera ex, 210 HP, weak Fire, retreat 1; Teal Dance (once during your turn, per copy) attaches a Basic Grass Energy from hand to itself and, if attached, draws a card; [G][G][G] Myriad Leaf Shower does 30 plus 30 per Energy attached to both Active creatures"),
        reprints [("PRE", "12"), ("PRE", "145"), ("PRE", "177"), ("SVP", "166"), ("TWM", "190"), ("TWM", "211"), ("TWM", "221")]
    => {
        let grass = CardFilter::BasicEnergyOfElement(Grass);
        CardDraft {
            weakness: Some(Fire),
            retreat: 1,
            // "Once during your turn" binds each copy separately: no named group.
            ability: Some(ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: grass,
                    min: 1,
                });
                // The precondition guarantees the attach, so the draw that is
                // conditional on attaching always follows (an empty deck draws 0).
                pick(
                    b,
                    PickZone::Hand,
                    grass,
                    1,
                    1,
                    PickDest::AttachToHost,
                    false,
                );
                b.draw(Actor, 1);
            })?),
            attacks: vec![attack(EnergyCost::single(Grass, 3, 0), 30, |b| {
                b.deal_scaled_damage(30, 30, DamageScale::BothActivesAttachedEnergy, false);
            })?],
            ..CardDraft::default()
        }
    };

    "26" basic("Vulpix", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Distinct from 30C 9 and CRI 8. Two Fire deal 40.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 2, 0), 40)?]);

    "27" stage1("Ninetales", Fire, 120).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Fire from Vulpix, 120 HP, weak Water, retreat 2. Distinct from 30C 10 and CRI 9. Two Fire deal 90 and inflict both Burn and Confusion on the opposing Active.")
    => creature(Water, 2).evolves("Vulpix").attacks(vec![attack(
        EnergyCost::single(Fire, 2, 0),
        90,
        |b| {
            b.deal_active_damage(90)
                .apply_condition(Opponent, COND_BURNED)
                .apply_condition(Opponent, COND_CONFUSED);
        },
    )?]);

    "28" basic("Slugma", Fire, 80).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fire, 80 HP, weak Water, retreat 3. Fire plus Colorless deals 20 and Burns the opposing Active.")
    => creature(Water, 3).attacks(vec![attack(fire_colorless, 20, |b| {
        b.deal_active_damage(20)
            .apply_condition(Opponent, COND_BURNED);
    })?]);

    "29" stage1("Magcargo ex", Fire, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Fire Tera ex from Slugma (2 Prizes), 270 HP, weak Water, retreat 3; Tera shields it from all attack damage while Benched. Fire plus Colorless deals 70 and Burns the opposing Active. Two Fire plus Colorless discard the top card of each deck and deal 140 plus 140 for each Energy card discarded. Equivalent printing: https://limitlesstcg.com/cards/TWM/191."),
        reprints [("TWM", "191")]
    => creature(Water, 3).evolves("Slugma").attacks(vec![
        attack(fire_colorless, 70, |b| {
            b.deal_active_damage(70)
                .apply_condition(Opponent, COND_BURNED);
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 140, |b| {
            let actor_hit = b.declare_label();
            let done = b.declare_label();
            b.discard_top_deck_count_matching(Actor, 1, CardFilter::AnyEnergy)
                .jump_if_to(Condition::LastCountPositive, actor_hit)
                .discard_top_deck_count_matching(Opponent, 1, CardFilter::AnyEnergy)
                .if_else(
                    Condition::LastCountPositive,
                    |b| {
                        b.deal_active_damage(280);
                    },
                    |b| {
                        b.deal_active_damage(140);
                    },
                )
                .jump_to(done)
                .bind_label(actor_hit)
                .discard_top_deck_count_matching(Opponent, 1, CardFilter::AnyEnergy)
                .if_else(
                    Condition::LastCountPositive,
                    |b| {
                        b.deal_active_damage(420);
                    },
                    |b| {
                        b.deal_active_damage(280);
                    },
                )
                .bind_label(done);
        })?,
    ]);

    "30" basic("Torkoal", Fire, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 130 HP, weak Water, retreat 3. Distinct from DLR 22. Fire plus Colorless deals 30 and reduces incoming attack damage to this creature by 30 after Weakness and Resistance during the opponent's next turn. Fire plus two Colorless deal 110 and discard two Energy units from this attacker. Equivalent printing: https://limitlesstcg.com/cards/TWM/172."),
        reprints [("TWM", "172")]
    => creature(Water, 3).attacks(vec![
        attack(fire_colorless, 30, |b| {
            b.deal_active_damage(30).apply_host_lock(
                HostLockKind::ReduceDamageTaken(30),
                DURING_OPP_NEXT_TURN,
            );
        })?,
        energy_discard_attack(EnergyCost::single(Fire, 1, 2), 110, 2, None)?,
    ]);

    "31" basic("Chimchar", Fire, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, Water weakness, retreat 1. Fire plus Colorless hits the opposing Active for 20 on tails or 40 on heads.")
    => creature(Water, 1).attacks(vec![attack(fire_colorless, 20, |b| {
        flip_damage(b, 40, 20);
    })?]);

    "32" stage1("Monferno", Fire, 90).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fire evolving from Chimchar, 90 HP, Water weakness, retreat 1. Fire plus Colorless deals 40. Two Fire plus Colorless deal 80 and discard one Energy unit from the attacker.")
    => creature(Water, 1).evolves("Chimchar").attacks(vec![
        plain_attack(fire_colorless, 40)?,
        energy_discard_attack(EnergyCost::single(Fire, 2, 1), 80, 1, None)?,
    ]);

    "33" stage2("Infernape", Fire, 140).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Fire evolving from Monferno, 140 HP, Water weakness, retreat 1. Once per turn per copy, its Ability attaches one Basic Fire Energy, one Basic Fighting Energy, or one of each from hand to friendly creatures in any combination. Two Fire plus Colorless deal 200 and discard one Energy unit from the attacker. Equivalent printing: https://limitlesstcg.com/cards/TWM/173."),
        reprints [("TWM", "173")]
    => creature(Water, 1)
        .evolves("Monferno")
        .ability(ability(None, false, |b| {
            let energy = CardFilter::BasicEnergyOfEitherElement(Fire, Fighting);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Hand,
                filter: energy,
                min: 1,
            })
            .pick_from_zone(
                Actor,
                PickZone::Hand,
                energy,
                1,
                2,
                true,
                PickDest::AttachToChosenActorSlots,
                false,
            );
        })?)
        .attacks(vec![energy_discard_attack(
            EnergyCost::single(Fire, 2, 1),
            200,
            1,
            None,
        )?]);

    "34" basic("Darumaka", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, Water weakness, retreat 2. One Fire deals 10. Two Fire deal 50 and deal 20 recoil damage to the attacker.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        attack(EnergyCost::single(Fire, 2, 0), 50, |b| {
            b.deal_active_damage(50).self_attack_damage(20);
        })?,
    ]);

    "35" stage1("Darmanitan", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire evolving from Darumaka, 140 HP, Water weakness, retreat 3. Two Fire deal 60. Three Fire deal 210 and deal 70 recoil damage to the attacker.")
    => creature(Water, 3).evolves("Darumaka").attacks(vec![
        plain_attack(EnergyCost::single(Fire, 2, 0), 60)?,
        attack(EnergyCost::single(Fire, 3, 0), 210, |b| {
            b.deal_active_damage(210).self_attack_damage(70);
        })?,
    ]);

    "36" basic("Litwick", Fire, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Distinct from PBL/36. Basic Fire, 60 HP, Water weakness, retreat 1. One Fire searches the deck for up to one Basic creature to put onto the Bench and shuffles (skipped when the deck is empty or Bench is full). Fire plus Colorless deals 20.")
    => creature(Water, 1).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        BASIC,
                        0,
                        1,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(fire_colorless, 20)?,
    ]);

    "37" stage1("Lampent", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Distinct from PBL/37. Stage 1 Fire evolving from Litwick, 80 HP, Water weakness, retreat 1. One Fire deals 20. Fire plus Colorless deals 60 and discards every Energy card attached to the attacker.")
    => creature(Water, 1).evolves("Litwick").attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 20)?,
        attack(fire_colorless, 60, |b| {
            b.deal_active_damage(60)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "38" stage2("Chandelure", Fire, 130).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Evolves from Lampent. Once per turn each player may be made to draw one card. One Fire deals 30 per card in the opposing hand.")
    => creature(Water, 2)
        .evolves("Lampent")
        .ability(ability(None, false, |b| {
            b.any_preconditions([
                Condition::DeckNonEmpty(Actor),
                Condition::DeckNonEmpty(Opponent),
            ])
            .draw(Actor, 1)
            .draw(Opponent, 1);
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::HandSize(Opponent), false);
        })?]);

    "39" basic("Chi-Yu", Fire, 110).cats(&[DrawCards, ActiveAttackDamage])
        .draft("Draw two or attack for 60; a Stadium doubles the latter's base damage and is discarded.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        attack(fire_colorless, 60, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(120).discard_stadium();
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
    ]);

    "41" basic("Poliwag", Water, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Water, 60 HP, Lightning weakness, retreat 1. One Water deals 10. Two Colorless flip two coins and deal 20 per heads (no hit on zero heads).")
    => creature(Lightning, 1).attacks(vec![
        plain_attack(water, 10)?,
        attack(cost_c(2), 0, |b| {
            damage_per_heads(b, 2, 20);
        })?,
    ]);

    "42" stage1("Poliwhirl", Water, 100).cats(&[ApplySpecialCondition, CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Poliwag, 100 HP, Lightning weakness, retreat 2. One Water puts the opposing Active to Sleep. Two Colorless flip two coins and deal 30 per heads (no hit on zero heads).")
    => creature(Lightning, 2).evolves("Poliwag").attacks(vec![
        attack(water, 0, |b| {
            b.apply_condition(Opponent, COND_ASLEEP);
        })?,
        attack(cost_c(2), 0, |b| {
            damage_per_heads(b, 2, 30);
        })?,
    ]);

    "43" stage2("Poliwrath", Water, 170).cats(&[ApplySpecialCondition, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Stage 2 Water evolving from Poliwhirl, 170 HP, Lightning weakness, retreat 3. One Water puts the opposing Active to Sleep. Two Colorless deal 120, or optionally 240 and shuffle the attacker with all attached cards into its owner's deck.")
    => creature(Lightning, 3).evolves("Poliwhirl").attacks(vec![
        attack(water, 0, |b| {
            b.apply_condition(Opponent, COND_ASLEEP);
        })?,
        attack(cost_c(2), 120, |b| {
            let base = b.declare_label();
            let boost = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to(&[base, boost])
                .bind_label(base)
                .deal_active_damage(120)
                .jump_to(done)
                .bind_label(boost)
                .deal_active_damage(240)
                .bounce_or_shuffle_host(true)
                .shuffle_deck(Actor)
                .bind_label(done);
        })?,
    ]);

    "44" basic("Goldeen", Water, 50).traits(TRAIT_FESTIVAL)
        .cats(&[CoinFlipChance, EnergyRemoval, ContinuousStatModifier])
        .verified("Festival Lead lets it attack twice while Festival Grounds is in play, including after a knockout and promotion. Two Colorless deal 10, then flip once; heads discards one Energy from the opposing Active."),
        reprints [("PRE", "20")]
    => creature(Lightning, 1)
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(cost_c(2), 10, |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.slot_op(
                    SlotTarget::OppActive,
                    SlotAction::DiscardEnergy {
                        special_only: false,
                    },
                );
            });
        })?]);

    "45" stage1("Seaking", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Distinct from PRE/21 and PBL/14. Stage 1 Water evolving from Goldeen, 90 HP, Lightning weakness, retreat 1. One Water discards Tools on the opposing Active before dealing 50 (Standard permits one attached Tool per creature). Three Colorless deal 90.")
    => creature(Lightning, 1).evolves("Goldeen").attacks(vec![
        attack(water, 50, |b| {
            b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                .deal_active_damage(50);
        })?,
        plain_attack(cost_c(3), 90)?,
    ]);

    "47" basic("Corphish", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, Lightning weakness, retreat 2. Two Water plus Colorless deal 60.")
    => creature(Lightning, 2).attacks(vec![plain_attack(EnergyCost::single(Water, 2, 1), 60)?]);

    "48" stage1("Crawdaunt", Water, 130).cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Stage 1 Water evolving from Corphish, 130 HP, Lightning weakness, retreat 3. Water plus Colorless deals 40, then flips two coins and discards the top card of the opponent's deck for each heads. Two Water plus Colorless deal 180 and prevent the attacker from attacking during its owner's next turn.")
    => creature(Lightning, 3).evolves("Corphish").attacks(vec![
        attack(EnergyCost::single(Water, 1, 1), 40, |b| {
            b.deal_active_damage(40)
                .on_heads(|b| {
                    b.discard_top_deck(Opponent, 1);
                })
                .on_heads(|b| {
                    b.discard_top_deck(Opponent, 1);
                });
        })?,
        attack(EnergyCost::single(Water, 2, 1), 180, |b| {
            b.deal_active_damage(180)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "49" basic("Feebas", Water, 30).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 30 HP, Lightning weakness, retreat 1. One Water deals 10 per damage counter on the attacker.")
    => creature(Lightning, 1).attacks(vec![attack(water, 0, |b| {
        b.deal_scaled_damage(0, 10, DamageScale::HostDamageCounters, false);
    })?]);

    "52" stage1("Glalie", Water, 120).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Water evolving from Snorunt, 120 HP, Metal weakness, retreat 2. One Water deals 20 per damage counter on the opposing Active. Water plus two Colorless deal 140 and discard one Energy unit from the attacker.")
    => creature(Metal, 2).evolves("Snorunt").attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::OppActiveDamageCounters, false);
        })?,
        energy_discard_attack(EnergyCost::single(Water, 1, 2), 140, 1, None)?,
    ]);

    "53" stage1("Froslass", Water, 90).cats(&[PlaceDamageCounters, ActiveAttackDamage])
        .verified("Stage 1 from Snorunt. Passive Ability: each Checkup, every creature in play on either side that has an Ability gets one damage counter, Froslass copies excepted. Attack: Water plus one Colorless for 60. Same mechanics: https://limitlesstcg.com/cards/TWM/174, https://limitlesstcg.com/cards/SVP/117."),
        reprints [("SVP", "117"), ("TWM", "174")]
    => creature(Metal, 1)
        .evolves("Snorunt")
        .passive(PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 })
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 60)?]);

    "55" basic("Phione", Water, 70).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Water, 70 HP, Lightning weakness, retreat 1. One Colorless moves one Supporter from the discard pile into hand (when at least one is present). One Water deals 20 per Energy unit attached to the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/TWM/175."),
        reprints [("TWM", "175")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::Supporter,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::Supporter,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::OppActiveAttachedEnergy, false);
        })?,
    ]);

    "56" basic("Froakie", Water, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("May recruit up to two Basics sharing its name from deck to open Bench slots. Its other attack deals 10.")
    => creature(Lightning, 1).attacks(vec![
        attack(water, 0, |b| {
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
        })?,
        plain_attack(water, 10)?,
    ]);

    "57" stage1("Frogadier", Water, 90).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Distinct from CRI/21. Stage 1 Water evolving from Froakie, 90 HP, Lightning weakness, retreat 1. One Water deals 20 and flips a coin; heads Paralyzes the opposing Active.")
    => creature(Lightning, 1).evolves("Froakie").attacks(vec![attack(water, 20, |b| {
        b.deal_active_damage(20).on_heads(|b| {
            b.apply_condition(Opponent, COND_PARALYZED);
        });
    })?]);

    "58" basic("Cramorant", Water, 110).cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. One Water deals 20. Three Colorless deal 120 attack damage to any one opposing creature (Weakness/Resistance apply only on Active; Bench damage shields apply), then discard every Energy attached to this creature. Equivalent printing: https://limitlesstcg.com/cards/TWM/176."),
        reprints [("TWM", "176")]
    => creature(Lightning, 1).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 20)?,
        attack(cost_c(3), 0, |b| {
            b.bench_snipe_damage(120)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "59" basic("Finizen", Water, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("One Water deals 30 and prevents the attacker from attacking on its next turn.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
        b.deal_active_damage(30)
            .apply_host_lock(HostLockKind::CantAttack, 3);
    })?]);

    "60" stage1("Palafin", Water, 100)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Once during its owner's turn, moving from Active to Bench may swap in a Palafin ex searched from deck; attachments, damage, and time in play stay on the slot, the old card goes to the deck, and the deck is shuffled. Water plus Colorless deals 30.")
    => {
        let palafin_ex = registry_species("Palafin ex");
        CardDraft {
            evolves_from: Some("Finizen"),
            weakness: Some(Lightning),
            retreat: 1,
            trigger: Some(trigger(
                TriggerKind::OnMoveActiveToBench,
                true,
                None,
                |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .swap_host_with_deck_card(CardFilter::HasSpecies(palafin_ex));
                },
            )?),
            attacks: vec![plain_attack(EnergyCost::single(Water, 1, 1), 30)?],
            ..CardDraft::default()
        }
    };

    "61" stage1("Palafin ex", Water, 340).ex().cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Enters play only through Palafin's swap Ability. One Water deals 250 and the attacker cannot attack during its owner's next turn."),
        reprints [("PRE", "151"), ("SVP", "126"), ("TWM", "193")]
    => CardDraft {
        enter_only_via_effect: true,
        ..creature(Lightning, 2)
            .evolves("Finizen")
            .attacks(vec![attack(EnergyCost::single(Water, 1, 0), 250, |b| {
                b.deal_active_damage(250)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?])
    };

    "62" basic("Iron Bundle", Water, 90).traits(TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Water Future creature, 90 HP, weak Lightning, retreat 1. Water plus Colorless deals 60, then swaps this creature with a chosen friendly Benched creature; only if that swap occurs, the opponent must move their Active to their Bench and choose the replacement (no-op if either side has no Bench).")
    => creature(Lightning, 1).attacks(vec![attack(
        EnergyCost::single(Water, 1, 1),
        60,
        |b| {
            b.deal_active_damage(60).when(
                Condition::HasBenchCreature(Actor),
                |b| {
                    b.switch_active(Actor).switch_active_filtered(
                        Opponent,
                        Opponent,
                        BoardFilter::Any,
                    );
                },
            );
        },
    )?]);

    "64" basic("Wellspring Mask Ogerpon ex", Water, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, PlayRestrictionLock, SelfBounceOrShuffle, BenchSnipeDamage])
        .verified("Basic Water Tera ex, 210 HP, weak Lightning, retreat 1; the Tera rule shields it from all attack damage while Benched. [C] deals 20 and the defending Active cannot retreat during the opponent's next turn. [W][C][C] deals 100, then the attacker may return 3 of its attached Energy cards to its owner's deck (shuffled); only if it does, 120 more goes to one chosen opposing Benched creature (no Weakness/Resistance on the Bench). Aliases TWM/194, TWM/213, PRE/27, PRE/152 checked identical."),
        reprints [("PRE", "27"), ("PRE", "152"), ("TWM", "194"), ("TWM", "213")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Water, 1, 2), 100, |b| {
            // Mode 0 declines; mode 1 (offered only while 3 Energy cards are
            // attached) pays the shuffle and earns the Bench hit.
            let decline = b.declare_label();
            let pump = b.declare_label();
            let done = b.declare_label();
            b.deal_active_damage(100)
                .choose_mode_to_when(&[
                    (None, decline),
                    (
                        Some(Condition::HostEnergyUnitsAtLeast {
                            element: None,
                            min: TORRENTIAL_PUMP_SHUFFLE,
                        }),
                        pump,
                    ),
                ])
                .bind_label(decline)
                .jump_to(done)
                .bind_label(pump)
                .shuffle_host_energy_by_units_to_deck(TORRENTIAL_PUMP_SHUFFLE)
                .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1)
                .bind_label(done);
        })?,
    ]);

    "65" basic("Zapdos", Lightning, 120)
        .cats(&[CoinFlipChance, ApplySpecialCondition, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning, 120 HP, weak Lightning, resists Fighting (-30), retreat 2. Distinct from 30C/55. One Lightning flips a coin and Paralyzes the opposing Active on heads. Two Lightning plus Colorless deal 190 and discard every Energy attached to this creature.")
    => creature(Lightning, 2).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 190, |b| {
            b.deal_active_damage(190)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "67" stage1("Luxio", Lightning, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Lightning evolving from Shinx, 90 HP, weak Fighting, retreat 1. Two Lightning deal 60 and stop the defending Active from retreating during the opponent's next turn.")
    => creature(Fighting, 1).evolves("Shinx").attacks(vec![attack(
        EnergyCost::single(Lightning, 2, 0),
        60,
        |b| {
            b.deal_active_damage(60)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        },
    )?]);

    "68" stage2("Luxray ex", Lightning, 310).ex()
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard, EnergyRemoval])
        .verified("Stage 2 Lightning ex (2 Prizes) evolving from Luxio, 310 HP, weak Fighting, retreat 1. Two Colorless deal 120, reveal the opposing hand, and discard one card chosen by the attacker (skipped if hand is empty). Two Lightning deal 250 and discard every Energy attached to this creature. Equivalent printing: https://limitlesstcg.com/cards/TWM/195."),
        reprints [("TWM", "195")]
    => creature(Fighting, 1).evolves("Luxio").attacks(vec![
        attack(cost_c(2), 120, |b| {
            b.deal_active_damage(120).with_revealed_opp_hand(|b| {
                b.pick_from_zone(
                    Opponent,
                    PickZone::Hand,
                    CardFilter::Any,
                    1,
                    1,
                    false,
                    PickDest::ZoneOwnerDiscard,
                    true,
                );
            });
        })?,
        attack(EnergyCost::single(Lightning, 2, 0), 250, |b| {
            b.deal_active_damage(250)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "69" basic("Emolga", Lightning, 60).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, free retreat. Distinct from CRI/30. One Colorless deals 10 to the opposing Active and 10 to every Benched creature on both boards (no Weakness/Resistance on Bench; Bench shields apply).")
    => creature(Fighting, 0).attacks(vec![attack(cost_c(1), 10, |b| {
        b.deal_active_damage(10)
            .targeted_hits(TargetedHits {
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
            })
            .targeted_hits(TargetedHits {
                seat: Actor,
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
    })?]);

    "70" basic("Helioptile", Lightning, 60).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. Distinct from ASC/63. One Colorless draws 1 card. One Lightning deals a flat 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?,
    ]);

    "71" stage1("Heliolisk", Lightning, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Helioptile, 100 HP, weak Fighting, retreat 1. One Lightning deals 70 to the opposing Active and 20 recoil damage to this creature. Equivalent printing: https://limitlesstcg.com/cards/TWM/177."),
        reprints [("TWM", "177")]
    => creature(Fighting, 1)
        .evolves("Helioptile")
        .attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 70, |b| {
            b.deal_active_damage(70).self_attack_damage(20);
        })?]);

    "73" basic("Tadbulb", Lightning, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 50 HP, weak Fighting, retreat 1. One Colorless deals 10. Lightning plus Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 20)?,
    ]);

    "74" stage1("Bellibolt", Lightning, 140)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Lightning evolving from Tadbulb, 140 HP, weak Fighting, retreat 3. Lightning plus Colorless deals 50 and flips a coin to Paralyze the opposing Active on heads. Two Lightning plus Colorless deal 130.")
    => creature(Fighting, 3).evolves("Tadbulb").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 50, |b| {
            b.deal_active_damage(50).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 1), 130)?,
    ]);

    "75" basic("Wattrel", Lightning, 60)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Lightning, 60 HP, weak Lightning, resists Fighting (-30), retreat 1. Distinct from DLR/40. One Lightning deals 10 and flips a coin to Paralyze the opposing Active on heads. Equivalent printing: https://limitlesstcg.com/cards/TWM/178."),
        reprints [("TWM", "178")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        },
    )?]);

    "77" basic("Iron Thorns ex", Lightning, 230).ex().traits(TRAIT_FUTURE)
        .cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TWM/77; official-rulebook-2026-02", "Basic Lightning ex 230 HP (2 prizes, Future trait); while Active, non-Future Rule Box creatures on both boards have no Abilities; [L][C][C] 140 + move 1 Energy from this attacker to 1 friendly Bench slot; weak Fighting, retreat 4"),
        reprints [("PRE", "32"), ("TWM", "196")]
    => creature(Fighting, 4)
        .passive(PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::RuleBoxWithoutTrait(TRAIT_FUTURE),
            opp_active_only: false,
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 1, 2),
            140,
            |b| {
                b.deal_active_damage(140).move_host_energy_to_bench(false);
            },
        )?]);

    "80" basic("Abra", Psychic, 40).cats(&[SelfBounceOrShuffle, ActiveAttackDamage])
        .verified("Its controller may use the ability from the Active Spot during their turn to shuffle the creature and its attachments into their deck. Its attack deals 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .bounce_or_shuffle_host(true)
                .shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(cost_p(), 10)?]);

    "81" stage1("Kadabra", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic evolving from Abra, 80 HP, weak Darkness, resists Fighting (-30), retreat 1. Distinct from MEG/55. One Psychic deals 10 plus 30 per Energy unit attached to the opposing Active.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Abra")
        .attacks(vec![attack(cost_p(), 10, |b| {
            b.deal_scaled_damage(10, 30, DamageScale::OppActiveAttachedEnergy, false);
        })?]);

    "82" stage2("Alakazam", Psychic, 140)
        .cats(&[ApplySpecialCondition, MoveDamageCounters, ActiveAttackDamage])
        .verified("The first attack Confuses the opposing Active and permits optional redistribution of opposing damage counters. The second deals 10 plus 50 per Energy unit on the opposing Active.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Kadabra")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.apply_condition(Opponent, COND_CONFUSED)
                    .move_opp_damage_counters(u8::MAX)
                    // An expanded Bench can hold more than one byte's worth of counters.
                    .when(Condition::LastCountAtLeast(u8::MAX), |b| {
                        b.move_opp_damage_counters(u8::MAX);
                    });
            })?,
            attack(cost_p(), 10, |b| {
                b.deal_scaled_damage(10, 50, DamageScale::OppActiveAttachedEnergy, false);
            })?,
        ]);

    "83" basic("Girafarig", Psychic, 100).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Psychic, 100 HP, weak Darkness, resists Fighting (-30), retreat 1. One Colorless deals 30 to the opposing Active and 10 to one chosen friendly Benched creature (no Weakness/Resistance on Bench; Bench shields apply; skipped with an empty Bench).")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(
        cost_c(1),
        30,
        |b| {
            b.deal_active_damage(30).targeted_hits(TargetedHits {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                picks: 1,
                distinct: true,
                all_matching: false,
                per_slot_coin: false,
                base: 10,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        },
    )?]);

    "84" stage1("Farigiraf", Psychic, 140)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic evolving from Girafarig, 140 HP, weak Darkness, resists Fighting (-30), retreat 2. Two Colorless deal 40 per friendly Stage 1 creature in play (including itself). Psychic plus two Colorless deal 80 and Confuse the opposing Active.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Girafarig")
        .attacks(vec![
            attack(cost_c(2), 0, |b| {
                b.deal_scaled_damage(0, 40, DamageScale::BoardCount(Actor, BoardFilter::Stage1), false);
            })?,
            attack(EnergyCost::single(Psychic, 1, 2), 80, |b| {
                b.deal_active_damage(80)
                    .apply_condition(Opponent, COND_CONFUSED);
            })?,
        ]);

    "85" basic("Chimecho", Psychic, 70).cats(&[ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting (-30), retreat 1. One Psychic deals 20. Two Colorless shuffle one chosen friendly Benched creature together with all attached and under cards into its owner's deck (no-op with an empty Bench). Equivalent printing: https://limitlesstcg.com/cards/TWM/179."),
        reprints [("TWM", "179")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        plain_attack(cost_p(), 20)?,
        attack(cost_c(2), 0, |b| {
            b.bounce_slots(Actor, BoardFilter::BenchOnly, 1, false, true);
        })?,
    ]);

    "86" basic("Flabébé", Psychic, 40).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 40 HP, weak Metal, retreat 1. One Colorless heals up to 30 damage from one chosen friendly creature. One Psychic deals 10.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Any)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?,
        plain_attack(cost_p(), 10)?,
    ]);

    "87" stage1("Floette", Psychic, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Flabébé, 70 HP, Metal weakness, retreat 1. One Colorless searches the deck for up to three Basic Energy cards, reveals them into hand, and shuffles (no-op on an empty deck). Psychic plus Colorless deals 40.")
    => creature(Metal, 1).evolves("Flabébé").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergy,
                    0,
                    3,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 40)?,
    ]);

    "88" stage2("Florges", Psychic, 140)
        .cats(&[CoinFlipChance, SwitchActive, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 2 Psychic from Floette, 140 HP, Metal weakness, retreat 2. Once per turn per copy (requires an opposing Benched creature), flip a coin; heads forces a chosen opposing Benched creature to Active and Confuses the new Active. Psychic plus Colorless deals 120.")
    => creature(Metal, 2)
        .evolves("Floette")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .on_heads(|b| {
                    b.switch_active(Opponent)
                        .apply_condition(Opponent, COND_CONFUSED);
                });
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 1), 120)?]);

    "89" basic("Swirlix", Psychic, 50).traits(TRAIT_FESTIVAL)
        .cats(&[ContinuousStatModifier, PlaceDamageCounters])
        .verified("Basic Psychic, 50 HP, Metal weakness, retreat 1. Distinct from ASC 93. Festival Lead lets it attack twice while Festival Grounds is in play, including after a knockout and promotion. One Psychic places two damage counters on one chosen opposing creature.")
    => creature(Metal, 1)
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.place_counters_on_chosen_opp_slot(2);
        })?]);

    "90" stage1("Slurpuff", Psychic, 120)
        .cats(&[CoinFlipChance, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Swirlix, 120 HP, Metal weakness, retreat 2. Distinct from ASC 94. Psychic plus Colorless flips two coins, dealing 90 damage per heads in one hit (180/90), or Confusing the opposing Active with no damage hit on two tails.")
    => creature(Metal, 2)
        .evolves("Swirlix")
        .attacks(vec![attack(
            EnergyCost::single(Psychic, 1, 1),
            0,
            twm_90_slurp_slurp,
        )?]);

    "93" basic("Enamorus", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("The first attack deals 30. The second deals 200 if a type is present on both boards, including either Bench, and 80 otherwise."),
        reprints [("TWM", "180")]
    => creature(Metal, 1).attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Psychic, 1, 2), 80, shared_type_attack)?,
    ]);

    "95" basic("Munkidori", Psychic, 110)
        .cats(&[MoveDamageCounters, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Once per turn with Darkness attached, transfer one to three counters from one friendly creature to one opposing creature. The attack deals 60 and causes Confusion."),
        reprints [("ASC", "99"), ("PRE", "44"), ("SFA", "72")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostHasEnergy(Darkness),
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                },
            ])
            .move_damage_counters(3);
        })?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_condition(Opponent, COND_CONFUSED);
        })?]);

    "97" basic("Sandshrew", Fighting, 60)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 60 HP, Grass weakness, retreat 1. Distinct from DLR 49. One Colorless deals 10. Fighting plus Colorless flips two coins and deals 20 per heads as one hit (no damage call on two tails).")
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(
            EnergyCost::single(Fighting, 1, 1),
            0,
            |b| {
                damage_per_heads(b, 2, 20);
            },
        )?,
    ]);

    "98" stage1("Sandslash", Fighting, 120)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fighting from Sandshrew, 120 HP, Grass weakness, retreat 1. Distinct from DLR 50. One Colorless deals 30. Fighting plus Colorless deals 120 to the opposing Active and 10 attack damage to each friendly Benched creature (no Weakness/Resistance on Bench).")
    => creature(Grass, 1).evolves("Sandshrew").attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Fighting, 1, 1), 120, |b| {
            b.deal_active_damage(120).targeted_hits(TargetedHits {
                seat: Actor,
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

    "99" basic("Hisuian Growlithe", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, Grass weakness, retreat 2. Zero Energy discards the Stadium in play if any. Fighting plus Colorless deals 40 to the opposing Active and 10 recoil attack damage to itself. Equivalent printing: https://limitlesstcg.com/cards/TWM/181."),
        reprints [("TWM", "181")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::FREE, 0, |b| {
            b.discard_stadium();
        })?,
        attack(EnergyCost::single(Fighting, 1, 1), 40, |b| {
            b.deal_active_damage(40).self_attack_damage(10);
        })?,
    ]);

    "100" stage1("Hisuian Arcanine", Fighting, 130)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Fighting from Hisuian Growlithe, 130 HP, Grass weakness, retreat 2. Zero Energy deals 30, or 120 when any friendly Benched creature has damage counters. Two Fighting plus Colorless deal 90 and Burn the opposing Active.")
    => CardDraft {
        with_predicates: Some(twm_100_hisuian_arcanine_attacks),
        ..creature(Grass, 2).evolves("Hisuian Growlithe")
    };

    "101" basic("Nosepass", Fighting, 80)
        .cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Basic Fighting, 80 HP, Grass weakness, retreat 3. Distinct from POR 37. Three Colorless deal 60, then flip a coin; tails prevents this creature from attacking during its owner's next turn.")
    => creature(Grass, 3).attacks(vec![attack(cost_c(3), 60, |b| {
        b.deal_active_damage(60).on_tails(|b| {
            b.apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        });
    })?]);

    "102" stage1("Probopass", Fighting, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Nosepass, 140 HP, Grass weakness, retreat 3. Distinct from POR 38. Three Colorless deal 80, or 160 if the opposing Active has a Tool attached. Fighting plus three Colorless deal 120. Equivalent printing: https://limitlesstcg.com/cards/TWM/182."),
        reprints [("TWM", "182")]
    => creature(Grass, 3).evolves("Nosepass").attacks(vec![
        attack(cost_c(3), 80, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::HasTool,
                },
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 3), 120)?,
    ]);

    "103" basic("Timburr", Fighting, 80).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, Psychic weakness, retreat 2. One Fighting flips a coin and deals 40 only on heads (tails does nothing). Equivalent printing: https://limitlesstcg.com/cards/TWM/183."),
        reprints [("TWM", "183")]
    => creature(Psychic, 2).attacks(vec![attack(cost_f(1), 40, |b| {
        flip_damage(b, 40, 0);
    })?]);

    "104" stage1("Gurdurr", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Timburr, 100 HP, Psychic weakness, retreat 2. One Fighting deals 20. Fighting plus two Colorless optionally deal 80 with 30 self-recoil damage, or 50 with no recoil.")
    => creature(Psychic, 2).evolves("Timburr").attacks(vec![
        plain_attack(cost_f(1), 20)?,
        attack(EnergyCost::single(Fighting, 1, 2), 50, twm_104_superpower)?,
    ]);

    "106" stage2("Greninja ex", Fighting, 310).ex().tera()
        .cats(&[ActiveAttackDamage, DeckSearchAndShuffle, EnergyRemoval, BenchSnipeDamage, PreventBenchAttackDamage])
        .verified("After 170 damage, the attacker may privately fetch one card and shuffle. The other attack hits two distinct opposing targets for 120 apiece (one if alone) before discarding two attached Energy units."),
        reprints [("TWM", "198"), ("TWM", "214")]
    => creature(Psychic, 1).evolves("Frogadier").attacks(vec![
        attack(water, 170, |b| {
            b.deal_active_damage(170);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                let skip = b.declare_label();
                let search = b.declare_label();
                b.choose_mode_to(&[skip, search]).bind_label(search);
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::Any,
                    1,
                    1,
                    PickDest::ActorHand,
                    false,
                );
                b.shuffle_deck(Actor).bind_label(skip);
            });
        })?,
        attack(EnergyCost::single(Water, 1, 2), 0, |b| {
            // Attached Energy modifiers still apply during damage calculation.
            // https://www.pokemon-card.com/rules/faq/search.php?freeword=ぶんしんれんだ&regulation_faq_main_item1=all
            b.bench_snipe_filtered(120, BoardFilter::Any, false, 2)
                .discard_host_energy_by_units(2);
        })?,
    ]);

    "107" basic("Hawlucha", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Psychic weakness, retreat 1. Distinct from POR 46. Two Fighting deal 50, or 140 when the attacker's owner has more Prize cards remaining than the opponent.")
    => creature(Psychic, 1).attacks(vec![attack(cost_f(2), 50, |b| {
        b.if_else(
            Condition::MorePrizesThanOpp,
            |b| {
                b.deal_active_damage(140);
            },
            |b| {
                b.deal_active_damage(50);
            },
        );
    })?]);

    "108" basic("Glimmet", Fighting, 60).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fighting, 60 HP, Grass weakness, retreat 1. One Fighting deals 30 and discards one Energy unit from the attacker.")
    => creature(Grass, 1).attacks(vec![energy_discard_attack(cost_f(1), 30, 1, None)?]);

    "109" stage1("Glimmora", Fighting, 130)
        .cats(&[CoinFlipChance, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Glimmet, 130 HP, Grass weakness, retreat 3. One Colorless flips a coin; heads Paralyzes and Poisons the opposing Active. One Fighting deals 30, or 130 if the opposing Active is Poisoned.")
    => CardDraft {
        with_predicates: Some(twm_109_glimmora_attacks),
        ..creature(Grass, 3).evolves("Glimmet")
    };

    "110" basic("Ting-Lu", Fighting, 140).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Fighting, 140 HP, Grass weakness, retreat 3. One Fighting deals 30 to the opposing Active; when a Stadium is in play, it also deals 30 attack damage to every opposing Benched creature (no Weakness/Resistance on Bench) and discards that Stadium. Two Fighting plus Colorless deal 110.")
    => creature(Grass, 3).attacks(vec![
        attack(cost_f(1), 30, |b| {
            b.deal_active_damage(30)
                .when(Condition::StadiumInPlay, |b| {
                    b.targeted_hits(TargetedHits {
                        seat: Opponent,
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
                    })
                    .discard_stadium();
                });
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 1), 110)?,
    ]);

    "111" basic("Okidogi", Fighting, 130).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Two Fighting units pay for a 70-damage attack. Providing Darkness on this host raises its HP ceiling by 100 and adds 100 to its attacks against the opposing Active before type modifiers."),
        reprints [("PRE", "57"), ("SFA", "74")]
    => {
        let dark = Condition::HostHasEnergy(Darkness);
        CardDraft {
            weakness: Some(Psychic),
            retreat: 2,
            attacks: vec![plain_attack(EnergyCost::single(Fighting, 2, 0), 70)?],
            ..Default::default()
        }
        .gated_passive(Some(dark), PassiveEffect::MaxHpBonus { amount: 100 })
        .passive2(
            Some(dark),
            PassiveEffect::HostDamageBoostVsFilter {
                defender: BoardFilter::ActiveOnly,
                require_non_rule_box: false,
                amount: 100,
            },
        )
    };

    "112" basic("Cornerstone Mask Ogerpon ex", Fighting, 210).ex().tera()
        .cats(&[ActiveAttackDamage, PreventBenchAttackDamage, ContinuousStatModifier])
        .verified("Opposing attackers with an Ability deal no damage to this host. Its 140 damage bypasses W/R and defensive effects."),
        reprints [("PRE", "58"), ("TWM", "199"), ("TWM", "215")]
    => creature(Grass, 1)
        .passive(PassiveEffect::PreventDamageFromOppWithAbility)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 1, 2),
            140,
            |b| {
                b.deal_raw_active_damage(140, true);
            },
        )?]);

    "113" basic("Poochyena", Darkness, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 1. Distinct from ASC 128. One Darkness flips coins until tails and deals 10 per heads. Darkness plus Colorless deals 20.")
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(0, 10, DamageScale::LastCount, false);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "114" stage1("Mightyena", Darkness, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness from Poochyena, 120 HP, weak Grass, retreat 1. One Darkness deals 30, or 120 if another Mightyena is on the owner's Bench. Darkness plus Colorless deals 60 and prevents the defending Active from retreating during the opponent's next turn.")
    => creature(Grass, 1).evolves("Poochyena").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
            b.if_else(
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchHasSpecies(registry_species("Mightyena")),
                },
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        attack(EnergyCost::single(Darkness, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "115" basic("Venipede", Darkness, 80).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Darkness, 80 HP, weak Fighting, retreat 3. One Darkness Poisons the opposing Active. Darkness plus two Colorless deal 40.")
    => creature(Fighting, 3).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 40)?,
    ]);

    "116" stage1("Whirlipede", Darkness, 100).cats(&[ApplySpecialCondition, PlayRestrictionLock, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Venipede, 100 HP, weak Fighting, retreat 3. One Darkness Poisons the opposing Active and prevents it from retreating during the opponent's next turn. Darkness plus two Colorless deal 60.")
    => creature(Fighting, 3).evolves("Venipede").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 60)?,
    ]);

    "118" basic("Brute Bonnet", Darkness, 120).traits(TRAIT_ANCIENT)
        .cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("The first attack inflicts Poison. The second starts at 50 and gains another 50 per existing counter on the defender.")
    => creature(Grass, 3).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED);
        })?,
        attack(EnergyCost::single(Darkness, 3, 0), 50, |b| {
            b.deal_scaled_damage(50, 50, DamageScale::OppActiveDamageCounters, false);
        })?,
    ]);

    "119" basic("Skarmory", Metal, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 120 HP, weak Lightning, resist Fighting, retreat 2. One Metal deals 30. Three Colorless deal 90 and remove the current Stadium.")
    => creature(Lightning, 2).resist(Fighting).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
        attack(cost_c(3), 90, |b| {
            b.deal_active_damage(90).discard_stadium();
        })?,
    ]);

    "120" basic("Aron", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, weak Fire, resist Grass, retreat 2. One Metal deals 20 and 10 recoil damage to this creature.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 20, |b| {
            b.deal_active_damage(20).self_attack_damage(10);
        })?,
    ]);

    "121" stage1("Lairon", Metal, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Aron, 110 HP, weak Fire, resist Grass, retreat 3. One Metal deals 40 and 20 recoil damage to this creature. Metal plus two Colorless deal 60. Equivalent printing: https://limitlesstcg.com/cards/TWM/184."),
        reprints [("TWM", "184")]
    => creature(Fire, 3).resist(Grass).evolves("Aron").attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 40, |b| {
            b.deal_active_damage(40).self_attack_damage(20);
        })?,
        plain_attack(EnergyCost::single(Metal, 1, 2), 60)?,
    ]);

    "122" stage2("Aggron", Metal, 180).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 2 Metal from Lairon, 180 HP, weak Fire, resist Grass, retreat 3. One Metal deals 50 for each friendly creature that has any damage counters. Metal plus two Colorless deal 120 and reduce attack damage taken by this creature by 50 (after Weakness and Resistance) during the opponent's next turn.")
    => creature(Fire, 3).resist(Grass).evolves("Lairon").attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::BoardCount(Actor, BoardFilter::Damaged), false);
        })?,
        attack(EnergyCost::single(Metal, 1, 2), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(50), DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "123" basic("Heatran", Metal, 140)
        .cats(&[ActiveAttackDamage, EnergyRemoval, ReactiveTrigger, ApplySpecialCondition])
        .verified("An opposing attack that damages an Active Heatran burns its attacker, including on a knockout. Steel Burst consumes every attached card providing Metal and scores 50 per card.")
    => creature(Fire, 4)
        .resist(Grass)
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::HostEnergyCardsProviding(Metal), false)
                .move_host_energy(0, u8::MAX, CardFilter::EnergyProviding(Metal), false, false);
        })?]);

    "124" basic("Varoom", Metal, 70).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, weak Fire, resist Grass, retreat 2. One Colorless attaches one Basic Metal Energy card from the owner's discard pile to this creature (mandatory when present, no-op otherwise). Metal plus two Colorless deal 50.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(cost_c(1), 0, |b| {
            let metal = CardFilter::BasicEnergyOfElement(Metal);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: metal,
                    min: 1,
                },
                |b| {
                    pick(b, PickZone::Discard, metal, 1, 1, PickDest::AttachToHost, false);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Metal, 1, 2), 50)?,
    ]);

    "125" stage1("Revavroom", Metal, 140).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Metal from Varoom, 140 HP, weak Fire, resist Grass, retreat 2. One Colorless deals 30, or 120 if any friendly creature was Knocked Out by attack damage during the opponent's last turn. Metal plus two Colorless flips coins until tails and deals 100 per heads.")
    => creature(Fire, 2).resist(Grass).evolves("Varoom").attacks(vec![
        attack(cost_c(1), 30, |b| {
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
        attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(0, 100, DamageScale::LastCount, false);
        })?,
    ]);

    "126" basic("Applin", Dragon, 40).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Dragon, 40 HP, no Weakness, retreat 1. One Colorless fetches any one creature from the deck, shown to the opponent, then the deck is randomized; Grass plus Fire pays for a plain 30."),
        reprints [("TWM", "185")]
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 0, |b| {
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
        })?,
        plain_attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 30)?,
    ]);

    "127" stage1("Dipplin", Dragon, 80).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Dragon from Applin, 80 HP, no weakness or resistance, retreat 2. Distinct from TWM/18. Grass plus Fire switches a chosen opposing Benched creature to Active and deals 70 damage to the new Active (no-op if the opponent has no Bench).")
    => no_weakness(2).evolves("Applin").attacks(vec![
        attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 0, |b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent).deal_active_damage(70);
            });
        })?,
    ]);

    "128" basic("Dreepy", Dragon, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness, retreat 1. One Psychic pays for a plain 10; Fire plus Psychic pays for a plain 40."),
        reprints [("ASC", "158"), ("ASC", "247"), ("PRE", "71")]
    => no_weakness(1).attacks(vec![
        plain_attack(cost_p(), 10)?,
        plain_attack(cost_rp(), 40)?,
    ]);

    "129" stage1("Drakloak", Dragon, 90).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Once per turn, inspect the first two cards privately, keep one and move the other to the bottom. Fire and Psychic pay for 70 damage."),
        reprints [("ASC", "159"), ("ASC", "248"), ("PRE", "72")]
    => no_weakness(1)
        .evolves("Dreepy")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_split(2);
        })?)
        .attacks(vec![plain_attack(cost_rp(), 70)?]);

    "130" stage2("Dragapult ex", Dragon, 320).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, PlaceDamageCounters])
        .verified("Tera shields this creature from attack damage on the Bench. The first attack hits for 70. The second deals 200 to the Active and allocates six counters across the opposing Bench."),
        reprints [("ASC", "160"), ("PRE", "73"), ("PRE", "165"), ("TWM", "200")]
    => no_weakness(1).evolves("Drakloak").attacks(vec![
        plain_attack(cost_c(1), 70)?,
        attack(cost_rp(), 200, |b| {
            b.deal_active_damage(200).distribute_bench_counters(6);
        })?,
    ]);

    "131" basic("Tatsugiri", Dragon, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Only while Active, privately inspect up to the first six cards, show at most one Supporter taken into hand, and shuffle the rest into the deck. The attack hits for 50. Equivalent printings: https://limitlesstcg.com/cards/TWM/186 and https://limitlesstcg.com/cards/SVP/118."),
        reprints [("SVP", "118"), ("TWM", "186")]
    => no_weakness(1)
        .ability(ability(None, false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                .top_deck_pick_revealed(
                    6,
                    0,
                    1,
                    CardFilter::Supporter,
                    TopDeckRest::ShuffleIntoDeck,
                );
        })?)
        .attacks(vec![plain_attack(
            EnergyCost::dual(Fire, 1, Water, 1, 0),
            50,
        )?]);

    "133" basic("Chansey", Colorless, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Colorless, 120 HP, weak Fighting, retreat 2. One Colorless may attach a Basic Energy card from the owner's hand to one of their creatures (private hand search, may choose none). Three Colorless deal 80 and prevent this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/TWM/187."),
        reprints [("TWM", "187")]
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HandNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::BasicEnergy,
                    0,
                    1,
                    PickDest::AttachToChosenActorSlots,
                    false,
                );
            });
        })?,
        attack(cost_c(3), 80, |b| {
            b.deal_active_damage(80)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "134" stage1("Blissey ex", Colorless, 300).ex().cats(&[ActiveAttackDamage, DrawCards])
        .verified("Stage 1 Colorless ex from Chansey (2 Prizes), 300 HP, weak Fighting, retreat 4. Once-per-turn Ability per copy moves one Basic Energy from one friendly creature to another friendly creature. Three Colorless deal 180 and optionally draw until the owner holds 6 cards in hand. Equivalent printing: https://limitlesstcg.com/cards/TWM/201."),
        reprints [("TWM", "201")]
    => creature(Fighting, 4)
        .evolves("Chansey")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::CanMoveEnergy {
                src: BoardFilter::Any,
                dst: BoardFilter::Any,
                energy: CardFilter::BasicEnergy,
            })
            .move_attached_energy(true);
        })?)
        .attacks(vec![attack(cost_c(3), 180, |b| {
            b.deal_active_damage(180);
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
        })?]);

    "135" basic("Eevee", Colorless, 50).cats(&[DeckSearchAndShuffle, CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, weak Fighting, retreat 1. One Colorless searches the deck for an evolution of this creature, evolves it immediately ignoring turn timing, and shuffles. Three Colorless flip a coin for 40 on heads or 20 on tails. Equivalent printing: https://limitlesstcg.com/cards/TWM/188."),
        reprints [("TWM", "188")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.search_and_evolve_host_from_deck();
        })?,
        attack(cost_c(3), 20, |b| {
            flip_damage(b, 40, 20);
        })?,
    ]);

    "136" basic("Snorlax", Colorless, 160).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 160 HP, weak Fighting, retreat 4. One Colorless may attach any Energy card from the owner's hand to this creature; only if attached, heal 60 damage from this creature. Five Colorless deal 160.")
    => creature(Fighting, 4).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HandNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::AnyEnergy,
                    0,
                    1,
                    PickDest::AttachToHost,
                    false,
                );
                b.when(Condition::LastCountPositive, |b| {
                    b.heal_active(60);
                });
            });
        })?,
        plain_attack(cost_c(5), 160)?,
    ]);

    "137" basic("Aipom", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless deals 10. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "139" basic("Ducklett", Colorless, 60).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Lightning, resist Fighting, retreat 1. One Colorless draws 2 cards. Two Colorless deal 20.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "140" stage1("Swanna", Colorless, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Ducklett, 110 HP, weak Lightning, resist Fighting, retreat 1. One Colorless deals 20, or 110 against an opposing Active ex (or V; none registered in Standard pool). Two Colorless deal 70.")
    => creature(Lightning, 1).resist(Fighting).evolves("Ducklett").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(110);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        plain_attack(cost_c(2), 70)?,
    ]);

    "141" basic("Bloodmoon Ursaluna ex", Colorless, 260).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .verified_src("https://limitlesstcg.com/cards/TWM/141; official-rulebook-2026-02", "Basic Colorless ex 260 HP (2 prizes); passive reduces Colorless attack cost by 1 per Prize taken by opponent; [C][C][C][C][C] 240 and cannot attack on owner's next turn; weak Fighting, retreat 3"),
        reprints [("PRE", "168"), ("SVP", "177"), ("TWM", "202"), ("TWM", "216"), ("TWM", "222")]
    => creature(Fighting, 3)
        .passive(PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken)
        .attacks(vec![attack(cost_c(5), 240, |b| {
            b.deal_active_damage(240)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "142" item("Accompanying Flute").cats(&[DeckSearchAndShuffle])
        .verified("Reveal the opponent's top five cards; the user may bench any of the Basic creatures among them onto the opponent's side, and the rest are shuffled back into that deck.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Opponent),
            Condition::HasBenchSpace(Opponent),
        ])
        .reveal_top_to_bench(Opponent, 5, 5, CardFilter::BasicCreature { max_hp: None });
    })?;

    "143" item("Bug Catching Set").cats(&[DeckSearchAndShuffle])
        .verified("Inspect seven. Move zero to two revealed Grass creatures or basic Grass Energy to hand, then shuffle the remaining deck."),
        reprints [("PRE", "102")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_revealed(
                7,
                0,
                2,
                CardFilter::CreatureOrBasicEnergyOfElement(Grass),
                TopDeckRest::ShuffleIntoDeck,
            );
    })?;

    "145" supporter("Carmine").cats(&[DrawCards])
        .verified("Supporter that is legal on the very first turn of the player who starts. Its player throws away the rest of their hand, then draws five."),
        reprints [("PRE", "103"), ("TWM", "204"), ("TWM", "217")]
    => CardDraft {
        allow_turn_one_first_supporter: true,
        ..trainer(|b| {
            b.any_preconditions([
                Condition::DeckNonEmpty(RelSeat::Actor),
                Condition::HasHandDiscardable(1),
            ])
            .discard_hand_down_to(RelSeat::Actor, 0)
            .draw(RelSeat::Actor, 5);
        })?
    };

    "146" stadium("Community Center").cats(&[ContinuousStatModifier])
        .verified("Once per player's turn, after that player has played a Supporter from hand this turn, they may remove 10 damage from each of their creatures. Unusable when none of their creatures is damaged.")
    => stadium_draft(|b| {
        b.preconditions([
            Condition::SupporterPlayedThisTurn { trait_mask: 0 },
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Damaged,
            },
        ])
        .heal_board(Actor, 10);
    })?;

    "147" supporter("Cook").cats(&[ContinuousStatModifier])
        .verified("Supporter: heal 70 damage from the owner's Active creature (unplayable if the Active has no damage).")
    => trainer(|b| {
        b.precondition(Condition::ActiveMatches {
            seat: Actor,
            filter: BoardFilter::Damaged,
        })
        .heal_active(70);
    })?;

    "148" item("Enhanced Hammer").cats(&[EnergyRemoval])
        .verified_src("https://limitlesstcg.com/cards/TWM/148; official-rulebook-2026-02", "Item: one Special Energy attached to any opposing creature goes to its owner's discard; basic Energy is never a target, and it is unplayable without such a target."),
        reprints [("TWM", "224")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasAttachedEnergy { special_only: true },
        })
        .discard_opp_energy(true);
    })?;

    "149" stadium("Festival Grounds").cats(&[ContinuousStatModifier])
        .verified("An attached Energy clears existing conditions and shields its host against new ones on either side."),
        reprints [("PRE", "108")]
    => passive(PassiveEffect::ClearAndPreventConditionsWithEnergyStadium);

    "150" tool("Handheld Fan").cats(&[ReactiveTrigger])
        .draft("Active host taking attack damage redirects an attacking Energy to its owner's Bench.")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.move_opp_active_energy_to_bench();
        },
    )?);

    "151" supporter("Hassel").cats(&[DeckSearchAndShuffle])
        .verified("Gated on a friendly Knock Out during the previous opposing turn. Privately keep one to three of the first eight deck cards, then randomize the rest back in."),
        reprints [("TWM", "205")]
    => trainer(|b| {
        b.preconditions([Condition::OppKoLastTurn, Condition::DeckNonEmpty(Actor)])
            .top_deck_pick(8, 1, 3, CardFilter::Any, TopDeckRest::ShuffleIntoDeck);
    })?;

    "152" item("Hyper Aroma").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("ACE SPEC Item. Requires a non-empty deck. Search the deck for up to three Stage 1 creatures, reveal them into hand, and shuffle.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::StageCreature {
                stage: Stage::Stage1,
            },
            0,
            3,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "153" stadium("Jamming Tower").cats(&[PlayRestrictionLock])
        .draft("Suspend attached Tool effects for both players."),
        reprints [("ASC", "261"), ("DRI", "243")]
    => passive(PassiveEffect::DisableAllToolsStadium);

    "154" supporter("Kieran").cats(&[SwitchActive, ContinuousStatModifier])
        .verified("Pick one mode: swap the user's Active with a Benched creature they pick (offered only with a Bench), or for the rest of this turn the user's attacks deal 30 extra damage to an opposing Active ex or V, added before Weakness/Resistance."),
        reprints [("PRE", "113"), ("PRE", "174"), ("TWM", "206"), ("TWM", "218")]
    => trainer(|b| {
        let switch = b.declare_label();
        let boost = b.declare_label();
        b.choose_mode_to_when(&[
            (Some(Condition::HasBenchCreature(Actor)), switch),
            (None, boost),
        ])
        .bind_label(switch)
        .switch_active(Actor)
        .halt()
        .bind_label(boost)
        .add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 30);
    })?;

    "155" supporter("Lana's Aid").cats(&[DiscardRecovery])
        .verified("Supporter requiring at least one eligible card in the discard pile: recovers 1 to 3 non-Rule-Box creatures and/or Basic Energy cards from the discard pile to hand. Equivalent printings: https://limitlesstcg.com/cards/TWM/207, https://limitlesstcg.com/cards/TWM/219."),
        reprints [("TWM", "207"), ("TWM", "219")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: CardFilter::NonRuleBoxOrBasicEnergy,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            CardFilter::NonRuleBoxOrBasicEnergy,
            1,
            3,
            PickDest::ActorHand,
            true,
        );
    })?;

    "157" supporter("Lucian").cats(&[HandShuffleDraw, CoinFlipChance])
        .verified("Both hands go to the bottom of their decks in random order. If at least one card moved, each seat flips once and draws six on heads or three on tails."),
        reprints [("TWM", "208")]
    => trainer(|b| {
        let actor_moved = b.declare_label();
        let draws = b.declare_label();
        b.any_preconditions([
            Condition::HasHandDiscardable(1),
            Condition::HandNonEmpty(Opponent),
        ])
        .shuffle_hand_to_bottom_deck(Actor)
        .jump_if_to(Condition::LastCountPositive, actor_moved)
        .shuffle_hand_to_bottom_deck(Opponent)
        .jump_if_to(Condition::LastCountPositive, draws)
        .halt()
        .bind_label(actor_moved)
        .shuffle_hand_to_bottom_deck(Opponent)
        .bind_label(draws);
        for seat in [Actor, Opponent] {
            b.coin_flip(
                |b| {
                    b.draw(seat, 6);
                },
                |b| {
                    b.draw(seat, 3);
                },
            );
        }
    })?;

    "158" tool("Lucky Helmet").cats(&[ReactiveTrigger, DrawCards])
        .draft("Tool: when Active host is damaged by opp attack (even if KO'd), draw 2")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.draw(Actor, 2);
        },
    )?);

    "160" supporter("Perrin").cats(&[DeckSearchAndShuffle])
        .verified("Supporter. Requires at least one creature in hand (deck may be empty). Reveal one or two creatures from hand and put them into the deck, then search the deck for up to that many creatures, reveal them into hand, and shuffle. Identical printings: https://limitlesstcg.com/cards/TWM/209, https://limitlesstcg.com/cards/TWM/220."),
        reprints [("TWM", "209"), ("TWM", "220")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: CardFilter::AnyCreature,
            min: 1,
        });
        pick(
            b,
            PickZone::Hand,
            CardFilter::AnyCreature,
            1,
            2,
            PickDest::ActorDeck,
            true,
        );
        b.if_else(
            Condition::LastCountAtLeast(2),
            |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::AnyCreature,
                    0,
                    2,
                    PickDest::ActorHand,
                    true,
                );
            },
            |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::AnyCreature,
                    0,
                    1,
                    PickDest::ActorHand,
                    true,
                );
            },
        );
        b.shuffle_deck(Actor);
    })?;

    "162" item("Scoop Up Cyclone").ace_spec().cats(&[SelfBounceOrShuffle])
        .verified("ACE SPEC. Return one of the user's creatures, with every card attached to or under it, to the hand."),
        reprints [("PLB", "95"), ("PRE", "128")]
    => trainer(|b| {
        b.bounce_slots(Actor, BoardFilter::Any, 1, false, false);
    })?;

    "163" item("Secret Box").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/TWM/163; official-rulebook-2026-02", "ACE SPEC Item: requires discarding 3 other hand cards; search deck for up to 1 Item, 1 Tool, 1 Supporter, and 1 Stadium, reveal to hand, then shuffle")
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(3),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            3,
            3,
            PickDest::ActorDiscard,
            false,
        );
        for filter in [
            CardFilter::Item,
            CardFilter::Tool,
            CardFilter::Supporter,
            CardFilter::Stadium,
        ] {
            pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
        }
        b.shuffle_deck(Actor);
    })?;

    "165" item("Unfair Stamp").ace_spec().cats(&[HandShuffleDraw])
        .draft("ACE SPEC; gated on opp KO last turn; both shuffle hand, draw 5 / 2")
    => trainer(|b| {
        b.precondition(Condition::OppKoLastTurn)
            .shuffle_hand_into_deck(Actor)
            .shuffle_hand_into_deck(Opponent)
            .draw(Actor, 5)
            .draw(Opponent, 2);
    })?;

    "166" special_energy("Boomerang Energy").typed(Colorless).cats(&[DiscardRecovery])
        .verified("One Colorless unit. When its own host's attack effect sends it to the discard, it is reattached to that host once the attack finishes; other discards (retreat payment, opposing effects) keep it in the pile.")
    => energy(EnergyProvision::ReturnAfterHostAttackDiscard);

    "167" special_energy("Legacy Energy").typed(Colorless).ace_spec()
        .draft("One flexible unit; the first qualifying attack-damage knockout reduces the prize award.")
    => CardDraft {
        energy_provision: EnergyProvision::AnyElement(1),
        passive: PassiveEffect::ReducePrizeTakenByOneOncePerGame,
        ..CardDraft::default()
    };
}
/// Energy cards Torrential Pump shuffles back as its optional cost.
const TORRENTIAL_PUMP_SHUFFLE: u8 = 3;

/// A lock placed on the opposing Active lasts through the opponent's next turn only.
const DURING_OPP_NEXT_TURN: u8 = 2;

fn counters(picks: u8, base: u16, per_unit: u16, scale: DamageScale) -> TargetedHits {
    TargetedHits {
        seat: Opponent,
        filter: BoardFilter::Any,
        picks,
        distinct: false,
        all_matching: false,
        per_slot_coin: false,
        base,
        per_unit,
        scale,
        kind: HitKind::Counters,
    }
}

fn shared_type_attack(b: &mut ProgramBuilder) {
    use Element::{
        Colorless, Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
    };

    let bonus = b.declare_label();
    let end = b.declare_label();
    for element in [
        Colorless, Grass, Fire, Water, Lightning, Psychic, Fighting, Darkness, Metal, Dragon,
    ] {
        let filter = BoardFilter::HasElement(element);
        b.when(
            Condition::HasBoardMatching {
                seat: Actor,
                filter,
            },
            |b| {
                b.jump_if_to(
                    Condition::HasBoardMatching {
                        seat: Opponent,
                        filter,
                    },
                    bonus,
                );
            },
        );
    }
    b.deal_active_damage(80)
        .jump_to(end)
        .bind_label(bonus)
        .deal_active_damage(200)
        .bind_label(end);
}


/// Tangrowth (TWM 2) Loom Over: 150 minus 10 per damage counter on this attacker, floored at 0.
/// Exact for every counter count >= 0 because 15+ counters clamp to 0 (and `deal_active_damage(0)`
/// is skipped, matching the official step-A zero-damage stop rule).
fn twm_2_loom_over(b: &mut ProgramBuilder) {
    let done = b.declare_label();
    let dmg_labels: Vec<_> = (0..=15).map(|_| b.declare_label()).collect();
    for counters in (1u8..=15).rev() {
        b.jump_if_to(
            Condition::HostDamageCountersAtLeast(counters),
            dmg_labels[usize::from(counters)],
        );
    }
    b.deal_active_damage(150).jump_to(done);
    for counters in 1u8..=14 {
        b.bind_label(dmg_labels[usize::from(counters)]);
        b.deal_active_damage(150u16 - u16::from(counters) * 10)
            .jump_to(done);
    }
    b.bind_label(dmg_labels[15]);
    b.bind_label(done);
}

fn twm_90_slurp_slurp(b: &mut ProgramBuilder) {
    b.coin_flip(
        |b| {
            flip_damage(b, 180, 90);
        },
        |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(90);
                },
                |b| {
                    b.apply_condition(Opponent, COND_CONFUSED);
                },
            );
        },
    );
}

fn twm_100_hisuian_arcanine_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = slot_pred(
        preds,
        SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::FREE, 30, |b| {
            b.if_else(
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: damaged_bench,
                },
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        attack(EnergyCost::single(Element::Fighting, 2, 1), 90, |b| {
            b.deal_active_damage(90)
                .apply_condition(Opponent, COND_BURNED);
        })?,
    ];
    Ok(draft)
}

fn twm_104_superpower(b: &mut ProgramBuilder) {
    let base = b.declare_label();
    let boost = b.declare_label();
    let done = b.declare_label();
    b.choose_mode_to(&[base, boost])
        .bind_label(base)
        .deal_active_damage(50)
        .jump_to(done)
        .bind_label(boost)
        .deal_active_damage(80)
        .self_attack_damage(30)
        .bind_label(done);
}

fn twm_109_glimmora_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let unpoisoned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_POISONED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED | COND_POISONED);
            });
        })?,
        attack(cost_f(1), 30, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: unpoisoned,
                },
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(130);
                },
            );
        })?,
    ];
    Ok(draft)
}
