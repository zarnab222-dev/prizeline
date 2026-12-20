//! `ASC`: canonical printings, reprint aliases, and card authoring.
use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, TriggerDraft, ability, attack, cost_c, cost_p, pick, plain_attack,
    prog, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, Comparison, DamageScale, HitKind, HostLockKind, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::predicates::{CardPred, Predicates, SlotPred};
use prizeline_core::spec::{CostScope, EnergyProvision};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_PARALYZED, CardFilter, Condition, EffectKind,
    Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, Stage, Supertype, TriggerKind,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

define_set! {
    "ASC";
    prelude {
        use Element::{
            Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Hand};
        use RelSeat::Actor;
        use PickDest::{ActorDiscard, ActorHand};
        let water = EnergyCost::single(Water, 1, 0);
        let dragon_cost = EnergyCost::dual(Water, 1, Lightning, 1, 0);
    }

    "8" basic("Chikorita", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("One Colorless reduces the defender's outgoing damage by 20 on its next turn. Two Grass deal 30.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(20), 2);
        })?,
        plain_attack(EnergyCost::single(Element::Grass, 2, 0), 30)?,
    ]);

    "9" stage1("Bayleef", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Two Grass units pay for a 60-damage attack.")
    => creature(Fire, 2)
        .evolves("Chikorita")
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?]);

    "10" stage2("Mega Meganium ex", Grass, 360).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Three Colorless pay for 70 damage plus 50 per Grass unit on the attacker."),
        reprints [("ASC", "272")]
    => creature(Fire, 2)
        .evolves("Bayleef")
        .attacks(vec![attack(cost_c(3), 70, |b| {
            b.deal_scaled_damage(70, 50, DamageScale::HostEnergyOfElement(Some(Grass)), false);
        })?]);

    "11" basic("Wurmple", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Grass hits for 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "12" stage1("Silcoon", Grass, 90)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Grass from Wurmple, 90 HP, weak Fire, retreat 3. Optional on-evolve-from-hand trigger: if deck and bench space allow, search the deck for up to one Silcoon or Cascoon, place it directly onto the Bench, then shuffle. One Grass hits for 30.")
    => CardDraft {
        with_predicates: Some(asc_12_silcoon_draft),
        ..creature(Fire, 3)
            .evolves("Wurmple")
            .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 30)?])
    };

    "14" stage1("Cascoon", Grass, 90).cats(&[SwitchActive])
        .verified("Stage 1 Grass from Wurmple, 90 HP, weak Fire, retreat 3. One Grass swaps the Active with a chosen friendly Benched creature (no-op when the Bench is empty).")
    => creature(Fire, 3)
        .evolves("Wurmple")
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.when(Condition::HasBenchCreature(Actor), |b| {
                b.switch_active(Actor);
            });
        })?]);

    "16" basic("Budew", Grass, 30).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft("Zero-energy attack applying next-turn opponent Item lock"),
        reprints [("PRE", "4"), ("ASC", "221")]
    => creature(Fire, 0).attacks(vec![attack(EnergyCost::FREE, 10, |b| {
        b.deal_active_damage(10)
            .add_seat_lock(EffectKind::ItemLock, 2);
    })?]);

    "17" basic("Grubbin", Grass, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 2. Two Colorless flip a coin for a single hit of 40 on heads or 10 on tails.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(2), 10, |b| {
        flip_damage(b, 40, 10);
    })?]);

    "20" basic("Charmander", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Fire Claws hits for 30 with one Fire and one additional Energy.")
    => creature(Element::Water, 1).attacks(vec![plain_attack(
        EnergyCost::single(Element::Fire, 1, 1),
        30,
    )?]);

    "21" stage1("Charmeleon", Fire, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Charmander, 100 HP, weak Water, retreat 1. Fire plus Colorless hits for 50. Distinct from PFL/12 (110 HP, retreat 2, [R] 40).")
    => creature(Water, 1)
        .evolves("Charmander")
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 50)?]);

    "22" stage2("Mega Charizard Y ex", Fire, 360).mega_ex()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Mega Evolution ex (three Prizes). Two Fire plus one more: pay three Energy units off the attacker, then hit any single opposing creature for 280; Weakness and Resistance only count against the Active."),
        reprints [("ASC", "294")]
    => creature(Element::Water, 1)
        .evolves("Charmeleon")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 280, |b| {
            b.bench_snipe_filtered(280, BoardFilter::Any, false, 1)
                .discard_host_energy_by_units(3);
        })?]);

    "23" basic("Ethan's Slugma", Fire, 80).traits(TRAIT_ETHAN).cats(&[ActiveAttackDamage])
        .verified("Basic Fire with Ethan's trait, 80 HP, weak Water, retreat 2. One Fire hits for 20.")
    => creature(Water, 2).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?]);

    "24" stage1("Ethan's Magcargo", Fire, 130).traits(TRAIT_ETHAN)
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 1 Fire from Ethan's Slugma with Ethan's trait, 130 HP, weak Water, retreat 3. Retreat Cost is zero while it has no Energy attached. Three Fire discard 0 to 5 Fire-providing Energy cards from itself and deal 70 per card discarded. Equivalent printing: https://limitlesstcg.com/cards/ASC/222."),
        reprints [("ASC", "222")]
    => creature(Water, 3)
        .evolves("Ethan's Slugma")
        .passive(PassiveEffect::ZeroRetreatIfNoEnergy)
        .attacks(vec![attack(EnergyCost::single(Fire, 3, 0), 0, |b| {
            b.move_host_energy(
                0,
                ASC_24_LAVA_BURST_MAX,
                CardFilter::EnergyProviding(Fire),
                false,
                false,
            )
            .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?]);

    "27" basic("Numel", Fire, 80).cats(&[ReactiveTrigger, ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 3. Ability: whenever this creature is in the Active Spot and is damaged by an attack from an opposing creature (even if Knocked Out), the attacking creature is now Burned (only while it is still Active). Fire plus Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/ASC/223."),
        reprints [("ASC", "223")]
    => creature(Water, 3)
        .trigger(trigger(TriggerKind::OnActiveDamagedByOppAttack, false, None, |b| {
            b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 20)?]);

    "28" stage1("Camerupt", Fire, 140).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fire from Numel, 140 HP, weak Water, retreat 3. One Fire hits for 110 only while the opposing Active is Burned (otherwise no effect). Fire plus three Colorless deal 170 and discard two Energy units from the attacker.")
    => CardDraft {
        with_predicates: Some(asc_28_camerupt_attacks),
        ..creature(Water, 3).evolves("Numel")
    };

    "29" basic("Tepig", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire hits for 20.")
    => creature(Water, 2).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?]);

    "30" stage1("Pignite", Fire, 110).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Fire from Tepig, 110 HP, weak Water, retreat 3. Two Fire plus Colorless deal 70 and leave the opposing Active Burned.")
    => creature(Water, 3)
        .evolves("Tepig")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 70, |b| {
            b.deal_active_damage(70)
                .apply_condition(Opponent, COND_BURNED);
        })?]);

    "31" stage2("Mega Emboar ex", Fire, 380).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Mega Evolution Fire ex (three Prizes) from Pignite, 380 HP, weak Water, retreat 4. Two Fire plus Colorless hit the opposing Active for 320 and deal 60 recoil damage to the attacker. Equivalent printing: https://limitlesstcg.com/cards/ASC/273."),
        reprints [("ASC", "273")]
    => creature(Water, 4)
        .evolves("Pignite")
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 320, |b| {
            b.deal_active_damage(320).self_attack_damage(60);
        })?]);

    "34" basic("Salandit", Fire, 70).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire deals 30 and discards one Energy unit from the attacker.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
        b.deal_active_damage(30).discard_host_energy_by_units(1);
    })?]);

    "36" basic("Scorbunny", Fire, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless deals 10 to the opposing Active, or 20 on heads. Equivalent printing: https://limitlesstcg.com/cards/ASC/225."),
        reprints [("ASC", "225")]
    => creature(Water, 1).attacks(vec![attack(cost_c(1), 10, |b| {
        flip_damage(b, 20, 10);
    })?]);

    "37" stage1("Raboot", Fire, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire evolving from Scorbunny, 90 HP, weak Water, retreat 1. One Fire deals 30; Fire plus two Colorless deal 60.")
    => creature(Water, 1).evolves("Scorbunny").attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Fire, 1, 2), 60)?,
    ]);

    "38" stage2("Cinderace ex", Fire, 320).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, BenchSnipeDamage, PlayRestrictionLock])
        .verified("Stage 2 Fire Tera ex evolving from Raboot (2 Prizes), 320 HP, weak Water, free retreat. Tera shields it from all attack damage while Benched. Fire plus two Colorless deal 280 and lock this same attack slot during its owner's next turn. Fire, Fighting, and Darkness deal 180 to one chosen opposing creature (Weakness and Resistance only on the Active).")
    => creature(Water, 0).evolves("Raboot").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 2), 280, |b| {
            b.deal_active_damage(280)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
        attack(EnergyCost::triple(Fire, 1, Fighting, 1, Darkness, 1, 0), 180, |b| {
            b.bench_snipe_damage(180);
        })?,
    ]);

    "39" basic("Psyduck", Water, 70).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .draft("Suppress self-knockout abilities on both sides of the field."),
        reprints [("ASC", "226"), ("MEP", "7")]
    => creature(Lightning, 1)
        .passive(PassiveEffect::LockSelfKoAbilities)
        .attacks(vec![plain_attack(cost_c(2), 20)?]);

    "40" stage1("Golduck", Water, 120).cats(&[PlayRestrictionLock, ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Psyduck, 120 HP, weak Lightning, retreat 1. Continuous Ability shuts off self-knockout Abilities across both boards. Three Colorless deal 60 plus 20 per Water Energy unit attached to this attacker.")
    => creature(Lightning, 1)
        .evolves("Psyduck")
        .passive(PassiveEffect::LockSelfKoAbilities)
        .attacks(vec![attack(cost_c(3), 60, |b| {
            b.deal_scaled_damage(60, 20, DamageScale::HostEnergyOfElement(Some(Water)), false);
        })?]);

    "41" basic("Totodile", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 1. Two Water deal 40 to the opposing Active and 10 recoil damage to the attacker.")
    => creature(Lightning, 1).attacks(vec![attack(EnergyCost::single(Water, 2, 0), 40, |b| {
        b.deal_active_damage(40).self_attack_damage(10);
    })?]);

    "42" stage1("Croconaw", Water, 100).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Water evolving from Totodile, 100 HP, weak Lightning, retreat 2. Two Water deal 50, then heads discards one Energy attached to the opposing Active.")
    => creature(Lightning, 2).evolves("Totodile").attacks(vec![attack(
        EnergyCost::single(Water, 2, 0),
        50,
        |b| {
            b.deal_active_damage(50).on_heads(|b| {
                discard_opp_active_energy(b, false);
            });
        },
    )?]);

    "43" stage2("Mega Feraligatr ex", Water, 370).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Mega Evolution ex Stage 2 evolving from Croconaw (3 Prizes), 370 HP, weak Lightning, retreat 3. Two Water plus Colorless deal 200, or 400 when the opposing Active already carries at least one damage counter. Equivalent printing: https://limitlesstcg.com/cards/ASC/274."),
        reprints [("ASC", "274")]
    => creature(Lightning, 3).evolves("Croconaw").attacks(vec![attack(
        EnergyCost::single(Water, 2, 1),
        200,
        |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(400);
                },
                |b| {
                    b.deal_active_damage(200);
                },
            );
        },
    )?]);

    "44" basic("Sneasel", Water, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Water, 70 HP, weak Metal, retreat 1. One Water deals 10. Two Water deal 30 and prevent the defending Active from retreating during the opponent's next turn.")
    => creature(Metal, 1).attacks(vec![
        plain_attack(water, 10)?,
        attack(EnergyCost::single(Water, 2, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
    ]);

    "45" stage1("Weavile", Water, 100).cats(&[ActiveAttackDamage, EnergyRemoval, ApplySpecialCondition])
        .verified("Stage 1 Water evolving from Sneasel, 100 HP, weak Metal, retreat 1. One Water deals 40. Two Water deal 70, discard every Energy attached to the attacker, and Paralyze the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/ASC/228."),
        reprints [("ASC", "228")]
    => creature(Metal, 1).evolves("Sneasel").attacks(vec![
        plain_attack(water, 40)?,
        attack(EnergyCost::single(Water, 2, 0), 70, |b| {
            b.deal_active_damage(70)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false)
                .apply_condition(Opponent, COND_PARALYZED);
        })?,
    ]);

    "46" basic("Snorunt", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Deals 10 for one Water and has Metal weakness."),
        reprints [("ASC", "227")]
    => creature(Metal, 1).attacks(vec![plain_attack(water, 10)?]);

    "47" stage1("Mega Froslass ex", Water, 310).mega_ex()
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Scales by 50 per opposing hand card. Its other attack deals 150 and inflicts Sleep."),
        reprints [("ASC", "265"), ("ASC", "275")]
    => creature(Metal, 1).evolves("Snorunt").attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 50, DamageScale::HandSize(Opponent), false);
        })?,
        attack(EnergyCost::single(Water, 1, 2), 150, |b| {
            b.deal_active_damage(150)
                .apply_condition(Opponent, COND_ASLEEP);
        })?,
    ]);

    "48" basic("Regice ex", Water, 230).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage, EnergyRemoval, ApplySpecialCondition])
        .verified("The first attack attaches up to two Basic Water Energy cards from discard onto itself. The second deals 140, discards two Energy units from itself, and leaves the opposing Active Paralyzed.")
    => creature(Element::Metal, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Water),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
        })?,
        attack(EnergyCost::single(Water, 1, 3), 140, |b| {
            b.deal_active_damage(140)
                .discard_host_energy_by_units(2)
                .apply_condition(Opponent, COND_PARALYZED);
        })?,
    ]);

    "49" basic("N's Vanillite", Water, 60).traits(TRAIT_N)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Water N's creature, 60 HP, weak Metal, retreat 1. One Colorless searches the deck for up to two Basic creatures onto the Bench and shuffles (no-op if deck is empty or Bench is full). Water plus Colorless deals 20.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Water, 1, 1), 20)?,
    ]);

    "50" stage1("N's Vanillish", Water, 100).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 Water N's creature evolving from N's Vanillite, 100 HP, weak Metal, retreat 1. One Colorless deals 20. Water plus two Colorless deal 60 and stop the defending Active from attacking during the opponent's next turn.")
    => creature(Metal, 1).evolves("N's Vanillite").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Water, 1, 2), 60, |b| {
            b.deal_active_damage(60).apply_slot_lock(
                SlotTarget::OppActive,
                HostLockKind::CantAttack,
                DURING_OPP_NEXT_TURN,
            );
        })?,
    ]);

    "51" stage2("N's Vanilluxe", Water, 150).traits(TRAIT_N)
        .cats(&[PlaceDamageCounters, ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 2 Water N's creature evolving from N's Vanillish, 150 HP, weak Metal, retreat 2. Two Colorless double the damage counters on every opposing creature (respecting effect shields and bench-counter Stadiums). Water plus two Colorless deal 120 to the opposing Active and 10 to each opposing Benched creature (no Weakness/Resistance on Bench).")
    => creature(Metal, 2).evolves("N's Vanillish").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.multiply_opp_counters_with_min(9, 9, 2);
        })?,
        attack(EnergyCost::single(Water, 1, 2), 120, |b| {
            b.deal_active_damage(120).targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::BenchOnly,
                picks: 1,
                distinct: true,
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

    "52" basic("Snom", Water, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 50 HP, weak Metal, retreat 1. One Water deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(water, 20)?]);

    "53" stage1("Frosmoth", Water, 110).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Stage 1 Water evolving from Snom, 110 HP, weak Metal, retreat 2. Once per turn per copy while Active, each player draws one card (requires at least one non-empty deck). Two Water deal 90 and move one Water-providing Energy card from this attacker to one of its owner's Benched creatures.")
    => creature(Metal, 2)
        .evolves("Snom")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .any_preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::DeckNonEmpty(Opponent),
                ])
                .draw(Actor, 1)
                .draw(Opponent, 1);
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 2, 0), 90, |b| {
            b.deal_active_damage(90).move_energy_between(
                BoardFilter::HostOnly,
                BoardFilter::BenchOnly,
                CardFilter::EnergyProviding(Water),
                1,
            );
        })?]);

    "54" basic("Glastrier", Water, 130)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, PlayRestrictionLock])
        .verified("Basic Water, 130 HP, weak Metal, retreat 2. One Water deals 20 to the opposing Active and 20 to one chosen opposing Benched creature (no Weakness/Resistance on Bench). Three Water deal 130 and lock this same attack slot during its owner's next turn.")
    => creature(Metal, 2).attacks(vec![
        attack(water, 20, |b| {
            b.deal_active_damage(20)
                .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(EnergyCost::single(Water, 3, 0), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "55" basic("Pikachu", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Lightning deals 10; Lightning plus Colorless deals 30.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?,
    ]);

    "56" stage1("Raichu", Lightning, 130)
        .cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Lightning evolving from Pikachu, 130 HP, weak Fighting, retreat 1. One Lightning deals 20, or 70 on heads. Two Lightning plus Colorless deal 150 and discard one Lightning Energy unit from the attacker.")
    => creature(Fighting, 1).evolves("Pikachu").attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 0), 20, |b| {
            flip_damage(b, 70, 20);
        })?,
        attack(EnergyCost::single(Lightning, 2, 1), 150, |b| {
            b.deal_active_damage(150)
                .discard_host_element_energy_by_units(1, Lightning);
        })?,
    ]);

    "58" basic("Voltorb ex", Lightning, 170).ex()
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning ex (2 Prizes), 170 HP, weak Fighting, retreat 1. Three Colorless flip coins until tails and deal 100 plus 100 per heads.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(3), 100, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(100, 100, DamageScale::LastCount, false);
    })?]);

    "59" basic("Tynamo", Lightning, 40)
        .verified("Hold Still removes one damage counter from the attacker."),
        reprints [("BLK", "30"), ("BLK", "113")]
    => creature(Fighting, 0).attacks(vec![attack(cost_c(1), 0, |b| {
        b.heal_active(10);
    })?]);

    "60" stage1("Eelektrik", Lightning, 90).cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Dynamotor recovers one discarded Basic Lightning onto a friendly reserve. Each copy can activate once per turn. Electric Ball hits for 50."),
        reprints [("BLK", "31"), ("BLK", "114")]
    => creature(Fighting, 2)
        .evolves("Tynamo")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasBenchCreature(Actor),
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: BASIC_LIGHTNING,
                    min: 1,
                },
            ]);
            pick(
                b,
                PickZone::Discard,
                BASIC_LIGHTNING,
                1,
                1,
                PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                false,
            );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 2, 1), 50)?]);

    "61" stage2("Mega Eelektross ex", Lightning, 350).mega_ex()
        .cats(&[BenchSnipeDamage, ActiveAttackDamage, EnergyRemoval, ApplySpecialCondition])
        .verified("Two Lightning hit two different opposing creatures for 60 each (Weakness and Resistance only on the Active). Three Lightning deal 190, then the attacker may discard two Lightning Energy units from itself to Paralyze the opposing Active."),
        reprints [("ASC", "266"), ("ASC", "278")]
    => creature(Fighting, 2).evolves("Eelektrik").attacks(vec![
        attack(EnergyCost::single(Lightning, 2, 0), 0, |b| {
            b.bench_snipe_filtered(60, BoardFilter::Any, false, 2);
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 190, |b| {
            // Mode 0 declines; mode 1 (offered only with two Lightning units
            // attached) pays the discard and Paralyzes the opposing Active.
            let decline = b.declare_label();
            let shock = b.declare_label();
            let done = b.declare_label();
            b.deal_active_damage(190)
                .choose_mode_to_when(&[
                    (None, decline),
                    (
                        Some(Condition::HostEnergyUnitsAtLeast {
                            element: Some(Lightning),
                            min: 2,
                        }),
                        shock,
                    ),
                ])
                .bind_label(decline)
                .jump_to(done)
                .bind_label(shock)
                .discard_host_element_energy_by_units(2, Lightning)
                .apply_condition(Opponent, COND_PARALYZED)
                .bind_label(done);
        })?,
    ]);

    "62" basic("Stunfisk", Lightning, 110)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock, ContinuousStatModifier])
        .verified("One Lightning deals 30; the defender cannot retreat during the next opposing turn and takes 100 more attack damage, after Weakness and Resistance, during the attacker owner's next turn.")
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN)
                .apply_slot_lock(
                    SlotTarget::OppActive,
                    HostLockKind::IncreaseDamageTaken(100),
                    UNTIL_END_OF_NEXT_OWN_TURN,
                );
        },
    )?]);

    "63" basic("Helioptile", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. Lightning plus Colorless deals 30.")
    => creature(Fighting, 1)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?]);

    "65" stage1("Charjabug", Lightning, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Lightning evolving from Grubbin (not yet in registry), 100 HP, Fighting weakness, retreat 2. Two Lightning deal 60.")
    => creature(Fighting, 2)
        .evolves("Grubbin")
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 2, 0), 60)?]);

    "66" stage2("Vikavolt", Lightning, 160).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 2 Lightning evolving from Charjabug, 160 HP, Fighting weakness, retreat 1. One Lightning deals 90 and switches the attacker with an own Benched Lightning creature if one exists. Two Lightning plus two Colorless deal 240. Equivalent printing: https://limitlesstcg.com/cards/ASC/230."),
        reprints [("ASC", "230")]
    => creature(Fighting, 1)
        .evolves("Charjabug")
        .attacks(vec![
            attack(EnergyCost::single(Lightning, 1, 0), 90, |b| {
                b.deal_active_damage(90).switch_own_matching_bench_to_active(
                    BoardFilter::BenchOfElement(Lightning),
                    false,
                );
            })?,
            plain_attack(EnergyCost::single(Lightning, 2, 2), 240)?,
        ]);

    "67" basic("Tapu Koko", Lightning, 120).cats(&[DrawCards, ActiveAttackDamage, EnergyRemoval])
        .verified("One Lightning, usable on the first turn even when going first, discards the whole hand then draws five. Two Lightning plus Colorless deal 130 and discard two Energy units from the attacker.")
    => {
        let mut fast_flight = attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
            // Discarding the hand is mandatory: min == max == hand size.
            pick(
                b,
                PickZone::Hand,
                CardFilter::Any,
                ANY_AMOUNT,
                ANY_AMOUNT,
                PickDest::ActorDiscard,
                true,
            );
            b.draw(Actor, 5);
        })?;
        fast_flight.usable_turn_one_going_first = true;
        CardDraft {
            weakness: Some(Fighting),
            retreat: 1,
            attacks: vec![
                fast_flight,
                attack(EnergyCost::single(Lightning, 2, 1), 130, |b| {
                    b.deal_active_damage(130).discard_host_energy_by_units(2);
                })?,
            ],
            ..CardDraft::default()
        }
    };

    "68" basic("Hop's Pincurchin ex", Lightning, 200).ex().traits(TRAIT_HOP)
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage, DrawCards])
        .verified("Basic Lightning Hop's ex (two Prizes), 200 HP, Fighting weakness, retreat 2. Ability: whenever this Active host takes attack damage from an opposing creature (even if knocked out), put 3 damage counters on that attacker. Two Lightning plus Colorless deal 120 and draw 2 cards.")
    => creature(Fighting, 2)
        .trigger(trigger(TriggerKind::OnActiveDamagedByOppAttack, false, None, |b| {
            b.act_on_attacker(AttackerAction::PlaceCounters(3));
        })?)
        .attacks(vec![attack(EnergyCost::single(Lightning, 2, 1), 120, |b| {
            b.deal_active_damage(120).draw(Actor, 2);
        })?]);

    "73" basic("Miraidon ex", Lightning, 220).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified("Basic Lightning Tera ex (two Prizes), 220 HP, Fighting weakness, retreat 1; Tera shields it from attack damage while Benched. One Lightning deals 40. Two Lightning plus Colorless deal 120, or 240 when the opposing Active is a Rule Box creature (Pokémon ex).")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(EnergyCost::single(Lightning, 1, 0), 40)?,
        attack(EnergyCost::single(Lightning, 2, 1), 120, |b| {
            b.if_else(
                Condition::OppActiveHasRuleBox,
                |b| {
                    b.deal_active_damage(240);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "74" basic("Clefairy", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Metal weakness, retreat 1. Two Colorless deal 40.")
    => creature(Metal, 1).attacks(vec![plain_attack(cost_c(2), 40)?]);

    "75" stage1("Clefable", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic evolving from Clefairy, 120 HP, Metal weakness, retreat 2. Two Colorless copy and execute one printed attack of the opposing Active creature (non-recursive). Psychic plus two Colorless deal 100.")
    => creature(Metal, 2)
        .evolves("Clefairy")
        .attacks(vec![
            attack(cost_c(2), 0, |b| {
                b.copy_opp_attack(BoardFilter::Any);
            })?,
            plain_attack(EnergyCost::single(Psychic, 1, 2), 100)?,
        ]);

    "77" basic("Team Rocket's Exeggcute", Psychic, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic Team Rocket's creature, 60 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic flips a coin for a single hit of 30 on heads or 10 on tails.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 0), 10, |b| {
            flip_damage(b, 30, 10);
        })?]);

    "80" basic("Togepi", Psychic, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 50 HP, Metal weakness, retreat 1. Two Colorless deal 30.")
    => creature(Metal, 1).attacks(vec![plain_attack(cost_c(2), 30)?]);

    "81" stage1("Togetic", Psychic, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic evolving from Togepi, 90 HP, Metal weakness, retreat 1. Two Colorless deal 30 and heal 30 damage from the attacking Active creature.")
    => creature(Metal, 1)
        .evolves("Togepi")
        .attacks(vec![attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?]);

    "83" basic("Marill", Psychic, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Hide costs one Colorless and deals no damage; on heads the user is shielded from opposing attack damage and attack effects through the next opposing turn. Flop costs Psychic plus Colorless for 20. Metal weakness, retreat 1."),
        reprints [("ASC", "232")]
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?,
    ]);

    "84" stage1("Azumarill ex", Psychic, 270).ex().cats(&[ActiveAttackDamage])
        .verified("Evolves from Marill. Bubble Gathering repeatedly moves one Energy card from another friendly creature to this host when a valid transfer exists. Three Colorless deal 60 plus 40 per Psychic Energy unit attached to this host.")
    => creature(Metal, 2)
        .evolves("Marill")
        .ability(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: true,
            requires_opp_ko_last_turn: false,
            program: prog(|b| {
                let energy = CardFilter::AnyEnergy;
                b.precondition(Condition::CanMoveEnergy {
                    src: BoardFilter::Any,
                    dst: BoardFilter::HostOnly,
                    energy,
                })
                .move_energy_between(
                    BoardFilter::Any,
                    BoardFilter::HostOnly,
                    energy,
                    1,
                );
            })?,
        })
        .attacks(vec![attack(cost_c(3), 60, |b| {
            b.deal_scaled_damage(
                60,
                40,
                DamageScale::HostEnergyOfElement(Some(Psychic)),
                false,
            );
        })?]);

    "85" basic("Misdreavus", Psychic, 60).cats(&[DeckSearchAndShuffle])
        .verified("Basic Psychic, 60 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic searches the deck for a card evolving from this host, evolves it directly (bypassing turn-played timing), and shuffles. Equivalent printing: https://limitlesstcg.com/cards/ASC/233."),
        reprints [("ASC", "233")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 0), 0, |b| {
            b.search_and_evolve_host_from_deck();
        })?]);

    "86" stage1("Mismagius", Psychic, 110).cats(&[ActiveAttackDamage, PlaceDamageCounters])
        .verified("Stage 1 Psychic evolving from Misdreavus, 110 HP, Darkness weakness, Fighting resistance, retreat 1. Psychic plus Colorless deals 60; if the opposing Active has a Special Condition after damage (before KO check), place 6 damage counters on one chosen opposing Benched creature.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Misdreavus")
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
            b.deal_active_damage(60)
                .when(Condition::OppActiveHasSpecialCondition, |b| {
                    b.when(Condition::HasBenchCreature(Opponent), |b| {
                        b.choose_board_slot(Opponent, BoardFilter::BenchOnly)
                            .place_counters_on_selected_slot(6);
                    });
                });
        })?]);

    "87" basic("Ralts", Psychic, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Colorless draws 1 card. One Psychic deals 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.draw(Actor, 1);
            })?,
            plain_attack(EnergyCost::single(Psychic, 1, 0), 10)?,
        ]);

    "88" stage1("Kirlia", Psychic, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic evolving from Ralts, 100 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic searches the deck for up to 3 creatures, reveals them into hand, and shuffles (skipped if deck is empty). One Psychic deals 30.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Ralts")
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 0), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        Deck,
                        CardFilter::AnyCreature,
                        0,
                        3,
                        ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                });
            })?,
            plain_attack(EnergyCost::single(Psychic, 1, 0), 30)?,
        ]);

    "89" stage2("Mega Gardevoir ex", Psychic, 360).mega_ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 2 Mega Evolution Psychic ex evolving from Kirlia (three Prizes), 360 HP, Darkness weakness, Fighting resistance, retreat 2. One Psychic lets its owner choose own Benched creatures (up to 8) and search the deck for 1 Basic Psychic Energy to attach to each, then shuffle (skipped if deck is empty or Bench is empty). One Psychic deals 50 per Psychic Energy unit attached across the attacker's board.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Kirlia")
        .attacks(vec![
            attack(EnergyCost::single(Psychic, 1, 0), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    b.search_attach_to_chosen_board(BoardFilter::BenchOnly, Psychic, 8, 0);
                });
            })?,
            attack(EnergyCost::single(Psychic, 1, 0), 0, |b| {
                b.deal_scaled_damage(
                    0,
                    50,
                    DamageScale::OwnBoardEnergyOfElement(Some(Psychic)),
                    false,
                );
            })?,
        ]);

    "90" basic("Shuppet", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic deals 20. Distinct from PBL 33.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 0), 20)?]);

    "93" basic("Swirlix", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Metal weakness, retreat 1. One Psychic deals 20.")
    => creature(Metal, 1).attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 0), 20)?]);

    "94" stage1("Slurpuff", Psychic, 120).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Psychic evolving from Swirlix, 120 HP, Metal weakness, retreat 2. One Psychic deals 40. Psychic plus Colorless deals 70. Equivalent printing: https://limitlesstcg.com/cards/ASC/236."),
        reprints [("ASC", "236")]
    => creature(Metal, 2)
        .evolves("Swirlix")
        .attacks(vec![
            plain_attack(EnergyCost::single(Psychic, 1, 0), 40)?,
            plain_attack(EnergyCost::single(Psychic, 1, 1), 70)?,
        ]);

    "95" basic("Hop's Phantump", Psychic, 70).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Splashing Dodge hits for 10. Heads shields the attacker against opposing attack damage and effects through the next opposing turn.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 10, |b| {
            b.deal_active_damage(10).on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?]);

    "96" stage1("Hop's Trevenant", Psychic, 140).traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 from Hop's Phantump. The one-Colorless attack hits for 30, or 130 when attack damage knocked out one of the user's Hop's creatures during the previous opposing turn. Psychic plus two Colorless hits for 90 and pins the defender in place through the next opposing turn."),
        reprints [("ASC", "237")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Hop's Phantump")
        .attacks(vec![
            attack(cost_c(1), 30, |b| {
                b.if_else(
                    Condition::OppAttackDamageKoLastTurnWithTrait(TRAIT_HOP),
                    |b| {
                        b.deal_active_damage(130);
                    },
                    |b| {
                        b.deal_active_damage(30);
                    },
                );
            })?,
            attack(EnergyCost::single(Psychic, 1, 2), 90, |b| {
                b.deal_active_damage(90)
                    .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
            })?,
        ]);

    "98" basic("Spectrier", Psychic, 120).cats(&[ActiveAttackDamage, EnergyRemoval, PlaceDamageCounters])
        .verified("Basic Psychic, 120 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic hits for 30. Two Psychic plus Colorless discard all Energy attached to the attacker and place 12 damage counters on one chosen opposing creature.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            plain_attack(cost_p(), 30)?,
            attack(EnergyCost::single(Psychic, 2, 1), 0, |b| {
                b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                    .place_counters_on_chosen_opp_slot(12);
            })?,
        ]);

    "100" basic("Team Rocket's Diglett", Fighting, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance])
        .verified("Basic Fighting with the Team Rocket trait, 60 HP, Grass weakness, retreat 1. One Fighting flips until tails, then discards one card from the top of the opposing deck per heads (capped at the deck's remaining cards).")
    => creature(Grass, 1).attacks(vec![attack(
        EnergyCost::single(Fighting, 1, 0),
        0,
        asc_100_relentless_burrowing,
    )?]);

    "102" basic("Hitmontop", Fighting, 100)
        .cats(&[HandShuffleDraw, ActiveAttackDamage])
        .verified("Basic Fighting, 100 HP, Psychic weakness, retreat 1. One Colorless shuffles the owner's hand into their deck and draws six cards. Fighting plus Colorless deals 50. Equivalent printing: https://limitlesstcg.com/cards/ASC/240."),
        reprints [("ASC", "240")]
    => creature(Psychic, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.shuffle_hand_into_deck(Actor).draw(Actor, 6);
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 1), 50)?,
    ]);

    "103" basic("Meditite", Fighting, 70)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Psychic weakness, retreat 1. One Colorless draws one card. One Fighting deals 10.")
    => creature(Psychic, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
    ]);

    "104" stage1("Medicham", Fighting, 120)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting evolving from Meditite, 120 HP, Psychic weakness, retreat 1. One Fighting deals 150 only when the attacker's owner has strictly seven cards in hand; otherwise it does nothing. Equivalent printing: https://limitlesstcg.com/cards/ASC/241."),
        reprints [("ASC", "241")]
    => creature(Psychic, 1)
        .evolves("Meditite")
        .attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 150, |b| {
            b.when(
                Condition::HandSize {
                    seat: Actor,
                    cmp: Comparison::Eq,
                    n: 7,
                },
                |b| {
                    b.deal_active_damage(150);
                },
            );
        })?]);

    "107" basic("Regirock ex", Fighting, 230).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Fighting ex (two Prizes), 230 HP, Grass weakness, retreat 3. One Colorless attaches zero to two Basic Fighting Energy cards from the owner's discard pile onto itself. Fighting plus three Colorless deal 140, or 280 when the opposing Active is a Stage 2 creature.")
    => creature(Grass, 3).attacks(vec![
        attack(cost_c(1), 0, |b| {
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                2,
                PickDest::AttachToHost,
                true,
            );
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

    "108" basic("Groudon", Fighting, 140)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 140 HP, Grass weakness, retreat 3. Two Fighting plus Colorless deal 80. Two Fighting plus two Colorless deal 150 to the opposing Active and 30 recoil attack damage to itself.")
    => creature(Grass, 3).attacks(vec![
        plain_attack(EnergyCost::single(Fighting, 2, 1), 80)?,
        attack(EnergyCost::single(Fighting, 2, 2), 150, |b| {
            b.deal_active_damage(150).self_attack_damage(30);
        })?,
    ]);

    "114" basic("Stunfisk ex", Fighting, 210).ex()
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Fighting ex (two Prizes), 210 HP, Grass weakness, retreat 2. One Fighting deals 30 and prevents the defending Active from retreating during the opponent's next turn. Fighting plus two Colorless deal 100, or 200 while the attacker has any damage counters on it. Equivalent printing: https://limitlesstcg.com/cards/ASC/252."),
        reprints [("ASC", "252")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Fighting, 1, 2), 100, |b| {
            b.if_else(
                Condition::HostDamaged,
                |b| {
                    b.deal_active_damage(200);
                },
                |b| {
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "115" basic("Pancham", Fighting, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Psychic weakness, retreat 2. One Colorless deals 20 to the opposing Active and 10 recoil attack damage to itself.")
    => creature(Psychic, 2).attacks(vec![attack(cost_c(1), 20, |b| {
        b.deal_active_damage(20).self_attack_damage(10);
    })?]);

    "116" basic("Mega Hawlucha ex", Fighting, 250).mega_ex()
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fighting Mega Evolution ex (three Prizes), 250 HP, Psychic weakness, retreat 1. Ability flips a coin when opposing attack damage would knock out this host; heads prevents the knockout and sets remaining HP to 10. Two Fighting plus Colorless deal 120, or 260 while discarding the Stadium in play if one is present. Equivalent printings: https://limitlesstcg.com/cards/ASC/268 and https://limitlesstcg.com/cards/ASC/283."),
        reprints [("ASC", "268"), ("ASC", "283")]
    => creature(Psychic, 1)
        .passive(PassiveEffect::CoinFlipSurviveKo { hp_left: 10 })
        .attacks(vec![attack(EnergyCost::single(Fighting, 2, 1), 120, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(260).discard_stadium();
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?]);

    "118" basic("Rolycoly", Fighting, 80)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 80 HP, Grass weakness, retreat 3. One Fighting deals 20.")
    => creature(Grass, 3).attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 20)?]);

    "119" stage1("Carkol", Fighting, 110)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting evolving from Rolycoly, 110 HP, Grass weakness, retreat 3. One Fighting deals 20 and cuts opposing attack damage taken by this host by 20 after Weakness and Resistance through the opponent's next turn. Fighting plus two Colorless deal 60.")
    => creature(Grass, 3)
        .evolves("Rolycoly")
        .attacks(vec![
            attack(EnergyCost::single(Fighting, 1, 0), 20, |b| {
                b.deal_active_damage(20).apply_host_lock(
                    HostLockKind::ReduceDamageTaken(20),
                    DURING_OPP_NEXT_TURN,
                );
            })?,
            plain_attack(EnergyCost::single(Fighting, 1, 2), 60)?,
        ]);

    "120" stage2("Coalossal", Fighting, 180)
        .cats(&[BenchSnipeDamage, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Fighting evolving from Carkol, 180 HP, Grass weakness, retreat 4. One Fighting deals 140 to one chosen opposing creature (Weakness and Resistance only on Active) only when at least 10 Basic Fighting Energy cards are in the owner's discard pile; otherwise it does nothing. Fighting plus three Colorless deal 220 and discard three Energy units from the attacker.")
    => creature(Grass, 4)
        .evolves("Carkol")
        .attacks(vec![
            attack(EnergyCost::single(Fighting, 1, 0), 140, |b| {
                b.when(
                    discarded(CardFilter::BasicEnergyOfElement(Fighting), 10),
                    |b| {
                        b.bench_snipe_damage(140);
                    },
                );
            })?,
            attack(EnergyCost::single(Fighting, 1, 3), 220, |b| {
                b.deal_active_damage(220).discard_host_energy_by_units(3);
            })?,
        ]);

    "121" basic("Koraidon ex", Fighting, 230).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/ASC/121; https://pkmncards.com/?s=koraidon+ex+ascended (tags: ex, Tera; no Ancient)", "Basic Fighting Tera ex, 230 HP, weak Psychic, retreat 2; the Tera rule shields it from all attack damage while Benched. [F][C] deals 50, or 170 when one of the attacker's creatures was Knocked Out by attack damage during the opponent's previous turn. [F][F][C] deals 200 and this creature cannot use that same attack during its owner's next turn. No other English printing.")
    => creature(Psychic, 2).attacks(vec![
        attack(
            EnergyCost::single(Fighting, 1, 1),
            ORICHALCUM_FANG_BASE,
            |b| {
                b.if_else(
                    Condition::OppAttackDamageKoLastTurn,
                    |b| {
                        b.deal_active_damage(ORICHALCUM_FANG_BASE + ORICHALCUM_FANG_BONUS);
                    },
                    |b| {
                        b.deal_active_damage(ORICHALCUM_FANG_BASE);
                    },
                );
            },
        )?,
        attack(EnergyCost::single(Fighting, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "123" basic("Gastly", Darkness, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, Fighting weakness, retreat 1. One Darkness deals 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?]);

    "127" stage1("Team Rocket's Honchkrow", Darkness, 130).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Rocket Feathers throws away any number of Team Rocket Supporters from the hand and hits for 60 per card thrown away. Hammer In is a flat 100.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves(MURKROW)
        .attacks(vec![
            attack(EnergyCost::colorless(2), 0, |b| {
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                    0,
                    ANY_NUMBER,
                    PickDest::ActorDiscard,
                    true,
                );
                b.deal_scaled_damage(0, 60, DamageScale::LastCount, false);
            })?,
            plain_attack(EnergyCost::single(Darkness, 1, 2), 100)?,
        ]);

    "128" basic("Poochyena", Darkness, 70)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. Darkness plus Colorless flips one coin and deals 50 on heads or 30 on tails as a single hit.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
        flip_damage(b, 50, 30);
    })?]);

    "129" stage1("Mightyena", Darkness, 120)
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Stage 1 Darkness from Poochyena, 120 HP, weak Grass, retreat 2. Darkness plus Colorless deals 50 and forces the opponent to switch a Benched creature into Active (opponent chooses). Two Darkness plus Colorless deal 130. Equivalent printing: https://limitlesstcg.com/cards/ASC/243."),
        reprints [("ASC", "243")]
    => creature(Grass, 2).evolves("Poochyena").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 50, |b| {
            b.deal_active_damage(50)
                .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 1), 130)?,
    ]);

    "130" basic("Galarian Zigzagoon", Darkness, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 10.")
    => creature(Grass, 1)
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?]);

    "131" stage1("Galarian Linoone", Darkness, 90)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 Darkness from Galarian Zigzagoon, 90 HP, weak Grass, retreat 2. One Darkness deals 20. Darkness plus Colorless deals 50.")
    => creature(Grass, 2).evolves("Galarian Zigzagoon").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 50)?,
    ]);

    "132" stage2("Galarian Obstagoon", Darkness, 170)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 2 Darkness from Galarian Linoone, 170 HP, weak Grass, retreat 2. Darkness plus Colorless deals 70 times the number of damage counters on the opposing Active. Darkness plus two Colorless deals 160 and discards 1 Energy card attached to this attacker. Equivalent printing: https://limitlesstcg.com/cards/ASC/245."),
        reprints [("ASC", "245")]
    => creature(Grass, 2).evolves("Galarian Linoone").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 0, |b| {
            b.deal_scaled_damage(0, 70, DamageScale::OppActiveDamageCounters, false);
        })?,
        attack(EnergyCost::single(Darkness, 1, 2), 160, |b| {
            b.deal_active_damage(160)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "134" basic("Scraggy", Darkness, 80)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 80 HP, weak Grass, retreat 2. Darkness plus Colorless deals 20 and discards a random card from the opponent's hand.")
    => creature(Grass, 2).attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 20, |b| {
        b.deal_active_damage(20).discard_random_hand(Opponent, 1);
    })?]);

    "135" stage1("Mega Scrafty ex", Darkness, 330).mega_ex()
        .cats(&[ReactiveTrigger, PlaceDamageCounters, ActiveAttackDamage])
        .verified("Stage 1 Darkness Mega Evolution ex from Scraggy (3 Prizes, Rule Box, Mega trait), 330 HP, weak Grass, retreat 2. Ability: whenever this creature is Active and takes damage from an opposing attack (even if Knocked Out), place 5 damage counters on the attacking creature. Two Darkness plus Colorless deal 160, discard a random card from the opponent's hand, and discard the top card of the opponent's deck. Equivalent printings: https://limitlesstcg.com/cards/ASC/270, https://limitlesstcg.com/cards/ASC/285."),
        reprints [("ASC", "270"), ("ASC", "285")]
    => creature(Grass, 2)
        .evolves("Scraggy")
        .trigger(trigger(TriggerKind::OnActiveDamagedByOppAttack, false, None, |b| {
            b.act_on_attacker(AttackerAction::PlaceCounters(5));
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 2, 1), 160, |b| {
            b.deal_active_damage(160)
                .discard_random_hand(Opponent, 1)
                .discard_top_deck(Opponent, 1);
        })?]);

    "138" basic("Vullaby", Darkness, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Lightning, resist Fighting, retreat 1. Two Colorless deal 20.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(2), 20)?]);

    "139" stage1("Mandibuzz ex", Darkness, 260).ex()
        .cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 1 Darkness ex from Vullaby (2 Prizes, Rule Box), 260 HP, weak Lightning, resist Fighting, retreat 1. Two Colorless deal 50 to one chosen opposing creature (Weakness and Resistance apply only on Active). Darkness plus two Colorless deal 160 and discard a random card from the opponent's hand.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Vullaby")
        .attacks(vec![
            attack(cost_c(2), 50, |b| {
                b.bench_snipe_damage(50);
            })?,
            attack(EnergyCost::single(Darkness, 1, 2), 160, |b| {
                b.deal_active_damage(160).discard_random_hand(Opponent, 1);
            })?,
        ]);

    "141" basic("Hoopa", Darkness, 120)
        .cats(&[DrawCards, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Darkness, 120 HP, weak Grass, retreat 2. One Colorless draws 2 cards. Two Darkness plus Colorless deal 130 and prevent this attacker from using attacks during its owner's next turn.")
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 2);
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 130, |b| {
            b.deal_active_damage(130)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "142" basic("Fezandipiti ex", Darkness, 210).ex().cats(&[DrawCards, BenchSnipeDamage])
        .draft("Last-turn-KO gated named-group draw 3 + 100 snipe to any opp slot"),
        reprints [("SFA", "38"), ("ASC", "288")]
    => creature(Fighting, 1)
        .ability(ability(Some(0), true, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .draw(Actor, 3);
        })?)
        .attacks(vec![attack(cost_c(3), 100, |b| {
            b.bench_snipe_damage(100);
        })?]);

    "144" basic("Mawile", Metal, 90)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Metal, 90 HP, weak Fire, resist Grass, retreat 1. One Colorless searches the deck for up to 2 Basic creatures, benches them, and shuffles (no-op if deck is empty or Bench is full). Metal plus two Colorless deal 90. Equivalent printing: https://limitlesstcg.com/cards/ASC/246."),
        reprints [("ASC", "246")]
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    b.when(Condition::HasBenchSpace(Actor), |b| {
                        pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                        b.shuffle_deck(Actor);
                    });
                });
            })?,
            plain_attack(EnergyCost::single(Metal, 1, 2), 90)?,
        ]);

    "145" basic("Registeel ex", Metal, 230).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Basic Metal ex (2 Prizes, Rule Box), 230 HP, weak Fire, resist Grass, retreat 3. One Colorless attaches up to 2 Basic Metal Energy cards from the discard pile to this attacker. Metal plus three Colorless deal 140 and reduce attack damage taken by this creature by 50 (after Weakness and Resistance) during the opponent's next turn.")
    => creature(Fire, 3)
        .resist(Grass)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                pick(
                    b,
                    PickZone::Discard,
                    CardFilter::BasicEnergyOfElement(Metal),
                    0,
                    2,
                    PickDest::AttachToHost,
                    true,
                );
            })?,
            attack(EnergyCost::single(Metal, 1, 3), 140, |b| {
                b.deal_active_damage(140)
                    .apply_host_lock(HostLockKind::ReduceDamageTaken(50), DURING_OPP_NEXT_TURN);
            })?,
        ]);

    "146" basic("Pawniard", Metal, 70)
        .cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Metal, 70 HP, weak Fire, resist Grass, retreat 1. One Metal deals 10 and forces the opponent to switch a Benched creature into Active (opponent chooses).")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 0), 10, |b| {
            b.deal_active_damage(10)
                .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
        })?]);

    "147" stage1("Bisharp", Metal, 120)
        .cats(&[ActiveAttackDamage, DrawCards])
        .verified("Stage 1 Metal from Pawniard, 120 HP, weak Fire, resist Grass, retreat 1. One Metal deals 50 and draws 2 cards.")
    => creature(Fire, 1)
        .resist(Grass)
        .evolves("Pawniard")
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 0), 50, |b| {
            b.deal_active_damage(50).draw(Actor, 2);
        })?]);

    "150" basic("Dratini", Dragon, 80).cats(&[ActiveAttackDamage])
        .verified("Headbutt hits for 30 with one Water and one Lightning.")
    => no_weakness(2).attacks(vec![plain_attack(dragon_cost, 30)?]);

    "151" stage1("Dragonair", Dragon, 100).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each energized copy can search once per turn, showing the Evolution it takes into hand before shuffling. Tail Snap hits for 60.")
    => no_weakness(2)
        .evolves("Dratini")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostHasEnergy(Colorless))
                .precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::EvolutionCreature,
                0,
                1,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(dragon_cost, 60)?]);

    "152" stage2("Mega Dragonite ex", Dragon, 370).mega_ex()
        .cats(&[SwitchActive, ActiveAttackDamage, EnergyRemoval])
        .verified("Each copy can bring a friendly Bench member forward once per turn, including itself. Its attack hits for 330 before the attacker sheds two Energy units."),
        reprints [("ASC", "271"), ("ASC", "290"), ("ASC", "295")]
    => no_weakness(2)
        .evolves("Dragonair")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HasBenchCreature(Actor))
                .switch_active(Actor);
        })?)
        .attacks(vec![attack(
            EnergyCost::dual(Water, 1, Lightning, 2, 0),
            330,
            |b| {
                b.deal_active_damage(330).discard_host_energy_by_units(2);
            },
        )?]);

    "153" basic("Rayquaza", Dragon, 120)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Dragon, 120 HP, no Weakness or Resistance, retreat 1. Lightning plus Colorless deals 20, or 110 if this creature moved from its owner's Bench to the Active Spot this turn. Fire plus Lightning plus Colorless deals 130.")
    => no_weakness(1).attacks(vec![
        attack(EnergyCost::single(Lightning, 1, 1), 20, |b| {
            b.if_else(
                Condition::HostMovedToActiveThisTurn,
                |b| {
                    b.deal_active_damage(110);
                },
                |b| {
                    b.deal_active_damage(20);
                },
            );
        })?,
        plain_attack(EnergyCost::dual(Fire, 1, Lightning, 1, 1), 130)?,
    ]);

    "155" basic("N's Zekrom", Dragon, 130).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft_src("https://limitlesstcg.com/cards/ASC/155", "The first attack bypasses effects on the defender. Using the second prevents either attack on the next friendly turn."),
        reprints [("MEP", "31")]
    => no_weakness(2).attacks(vec![
        attack(cost_c(3), 70, |b| {
            b.deal_scaled_damage(70, 0, DamageScale::None, true);
        })?,
        attack(EnergyCost::dual(Fire, 1, Lightning, 2, 1), 250, |b| {
            b.deal_active_damage(250)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?,
    ]);

    "156" basic("Noibat", Dragon, 70)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Dragon, 70 HP, no Weakness or Resistance, retreat 1. One Colorless searches the deck for up to 1 Tool card, reveals it, puts it into hand, and shuffles (no-op if deck is empty). Psychic plus Darkness deals 30.")
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Tool, 0, 1, ActorHand, true);
                b.shuffle_deck(Actor);
            });
        })?,
        plain_attack(EnergyCost::dual(Psychic, 1, Darkness, 1, 0), 30)?,
    ]);

    "157" stage1("Noivern", Dragon, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Dragon from Noibat, 120 HP, no Weakness or Resistance, free retreat. Two Colorless deal 40 and flip a coin; heads shields this creature from opposing attack damage and attack effects through the opponent's next turn. Psychic plus Darkness deals 70, or 140 while wearing a Tool.")
    => no_weakness(0)
        .evolves("Noibat")
        .attacks(vec![
            attack(cost_c(2), 40, |b| {
                b.deal_active_damage(40).on_heads(|b| {
                    b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
                });
            })?,
            attack(EnergyCost::dual(Psychic, 1, Darkness, 1, 0), 70, |b| {
                b.if_else(
                    Condition::HostMatches(BoardFilter::HasTool),
                    |b| {
                        b.deal_active_damage(140);
                    },
                    |b| {
                        b.deal_active_damage(70);
                    },
                );
            })?,
        ]);

    "162" basic("Team Rocket's Kangaskhan ex", Colorless, 230).ex().traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless Team Rocket ex (two Prizes), 230 HP, weak Fighting, retreat 2. Two Colorless flip four coins and deal 30 times the number of heads in a single hit. Three Colorless deal 120, or 220 if the user played a Team Rocket Supporter from hand this turn.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(2), 0, |b| damage_per_heads(b, 4, 30))?,
        attack(cost_c(3), 120, |b| {
            b.if_else(
                Condition::SupporterPlayedThisTurn {
                    trait_mask: TRAIT_TEAM_ROCKET,
                },
                |b| {
                    b.deal_active_damage(220);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "165" basic("Skitty", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Fighting, retreat 1. One Colorless deals 20.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "166" stage1("Delcatty", Colorless, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Skitty, 100 HP, weak Fighting, retreat 1. One Colorless deals 40. Two Colorless deal 40 per Energy unit attached across the opponent's entire board.")
    => creature(Fighting, 1)
        .evolves("Skitty")
        .attacks(vec![
            plain_attack(cost_c(1), 40)?,
            attack(cost_c(2), 0, |b| {
                b.deal_scaled_damage(
                    0,
                    40,
                    DamageScale::BoardEnergy {
                        seat: Opponent,
                        filter: BoardFilter::Any,
                        element: None,
                    },
                    false,
                );
            })?,
        ]);

    "167" basic("Zangoose ex", Colorless, 200).ex().cats(&[ActiveAttackDamage, DrawCards])
        .verified("Basic Colorless ex (two Prizes), 200 HP, weak Fighting, retreat 1. One Colorless deals 20 and draws two cards. Three Colorless deal 180 and put 30 recoil damage on the attacker.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 2);
        })?,
        attack(cost_c(3), 180, |b| {
            b.deal_active_damage(180).self_attack_damage(30);
        })?,
    ]);

    "172" basic("Mega Audino ex", Colorless, 270).mega_ex()
        .cats(&[CoinFlipChance, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("First attack: all three coins resolve before one hidden deck search for at most two basic Energy per heads, each attached to any friendly creature; the deck is randomized afterwards on every coin outcome. Second attack: 20 base plus 80 per Energy unit on the opposing Active. Mega rule box gives up three Prizes. Equivalent printing: https://limitlesstcg.com/cards/ASC/253."),
        reprints [("ASC", "253")]
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, kaleidowaltz)?,
        attack(cost_c(3), 20, |b| {
            b.deal_scaled_damage(20, 80, DamageScale::OppActiveAttachedEnergy, false);
        })?,
    ]);

    "176" basic("Drampa", Colorless, 130).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Colorless, 130 HP, weak Fighting, retreat 2. Two Colorless deal 50. Three Colorless deal 120 and bar this creature from using that same attack during its owner's next turn.")
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(cost_c(3), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "178" basic("Terapagos", Colorless, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 120 HP, weak Fighting, retreat 2. One Colorless searches the deck for up to three Basic Energy cards of distinct types, attaches them in any split to the owner's Tera creatures, and shuffles (does nothing on an empty deck; still shuffles when non-empty with zero Tera targets). Three Colorless deal 100.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.pick_from_zone(
                    Actor,
                    PickZone::Deck,
                    CardFilter::BasicEnergy,
                    0,
                    3,
                    true,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::Tera),
                    false,
                )
                .shuffle_deck(Actor);
            });
        })?,
        plain_attack(cost_c(3), 100)?,
    ]);

    "181" tool("Air Balloon").cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/ASC/181; official-rulebook-2026-02", "Tool, not ACE SPEC: its host's Retreat Cost is two Colorless lower (floored at zero)."),
        reprints [("BLK", "79"), ("MEG", "166")]
    => passive(PassiveEffect::RetreatCostReduction { amount: 2 });

    "185" supporter("Canari").cats(&[DeckSearchAndShuffle])
        .verified("Playing it requires discarding one other hand card as a cost, paid first. Then publicly fetch zero to four Lightning creatures from the deck and randomize it. Equivalent printings: https://limitlesstcg.com/cards/ASC/257 and https://limitlesstcg.com/cards/ASC/291."),
        reprints [("ASC", "257"), ("ASC", "291")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
        pick(
            b,
            Deck,
            CardFilter::CreatureOfElement(Lightning),
            0,
            4,
            ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "190" supporter("Iris's Fighting Spirit").cats(&[DrawCards])
        .verified("Supporter: discard one other card from hand as a cost, then draw until the hand holds six cards. Unplayable with no other card to discard, an empty deck, or seven or more other cards in hand (no draw would occur after the discard). Equivalent printing: https://limitlesstcg.com/cards/ASC/292."),
        reprints [("ASC", "292")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
            Condition::HandSizeBelow(ASC_190_IRIS_HAND_TARGET + 1),
        ]);
        pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
        b.draw_until_hand_size(ASC_190_IRIS_HAND_TARGET);
    })?;

    "191" tool("Light Ball").cats(&[ContinuousStatModifier])
        .verified("Tool: while attached to Pikachu ex, its attacks deal 50 additional damage to the opposing Active ex before Weakness and Resistance.")
    => CardDraft::default().gated_passive(
        Some(Condition::HostMatches(BoardFilter::HasSpecies(
            registry_species("Pikachu ex"),
        ))),
        PassiveEffect::HostDamageBoostVsFilter {
            defender: ACTIVE_EX,
            require_non_rule_box: false,
            amount: ASC_191_LIGHT_BALL_BONUS,
        },
    );

    "196" item("Night Stretcher").cats(&[DiscardRecovery])
        .verified_src("https://limitlesstcg.com/cards/ASC/196; official-rulebook-2026-02", "Item: one creature or one basic Energy card returns from the player's discard to hand; Special Energy and Trainers are never targets. Same text: https://limitlesstcg.com/cards/SFA/61."),
        reprints [("MEG", "173"), ("SFA", "61"), ("SSP", "251")]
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
            1,
            PickDest::ActorHand,
            true,
        );
    })?;

    "197" stadium("Nighttime Mine").cats(&[ContinuousStatModifier])
        .verified("While this Stadium is in play, attacks of every Tera creature on both sides need one additional Colorless Energy.")
    => passive(PassiveEffect::AttackCostModifier {
        scope: CostScope::Stadium(BoardFilter::Tera),
        colorless_delta: 1,
        any_type_reduction: 0,
        ignore_colorless: false,
    });

    "205" item("Team Rocket's Great Ball").traits(TRAIT_TEAM_ROCKET)
        .cats(&[CoinFlipChance, DeckSearchAndShuffle])
        .verified("Item with Team Rocket trait. Requires a nonempty deck. Flip a coin: heads fetches at most one Evolution Team Rocket creature into hand (revealed), tails fetches at most one Basic Team Rocket creature into hand (revealed); then shuffle.")
    => CardDraft {
        with_predicates: Some(asc_205_team_rockets_great_ball),
        ..CardDraft::default()
    };

    "206" tool("Team Rocket's Hypnotizer").traits(TRAIT_TEAM_ROCKET)
        .cats(&[ReactiveTrigger, ApplySpecialCondition])
        .verified("Tool with Team Rocket trait: when an Active Team Rocket creature wearing this card takes damage from an opposing attack (even a Knock Out), the attacking creature becomes Asleep if it is still Active.")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.when(
                Condition::HostMatches(BoardFilter::HasTrait(TRAIT_TEAM_ROCKET)),
                |b| {
                    b.act_on_attacker(AttackerAction::ApplyCondition(COND_ASLEEP));
                },
            );
        },
    )?);

    "212" item("Tool Scrapper")
        .verified("Discard one or two attached Tools across either player's board. The minimum of one is confirmed by the card-specific example in rule D-05 (https://trainers-asia.portal-pokemon.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=41). Equivalent printings: https://limitlesstcg.com/cards/DRX/116, https://limitlesstcg.com/cards/RCL/168, https://limitlesstcg.com/cards/RCL/208, https://limitlesstcg.com/cards/WHT/85, and https://limitlesstcg.com/cards/CRI/115."),
        reprints [("CRI", "115"), ("DRX", "116"), ("RCL", "168"), ("RCL", "208"), ("WHT", "85")]
    => trainer(|b| {
        b.any_preconditions([Actor, Opponent].map(|seat| Condition::HasBoardMatching {
            seat,
            filter: BoardFilter::HasTool,
        }))
        .discard_tools_range(Opponent, true, 1, 2);
    })?;

    "214" supporter("Urbain").cats(&[DrawCards])
        .verified("Supporter: requires a nonempty deck and draws three cards.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .draw(Actor, 3);
    })?;

    "215" supporter("Waitress").cats(&[DeckSearchAndShuffle])
        .verified("Supporter: requires a nonempty deck. Privately inspect the top six cards, optionally attach one Basic Energy found there to any friendly creature (publicly revealed on attach), and shuffle the remaining cards back into the deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick_to(
                ASC_215_WAITRESS_LOOK,
                0,
                1,
                CardFilter::BasicEnergy,
                TopDeckRest::ShuffleIntoDeck,
                false,
                PickDest::AttachToChosenActorSlots,
            );
    })?;

    "216" special_energy("Prism Energy").typed(Colorless).cats(&[ContinuousStatModifier])
        .verified("One unit: Colorless in general, but on a Basic host that single unit may stand in for any type. Same mechanics: https://limitlesstcg.com/cards/BLK/86."),
        reprints [("BLK", "86")]
    => energy(EnergyProvision::BasicHostAnyElement);

    "251" basic("Sprigatito ex", Grass, 200).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Grass ex (two Prizes), 200 HP, Fire weakness, retreat 1. One Colorless deals 20. Grass plus two Colorless deal 100 and heal 30 from the attacker.")
    => creature(Fire, 1).attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Grass, 1, 2), 100, |b| {
            b.deal_active_damage(100).heal_active(30);
        })?,
    ]);

    "258" supporter("Cheren").cats(&[DrawCards])
        .verified("Supporter: requires a nonempty deck and draws three cards.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .draw(Actor, 3);
    })?;

    "267" basic("Mega Diancie ex", Psychic, 270).mega_ex()
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Basic Psychic Mega Evolution ex (three Prizes), 270 HP, Metal weakness, retreat 1. Passive Ability lowers incoming attack damage by 30 after Weakness and Resistance. Two Psychic discard up to two Energy cards of any kind from the attacker and deal 120 per discarded card. Equivalent printing: https://limitlesstcg.com/cards/ASC/282."),
        reprints [("ASC", "282")]
    => creature(Metal, 1)
        .passive(PassiveEffect::DamageReductionFromAttacks { amount: 30 })
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 0, |b| {
            b.move_host_energy(0, 2, CardFilter::AnyEnergy, false, false)
                .deal_scaled_damage(0, 120, DamageScale::LastCount, false);
        })?]);

    "276" basic("Pikachu ex", Lightning, 200).ex().cats(&[ActiveAttackDamage])
        .verified("Basic Lightning ex (two Prizes), 200 HP, Fighting weakness, retreat 1. Two Lightning plus Colorless deal 120.")
    => creature(Fighting, 1).attacks(vec![plain_attack(
        EnergyCost::single(Lightning, 2, 1),
        120,
    )?]);
}
/// Upper bound for "any number" of hand discards; the VM clamps it to the hand size.
const ANY_NUMBER: u8 = 60;

pub(super) const MURKROW: &str = "Team Rocket's Murkrow";

/// Orichalcum Fang base damage and its bonus after a Knock Out by attack damage.
const ORICHALCUM_FANG_BASE: u16 = 50;

const ORICHALCUM_FANG_BONUS: u16 = 120;

/// Three coins resolve first; a single search then takes up to two basic Energy per heads.
/// All tails performs neither search nor shuffle (official rulebook §E-19).
fn kaleidowaltz(b: &mut ProgramBuilder) {
    let [t, ht, tt, six, four, two, shuffle, done] = [(); 8].map(|()| b.declare_label());
    b.flip_coin_jump_to(t) // first coin
        .flip_coin_jump_to(ht)
        .flip_coin_jump_to(four) // H H T
        .jump_to(six) // H H H
        .bind_label(ht)
        .flip_coin_jump_to(two) // H T T
        .jump_to(four) // H T H
        .bind_label(t)
        .flip_coin_jump_to(tt)
        .flip_coin_jump_to(two) // T H T
        .jump_to(four) // T H H
        .bind_label(tt)
        .flip_coin_jump_to(done) // T T T: no search, no shuffle
        .jump_to(two); // T T H
    for (label, max) in [(six, 6), (four, 4), (two, 2)] {
        b.bind_label(label);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            max,
            PickDest::AttachToChosenActorSlots,
            false,
        );
        if max > 2 {
            b.jump_to(shuffle);
        }
    }
    b.bind_label(shuffle).shuffle_deck(Actor).bind_label(done);
}

const ASC_24_LAVA_BURST_MAX: u8 = 5;

/// Silcoon (ASC 12) Multiplying Cocoon: optional evolve-from-hand search for 0..=1 Silcoon or Cascoon
/// placed directly onto the Bench, then shuffle.
fn asc_12_silcoon_draft(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let pupae = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            species_any: [
                Some(registry_species("Silcoon")),
                Some(registry_species("Cascoon")),
                None,
            ],
            ..CardPred::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.trigger = Some(TriggerDraft {
        kind: TriggerKind::OnEvolveFromHand,
        optional: true,
        named_group_bit: None,
        program: checked(preds, |b| {
            b.preconditions([
                Condition::DeckNonEmpty(RelSeat::Actor),
                Condition::HasBenchSpace(RelSeat::Actor),
            ]);
            pick(
                b,
                PickZone::Deck,
                pupae,
                0,
                1,
                PickDest::ActorBenchAnyStage,
                true,
            );
            b.shuffle_deck(RelSeat::Actor);
        })?,
    });
    Ok(draft)
}

/// Camerupt (ASC 28): Roasting Burn hits for 110 only if the opposing Active is Burned
/// (expressed as the negation of an unburned match); Power Stomp hits for 170 and discards 2 Energy units.
fn asc_28_camerupt_attacks(
    mut draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let unburned = slot_pred(
        preds,
        SlotPred {
            missing_condition_mask: COND_BURNED,
            ..SlotPred::default()
        },
    )?;
    draft.attacks = vec![
        attack(EnergyCost::single(Element::Fire, 1, 0), 110, |b| {
            b.unless(
                Condition::ActiveMatches {
                    seat: RelSeat::Opponent,
                    filter: unburned,
                },
                |b| {
                    b.deal_active_damage(110);
                },
            );
        })?,
        attack(EnergyCost::single(Element::Fire, 1, 3), 170, |b| {
            b.deal_active_damage(170).discard_host_energy_by_units(2);
        })?,
    ];
    Ok(draft)
}

const ASC_100_MAX_MILL: u8 = (prizeline_core::MAX_CARDS / 2) as u8;

/// Flip until tails, then discard one card from the top of the opposing deck per heads.
/// Control flow is forward-only, so the heads count is dispatched with a descending ladder
/// covering every possible Standard deck size (the VM clamps at the remaining deck length).
fn asc_100_relentless_burrowing(b: &mut ProgramBuilder) {
    b.flip_coins_until_tails();
    for n in (1..=ASC_100_MAX_MILL).rev() {
        b.when(Condition::LastCountAtLeast(n), |b| {
            b.discard_top_deck(Opponent, n).halt();
        });
    }
}


const ASC_190_IRIS_HAND_TARGET: u8 = 6;

/// Bonus damage Light Ball adds for Pikachu ex against the opponent's Active ex.
const ASC_191_LIGHT_BALL_BONUS: u16 = 50;

/// Cards inspected from the top of the deck by Waitress.
const ASC_215_WAITRESS_LOOK: u8 = 6;

fn asc_205_team_rockets_great_ball(
    draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let evolution_rocket = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            stage_mask: (1 << Stage::Stage1 as u8) | (1 << Stage::Stage2 as u8),
            trait_any: TRAIT_TEAM_ROCKET,
            ..CardPred::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor))
            .coin_flip(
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
            )
            .shuffle_deck(RelSeat::Actor);
    })
}
