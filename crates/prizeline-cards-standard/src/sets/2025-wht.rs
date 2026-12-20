//! `WHT`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, ability, attack, cost_c,
    pick, plain_attack,
};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, EffectKind, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat,
};

define_set! {
    "WHT";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Hand};
        use RelSeat::Actor;
    }

    "1" basic("Sewaddle", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Grass deals 20. Equivalent printing: https://limitlesstcg.com/cards/WHT/87."),
        reprints [("WHT", "87")]
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "2" stage1("Swadloon", Grass, 80).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass evolving from Sewaddle, 80 HP, weak Fire, retreat 2. Once per turn per copy, removes 20 damage from its owner's damaged Active creature. Grass plus Colorless deals 40. Equivalent printing: https://limitlesstcg.com/cards/WHT/88."),
        reprints [("WHT", "88")]
    => creature(Fire, 2)
        .evolves("Sewaddle")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::OwnActiveMatches(BoardFilter::Damaged))
                .heal_active(20);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 40)?]);

    "3" stage2("Leavanny", Grass, 130).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Stage 2 Grass evolving from Swadloon, 130 HP, weak Fire, retreat 1. One Colorless heals 100 damage from every friendly Basic creature. Grass plus Colorless deals 90, or 130 on heads. Equivalent printing: https://limitlesstcg.com/cards/WHT/89."),
        reprints [("WHT", "89")]
    => creature(Fire, 1)
        .evolves("Swadloon")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.heal_board_filtered(BoardFilter::Basic, 100);
            })?,
            attack(EnergyCost::single(Grass, 1, 1), 90, |b| {
                flip_damage(b, 130, 90);
            })?,
        ]);

    "4" basic("Cottonee", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Grass deals 10 and removes 10 damage from the attacker. Equivalent printing: https://limitlesstcg.com/cards/WHT/90."),
        reprints [("WHT", "90")]
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.deal_active_damage(10)
            .slot_op(SlotTarget::Host, SlotAction::Heal(10));
    })?]);

    "6" basic("Deerling", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. Two Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/91."),
        reprints [("WHT", "91")]
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "7" stage1("Sawsbuck", Grass, 130).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 1 Grass evolving from Deerling, 130 HP, weak Fire, retreat 2. Two Colorless deal 50 and force the opponent to promote a Benched creature of their choice into the Active Spot. Grass plus two Colorless deal 100. Equivalent printing: https://limitlesstcg.com/cards/WHT/92."),
        reprints [("WHT", "92")]
    => creature(Fire, 2)
        .evolves("Deerling")
        .attacks(vec![
            attack(cost_c(2), 50, |b| {
                b.deal_active_damage(50).switch_active_filtered(
                    Opponent,
                    Opponent,
                    BoardFilter::BenchOnly,
                );
            })?,
            plain_attack(EnergyCost::single(Grass, 1, 2), 100)?,
        ]);

    "9" stage1("Accelgor", Grass, 100).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Grass evolving from Shelmet, 100 HP, weak Fire, retreat 1. One Grass deals 50, then heads discards one Energy from the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/WHT/94."),
        reprints [("WHT", "94")]
    => creature(Fire, 1)
        .evolves("Shelmet")
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 50, |b| {
            b.deal_active_damage(50).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        })?]);

    "11" basic("Tepig", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire deals 10; two Fire deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/96."),
        reprints [("WHT", "96")]
    => creature(Water, 1).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Fire, 2, 0), 30)?,
    ]);

    "12" stage1("Pignite", Fire, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire evolving from Tepig, 110 HP, weak Water, retreat 3. One Fire deals 30; two Fire plus Colorless deal 80. Equivalent printing: https://limitlesstcg.com/cards/WHT/97."),
        reprints [("WHT", "97")]
    => creature(Water, 3)
        .evolves("Tepig")
        .attacks(vec![
            plain_attack(EnergyCost::single(Fire, 1, 0), 30)?,
            plain_attack(EnergyCost::single(Fire, 2, 1), 80)?,
        ]);

    "13" stage2("Emboar", Fire, 180).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Fire evolving from Pignite, 180 HP, weak Water, retreat 4. Ability with no per-turn limit attaches a Basic Fire Energy from hand to any friendly creature. Three Fire plus Colorless deal 120. Equivalent printing: https://limitlesstcg.com/cards/WHT/98."),
        reprints [("WHT", "98")]
    => creature(Water, 4)
        .evolves("Pignite")
        .ability(AbilityDraft {
            unlimited_per_turn: true,
            ..ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::BasicEnergyOfElement(Fire),
                    min: 1,
                });
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::BasicEnergyOfElement(Fire),
                    1,
                    1,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::Any),
                    true,
                );
            })?
        })
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 3, 1), 120)?]);

    "14" basic("Pansear", Fire, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless draws a card. Two Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/99."),
        reprints [("WHT", "99")]
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(cost_c(2), 30)?,
    ]);

    "15" stage1("Simisear", Fire, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire evolving from Pansear, 100 HP, weak Water, retreat 1. Two Colorless deal 70. Equivalent printing: https://limitlesstcg.com/cards/WHT/100."),
        reprints [("WHT", "100")]
    => creature(Water, 1)
        .evolves("Pansear")
        .attacks(vec![plain_attack(cost_c(2), 70)?]);

    "17" stage1("Lampent", Fire, 80).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fire evolving from Litwick, 80 HP, weak Water, retreat 1. One Fire deals 50 and discards one Energy card from the attacker. Equivalent printing: https://limitlesstcg.com/cards/WHT/102."),
        reprints [("WHT", "102")]
    => creature(Water, 1)
        .evolves("Litwick")
        .attacks(vec![energy_discard_attack(EnergyCost::single(Fire, 1, 0), 50, 1, None)?]);

    "18" stage2("Chandelure", Fire, 150).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Fire evolving from Lampent, 150 HP, weak Water, retreat 2. One Fire deals 50, or 150 with ten or more Basic Fire Energy cards in its owner's discard. Two Fire deal 180 and discard every Energy attached to the attacker. Equivalent printing: https://limitlesstcg.com/cards/WHT/103."),
        reprints [("WHT", "103")]
    => creature(Water, 2)
        .evolves("Lampent")
        .attacks(vec![
            attack(EnergyCost::single(Fire, 1, 0), 50, |b| {
                b.if_else(
                    discarded(CardFilter::BasicEnergyOfElement(Fire), WHT_18_FIRE_DISCARD_MIN),
                    |b| {
                        b.deal_active_damage(150);
                    },
                    |b| {
                        b.deal_active_damage(50);
                    },
                );
            })?,
            attack(EnergyCost::single(Fire, 2, 0), 180, |b| {
                b.deal_active_damage(180)
                    .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false);
            })?,
        ]);

    "19" basic("Heatmor", Fire, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 120 HP, weak Water, retreat 2. One Fire searches the deck for up to three Fire creatures and/or Basic Fire Energy cards, reveals them to hand, and shuffles (no search or shuffle when the deck is empty). Two Fire deal 60. Equivalent printing: https://limitlesstcg.com/cards/WHT/104."),
        reprints [("WHT", "104")]
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::CreatureOrBasicEnergyOfElement(Fire),
                    0,
                    WHT_19_MAX_PICKS,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 2, 0), 60)?,
    ]);

    "20" basic("Reshiram ex", Fire, 230).ex().cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified_src("limitless:WHT/20; https://compendium.pokegym.net/ruling/2002/", "Basic Fire ex (two Prizes), 230 HP, weak Water, retreat 2. Two Colorless deal 50. Two Fire plus Colorless declare one attached Energy before damage, deal 130 plus 50 for each Prize card the opponent has taken, and discard that Energy after the hit resolves. Equivalent printings: https://limitlesstcg.com/cards/WHT/158, https://limitlesstcg.com/cards/WHT/166, https://limitlesstcg.com/cards/WHT/173."),
        reprints [("WHT", "158"), ("WHT", "166"), ("WHT", "173")]
    => creature(Water, 2).attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Fire, 2, 1), 130, |b| {
            let done = b.declare_label();
            for remaining in 1..=5u8 {
                let taken = u16::from(6 - remaining);
                b.when(Condition::OppPrizesEqual(remaining), |b| {
                    b.hit_with_energy_discard(130 + 50 * taken, 1, None, false)
                        .jump_to(done);
                });
            }
            b.hit_with_energy_discard(130, 1, None, false)
                .bind_label(done);
        })?,
    ]);

    "21" basic("Oshawott", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. One Water deals 10; two Water deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/105."),
        reprints [("WHT", "105")]
    => creature(Lightning, 1).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
    ]);

    "22" stage1("Dewott", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Oshawott, 100 HP, weak Lightning, retreat 1. One Water deals 30 per Energy unit attached to the attacker. Equivalent printing: https://limitlesstcg.com/cards/WHT/106."),
        reprints [("WHT", "106")]
    => creature(Lightning, 1)
        .evolves("Oshawott")
        .attacks(vec![attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::HostEnergyOfElement(None), false);
        })?]);

    "23" stage2("Samurott", Water, 160).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 2 Water from Dewott, 160 HP, weak Lightning, retreat 2. Once-per-turn Ability switches own Active with a chosen Benched creature, then forces the opponent to switch their Active with a Benched creature of their choice. One Water deals 30 plus 50 per attached Energy unit. Equivalent printing: https://limitlesstcg.com/cards/WHT/107."),
        reprints [("WHT", "107")]
    => creature(Lightning, 2)
        .evolves("Dewott")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Actor))
                .switch_active_filtered(Actor, Actor, BoardFilter::BenchOnly)
                .when(Condition::LastCountPositive, |b| {
                    b.switch_active_filtered(Opponent, Opponent, BoardFilter::BenchOnly);
                });
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
            b.deal_scaled_damage(30, 50, DamageScale::HostEnergyOfElement(None), false);
        })?]);

    "24" basic("Basculin", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 90 HP, weak Lightning, retreat 1. One Colorless deals 10. One Water deals 50 only if the opposing Active already has at least one damage counter on it before damage is dealt. Equivalent printing: https://limitlesstcg.com/cards/WHT/108."),
        reprints [("WHT", "108")]
    => creature(Lightning, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(EnergyCost::single(Water, 1, 0), 50, |b| {
            b.when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        })?,
    ]);

    "27" basic("Vanillite", Water, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Water, 60 HP, weak Metal, retreat 1. One Colorless deals 10. Water plus Colorless flips a coin and deals a single hit of 40 on heads or 20 on tails. Equivalent printing: https://limitlesstcg.com/cards/WHT/111."),
        reprints [("WHT", "111")]
    => creature(Metal, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(EnergyCost::single(Water, 1, 1), 20, |b| {
            flip_damage(b, 40, 20);
        })?,
    ]);

    "28" stage1("Vanillish", Water, 90)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Water from Vanillite, 90 HP, weak Metal, retreat 2. Two Colorless deal 30. Water plus two Colorless deal 50 and flip a coin; heads Paralyzes the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/WHT/112."),
        reprints [("WHT", "112")]
    => creature(Metal, 2)
        .evolves("Vanillite")
        .attacks(vec![
            plain_attack(cost_c(2), 30)?,
            attack(EnergyCost::single(Water, 1, 2), 50, |b| {
                b.deal_active_damage(50).on_heads(|b| {
                    b.apply_condition(Opponent, COND_PARALYZED);
                });
            })?,
        ]);

    "29" stage2("Vanilluxe", Water, 150)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 2 Water from Vanillish, 150 HP, weak Metal, retreat 2. Two Colorless deal 60. Water plus two Colorless flip 2 coins, deal a single hit of 90 per heads, and Paralyze the opposing Active if at least one coin is heads. Equivalent printing: https://limitlesstcg.com/cards/WHT/113."),
        reprints [("WHT", "113")]
    => creature(Metal, 2)
        .evolves("Vanillish")
        .attacks(vec![
            plain_attack(cost_c(2), 60)?,
            attack(EnergyCost::single(Water, 1, 2), 0, |b| {
                b.coin_flip(
                    |b| {
                        flip_damage(b, 180, 90);
                        b.apply_condition(Opponent, COND_PARALYZED);
                    },
                    |b| {
                        b.on_heads(|b| {
                            b.deal_active_damage(90)
                                .apply_condition(Opponent, COND_PARALYZED);
                        });
                    },
                );
            })?,
        ]);

    "30" basic("Keldeo ex", Water, 210).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Water ex, 210 HP, 2 Prizes, weak Lightning, retreat 2. Water plus Colorless deal 120 if it moved from Bench to Active this turn, else 30. Water plus two Colorless deal 120 ignoring effects on the opposing Active while still applying Weakness and Resistance. Equivalent printings: https://limitlesstcg.com/cards/WHT/159, https://limitlesstcg.com/cards/WHT/167."),
        reprints [("WHT", "159"), ("WHT", "167")]
    => creature(Lightning, 2).attacks(vec![
        attack(EnergyCost::single(Water, 1, 1), 30, |b| {
            b.if_else(
                Condition::HostMovedToActiveThisTurn,
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        attack(EnergyCost::single(Water, 1, 2), 120, |b| {
            b.deal_active_damage_opts(120, true, true, true);
        })?,
    ]);

    "31" basic("Blitzle", Lightning, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 60 HP, weak Fighting, retreat 1. One Colorless deals 10. Lightning plus Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/114."),
        reprints [("WHT", "114")]
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?,
    ]);

    "32" stage1("Zebstrika", Lightning, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Lightning from Blitzle, 120 HP, weak Fighting, retreat 1. One Colorless deals 30. Two Lightning plus Colorless deal 100 to the opposing Active and 30 to one chosen opposing Benched creature without applying Weakness or Resistance. Equivalent printing: https://limitlesstcg.com/cards/WHT/115."),
        reprints [("WHT", "115")]
    => creature(Fighting, 1)
        .evolves("Blitzle")
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            attack(EnergyCost::single(Lightning, 2, 1), 100, |b| {
                b.deal_active_damage(100).when(
                    Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::BenchOnly,
                    },
                    |b| {
                        b.bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
                    },
                );
            })?,
        ]);

    "33" basic("Joltik", Lightning, 40).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Lightning, 40 HP, weak Fighting, retreat 1. One Lightning flips a coin; heads deals 30 and tails does nothing. Equivalent printing: https://limitlesstcg.com/cards/WHT/116."),
        reprints [("WHT", "116")]
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        30,
        |b| {
            flip_damage(b, 30, 0);
        },
    )?]);

    "34" stage1("Galvantula", Lightning, 90).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified_src("limitless:WHT/34; https://compendium.pokegym.net/ruling/521/; https://compendium.pokegym.net/ruling/2002/", "Stage 1 Lightning from Joltik, 90 HP, weak Fighting, retreat 1. One Lightning deals 50 per attached Energy card providing Lightning (modifiers on those Energy cards apply during damage) and then discards all attached Energy cards providing Lightning from Galvantula. Equivalent printing: https://limitlesstcg.com/cards/WHT/117."),
        reprints [("WHT", "117")]
    => creature(Fighting, 1)
        .evolves("Joltik")
        .attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::HostEnergyCardsProviding(Lightning), false)
                .move_host_energy(
                    0,
                    ANY_AMOUNT,
                    CardFilter::EnergyProviding(Lightning),
                    false,
                    false,
                );
        })?]);

    "35" basic("Stunfisk", Lightning, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 110 HP, weak Fighting, retreat 2. One Colorless deals 40 if it has any Fighting Energy attached, else 20. Lightning plus Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/WHT/118."),
        reprints [("WHT", "118")]
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.if_else(
                Condition::HostHasEnergy(Fighting),
                |b| {
                    b.deal_active_damage(40);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 50)?,
    ]);

    "36" basic("Woobat", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Lightning, resist Fighting, retreat 1. One Colorless deals 10. Equivalent printing: https://limitlesstcg.com/cards/WHT/119."),
        reprints [("WHT", "119")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "37" stage1("Swoobat", Psychic, 90).cats(&[SelfBounceOrShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Woobat, 90 HP, weak Lightning, resist Fighting, retreat 1. One Colorless returns one chosen friendly Benched creature and all attached cards to hand. Two Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/WHT/120."),
        reprints [("WHT", "120")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Woobat")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.bounce_slots(Actor, BoardFilter::BenchOnly, 1, false, false);
            })?,
            plain_attack(cost_c(2), 50)?,
        ]);

    "38" basic("Sigilyph", Psychic, 120).cats(&[ContinuousStatModifier, BenchSnipeDamage])
        .verified("Basic Psychic, 120 HP, weak Lightning, resist Fighting, retreat 1. One Colorless cuts incoming attack damage by 40 after Weakness and Resistance during the next opposing turn. Psychic plus two Colorless deal 70 to any chosen opposing creature ignoring Weakness and Resistance while still respecting protective effects. Equivalent printing: https://limitlesstcg.com/cards/WHT/121."),
        reprints [("WHT", "121")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.apply_host_lock(HostLockKind::ReduceDamageTaken(40), DURING_OPP_NEXT_TURN);
            })?,
            attack(EnergyCost::single(Psychic, 1, 2), 0, |b| {
                b.targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    picks: 1,
                    distinct: true,
                    all_matching: false,
                    per_slot_coin: false,
                    base: 70,
                    per_unit: 0,
                    scale: DamageScale::None,
                    kind: HitKind::Damage {
                        apply_wr: false,
                        ignore_effects: false,
                    },
                });
            })?,
        ]);

    "39" basic("Yamask", Psychic, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Psychic, 70 HP, weak Darkness, resist Fighting, retreat 2. Psychic plus Colorless flip a coin and deal a single hit of 40 on heads or 20 on tails. Equivalent printing: https://limitlesstcg.com/cards/WHT/122."),
        reprints [("WHT", "122")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 20, |b| {
            flip_damage(b, 40, 20);
        })?]);

    "41" basic("Gothita", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resist Fighting, retreat 1. One Psychic deals 20. Equivalent printing: https://limitlesstcg.com/cards/WHT/124."),
        reprints [("WHT", "124")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 0), 20)?]);

    "44" basic("Frillish", Psychic, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its attack hits for 20 and stops the opponent from playing Item cards from hand during their next turn. Printed Fighting resistance is -30. Equivalent printing: https://limitlesstcg.com/cards/WHT/126."),
        reprints [("WHT", "126")]
    => creature(Darkness, 3).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 0),
        20,
        |b| {
            b.deal_active_damage(20)
                .add_seat_lock(EffectKind::ItemLock, 2);
        },
    )?]);

    "45" stage1("Jellicent ex", Psychic, 270).ex().cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its Active ability bars opposing hand plays of Items and Tools. Two surplus Energy units increase its attack from 80 to 160."),
        reprints [("WHT", "160"), ("WHT", "168")]
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Frillish")
        .passive(PassiveEffect::LockOppItemsAndToolsWhileActive)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 80, |b| {
            b.if_else(
                Condition::HostExtraEnergyAtLeast(2),
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?]);

    "49" basic("Sawk", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 110 HP, weak Psychic, retreat 1. One Fighting deals 30. Another one-Fighting attack deals 90 only against an opposing Active ex (no effect otherwise), ignoring Weakness and Resistance. Equivalent printing: https://limitlesstcg.com/cards/WHT/130."),
        reprints [("WHT", "130")]
    => creature(Psychic, 1).attacks(vec![
        plain_attack(cost_f(1), 30)?,
        attack(cost_f(1), 90, |b| {
            b.when(Condition::OppActiveHasRuleBox, |b| {
                b.deal_active_damage_opts(90, false, false, false);
            });
        })?,
    ]);

    "52" basic("Mienfoo", Fighting, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 60 HP, weak Psychic, retreat 1. One Fighting deals 20. Equivalent printing: https://limitlesstcg.com/cards/WHT/133."),
        reprints [("WHT", "133")]
    => creature(Psychic, 1).attacks(vec![plain_attack(cost_f(1), 20)?]);

    "53" stage1("Mienshao", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Mienfoo, 100 HP, weak Psychic, retreat 1. One Fighting deals 40. Two Fighting deal 80 ignoring Resistance while keeping Weakness. Equivalent printing: https://limitlesstcg.com/cards/WHT/134."),
        reprints [("WHT", "134")]
    => creature(Psychic, 1).evolves("Mienfoo").attacks(vec![
        plain_attack(cost_f(1), 40)?,
        attack(cost_f(2), 80, |b| {
            b.deal_active_damage_opts(80, true, false, false);
        })?,
    ]);

    "54" basic("Terrakion", Fighting, 140).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 140 HP, weak Grass, retreat 3. Fighting plus Colorless deals 50, or 130 when a friendly creature was Knocked Out by attack damage during the opponent's previous turn. Two Fighting plus Colorless deal 100. Equivalent printing: https://limitlesstcg.com/cards/WHT/135."),
        reprints [("WHT", "135")]
    => creature(Grass, 3).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 1), 50, |b| {
            b.if_else(
                Condition::OppAttackDamageKoLastTurn,
                |b| {
                    b.deal_active_damage(130);
                },
                |b| {
                    b.deal_active_damage(50);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 1), 100)?,
    ]);

    "55" basic("Purrloin", Darkness, 60).cats(&[DeckSearchAndShuffle])
        .verified("Basic Darkness, 60 HP, weak Grass, retreat 1. One Darkness searches the deck for up to 3 Darkness creatures, reveals them, puts them into hand, and shuffles (no-op if deck is empty). Equivalent printing: https://limitlesstcg.com/cards/WHT/136."),
        reprints [("WHT", "136")]
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            pick(
                b,
                Deck,
                CardFilter::CreatureOfElement(Darkness),
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        });
    })?]);

    "56" stage1("Liepard", Darkness, 110).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 1 Darkness from Purrloin, 110 HP, weak Grass, retreat 1. One Darkness deals 50 and discards one uniformly random card from the opponent's hand. Equivalent printing: https://limitlesstcg.com/cards/WHT/137."),
        reprints [("WHT", "137")]
    => creature(Grass, 1).evolves("Purrloin").attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 0),
        50,
        |b| {
            b.deal_active_damage(50).discard_random_hand(Opponent, 1);
        },
    )?]);

    "57" basic("Scraggy", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 10. Two Darkness deal 30. Equivalent printing: https://limitlesstcg.com/cards/WHT/138."),
        reprints [("WHT", "138")]
    => creature(Grass, 1).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 2, 0), 30)?,
    ]);

    "58" stage1("Scrafty", Darkness, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Scraggy, 120 HP, weak Grass, retreat 2. Two Darkness flip one fair coin per friendly Darkness creature in play and deal 60 per heads as a single Active hit. Equivalent printing: https://limitlesstcg.com/cards/WHT/139."),
        reprints [("WHT", "139")]
    => creature(Grass, 2).evolves("Scraggy").attacks(vec![attack(
        EnergyCost::single(Darkness, 2, 0),
        0,
        wht_58_ruffians_attack,
    )?]);

    "59" basic("Trubbish", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Fighting, retreat 2. One Darkness deals 10. Darkness plus Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/WHT/140."),
        reprints [("WHT", "140")]
    => creature(Fighting, 2).attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "60" stage1("Garbodor", Darkness, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness from Trubbish, 140 HP, weak Fighting, retreat 3. One Darkness deals 40. Two Darkness plus Colorless deal 120 and Poison the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/WHT/141."),
        reprints [("WHT", "141")]
    => creature(Fighting, 3).evolves("Trubbish").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 40)?,
        attack(EnergyCost::single(Darkness, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_condition(Opponent, COND_POISONED);
        })?,
    ]);

    "61" basic("Zorua", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 30 and deals 10 recoil damage to itself. Equivalent printing: https://limitlesstcg.com/cards/WHT/142."),
        reprints [("WHT", "142")]
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "62" stage1("Zoroark", Darkness, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Zorua, 120 HP, weak Grass, retreat 1. One Darkness deals 30 per opposing Benched creature. Three Colorless copy one chosen attack of the opposing Active without paying its cost. Equivalent printing: https://limitlesstcg.com/cards/WHT/143."),
        reprints [("WHT", "143")]
    => creature(Grass, 1).evolves("Zorua").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::BoardCount(Opponent, BoardFilter::BenchOnly),
                false,
            );
        })?,
        attack(cost_c(3), 0, |b| {
            b.copy_opp_attack(BoardFilter::ActiveOnly);
        })?,
    ]);

    "63" basic("Vullaby", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Lightning, resists Fighting, retreat 1. One Colorless deals 10. Equivalent printing: https://limitlesstcg.com/cards/WHT/144."),
        reprints [("WHT", "144")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "64" stage1("Mandibuzz", Darkness, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Vullaby, 110 HP, weak Lightning, resists Fighting, retreat 1. Once-per-turn Ability (requires opposing Bench space and non-empty opposing hand): reveal the opposing hand and put one Basic creature with 70 HP or less found there onto the opposing Bench (mandatory if any matches). Three Colorless deal 90. Equivalent printing: https://limitlesstcg.com/cards/WHT/145."),
        reprints [("WHT", "145")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Vullaby")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchSpace(Opponent))
                .precondition(Condition::HandNonEmpty(Opponent))
                .with_revealed_opp_hand(|b| {
                    b.pick_from_zone(
                        Opponent,
                        Hand,
                        CardFilter::BasicCreature { max_hp: Some(70) },
                        1,
                        1,
                        false,
                        PickDest::ZoneOwnerBench,
                        true,
                    );
                });
        })?)
        .attacks(vec![plain_attack(cost_c(3), 90)?]);

    "65" basic("Deino", Darkness, 80).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Darkness, 80 HP, weak Grass, retreat 2. Two Colorless deal 20 and flip a coin to Paralyze the opposing Active on heads. Darkness plus two Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/WHT/146."),
        reprints [("WHT", "146")]
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(2), 20, |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 50)?,
    ]);

    "66" stage1("Zweilous", Darkness, 110).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Deino, 110 HP, weak Grass, retreat 3. Two Colorless flip 2 coins and deal 40 per heads as a single Active hit. Two Darkness plus two Colorless deal 100. Equivalent printing: https://limitlesstcg.com/cards/WHT/147."),
        reprints [("WHT", "147")]
    => creature(Grass, 3).evolves("Deino").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 80, 40);
                },
                |b| {
                    flip_damage(b, 40, 0);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 2), 100)?,
    ]);

    "68" basic("Ferroseed", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, weak Fire, resists Grass, retreat 2. One Metal deals 10. Metal plus two Colorless deal 40. Equivalent printing: https://limitlesstcg.com/cards/WHT/148."),
        reprints [("WHT", "148")]
    => creature(Fire, 2)
        .resist(Grass)
        .attacks(vec![
            plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
            plain_attack(EnergyCost::single(Metal, 1, 2), 40)?,
        ]);

    "69" stage1("Ferrothorn", Metal, 140)
        .cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 1 Metal evolving from Ferroseed, 140 HP, weak Fire, resists Grass, retreat 3. One Metal deals 20 times the host's attached Energy units to one chosen opposing creature, applying Weakness and Resistance only on the Active. One Metal plus three Colorless deal 130. Same mechanics: https://limitlesstcg.com/cards/WHT/149."),
        reprints [("WHT", "149")]
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Ferroseed")
        .attacks(vec![
            attack(EnergyCost::single(Metal, 1, 0), 0, |b| {
                b.targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    picks: 1,
                    distinct: true,
                    all_matching: false,
                    per_slot_coin: false,
                    base: 0,
                    per_unit: 20,
                    scale: DamageScale::HostEnergyOfElement(None),
                    kind: HitKind::Damage {
                        apply_wr: true,
                        ignore_effects: false,
                    },
                });
            })?,
            plain_attack(EnergyCost::single(Metal, 1, 3), 130)?,
        ]);

    "70" basic("Durant", Metal, 110)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 110 HP, weak Fire, resists Grass, retreat 1. One Colorless deals 20, or 40 if a creature named Durant is on its owner's Bench. One Metal plus one Colorless deal 50. Same mechanics: https://limitlesstcg.com/cards/WHT/150."),
        reprints [("WHT", "150")]
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![
            attack(cost_c(1), 20, |b| {
                b.if_else(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::BenchHasSpecies(registry_species("Durant")),
                    },
                    |b| {
                        b.deal_active_damage(40);
                    },
                    |b| {
                        b.deal_active_damage(20);
                    },
                );
            })?,
            plain_attack(EnergyCost::single(Metal, 1, 1), 50)?,
        ]);

    "71" basic("Druddigon", Dragon, 120)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Dragon, 120 HP, no Weakness or Resistance, retreat 2. One Colorless deals 40 ignoring effects on the opposing Active. Fire, Water, and Colorless deal 90 plus 60 more on a heads flip. Same mechanics: https://limitlesstcg.com/cards/WHT/151."),
        reprints [("WHT", "151")]
    => no_weakness(2).attacks(vec![
        attack(cost_c(1), 40, |b| {
            b.deal_active_damage_opts(40, true, true, true);
        })?,
        attack(EnergyCost::dual(Fire, 1, Water, 1, 1), 90, |b| {
            flip_damage(b, 150, 90);
        })?,
    ]);

    "72" basic("Patrat", Colorless, 60)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Distinct from CRI 70 Patrat. Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless searches the deck for up to 1 Item card, reveals it, puts it into hand, and shuffles (no-op with an empty deck). One Colorless deals 10. Same mechanics: https://limitlesstcg.com/cards/WHT/152."),
        reprints [("WHT", "152")]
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
        plain_attack(cost_c(1), 10)?,
    ]);

    "74" basic("Lillipup", Colorless, 60)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless deals 10 plus 20 more on a heads flip. Same mechanics: https://limitlesstcg.com/cards/WHT/154."),
        reprints [("WHT", "154")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        flip_damage(b, 30, 10);
    })?]);

    "75" stage1("Herdier", Colorless, 90)
        .cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Stage 1 Colorless evolving from Lillipup, 90 HP, weak Fighting, retreat 1. One Colorless forces the opposing Active to switch with an opposing Benched creature chosen by the opponent (no-op without a Bench or if shielded). Three Colorless deal 70. Same mechanics: https://limitlesstcg.com/cards/WHT/155."),
        reprints [("WHT", "155")]
    => creature(Fighting, 1)
        .evolves("Lillipup")
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
            })?,
            plain_attack(cost_c(3), 70)?,
        ]);

    "76" stage2("Stoutland", Colorless, 160)
        .cats(&[CoinFlipChance, DiscardRecovery, ActiveAttackDamage])
        .verified("Stage 2 Colorless evolving from Herdier, 160 HP, weak Fighting, retreat 3. Two Colorless flip 3 coins and return up to the heads count of cards from the discard pile to hand. Four Colorless deal 100, or 200 if the host has any Special Energy card attached. Same mechanics: https://limitlesstcg.com/cards/WHT/156."),
        reprints [("WHT", "156")]
    => creature(Fighting, 3)
        .evolves("Herdier")
        .attacks(vec![
            attack(cost_c(2), 0, |b| {
                let t1 = b.declare_label();
                let h1_t2 = b.declare_label();
                let t1_t2 = b.declare_label();
                let pick_1 = b.declare_label();
                let pick_2 = b.declare_label();
                let pick_3 = b.declare_label();
                let done = b.declare_label();

                b.flip_coin_jump_to(t1)
                    // H
                    .flip_coin_jump_to(h1_t2)
                    // HH
                    .flip_coin_jump_to(pick_2)
                    .jump_to(pick_3)
                    .bind_label(h1_t2)
                    // HT
                    .flip_coin_jump_to(pick_1)
                    .jump_to(pick_2)
                    .bind_label(t1)
                    // T
                    .flip_coin_jump_to(t1_t2)
                    // TH
                    .flip_coin_jump_to(pick_1)
                    .jump_to(pick_2)
                    .bind_label(t1_t2)
                    // TT
                    .flip_coin_jump_to(done)
                    .jump_to(pick_1)
                    .bind_label(pick_1);
                pick(b, PickZone::Discard, CardFilter::Any, 1, 1, PickDest::ActorHand, true);
                b.jump_to(done).bind_label(pick_2);
                pick(b, PickZone::Discard, CardFilter::Any, 1, 2, PickDest::ActorHand, true);
                b.jump_to(done).bind_label(pick_3);
                pick(b, PickZone::Discard, CardFilter::Any, 1, 3, PickDest::ActorHand, true);
                b.bind_label(done);
            })?,
            attack(cost_c(4), 100, |b| {
                b.if_else(
                    Condition::HostAttachedEnergyCardsAtLeast {
                        filter: CardFilter::SpecialEnergy,
                        min: 1,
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

    "77" basic("Bouffalant ex", Colorless, 220).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless ex (2 Prizes), 220 HP, weak Fighting, retreat 2. Passive ability cuts incoming attack damage by 30 after Weakness and Resistance. Three Colorless deal 100, or 200 against an opposing Active ex. Same mechanics: https://limitlesstcg.com/cards/WHT/162, https://limitlesstcg.com/cards/WHT/170."),
        reprints [("WHT", "162"), ("WHT", "170")]
    => creature(Fighting, 2)
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![attack(cost_c(3), 100, |b| {
            b.if_else(
                opp_has(ACTIVE_EX),
                |b| {
                    b.deal_active_damage(200);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?]);

    "78" basic("Tornadus", Colorless, 120)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 120 HP, weak Lightning, resists Fighting, retreat 1. One Colorless attaches a Basic Energy card from hand to the host if one is in hand. Three Colorless deal 100 and then move one Basic Energy from the host to a friendly Benched creature if possible.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    },
                    |b| {
                        pick(
                            b,
                            PickZone::Hand,
                            CardFilter::BasicEnergy,
                            1,
                            1,
                            PickDest::AttachToHost,
                            false,
                        );
                    },
                );
            })?,
            attack(cost_c(3), 100, |b| {
                b.deal_active_damage(100).move_host_energy_to_bench(true);
            })?,
        ]);

    "80" tool("Brave Bangle").cats(&[ContinuousStatModifier])
        .verified("A host lacking a Rule Box adds 30 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PBL/104."),
        reprints [("PBL", "104")]
    => passive(PassiveEffect::HostDamageBoostVsFilter {
        defender: EX,
        require_non_rule_box: true,
        amount: 30,
    });

    "81" supporter("Cheren")
        .cats(&[DrawCards])
        .verified("Supporter that draws 3 cards; requires a non-empty deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor)).draw(Actor, 3);
    })?;

    "83" supporter("Harlequin")
        .cats(&[HandShuffleDraw, CoinFlipChance])
        .verified("Supporter: playable if either player has a card in hand or deck. Both players shuffle their hands into their decks, then a coin flip determines draws: heads draws 5 for the actor and 3 for the opponent, tails draws 3 and 5. Same mechanics: https://limitlesstcg.com/cards/WHT/163."),
        reprints [("WHT", "163")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::HandNonEmpty(Actor),
            Condition::DeckNonEmpty(Actor),
            Condition::HandNonEmpty(Opponent),
            Condition::DeckNonEmpty(Opponent),
        ])
        .shuffle_hand_into_deck(Actor)
        .shuffle_hand_into_deck(Opponent)
        .coin_flip(
            |b| {
                b.draw(Actor, 5).draw(Opponent, 3);
            },
            |b| {
                b.draw(Actor, 3).draw(Opponent, 5);
            },
        );
    })?;

    "84" supporter("Hilda").cats(&[DeckSearchAndShuffle])
        .verified("Supporter requiring a non-empty deck: searches the deck for up to one Evolution creature and up to one Energy card, reveals them into hand, and shuffles. Equivalent printings: https://limitlesstcg.com/cards/WHT/164, https://limitlesstcg.com/cards/WHT/171."),
        reprints [("WHT", "164"), ("WHT", "171")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::EvolutionCreature,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        pick(
            b,
            PickZone::Deck,
            CardFilter::AnyEnergy,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "86" special_energy("Ignition Energy").typed(Colorless).cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/WHT/86; official-rulebook-2026-02", "Special Energy: provides [C] on a Basic or [C][C][C] on an Evolution host; discarded at the end of its owner's turn"),
        reprints [("PFL", "124")]
    => energy(EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard);

    "172" basic("Victini", Fire, 80)
        .cats(&[ActiveAttackDamage])
        .verified("Distinct from SSP 21 Victini. Basic Fire, 80 HP, weak Water, retreat 1. Two Fire deal 120 only if the attacker's owner has at least 5 Benched creatures; with 4 or fewer it does nothing.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 2, 0), 120, |b| {
        b.when(
            Condition::BoardCountAtLeast {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                min: 5,
            },
            |b| {
                b.deal_active_damage(120);
            },
        );
    })?]);
}

/// Minimum Basic Fire Energy cards in discard for WHT-18 Chandelure's bonus damage.
const WHT_18_FIRE_DISCARD_MIN: u8 = 10;

/// Maximum Fire creatures and/or Basic Fire Energy cards WHT-19 Heatmor may take from deck.
const WHT_19_MAX_PICKS: u8 = 3;

/// Maximum creatures one player can have in play (Active + 8 Bench with expanded Bench limit).
const WHT_58_MAX_BOARD_SLOTS: usize = 9;

/// Exact forward-only DAG flipping one fair coin per friendly Darkness creature in play (0..=9)
/// and dealing 60 damage per heads in a single Active hit.
fn wht_58_ruffians_attack(b: &mut prizeline_dsl::ProgramBuilder) {
    let mut state: Vec<Vec<prizeline_dsl::Label>> = Vec::with_capacity(WHT_58_MAX_BOARD_SLOTS + 1);
    for rem in 0..=WHT_58_MAX_BOARD_SLOTS {
        let max_h = WHT_58_MAX_BOARD_SLOTS - rem;
        let row = (0..=max_h).map(|_| b.declare_label()).collect();
        state.push(row);
    }
    let done = b.declare_label();

    for k in (1..=WHT_58_MAX_BOARD_SLOTS).rev() {
        b.jump_if_to(
            Condition::BoardCountAtLeast {
                seat: RelSeat::Actor,
                filter: BoardFilter::HasElement(Element::Darkness),
                min: k as u8,
            },
            state[k][0],
        );
    }
    b.jump_to(done);

    for rem in (1..=WHT_58_MAX_BOARD_SLOTS).rev() {
        for h in 0..=(WHT_58_MAX_BOARD_SLOTS - rem) {
            b.bind_label(state[rem][h])
                .flip_coin_jump_to(state[rem - 1][h])
                .jump_to(state[rem - 1][h + 1]);
        }
    }

    b.bind_label(state[0][0]).jump_to(done);
    for (h, &lbl) in state[0].iter().enumerate().skip(1) {
        b.bind_label(lbl)
            .deal_active_damage(60 * h as u16)
            .jump_to(done);
    }
    b.bind_label(done);
}
