//! `PRE`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    CardDraft, TriggerDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    DamageScale, HitKind, HostLockKind,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{Position, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder};

define_set! {
    "PRE";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use RelSeat::Actor;
        let rwl = EnergyCost::triple(Fire, 1, Water, 1, Lightning, 1, 0);
    }

    "1" basic("Exeggcute", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, Fire weakness, retreat 1. Grass plus Colorless deals 30.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 30)?]);

    "2" stage1("Exeggutor", Grass, 140).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Exeggcute, 140 HP, Fire weakness, retreat 3. Grass plus Colorless deals 50 and heals 30 from the attacker. Two Grass plus Colorless deal 130.")
    => creature(Fire, 3).evolves("Exeggcute").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 50, |b| {
            b.deal_active_damage(50).heal_active(30);
        })?,
        plain_attack(EnergyCost::single(Grass, 2, 1), 130)?,
    ]);

    "3" basic("Pinsir", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 120 HP, Fire weakness, retreat 2. Grass plus Colorless deals 60.")
    => creature(Fire, 2).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 60)?]);

    "5" stage1("Leafeon", Grass, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Eevee, 120 HP, Fire weakness, retreat 1. One Colorless attaches one Basic Grass Energy from hand to a chosen friendly Benched creature and, if attached, heals all damage from that creature. Grass plus Colorless deals 70."),
        reprints [("TWM", "11")]
    => creature(Fire, 1).evolves("Eevee").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.attach_to_distinct_targets(
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Grass),
                BoardFilter::BenchOnly,
                1,
                1,
                0,
                false,
                u16::MAX,
            );
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 70)?,
    ]);

    "6" stage1("Leafeon ex", Grass, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Stage 1 Grass Tera ex from Eevee, 270 HP, Fire weakness, retreat 2. Grass plus one Colorless deal 60 per Energy attached across the opponent's whole board. Grass, Fire and Water deal 230 and heal 100 from each friendly Benched creature."),
        reprints [("PRE", "144")]
    => creature(Fire, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardEnergy {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    element: None,
                },
                false,
            );
        })?,
        attack(
            EnergyCost::triple(Grass, 1, Fire, 1, Water, 1, 0),
            230,
            |b| {
                b.deal_active_damage(230)
                    .heal_board_filtered(BoardFilter::BenchOnly, 100);
            },
        )?,
    ]);

    "7" basic("Cottonee", Grass, 60).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, Fire weakness, retreat 1. One Grass flips 3 coins and deals 10 damage per heads."),
        reprints [("TEF", "14")]
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
        damage_per_heads(b, 3, 10);
    })?]);

    "8" stage1("Whimsicott", Grass, 100)
        .cats(&[ReactiveTrigger, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 1 Grass from Cottonee, 100 HP, Fire weakness, retreat 1. Optional evolve-from-hand Ability: if the owner's Active Grass creature bears damage, heal all damage from it and then discard all Energy attached to it. One Grass deals 40."),
        reprints [("TEF", "15")]
    => CardDraft {
        with_predicates: Some(pre_8_whimsicott_trigger),
        ..creature(Fire, 1)
            .evolves("Cottonee")
            .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 40)?])
    };

    "13" stage1("Flareon", Fire, 130)
        .cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Fire from Eevee, 130 HP, Water weakness, retreat 2. One Fire deals 30, then heads discards 1 Energy from the opposing Active. Fire plus two Colorless deal 90, or 180 against a Rule Box Active (ex/V; no V is registered in Standard 2026-02).")
    => creature(Water, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        })?,
        attack(EnergyCost::single(Fire, 1, 2), 90, |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
    ]);

    "14" stage1("Flareon ex", Fire, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Fire Tera ex from Eevee, 270 HP, Water weakness, retreat 2. Fire plus one Colorless deal 130, then up to two Basic Energy found in the deck go onto one friendly creature and the deck is shuffled. Fire, Water and Lightning deal 280 and the attacker cannot attack during its owner's next turn."),
        reprints [("PRE", "146")]
    => creature(Water, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 1), 130, |b| {
            b.deal_active_damage(130).attach_all_to_one_chosen_slot(
                CardFilter::BasicEnergy,
                2,
                BoardFilter::Any,
            );
        })?,
        attack(rwl, 280, |b| {
            b.deal_active_damage(280)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "15" basic("Litleo", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, Water weakness, retreat 1. One Fire deals 10. Two Fire plus Colorless deal 50.")
    => creature(Water, 1).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 50)?,
    ]);

    "16" stage1("Pyroar", Fire, 120).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Fire from Litleo, 120 HP, Water weakness, retreat 2. Fire plus Colorless deals 50. Two Fire plus Colorless deal 160 and prevent this creature from attacking during its owner's next turn.")
    => creature(Water, 2).evolves("Litleo").attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 1), 50)?,
        attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
            b.deal_active_damage(160)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "17" basic("Hearthflame Mask Ogerpon ex", Fire, 210).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire Tera ex (2 Prizes), 210 HP, Water weakness, retreat 1. Fire plus two Colorless deal 20 per damage counter on this creature. Three Fire deal 140, or 280 and discard all Energy from this creature when the opposing Active is an Evolution creature. Equivalent printing: https://limitlesstcg.com/cards/PRE/148."),
        reprints [("PRE", "148"), ("TWM", "40"), ("TWM", "192"), ("TWM", "212")]
    => creature(Water, 1).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 2), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::HostDamageCounters, false);
        })?,
        attack(EnergyCost::single(Fire, 3, 0), 140, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Evolution,
                },
                |b| {
                    b.deal_active_damage(280)
                        .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
                },
                |b| {
                    b.deal_active_damage(140);
                },
            );
        })?,
    ]);

    "18" basic("Slowpoke", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 70 HP, Lightning weakness, retreat 2. Distinct from SCR/57. One Water deals 10. Water plus Colorless deals 30.")
    => creature(Lightning, 2).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Water, 1, 1), 30)?,
    ]);

    "21" stage1("Seaking", Water, 110).traits(TRAIT_FESTIVAL)
        .cats(&[ActiveAttackDamage, DrawCards, ContinuousStatModifier])
        .verified("Deals 60 and draws two. Festival Grounds permits a second attack, including after a defending replacement.")
    => creature(Lightning, 1)
        .evolves("Goldeen")
        .passive(PassiveEffect::AllowSecondAttackWhileConditionShieldStadium)
        .attacks(vec![attack(cost_c(1), 60, |b| {
            b.deal_active_damage(60).draw(Actor, 2);
        })?]);

    "22" stage1("Vaporeon", Water, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water from Eevee, 130 HP, Lightning weakness, retreat 2. One Water deals 30 and heals 30 from the attacker. Water plus two Colorless deal 90, or 180 against a Rule Box Active (ex/V; no V is registered in Standard 2026-02).")
    => creature(Lightning, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Water, 1, 0), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
        attack(EnergyCost::single(Water, 1, 2), 90, |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
    ]);

    "23" stage1("Vaporeon ex", Water, 280).ex().tera()
        .cats(&[PreventBenchAttackDamage, BenchSnipeDamage, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Water Tera ex from Eevee (2 Prizes), 280 HP, Lightning weakness, retreat 2. Water plus Colorless deals 60 to every opposing Pokémon ex ignoring Weakness and Resistance (still respecting bench damage shields). Fire, Water and Lightning deal 280 and prevent this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/PRE/149."),
        reprints [("PRE", "149")]
    => creature(Lightning, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Water, 1, 1), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::RuleBox,
                picks: 0,
                distinct: false,
                all_matching: true,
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
        attack(rwl, 280, |b| {
            b.deal_active_damage(280)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "24" basic("Suicune", Water, 120).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic Water, 120 HP, Lightning weakness, retreat 1. Two Colorless deal 30 to the opposing Active and 30 to one chosen opposing Benched creature (no Weakness/Resistance on Bench; respects bench damage shields). Two Water plus Colorless deal 100.")
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30)
                .bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1);
        })?,
        plain_attack(EnergyCost::single(Water, 2, 1), 100)?,
    ]);

    "28" basic("Pikachu ex", Lightning, 190).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Lightning ex (2 Prizes), 190 HP, Fighting weakness, retreat 1. One Colorless deals 30. Two Lightning plus Colorless deal 220 and deal 30 recoil damage to the attacker.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 30)?,
        attack(EnergyCost::single(Lightning, 2, 1), 220, |b| {
            b.deal_active_damage(220).self_attack_damage(30);
        })?,
    ]);

    "29" stage1("Jolteon", Lightning, 110).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 1 Lightning from Eevee, 110 HP, Fighting weakness, free retreat. One Lightning deals 30 to one chosen opposing creature (Weakness/Resistance only on Active; respects bench damage shields). Lightning plus two Colorless deal 90, or 180 against a Rule Box Active (ex/V; no V is registered in Standard 2026-02).")
    => creature(Fighting, 0).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            b.bench_snipe_damage(30);
        })?,
        attack(EnergyCost::single(Lightning, 1, 2), 90, |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(180);
                },
                |b| {
                    b.deal_active_damage(90);
                },
            );
        })?,
    ]);

    "30" stage1("Jolteon ex", Lightning, 260).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, EnergyRemoval, PlayRestrictionLock])
        .verified("Stage 1 Lightning Tera ex from Eevee (2 Prizes), 260 HP, Fighting weakness, free retreat. Lightning plus Colorless optionally discards up to 2 Basic Energy cards from the actor's Benched creatures and deals 60 plus 90 per card discarded. Fire, Water and Lightning deal 280 and prevent this creature from attacking during its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/PRE/153."),
        reprints [("PRE", "153")]
    => creature(Fighting, 0).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 60, |b| {
            b.discard_own_board_energy_filtered(
                CardFilter::BasicEnergy,
                BoardFilter::BenchOnly,
                0,
                2,
            )
            .deal_scaled_damage(60, 90, DamageScale::LastCount, false);
        })?,
        attack(rwl, 280, |b| {
            b.deal_active_damage(280)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "33" stage1("Espeon", Psychic, 110)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Eevee, 110 HP, Darkness weakness, Fighting resistance (-30), retreat 1. One Psychic deals 30 plus 10 per damage counter on the opposing Active. Psychic plus Colorless deals 60, then heads Paralyzes the opposing Active.")
    => creature(Darkness, 1).resist(Fighting).evolves("Eevee").attacks(vec![
        attack(cost_p(), 30, |b| {
            b.deal_scaled_damage(30, 10, DamageScale::OppActiveDamageCounters, false);
        })?,
        attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
            b.deal_active_damage(60).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
    ]);

    "35" basic("Duskull", Psychic, 60).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("The first attack benches up to three copies of this species from the controller's discard. The second attack deals 30."),
        reprints [("SFA", "18"), ("SFA", "68")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_p(), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::SameSpeciesAsSource,
                0,
                3,
                PickDest::ActorBench,
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 0), 30)?,
    ]);

    "36" stage1("Dusclops", Psychic, 90).cats(&[PlaceDamageCounters, ActiveAttackDamage])
        .verified("Its once-per-turn ability places five counters on a single opposing creature and then KOs its host. Its attack deals 50."),
        reprints [("SFA", "19"), ("SFA", "69")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Duskull")
        .ability(ability(None, false, |b| {
            b.place_counters_on_chosen_opp_slot(5).self_ko_host();
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 2, 0), 50)?]);

    "37" stage2("Dusknoir", Psychic, 160)
        .cats(&[PlaceDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Its once-per-turn ability places thirteen counters on a single opposing creature and then KOs its host. Its attack deals 150 and locks the defender's retreat for the next turn."),
        reprints [("SFA", "20"), ("SFA", "70")]
    => creature(Darkness, 3)
        .resist(Fighting)
        .evolves("Dusclops")
        .ability(ability(None, false, |b| {
            b.place_counters_on_chosen_opp_slot(13).self_ko_host();
        })?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 1), 150, |b| {
            b.deal_active_damage(150)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
        })?]);

    "38" basic("Spritzee", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Metal weakness, retreat 1. One Psychic deals 20 damage.")
    => creature(Element::Metal, 1).attacks(vec![plain_attack(cost_p(), 20)?]);

    "39" stage1("Aromatisse", Psychic, 120).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Psychic from Spritzee, 120 HP, Metal weakness, retreat 1. Psychic plus Colorless deals 60 and Confuses the opposing Active.")
    => creature(Element::Metal, 1)
        .evolves("Spritzee")
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .apply_condition(Opponent, prizeline_core::COND_CONFUSED);
        })?]);

    "40" stage1("Sylveon", Psychic, 120).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Eevee, 120 HP, Metal weakness, retreat 1. Ability prevents all attack damage from opposing Pokémon ex (all Rule Box creatures in 2026-02 Standard). Psychic plus two Colorless deals 100.")
    => creature(Element::Metal, 1)
        .evolves("Eevee")
        .passive(PassiveEffect::PreventDamageFromOppRuleBox)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 2), 100)?]);

    "42" basic("Scream Tail", Psychic, 90).traits(crate::traits::TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified_src("https://limitlesstcg.com/cards/PRE/42; https://pkmncards.com/card/scream-tail-prismatic-evolutions-pre-042/ (Ancient tag)", "Ancient Basic Psychic, 90 HP, Darkness weakness, Fighting resistance (-30), retreat 1. One Psychic deals 30. Psychic plus Colorless deals 20 per damage counter on this creature to one chosen opposing creature (Weakness/Resistance apply only to the Active).")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            plain_attack(cost_p(), 30)?,
            attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                b.targeted_hits(prizeline_core::bytecode::TargetedHits {
                    seat: Opponent,
                    filter: BoardFilter::Any,
                    picks: 1,
                    distinct: false,
                    all_matching: false,
                    per_slot_coin: false,
                    base: 0,
                    per_unit: 20,
                    scale: DamageScale::HostDamageCounters,
                    kind: prizeline_core::bytecode::HitKind::Damage {
                        apply_wr: true,
                        ignore_effects: false,
                    },
                });
            })?,
        ]);

    "45" basic("Fezandipiti", Psychic, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 120 HP, Metal weakness, retreat 1. Ability: while this creature has any Darkness Energy attached, flip a coin whenever it would take attack damage and prevent that damage on heads. One Psychic deals 30 per Energy unit attached to this creature."),
        reprints [("SFA", "73"), ("TWM", "96")]
    => creature(Element::Metal, 1)
        .gated_passive(
            Some(Condition::HostHasEnergy(Darkness)),
            PassiveEffect::CoinFlipPreventAttackDamage,
        )
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::HostEnergyOfElement(None), false);
        })?]);

    "46" basic("Iron Boulder", Psychic, 140).traits(crate::traits::TRAIT_FUTURE)
        .cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/PRE/46; https://pkmncards.com/card/iron-boulder-prismatic-evolutions-pre-046/ (Future tag)", "Future Basic Psychic, 140 HP, Darkness weakness, Fighting resistance (-30), retreat 3. Psychic plus Colorless deals 170 only when both players hold the same number of cards in hand; otherwise does nothing."),
        reprints [("SCR", "71")]
    => creature(Darkness, 3)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 170, |b| {
            b.when(Condition::HandSizesEqual, |b| {
                b.deal_active_damage(170);
            });
        })?]);

    "47" basic("Larvitar", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Grass weakness, retreat 1. One Colorless deals 10 damage.")
    => creature(Grass, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "48" stage1("Pupitar", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Larvitar, 90 HP, Grass weakness, retreat 1. One Colorless deals 20; three Colorless deal 60.")
    => creature(Grass, 1)
        .evolves("Larvitar")
        .attacks(vec![
            plain_attack(cost_c(1), 20)?,
            plain_attack(cost_c(3), 60)?,
        ]);

    "49" basic("Groudon", Fighting, 130).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fighting, 130 HP, Grass weakness, retreat 3 (distinct from DLR/53). One Colorless attaches one Basic Fighting Energy from hand to any friendly creature (no-op when none is in hand). Two Fighting plus Colorless discard up to 4 Energy cards from friendly creatures and deal 60 damage per discarded card.")
    => creature(Grass, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fighting),
                1,
                1,
                PickDest::AttachToChosenActorSlots,
                true,
            );
        })?,
        attack(EnergyCost::single(Fighting, 2, 1), 0, |b| {
            b.discard_own_board_energy(4, false)
                .deal_scaled_damage(0, 60, DamageScale::LastCount, false);
        })?,
    ]);

    "50" basic("Riolu", Fighting, 70).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified_src("https://limitlesstcg.com/cards/PRE/50; official-rulebook-2026-02", "Basic Fighting 70 HP (distinct printing sharing species with MEG/76); [F] 10 + 20 on heads coin flip; weak Psychic, retreat 1")
    => creature(Psychic, 1).attacks(vec![attack(cost_f(1), 10, |b| {
        b.coin_flip(
            |b| {
                b.deal_active_damage(30);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "52" basic("Hippopotas", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 90 HP, Grass weakness, retreat 3. Three Colorless deal 70 damage.")
    => creature(Grass, 3).attacks(vec![plain_attack(cost_c(3), 70)?]);

    "53" stage1("Hippowdon", Fighting, 150).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting from Hippopotas, 150 HP, Grass weakness, retreat 3. Three Colorless deal 90; Fighting plus three Colorless deal 140.")
    => creature(Grass, 3)
        .evolves("Hippopotas")
        .attacks(vec![
            plain_attack(cost_c(3), 90)?,
            plain_attack(EnergyCost::single(Fighting, 1, 3), 140)?,
        ]);

    "54" basic("Bloodmoon Ursaluna", Fighting, 150).cats(&[ReactiveTrigger, ActiveAttackDamage])
        .verified("Benching it from hand during its owner's turn optionally lets up to two Basic Fighting Energy cards attach from hand onto it without disclosing hidden hand contents before the choice. Its attack deals 100 plus 30 per damage counter on the opposing Active."),
        reprints [("SFA", "25")]
    => creature(Grass, 4)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::HandNonEmpty(Actor));
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 2, 1),
            100,
            |b| {
                b.deal_scaled_damage(100, 30, DamageScale::OppActiveDamageCounters, false);
            },
        )?]);

    "55" basic("Great Tusk", Fighting, 140).traits(crate::traits::TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/PRE/55; https://www.tcgplayer.com/product/610467/ (Ancient tag)", "Ancient Basic Fighting, 140 HP, Psychic weakness, retreat 3. Two Colorless mill the top card of the opponent's deck, or 4 cards total when an Ancient Supporter was played from hand this turn. Two Fighting plus two Colorless deal 160."),
        reprints [("TEF", "97")]
    => creature(Psychic, 3).attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.if_else(
                Condition::SupporterPlayedThisTurn {
                    trait_mask: crate::traits::TRAIT_ANCIENT,
                },
                |b| {
                    b.discard_top_deck(Opponent, 4);
                },
                |b| {
                    b.discard_top_deck(Opponent, 1);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 2), 160)?,
    ]);

    "56" basic("Sandy Shocks ex", Fighting, 220).ex().traits(crate::traits::TRAIT_ANCIENT)
        .cats(&[DiscardRecovery, ActiveAttackDamage, PlayRestrictionLock])
        .verified_src("https://limitlesstcg.com/cards/PRE/56; https://pkmncards.com/card/sandy-shocks-ex-prismatic-evolutions-pre-056/ (Ancient tag)", "Ancient Basic Fighting ex (2 Prizes), 220 HP, Grass weakness, retreat 2. Once per turn per copy, while the opponent has 4 or fewer Prizes left, attach one Basic Fighting Energy from discard to this creature. Two Fighting plus Colorless deal 200 and prevent this creature from attacking on its owner's next turn. Equivalent printing: https://limitlesstcg.com/cards/PRE/159."),
        reprints [("PRE", "159")]
    => creature(Grass, 2)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::OppPrizesAtMost(4),
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::BasicEnergyOfElement(Fighting),
                    min: 1,
                },
            ]);
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Fighting),
                1,
                1,
                PickDest::AttachToHost,
                false,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Fighting, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "59" stage1("Umbreon", Darkness, 110).cats(&[BenchSnipeDamage, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Darkness from Eevee, 110 HP, Grass weakness, retreat 1. One Darkness deals 50 to one chosen opposing creature ignoring Weakness, Resistance, and effects on that target. Darkness plus two Colorless deal 140 and prevent this creature from attacking during its owner's next turn.")
    => creature(Grass, 1)
        .evolves("Eevee")
        .attacks(vec![
            attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                b.bench_snipe_filtered(50, BoardFilter::Any, true, 1);
            })?,
            attack(EnergyCost::single(Darkness, 1, 2), 140, |b| {
                b.deal_active_damage(140)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            })?,
        ]);

    "61" basic("Sneasel", Darkness, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 60 HP, Grass weakness, free retreat. One Darkness deals 20 damage.")
    => creature(Grass, 0).attacks(vec![plain_attack(
        EnergyCost::single(Darkness, 1, 0),
        20,
    )?]);

    "62" basic("Houndour", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Grass weakness, retreat 1. One Darkness deals 20 damage.")
    => creature(Grass, 1).attacks(vec![plain_attack(
        EnergyCost::single(Darkness, 1, 0),
        20,
    )?]);

    "63" stage1("Houndoom", Darkness, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Darkness from Houndour, 120 HP, Grass weakness, retreat 1. One Darkness searches the deck for up to 2 Basic Energy cards, attaches them to friendly creatures in any split (revealed), and shuffles (no-op on empty deck). Darkness plus two Colorless deal 100.")
    => creature(Grass, 1)
        .evolves("Houndour")
        .attacks(vec![
            attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergy,
                        0,
                        2,
                        PickDest::AttachToChosenActorSlots,
                        true,
                    );
                    b.shuffle_deck(Actor);
                });
            })?,
            plain_attack(EnergyCost::single(Darkness, 1, 2), 100)?,
        ]);

    "64" stage2("Tyranitar ex", Darkness, 340).ex()
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Stage 2 Darkness ex (2 Prizes) evolving from Pupitar, 340 HP, Grass weakness, retreat 3. One Colorless deals 50 per Energy unit attached to this creature. Darkness plus two Colorless deal 150 and discard 1 random card from the opponent's hand (no-op if empty).")
    => creature(Grass, 3).evolves("Pupitar").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::HostEnergyOfElement(None), false);
        })?,
        attack(EnergyCost::single(Darkness, 1, 2), 150, |b| {
            b.deal_active_damage(150).discard_random_hand(Opponent, 1);
        })?,
    ]);

    "65" basic("Roaring Moon", Darkness, 140).traits(TRAIT_ANCIENT)
        .cats(&[ActiveAttackDamage])
        .verified("Ancient Basic Darkness, 140 HP, Grass weakness, retreat 2. Two Darkness deal 70 plus 10 per Ancient card in the actor's discard pile. Darkness plus three Colorless deal 120."),
        reprints [("TEF", "109")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Darkness, 2, 0), 70, |b| {
            b.deal_scaled_damage(
                70,
                10,
                DamageScale::ZoneCount(Actor, PickZone::Discard, CardFilter::HasTrait(TRAIT_ANCIENT)),
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 3), 120)?,
    ]);

    "66" basic("Bronzor", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, Fire weakness, Grass resistance (-30), retreat 1. Distinct from TEF/68 (Psychic). Metal plus Colorless deal 20.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 1), 20)?]);

    "68" basic("Heatran", Metal, 130).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal, 130 HP, Fire weakness, Grass resistance (-30), retreat 3. Distinct from TWM/123 (140 HP). Metal plus Colorless deal 40. Two Metal plus Colorless deal 130 and prevent this creature from attacking during its owner's next turn.")
    => creature(Fire, 3).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 1), 40)?,
        attack(EnergyCost::single(Metal, 2, 1), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "75" basic("Eevee ex", Colorless, 200).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Basic Colorless Tera ex, 200 HP, Fighting weakness, retreat 1. Any ex that evolves from Eevee may evolve from it when played from hand, with normal timing. Fire, Water and Lightning deal 200."),
        reprints [("PRE", "167"), ("SVP", "174")]
    => CardDraft {
        evolution_alias: Some((registry_species("Eevee"), CardFilter::RuleBoxCreature)),
        ..creature(Fighting, 1).attacks(vec![plain_attack(rwl, 200)?])
    };

    "76" basic("Snorlax ex", Colorless, 260).ex()
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Colorless ex (2 Prizes), 260 HP, Fighting weakness, retreat 4. Three Colorless deal 80. Four Colorless flip 3 coins and deal 120 damage per heads (0 damage on all tails).")
    => creature(Fighting, 4).attacks(vec![
        plain_attack(cost_c(3), 80)?,
        attack(cost_c(4), 0, |b| {
            damage_per_heads(b, 3, 120);
        })?,
    ]);

    "83" basic("Buneary", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, Fighting weakness, retreat 1. Distinct from MEG/107 and PFL/83 (70 HP). One Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "84" stage1("Lopunny", Colorless, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless evolving from Buneary, 90 HP, Fighting weakness, retreat 1. Two Colorless deal 90.")
    => creature(Fighting, 1)
        .evolves("Buneary")
        .attacks(vec![plain_attack(cost_c(2), 90)?]);

    "86" basic("Regigigas", Colorless, 160).cats(&[ActiveAttackDamage])
        .verified("Four Colorless pay for a 100-damage hit, increased to 330 against a Tera defender.")
    => creature(Fighting, 4).attacks(vec![attack(cost_c(4), 100, jewel_breaker)?]);

    "87" basic("Shaymin", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Lightning weakness, Fighting resistance (-30), retreat 1. Distinct from DRI/10 (Grass, bench shield). Two Colorless deal 60 and move 1 attached Energy from this creature to 1 friendly Benched creature (no-op if no Bench).")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(cost_c(2), 60, |b| {
        b.deal_active_damage(60).move_host_energy_to_bench(false);
    })?]);

    "88" basic("Furfrou", Colorless, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless, 100 HP, Fighting weakness, retreat 1. Passive Ability reduces incoming attack damage to this creature by 20 after Weakness and Resistance. Three Colorless deal 80.")
    => creature(Fighting, 1)
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 20 })
        .attacks(vec![plain_attack(cost_c(3), 80)?]);

    "89" basic("Hawlucha", Colorless, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 80 HP, Lightning weakness, Fighting resistance (-30), retreat 1. One Colorless deals 10, or 60 if the opposing Active is a Pokémon ex.")
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(cost_c(1), 10, |b| {
        b.if_else(
            Condition::ActiveMatches {
                seat: Opponent,
                filter: ACTIVE_EX,
            },
            |b| {
                b.deal_active_damage(60);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "90" basic("Noibat", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, Lightning weakness, Fighting resistance (-30), retreat 1. One Colorless deals 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 20)?]);

    "91" stage1("Noivern ex", Colorless, 270).ex()
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 1 Colorless ex (2 Prizes) evolving from Noibat, 270 HP, Lightning weakness, Fighting resistance (-30), retreat 1. One Colorless deals 50 and optionally switches this creature with 1 friendly Benched creature. Three Colorless deal 220 and 30 recoil damage to the attacker.")
    => creature(Lightning, 1).resist(Fighting).evolves("Noibat").attacks(vec![
        attack(cost_c(1), 50, |b| {
            b.deal_active_damage(50);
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
        attack(cost_c(3), 220, |b| {
            b.deal_active_damage(220).self_attack_damage(30);
        })?,
    ]);

    "95" tool("Binding Mochi").cats(&[ContinuousStatModifier])
        .verified("Poison on the holder adds 40 to its attack damage against the defending Active before type modifiers. The SFA/55 printing has the same effect (https://limitlesstcg.com/cards/SFA/55)."),
        reprints [("SFA", "55")]
    => passive(PassiveEffect::ActiveDamageBoostWhileCondition {
        cond: Condition::HostHasCondition(COND_POISONED),
        amount: 40,
    });

    "106" item("Earthen Vessel").traits(TRAIT_ANCIENT).cats(&[DeckSearchAndShuffle])
        .verified("Ancient Item whose cost is discarding one other hand card; searches the deck for zero to two Basic Energy cards, reveals them into hand, and shuffles (unplayable with an empty deck or no other hand card)."),
        reprints [("PAR", "163"), ("SFA", "96")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            1,
            1,
            PickDest::ActorDiscard,
            false,
        );
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            2,
            PickDest::ActorHand,
            true,
        );
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.shuffle_deck(Actor);
        });
    })?;

    "109" supporter("Friends in Paldea").cats(&[DrawCards])
        .verified("Supporter that draws three cards (requires a nonempty deck). Equivalent printing: https://limitlesstcg.com/cards/PRE/137."),
        reprints [("PRE", "137")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor)).draw(Actor, 3);
    })?;

    "112" supporter("Janine's Secret Art").cats(&[DeckSearchAndShuffle, ApplySpecialCondition])
        .verified("Supporter: pick up to 2 own Darkness creatures; each picked creature receives one basic Darkness Energy pulled from the deck, then shuffle; when the Active received Energy this way it becomes Poisoned. Reprints https://limitlesstcg.com/cards/SFA/59, https://limitlesstcg.com/cards/SFA/88 and https://limitlesstcg.com/cards/PRE/173 share this text."),
        reprints [("PRE", "173"), ("SFA", "59"), ("SFA", "88")]
    => trainer(|b| {
        let dark = BoardFilter::HasElement(Darkness);
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: dark,
            },
        ])
        .search_attach_to_chosen_board(dark, Darkness, 2, COND_POISONED);
    })?;

    "114" supporter("Lacey").cats(&[HandShuffleDraw])
        .verified("Supporter that shuffles its user's hand into their deck (skipping the shuffle when no other cards remain in hand), then draws four cards—or eight cards instead while the opponent has three or fewer Prize cards left. Equivalent printing: https://limitlesstcg.com/cards/PRE/175."),
        reprints [("PRE", "175"), ("SCR", "139"), ("SCR", "166"), ("SCR", "172")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ])
        .when(Condition::HandNonEmpty(Actor), |b| {
            b.shuffle_hand_into_deck(Actor);
        })
        .if_else(
            Condition::OppPrizesAtMost(3),
            |b| {
                b.draw(Actor, 8);
            },
            |b| {
                b.draw(Actor, 4);
            },
        );
    })?;

    "115" supporter("Larry's Skill").cats(&[DeckSearchAndShuffle])
        .verified("Discard the whole hand, then search the deck for up to one creature, one Supporter, and one Basic Energy, reveal them into the hand, and shuffle."),
        reprints [("PRE", "139")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
        ])
        .discard_hand_down_to(Actor, 0)
        .search_deck_triple_to_hand([
            CardFilter::AnyCreature,
            CardFilter::Supporter,
            CardFilter::BasicEnergy,
        ]);
    })?;

    "116" item("Max Rod").ace_spec().cats(&[DiscardRecovery])
        .verified("ACE SPEC Item (rarity line on the official database entry https://www.pokemon.com/us/pokemon-tcg/pokemon-cards/series/sv8pt5/116/). Return one to five cards from your discard pile to hand, each a Pokémon or a Basic Energy in any mix; unplayable without at least one such card.")
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: CardFilter::CreatureOrBasicEnergy,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            CardFilter::CreatureOrBasicEnergy,
            1,
            5,
            PickDest::ActorHand,
            true,
        );
    })?;

    "120" supporter("Professor Sada's Vitality").traits(TRAIT_ANCIENT).cats(&[DiscardRecovery, DrawCards])
        .verified("Supporter requiring at least one friendly Ancient creature in play and one Basic Energy in the user's discard pile: pick one or two distinct friendly Ancient creatures, attach one discarded Basic Energy to each, then draw three cards.")
    => trainer(|b| {
        let ancient = BoardFilter::HasTrait(TRAIT_ANCIENT);
        b.preconditions([
            Condition::HasBoardMatching {
                seat: Actor,
                filter: ancient,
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
            ancient,
            1,
            2,
            0,
            false,
            0,
        )
        .when(Condition::LastCountPositive, |b| {
            b.draw(Actor, 3);
        });
    })?;

    "122" supporter("Professor's Research").cats(&[DrawCards])
        .verified("Supporter that discards the rest of its user's hand and draws seven cards (playable while either discarding a card or drawing from a nonempty deck does something). Equivalent printings: https://limitlesstcg.com/cards/PRE/123, https://limitlesstcg.com/cards/PRE/124, https://limitlesstcg.com/cards/PRE/125."),
        reprints [("PRE", "123"), ("PRE", "124"), ("PRE", "125")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasHandDiscardable(1),
        ])
        .discard_hand_down_to(Actor, 0)
        .draw(Actor, 7);
    })?;

    "127" item("Roto-Stick").cats(&[DeckSearchAndShuffle])
        .verified("Inspect the first four privately. Any Supporters the player keeps become public as they enter hand. Randomize the remaining deck.")
    => trainer(|b| {
        // A nonempty deck still gets shuffled when all four inspected cards are kept.
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_revealed(4, 0, 4, CardFilter::Supporter, TopDeckRest::Bottom)
            .when(Condition::DeckNonEmpty(Actor), |b| {
                b.shuffle_deck(Actor);
            });
    })?;

    "130" item("Techno Radar").traits(TRAIT_FUTURE).cats(&[DeckSearchAndShuffle])
        .verified("Item whose cost is discarding one other hand card; searches the deck for zero to two Future creatures, reveals them into hand, and shuffles (unplayable with an empty deck or no other hand card).")
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            1,
            1,
            PickDest::ActorDiscard,
            false,
        );
        pick(
            b,
            PickZone::Deck,
            CardFilter::CreatureWithTrait(TRAIT_FUTURE),
            0,
            2,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "131" item("Treasure Tracker").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/PRE/131; official-rulebook-2026-02", "ACE SPEC Item: searches the deck for zero to five Tool cards, reveals them into hand, and shuffles (requires a nonempty deck).")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::Tool,
            0,
            5,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "135" supporter("Brassius").cats(&[HandShuffleDraw])
        .verified("Supporter that counts the remaining cards in its user's hand, shuffles them into the deck when nonempty (no shuffle with zero other cards), and draws that count plus one.")
    => trainer(|b| {
        b.any_preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ])
        .if_else(
            Condition::HandNonEmpty(Actor),
            |b| {
                b.shuffle_hand_into_deck(Actor)
                    .draw_per_last_count(1)
                    .draw(Actor, 1);
            },
            |b| {
                b.draw(Actor, 1);
            },
        );
    })?;

    "140" supporter("Mela").cats(&[DiscardRecovery, DrawCards])
        .verified("Supporter gated on a friendly Knock Out during the opponent's previous turn and at least one Basic Fire Energy in the user's discard pile: attaches one discarded Basic Fire Energy to a chosen friendly creature, then draws up to six cards in hand.")
    => trainer(|b| {
        let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
        b.preconditions([
            Condition::OppKoLastTurn,
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: basic_fire,
                min: 1,
            },
        ]);
        pick(
            b,
            PickZone::Discard,
            basic_fire,
            1,
            1,
            PickDest::AttachToChosenActorSlots,
            false,
        );
        b.draw_until_hand_size(6);
    })?;

    "157" basic("Iron Valiant ex", Psychic, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Future Basic Psychic ex (2 Prizes), 220 HP, Metal weakness, retreat 2. Once per turn per copy, when it moves from its owner's Bench to the Active Spot during their turn (not via KO promotion), its owner may place 2 damage counters on 1 opposing creature. Psychic, Psychic and Colorless deal 200 and prevent this creature from attacking during its owner's next turn.")
    => creature(Metal, 2)
        .trigger(trigger(
            TriggerKind::OnMoveBenchToActive,
            true,
            None,
            |b| {
                b.place_counters_on_chosen_opp_slot(2);
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?]);

    "164" stage1("Gholdengo ex", Metal, 260).ex()
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 1 Metal ex (2 Prizes) evolving from Gimmighoul, 260 HP, Fire weakness, Grass resistance (-30), retreat 2. Once per turn per copy (requires nonempty deck), draw 2 cards if in the Active Spot or 1 card otherwise. One Metal discards any number of Basic Energy cards from hand (revealed on discard) and deals 50 damage per discarded card.")
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Gimmighoul")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor)).if_else(
                Condition::HostIsActive,
                |b| {
                    b.draw(Actor, 2);
                },
                |b| {
                    b.draw(Actor, 1);
                },
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Element::Metal, 1, 0), 0, |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergy,
                0,
                ANY_AMOUNT,
                PickDest::ActorDiscard,
                true,
            );
            b.deal_scaled_damage(0, 50, DamageScale::LastCount, false);
        })?]);
}
fn jewel_breaker(b: &mut ProgramBuilder) {
    let base = b.declare_label();
    let bonus = b.declare_label();
    let count = |filter, min| Condition::BoardCountAtLeast {
        seat: Opponent,
        filter,
        min,
    };
    // Only the Active can contribute to the board count without contributing to
    // the Bench count. At the highest occupied threshold, a tie means base damage.
    for n in (1..=(prizeline_core::MAX_BOARD_SLOTS / 2) as u8).rev() {
        b.jump_if_to(count(BoardFilter::BenchWithTrait(TRAIT_TERA), n), base)
            .jump_if_to(count(BoardFilter::HasTrait(TRAIT_TERA), n), bonus);
    }
    b.bind_label(base).deal_active_damage(100).halt();
    b.bind_label(bonus).deal_active_damage(330);
}

/// Wafting Heal: optional evolve-from-hand trigger healing a damaged Active Grass ally
/// and discarding all Energy attached to it.
fn pre_8_whimsicott_trigger(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let active_damaged_grass = slot_pred(
        preds,
        SlotPred {
            position: Position::Active,
            element: Some(Element::Grass),
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    let mut b = ProgramBuilder::new();
    b.precondition(Condition::HasBoardMatching {
        seat: Actor,
        filter: active_damaged_grass,
    })
    .heal_slot_and_discard_attached_energy(Actor, active_damaged_grass);
    draft.trigger = Some(TriggerDraft {
        kind: TriggerKind::OnEvolveFromHand,
        optional: true,
        named_group_bit: None,
        program: b.build_with_predicates(preds)?,
    });
    Ok(draft)
}

// No additional helper functions or constants needed for slice PRE_04_92_142.
