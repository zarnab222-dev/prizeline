//! `SCR`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{CardPred, Predicates, SlotPred};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, Stage, Supertype, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

define_set! {
    "SCR";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
        use PickDest::ActorHand;
        let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
        };
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
    }

    "1" stage2("Venusaur ex", Grass, 340).ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Grass ex from Ivysaur (2 Prizes), 340 HP, weak Fire, retreat 4. Once-per-turn-per-copy Ability while Active: pick one damaged friendly creature and heal 60 damage from it. Two Grass plus Colorless deal 150 and leave the opposing Active Confused and Poisoned.")
    => creature(Fire, 4)
        .evolves("Ivysaur")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostIsActive,
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                },
            ])
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(60));
        })?)
        .attacks(vec![attack(EnergyCost::single(Grass, 2, 1), 150, |b| {
            b.deal_active_damage(150)
                .apply_condition(Opponent, COND_CONFUSED | COND_POISONED);
        })?]);

    "2" basic("Ledyba", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. Two Colorless deal 30.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "4" basic("Celebi", Grass, 80).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 1. Distinct from MEG/12. One Colorless draws 1 card. One Grass deals 30.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
    ]);

    "7" basic("Carnivine", Grass, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 110 HP, weak Fire, retreat 2. One Colorless heals 40 damage from the attacker. Grass plus two Colorless deal 130 minus 10 per damage counter on the attacker (clamping at 0).")
    => creature(Fire, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(40);
        })?,
        attack(EnergyCost::single(Grass, 1, 2), 130, |b| {
            scr_7_loom_over(b);
        })?,
    ]);

    "10" basic("Gossifleur", Grass, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless flips 2 coins and deals 10 damage per heads.")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        damage_per_heads(b, 2, 10);
    })?]);

    "11" stage1("Eldegoss", Grass, 90)
        .cats(&[SelfBounceOrShuffle, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Grass from Gossifleur, 90 HP, weak Fire, retreat 1. One Colorless puts this creature and all attached cards into its owner's deck, then privately searches the deck for 1 to 3 cards to hand and shuffles (Compendium 2301). One Grass deals 50.")
    => creature(Fire, 1).evolves("Gossifleur").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.bounce_or_shuffle_host(true);
            pick(b, Deck, CardFilter::Any, 1, 3, PickDest::ActorHand, false);
            b.shuffle_deck(Actor);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 50)?,
    ]);

    "12" basic("Applin", Grass, 40).cats(&[ActiveAttackDamage])
        .verified("One Grass unit pays for 20 damage."),
        reprints [("PRE", "9")]
    => creature(Fire, 1).attacks(vec![plain_attack(leaf, 20)?]);

    "13" stage1("Dipplin", Grass, 90).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Grass from Applin, 90 HP, weak Fire, retreat 3. Distinct from TWM/18. One Grass deals 20 and prevents all attack damage from Basic opposing creatures to this creature during the opponent's next turn.")
    => creature(Fire, 3).evolves("Applin").attacks(vec![attack(
        EnergyCost::single(Grass, 1, 0),
        20,
        |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::PreventDamageFromBasic, DURING_OPP_NEXT_TURN);
        },
    )?]);

    "14" stage2("Hydrapple ex", Grass, 330).ex().cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Each copy can attach a basic Grass card from hand and heal the recipient by 30. The attack adds 30 per friendly Grass Energy unit to its base 30."),
        reprints [("PRE", "11"), ("SCR", "156"), ("SCR", "167")]
    => {
        let grass_card = CardFilter::BasicEnergyOfElement(Grass);
        CardDraft {
            ability: Some(ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: grass_card,
                    min: 1,
                })
                .attach_to_distinct_targets(
                    PickZone::Hand,
                    grass_card,
                    BoardFilter::Any,
                    1,
                    1,
                    0,
                    false,
                    30,
                );
            })?),
            attacks: vec![attack(cost_c(2), 30, |b| {
                b.deal_scaled_damage(
                    30,
                    30,
                    DamageScale::OwnBoardEnergyOfElement(Some(Grass)),
                    false,
                );
            })?],
            ..fire_weak_creature(3, Some("Dipplin"))
        }
    };

    "15" basic("Nymble", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Colorless deals 10.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "16" stage1("Lokix", Grass, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Nymble, 110 HP, weak Fire, retreat 1. One Colorless deals 50.")
    => creature(Fire, 1)
        .evolves("Nymble")
        .attacks(vec![plain_attack(cost_c(1), 50)?]);

    "17" basic("Toedscool", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Grass deals 10. Grass plus Colorless deals 20.")
    => creature(Fire, 1).attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 20)?,
    ]);

    "18" stage1("Toedscruel", Grass, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Toedscool, 140 HP, weak Fire, retreat 3. Grass plus Colorless deals 30 and heals 30 damage from the attacker. Grass plus two Colorless deal 90.")
    => creature(Fire, 3).evolves("Toedscool").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 2), 90)?,
    ]);

    "19" basic("Ponyta", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire deals 10.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 10)?]);

    "20" stage1("Rapidash", Fire, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Fire from Ponyta, 120 HP, weak Water, retreat 1. Fire plus Colorless flips a coin for 120 on heads or 60 on tails.")
    => creature(Water, 1)
        .evolves("Ponyta")
        .attacks(vec![attack(EnergyCost::single(Fire, 1, 1), 60, |b| {
            flip_damage(b, 120, 60);
        })?]);

    "21" basic("Pansear", Fire, 70)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless searches the deck for up to 1 Basic creature onto the Bench and shuffles (no-op on empty deck or full Bench). Fire plus two Colorless deal 20 and Burn the opposing Active.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 1, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        attack(EnergyCost::single(Fire, 1, 2), 20, |b| {
            b.deal_active_damage(20)
                .apply_condition(Opponent, COND_BURNED);
        })?,
    ]);

    "22" basic("Reshiram", Fire, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. Distinct from 30C/14. Fire plus two Colorless deal 90.")
    => creature(Water, 2).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 2), 90)?]);

    "25" basic("Turtonator", Fire, 130)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Basic Fire, 130 HP, weak Water, retreat 3. Distinct from POR/17. Fire plus two Colorless deal 50, Burn the opposing Active, and prevent that creature from retreating during the opponent's next turn. Two Fire plus two Colorless deal 180 and 60 recoil damage to the attacker. Equivalent printing: https://limitlesstcg.com/cards/SCR/146."),
        reprints [("SCR", "146")]
    => creature(Water, 3).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 2), 50, |b| {
            b.deal_active_damage(50)
                .apply_condition(Opponent, COND_BURNED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Fire, 2, 2), 180, |b| {
            b.deal_active_damage(180).self_attack_damage(60);
        })?,
    ]);

    "29" basic("Charcadet", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. Distinct from SSP/32 and PBL/11. Fire plus Colorless deal 30.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?]);

    "31" basic("Lapras", Water, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 130 HP, weak Lightning, retreat 2. Distinct from 30C/17. One Water deals 20. Water plus two Colorless deal 80.")
    => creature(Lightning, 2).attacks(vec![
        plain_attack(water, 20)?,
        plain_attack(EnergyCost::single(Water, 1, 2), 80)?,
    ]);

    "32" basic("Lapras ex", Water, 220).ex().tera()
        .cats(&[ActiveAttackDamage, TopDeckSplit, PreventBenchAttackDamage])
        .verified("Each Energy unit on the attacker contributes 40 damage. Its other attack inspects up to twenty cards, distributes chosen Energy among friendly creatures and shuffles the remainder back."),
        reprints [("SCR", "158")]
    => creature(Metal, 2).attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 40, DamageScale::HostEnergyOfElement(None), false);
        })?,
        attack(
            EnergyCost::triple(Water, 1, Psychic, 1, Metal, 1, 0),
            0,
            |b| {
                b.top_deck_pick_to(
                    20,
                    0,
                    20,
                    CardFilter::AnyEnergy,
                    TopDeckRest::ShuffleIntoDeck,
                    true,
                    PickDest::AttachToChosenActorSlots,
                );
            },
        )?,
    ]);

    "33" basic("Marill", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. Distinct from 30C/67 and ASC/83. One Colorless deals 10.")
    => creature(Lightning, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "34" stage1("Azumarill", Water, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Water from Marill, 120 HP, weak Lightning, retreat 2. Distinct from 30C/68. Water plus Colorless deal 60, then heads Paralyzes the opposing Active.")
    => creature(Lightning, 2)
        .evolves("Marill")
        .attacks(vec![attack(EnergyCost::single(Water, 1, 1), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?]);

    "35" basic("Finneon", Water, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 50 HP, weak Lightning, retreat 1. One Water deals 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(water, 20)?]);

    "36" stage1("Lumineon", Water, 110).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Stage 1 Water from Finneon, 110 HP, weak Lightning, retreat 1. One Colorless deals 20, then optionally draws until the actor holds 6 cards (no prompt when hand already has 6+ or deck is empty). Water plus Colorless deal 70.")
    => creature(Lightning, 1).evolves("Finneon").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20);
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
        plain_attack(EnergyCost::single(Water, 1, 1), 70)?,
    ]);

    "39" basic("Froakie", Water, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 60 HP, weak Lightning, retreat 1. Distinct from TWM/56 and CRI/20. Water plus Colorless deal 20.")
    => creature(Lightning, 1).attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 20)?]);

    "40" stage1("Frogadier", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Froakie, 90 HP, weak Lightning, retreat 1. Distinct from CRI/21. Water plus Colorless deal 40.")
    => creature(Lightning, 1)
        .evolves("Froakie")
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 1), 40)?]);

    "41" stage2("Greninja ex", Water, 300).ex()
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 2 Water ex from Frogadier (2 Prizes, non-Tera), 300 HP, weak Lightning, retreat 2. Distinct from TWM/106. Water plus Colorless deal 100, or 200 on a heads coin flip.")
    => creature(Lightning, 2).evolves("Frogadier").attacks(vec![attack(
        EnergyCost::single(Water, 1, 1),
        100,
        |b| {
            flip_damage(b, 200, 100);
        },
    )?]);

    "43" basic("Chewtle", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. Three Colorless deal 60.")
    => creature(Lightning, 2).attacks(vec![plain_attack(cost_c(3), 60)?]);

    "46" basic("Electabuzz", Lightning, 90).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Lightning, 90 HP, weak Fighting, retreat 2. Distinct from DLR/30. One Lightning draws 1 card. Two Lightning deal 40.")
    => creature(Fighting, 2).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Lightning, 2, 0), 40)?,
    ]);

    "48" basic("Chinchou", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 2. Two Colorless flip two coins and deal 20 damage for each heads.")
    => creature(Fighting, 2).attacks(vec![attack(cost_c(2), 0, |b| {
        damage_per_heads(b, 2, 20);
    })?]);

    "50" basic("Joltik", Lightning, 30).cats(&[DeckSearchAndShuffle])
        .verified("Basic Lightning, 30 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to two Basic Grass Energy and up to two Basic Lightning Energy, attaches each chosen card to any friendly creature, and shuffles (no-op on empty deck). Equivalent printing: https://limitlesstcg.com/cards/SCR/150."),
        reprints [("SCR", "150")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            pick(
                b,
                Deck,
                CardFilter::BasicEnergyOfElement(Grass),
                0,
                2,
                PickDest::AttachToChosenActorSlots,
                true,
            );
            pick(
                b,
                Deck,
                CardFilter::BasicEnergyOfElement(Lightning),
                0,
                2,
                PickDest::AttachToChosenActorSlots,
                true,
            );
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.shuffle_deck(Actor);
            });
        });
    })?]);

    "51" stage1("Galvantula ex", Lightning, 260).ex().tera()
        .cats(&[ActiveAttackDamage, PreventBenchAttackDamage, EnergyRemoval, PlayRestrictionLock])
        .verified("Stage 1 Lightning Tera ex from Joltik (2 Prizes), 260 HP, weak Fighting, retreat 1. Lightning plus Colorless deals 110, or 220 if the defending Active is a Rule Box ex/V (no V is registered in Standard). Grass, Lightning, and Fighting deal 180, discard every attached Energy from the attacker, and lock the opponent out of playing Items next turn. Equivalent printings: https://limitlesstcg.com/cards/SCR/159, https://limitlesstcg.com/cards/SCR/168."),
        reprints [("SCR", "159"), ("SCR", "168")]
    => creature(Fighting, 1).evolves("Joltik").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 110, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: ACTIVE_EX,
                },
                |b| {
                    b.deal_active_damage(220);
                },
                |b| {
                    b.deal_active_damage(110);
                },
            );
        })?,
        attack(
            EnergyCost::triple(Grass, 1, Lightning, 1, Fighting, 1, 0),
            180,
            |b| {
                b.deal_active_damage(180)
                    .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false)
                    .add_seat_lock(EffectKind::ItemLock, DURING_OPP_NEXT_TURN);
            },
        )?,
    ]);

    "52" stage1("Charjabug", Lightning, 80).cats(&[DeckSearchAndShuffle])
        .verified("Stage 1 Lightning from Grubbin, 80 HP, weak Fighting, retreat 2. One Lightning searches the deck for up to three copies of the same species, places them directly onto the Bench (regardless of stage), and shuffles (no-op with empty deck or full Bench).")
    => creature(Fighting, 2).evolves("Grubbin").attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        0,
        |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        Deck,
                        CardFilter::SameSpeciesAsSource,
                        0,
                        3,
                        PickDest::ActorBenchAnyStage,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        },
    )?]);

    "54" basic("Togedemaru", Lightning, 80).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Lightning, 80 HP, weak Fighting, retreat 1. One Lightning deals 30 and Paralyzes the defending Active only when the attacker's owner has exactly one Prize left.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30)
                .when(Condition::OwnPrizesEqual(1), |b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                });
        },
    )?]);

    "55" basic("Zeraora", Lightning, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. Lightning plus Colorless deals 20 base plus 20 for each opposing Benched creature. Equivalent printing: https://limitlesstcg.com/cards/SCR/151."),
        reprints [("SCR", "151")]
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        20,
        |b| {
            b.deal_scaled_damage(
                20,
                20,
                DamageScale::BoardCount(Opponent, BoardFilter::BenchOnly),
                false,
            );
        },
    )?]);

    "56" basic("Pawmi", Lightning, 40).cats(&[BenchSnipeDamage])
        .verified("Basic Lightning, 40 HP, weak Fighting, retreat 1. One Lightning deals 20 damage to one chosen opposing creature (Weakness and Resistance apply only if Active; Bench shields apply).")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        0,
        |b| {
            b.bench_snipe_damage(20);
        },
    )?]);

    "57" basic("Slowpoke", Psychic, 80).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Dangle Tail costs one Colorless and returns exactly one Pokemon from the attacker's discard to hand when any is there. Tackle costs Psychic plus Colorless for 30. Darkness weakness, Fighting resistance, retreat 2.")
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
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
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 30)?,
    ]);

    "58" stage1("Slowking", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Evolves from Slowpoke. Psychic plus Colorless discards the top card of the user's deck and, if it is a non-Rule Box creature, lets the user execute any printed attack on that discarded card (including copy attacks). Two Psychic plus Colorless deal 120.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Slowpoke")
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                b.discard_top_deck(Actor, 1)
                    .copy_last_discarded_attack(CardFilter::NonRuleBoxCreature);
            })?,
            plain_attack(EnergyCost::single(Psychic, 2, 1), 120)?,
        ]);

    "59" basic("Mewtwo", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 130 HP, weak Darkness, resists Fighting, retreat 2. Two Psychic plus Colorless deal a flat 100.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 2, 1), 100)?]);

    "60" basic("Drifloon", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals 10 and reduces attack damage taken by the attacker by 10 (after Weakness and Resistance) during the opponent's next turn.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_p(), 10, |b| {
            b.deal_active_damage(10)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(10), DURING_OPP_NEXT_TURN);
        })?]);

    "61" stage1("Drifblim", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Drifloon, 130 HP, weak Darkness, resists Fighting, retreat 2. One Psychic deals 50 to the opposing Active per own Drifloon or Drifblim in play, then also deals 30 attack damage to each own Drifloon and Drifblim (Weakness and Resistance apply only if Active).")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Drifloon")
        .attacks(vec![attack(cost_p(), 0, |b| {
            let drif = BoardFilter::TwoSpecies(
                registry_species("Drifloon"),
                registry_species("Drifblim"),
            );
            b.deal_scaled_damage(0, 50, DamageScale::BoardCount(Actor, drif), false)
                .targeted_hits(TargetedHits {
                    seat: Actor,
                    filter: drif,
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

    "62" basic("Yamask", Psychic, 70).cats(&[PlaceDamageCounters])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 2. Two Psychic place 3 damage counters on one chosen opposing creature (respects effect shields and bench-counter Stadiums).")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 0, |b| {
            b.place_counters_on_chosen_opp_slot(3);
        })?]);

    "63" basic("Comfey", Psychic, 70).cats(&[DrawCards, CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Metal weakness, retreat 1. One Psychic: both seats draw three. One Psychic: 20, or 40 on a heads flip.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.draw(Actor, 3).draw(Opponent, 3);
        })?,
        attack(cost_p(), 20, |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(40);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
    ]);

    "64" basic("Milcery", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Metal, retreat 1. One Psychic deals a flat 20. Equivalent printing: https://limitlesstcg.com/cards/SCR/152."),
        reprints [("SCR", "152")]
    => creature(Metal, 1).attacks(vec![plain_attack(cost_p(), 20)?]);

    "66" basic("Fidough", Psychic, 60).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Metal, retreat 2. One Colorless searches the deck for up to one Basic creature, benches it, and shuffles (no-op with empty deck or full Bench). One Colorless deals 10.")
    => creature(Metal, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 1, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_c(1), 10)?,
    ]);

    "68" basic("Flittle", Psychic, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 50 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals a flat 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_p(), 10)?]);

    "69" stage1("Espathra", Psychic, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Flittle, 130 HP, weak Darkness, resists Fighting, retreat 1. One Psychic deals a flat 50.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Flittle")
        .attacks(vec![plain_attack(cost_p(), 50)?]);

    "70" basic("Greavard", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resists Fighting, retreat 3. Two Colorless deal 20. Psychic plus two Colorless deal 50.")
    => creature(Darkness, 3)
        .resist(Fighting)
        .attacks(vec![
            plain_attack(cost_c(2), 20)?,
            plain_attack(EnergyCost::single(Psychic, 1, 2), 50)?,
        ]);

    "72" basic("Cubone", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Fighting deals 30 to the opposing Active and 10 recoil attack damage to itself.")
    => creature(Grass, 1).attacks(vec![attack(cost_f(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "74" basic("Rhyhorn", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 100 HP, weak Grass, retreat 3. Fighting plus Colorless deal 50.")
    => creature(Grass, 3).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 50)?]);

    "75" stage1("Rhydon", Fighting, 140).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Fighting from Rhyhorn, 140 HP, weak Grass, retreat 4. Fighting plus two Colorless deal 80, then flip a coin; on heads discard 1 Energy card from the opposing Active (choosing type when multiple distinct Energy are attached).")
    => creature(Grass, 4)
        .evolves("Rhyhorn")
        .attacks(vec![attack(EnergyCost::single(Fighting, 1, 2), 80, |b| {
            b.deal_active_damage(80).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        })?]);

    "77" basic("Meditite", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. Distinct from ASC/103 and SCR/78. One Fighting deals 10.")
    => creature(Psychic, 1).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?]);

    "78" basic("Meditite", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. Distinct from ASC/103 and SCR/77. One Colorless heals 20 damage from the attacker. Fighting plus two Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/SCR/153."),
        reprints [("SCR", "153")]
    => creature(Psychic, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(20);
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 2), 50)?,
    ]);

    "79" stage1("Medicham", Fighting, 110).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Fighting from Meditite, 110 HP, weak Psychic, retreat 1. Distinct from ASC/104. One Fighting flips 2 coins and deals a single hit of 40 per heads (0 on double tails).")
    => creature(Psychic, 1)
        .evolves("Meditite")
        .attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 80, 40);
                },
                |b| {
                    flip_damage(b, 40, 0);
                },
            );
        })?]);

    "81" basic("Riolu", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting 70 HP, distinct from the MEG 76 and PRE 50 printings. Fighting plus Colorless attack for a flat 30. Weak Psychic, retreat 1.")
    => creature(Psychic, 1).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?]);

    "82" stage1("Lucario ex", Fighting, 250).ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting ex from Riolu (2 Prizes), 250 HP, weak Psychic, retreat 2. Fighting plus Colorless deal 50. Two Fighting plus Colorless deal 120.")
    => creature(Psychic, 2)
        .evolves("Riolu")
        .attacks(vec![
            plain_attack(EnergyCost::single(Fighting, 1, 1), 50)?,
            plain_attack(EnergyCost::single(Fighting, 2, 1), 120)?,
        ]);

    "83" basic("Mienfoo", Fighting, 60).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Basic Fighting, 60 HP, weak Psychic, retreat 1. One Fighting deals 10 and discards 1 random card from the opponent's hand (no-op if the opponent's hand is empty).")
    => creature(Psychic, 1).attacks(vec![attack(
        EnergyCost::single(Fighting, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .discard_random_hand(Opponent, 1);
        },
    )?]);

    "84" stage1("Mienshao", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Mienfoo, 90 HP, weak Psychic, retreat 1. One Fighting deals 30, or 90 when the opponent has 5 or fewer cards in hand.")
    => creature(Psychic, 1)
        .evolves("Mienfoo")
        .attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
            b.if_else(
                Condition::HandSize {
                    seat: Opponent,
                    cmp: Comparison::Lt,
                    n: 6,
                },
                |b| {
                    b.deal_active_damage(90);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?]);

    "85" basic("Pancham", Fighting, 70).cats(&[CoinFlipChance, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 2. Distinct from ASC/115. One Colorless flips a coin; heads Paralyzes the opposing Active. Two Colorless deal 20.")
    => creature(Psychic, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "87" basic("Crabrawler", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 90 HP, weak Psychic, retreat 3. Two Colorless deal 20. Three Colorless deal 50.")
    => creature(Psychic, 3).attacks(vec![
        plain_attack(cost_c(2), 20)?,
        plain_attack(cost_c(3), 50)?,
    ]);

    "90" basic("Koraidon", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 130 HP, weak Psychic, retreat 2. Distinct from 30C/86 and PBL/47. Two Fighting deal 50, or 120 when the opposing Active is a Rule Box Pokémon (Pokémon ex in the 2026-02 Standard pool).")
    => creature(Psychic, 2).attacks(vec![attack(
        EnergyCost::single(Fighting, 2, 0),
        50,
        |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        },
    )?]);

    "91" basic("Gulpin", Darkness, 70).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Darkness, 70 HP, weak Fighting, retreat 2. One Darkness deals 10. Two Darkness plus Colorless deal 30 and Poison the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/SCR/154."),
        reprints [("SCR", "154")]
    => creature(Fighting, 2).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        attack(EnergyCost::single(Darkness, 2, 1), 30, |b| {
            b.deal_active_damage(30)
                .apply_condition(Opponent, COND_POISONED);
        })?,
    ]);

    "93" stage1("Pangoro", Darkness, 140).cats(&[SwitchActive, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness from Pancham, 140 HP, weak Grass, retreat 3. One Darkness lets the actor switch 1 opposing Benched creature into the Active Spot (no-op with no Bench or when Active is effect-shielded). Two Darkness plus Colorless deal 160 and Confuse the attacker.")
    => creature(Grass, 3)
        .evolves("Pancham")
        .attacks(vec![
            attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                b.switch_active(Opponent);
            })?,
            attack(EnergyCost::single(Darkness, 2, 1), 160, |b| {
                b.deal_active_damage(160)
                    .apply_condition(Actor, COND_CONFUSED);
            })?,
        ]);

    "94" basic("Impidimp", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Colorless deals 10. Darkness plus two Colorless deal 40.")
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 40)?,
    ]);

    "95" stage1("Morgrem", Darkness, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Impidimp, 90 HP, weak Grass, retreat 1. Two Colorless deal 40. Darkness plus two Colorless deal 70.")
    => creature(Grass, 1)
        .evolves("Impidimp")
        .attacks(vec![
            plain_attack(cost_c(2), 40)?,
            plain_attack(EnergyCost::single(Darkness, 1, 2), 70)?,
        ]);

    "96" stage2("Grimmsnarl", Darkness, 170)
        .cats(&[SwitchActive, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Darkness from Morgrem, 170 HP, Grass weakness, retreat 3. Two Colorless force the opponent to swap their Active to the Bench (opponent chooses the replacement) and, only if that switch succeeded, deal 160 to the new Active. Darkness plus two Colorless deal 160 and discard 2 Energy units from this creature.")
    => creature(Grass, 3)
        .evolves("Morgrem")
        .attacks(vec![
            attack(cost_c(2), 0, |b| {
                b.switch_active_filtered(Opponent, Opponent, BoardFilter::Any)
                    .when(Condition::LastCountPositive, |b| {
                        b.deal_active_damage(160);
                    });
            })?,
            energy_discard_attack(EnergyCost::single(Darkness, 1, 2), 160, 2, None)?,
        ]);

    "97" basic("Bombirdier", Darkness, 100)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 100 HP, Grass weakness, retreat 1. Distinct from PBL 71. Darkness plus Colorless deal 70 and inflict 20 recoil damage on the attacker.")
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 1),
        70,
        |b| {
            b.deal_active_damage(70).self_attack_damage(20);
        },
    )?]);

    "98" basic("Jirachi", Metal, 80)
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Metal, 80 HP, Fire weakness, Grass resistance, retreat 1. One Colorless attaches a Basic Energy card from the discard pile to a chosen friendly Benched creature (no-op with no Bench or no discarded Basic Energy). Metal plus Colorless deal 30.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::HasBenchCreature(Actor), |b| {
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
                                false,
                            );
                        },
                    );
                });
            })?,
            plain_attack(EnergyCost::single(Metal, 1, 1), 30)?,
        ]);

    "99" basic("Klink", Metal, 60)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Metal, 60 HP, Fire weakness, Grass resistance, retreat 2. One Colorless draws 1 card. Two Colorless deal 20.")
    => creature(Fire, 2)
        .resist(Grass)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.draw(Actor, 1);
            })?,
            plain_attack(cost_c(2), 20)?,
        ]);

    "100" stage1("Klang", Metal, 90)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Klink, 90 HP, Fire weakness, Grass resistance, retreat 3. Two Colorless deal 60 and inflict 20 recoil damage on the attacker.")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Klink")
        .attacks(vec![attack(cost_c(2), 60, |b| {
            b.deal_active_damage(60).self_attack_damage(20);
        })?]);

    "101" stage2("Klinklang", Metal, 140)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Metal from Klang, 140 HP, Fire weakness, Grass resistance, retreat 3. Ability lets a copy in hand be benched directly once per turn while the opponent has any Stage 2 creature in play (not an evolution). Two Colorless deal 130 and discard all Energy attached to this creature.")
    => CardDraft {
        hand_bench_condition: Some(Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::Stage2,
        }),
        ..creature(Fire, 3)
            .resist(Grass)
            .evolves("Klang")
            .attacks(vec![attack(cost_c(2), 130, |b| {
                b.deal_active_damage(130)
                    .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
            })?])
    };

    "102" basic("Meltan", Metal, 60)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 60 HP, Fire weakness, Grass resistance, retreat 1. One Metal deals 10. Metal plus two Colorless deal 40.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![
            plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
            plain_attack(EnergyCost::single(Metal, 1, 2), 40)?,
        ]);

    "103" basic("Meltan", Metal, 70)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, Fire weakness, Grass resistance, retreat 1. One Metal searches the deck for up to 1 Tool card, reveals it into hand, and shuffles (no-op on empty deck). Metal plus Colorless deal 30.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![
            attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(b, Deck, CardFilter::Tool, 0, 1, ActorHand, true);
                    b.shuffle_deck(Actor);
                });
            })?,
            plain_attack(EnergyCost::single(Metal, 1, 1), 30)?,
        ]);

    "104" stage1("Melmetal", Metal, 160)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Meltan, 160 HP, Fire weakness, Grass resistance, retreat 3. Two Colorless deal 50. Metal plus two Colorless discard Tools attached to this creature before dealing 250; if it has no Tool attached, the attack does nothing (Standard limits each creature to one attached Tool).")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Meltan")
        .attacks(vec![
            plain_attack(cost_c(2), 50)?,
            attack(EnergyCost::single(Metal, 1, 2), 250, |b| {
                b.when(Condition::HostMatches(BoardFilter::HasTool), |b| {
                    b.slot_op(SlotTarget::Host, SlotAction::DiscardTool)
                        .deal_active_damage(250);
                });
            })?,
        ]);

    "105" stage1("Melmetal ex", Metal, 280).ex()
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Metal ex (2 Prizes) from Meltan, 280 HP, Fire weakness, Grass resistance, retreat 3. Two Metal plus two Colorless flip two coins and deal 100 damage per heads in a single hit (zero damage on double tails).")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Meltan")
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 2), 0, |b| {
            damage_per_heads(b, 2, 100);
        })?]);

    "106" basic("Duraludon", Metal, 130).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 130 HP. One-Metal attack for a flat 30. Two Metal plus one Colorless attack for 80 plus 10 per damage counter already on the attacker. Weak Fire, resists Grass, retreat 2."),
        reprints [("PRE", "69")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
        attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
            b.deal_scaled_damage(80, 10, DamageScale::HostDamageCounters, false);
        })?,
    ]);

    "108" basic("Varoom", Metal, 80)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 80 HP, Fire weakness, Grass resistance, retreat 2. Two Colorless deal 30.")
    => creature(Fire, 2)
        .resist(Grass)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "109" stage1("Revavroom", Metal, 150)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Varoom, 150 HP, Fire weakness, Grass resistance, retreat 2. Metal plus two Colorless deal 100.")
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Varoom")
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 2), 100)?]);

    "111" basic("Raging Bolt", Dragon, 130).traits(TRAIT_ANCIENT)
        .cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Lightning plus Fighting deals 30 per Energy unit attached to the attacker to one chosen opposing creature (Weakness and Resistance only on the Active). Lightning, Fighting, and Colorless deal 130.")
    => no_weakness(3).attacks(vec![
        attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: false,
                per_slot_coin: false,
                base: 0,
                per_unit: 30,
                scale: DamageScale::HostEnergyOfElement(None),
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            });
        })?,
        plain_attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 1), 130)?,
    ]);

    "112" basic("Tauros", Colorless, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Basic Colorless, 120 HP, Fighting weakness, retreat 2. Distinct from DLR 77. Three Colorless deal 70, then flip a coin; heads discards 1 Energy from the opposing Active.")
    => creature(Fighting, 2).attacks(vec![attack(cost_c(3), 70, |b| {
        b.deal_active_damage(70).on_heads(|b| {
            discard_opp_active_energy(b, false);
        });
    })?]);

    "113" basic("Eevee", Colorless, 60)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, Fighting weakness, retreat 1. Distinct from SFA 50, SSP 143, 30C 116/117, and DLR 78. One Colorless searches the deck for up to 1 Basic creature onto the Bench and shuffles (no-op on empty deck or full Bench). Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 1, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "114" basic("Hoothoot", Colorless, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. One Colorless: three coins, ten damage per heads.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 0, |b| {
            damage_per_heads(b, 3, 10)
        })?]);

    "115" stage1("Noctowl", Colorless, 100)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 from Hoothoot, 100 HP, Lightning weakness, Fighting resistance, retreat 1. Optional evolve-from-hand trigger gated on a friendly Tera creature in play: find zero to two Trainers, show them, take them, randomize the deck. Two Colorless for 60."),
        reprints [("PRE", "78"), ("SVP", "141")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Hoothoot")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Tera,
                },
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(b, Deck, CardFilter::AnyTrainer, 0, 2, ActorHand, true);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.shuffle_deck(Actor);
            });
        })?)
        .attacks(vec![plain_attack(cost_c(2), 60)?]);

    "116" basic("Glameow", Colorless, 60)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, Fighting weakness, retreat 1. One Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "117" stage1("Purugly", Colorless, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 1 Colorless from Glameow, 120 HP, Fighting weakness, retreat 1. Two Colorless deal 80, then flip a coin; heads prevents all damage from and effects of attacks done to this creature during the opponent's next turn.")
    => creature(Fighting, 1)
        .evolves("Glameow")
        .attacks(vec![attack(cost_c(2), 80, |b| {
            b.deal_active_damage(80).on_heads(|b| {
                b.apply_host_lock(
                    HostLockKind::PreventDamageAndEffects,
                    DURING_OPP_NEXT_TURN,
                );
            });
        })?]);

    "118" basic("Fan Rotom", Colorless, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Lightning weakness, Fighting resistance, retreat 1. On its owner's first turn only, an Ability finds up to three Colorless creatures of any Stage with printed HP of 100 or less, shows them, takes them, and randomizes the deck; one such Ability per turn across copies. One Colorless deals 70, but only while a Stadium is in play."),
        reprints [("ASC", "171"), ("ASC", "250"), ("PRE", "85")]
    => CardDraft {
        with_predicates: Some(fan_rotom_ability),
        ..creature(Element::Lightning, 1)
            .resist(Element::Fighting)
            .attacks(vec![attack(
                EnergyCost::colorless(1),
                ASSAULT_LANDING,
                |b| {
                    b.when(Condition::StadiumInPlay, |b| {
                        b.deal_active_damage(ASSAULT_LANDING);
                    });
                },
            )?])
    };

    "119" basic("Bouffalant", Colorless, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless, 100 HP, weak Fighting, retreat 2. While its owner has at least one other creature named Bouffalant in play (either printing), each of that owner's Basic Colorless creatures takes 60 less damage from opposing attacks after Weakness and Resistance; several copies reduce by 60 once. Three Colorless deal 130 and the attacker cannot attack during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/SVP/136."),
        reprints [("SVP", "136")]
    => CardDraft {
        with_predicates: Some(curly_wall),
        ..creature(Element::Fighting, 2).attacks(vec![attack(cost_c(3), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?])
    };

    "120" basic("Tornadus", Colorless, 110)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Basic Colorless, 110 HP, Lightning weakness, Fighting resistance, retreat 1. Two Colorless deal 50. Three Colorless deal 100 and reduce attack damage taken by this creature by 50 after Weakness and Resistance during the opponent's next turn.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            plain_attack(cost_c(2), 50)?,
            attack(cost_c(3), 100, |b| {
                b.deal_active_damage(100)
                    .apply_host_lock(HostLockKind::ReduceDamageTaken(50), DURING_OPP_NEXT_TURN);
            })?,
        ]);

    "121" basic("Fletchling", Colorless, 60)
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Colorless, 60 HP, Lightning weakness, Fighting resistance, retreat 1. Distinct from DLR 86. One Colorless deals 10, then forces the opponent to swap their Active to the Bench (opponent chooses the replacement; no-op with no Bench).")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 10, |b| {
            b.deal_active_damage(10)
                .when(Condition::HasBenchCreature(Opponent), |b| {
                    b.switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
                });
        })?]);

    "122" stage1("Fletchinder", Colorless, 90)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Fletchling, 90 HP, Lightning weakness, Fighting resistance, retreat 1. Distinct from DLR 87 and POR 13. Two Colorless deal 50.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Fletchling")
        .attacks(vec![plain_attack(cost_c(2), 50)?]);

    "124" basic("Wooloo", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless 70 HP. Two-Colorless attack for a flat 30, after which the attacker's player may choose to discard the Stadium in play. Weak Fighting, no Resistance, retreat 1.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 30, |b| {
        b.deal_active_damage(30)
            .when(Condition::StadiumInPlay, |b| {
                let keep = b.declare_label();
                let discard = b.declare_label();
                let done = b.declare_label();
                b.choose_mode_to(&[keep, discard])
                    .bind_label(keep)
                    .jump_to(done)
                    .bind_label(discard)
                    .discard_stadium()
                    .bind_label(done);
            });
    })?]);

    "125" stage1("Dubwool", Colorless, 130).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Colorless evolving from Wooloo, 130 HP, weak Fighting, retreat 2. Passive Ability subtracts 30 from incoming attack damage after Weakness and Resistance. Two Colorless deal 70 and let the attacker optionally discard the active Stadium.")
    => creature(Fighting, 2)
        .evolves("Wooloo")
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![attack(cost_c(2), 70, |b| {
            b.deal_active_damage(70)
                .when(Condition::StadiumInPlay, |b| {
                    let keep = b.declare_label();
                    let discard = b.declare_label();
                    let done = b.declare_label();
                    b.choose_mode_to(&[keep, discard])
                        .bind_label(keep)
                        .jump_to(done)
                        .bind_label(discard)
                        .discard_stadium()
                        .bind_label(done);
                });
        })?]);

    "126" basic("Lechonk", Colorless, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, weak Fighting, retreat 1. One Colorless deals 30.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 30)?]);

    "127" basic("Cyclizar", Colorless, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 110 HP, weak Fighting, retreat 1 (distinct from Dragon DLR 76). One Colorless deals 10; two Colorless deal 50.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(2), 50)?,
    ]);

    "131" stadium("Area Zero Underdepths").cats(&[ContinuousStatModifier])
        .draft("Stadium: a player with a Tera Pokemon in play may have 8 Benched Pokemon; excess is discarded down to 5 when that stops applying"),
        reprints [("PRE", "94"), ("SCR", "174")]
    => passive(PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 });

    "132" supporter("Briar").cats(&[PlayRestrictionLock])
        .verified_src(
            "https://limitlesstcg.com/cards/SCR/132; https://www.pokemon.com/uk/pokemon-tcg/pokemon-cards/series/sv07/163/",
            "Requires two opposing Prizes remaining. For this turn a friendly Tera attacker earns a bonus Prize when its damage knocks out the opposing Active. The attacker determines eligibility even when it borrows the attack.",
        ),
        reprints [("PRE", "100"), ("SCR", "163"), ("SCR", "171")]
    => trainer(|b| {
        b.precondition(Condition::OppPrizesEqual(2))
            .add_seat_lock(EffectKind::ExtraPrizeOnActiveKoIfTera, 1);
    })?;

    "133" supporter("Crispin").cats(&[DeckSearchAndShuffle])
        .verified("Supporter requiring a non-empty deck: searches the deck for up to 2 Basic Energy cards of different types, puts 1 into hand and attaches the other to a friendly creature (or puts the sole chosen card into hand), then shuffles. Equivalent printings: https://limitlesstcg.com/cards/PRE/105, https://limitlesstcg.com/cards/PRE/171, https://limitlesstcg.com/cards/SCR/164."),
        reprints [("PRE", "105"), ("PRE", "171"), ("SCR", "164")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .pick_from_zone(
                Actor,
                PickZone::Deck,
                CardFilter::BasicEnergy,
                0,
                2,
                true,
                PickDest::SplitHandAndAttach,
                true,
            )
            .shuffle_deck(Actor);
    })?;

    "135" item("Glass Trumpet").cats(&[DiscardRecovery])
        .verified("Item, playable only while its user has a Tera creature in play. Pick 1 or 2 different Benched Colorless creatures of the user and attach one Basic Energy card from the user's discard pile to each. Aliases ASC/189, ASC/260, PRE/110 checked identical."),
        reprints [("ASC", "189"), ("ASC", "260"), ("PRE", "110")]
    => trainer(|b| {
        // A card that would do nothing cannot be played: besides the printed
        // Tera gate, require a legal target and a Basic Energy to attach.
        b.preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Tera,
            },
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::BenchOfElement(Element::Colorless),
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
            BoardFilter::BenchOfElement(Element::Colorless),
            1,
            2,
            0,
            false,
            0,
        );
    })?;

    "136" stadium("Grand Tree").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("Once per player's turn, search for a Stage 1 for an eligible Basic. A successful evolution permits a second search for its Stage 2 on the same slot. Shuffle once at the end.")
    => stadium_draft(|b| {
        b.precondition(Condition::CanSearchAndEvolveFromDeck)
            .search_and_evolve_from_deck();
    })?;

    "137" tool("Gravity Gemstone").cats(&[ContinuousStatModifier])
        .verified("An attachment on either Active raises each Active's Retreat Cost by one Colorless Energy.")
    => passive(PassiveEffect::RetreatCostIncreaseWhileActive {
        amount: 1,
        both_actives: true,
    });

    "142" tool("Sparkling Crystal").ace_spec().cats(&[ContinuousStatModifier])
        .verified("ACE SPEC Tool. A Tera host's attacks need one fewer Energy of any type."),
        reprints [("PRE", "129")]
    => CardDraft::default().gated_passive(
        Some(Condition::HostMatches(BoardFilter::Tera)),
        PassiveEffect::AttackCostModifier {
            scope: CostScope::Host,
            colorless_delta: 0,
            any_type_reduction: 1,
            ignore_colorless: false,
        },
    );

    "143" basic("Bulbasaur", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2 (distinct from MEG 1). Grass plus Colorless deals 20 and heals 20 on the attacker.")
    => creature(Fire, 2).attacks(vec![attack(EnergyCost::single(Grass, 1, 1), 20, |b| {
        b.deal_active_damage(20).heal_active(20);
    })?]);

    "175" tool("Bravery Charm").cats(&[ContinuousStatModifier])
        .verified("Tool: raises the attached host's maximum HP by 50 while the host is a Basic creature.")
    => CardDraft::default().gated_passive(
        Some(Condition::HostMatches(BoardFilter::Basic)),
        PassiveEffect::MaxHpBonus { amount: 50 },
    );
}
const ASSAULT_LANDING: u16 = 70;

/// Global named once-per-turn group for every "Fan Call" Ability (bits 0, 1, 4, 9, 10 are taken).
pub(super) const FAN_CALL_GROUP_BIT: u8 = 11;

const FAN_CALL_MAX: u8 = 3;

const FAN_CALL_MAX_HP: u16 = 100;

/// Colorless creature card of any Stage with printed HP at most 100.
fn fan_call_targets(predicates: &mut Predicates) -> Result<CardFilter, BuildError> {
    predicates
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            element: Some(Element::Colorless),
            max_hp: Some(FAN_CALL_MAX_HP),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

fn fan_rotom_ability(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let targets = fan_call_targets(predicates)?;
    let mut b = ProgramBuilder::new();
    b.preconditions([Condition::FirstTurnOnly, Condition::DeckNonEmpty(Actor)])
        .pick_from_zone(
            Actor,
            PickZone::Deck,
            targets,
            0,
            FAN_CALL_MAX,
            false,
            PickDest::ActorHand,
            true,
        )
        .shuffle_deck(Actor);
    draft.ability = Some(AbilityDraft {
        named_group_bit: Some(FAN_CALL_GROUP_BIT),
        unlimited_per_turn: false,
        requires_opp_ko_last_turn: false,
        program: b.build_with_predicates(predicates)?,
    });
    Ok(draft)
}

/// Curly Wall: Basic Colorless allies take 60 less while another Bouffalant is in play.
fn curly_wall(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let basic_colorless = slot_pred(
        preds,
        SlotPred {
            stage_mask: 1 << Stage::Basic as u8,
            element: Some(Element::Colorless),
            ..SlotPred::default()
        },
    )?;
    let bouffalant = BoardFilter::HasSpecies(registry_species("Bouffalant"));
    Ok(draft.gated_passive(
        Some(Condition::BoardCountAtLeast {
            seat: Actor,
            filter: bouffalant,
            min: 2,
        }),
        PassiveEffect::DamageReductionForOwnBoardFilter {
            filter: basic_colorless,
            amount: 60,
        },
    ))
}

/// `SCR/7` Carnivine — Loom Over: 130 minus 10 per damage counter on the attacker, clamped to 0.
fn scr_7_loom_over(b: &mut ProgramBuilder) {
    let done = b.declare_label();
    let labels: Vec<_> = (1u8..=12).map(|_| b.declare_label()).collect();
    b.jump_if_to(Condition::HostDamageCountersAtLeast(13), done);
    for (counters, &lbl) in (1u8..=12).rev().zip(labels.iter().rev()) {
        b.jump_if_to(Condition::HostDamageCountersAtLeast(counters), lbl);
    }
    b.deal_active_damage(130).jump_to(done);
    for (counters, &lbl) in (1u8..=12).zip(labels.iter()) {
        b.bind_label(lbl);
        b.deal_active_damage(130 - u16::from(counters) * 10);
        if counters < 12 {
            b.jump_to(done);
        }
    }
    b.bind_label(done);
}
