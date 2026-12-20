//! `BLK`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    AttackerAction, Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "BLK";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
    }

    "1" basic("Snivy", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. [G] deals 10. [G][G] deals 30. Alias BLK/87 is the same card."),
        reprints [("BLK", "87")]
    => creature(Element::Fire, 1).attacks(vec![
        plain_attack(EnergyCost::single(Element::Grass, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Element::Grass, 2, 0), 30)?,
    ]);

    "2" stage1("Servine", Grass, 100)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Grass from Snivy, 100 HP, weak Fire, retreat 1. [G] deals 20 then flips a coin; heads Paralyzes the opposing Active. [G][C][C] deals 60. Alias BLK/88 is the same card."),
        reprints [("BLK", "88")]
    => creature(Element::Fire, 1).evolves("Snivy").attacks(vec![
        attack(EnergyCost::single(Element::Grass, 1, 0), 20, |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 1, 2), 60)?,
    ]);

    "3" stage2("Serperior ex", Grass, 320).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Stage 2 Grass ex (two Prizes) from Servine, 320 HP, weak Fire, retreat 2. Continuous Ability adds 20 damage (before Weakness and Resistance) when any friendly attacker hits the opposing Active; stacks across copies. [G][C][C][C] deals 150, then optionally searches the deck privately for 1 to 3 cards into hand and shuffles. Aliases BLK/156 and BLK/164 are the same card."),
        reprints [("BLK", "156"), ("BLK", "164")]
    => creature(Element::Fire, 2)
        .evolves("Servine")
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::Any,
            amount: 20,
            non_stacking: false,
            both_players: false,
        })
        .attacks(vec![attack(EnergyCost::single(Element::Grass, 1, 3), 150, |b| {
            b.deal_active_damage(150);
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                let skip = b.declare_label();
                let search = b.declare_label();
                b.choose_mode_to(&[skip, search]).bind_label(search);
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::Any,
                    1,
                    3,
                    PickDest::ActorHand,
                    false,
                );
                b.shuffle_deck(Actor).bind_label(skip);
            });
        })?]);

    "4" basic("Pansage", Grass, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. [C] draws one card. [C][C] deals 30. Alias BLK/89 is the same card."),
        reprints [("BLK", "89")]
    => creature(Element::Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(cost_c(2), 30)?,
    ]);

    "5" stage1("Simisage", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Pansage, 100 HP, weak Fire, retreat 1. [C][C] deals 70. Alias BLK/90 is the same card."),
        reprints [("BLK", "90")]
    => creature(Element::Fire, 1)
        .evolves("Pansage")
        .attacks(vec![plain_attack(cost_c(2), 70)?]);

    "6" basic("Petilil", Grass, 60).cats(&[CoinFlipChance, PlayRestrictionLock, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. [C] flips a coin; heads shields the attacker from all attack damage and effects during the opponent's next turn. [G] deals 10. Alias BLK/91 is the same card."),
        reprints [("BLK", "91")]
    => creature(Element::Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
            });
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 1, 0), 10)?,
    ]);

    "7" stage1("Lilligant", Grass, 100)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Grass from Petilil, 100 HP, weak Fire, retreat 1. [G] deals 30 then flips a coin; heads both Paralyzes and Poisons the opposing Active, tails Confuses it. [G][C][C] deals 70. Alias BLK/92 is the same card."),
        reprints [("BLK", "92")]
    => creature(Element::Fire, 1).evolves("Petilil").attacks(vec![
        attack(EnergyCost::single(Element::Grass, 1, 0), 30, |b| {
            b.deal_active_damage(30).coin_flip(
                |b| {
                    b.apply_condition(Opponent, COND_PARALYZED | COND_POISONED);
                },
                |b| {
                    b.apply_condition(Opponent, COND_CONFUSED);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 1, 2), 70)?,
    ]);

    "10" basic("Foongus", Grass, 50).cats(&[ApplySpecialCondition])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. [C] Poisons the opposing Active. Alias BLK/95 is the same card."),
        reprints [("BLK", "95")]
    => creature(Element::Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.apply_condition(Opponent, COND_POISONED);
    })?]);

    "11" stage1("Amoonguss", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Foongus, 120 HP, weak Fire, retreat 2. [C] deals 30, or 150 when the opposing Active has any Special Condition. [G][C] deals 60. Alias BLK/96 is the same card."),
        reprints [("BLK", "96")]
    => creature(Element::Fire, 2).evolves("Foongus").attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.if_else(
                Condition::OppActiveHasSpecialCondition,
                |b| {
                    b.deal_active_damage(150);
                },
                |b| {
                    b.deal_active_damage(30);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 1, 1), 60)?,
    ]);

    "12" basic("Victini", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Distinct from SSP/21. Basic Fire, 80 HP, weak Water, retreat 1. [R][R] deals 120 only if the attacker's owner has at least five Benched creatures; with four or fewer it does nothing. Alias BLK/171 is the same card."),
        reprints [("BLK", "171")]
    => creature(Element::Water, 1).attacks(vec![attack(
        EnergyCost::single(Element::Fire, 2, 0),
        120,
        |b| {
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
        },
    )?]);

    "13" basic("Darumaka", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. [R][C] deals 30. Alias BLK/97 is the same card."),
        reprints [("BLK", "97")]
    => creature(Element::Water, 2)
        .attacks(vec![plain_attack(EnergyCost::single(Element::Fire, 1, 1), 30)?]);

    "14" stage1("Darmanitan", Fire, 140)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition, EnergyRemoval])
        .verified("Stage 1 Fire from Darumaka, 140 HP, weak Water, retreat 2. [R][C] deals 50 and Burns the opposing Active. [R][C][C][C] deals 180 then discards two Energy units from the attacker. Alias BLK/98 is the same card."),
        reprints [("BLK", "98")]
    => creature(Element::Water, 2).evolves("Darumaka").attacks(vec![
        attack(EnergyCost::single(Element::Fire, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .apply_condition(Opponent, COND_BURNED);
        })?,
        attack(EnergyCost::single(Element::Fire, 1, 3), 180, |b| {
            b.deal_active_damage(180).discard_host_energy_by_units(2);
        })?,
    ]);

    "15" basic("Larvesta", Fire, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 60 HP, weak Water, retreat 1. [C] discards the opposing Active's Tool before dealing 10 (exact under Standard's one-Tool-per-creature limit; effect-shielded targets keep their Tool and still take 10). Alias BLK/99 is the same card."),
        reprints [("BLK", "99")]
    => creature(Element::Water, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
            .deal_active_damage(10);
    })?]);

    "16" stage1("Volcarona", Fire, 120).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Fire from Larvesta, 120 HP, weak Water, retreat 1. Per-copy once-per-turn Ability (usable from Active or Bench): requires discarding one Basic Fire Energy from hand to Burn the opposing Active. [R][C][C] deals 70. Alias BLK/100 is the same card."),
        reprints [("BLK", "100")]
    => creature(Element::Water, 1)
        .evolves("Larvesta")
        .ability(ability(None, false, |b| {
            let fire = CardFilter::BasicEnergyOfElement(Element::Fire);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Hand,
                filter: fire,
                min: 1,
            });
            pick(b, PickZone::Hand, fire, 1, 1, PickDest::ActorDiscard, false);
            b.apply_condition(Opponent, COND_BURNED);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Element::Fire, 1, 2), 70)?]);

    "17" basic("Panpour", Water, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Water, 70 HP, weak Lightning, retreat 1. [C] draws one card. [C][C] deals 30. Alias BLK/101 is the same card."),
        reprints [("BLK", "101")]
    => creature(Element::Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(cost_c(2), 30)?,
    ]);

    "18" stage1("Simipour", Water, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Panpour, 100 HP, weak Lightning, retreat 1. [C][C] deals 70. Alias BLK/102 is the same card."),
        reprints [("BLK", "102")]
    => creature(Element::Lightning, 1)
        .evolves("Panpour")
        .attacks(vec![plain_attack(cost_c(2), 70)?]);

    "24" basic("Alomomola", Water, 110).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. Per-copy once-per-turn Ability while Active: put one Basic creature with 70 HP or less from own discard onto own Bench. Water plus two Colorless deals 70. Reprint BLK-108 shares these mechanics."),
        reprints [("BLK", "108")]
    => creature(Lightning, 1)
        .ability(ability(None, false, |b| {
            let small_basic = CardFilter::BasicCreature { max_hp: Some(70) };
            b.preconditions([
                Condition::HostIsActive,
                Condition::HasBenchSpace(Actor),
                discarded(small_basic, 1),
            ]);
            pick(b, Discard, small_basic, 1, 1, PickDest::ActorBench, false);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Water, 1, 2), 70)?]);

    "25" basic("Cubchoo", Water, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Water, 70 HP, weak Metal, retreat 2. One Water deals 10 and locks the defending Active out of attacking during the opponent's next turn. Reprint BLK-109 shares these mechanics."),
        reprints [("BLK", "109")]
    => creature(Metal, 2).attacks(vec![attack(EnergyCost::single(Water, 1, 0), 10, |b| {
        b.deal_active_damage(10).apply_slot_lock(
            SlotTarget::OppActive,
            HostLockKind::CantAttack,
            DURING_OPP_NEXT_TURN,
        );
    })?]);

    "26" stage1("Beartic", Water, 150).cats(&[CoinFlipChance, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Water from Cubchoo, 150 HP, weak Metal, retreat 3. One Colorless flips until tails and deals 50 per heads (zero on immediate tails). Three Water plus Colorless deals 150 and prevents the defending Active from attacking during the opponent's next turn. Reprint BLK-110 shares these mechanics."),
        reprints [("BLK", "110")]
    => creature(Metal, 3).evolves("Cubchoo").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.flip_coins_until_tails().deal_scaled_damage(
                0,
                50,
                DamageScale::LastCount,
                false,
            );
        })?,
        attack(EnergyCost::single(Water, 3, 1), 150, |b| {
            b.deal_active_damage(150).apply_slot_lock(
                SlotTarget::OppActive,
                HostLockKind::CantAttack,
                DURING_OPP_NEXT_TURN,
            );
        })?,
    ]);

    "27" basic("Cryogonal", Water, 90).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Water, 90 HP, weak Metal, retreat 1. First Water attack drags a chosen opposing Benched creature to Active and hits the new Active for 20 (does no damage if no switch happens, such as empty Bench or blocked switch). Second Water attack deals 30. Reprint BLK-111 shares these mechanics."),
        reprints [("BLK", "111")]
    => creature(Metal, 1).attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 0, |b| {
            b.switch_active_filtered(Opponent, Actor, BoardFilter::Any)
                .when(Condition::LastCountPositive, |b| {
                    b.deal_active_damage(20);
                });
        })?,
        plain_attack(EnergyCost::single(Water, 1, 0), 30)?,
    ]);

    "28" basic("Kyurem ex", Water, 230).ex().cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water ex (2 Prizes), 230 HP, weak Metal, retreat 2. Two Colorless deal 50. Two Water plus Colorless deal 130 to Active and 10 per Prize taken by the opponent to each opposing Benched creature (no Weakness/Resistance on Bench). Reprints BLK-157 and BLK-165 share these mechanics."),
        reprints [("BLK", "157"), ("BLK", "165")]
    => creature(Metal, 2).attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Water, 2, 1), 130, |b| {
            b.deal_active_damage(130).targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::BenchOnly,
                picks: 0,
                distinct: false,
                all_matching: true,
                per_slot_coin: false,
                base: 0,
                per_unit: 10,
                scale: DamageScale::OppPrizesTaken,
                kind: HitKind::Damage {
                    apply_wr: false,
                    ignore_effects: false,
                },
            });
        })?,
    ]);

    "29" basic("Emolga", Lightning, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 0. One Colorless fetches up to 2 Basic creatures from deck onto own Bench then shuffles (no-op if deck empty or Bench full). One Lightning deals 20. Reprint BLK-112 shares these mechanics."),
        reprints [("BLK", "112")]
    => creature(Fighting, 0).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Lightning, 1, 0), 20)?,
    ]);

    "32" stage2("Eelektross", Lightning, 160).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 2 Lightning from Eelektrik, 160 HP, weak Fighting, retreat 3. One Lightning deals 60 and Paralyzes the opposing Active on heads. Three Lightning plus Colorless flips 4 coins and deals one hit of 100 per heads (0 on all tails). Reprint BLK-115 shares these mechanics."),
        reprints [("BLK", "115")]
    => creature(Fighting, 3).evolves("Eelektrik").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        attack(EnergyCost::single(Lightning, 3, 1), 0, |b| {
            damage_per_heads(b, 4, 100);
        })?,
    ]);

    "33" basic("Thundurus", Lightning, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Lightning, 120 HP, weak Fighting, retreat 1. One Colorless searches deck for one Basic Lightning Energy, attaches it to this attacker, and shuffles (no-op on empty deck). Lightning plus two Colorless deals 110 and discards one Energy card from the attacker.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, BASIC_LIGHTNING, 0, 1, PickDest::AttachToHost, false);
                b.shuffle_deck(Actor);
            });
        })?,
        energy_discard_attack(EnergyCost::single(Lightning, 1, 2), 110, 1, None)?,
    ]);

    "34" basic("Zekrom ex", Lightning, 230).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Lightning ex (2 Prizes), 230 HP, weak Fighting, retreat 2. Two Colorless deal 50. Two Lightning plus Colorless deal 130 plus 50 per Prize card the opponent has taken, and 30 self-attack recoil to this attacker. Reprints BLK-158, BLK-166, and BLK-172 share these mechanics."),
        reprints [("BLK", "158"), ("BLK", "166"), ("BLK", "172")]
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(EnergyCost::single(Lightning, 2, 1), 130, |b| {
            b.deal_scaled_damage(130, 50, DamageScale::OppPrizesTaken, false)
                .self_attack_damage(30);
        })?,
    ]);

    "35" basic("Munna", Psychic, 70).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 1. One Colorless puts this attacker to Sleep and heals 30 damage from it. One Psychic deals 10. Reprint BLK-116 shares these mechanics."),
        reprints [("BLK", "116")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_condition(Actor, COND_ASLEEP).heal_active(30);
        })?,
        plain_attack(cost_p(), 10)?,
    ]);

    "36" stage1("Musharna", Psychic, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Munna, 120 HP, weak Darkness, resists Fighting, retreat 2. One Colorless optionally searches deck for any number of Fennel cards, reveals them to hand, then shuffles (declining skips shuffle). One Psychic deals 50 and puts the opposing Active to Sleep. Reprint BLK-117 shares these mechanics."),
        reprints [("BLK", "117")]
    => creature(Darkness, 2).resist(Fighting).evolves("Munna").attacks(vec![
        attack(cost_c(1), 0, |b| {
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
                    Deck,
                    CardFilter::HasSpecies(registry_species("Fennel")),
                    0,
                    ANY_AMOUNT,
                    PickDest::ActorHand,
                    true,
                );
                b.shuffle_deck(Actor).bind_label(done);
            });
        })?,
        attack(cost_p(), 50, |b| {
            b.deal_active_damage(50)
                .apply_condition(Opponent, COND_ASLEEP);
        })?,
    ]);

    "37" basic("Solosis", Psychic, 40).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 40 HP, weak Darkness, resists Fighting, retreat 1. One Colorless deals 10. Reprint BLK-118 shares these mechanics."),
        reprints [("BLK", "118")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "38" stage1("Duosion", Psychic, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Solosis, 70 HP, weak Darkness, resists Fighting, retreat 1. One Colorless searches deck for an evolution matching one of the actor's creatures in play, evolves it ignoring turn-1/same-turn hand timing, and shuffles. Second one-Colorless attack deals 30. Reprint BLK-119 shares these mechanics."),
        reprints [("BLK", "119")]
    => creature(Darkness, 1).resist(Fighting).evolves("Solosis").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.search_evolution(
                BoardFilter::Any,
                CardFilter::EvolutionCreature,
                true,
                false,
            );
        })?,
        plain_attack(cost_c(1), 30)?,
    ]);

    "40" basic("Elgyem", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, weak Darkness, resists Fighting, retreat 1. [P] relocates one Energy attached to an opposing creature onto a different opposing creature (mandatory when possible, no damage). [C][C][C] deals 40. Alias BLK/120 checked identical."),
        reprints [("BLK", "120")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.move_opp_energy_between_opp_slots();
        })?,
        plain_attack(cost_c(3), 40)?,
    ]);

    "41" stage1("Beheeyem", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic from Elgyem, 90 HP, weak Darkness, resists Fighting, retreat 1. One Psychic heals 40 damage from the attacker. Three Colorless deal 80 plus 30 per Energy attached to the opposing Active. Reprint BLK-121 shares these mechanics."),
        reprints [("BLK", "121")]
    => creature(Darkness, 1).resist(Fighting).evolves("Elgyem").attacks(vec![
        attack(cost_p(), 0, |b| {
            b.heal_active(40);
        })?,
        attack(cost_c(3), 80, |b| {
            b.deal_scaled_damage(80, 30, DamageScale::OppActiveAttachedEnergy, false);
        })?,
    ]);

    "42" basic("Golett", Psychic, 90).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 90 HP, weak Darkness, resists Fighting, retreat 3. Two Colorless flip a coin and deal 60 on heads or nothing on tails. Reprint BLK-122 shares these mechanics."),
        reprints [("BLK", "122")]
    => creature(Darkness, 3).resist(Fighting).attacks(vec![attack(cost_c(2), 60, |b| {
        flip_damage(b, 60, 0);
    })?]);

    "43" stage1("Golurk", Psychic, 160).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Golett, 160 HP, weak Darkness, resists Fighting, retreat 4. Three Colorless flip 2 coins for one hit of 80 per heads (0 on double tails). Two Psychic plus three Colorless deal 200. Reprint BLK-123 shares these mechanics."),
        reprints [("BLK", "123")]
    => creature(Darkness, 4).resist(Fighting).evolves("Golett").attacks(vec![
        attack(cost_c(3), 0, |b| {
            damage_per_heads(b, 2, 80);
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 3), 200)?,
    ]);

    "45" basic("Drilbur", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1; distinct from TEF 85 and PBL 46 printings. One Fighting deals 10. Two Fighting deal 30. Reprint BLK-124 shares these mechanics."),
        reprints [("BLK", "124")]
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(cost_f(2), 30)?,
    ]);

    "46" stage1("Excadrill ex", Fighting, 270).ex().cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Fighting ex (2 Prizes) from Drilbur, 270 HP, weak Grass, retreat 3. Two Fighting deal 60 to Active and 60 to one damaged opposing Benched creature (no Weakness/Resistance on Bench). Three Fighting deal 200 ignoring Resistance. Reprints BLK-160 and BLK-168 share these mechanics."),
        reprints [("BLK", "160"), ("BLK", "168")]
    => CardDraft {
        with_predicates: Some(blk_46_excadrill_ex_attacks),
        ..creature(Grass, 3).evolves("Drilbur")
    };

    "47" basic("Timburr", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 2. One Fighting deals 10. Fighting plus two Colorless deals 50. Reprint BLK-125 shares these mechanics."),
        reprints [("BLK", "125")]
    => creature(Psychic, 2).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(EnergyCost::single(Fighting, 1, 2), 50)?,
    ]);

    "48" stage1("Gurdurr", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Timburr, 100 HP, weak Psychic, retreat 3. [F] deals 30. [F][C][C] deals 60 and discards the top card of the opponent's deck. Equivalent printing: https://limitlesstcg.com/cards/BLK/126."),
        reprints [("BLK", "126")]
    => creature(Element::Psychic, 3).evolves("Timburr").attacks(vec![
        plain_attack(cost_f(1), 30)?,
        attack(EnergyCost::single(Fighting, 1, 2), 60, |b| {
            b.deal_active_damage(60).discard_top_deck(Opponent, 1);
        })?,
    ]);

    "51" basic("Dwebble", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 2. Distinct from DRI/11 (Grass). [C] deals 10 per damage counter currently on this creature. [C][C] deals 20. Equivalent printing: https://limitlesstcg.com/cards/BLK/129."),
        reprints [("BLK", "129")]
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(0, 10, DamageScale::HostDamageCounters, false);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "53" basic("Landorus", Fighting, 130)
        .cats(&[DiscardRecovery, ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Fighting, 130 HP, weak Grass, retreat 2. [C] attaches a Basic Fighting Energy from the owner's discard pile to itself (no-op if none). [F][C][C] deals 110 to the opposing Active and 10 to each friendly Benched creature without Weakness or Resistance. Equivalent printing: https://limitlesstcg.com/cards/BLK/131."),
        reprints [("BLK", "131")]
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Fighting),
                1,
                1,
                PickDest::AttachToHost,
                false,
            );
        })?,
        attack(EnergyCost::single(Fighting, 1, 2), 110, |b| {
            b.deal_active_damage(110).targeted_hits(TargetedHits {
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

    "54" basic("Venipede", Darkness, 80).cats(&[ApplySpecialCondition])
        .verified("Basic Darkness, 80 HP, weak Fighting, retreat 3. [C] leaves the opposing Active Poisoned (no damage). Equivalent printing: https://limitlesstcg.com/cards/BLK/132."),
        reprints [("BLK", "132")]
    => creature(Fighting, 3).attacks(vec![attack(cost_c(1), 0, |b| {
        b.apply_condition(Opponent, COND_POISONED);
    })?]);

    "55" stage1("Whirlipede", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Venipede, 100 HP, weak Fighting, retreat 3. [C] deals 30, or 90 if the opposing Active is Poisoned. Equivalent printing: https://limitlesstcg.com/cards/BLK/133."),
        reprints [("BLK", "133")]
    => CardDraft {
        with_predicates: Some(blk_55_attacks),
        ..creature(Fighting, 3).evolves("Venipede")
    };

    "56" stage2("Scolipede", Darkness, 160).cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 2 Darkness from Whirlipede, 160 HP, weak Fighting, retreat 3. Active reactive Ability: whenever damaged by an opposing attack (even if Knocked Out), the attacker becomes Poisoned. [D][C] deals 90, or 180 if the opposing Active is Poisoned. Equivalent printing: https://limitlesstcg.com/cards/BLK/134."),
        reprints [("BLK", "134")]
    => CardDraft {
        with_predicates: Some(blk_56_attacks),
        ..creature(Fighting, 3)
            .evolves("Whirlipede")
            .trigger(trigger(
                TriggerKind::OnActiveDamagedByOppAttack,
                false,
                None,
                |b| {
                    b.act_on_attacker(AttackerAction::ApplyCondition(COND_POISONED));
                },
            )?)
    };

    "57" basic("Sandile", Darkness, 70).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 2. [D] deals 10 and forces the opponent to discard 1 card of their choice from hand. Equivalent printing: https://limitlesstcg.com/cards/BLK/135."),
        reprints [("BLK", "135")]
    => creature(Grass, 2).attacks(vec![attack(EnergyCost::single(Darkness, 1, 0), 10, |b| {
        b.deal_active_damage(10)
            .discard_hand_exactly(Opponent, 1);
    })?]);

    "58" stage1("Krokorok", Darkness, 100).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 1 Darkness from Sandile, 100 HP, weak Grass, retreat 2. [D][C] deals 40 and forces the opponent to discard 2 cards of their choice from hand. Equivalent printing: https://limitlesstcg.com/cards/BLK/136."),
        reprints [("BLK", "136")]
    => creature(Grass, 2).evolves("Sandile").attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 1),
        40,
        |b| {
            b.deal_active_damage(40)
                .discard_hand_exactly(Opponent, 2);
        },
    )?]);

    "59" stage2("Krookodile", Darkness, 170).cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 2 Darkness from Krokorok, 170 HP, weak Grass, retreat 3. [D][C] deals 60 and forces the opponent to discard 2 cards of their choice from hand. [D][D][C] deals 120, or 240 while the opponent holds 3 or fewer cards. Equivalent printing: https://limitlesstcg.com/cards/BLK/137."),
        reprints [("BLK", "137")]
    => creature(Grass, 3).evolves("Krokorok").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .discard_hand_exactly(Opponent, 2);
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 120, |b| {
            b.if_else(
                Condition::HandSize {
                    seat: Opponent,
                    cmp: Comparison::Lt,
                    n: 4,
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

    "60" stage1("Escavalier", Metal, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Karrablast, 130 HP, weak Fire, resists Grass, retreat 3. [M] deals 90 to the opposing Active and 30 recoil damage to itself. Equivalent printing: https://limitlesstcg.com/cards/BLK/138."),
        reprints [("BLK", "138")]
    => creature(Fire, 3).resist(Grass).evolves("Karrablast").attacks(vec![attack(
        EnergyCost::single(Metal, 1, 0),
        90,
        |b| {
            b.deal_active_damage(90).self_attack_damage(30);
        },
    )?]);

    "61" basic("Klink", Metal, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 60 HP, weak Fire, resists Grass, retreat 1. [M] deals 10 and reduces attack damage taken by itself by 10 after Weakness and Resistance during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/BLK/139."),
        reprints [("BLK", "139")]
    => creature(Fire, 1).resist(Grass).attacks(vec![attack(
        EnergyCost::single(Metal, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(10), DURING_OPP_NEXT_TURN);
        },
    )?]);

    "62" stage1("Klang", Metal, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Klink, 90 HP, weak Fire, resists Grass, retreat 2. [M][C] deals 50 and reduces attack damage taken by itself by 20 after Weakness and Resistance during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/BLK/140."),
        reprints [("BLK", "140")]
    => creature(Fire, 2).resist(Grass).evolves("Klink").attacks(vec![attack(
        EnergyCost::single(Metal, 1, 1),
        50,
        |b| {
            b.deal_active_damage(50)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(20), DURING_OPP_NEXT_TURN);
        },
    )?]);

    "64" basic("Pawniard", Metal, 60).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal, 60 HP, weak Fire, resists Grass, retreat 1. [M] deals 10 and prevents the defending Active from retreating during the opponent's next turn. Equivalent printing: https://limitlesstcg.com/cards/BLK/142."),
        reprints [("BLK", "142")]
    => creature(Fire, 1).resist(Grass).attacks(vec![attack(
        EnergyCost::single(Metal, 1, 0),
        10,
        |b| {
            b.deal_active_damage(10)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        },
    )?]);

    "65" stage1("Bisharp", Metal, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal from Pawniard, 120 HP, weak Fire, resists Grass, retreat 2. [M] deals 40. [M][C] deals 60, or 120 if the opposing Active already has at least 1 damage counter on it. Equivalent printing: https://limitlesstcg.com/cards/BLK/143."),
        reprints [("BLK", "143")]
    => creature(Fire, 2).resist(Grass).evolves("Pawniard").attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 40)?,
        attack(EnergyCost::single(Metal, 1, 1), 60, |b| {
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

    "66" basic("Cobalion", Metal, 120).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Metal, 120 HP, weak Fire, resists Grass, retreat 2. [M] deals 20 and discards a Special Energy from the opposing Active (if any and unshielded). [M][M][C] deals 80, or 120 while a Tool is attached to this creature. Equivalent printing: https://limitlesstcg.com/cards/BLK/144."),
        reprints [("BLK", "144")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 1, 0), 20, |b| {
            b.deal_active_damage(20).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy { special_only: true },
            );
        })?,
        attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
            b.if_else(
                Condition::HostMatches(BoardFilter::HasTool),
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
    ]);

    "67" basic("Genesect ex", Metal, 220).ex().cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Metal ex 220 HP. Per-copy once-per-turn ability: tutor up to 2 Metal Evolution creatures from the deck, reveal them, take them into hand, shuffle. Two Metal plus one Colorless attack for 150; through the opponent's next turn the attacker takes 30 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprints https://limitlesstcg.com/cards/BLK/161 and https://limitlesstcg.com/cards/BLK/169 share this text."),
        reprints [("BLK", "161"), ("BLK", "169")]
    => creature(Fire, 2)
        .resist(Grass)
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::EvolutionOfElement(Metal),
                0,
                2,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 2, 1), 150, |b| {
            // Lasting effects expire at the start of turn `now + turns_ahead`, so 2
            // covers exactly the opponent's next turn.
            b.deal_active_damage(150)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
        })?]);

    "68" basic("Axew", Dragon, 70).cats(&[DeckSearchAndShuffle])
        .verified("Basic Dragon, 70 HP, no Weakness/Resistance, retreat 2. [C] searches the deck for up to 2 Basic Energy cards, reveals them into hand, and shuffles (no-op on empty deck). Equivalent printing: https://limitlesstcg.com/cards/BLK/145."),
        reprints [("BLK", "145")]
    => no_weakness(2).attacks(vec![attack(cost_c(1), 0, |b| {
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
    })?]);

    "69" stage1("Fraxure", Dragon, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Dragon from Axew, 100 HP, no Weakness/Resistance, retreat 2. [C] deals 30. [F][M] deals 90 and prevents this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/BLK/146."),
        reprints [("BLK", "146")]
    => no_weakness(2).evolves("Axew").attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::dual(Fighting, 1, Metal, 1, 0), 90, |b| {
            b.deal_active_damage(90)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "70" stage2("Haxorus", Dragon, 170).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Dragon from Fraxure, 170 HP, no Weakness/Resistance, retreat 3. [C][C] deals 80, or 160 against an Evolution opposing Active. [F][M][C] Knocks Out the opposing Active if it is a Basic creature (blocked by attack-effect shields). Equivalent printing: https://limitlesstcg.com/cards/BLK/147."),
        reprints [("BLK", "147")]
    => no_weakness(3).evolves("Fraxure").attacks(vec![
        attack(cost_c(2), 80, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Evolution,
                },
                |b| {
                    b.deal_active_damage(160);
                },
                |b| {
                    b.deal_active_damage(80);
                },
            );
        })?,
        attack(EnergyCost::dual(Fighting, 1, Metal, 1, 1), 0, |b| {
            b.when(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Basic,
                },
                |b| {
                    b.ko_opp_active();
                },
            );
        })?,
    ]);

    "74" basic("Audino", Colorless, 100).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Colorless, 100 HP, weak Fighting, retreat 1. One Colorless deals 30, then if the owner has fewer than six cards in hand and a non-empty deck, they may draw until reaching six cards. Equivalent printing: https://limitlesstcg.com/cards/BLK/151."),
        reprints [("BLK", "151")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.deal_active_damage(30);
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
    ]);

    "75" basic("Minccino", Colorless, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP (distinct from CRI 72), weak Fighting, retreat 1. One Colorless flips two coins and deals a single hit of 20 per heads (40, 20, or nothing). Equivalent printing: https://limitlesstcg.com/cards/BLK/152."),
        reprints [("BLK", "152")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| damage_per_heads(b, 2, 20))?,
    ]);

    "76" stage1("Cinccino", Colorless, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Minccino, 100 HP, weak Fighting, retreat 1. One Colorless deals 20 plus 20 for each friendly Benched creature. Equivalent printing: https://limitlesstcg.com/cards/BLK/153."),
        reprints [("BLK", "153")]
    => creature(Fighting, 1).evolves("Minccino").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_scaled_damage(
                20,
                20,
                DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                false,
            );
        })?,
    ]);

    "77" basic("Rufflet", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Lightning, resists Fighting, retreat 1. One Colorless deals 10. Two Colorless deal 20. Equivalent printing: https://limitlesstcg.com/cards/BLK/154."),
        reprints [("BLK", "154")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "78" stage1("Braviary", Colorless, 140).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Rufflet, 140 HP, weak Lightning, resists Fighting, retreat 1. One Colorless flips a coin and deals a single hit of 80 on heads or 40 on tails. Four Colorless deal 130. Equivalent printing: https://limitlesstcg.com/cards/BLK/155."),
        reprints [("BLK", "155")]
    => creature(Lightning, 1).resist(Fighting).evolves("Rufflet").attacks(vec![
        attack(cost_c(1), 40, |b| {
            flip_damage(b, 80, 40);
        })?,
        plain_attack(cost_c(4), 130)?,
    ]);

    "81" item("Energy Coin").cats(&[CoinFlipChance, DeckSearchAndShuffle])
        .verified("Item requiring a non-empty deck. Always flips two coins. Only when both land heads, searches the deck for up to one Basic Energy, attaches it to any friendly creature, and shuffles the deck; otherwise neither searches nor shuffles.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        b.coin_flip(
            |b| {
                b.on_heads(|b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergy,
                        0,
                        1,
                        PickDest::AttachToChosenActorSlots,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            },
            |b| {
                // Both coins are always flipped even when the first is tails.
                b.on_heads(|_| {});
            },
        );
    })?;

    "82" supporter("Fennel")
        .verified("Supporter requiring at least one damaged friendly creature. Removes 40 damage from every friendly creature in play. Equivalent printing: https://limitlesstcg.com/cards/BLK/162."),
        reprints [("BLK", "162")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::Damaged,
        })
        .heal_board(Actor, 40);
    })?;

    "83" supporter("N's Plan")
        .verified("Needs at least one Energy that can move from a Benched creature to the Active. Move one or two attached Energy, one at a time, from the user's Benched creatures onto the Active."),
        reprints [("BLK", "163"), ("BLK", "170")]
    => trainer(|b| {
        let (src, dst, energy) = (
            BoardFilter::BenchOnly,
            BoardFilter::ActiveOnly,
            CardFilter::AnyEnergy,
        );
        b.precondition(Condition::CanMoveEnergy { src, dst, energy })
            .move_energy_between(src, dst, energy, 2);
    })?;

    "85" supporter("Professor's Research").cats(&[DrawCards])
        .verified("Supporter playable when the owner has at least one card in deck or another card in hand. Discards the rest of the owner's hand and draws seven cards.")
    => trainer(|b| {
        b.any_preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
        ])
        .discard_hand_down_to(Actor, 0)
        .draw(Actor, 7);
    })?;
}

// No slice-local helpers required for BLK_01_1_22.

fn blk_46_excadrill_ex_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let bench_damaged = slot_pred(
        preds,
        SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..Default::default()
        },
    )?;
    draft.attacks = vec![
        crate::author::AttackDraft {
            usable_turn_one_going_first: false,
            cost: cost_f(2),
            base_damage: 60,
            program: checked(preds, |b| {
                b.deal_active_damage(60).targeted_hits(TargetedHits {
                    seat: Opponent,
                    filter: bench_damaged,
                    picks: 1,
                    distinct: true,
                    all_matching: false,
                    per_slot_coin: false,
                    base: 60,
                    per_unit: 0,
                    scale: DamageScale::None,
                    kind: HitKind::Damage {
                        apply_wr: false,
                        ignore_effects: false,
                    },
                });
            })?,
        },
        crate::author::AttackDraft {
            usable_turn_one_going_first: false,
            cost: cost_f(3),
            base_damage: 200,
            program: checked(preds, |b| {
                b.deal_active_damage_opts(200, true, false, false);
            })?,
        },
    ];
    Ok(draft)
}

// Helpers referenced by `BLK_03_48_70_entries.rs` (paste below `define_set!` in `2025-blk.rs`).

fn blk_55_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_poisoned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_POISONED,
            ..Default::default()
        },
    )?;
    draft.attacks = vec![attack(cost_c(1), 30, |b| {
        b.if_else(
            Condition::ActiveMatches {
                seat: Opponent,
                filter: not_poisoned,
            },
            |b| {
                b.deal_active_damage(30);
            },
            |b| {
                b.deal_active_damage(90);
            },
        );
    })?];
    Ok(draft)
}

fn blk_56_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let not_poisoned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_POISONED,
            ..Default::default()
        },
    )?;
    draft.attacks = vec![attack(EnergyCost::single(Element::Darkness, 1, 1), 90, |b| {
        b.if_else(
            Condition::ActiveMatches {
                seat: Opponent,
                filter: not_poisoned,
            },
            |b| {
                b.deal_active_damage(90);
            },
            |b| {
                b.deal_active_damage(180);
            },
        );
    })?];
    Ok(draft)
}
