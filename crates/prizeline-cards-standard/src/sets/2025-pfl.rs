//! `PFL`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, prog, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder};

define_set! {
    "PFL";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
        let fire = EnergyCost::single(Fire, 1, 0);
        let fire_mega = BoardFilter::HasTraitAndElement(TRAIT_MEGA, Fire);
        let one_dark = EnergyCost::single(Darkness, 1, 0);
        let dark2 = EnergyCost::single(Darkness, 2, 0);
    }

    "1" basic("Oddish", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass creature (50 HP, Fire weakness, Retreat 1). One Grass pays for 20 damage to the defending Active.")
    => creature(Fire, 1)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "2" stage1("Gloom", Grass, 70).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 evolving from Oddish (70 HP, Fire weakness, Retreat 1). One Grass deals 20 to the opposing Active with standard type modifiers plus 20 damage to every Benched creature on both sides (Weakness and Resistance never apply on the Bench).")
    => creature(Fire, 1)
        .evolves("Oddish")
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 20, |b| {
            b.deal_active_damage(20)
                .targeted_hits(TargetedHits {
                    seat: Opponent,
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
                })
                .targeted_hits(TargetedHits {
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
        })?]);

    "5" basic("Lotad", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass creature (70 HP, Fire weakness, Retreat 1). One Grass and one Colorless deal 30 damage.")
    => creature(Fire, 1)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 30)?]);

    "6" stage1("Lombre", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 evolving from Lotad (90 HP, Fire weakness, Retreat 1). One Grass and one Colorless deal 30 damage to the defending Active and heal 30 damage from the attacker.")
    => creature(Fire, 1)
        .evolves("Lotad")
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?]);

    "7" stage2("Ludicolo", Grass, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 2 evolving from Lombre (160 HP, Fire weakness, Retreat 2). Once-per-turn per-copy Ability: while its owner has a Grass Mega Evolution ex in play, heal 60 damage from one of the owner's damaged creatures. One Grass and one Colorless hit for 120. Reprint PFL/95 shares this text."),
        reprints [("PFL", "95")]
    => creature(Fire, 2)
        .evolves("Lombre")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasTraitAndElement(TRAIT_MEGA, Grass),
                },
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                },
            ]);
            b.choose_board_slot(Actor, BoardFilter::Damaged)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(60));
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 120)?]);

    "8" basic("Genesect", Grass, 120).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Grass creature (120 HP, Fire weakness, Retreat 2). One Grass deals 20 damage per Grass Energy unit attached to the attacker to one opposing creature (no Weakness or Resistance on the Bench). Two Grass and one Colorless hit the defending Active for 110.")
    => creature(Fire, 2)
        .attacks(vec![
            attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
                b.targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    picks: 1,
                    distinct: true,
                    all_matching: false,
                    per_slot_coin: false,
                    base: 0,
                    per_unit: 20,
                    scale: DamageScale::HostEnergyOfElement(Some(Grass)),
                    kind: HitKind::Damage {
                        apply_wr: true,
                        ignore_effects: false,
                    },
                });
            })?,
            plain_attack(EnergyCost::single(Grass, 2, 1), 110)?,
        ]);

    "9" basic("Nymble", Grass, 50).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass creature (50 HP, Fire weakness, Retreat 1). One Grass flips three coins and deals 10 damage per heads as a single attack hit (no damage on zero heads). Reprint PFL/96 shares this text."),
        reprints [("PFL", "96")]
    => creature(Fire, 1)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            pfl_9_flail_around(b, 3, 0);
        })?]);

    "10" stage1("Lokix", Grass, 120).cats(&[ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Stage 1 evolving from Nymble (120 HP, Fire weakness, Retreat 1). One Grass hits for 30. Three Colorless hit for 150, then shuffle the attacker and all attached cards into its owner's deck.")
    => creature(Fire, 1)
        .evolves("Nymble")
        .attacks(vec![
            plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
            attack(cost_c(3), 150, |b| {
                b.deal_active_damage(150)
                    .bounce_or_shuffle_host(true)
                    .shuffle_deck(Actor);
            })?,
        ]);

    "11" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Retreats for free while no Energy is attached; one Fire pays for a 20-damage hit.")
    => creature(Element::Water, 2)
        .passive(PassiveEffect::ZeroRetreatIfNoEnergy)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?]);

    "12" stage1("Charmeleon", Fire, 110).cats(&[ActiveAttackDamage])
        .verified("The evolution of Charmander needs one Fire for its 40-damage attack."),
        reprints [("MEP", "79")]
    => creature(Element::Water, 2)
        .evolves("Charmander")
        .attacks(vec![plain_attack(fire, 40)?]);

    "13" stage2("Mega Charizard X ex", Fire, 360).mega_ex()
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Mega Evolution ex (three Prizes). Two Fire: the attacker may throw away any number of Fire-providing Energy cards from anywhere on its own board, scoring 90 per card thrown away."),
        reprints [("PFL", "109"), ("PFL", "125"), ("PFL", "130"), ("MEP", "23"), ("MEP", "29")]
    => creature(Element::Water, 2)
        .evolves("Charmeleon")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 0), 0, |b| {
            b.discard_own_board_energy_filtered(
                CardFilter::EnergyProviding(Fire),
                BoardFilter::Any,
                0,
                ANY_AMOUNT,
            )
            .deal_scaled_damage(0, 90, DamageScale::LastCount, false);
        })?]);

    "14" basic("Moltres", Fire, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 120 HP, weak Water, retreat 1. One Fire deals 20, or 110 against an opposing Active Pokemon ex.")
    => creature(Water, 1).attacks(vec![ex_bonus_attack(fire, 20, 90)?]);

    "15" basic("Darumaka", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire creature (80 HP, Water weakness, Retreat 2). Three Colorless deal 10 plus 20 per Fire Energy unit attached to the attacker.")
    => creature(Water, 2)
        .attacks(vec![attack(cost_c(3), 10, |b| {
            b.deal_scaled_damage(10, 20, DamageScale::HostEnergyOfElement(Some(Fire)), false);
        })?]);

    "16" stage1("Darmanitan", Fire, 150).cats(&[ActiveAttackDamage])
        .verified("Stage 1 evolving from Darumaka (150 HP, Water weakness, Retreat 3). Four Colorless deal 40 plus 40 per Fire Energy unit attached to the attacker.")
    => creature(Water, 3)
        .evolves("Darumaka")
        .attacks(vec![attack(cost_c(4), 40, |b| {
            b.deal_scaled_damage(40, 40, DamageScale::HostEnergyOfElement(Some(Fire)), false);
        })?]);

    "17" basic("Reshiram", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire creature (130 HP, Water weakness, Retreat 2). One Fire deals 30. Four Fire deal 240 to the defending Active and 60 recoil damage to the attacker.")
    => creature(Water, 2)
        .attacks(vec![
            plain_attack(fire, 30)?,
            attack(EnergyCost::single(Fire, 4, 0), 240, |b| {
                b.deal_active_damage(240).self_attack_damage(60);
            })?,
        ]);

    "18" basic("Oricorio ex", Fire, 190).ex().cats(&[ActiveAttackDamage])
        .verified("ex (two Prizes). With a Fire Mega Evolution ex on its owner's board, its Ability may be used any number of times a turn to put one Basic Fire Energy from hand on a Benched Fire creature. Two Fire plus one more hit for 110."),
        reprints [("PFL", "110"), ("MEP", "24")]
    => {
        let bench_fire = BoardFilter::BenchOfElement(Fire);
        let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
        CardDraft {
            weakness: Some(Element::Water),
            retreat: 1,
            ability: Some(AbilityDraft {
                named_group_bit: None,
                unlimited_per_turn: true,
                requires_opp_ko_last_turn: false,
                program: prog(|b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: RelSeat::Actor,
                            filter: fire_mega,
                        },
                        Condition::HasBoardMatching {
                            seat: RelSeat::Actor,
                            filter: bench_fire,
                        },
                        Condition::HasZoneMatching {
                            seat: RelSeat::Actor,
                            zone: PickZone::Hand,
                            filter: basic_fire,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        basic_fire,
                        1,
                        1,
                        PickDest::AttachToMatchingActorSlots(bench_fire),
                        false,
                    );
                })?,
            }),
            attacks: vec![plain_attack(EnergyCost::single(Fire, 2, 1), 110)?],
            ..CardDraft::default()
        }
    };

    "19" basic("Charcadet", Fire, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire creature (70 HP, Water weakness, Retreat 2). One Fire searches the deck (when non-empty) for up to two Basic Energy cards, reveals them, moves them to hand, and shuffles. One Fire also has a plain 10-damage attack.")
    => creature(Water, 2)
        .attacks(vec![
            attack(fire, 0, |b| {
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
            plain_attack(fire, 10)?,
        ]);

    "20" stage1("Ceruledge", Fire, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 evolving from Charcadet (140 HP, Water weakness, Retreat 2). One Fire requires discarding four Basic Fire Energy cards from hand; if fewer than four are available, the attack does nothing, otherwise it deals 220 to the defending Active.")
    => creature(Water, 2)
        .evolves("Charcadet")
        .attacks(vec![attack(fire, 220, |b| {
            let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: basic_fire,
                    min: 4,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Hand,
                        basic_fire,
                        4,
                        4,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.deal_active_damage(220);
                },
            );
        })?]);

    "21" basic("Seel", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water creature (80 HP, Lightning weakness, Retreat 2). One Water and one Colorless deal 20 damage to the defending Active and heal 20 damage from the attacker.")
    => creature(Lightning, 2)
        .attacks(vec![attack(EnergyCost::single(Water, 1, 1), 20, |b| {
            b.deal_active_damage(20).heal_active(20);
        })?]);

    "23" basic("Swinub", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water creature (70 HP, Metal weakness, Retreat 2). One Colorless deals 10; one Water and one Colorless deal 20.")
    => creature(Metal, 2)
        .attacks(vec![
            plain_attack(cost_c(1), 10)?,
            plain_attack(EnergyCost::single(Water, 1, 1), 20)?,
        ]);

    "24" stage1("Piloswine", Water, 100).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 evolving from Swinub (100 HP, Metal weakness, Retreat 3). Two Colorless deal 30 plus 30 more on heads. One Water and two Colorless deal 70.")
    => creature(Metal, 3)
        .evolves("Swinub")
        .attacks(vec![
            attack(cost_c(2), 30, |b| {
                flip_damage(b, 60, 30);
            })?,
            plain_attack(EnergyCost::single(Water, 1, 2), 70)?,
        ]);

    "25" stage2("Mamoswine", Water, 180).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("The first attack hits for 120, doubled if it removes a Stadium. The second hits for 200 and sheds attachments covering two Energy units.")
    => creature(Metal, 4).evolves("Piloswine").attacks(vec![
        attack(cost_c(3), 120, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(240).discard_stadium();
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
        energy_discard_attack(EnergyCost::single(Water, 1, 3), 200, 2, None)?,
    ]);

    "27" basic("Piplup", Water, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .draft("Basic Water 70 HP; [C] search a Supporter, reveal, to hand, shuffle; [C][C] 20; weak Lightning, retreat 1"),
        reprints [("PFL", "98")]
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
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
        plain_attack(cost_c(2), 20)?,
    ]);

    "28" stage1("Prinplup", Water, 100).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 from Piplup, Water 100 HP. One-Colorless attack for a flat 20. Three-Colorless attack with no base damage that instead hits one opposing Benched creature for 70 (Weakness/Resistance never apply on the Bench). Weak Lightning, retreat 2.")
    => creature(Lightning, 2).evolves("Piplup").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(cost_c(3), 0, |b| {
            b.bench_snipe_filtered(70, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "30" basic("Yamper", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning creature (70 HP, Fighting weakness, Retreat 1). One Lightning and one Colorless deal 20 plus 20 more on heads. Reprint PFL/99 shares this text."),
        reprints [("PFL", "99")]
    => creature(Fighting, 1)
        .attacks(vec![attack(EnergyCost::single(Lightning, 1, 1), 20, |b| {
            flip_damage(b, 40, 20);
        })?]);

    "31" stage1("Boltund", Lightning, 130).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Lightning from Yamper, 130 HP, weak Fighting, retreat 1. Lightning plus Colorless flips a coin: 140 on heads or 70 on tails.")
    => creature(Fighting, 1).evolves("Yamper").attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        70,
        |b| {
            flip_damage(b, 140, 70);
        },
    )?]);

    "32" basic("Pawmi", Lightning, 60).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Lightning weakens the defending Active's attacks by 30 before Weakness and Resistance through the opponent's next turn. One Lightning also has a flat 10-damage attack.")
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(30), DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?,
    ]);

    "33" stage1("Pawmo", Lightning, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning from Pawmi, 90 HP, weak Fighting, retreat 1. Two Lightning deal 60.")
    => creature(Fighting, 1)
        .evolves("Pawmi")
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 2, 0), 60)?]);

    "34" stage2("Pawmot", Lightning, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Lightning from Pawmo, 140 HP, weak Fighting, retreat 1. Two Lightning deal 130; the attacker may choose to also take 60 recoil attack damage and Paralyze the opposing Active.")
    => creature(Fighting, 1).evolves("Pawmo").attacks(vec![attack(
        EnergyCost::single(Lightning, 2, 0),
        130,
        |b| {
            let skip = b.declare_label();
            let apply = b.declare_label();
            let done = b.declare_label();
            b.deal_active_damage(130)
                .choose_mode_to(&[skip, apply])
                .bind_label(skip)
                .jump_to(done)
                .bind_label(apply)
                .self_attack_damage(60)
                .apply_condition(Opponent, COND_PARALYZED)
                .bind_label(done);
        },
    )?]);

    "35" basic("Misdreavus", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals 20.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 20)?]);

    "37" basic("Snubbull", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1. Psychic plus Colorless deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?]);

    "38" stage1("Granbull", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Snubbull, 130 HP, weak Metal, retreat 2. Psychic plus Colorless deals 50. Two Psychic plus Colorless deal 90, or 180 if the opposing Active already carries damage counters.")
    => creature(Metal, 2).evolves("Snubbull").attacks(vec![
        plain_attack(EnergyCost::single(Psychic, 1, 1), 50)?,
        attack(EnergyCost::single(Psychic, 2, 1), 90, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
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

    "39" basic("Cresselia", Psychic, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 120 HP, weak Darkness, resists Fighting, retreat 1. One Psychic searches the deck for up to 2 Basic Psychic Energy cards, reveals and attaches them to this creature, then shuffles (no search or shuffle on an empty deck). Two Psychic plus Colorless deal 90.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Psychic),
                    0,
                    2,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 1), 90)?,
    ]);

    "40" basic("Meloetta", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 1. One Psychic heals up to 120 damage from one friendly Benched Psychic creature. Psychic plus Colorless deals 50.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::BenchOfElement(Psychic))
                .slot_op(SlotTarget::Selected, SlotAction::Heal(120));
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 50)?,
    ]);

    "41" basic("Mega Diancie ex", Psychic, 270).mega_ex()
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Basic Psychic Mega Evolution ex (three Prizes), 270 HP, weak Metal, retreat 1. Passive ability subtracts 30 from incoming attack damage after Weakness and Resistance. Two Psychic discard up to 2 attached Energy cards of any kind from this creature (attacker's choice, including zero) and deal 120 per discarded card.")
    => creature(Metal, 1)
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 0, |b| {
            b.move_host_energy(0, 2, CardFilter::AnyEnergy, false, false)
                .deal_scaled_damage(0, 120, DamageScale::LastCount, false);
        })?]);

    "42" basic("Mimikyu", Psychic, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1. One Colorless searches the deck for up to 1 Basic creature onto the Bench and shuffles (no-op if deck is empty or Bench is full). One Psychic deals 20.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, PickZone::Deck, BASIC, 0, 1, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_p(), 20)?,
    ]);

    "43" basic("Milcery", Psychic, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 50 HP, weak Metal, retreat 1. One Psychic deals 10 damage to the opposing Active and heals 10 damage from itself.")
    => creature(Metal, 1).attacks(vec![attack(cost_p(), 10, |b| {
        b.deal_active_damage(10).heal_active(10);
    })?]);

    "44" stage1("Alcremie", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Milcery, 90 HP, weak Metal, retreat 1. One Psychic deals 20 damage for each of its owner's creatures in play (Active plus Bench).")
    => creature(Metal, 1).evolves("Milcery").attacks(vec![attack(cost_p(), 0, |b| {
        b.deal_scaled_damage(0, 20, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
    })?]);

    "45" basic("Zacian", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 130 HP, weak Metal, retreat 2. Psychic plus Colorless deals 50, or 140 when the opponent has 3 or fewer Prize cards remaining. Equivalent printing: https://limitlesstcg.com/cards/PFL/100."),
        reprints [("PFL", "100")]
    => creature(Metal, 2).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        50,
        |b| {
            b.if_else(
                Condition::OppPrizesAtMost(3),
                |b| {
                    b.deal_active_damage(140);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        },
    )?]);

    "46" basic("Bramblin", Psychic, 50).cats(&[PlaceDamageCounters])
        .verified("Basic Psychic, 50 HP, weak Darkness, resists Fighting, retreat 1. One Psychic places 1 damage counter on one chosen opposing creature.")
    => creature(Darkness, 1).resist(Fighting).attacks(vec![attack(cost_p(), 0, |b| {
        b.place_counters_on_chosen_opp_slot(1);
    })?]);

    "47" stage1("Brambleghast", Psychic, 100)
        .cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Bramblin, 100 HP, weak Darkness, resists Fighting, retreat 2. Optional on-evolve-from-hand trigger Confuses the opposing Active. Psychic plus two Colorless deal 80.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Bramblin")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 2), 80)?]);

    "49" basic("Gligar", Fighting, 70).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Fighting deals 10 and Poisons the opposing Active.")
    => creature(Grass, 1).attacks(vec![attack(cost_f(1), 10, |b| {
        b.deal_active_damage(10).apply_condition(Opponent, COND_POISONED);
    })?]);

    "50" stage1("Gliscor", Fighting, 120)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Stage 1 Fighting from Gligar, 120 HP, weak Grass, retreat 1. One Fighting deals 50, Poisons the opposing Active, and blocks its retreat during the opponent's next turn.")
    => creature(Grass, 1).evolves("Gligar").attacks(vec![attack(cost_f(1), 50, |b| {
        b.deal_active_damage(50)
            .apply_condition(Opponent, COND_POISONED)
            .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
    })?]);

    "51" basic("Trapinch", Fighting, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Fighting flips 2 coins and deals 10 damage for each heads (0, 10, or 20).")
    => creature(Grass, 1).attacks(vec![attack(cost_f(1), 0, |b| {
        b.coin_flip(
            |b| {
                flip_damage(b, 20, 10);
            },
            |b| {
                flip_damage(b, 10, 0);
            },
        );
    })?]);

    "52" stage1("Vibrava", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Trapinch, 90 HP, weak Grass, retreat 1. Two Fighting deal 60.")
    => creature(Grass, 1)
        .evolves("Trapinch")
        .attacks(vec![plain_attack(cost_f(2), 60)?]);

    "54" basic("Gastly", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Fighting, retreat 1. One Darkness deals 10 to the opposing Active with standard type modifiers. Distinct from POR/48.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?]);

    "55" stage1("Haunter", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("One Darkness deals 40 damage to the defending Active with the usual type modifiers."),
        reprints [("ASC", "124"), ("MEP", "27")]
    => creature(Fighting, 1)
        .evolves("Gastly")
        .attacks(vec![plain_attack(one_dark, 40)?]);

    "56" stage2("Mega Gengar ex", Darkness, 350).mega_ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Mega ex (three Prizes), evolving from Haunter. While in play, an opposing ex that knocks out one of its owner's Darkness creatures with attack damage takes one Prize fewer; several copies still subtract only one. Two Darkness hit for 230, then one attached Energy must shift from the attacker to a Benched ally. Equivalent printings: https://limitlesstcg.com/cards/MEP/73, https://limitlesstcg.com/cards/ASC/125, https://limitlesstcg.com/cards/ASC/269, https://limitlesstcg.com/cards/ASC/284."),
        reprints [("ASC", "125"), ("ASC", "269"), ("ASC", "284"), ("MEP", "73")]
    => creature(Fighting, 2)
        .evolves("Haunter")
        .passive(PassiveEffect::ReducePrizeTakenForFilter {
            victim: BoardFilter::HasElement(Darkness),
            attacker: BoardFilter::RuleBox,
            non_stacking: true,
        })
        .attacks(vec![attack(dark2, 230, |b| {
            b.deal_active_damage(230).move_host_energy_to_bench(false);
        })?]);

    "57" basic("Murkrow", Darkness, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Lightning, resists Fighting, retreat 1. One Darkness flips once and hits the opposing Active for 30 on heads or 10 on tails.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        10,
        |b| {
            flip_damage(b, 30, 10);
        },
    )?]);

    "58" stage1("Honchkrow", Darkness, 130).cats(&[ActiveAttackDamage, EnergyRemoval, BenchSnipeDamage])
        .verified("Stage 1 Darkness from Murkrow, 130 HP, weak Lightning, resists Fighting, retreat 1. One Darkness deals 30. Two Darkness plus one Colorless discards attachments covering two Energy units from the attacker and deals 120 to one chosen opposing creature (type modifiers only on the Active).")
    => creature(Lightning, 1).resist(Fighting).evolves("Murkrow").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 30)?,
        attack(EnergyCost::single(Darkness, 2, 1), 0, |b| {
            b.hit_with_energy_discard(120, 2, None, true);
        })?,
    ]);

    "59" basic("Sableye", Darkness, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 80 HP, weak Grass, retreat 1. One Darkness deals 20, plus 70 more while its owner has at least one Stage 2 Darkness creature on the Bench.")
    => CardDraft {
        with_predicates: Some(pfl_59_sableye_draft),
        ..creature(Grass, 1)
    };

    "60" basic("Carvanha", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("The attack deals 30 damage to the defending Active and 10 recoil damage to the attacker.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "61" stage1("Mega Sharpedo ex", Darkness, 330).mega_ex().cats(&[ActiveAttackDamage, DrawCards])
        .verified("Evolves from Carvanha and gives up three Prizes. The first attack hits for 70 and draws two cards. The second hits for 120, with a flat 150 bonus when the attacker has damage counters. Equivalent printings: https://limitlesstcg.com/cards/PFL/113 and https://limitlesstcg.com/cards/PFL/127."),
        reprints [("PFL", "113"), ("PFL", "127")]
    => creature(Grass, 0).evolves("Carvanha").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 70, |b| {
            b.deal_active_damage(70).draw(Actor, 2);
        })?,
        attack(EnergyCost::single(Darkness, 2, 0), 120, |b| {
            b.if_else(
                Condition::HostDamaged,
                |b| {
                    b.deal_active_damage(270);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "62" basic("Seviper", Darkness, 120).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Darkness, 120 HP, weak Fighting, retreat 1. While its owner has any Darkness Mega Evolution ex in play, this creature's attacks deal 120 extra damage to the opposing Active before Weakness and Resistance. Three Darkness hit for a printed 120.")
    => CardDraft {
        with_predicates: Some(pfl_62_seviper_draft),
        ..creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 3, 0), 120)?])
    };

    "63" basic("Absol", Darkness, 110).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Darkness, 110 HP, weak Grass, retreat 1. One Colorless draws two cards. Darkness plus Colorless deals 60.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 60)?,
    ]);

    "64" basic("Sandile", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 2. One Darkness deals 10; Darkness plus Colorless deals 20.")
    => creature(Grass, 2).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "65" stage1("Krokorok", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Sandile, 100 HP, weak Grass, retreat 2. One Darkness deals 30; Darkness plus two Colorless deals 60.")
    => creature(Grass, 2).evolves("Sandile").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 60)?,
    ]);

    "66" stage2("Krookodile", Darkness, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Darkness from Krokorok, 170 HP, weak Grass, retreat 3. One Darkness deals 60, or 220 if an opposing attack knocked out one of its owner's creatures by damage last turn. Darkness plus three Colorless deals 160.")
    => creature(Grass, 3).evolves("Krokorok").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 60, |b| {
            b.if_else(
                Condition::OppAttackDamageKoLastTurn,
                |b| {
                    b.deal_active_damage(220);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 3), 160)?,
    ]);

    "67" basic("Toxel", Darkness, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Recruit zero to two Basics from the deck to available Bench slots and randomize the deck after the search. A full Bench ends the attack before the search (https://asia.pokemon-card.com/my/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=31). The other attack hits for 20."),
        reprints [("MEP", "78")]
    => creature(Fighting, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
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
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "68" stage1("Toxtricity", Darkness, 140)
        .cats(&[DeckSearchAndShuffle, PlaceDamageCounters, ActiveAttackDamage])
        .verified("Once per turn per copy, search for a Basic Darkness Energy for a friendly Darkness bench occupant. Shuffle, then give the recipient two counters if an attachment succeeded. Its attack hits for 100."),
        reprints [("PFL", "103"), ("MEP", "17")]
    => creature(Fighting, 2)
        .evolves("Toxel")
        .ability(ability(None, false, |b| {
            let bench = BoardFilter::BenchOfElement(Darkness);
            b.preconditions([
                Condition::DeckNonEmpty(Actor),
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: bench,
                },
            ]);
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Darkness),
                0,
                1,
                PickDest::AttachToMatchingActorSlots(bench),
                true,
            );
            b.shuffle_deck(Actor).place_counters_on_selected_slot(2);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 2, 1), 100)?]);

    "69" basic("Eternatus", Darkness, 150).cats(&[ActiveAttackDamage, CoinFlipChance, PlayRestrictionLock])
        .verified("Basic Darkness, 150 HP, weak Fighting, retreat 2. Two Darkness deal 50 and discard any Stadium in play. Three Darkness deal 130, then flip once; on tails this creature cannot attack during its owner's next turn.")
    => creature(Fighting, 2).attacks(vec![
        attack(EnergyCost::single(Darkness, 2, 0), 50, |b| {
            b.deal_active_damage(50).discard_stadium();
        })?,
        attack(EnergyCost::single(Darkness, 3, 0), 130, |b| {
            b.deal_active_damage(130).on_tails(|b| {
                b.apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            });
        })?,
    ]);

    "70" stage2("Empoleon ex", Metal, 320).ex().cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 2 ex from Prinplup, Metal 320 HP (2 prizes). Passive ability: every non-damage effect of the opponent's attacks on this creature is prevented. Two Metal plus one Colorless attack for 210; through the opponent's next turn the attacker takes 60 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprint https://limitlesstcg.com/cards/PFL/114 shares this text."),
        reprints [("PFL", "114")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Prinplup")
        .passive(PassiveEffect::PreventOppAttackEffects)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 1), 210, |b| {
            b.deal_active_damage(210)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(60), 2);
        })?]);

    "71" basic("Bronzor", Metal, 80).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Metal, 80 HP, weak Fire, resists Grass, retreat 2. One Colorless flips once; heads prevents all attack damage (from Basic and Evolution attackers, but not non-damage effects) to this creature during the next opposing turn. Three Colorless deal 30. Distinct from TEF/68.")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageFromBasic, DURING_OPP_NEXT_TURN)
                    .apply_host_lock(
                        HostLockKind::PreventDamageFromEvolution,
                        DURING_OPP_NEXT_TURN,
                    );
            });
        })?,
        plain_attack(cost_c(3), 30)?,
    ]);

    "73" basic("Togedemaru", Metal, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Metal, 80 HP, weak Fire, resists Grass, retreat 1. One Colorless searches the deck for zero or one creature card, reveals it, puts it into hand, and shuffles (no search or shuffle on an empty deck). One Metal deals 30. Equivalent printing: https://limitlesstcg.com/cards/PFL/104."),
        reprints [("PFL", "104")]
    => creature(Fire, 1).resist(Grass).attacks(vec![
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
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
    ]);

    "74" basic("Duraludon", Metal, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Metal, 130 HP, weak Fire, resists Grass, retreat 2. Three Metal deal 70 and discard one Energy attached to the opposing Active. Distinct from SCR/106.")
    => creature(Fire, 2).resist(Grass).attacks(vec![attack(
        EnergyCost::single(Metal, 3, 0),
        70,
        |b| {
            b.deal_active_damage(70).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy {
                    special_only: false,
                },
            );
        },
    )?]);

    "75" stage1("Archaludon", Metal, 180).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Duraludon, 180 HP, weak Fire, resists Grass, retreat 2. Three Metal deal 120 and prevent attack damage from Basic attackers to this creature through the next opposing turn.")
    => creature(Fire, 2).resist(Grass).evolves("Duraludon").attacks(vec![attack(
        EnergyCost::single(Metal, 3, 0),
        120,
        |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::PreventDamageFromBasic, DURING_OPP_NEXT_TURN);
        },
    )?]);

    "76" basic("Jigglypuff", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. One Colorless flips coins until tails and deals 20 damage per heads.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(0, 20, DamageScale::LastCount, false);
    })?]);

    "80" basic("Smeargle", Colorless, 80).cats(&[CoinFlipChance, DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Colorless, 80 HP, weak Fighting, retreat 1. One Colorless always flips three coins and attaches up to that many Basic Energy cards from the discard pile to friendly Benched creatures in any distribution. Two Colorless deal 40.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, pfl_80_energizing_sketch)?,
        plain_attack(cost_c(2), 40)?,
    ]);

    "81" basic("Zigzagoon", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. One Colorless flips once; heads deals 30 to the opposing Active, tails deals nothing.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "83" basic("Buneary", Colorless, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("One Colorless switches the attacker with a friendly Bench choice when available. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.switch_active(Actor);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "84" stage1("Mega Lopunny ex", Colorless, 330).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless Mega ex from Buneary, 330 HP, Fighting weakness, retreat 1. One Colorless deals 60, or 230 if it moved from the Bench to the Active Spot this turn. Two Colorless deal 160 ignoring effects on the opposing Active."),
        reprints [("PFL", "115"), ("PFL", "128")]
    => creature(Fighting, 1).evolves("Buneary").attacks(vec![
        attack(cost_c(1), 60, |b| {
            let boosted = b.declare_label();
            let done = b.declare_label();
            b.jump_if_to(Condition::HostMovedToActiveThisTurn, boosted)
                .deal_active_damage(60)
                .jump_to(done)
                .bind_label(boosted)
                .deal_active_damage(230)
                .bind_label(done);
        })?,
        attack(cost_c(2), 160, |b| {
            b.deal_active_damage_opts(160, true, true, true);
        })?,
    ]);

    "85" stadium("Battle Cage").cats(&[PreventBenchCounters])
        .verified("Stadium preventing opposing attack and Ability damage counters from being placed on Benched creatures for either player. Equivalent printing: https://limitlesstcg.com/cards/PFL/116."),
        reprints [("PFL", "116")]
    => passive(PassiveEffect::PreventBenchCountersStadium);

    "86" item("Blowtorch").cats(&[EnergyRemoval])
        .verified("Pay one Basic Fire Energy from hand. Remove one opposing attached Tool or Special Energy, or the current Stadium. Same mechanics: https://limitlesstcg.com/cards/PFL/117."),
        reprints [("PFL", "117")]
    => trainer(|b| {
        let fire = CardFilter::BasicEnergyOfElement(Fire);
        let tool = Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasTool,
        };
        let special = Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasAttachedEnergy { special_only: true },
        };
        let stadium = Condition::StadiumInPlay;
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: fire,
            min: 1,
        })
        .any_preconditions([tool, special, stadium]);
        pick(b, PickZone::Hand, fire, 1, 1, PickDest::ActorDiscard, false);
        let remove_tool = b.declare_label();
        let remove_energy = b.declare_label();
        let remove_stadium = b.declare_label();
        b.choose_mode_to_when(&[
            (Some(tool), remove_tool),
            (Some(special), remove_energy),
            (Some(stadium), remove_stadium),
        ])
        .bind_label(remove_tool)
        .discard_tools_range(Opponent, false, 1, 1)
        .halt()
        .bind_label(remove_energy)
        .discard_opp_energy(true)
        .halt()
        .bind_label(remove_stadium)
        .discard_stadium();
    })?;

    "87" supporter("Dawn").cats(&[DeckSearchAndShuffle])
        .verified("Supporter requiring a non-empty deck: searches the deck for up to one Basic, one Stage 1, and one Stage 2 creature, reveals them into hand, and shuffles. Equivalent printings: https://limitlesstcg.com/cards/PFL/118, https://limitlesstcg.com/cards/PFL/129."),
        reprints [("PFL", "118"), ("PFL", "129")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        for stage in [Stage::Basic, Stage::Stage1, Stage::Stage2] {
            pick(
                b,
                PickZone::Deck,
                CardFilter::StageCreature { stage },
                0,
                1,
                PickDest::ActorHand,
                true,
            );
        }
        b.shuffle_deck(Actor);
    })?;

    "89" supporter("Firebreather").cats(&[DeckSearchAndShuffle])
        .verified("Choose zero to seven Basic Fire Energy from the deck for the hand. Show each selection and shuffle after the search."),
        reprints [("PFL", "119")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergyOfElement(Element::Fire),
            0,
            7,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(RelSeat::Actor);
    })?;

    "91" item("Jumbo Ice Cream").cats(&[ContinuousStatModifier])
        .verified("Item: remove up to 80 damage from the player's own Active, only when that Active carries 3 or more Energy units (playable only if it is damaged). Reprint https://limitlesstcg.com/cards/CRI/109 shares this text."),
        reprints [("CRI", "109")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::DamagedActiveWithMinEnergy(3),
        })
        .heal_active(80);
    })?;

    "92" tool("Punk Helmet").cats(&[ReactiveTrigger, PlaceDamageCounters])
        .verified("While a Darkness host sits in the Active spot and takes damage from an opposing attack, even a knockout, the attacker gets four damage counters."),
        reprints [("PFL", "121")]
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.when(Condition::HostHasElement(Element::Darkness), |b| {
                b.act_on_attacker(AttackerAction::PlaceCounters(4));
            });
        },
    )?);

    "94" item("Wondrous Patch").cats(&[DiscardRecovery])
        .draft_src("https://limitlesstcg.com/cards/PFL/94", "A discarded basic Psychic Energy goes to a friendly Psychic creature on the Bench."),
        reprints [("POR", "117")]
    => trainer(|b| {
        let energy = CardFilter::BasicEnergyOfElement(Psychic);
        let host = BoardFilter::BenchOfElement(Psychic);
        b.preconditions([
            discarded(energy, 1),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: host,
            },
        ]);
        pick(
            b,
            Discard,
            energy,
            1,
            1,
            PickDest::AttachToMatchingActorSlots(host),
            false,
        );
    })?;

    "102" basic("Paldean Wooper", Darkness, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. One Darkness flips a coin and deals a single hit of 30 on heads or 10 on tails.")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 10, |b| {
        flip_damage(b, 30, 10);
    })?]);

    "106" basic("Meowth", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. Two Colorless flip 3 coins and deal a single hit of 20 per heads (no hit on 0 heads).")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 0, |b| {
        damage_per_heads(b, 3, 20);
    })?]);
}
// Helpers required by `PFL_01_1_30_entries.rs`.
// Requires `use prizeline_dsl::ProgramBuilder;` in `2025-pfl.rs`.

/// Flip `coins_left` more coins, then emit one active hit of `10 * heads` (no hit on zero heads).
fn pfl_9_flail_around(b: &mut ProgramBuilder, coins_left: u8, heads: u16) {
    if coins_left == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * 10);
        }
        return;
    }
    b.coin_flip(
        |b| pfl_9_flail_around(b, coins_left - 1, heads + 1),
        |b| pfl_9_flail_around(b, coins_left - 1, heads),
    );
}

// No slice-local helpers required for PFL_02_31_52.

fn pfl_59_sableye_draft(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let stage2_dark_bench = slot_pred(
        preds,
        SlotPred {
            position: Position::Bench,
            stage_mask: 1 << Stage::Stage2 as u8,
            element: Some(Element::Darkness),
            ..Default::default()
        },
    )?;
    draft.attacks = vec![attack(EnergyCost::single(Element::Darkness, 1, 0), 20, |b| {
        b.if_else(
            Condition::HasBoardMatching {
                seat: RelSeat::Actor,
                filter: stage2_dark_bench,
            },
            |b| {
                b.deal_active_damage(90);
            },
            |b| {
                b.deal_active_damage(20);
            },
        );
    })?];
    Ok(draft)
}

fn pfl_62_seviper_draft(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let dark_mega_ex = slot_pred(
        preds,
        SlotPred {
            element: Some(Element::Darkness),
            trait_any: TRAIT_MEGA,
            rule_box: Some(true),
            ..Default::default()
        },
    )?;
    draft.passive = PassiveEffect::ActiveDamageBoostWhileCondition {
        cond: Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: dark_mega_ex,
        },
        amount: 120,
    };
    Ok(draft)
}

/// Energizing Sketch: always flips all three coins, then lets the actor attach
/// `0..=heads` Basic Energy cards from their discard pile to their Bench freely.
fn pfl_80_energizing_sketch(b: &mut ProgramBuilder) {
    let f1_tails = b.declare_label();
    let f1h_f2_tails = b.declare_label();
    let f1t_f2_tails = b.declare_label();
    let attach_3 = b.declare_label();
    let attach_2 = b.declare_label();
    let attach_1 = b.declare_label();
    let done = b.declare_label();

    // Flip 1.
    b.flip_coin_jump_to(f1_tails);
    // Flip 1 = heads -> Flip 2.
    b.flip_coin_jump_to(f1h_f2_tails);
    // H, H -> Flip 3: H => 3, T => 2.
    b.flip_coin_jump_to(attach_2).jump_to(attach_3);
    // H, T -> Flip 3: H => 2, T => 1.
    b.bind_label(f1h_f2_tails)
        .flip_coin_jump_to(attach_1)
        .jump_to(attach_2);

    // Flip 1 = tails -> Flip 2.
    b.bind_label(f1_tails).flip_coin_jump_to(f1t_f2_tails);
    // T, H -> Flip 3: H => 2, T => 1.
    b.flip_coin_jump_to(attach_1).jump_to(attach_2);
    // T, T -> Flip 3: H => 1, T => 0.
    b.bind_label(f1t_f2_tails)
        .flip_coin_jump_to(done)
        .jump_to(attach_1);

    let bench = PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly);
    b.bind_label(attach_3);
    pick(b, PickZone::Discard, CardFilter::BasicEnergy, 0, 3, bench, false);
    b.jump_to(done);

    b.bind_label(attach_2);
    pick(b, PickZone::Discard, CardFilter::BasicEnergy, 0, 2, bench, false);
    b.jump_to(done);

    b.bind_label(attach_1);
    pick(b, PickZone::Discard, CardFilter::BasicEnergy, 0, 1, bench, false);
    b.bind_label(done);
}
