//! `MEG`: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p,
    pick, plain_attack, prog, trigger,
};
use crate::traits::*;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget,
    TargetedHits, TopDeckRest,
};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "MEG";
    prelude {
        use Element::{
            Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
        };
        use PickZone::{Deck, Hand};
        use RelSeat::Actor;
        use PickDest::ActorHand;
        let leaf = EnergyCost::single(Grass, 1, 0);
        let water = EnergyCost::single(Water, 1, 0);
        let gc = EnergyCost::single(Element::Grass, 1, 1);
        let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
        b.deal_active_damage(damage)
        .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        };
    }

    "1" basic("Bulbasaur", Grass, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Grass, 80 HP, Fire Weakness, retreat 2. Its single-Grass attack deals 10 and stops the damaged defending Active from retreating through the opponent's following turn. Equivalent printing: https://limitlesstcg.com/cards/MEG/133."),
        reprints [("MEG", "133")]
    => creature(Fire, 2).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
        b.deal_active_damage(10)
            .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
    })?]);

    "2" stage1("Ivysaur", Grass, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from Bulbasaur, Grass, 110 HP, Fire Weakness, retreat 3. Its two-Grass attack deals a flat 60. Equivalent printing: https://limitlesstcg.com/cards/MEG/134."),
        reprints [("MEG", "134")]
    => creature(Fire, 3)
        .evolves("Bulbasaur")
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?]);

    "3" stage2("Mega Venusaur ex", Grass, 380).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Repeatedly during its owner's turn, this Ability can transfer one Basic Grass Energy between distinct friendly hosts. Four Grass deal 240 and heal 30 on the attacker."),
        reprints [("MEG", "155"), ("MEG", "177"), ("MEP", "13")]
    => creature(Fire, 4)
        .evolves("Ivysaur")
        .ability(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: true,
            requires_opp_ko_last_turn: false,
            program: prog(|b| {
                let any = BoardFilter::Any;
                let energy = CardFilter::BasicEnergyOfElement(Element::Grass);
                b.precondition(Condition::CanMoveEnergy {
                    src: any,
                    dst: any,
                    energy,
                })
                .move_energy_between(any, any, energy, 1);
            })?,
        })
        .attacks(vec![attack(
            EnergyCost::single(Element::Grass, 4, 0),
            240,
            |b| {
                b.deal_active_damage(240).heal_active(30);
            },
        )?]);

    "4" basic("Exeggcute", Grass, 60).cats(&[DeckSearchAndShuffle])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless searches the deck for at most 1 Basic Grass Energy, reveals it, attaches it to this creature, and shuffles (no-op on an empty deck).")
    => creature(Fire, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            pick(
                b,
                Deck,
                CardFilter::BasicEnergyOfElement(Grass),
                0,
                1,
                PickDest::AttachToHost,
                true,
            );
            b.shuffle_deck(Actor);
        });
    })?]);

    "5" stage1("Exeggutor", Grass, 140).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Grass from Exeggcute, 140 HP, weak Fire, retreat 2. One Grass deals 30 and reduces incoming attack damage to this creature by 30 after Weakness and Resistance during the opponent's next turn. Three Colorless deal 60 plus 30 per Grass Energy unit attached to this creature. Equivalent printing: https://limitlesstcg.com/cards/MEG/135."),
        reprints [("MEG", "135")]
    => creature(Fire, 2).evolves("Exeggcute").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
            b.deal_active_damage(30)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        })?,
        attack(cost_c(3), 60, |b| {
            b.deal_scaled_damage(60, 30, DamageScale::HostEnergyOfElement(Some(Grass)), false);
        })?,
    ]);

    "6" basic("Tangela", Grass, 80).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 2. One Grass Poisons the opposing Active. Grass plus two Colorless deal 30.")
    => creature(Fire, 2).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_POISONED);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 2), 30)?,
    ]);

    "7" stage1("Tangrowth", Grass, 150).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Tangela, 150 HP, weak Fire, retreat 4. Grass plus Colorless deals 30 and heals 30 from this creature. Two Grass plus two Colorless deal 120, or 260 when at least 2 extra Energy units are attached beyond the attack's effective total cost.")
    => creature(Fire, 4).evolves("Tangela").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 1), 30, |b| {
            b.deal_active_damage(30).heal_active(30);
        })?,
        attack(EnergyCost::single(Grass, 2, 2), 120, |b| {
            b.if_else(
                Condition::HostExtraEnergyAtLeast(2),
                |b| {
                    b.deal_active_damage(260);
                },
                |b| {
                    b.deal_active_damage(120);
                },
            );
        })?,
    ]);

    "8" basic("Chikorita", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1; one Grass pays for a plain 20-damage attack."),
        reprints [("MEP", "69")]
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?]);

    "9" stage1("Bayleef", Grass, 110).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Grass plus Colorless deals 50, then the opponent promotes a Bench choice if available.")
    => creature(Fire, 2)
        .evolves("Chikorita")
        .attacks(vec![attack(gc, 50, |b| {
            b.deal_active_damage(50)
                .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
        })?]);

    "10" stage2("Meganium", Grass, 160).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Each friendly basic Grass attachment supplies two units regardless of the number of Wild Growth abilities in play."),
        reprints [("MEP", "1")]
    => creature(Fire, 2)
        .evolves("Bayleef")
        .passive(PassiveEffect::BasicEnergyProvidesDouble(Grass))
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 2, 2), 140)?]);

    "11" basic("Shuckle", Grass, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 1. Ability, once per turn per copy while this creature has any Grass Energy attached and its owner has a damaged creature: heal 30 from 1 chosen friendly damaged creature. Grass plus Colorless deals 30. Equivalent printing: https://limitlesstcg.com/cards/MEG/136."),
        reprints [("MEG", "136")]
    => creature(Fire, 1)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostHasEnergy(Grass),
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::Damaged,
                },
            ])
            .choose_board_slot(Actor, BoardFilter::Damaged)
            .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 1), 30)?]);

    "12" basic("Celebi", Grass, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("The first attack finds up to three Grass creatures or Stadiums in any mixture, reveals the choices, then randomizes the deck. The second deals 30.")
    => creature(Fire, 1).attacks(vec![
        attack(leaf, 0, |b| {
            pick(
                b,
                PickZone::Deck,
                CardFilter::CreatureOrStadiumOfElement(Grass),
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?,
        plain_attack(leaf, 30)?,
    ]);

    "13" basic("Seedot", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Colorless heals 20 from this creature. Grass plus Colorless deals 20. Distinct from TEF/3.")
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(20);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 20)?,
    ]);

    "14" stage1("Nuzleaf", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Evolves from Seedot. Its two attacks deal 30 for one Grass and 50 for a Grass plus one other Energy.")
    => creature(Fire, 2).evolves("Seedot").attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 50)?,
    ]);

    "15" stage2("Shiftry", Grass, 160).cats(&[CoinFlipChance, ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 2 Grass from Nuzleaf, 160 HP, weak Fire, retreat 2. One Grass flips a coin; on heads, shuffle 1 chosen opposing creature and all attached cards into the opponent's deck (respects effect shields). Grass plus Colorless deals 100 and Confuses the opposing Active. Distinct from TEF/5.")
    => creature(Fire, 2).evolves("Nuzleaf").attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.on_heads(|b| {
                b.bounce_slots(Opponent, BoardFilter::Any, 1, false, true);
            });
        })?,
        attack(EnergyCost::single(Grass, 1, 1), 100, |b| {
            b.deal_active_damage(100)
                .apply_condition(Opponent, COND_CONFUSED);
        })?,
    ]);

    "16" basic("Nincada", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, weak Fire, retreat 1. One Colorless deals 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 20)?]);

    "19" basic("Vulpix", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Colorless deals 10. Fire plus Colorless deals 20. Equivalent printing: https://limitlesstcg.com/cards/MEG/138."),
        reprints [("MEG", "138")]
    => creature(Water, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Fire, 1, 1), 20)?,
    ]);

    "21" basic("Numel", Fire, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire searches the deck for up to 2 Basic creatures, places them onto the Bench, and shuffles (no-op with an empty deck or full Bench). Fire plus two Colorless deal 30. Distinct from ASC/27.")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fire, 1, 2), 30)?,
    ]);

    "22" stage1("Mega Camerupt ex", Fire, 340).mega_ex().cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Mega Evolution ex Stage 1 from Numel (3 Prizes), 340 HP, weak Water, retreat 4. One Fire deals 80, or 240 while the opposing Active is Burned. Fire plus three Colorless deal 280 and discard 2 Energy from the attacker. Equivalent printing: https://limitlesstcg.com/cards/MEG/156."),
        reprints [("MEG", "156")]
    => CardDraft {
        with_predicates: Some(mega_camerupt_attacks),
        ..creature(Water, 4).evolves("Numel")
    };

    "23" basic("Litleo", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 2. Fire plus Colorless deals 30. Equivalent printing: https://limitlesstcg.com/cards/MEG/139."),
        reprints [("MEG", "139")]
    => creature(Water, 2).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?]);

    "25" basic("Volcanion", Fire, 130).cats(&[ApplySpecialCondition, ActiveAttackDamage, EnergyRemoval])
        .verified("Basic Fire, 130 HP, weak Water, retreat 2. One Fire Burns the opposing Active. Two Fire plus Colorless deal 130 and publicly return 2 attached Fire-providing Energy cards from this creature to hand.")
    => creature(Water, 2).attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
            b.apply_condition(Opponent, COND_BURNED);
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 130, |b| {
            b.deal_active_damage(130)
                .move_host_energy(2, 2, CardFilter::EnergyProviding(Fire), true, false);
        })?,
    ]);

    "26" basic("Scorbunny", Fire, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire creature (70 HP, Water weakness, retreat 1). One Colorless flips a coin and deals 30 to the opposing Active only on heads.")
    => creature(Element::Water, 1).attacks(vec![attack(EnergyCost::colorless(1), 30, |b| {
        b.on_heads(|b| {
            b.deal_active_damage(30);
        });
    })?]);

    "27" stage1("Raboot", Fire, 100).cats(&[BenchSnipeDamage])
        .verified("Stage 1 Fire creature evolving from Scorbunny (100 HP, Water weakness, retreat 1). One Colorless deals 40 damage to one chosen opposing creature (applying Weakness/Resistance only to the Active).")
    => creature(Element::Water, 1)
        .evolves("Scorbunny")
        .attacks(vec![attack(EnergyCost::colorless(1), 40, |b| {
            b.bench_snipe_damage(40);
        })?]);

    "28" stage2("Cinderace", Fire, 160).cats(&[ActiveAttackDamage, DeckSearchAndShuffle])
        .verified("Evolves from Raboot, yet may be placed face down as the starting Active during setup. One Colorless hits for 50, then up to three Basic Energy from the deck attach across Benched allies in any split before a shuffle.")
    => CardDraft {
        setup_place_active: true,
        ..creature(Water, 0)
            .evolves("Raboot")
            .attacks(vec![attack(cost_c(1), 50, |b| {
                b.deal_active_damage(50);
                b.when(Condition::HasBenchCreature(Actor), |b| {
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::BasicEnergy,
                            0,
                            3,
                            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                            true,
                        );
                        b.shuffle_deck(Actor);
                    });
                });
            })?])
    };

    "29" basic("Sizzlipede", Fire, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 80 HP, weak Water, retreat 2. One Fire deals 10. Two Fire plus Colorless deal 50.")
    => creature(Water, 2).attacks(vec![
        plain_attack(EnergyCost::single(Fire, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 50)?,
    ]);

    "30" stage1("Centiskorch", Fire, 140).cats(&[ActiveAttackDamage, CoinFlipChance, EnergyRemoval])
        .verified("Stage 1 Fire from Sizzlipede, 140 HP, weak Water, retreat 3. Two Colorless deal 50 and flip 2 coins; each heads discards 1 attached Energy from the opposing Active (respects effect shields). Two Fire plus two Colorless deal 140.")
    => creature(Water, 3).evolves("Sizzlipede").attacks(vec![
        attack(cost_c(2), 50, |b| {
            b.deal_active_damage(50);
            for _ in 0..2 {
                b.on_heads(|b| {
                    b.slot_op(
                        SlotTarget::OppActive,
                        SlotAction::DiscardEnergy { special_only: false },
                    );
                });
            }
        })?,
        plain_attack(EnergyCost::single(Fire, 2, 2), 140)?,
    ]);

    "32" basic("Mantine", Water, 110).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Water, 110 HP, weak Lightning, retreat 1. One Colorless searches the deck for up to 2 Basic creatures, places them onto the Bench, and shuffles (no-op with an empty deck or full Bench). Water plus Colorless deals 50.")
    => creature(Lightning, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(b, Deck, BASIC, 0, 2, PickDest::ActorBench, false);
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Water, 1, 1), 50)?,
    ]);

    "33" basic("Corphish", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. One Colorless deals 10. Two Colorless deal 30 and 10 recoil damage to this creature.")
    => creature(Lightning, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        })?,
    ]);

    "34" basic("Kyogre", Water, 150).cats(&[ActiveAttackDamage, DiscardRecovery, EnergyRemoval])
        .verified("Counts discarded Basic Water cards for 20 damage each and recycles every counted card into the deck. Its 130-damage attack sheds two attached Energy units.")
    => creature(Lightning, 3).attacks(vec![
        attack(water, 0, |b| {
            let basic_water = CardFilter::BasicEnergyOfElement(Water);
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::ZoneCount(Actor, PickZone::Discard, basic_water),
                false,
            );
            // The public discard pick clamps its mandatory quota to all available matches.
            pick(
                b,
                PickZone::Discard,
                basic_water,
                u8::MAX,
                u8::MAX,
                PickDest::ActorDeck,
                true,
            );
            b.when(Condition::LastCountPositive, |b| {
                b.shuffle_deck(Actor);
            });
        })?,
        attack(EnergyCost::single(Water, 2, 1), 130, |b| {
            b.deal_active_damage(130).discard_host_energy_by_units(2);
        })?,
    ]);

    "35" basic("Snover", Water, 90).cats(&[ActiveAttackDamage])
        .verified("Beat hits for 10 with one Water. Icy Snow hits for 30 with two Water."),
        reprints [("MEG", "140")]
    => creature(Metal, 3).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
    ]);

    "36" stage1("Mega Abomasnow ex", Water, 350).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Stage 1 Water Mega ex from Snover, 350 HP, Metal weakness, retreat 4. Two Water mill six from the attacker's own deck and deal 100 per Basic Water Energy milled. Three Water deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn."),
        reprints [("MEG", "157")]
    => creature(Metal, 4).evolves("Snover").attacks(vec![
        attack(EnergyCost::single(Water, 2, 0), 0, |b| {
            b.discard_top_deck_count_matching(Actor, 6, CardFilter::BasicEnergyOfElement(Water))
                .deal_scaled_damage(0, 100, DamageScale::LastCount, false);
        })?,
        attack(EnergyCost::single(Water, 3, 0), 200, |b| {
            take_30_less(b, 200)
        })?,
    ]);

    "37" basic("Clauncher", Water, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Water, 80 HP, weak Lightning, retreat 2. Two Water deal 50.")
    => creature(Lightning, 2).attacks(vec![plain_attack(EnergyCost::single(Water, 2, 0), 50)?]);

    "38" stage1("Clawitzer", Water, 130)
        .cats(&[ReactiveTrigger, ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Water from Clauncher, 130 HP, Lightning weakness, retreat 2. Once per turn on moving from Active to Bench during owner's turn, may attach up to 2 Basic Water Energy from hand to itself. Three Water hit for 210 and discard all Energy attached to it. Equivalent printing: https://limitlesstcg.com/cards/MEG/141."),
        reprints [("MEG", "141")]
    => creature(Lightning, 2)
        .evolves("Clauncher")
        .trigger(trigger(TriggerKind::OnMoveActiveToBench, true, None, |b| {
            let basic_water = CardFilter::BasicEnergyOfElement(Water);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: Hand,
                filter: basic_water,
                min: 1,
            })
            .pick_from_zone(
                Actor,
                Hand,
                basic_water,
                0,
                2,
                false,
                PickDest::AttachToHost,
                false,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 3, 0), 210, |b| {
            b.deal_active_damage(210)
                .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false);
        })?]);

    "39" basic("Sobble", Water, 70)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Water, 70 HP, Lightning weakness, retreat 1. One Water flips a coin and hits for 30 only on heads.")
    => creature(Lightning, 1).attacks(vec![attack(water, 30, |b| {
        flip_damage(b, 30, 0);
    })?]);

    "40" stage1("Drizzile", Water, 100)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Water from Sobble, 100 HP, Lightning weakness, retreat 1. One Water flips two coins and deals 30 per heads.")
    => creature(Lightning, 1)
        .evolves("Sobble")
        .attacks(vec![attack(water, 0, |b| {
            damage_per_heads(b, 2, 30);
        })?]);

    "42" basic("Snom", Water, 50)
        .cats(&[CoinFlipChance, PlayRestrictionLock])
        .verified("Basic Water, 50 HP, Metal weakness, retreat 1. One Water flips a coin; on heads, prevents attack damage and effects to itself during the opponent's next turn.")
    => creature(Metal, 1).attacks(vec![attack(water, 0, |b| {
        b.on_heads(|b| {
            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, DURING_OPP_NEXT_TURN);
        });
    })?]);

    "43" stage1("Frosmoth", Water, 110)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, ApplySpecialCondition])
        .verified("Stage 1 Water from Snom, 110 HP, Metal weakness, retreat 2. One Water deals 20 damage to each opposing creature (Weakness and Resistance apply only to the Active) and leaves the opposing Active Asleep.")
    => creature(Metal, 2)
        .evolves("Snom")
        .attacks(vec![attack(water, 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: true,
                per_slot_coin: false,
                base: 20,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            })
            .apply_condition(Opponent, COND_ASLEEP);
        })?]);

    "44" basic("Eiscue", Water, 110)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Water, 110 HP, Metal weakness, retreat 1. One Colorless deals 20 and Paralyzes the opposing Active on heads. Water plus two Colorless deal a plain 90.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(EnergyCost::single(Water, 1, 2), 90)?,
    ]);

    "45" basic("Magnemite", Lightning, 70)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, Fighting weakness, retreat 1. One Lightning deals a plain 10.")
    => creature(Fighting, 1).attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 0), 10)?]);

    "46" stage1("Magneton", Lightning, 90)
        .cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Lightning from Magnemite, 90 HP, Fighting weakness, retreat 2. One Lightning deals 30 and Paralyzes the opposing Active on heads.")
    => creature(Fighting, 2)
        .evolves("Magnemite")
        .attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?]);

    "49" basic("Electrike", Lightning, 70).cats(&[ActiveAttackDamage])
        .verified("Thunder Jolt hits the defender for 30 and deals 10 recoil to its user.")
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        30,
        |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        },
    )?]);

    "50" stage1("Mega Manectric ex", Lightning, 330).mega_ex()
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Mega ex from Electrike. Two Lightning hits for 120 and blocks damage from Basic attackers to the user through the next opposing turn. Three Lightning hits for 200, or 330 when the attacker opts to discard every Energy on itself."),
        reprints [("MEG", "158")]
    => creature(Fighting, 0).evolves("Electrike").attacks(vec![
        attack(EnergyCost::single(Lightning, 2, 0), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::PreventDamageFromBasic, DURING_OPP_NEXT_TURN);
        })?,
        attack(EnergyCost::single(Lightning, 3, 0), 200, |b| {
            let keep = b.declare_label();
            let discard = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to(&[keep, discard])
                .bind_label(keep)
                .deal_active_damage(200)
                .jump_to(done)
                .bind_label(discard)
                .deal_active_damage(330)
                .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bind_label(done);
        })?,
    ]);

    "52" basic("Helioptile", Lightning, 70)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, Fighting weakness, retreat 1. One Colorless flips two coins and deals 10 per heads. Equivalent printing: https://limitlesstcg.com/cards/MEG/143."),
        reprints [("MEG", "143")]
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        damage_per_heads(b, 2, 10);
    })?]);

    "53" stage1("Heliolisk", Lightning, 120)
        .cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Lightning from Helioptile, 120 HP, Fighting weakness, retreat 1. One Colorless deals 20 and Confuses the opposing Active. Lightning plus Colorless deals a plain 70.")
    => creature(Fighting, 1)
        .evolves("Helioptile")
        .attacks(vec![
            attack(cost_c(1), 20, |b| {
                b.deal_active_damage(20)
                    .apply_condition(Opponent, COND_CONFUSED);
            })?,
            plain_attack(EnergyCost::single(Lightning, 1, 1), 70)?,
        ]);

    "54" basic("Abra", Psychic, 50).cats(&[ActiveAttackDamage, SwitchActive])
        .draft("10 active damage plus mandatory switch with own bench if available")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_p(), 10, |b| {
            b.deal_active_damage(10).switch_active(Actor);
        })?]);

    "55" stage1("Kadabra", Psychic, 80).cats(&[ReactiveTrigger, DrawCards, ActiveAttackDamage])
        .draft("On-evolve-from-hand optional draw 2 + 30 damage")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Abra")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.draw(Actor, 2);
        })?)
        .attacks(vec![plain_attack(cost_p(), 30)?]);

    "56" stage2("Alakazam", Psychic, 140).cats(&[ReactiveTrigger, DrawCards, PlaceDamageCounters])
        .draft("On-evolve-from-hand draw 3 (triggers on Rare Candy) + 2 counters/hand card"),
        reprints [("MEP", "3"), ("MEP", "9")]
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Kadabra")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.draw(Actor, 3);
        })?)
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.place_active_counters_per_hand(2);
        })?]);

    "57" basic("Jynx", Psychic, 110)
        .cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 110 HP, Darkness weakness, Fighting resistance, retreat 1. Two Psychic deal 30 plus 30 per Energy attached to the opposing Active.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::single(Psychic, 2, 0), 30, |b| {
            b.deal_scaled_damage(30, 30, DamageScale::OppActiveAttachedEnergy, false);
        })?]);

    "58" basic("Ralts", Psychic, 70)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Colorless draws a card. One Psychic deals a plain 10.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![
            attack(cost_c(1), 0, |b| {
                b.draw(Actor, 1);
            })?,
            plain_attack(cost_p(), 10)?,
        ]);

    "59" stage1("Kirlia", Psychic, 100)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Ralts, 100 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic searches the deck for up to three creatures, reveals them to hand, and shuffles (no-op on empty deck). One Psychic deals a plain 30.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Ralts")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(b, Deck, CardFilter::AnyCreature, 0, 3, ActorHand, true);
                    b.shuffle_deck(Actor);
                });
            })?,
            plain_attack(cost_p(), 30)?,
        ]);

    "60" stage2("Mega Gardevoir ex", Psychic, 360).mega_ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 2 Psychic Mega ex from Kirlia (3 Prizes), 360 HP, Darkness weakness, Fighting resistance, retreat 2. One Psychic searches the deck for up to one Basic Psychic Energy per Benched ally, attaches each chosen card to a distinct Benched ally, and shuffles (no-op with empty Bench or empty deck). One Psychic deals 50 per Psychic Energy unit attached across all friendly creatures. Equivalent printings: https://limitlesstcg.com/cards/MEG/159, https://limitlesstcg.com/cards/MEG/178, https://limitlesstcg.com/cards/MEG/187."),
        reprints [("MEG", "159"), ("MEG", "178"), ("MEG", "187")]
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Kirlia")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.when(Condition::HasBenchCreature(Actor), |b| {
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.attach_to_distinct_targets(
                            Deck,
                            CardFilter::BasicEnergyOfElement(Psychic),
                            BoardFilter::BenchOnly,
                            0,
                            8,
                            0,
                            false,
                            0,
                        );
                    });
                });
            })?,
            attack(cost_p(), 0, |b| {
                b.deal_scaled_damage(
                    0,
                    50,
                    DamageScale::OwnBoardEnergyOfElement(Some(Psychic)),
                    false,
                );
            })?,
        ]);

    "62" basic("Spoink", Psychic, 70)
        .cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic flips three coins and deals 10 per heads.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_p(), 0, |b| {
            damage_per_heads(b, 3, 10);
        })?]);

    "63" stage1("Grumpig", Psychic, 120)
        .cats(&[ReactiveTrigger, TopDeckSplit, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Spoink, 120 HP, Darkness weakness, Fighting resistance, retreat 2. Once during the turn when evolving from hand, may inspect the top four cards of the deck, attach any number of Basic Energy found there to friendly creatures in any split, and shuffle the rest back into the deck. Psychic plus two Colorless deal a plain 60.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .evolves("Spoink")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_pick_to(
                    4,
                    0,
                    4,
                    CardFilter::BasicEnergy,
                    TopDeckRest::ShuffleIntoDeck,
                    true,
                    PickDest::AttachToChosenActorSlots,
                );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Psychic, 1, 2), 60)?]);

    "64" basic("Xerneas", Psychic, 120)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Psychic, 120 HP, Metal weakness, retreat 1. One Psychic searches the deck for up to three Basic Psychic creatures onto the Bench and shuffles (no-op with empty deck or full Bench). Two Psychic plus Colorless deal 120 and prevent this creature from using that attack during its owner's next turn.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(Condition::HasBenchSpace(Actor), |b| {
                    pick(
                        b,
                        Deck,
                        CardFilter::BasicCreatureOfElement { element: Psychic },
                        0,
                        3,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        attack(EnergyCost::single(Psychic, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "65" basic("Greavard", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 10. Psychic plus Colorless deals 40 and inflicts 10 self-damage without Weakness or Resistance.")
    => creature(Darkness, 3).resist(Fighting).attacks(vec![
        plain_attack(cost_p(), 10)?,
        attack(EnergyCost::single(Psychic, 1, 1), 40, |b| {
            b.deal_active_damage(40).self_attack_damage(10);
        })?,
    ]);

    "67" basic("Gimmighoul", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Darkness, resists Fighting, retreat 2. One Colorless deals 10.")
    => creature(Darkness, 2)
        .resist(Fighting)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "68" basic("Sandshrew", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 1. One Colorless deals 10. Fighting plus Colorless deals 20.")
    => creature(Grass, 1).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?,
    ]);

    "70" basic("Onix", Fighting, 120).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Basic Fighting, 120 HP, weak Grass, retreat 4. Two Colorless deal 30 and Paralyze the opposing Active on heads. Four Colorless deal 100.")
    => creature(Grass, 4).attacks(vec![
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_condition(Opponent, COND_PARALYZED);
            });
        })?,
        plain_attack(cost_c(4), 100)?,
    ]);

    "71" basic("Tyrogue", Fighting, 30).cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Basic Fighting, 30 HP, weak Psychic, free retreat. Zero-cost attack flips coins until tails and deals 10 plus 30 per heads.")
    => creature(Psychic, 0).attacks(vec![attack(EnergyCost::FREE, 10, |b| {
        b.flip_coins_until_tails()
            .deal_scaled_damage(10, 30, DamageScale::LastCount, false);
    })?]);

    "72" basic("Makuhita", Fighting, 80).cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/MEG/72; official-rulebook-2026-02", "Basic Fighting 80 HP; [F] 10 and [F][F] 30 vanilla attacks; weak Psychic, retreat 2"),
        reprints [("MEP", "68")]
    => creature(Psychic, 2).attacks(vec![
        plain_attack(cost_f(1), 10)?,
        plain_attack(cost_f(2), 30)?,
    ]);

    "73" stage1("Hariyama", Fighting, 150)
        .cats(&[ReactiveTrigger, SwitchActive, ActiveAttackDamage, PlaceDamageCounters])
        .verified_src("https://limitlesstcg.com/cards/MEG/73; official-rulebook-2026-02", "Stage 1 Fighting 150 HP evolving from Makuhita; optional on-evolve-from-hand trigger switches opponent Bench to Active; [F][F][F] 210 + 70 self-damage (no W/R); weak Psychic, retreat 3")
    => creature(Psychic, 3)
        .evolves("Makuhita")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .switch_active(Opponent);
        })?)
        .attacks(vec![attack(cost_f(3), 210, |b| {
            b.deal_active_damage(210).self_attack_damage(70);
        })?]);

    "74" basic("Lunatone", Fighting, 110).cats(&[DrawCards, ActiveAttackDamage])
        .draft("Once per turn (one per player per turn across copies), with its partner species in play: discard a basic Fighting energy from hand to draw 3; [F][F] 50; weak Grass, retreat 1"),
        reprints [("ASC", "105"), ("MEP", "4")]
    => creature(Grass, 1)
        .ability(ability(Some(LUNAR_GROUP_BIT), false, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::HasSpecies(registry_species("Solrock")),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::BasicEnergyOfElement(Fighting),
                    min: 1,
                },
                Condition::DeckNonEmpty(Actor),
            ]);
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fighting),
                1,
                1,
                PickDest::ActorDiscard,
                true,
            );
            b.draw(Actor, 3);
        })?)
        .attacks(vec![plain_attack(cost_f(2), 50)?]);

    "75" basic("Solrock", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/MEG/75; official-rulebook-2026-02", "Basic Fighting 110 HP; [F] 70 ignoring Weakness and Resistance only if partner species is on owner's Bench (otherwise does nothing); weak Grass, retreat 1"),
        reprints [("ASC", "106")]
    => {
        let lunatone = registry_species("Lunatone");
        CardDraft {
            weakness: Some(Grass),
            retreat: 1,
            attacks: vec![attack(cost_f(1), 70, |b| {
                b.when(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::BenchHasSpecies(lunatone),
                    },
                    |b| {
                        b.deal_raw_active_damage(70, false);
                    },
                );
            })?],
            ..CardDraft::default()
        }
    };

    "76" basic("Riolu", Fighting, 80).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft("Basic Fighting 80 HP; [F] 30 then this attack is unusable by the attacker next turn; weak Psychic, retreat 2"),
        reprints [("ASC", "112"), ("MEP", "10")]
    => creature(Psychic, 2).attacks(vec![attack(cost_f(1), 30, |b| {
        b.deal_active_damage(30)
            .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
    })?]);

    "77" stage1("Mega Lucario ex", Fighting, 340).mega_ex()
        .cats(&[ActiveAttackDamage, DiscardRecovery, PlayRestrictionLock])
        .draft("Mega Evolution ex Stage 1 (3 prizes); [F] 130 + attach up to 3 basic Fighting energy from discard to own bench; [F][F] 270, unusable next turn; weak Psychic, retreat 2"),
        reprints [("ASC", "113"), ("MEG", "160"), ("MEG", "179"), ("MEG", "188"), ("MEP", "12"), ("MEP", "33")]
    => creature(Psychic, 2).evolves("Riolu").attacks(vec![
        attack(cost_f(1), 130, |b| {
            b.deal_active_damage(130);
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                3,
                PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                true,
            );
        })?,
        attack(cost_f(2), 270, |b| {
            b.deal_active_damage(270)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "78" basic("Croagunk", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Psychic, retreat 1. One Fighting deals 20.")
    => creature(Psychic, 1).attacks(vec![plain_attack(cost_f(1), 20)?]);

    "79" stage1("Toxicroak", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting evolving from Croagunk, 130 HP, weak Psychic, retreat 1. One Fighting deals 70 and inflicts 20 self-damage without Weakness or Resistance.")
    => creature(Psychic, 1)
        .evolves("Croagunk")
        .attacks(vec![attack(cost_f(1), 70, |b| {
            b.deal_active_damage(70).self_attack_damage(20);
        })?]);

    "81" basic("Stonjourner", Fighting, 130).cats(&[ActiveAttackDamage, BenchSnipeDamage, PlayRestrictionLock])
        .verified("Basic Fighting, 130 HP, weak Grass, retreat 2. One Fighting deals 20 to the opposing Active and 20 to one chosen opposing Benched creature without Bench Weakness or Resistance. Two Fighting plus Colorless deal 140 and prevent the attacker from using attacks during its owner's next turn.")
    => creature(Grass, 2).attacks(vec![
        attack(cost_f(1), 20, |b| {
            b.deal_active_damage(20).bench_snipe_filtered(
                20,
                BoardFilter::BenchOnly,
                false,
                1,
            );
        })?,
        attack(EnergyCost::single(Fighting, 2, 1), 140, |b| {
            b.deal_active_damage(140)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "82" basic("Nacli", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, weak Grass, retreat 2. One Colorless deals 10.")
    => creature(Grass, 2).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "83" stage1("Naclstack", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fighting evolving from Nacli, 110 HP, weak Grass, retreat 3. Fighting plus Colorless deals 50, keeping Weakness and ignoring Resistance.")
    => creature(Grass, 3)
        .evolves("Nacli")
        .attacks(vec![attack(EnergyCost::single(Fighting, 1, 1), 50, |b| {
            b.deal_active_damage_opts(50, true, false, false);
        })?]);

    "84" stage2("Garganacl", Fighting, 180).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 2 Fighting evolving from Naclstack, 180 HP, weak Grass, retreat 4. Passive Ability adds 30 damage per copy in play to its owner's Fighting attackers against the opposing Active before Weakness and Resistance. Two Fighting plus Colorless deal 130. Equivalent printing: https://limitlesstcg.com/cards/MEG/147."),
        reprints [("MEG", "147")]
    => creature(Grass, 4)
        .evolves("Naclstack")
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasElement(Fighting),
            amount: 30,
            non_stacking: false,
            both_players: false,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 2, 1), 130)?]);

    "85" stage1("Crawdaunt", Darkness, 130).cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified("Stage 1 Darkness evolving from Corphish, 130 HP, weak Grass, retreat 3. One Colorless deals 30. Two Darkness plus Colorless deal 130, reduced to one Darkness while Crawdaunt has any damage on it.")
    => creature(Grass, 3)
        .evolves("Corphish")
        .gated_passive(
            Some(Condition::HostDamaged),
            PassiveEffect::AttackCostOverride {
                attack_slot: 1,
                cost: EnergyCost::single(Darkness, 1, 0),
            },
        )
        .attacks(vec![
            plain_attack(cost_c(1), 30)?,
            plain_attack(EnergyCost::single(Darkness, 2, 1), 130)?,
        ]);

    "86" basic("Mega Absol ex", Darkness, 280).mega_ex()
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Six counters on the defender allow the first attack to score an effect KO. The second hits for 200 and lets the attacker inspect the opposing hand and select one card to discard."),
        reprints [("MEG", "161"), ("MEG", "180")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 0, |b| {
            b.when(Condition::OppActiveDamageCountersEqual(6), |b| {
                b.ko_opp_active();
            });
        })?,
        attack(EnergyCost::single(Darkness, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .when(Condition::HandNonEmpty(Opponent), |b| {
                    b.with_revealed_opp_hand(|b| {
                        b.pick_from_zone(
                            Opponent,
                            Hand,
                            CardFilter::Any,
                            1,
                            1,
                            false,
                            PickDest::ZoneOwnerDiscard,
                            true,
                        );
                    });
                });
        })?,
    ]);

    "88" basic("Yveltal", Darkness, 110).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .draft_src("https://limitlesstcg.com/cards/MEG/88", "The 20-damage attack locks the defender's retreat through its next turn. The second attack deals 110.")
    => creature(Lightning, 0).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 20, |b| {
            b.deal_active_damage(20)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
        })?,
        plain_attack(EnergyCost::single(Darkness, 2, 1), 110)?,
    ]);

    "89" basic("Nickit", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Darkness, 70 HP, weak Grass, retreat 1. One Darkness deals 20.")
    => creature(Grass, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?]);

    "90" stage1("Thievul", Darkness, 120).cats(&[ActiveAttackDamage, DrawCards])
        .verified("Stage 1 Darkness evolving from Nickit, 120 HP, weak Grass, retreat 1. One Colorless deals 20 and optionally draws until the owner holds 6 cards (no prompt when hand already has 6+ or deck is empty). Darkness plus Colorless deals 60.")
    => creature(Grass, 1).evolves("Nickit").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20);
            b.when(Condition::HandSizeBelow(6), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    let [skip, draw, done] = [(); 3].map(|()| b.declare_label());
                    b.choose_mode_to(&[skip, draw])
                        .bind_label(skip)
                        .jump_to(done)
                        .bind_label(draw)
                        .draw_until_hand_size(6)
                        .bind_label(done);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 60)?,
    ]);

    "91" basic("Shroodle", Darkness, 60).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Darkness, 60 HP, weak Fighting, retreat 1. Darkness plus Colorless deals 20 and Poisons the opposing Active. Equivalent printing: https://limitlesstcg.com/cards/MEG/149."),
        reprints [("MEG", "149")]
    => creature(Fighting, 1).attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 1),
        20,
        |b| {
            b.deal_active_damage(20)
                .apply_condition(Opponent, COND_POISONED);
        },
    )?]);

    "92" stage1("Grafaiai", Darkness, 100).cats(&[ActiveAttackDamage, CoinFlipChance, ApplySpecialCondition])
        .verified("Stage 1 Darkness evolving from Shroodle, 100 HP, weak Fighting, retreat 1. Darkness plus Colorless deals 90; on heads, the attacker picks one of the five Special Conditions to inflict on the opposing Active (grouped into Asleep/Confused/Paralyzed vs Burned/Poisoned).")
    => creature(Fighting, 1).evolves("Shroodle").attacks(vec![attack(
        EnergyCost::single(Darkness, 1, 1),
        90,
        |b| {
            b.deal_active_damage(90).on_heads(|b| {
                meg_92_choose_special_condition(b);
            });
        },
    )?]);

    "93" stage1("Steelix", Metal, 200).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Metal evolving from Onix, 200 HP, weak Fire, resists Grass, retreat 4. Two Colorless deal 40, or 240 while the attacker's owner has exactly 6 Prizes left. Two Metal plus two Colorless deal 140. Equivalent printing: https://limitlesstcg.com/cards/MEG/150."),
        reprints [("MEG", "150")]
    => creature(Fire, 4).resist(Grass).evolves("Onix").attacks(vec![
        attack(cost_c(2), 40, |b| {
            b.if_else(
                Condition::OwnPrizesEqual(6),
                |b| {
                    b.deal_active_damage(240);
                },
                |b| {
                    b.deal_active_damage(40);
                },
            );
        })?,
        plain_attack(EnergyCost::single(Metal, 2, 2), 140)?,
    ]);

    "94" basic("Mega Mawile ex", Metal, 270).mega_ex().cats(&[ActiveAttackDamage])
        .verified("Basic Metal Mega Evolution ex (3 Prizes), 270 HP, weak Fire, resists Grass, retreat 2. Two Metal deal 80 per Prize card the attacker's owner has taken (checked via exact remaining Prize count in a 6-Prize game). Two Metal plus Colorless deal 260, dropping to 30 base damage if the opposing Active already has any damage. Equivalent printing: https://limitlesstcg.com/cards/MEG/162."),
        reprints [("MEG", "162")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(EnergyCost::single(Metal, 2, 0), 0, meg_94_gobble_down)?,
        attack(EnergyCost::single(Metal, 2, 1), 260, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: Opponent,
                    filter: BoardFilter::Damaged,
                },
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(260);
                },
            );
        })?,
    ]);

    "95" basic("Dialga", Metal, 140).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 140 HP, weak Fire, resist Grass, retreat 2. One Metal deals 30. Two Metal plus one Colorless deal 80, or optionally shuffle every Energy attached to this creature back into the owner's deck for 160 instead (only offered when at least one Energy card is attached).")
    => creature(Fire, 2).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 30)?,
        attack(EnergyCost::single(Metal, 2, 1), 80, |b| {
            let skip = b.declare_label();
            let shuffle = b.declare_label();
            let done = b.declare_label();
            b.choose_mode_to_when(&[
                (None, skip),
                (
                    Some(Condition::HostAttachedEnergyCardsAtLeast {
                        filter: CardFilter::AnyEnergy,
                        min: 1,
                    }),
                    shuffle,
                ),
            ])
            .bind_label(skip)
            .deal_active_damage(80)
            .jump_to(done)
            .bind_label(shuffle)
            .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, true)
            .deal_active_damage(160)
            .bind_label(done);
        })?,
    ]);

    "96" basic("Tinkatink", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal, 70 HP, weak Fire, resist Grass, retreat 1. One Metal deals a plain 20.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 0), 20)?]);

    "97" stage1("Tinkatuff", Metal, 90).cats(&[ReactiveTrigger, CoinFlipChance, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 1 Metal from Tinkatink, 90 HP, weak Fire, resist Grass, retreat 2. Optional evolve-from-hand trigger flips a coin when the opposing Active carries Energy and discards one Energy from it on heads (blocked by effect immunity). One Metal deals 30.")
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Tinkatink")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::ActiveMatches {
                seat: Opponent,
                filter: BoardFilter::HasAttachedEnergy { special_only: false },
            })
            .on_heads(|b| {
                b.slot_op(
                    SlotTarget::OppActive,
                    SlotAction::DiscardEnergy { special_only: false },
                );
            });
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 0), 30)?]);

    "100" basic("Mega Latias ex", Dragon, 280).mega_ex()
        .cats(&[ActiveAttackDamage, SwitchActive, EnergyRemoval])
        .verified("Basic Dragon Mega Evolution ex, 280 HP (3 Prizes), no Weakness or Resistance, retreat 1. One Colorless deals 40 and optionally swaps this creature with a chosen friendly Benched creature. Fire, Psychic, and Colorless deal 300 and discard all Energy attached to this creature. Equivalent printings: https://limitlesstcg.com/cards/MEG/163, https://limitlesstcg.com/cards/MEG/181."),
        reprints [("MEG", "163"), ("MEG", "181")]
    => no_weakness(1).attacks(vec![
        attack(cost_c(1), 40, |b| {
            b.deal_active_damage(40);
            b.when(Condition::HasBenchCreature(Actor), |b| {
                let skip = b.declare_label();
                let do_switch = b.declare_label();
                let done = b.declare_label();
                b.choose_mode_to(&[skip, do_switch])
                    .bind_label(skip)
                    .jump_to(done)
                    .bind_label(do_switch)
                    .switch_active(Actor)
                    .bind_label(done);
            });
        })?,
        attack(EnergyCost::dual(Fire, 1, Psychic, 1, 1), 300, |b| {
            b.deal_active_damage(300)
                .move_host_energy(0, ANY_AMOUNT, CardFilter::AnyEnergy, false, false);
        })?,
    ]);

    "102" basic("Spearow", Colorless, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 60 HP, weak Lightning, resist Fighting, retreat 1. One Colorless discards all Tools on the opposing Active (one maximum per slot under current engine rules; blocked by effect immunity) before dealing 10. Equivalent printing: https://limitlesstcg.com/cards/MEG/151."),
        reprints [("MEG", "151")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 10, |b| {
            b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                .deal_active_damage(10);
        })?]);

    "103" stage1("Fearow", Colorless, 100).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Spearow, 100 HP, weak Lightning, resist Fighting, retreat 1. One Colorless flips 5 fair coins (never short-circuiting) and deals one combined hit of 30 per heads (0 heads skips damage).")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Spearow")
        .attacks(vec![attack(cost_c(1), 0, |b| {
            meg_103_coin_tree(b, 5, 0);
        })?]);

    "104" basic("Mega Kangaskhan ex", Colorless, 300).mega_ex()
        .cats(&[DrawCards, ActiveAttackDamage, CoinFlipChance])
        .verified_src("https://limitlesstcg.com/cards/MEG/104; official-rulebook-2026-02", "Basic Colorless Mega Evolution ex 300 HP (3 prizes); named-group once-per-turn ability while Active draws 2; [C][C][C] 200 + 50 per heads flipping until tails; weak Fighting, retreat 3"),
        reprints [("MEG", "164"), ("MEG", "182"), ("MEP", "25")]
    => creature(Fighting, 3)
        .ability(ability(Some(RUN_ERRAND_GROUP_BIT), false, |b| {
            b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                .draw(Actor, 2);
        })?)
        .attacks(vec![attack(cost_c(3), 200, |b| {
            b.flip_coins_until_tails()
                .deal_scaled_damage(200, 50, DamageScale::LastCount, false);
        })?]);

    "105" basic("Delibird", Colorless, 90).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Colorless, 90 HP, weak Lightning, resist Fighting, retreat 1. One Colorless may be used on the first player's opening turn: if the deck is not empty, take any one card from the deck into hand without revealing it, then shuffle. Two Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/MEG/152."),
        reprints [("MEG", "152")]
    => {
        let mut quick_gift = attack(cost_c(1), 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                pick(b, Deck, CardFilter::Any, 1, 1, ActorHand, false);
                b.shuffle_deck(Actor);
            });
        })?;
        quick_gift.usable_turn_one_going_first = true;
        creature(Lightning, 1)
            .resist(Fighting)
            .attacks(vec![quick_gift, plain_attack(cost_c(2), 30)?])
    };

    "106" basic("Miltank", Colorless, 120).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Colorless, 120 HP, weak Fighting, no Resistance, retreat 2. Two Colorless flip 2 fair coins (both always flip); if both land heads and any friendly creature is damaged, fully heal one chosen damaged friendly creature. Three Colorless deal 60.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.coin_flip(
                |b| {
                    b.on_heads(|b| {
                        b.when(
                            Condition::HasBoardMatching {
                                seat: Actor,
                                filter: BoardFilter::Damaged,
                            },
                            |b| {
                                b.choose_board_slot(Actor, BoardFilter::Damaged)
                                    .slot_op(SlotTarget::Selected, SlotAction::Heal(u16::MAX));
                            },
                        );
                    });
                },
                |b| {
                    b.on_heads(|_| {});
                },
            );
        })?,
        plain_attack(cost_c(3), 60)?,
    ]);

    "107" basic("Buneary", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless makes the Defending creature's attacks deal 20 less, before Weakness and Resistance, next turn. One Colorless deals 10.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.apply_host_lock(
                HostLockKind::OppOutgoingDamagePenalty(20),
                DURING_OPP_NEXT_TURN,
            );
        })?,
        plain_attack(cost_c(1), 10)?,
    ]);

    "108" stage1("Lopunny", Colorless, 110).cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Buneary, 110 HP, weak Fighting, no Resistance, retreat 1. One Colorless deals 50 to one chosen opposing Benched creature without Weakness or Resistance (respects Bench damage shields; no-op with an empty Bench). Two Colorless deal 60.")
    => creature(Fighting, 1).evolves("Buneary").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.bench_snipe_filtered(50, BoardFilter::BenchOnly, false, 1);
        })?,
        plain_attack(cost_c(2), 60)?,
    ]);

    "109" basic("Yungoos", Colorless, 70).cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, no Resistance, retreat 1. One Colorless draws one card. Two Colorless deal 20.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "111" basic("Stufful", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, no Resistance, retreat 2. One Colorless deals 10; two Colorless deal 20. Equivalent printing: https://limitlesstcg.com/cards/MEG/154."),
        reprints [("MEG", "154")]
    => creature(Fighting, 2).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "112" stage1("Bewear", Colorless, 130).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Stage 1 Colorless from Stufful, 130 HP, weak Fighting, no Resistance, retreat 3. Two Colorless deal 50. Three Colorless flip 2 fair coins (both always flip) and deal a single hit of 200 on two heads or 100 otherwise.")
    => creature(Fighting, 3).evolves("Stufful").attacks(vec![
        plain_attack(cost_c(2), 50)?,
        attack(cost_c(3), 100, |b| {
            b.coin_flip(
                |b| {
                    flip_damage(b, 200, 100);
                },
                |b| {
                    b.on_heads(|_| {});
                    b.deal_active_damage(100);
                },
            );
        })?,
    ]);

    "113" supporter("Acerola's Mischief").cats(&[ContinuousStatModifier])
        .verified("Playable only while the opponent has at most two Prize cards left. Pick one friendly creature in play; throughout the opponent's next turn, attacks from opposing ex creatures neither damage nor affect it."),
        reprints [("ASC", "180"), ("MEG", "165"), ("MEG", "183")]
    => trainer(|b| {
        b.precondition(Condition::OppPrizesAtMost(2))
            .choose_board_slot(Actor, BoardFilter::Any)
            .apply_slot_lock(
                SlotTarget::Selected,
                HostLockKind::PreventDamageAndEffectsFromFilter(EX),
                DURING_OPP_NEXT_TURN,
            );
    })?;

    "114" supporter("Boss's Orders").cats(&[SwitchActive])
        .verified_src("https://limitlesstcg.com/cards/MEG/114; official-rulebook-2026-02", "Supporter, needs an opposing Bench: the player picks one opposing benched creature and it trades places with the opposing Active."),
        reprints [("ASC", "183"), ("ASC", "256"), ("BRS", "132"), ("PAL", "172")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Opponent))
            .switch_active(Opponent);
    })?;

    "115" item("Energy Switch").cats(&[ContinuousStatModifier])
        .draft("Move 1 Basic Energy from one of the player's Pokemon to another of their Pokemon"),
        reprints [("CRZ", "129"), ("PBL", "107"), ("SIT", "212"), ("SSH", "162"), ("SVI", "173")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasBenchCreature(Actor),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasAttachedEnergy {
                    special_only: false,
                },
            },
        ])
        .move_attached_energy(true);
    })?;

    "116" item("Fighting Gong").cats(&[DeckSearchAndShuffle])
        .draft("Item: search deck for 1 basic Fighting energy or Basic Fighting creature, reveal, to hand, shuffle"),
        reprints [("ASC", "187"), ("MEG", "168")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreatureOrBasicEnergyOfElement(Fighting),
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "117" stadium("Forest of Vitality").cats(&[ContinuousStatModifier])
        .draft("Stadium: Grass Pokemon may evolve into Grass Pokemon the turn they enter play, except on a player's first turn"),
        reprints [("ASC", "188"), ("POR", "109")]
    => passive(PassiveEffect::AllowSameTurnEvolution { element: Grass });

    "119" supporter("Lillie's Determination").cats(&[HandShuffleDraw])
        .verified_src("limitless:MEG/119; https://compendium.pokegym.net/ruling/2420/", "Shuffle even an empty hand into the deck. Draw eight with exactly six Prizes left, otherwise draw six."),
        reprints [("ASC", "192"), ("MEG", "169"), ("MEG", "184")]
    => trainer(|b| {
        b.shuffle_hand_into_deck(Actor).if_else(
            Condition::OwnPrizesEqual(6),
            |b| {
                b.draw(Actor, 8);
            },
            |b| {
                b.draw(Actor, 6);
            },
        );
    })?;

    "121" item("Mega Signal").cats(&[DeckSearchAndShuffle])
        .verified("Search the deck for at most one Mega Evolution ex creature, show it, add it to hand, then randomize the deck."),
        reprints [("ASC", "193"), ("MEG", "171")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            Deck,
            CardFilter::HasTrait(TRAIT_MEGA),
            0,
            1,
            ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "122" stadium("Mystery Garden").cats(&[DrawCards])
        .verified("Stadium usable once during each player's own turn: discard one Energy card from hand in order to draw until your hand holds as many cards as you have Psychic creatures in play. Unusable unless your deck is nonempty and you would draw at least one card after the discard."),
        reprints [("MEG", "172"), ("ASC", "194")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Hand,
                filter: CardFilter::AnyEnergy,
                min: 1,
            },
            Condition::HandAtMostBoardMatching {
                seat: Actor,
                filter: BoardFilter::HasElement(Element::Psychic),
            },
        ])
        .pick_from_zone(
            Actor,
            PickZone::Hand,
            CardFilter::AnyEnergy,
            1,
            1,
            false,
            PickDest::ActorDiscard,
            true,
        )
        .draw_until_board_count(Actor, BoardFilter::HasElement(Element::Psychic));
    })?;

    "124" item("Premium Power Pro").cats(&[ContinuousStatModifier])
        .draft("Item: this turn, own Fighting attackers deal +30 to the opposing Active, added before Weakness/Resistance"),
        reprints [("ASC", "199"), ("MEG", "174")]
    => trainer(|b| {
        b.add_turn_damage_boost(
            BoardFilter::HasElement(Fighting),
            BoardFilter::ActiveOnly,
            30,
        );
    })?;

    "125" item("Rare Candy").cats(&[EvolutionSkip])
        .draft("Evolve Basic directly to Stage 2 (not turn 1, not played this turn); triggers on-evolve"),
        reprints [("PAF", "89"), ("SVI", "191"), ("MEG", "175")]
    => trainer(|b| {
        b.precondition(Condition::CanEvolutionSkip)
            .evolution_skip_basic_to_stage2();
    })?;

    "126" item("Repel").cats(&[SwitchActive])
        .verified("Requires an occupied opposing Bench. The other player chooses which of their Benched creatures replaces their Active.")
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Opponent))
            .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
    })?;

    "127" stadium("Risky Ruins").cats(&[ReactiveTrigger, PlaceDamageCounters])
        .draft("Stadium: placing Basic non-Darkness Pokemon onto bench during turn puts 2 counters on it")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnBasicNonDarknessBenchedDuringTurn,
        false,
        None,
        |b| {
            b.place_counters_on_selected_slot(2);
        },
    )?);

    "128" item("Strange Timepiece").cats(&[SelfBounceOrShuffle])
        .verified("Item: pick one own evolved Psychic creature and return one or more of the top Evolution cards on it to hand; the devolved creature cannot evolve again this turn.")
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::EvolvedOfElement(Psychic),
        })
        .devolve_own_slot(Some(Psychic));
    })?;

    "129" stadium("Surfing Beach").cats(&[SwitchActive])
        .verified("On their own turn, either player can use the Stadium once to exchange a Water Active with a Water reserve."),
        reprints [("CRI", "114")]
    => stadium_draft(|b| {
        let reserve = BoardFilter::BenchOfElement(Water);
        b.preconditions([
            Condition::OwnActiveMatches(BoardFilter::HasElement(Water)),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: reserve,
            },
        ])
        .switch_active_filtered(Actor, Actor, reserve);
    })?;

    "130" item("Switch").cats(&[SwitchActive])
        .verified_src("https://limitlesstcg.com/cards/MEG/130; official-rulebook-2026-02", "Item, needs an own Bench: the player's Active trades places with a benched creature of the player's choice; the opposing side is untouched."),
        reprints [("30C", "127"), ("CRZ", "144"), ("MEW", "206"), ("PFL", "123"), ("SSH", "183"), ("SVI", "194")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Actor))
            .switch_active(Actor);
    })?;

    "131" item("Ultra Ball").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/MEG/131; official-rulebook-2026-02", "Item whose cost is discarding exactly two other hand cards; then up to one creature of any stage or rule box is revealed from the deck into hand and the deck is randomized."),
        reprints [("30C", "128"), ("ASC", "213"), ("ASC", "264"), ("PAF", "91"), ("SVI", "196")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(2),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            2,
            2,
            PickDest::ActorDiscard,
            false,
        );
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
    })?;

    "132" supporter("Wally's Compassion").cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/MEG/132; official-rulebook-2026-02", "Supporter: heal all damage from 1 damaged friendly Mega Evolution ex and return all Energy attached to it publicly to owner's hand"),
        reprints [("MEG", "176"), ("MEG", "186")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::DamagedWithTrait(TRAIT_MEGA),
        })
        .heal_slot_and_return_attached_energy(Actor, BoardFilter::DamagedWithTrait(TRAIT_MEGA));
    })?;
}
/// Once-per-turn named group shared by every copy of the draw-3 discard ability.
pub(super) const LUNAR_GROUP_BIT: u8 = 9;

/// Disjoint named-group bit for `Mega Kangaskhan ex`'s once-per-turn Active draw
/// ability (Shard 2B budget: bits 4, 5).
pub(super) const RUN_ERRAND_GROUP_BIT: u8 = 4;

/// Roasting Heat reads "the opposing Active is Burned" as the negation of an unburned match.
fn mega_camerupt_attacks(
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
        attack(EnergyCost::single(Element::Fire, 1, 0), 80, |b| {
            b.if_else(
                Condition::ActiveMatches {
                    seat: RelSeat::Opponent,
                    filter: unburned,
                },
                |b| {
                    b.deal_active_damage(80);
                },
                |b| {
                    b.deal_active_damage(240);
                },
            );
        })?,
        attack(EnergyCost::single(Element::Fire, 1, 3), 280, |b| {
            b.deal_active_damage(280).discard_host_energy_by_units(2);
        })?,
    ];
    Ok(draft)
}

// No slice-local helpers required for MEG_01_4_37.

/// Helper for `MEG` 92 Grafaiai (Miraculous Paint): two-step exact choice across all
/// five Special Conditions using `ChooseMode` (group 0: Asleep/Confused/Paralyzed;
/// group 1: Burned/Poisoned).
fn meg_92_choose_special_condition(b: &mut prizeline_dsl::ProgramBuilder) {
    let [grp_rot, grp_dot, asleep, confused, paralyzed, burned, poisoned, done] =
        [(); 8].map(|()| b.declare_label());
    b.choose_mode_to(&[grp_rot, grp_dot])
        .bind_label(grp_rot)
        .choose_mode_to(&[asleep, confused, paralyzed])
        .bind_label(asleep)
        .apply_condition(RelSeat::Opponent, COND_ASLEEP)
        .jump_to(done)
        .bind_label(confused)
        .apply_condition(RelSeat::Opponent, COND_CONFUSED)
        .jump_to(done)
        .bind_label(paralyzed)
        .apply_condition(RelSeat::Opponent, COND_PARALYZED)
        .jump_to(done)
        .bind_label(grp_dot)
        .choose_mode_to(&[burned, poisoned])
        .bind_label(burned)
        .apply_condition(RelSeat::Opponent, COND_BURNED)
        .jump_to(done)
        .bind_label(poisoned)
        .apply_condition(RelSeat::Opponent, COND_POISONED)
        .bind_label(done);
}

/// Helper for `MEG` 94 Mega Mawile ex (Gobble Down): deals 80 damage per Prize card
/// taken in a 6-Prize Standard game via `Condition::OwnPrizesEqual`.
fn meg_94_gobble_down(b: &mut prizeline_dsl::ProgramBuilder) {
    let [p5, p4, p3, p2, p1, p0, done] = [(); 7].map(|()| b.declare_label());
    b.jump_if_to(Condition::OwnPrizesEqual(5), p5)
        .jump_if_to(Condition::OwnPrizesEqual(4), p4)
        .jump_if_to(Condition::OwnPrizesEqual(3), p3)
        .jump_if_to(Condition::OwnPrizesEqual(2), p2)
        .jump_if_to(Condition::OwnPrizesEqual(1), p1)
        .jump_if_to(Condition::OwnPrizesEqual(0), p0)
        .jump_to(done)
        .bind_label(p5)
        .deal_active_damage(80)
        .jump_to(done)
        .bind_label(p4)
        .deal_active_damage(160)
        .jump_to(done)
        .bind_label(p3)
        .deal_active_damage(240)
        .jump_to(done)
        .bind_label(p2)
        .deal_active_damage(320)
        .jump_to(done)
        .bind_label(p1)
        .deal_active_damage(400)
        .jump_to(done)
        .bind_label(p0)
        .deal_active_damage(480)
        .bind_label(done);
}

/// Builds a full depth-`remaining` binary tree of fair coin flips so Fearow (MEG 103)
/// always flips all 5 coins without short-circuiting and deals a single hit of `heads * 30`
/// (skipping damage entirely on 0 heads so on-damaged effects do not fire).
fn meg_103_coin_tree(b: &mut prizeline_dsl::ProgramBuilder, remaining: u8, heads: u16) {
    if remaining == 0 {
        if heads > 0 {
            b.deal_active_damage(heads * 30);
        }
        return;
    }
    b.coin_flip(
        |b| meg_103_coin_tree(b, remaining - 1, heads + 1),
        |b| meg_103_coin_tree(b, remaining - 1, heads),
    );
}
