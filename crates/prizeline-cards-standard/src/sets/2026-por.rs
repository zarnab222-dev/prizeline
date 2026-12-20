//! `POR`: canonical printings, reprint aliases, and card authoring.
use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
};
use prizeline_core::predicates::{CardPred, Position, Predicates, SlotPred};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED, CardFilter, Condition,
    Element, EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, VerifyError};

define_set! {
    "POR";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use RelSeat::Actor;
        let water = EnergyCost::single(Water, 1, 0);
        let one_dark = EnergyCost::single(Darkness, 1, 0);
        let grass = EnergyCost::single(Grass, 1, 0);
        let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
        b.deal_active_damage(damage)
        .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        };
    }

    "1" basic("Spinarak", Grass, 60).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Grass, 60 HP, weak Fire, retreat 1. One Grass hits for 10 and blocks the opposing Active from retreating during the opponent's next turn.")
    => creature(Fire, 1).attacks(vec![attack(grass, 10, |b| {
        b.deal_active_damage(10)
            .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
    })?]);

    "2" stage1("Ariados", Grass, 110).cats(&[ActiveAttackDamage, ApplySpecialCondition, PlayRestrictionLock])
        .verified("Stage 1 Grass from Spinarak, 110 HP, weak Fire, retreat 1. One Grass hits for 50, Poisons the opposing Active, and blocks it from retreating during the opponent's next turn.")
    => creature(Fire, 1)
        .evolves("Spinarak")
        .attacks(vec![attack(grass, 50, |b| {
            b.deal_active_damage(50)
                .apply_condition(Opponent, COND_POISONED)
                .apply_host_lock(HostLockKind::CantRetreatOppActive, DURING_OPP_NEXT_TURN);
        })?]);

    "3" basic("Shaymin", Grass, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, free retreat. Distinct from DRI 10. One Grass searches the deck for at most one Energy card of any kind to attach to a friendly Benched Grass creature, then shuffles (no search or shuffle without a deck card and a Benched Grass target). One Grass hits for 30.")
    => creature(Fire, 0).attacks(vec![
        attack(grass, 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
                b.when(
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::BenchOfElement(Grass),
                    },
                    |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::AnyEnergy,
                            0,
                            1,
                            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOfElement(Grass)),
                            false,
                        );
                        b.shuffle_deck(Actor);
                    },
                );
            });
        })?,
        plain_attack(grass, 30)?,
    ]);

    "4" basic("Snivy", Grass, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 70 HP, weak Fire, retreat 1. One Grass deals 30 to the opposing Active and 10 recoil to the attacker.")
    => creature(Fire, 1).attacks(vec![attack(grass, 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "5" stage1("Servine", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Grass from Snivy, 100 HP, weak Fire, retreat 1. One Grass deals 40.")
    => creature(Fire, 1)
        .evolves("Snivy")
        .attacks(vec![plain_attack(grass, 40)?]);

    "6" stage2("Serperior", Grass, 160).cats(&[ActiveAttackDamage])
        .verified("Stage 2 Grass from Servine, 160 HP, weak Fire, retreat 2. One Grass deals 20 per friendly creature in play. Three Grass deal 100, or 250 when Rosa's Encouragement is in the attacker's discard pile.")
    => creature(Fire, 2)
        .evolves("Servine")
        .attacks(vec![
            attack(grass, 0, |b| {
                b.deal_scaled_damage(0, 20, DamageScale::BoardCount(Actor, BoardFilter::Any), false);
            })?,
            attack(EnergyCost::single(Grass, 3, 0), 100, |b| {
                b.if_else(
                    discarded(
                        CardFilter::HasSpecies(registry_species("Rosa's Encouragement")),
                        1,
                    ),
                    |b| {
                        b.deal_active_damage(250);
                    },
                    |b| {
                        b.deal_active_damage(100);
                    },
                );
            })?,
        ]);

    "7" basic("Scatterbug", Grass, 40).cats(&[ActiveAttackDamage])
        .verified("One Grass deals 20 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(grass, 20)?]);

    "8" stage1("Spewpa", Grass, 80).cats(&[CoinFlipChance])
        .verified("One Grass flips for protection. Heads shields the attacker from opposing attack damage and effects through the opponent's next turn."),
        reprints [("POR", "89")]
    => creature(Fire, 3)
        .evolves("Scatterbug")
        .attacks(vec![attack(grass, 0, |b| {
            b.on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?]);

    "9" stage2("Vivillon", Grass, 120).cats(&[HandShuffleDraw, ActiveAttackDamage])
        .verified("Each copy can bottom the opponent's nonempty hand in random order once per turn, then the opponent draws four. One Grass deals 60, or 120 with a Stadium.")
    => creature(Fire, 1)
        .evolves("Spewpa")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HandNonEmpty(Opponent))
                .shuffle_hand_to_bottom_deck(Opponent)
                .when(Condition::LastCountPositive, |b| {
                    b.draw(Opponent, 4);
                });
        })?)
        .attacks(vec![attack(grass, 60, |b| {
            b.if_else(
                Condition::StadiumInPlay,
                |b| {
                    b.deal_active_damage(120);
                },
                |b| {
                    b.deal_active_damage(60);
                },
            );
        })?]);

    "10" basic("Rowlet", Grass, 80).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Grass, 80 HP, weak Fire, retreat 2. Distinct from SFA 3. One Grass fetches up to one creature card from the deck, reveals it to hand, and shuffles when the deck is nonempty. Three Colorless deal 30. Equivalent printing: https://limitlesstcg.com/cards/POR/90."),
        reprints [("POR", "90")]
    => creature(Fire, 2).attacks(vec![
        attack(grass, 0, |b| {
            b.when(Condition::DeckNonEmpty(Actor), |b| {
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
            });
        })?,
        plain_attack(cost_c(3), 30)?,
    ]);

    "11" stage1("Dartrix", Grass, 100).cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("One Grass deals 20. Three Colorless deal 90 to a chosen opposing creature, then discard every Energy attached to the attacker.")
    => creature(Fire, 2).evolves("Rowlet").attacks(vec![
        plain_attack(grass, 20)?,
        attack(cost_c(3), 90, |b| {
            b.bench_snipe_damage(90).move_host_energy(
                0,
                u8::MAX,
                CardFilter::AnyEnergy,
                false,
                false,
            );
        })?,
    ]);

    "12" stage2("Decidueye ex", Grass, 320).ex()
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Stage 2 Grass ex from Dartrix, 320 HP, Fire weakness, retreat 2. While the opponent holds exactly four cards its attacks ignore every Colorless in their costs. Grass plus three Colorless deal 240 and discard one Energy from the opposing Active."),
        reprints [("POR", "100")]
    => CardDraft {
        evolves_from: Some("Dartrix"),
        weakness: Some(Fire),
        retreat: 2,
        attacks: vec![attack(EnergyCost::single(Grass, 1, 3), 240, |b| {
            b.deal_active_damage(240);
            discard_opp_active_energy(b, false);
        })?],
        ..CardDraft::default()
    }
    .gated_passive(
        Some(Condition::HandSize {
            seat: Opponent,
            cmp: Comparison::Eq,
            n: 4,
        }),
        PassiveEffect::AttackCostModifier {
            scope: CostScope::Host,
            colorless_delta: 0,
            any_type_reduction: 0,
            ignore_colorless: true,
        },
    );

    "13" stage1("Fletchinder", Fire, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Fire from Fletchling, 90 HP, weak Lightning, resists Fighting, retreat 1. Two Fire deal 60.")
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Fletchling")
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 2, 0), 60)?]);

    "14" stage2("Talonflame", Fire, 150).cats(&[CoinFlipChance, OpponentHandRevealDiscard, ActiveAttackDamage])
        .verified("Stage 2 Fire from Fletchinder, 150 HP, weak Lightning, resists Fighting, retreat 1. Once per turn per copy while the opponent holds a card, flip a coin and discard one random opposing hand card on heads. Two Fire deal 110. Equivalent printing: https://limitlesstcg.com/cards/POR/91."),
        reprints [("POR", "91")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Fletchinder")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HandNonEmpty(Opponent))
                .on_heads(|b| {
                    b.discard_random_hand(Opponent, 1);
                });
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 2, 0), 110)?]);

    "15" basic("Salandit", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fire, 70 HP, weak Water, retreat 1. One Fire deals 20.")
    => creature(Water, 1).attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?]);

    "16" stage1("Salazzle ex", Fire, 260).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, ApplySpecialCondition, SwitchActive])
        .verified("Stage 1 Fire ex from Salandit, 260 HP (2 prizes), weak Water, retreat 1. One Fire privately searches the deck for up to two cards to hand and shuffles when the deck is nonempty. Two Fire deal 100, Burn and Poison the opposing Active, and switch the attacker with a friendly Benched creature if one exists. Equivalent printing: https://limitlesstcg.com/cards/POR/101."),
        reprints [("POR", "101")]
    => creature(Water, 1)
        .evolves("Salandit")
        .attacks(vec![
            attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::Any,
                        0,
                        2,
                        PickDest::ActorHand,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            })?,
            attack(EnergyCost::single(Fire, 2, 0), 100, |b| {
                b.deal_active_damage(100)
                    .apply_condition(Opponent, COND_BURNED | COND_POISONED)
                    .when(Condition::HasBenchCreature(Actor), |b| {
                        b.switch_active(Actor);
                    });
            })?,
        ]);

    "17" basic("Turtonator", Fire, 120).cats(&[ReactiveTrigger, EnergyRemoval, CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Fire, 120 HP, weak Water, retreat 2. Mandatory trigger when Active and damaged by an opposing attack (even if Knocked Out): discard one Energy from the attacking creature (chosen by Turtonator's owner when types differ). Two Fire plus Colorless deal 80, or 160 on heads.")
    => creature(Water, 2)
        .trigger(trigger(
            TriggerKind::OnActiveDamagedByOppAttack,
            false,
            None,
            |b| {
                b.slot_op(
                    SlotTarget::TriggerSubject,
                    SlotAction::DiscardEnergy {
                        special_only: false,
                    },
                );
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 80, |b| {
            flip_damage(b, 160, 80);
        })?]);

    "18" basic("Seel", Water, 80).cats(&[ActiveAttackDamage])
        .verified("One Water pays for 10 damage. Two Water pay for 30."),
        reprints [("MEP", "116")]
    => creature(Lightning, 2).attacks(vec![
        plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
        plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
    ]);

    "19" stage1("Dewgong", Water, 130).cats(&[ActiveAttackDamage])
        .verified("Evolves from Seel. Wash Out repeatedly moves one Water-providing Energy from a Benched ally to the owner's Active creature when a valid transfer exists. Two Water deal 60.")
    => creature(Element::Lightning, 2)
        .evolves("Seel")
        .ability(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: true,
            requires_opp_ko_last_turn: false,
            program: prog(|b| {
                let energy = CardFilter::EnergyProviding(Water);
                b.precondition(Condition::CanMoveEnergy {
                    src: BoardFilter::BenchOnly,
                    dst: BoardFilter::ActiveOnly,
                    energy,
                })
                .move_energy_between(
                    BoardFilter::BenchOnly,
                    BoardFilter::ActiveOnly,
                    energy,
                    1,
                );
            })?,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Water, 2, 0), 60)?]);

    "20" basic("Staryu", Water, 70).cats(&[ActiveAttackDamage])
        .verified("Deals 20 for one Water and has Lightning weakness.")
    => creature(Lightning, 1).attacks(vec![plain_attack(water, 20)?]);

    "21" stage1("Mega Starmie ex", Water, 330).mega_ex()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Hits the Active for 120 and a single opposing Bench target for 50. Its 210 damage bypasses defensive effects, weakness and resistance."),
        reprints [("POR", "102"), ("POR", "118")]
    => creature(Lightning, 2).evolves("Staryu").attacks(vec![
        attack(water, 120, |b| {
            b.deal_active_damage(120)
                .bench_snipe_filtered(50, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(cost_c(3), 210, |b| {
            b.deal_raw_active_damage(210, true);
        })?,
    ]);

    "22" basic("Lapras ex", Water, 210).ex().cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Water ex, 210 HP (2 prizes), weak Lightning, retreat 2. Distinct from SCR 32. One Water deals 30 per Water Energy unit attached to the attacker, then switches with a friendly Benched creature if one exists. Three Water deal 140.")
    => creature(Lightning, 2).attacks(vec![
        attack(water, 0, |b| {
            b.deal_scaled_damage(0, 30, DamageScale::HostEnergyOfElement(Some(Water)), false)
                .when(Condition::HasBenchCreature(Actor), |b| {
                    b.switch_active(Actor);
                });
        })?,
        plain_attack(EnergyCost::single(Water, 3, 0), 140)?,
    ]);

    "26" basic("Shinx", Lightning, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("Basic Lightning, 70 HP, weak Fighting, retreat 1. One Lightning flips two coins and deals 10 per heads (no damage call on two tails).")
    => creature(Fighting, 1).attacks(vec![attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
        damage_per_heads(b, 2, 10);
    })?]);

    "30" basic("Clefairy", Psychic, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, weak Metal, retreat 1. One Psychic forces one opposing Benched creature to the Active Spot when the opponent has a Bench. Two Psychic deal 30. Equivalent printing: https://limitlesstcg.com/cards/POR/94."),
        reprints [("POR", "94")]
    => creature(Metal, 1).attacks(vec![
        attack(cost_p(), 0, |b| {
            b.when(Condition::HasBenchCreature(Opponent), |b| {
                b.switch_active(Opponent);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 2, 0), 30)?,
    ]);

    "32" basic("Mawile", Psychic, 110).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 110 HP, Metal weakness, retreat 2. Psychic plus Colorless optionally discards up to two Energy cards from hand and hits for 60 per discarded card.")
    => creature(Metal, 2).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        0,
        |b| {
            pick(
                b,
                PickZone::Hand,
                CardFilter::AnyEnergy,
                0,
                2,
                PickDest::ActorDiscard,
                false,
            );
            b.deal_scaled_damage(0, 60, DamageScale::LastCount, false);
        },
    )?]);

    "33" basic("Espurr", Psychic, 60).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 60 HP, Darkness weakness, Fighting resistance, retreat 1. One Colorless heals 20 damage from the attacker. One Psychic deals 10. Equivalent printing: https://limitlesstcg.com/cards/POR/95."),
        reprints [("POR", "95")]
    => creature(Darkness, 1).resist(Fighting).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.heal_active(20);
        })?,
        plain_attack(cost_p(), 10)?,
    ]);

    "34" stage1("Meowstic", Psychic, 100).cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Espurr, 100 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic Confuses the opposing Active. One Psychic deals 30 plus 30 per Energy unit attached to the opposing Active.")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Espurr")
        .attacks(vec![
            attack(cost_p(), 0, |b| {
                b.apply_condition(Opponent, COND_CONFUSED);
            })?,
            attack(cost_p(), 30, |b| {
                b.deal_scaled_damage(30, 30, DamageScale::OppActiveAttachedEnergy, false);
            })?,
        ]);

    "35" basic("Spritzee", Psychic, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 70 HP, Metal weakness, retreat 1. One Colorless removes 30 damage from any chosen friendly creature. One Psychic deals 10.")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Any)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
        })?,
        plain_attack(cost_p(), 10)?,
    ]);

    "36" stage1("Aromatisse", Psychic, 120).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 1 Psychic from Spritzee, 120 HP, Metal weakness, retreat 1. Per-copy once-per-turn Ability searches the deck for up to two Basic Psychic Energy, reveals them to hand, and shuffles (requires a nonempty deck). Psychic plus Colorless deals 50 and heals 30 from the attacker.")
    => creature(Metal, 1)
        .evolves("Spritzee")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Psychic),
                0,
                2,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 50, |b| {
            b.deal_active_damage(50).heal_active(30);
        })?]);

    "37" basic("Nosepass", Fighting, 90).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 90 HP, Grass weakness, retreat 3. Two Fighting deal 40.")
    => creature(Grass, 3).attacks(vec![plain_attack(cost_f(2), 40)?]);

    "38" stage1("Probopass", Fighting, 140).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Stage 1 Fighting from Nosepass, 140 HP, Grass weakness, retreat 3. Two Fighting deal 60. Three Fighting plus Colorless deal 260 and discard three Energy units from the attacker. Equivalent printing: https://limitlesstcg.com/cards/POR/96."),
        reprints [("POR", "96")]
    => creature(Grass, 3).evolves("Nosepass").attacks(vec![
        plain_attack(cost_f(2), 60)?,
        energy_discard_attack(EnergyCost::single(Fighting, 3, 1), 260, 3, None)?,
    ]);

    "41" basic("Landorus", Fighting, 120).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 120 HP, Grass weakness, retreat 1. Two Fighting deal 50 ignoring Resistance (Weakness still applies). Two Fighting plus Colorless deal 120 and bounce one attached Energy card from the attacker to hand.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_f(2), 50, |b| {
            b.deal_active_damage_opts(50, true, false, false);
        })?,
        attack(EnergyCost::single(Fighting, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
        })?,
    ]);

    "42" basic("Binacle", Fighting, 80).cats(&[DrawCards, ActiveAttackDamage])
        .verified("One Fighting draws two from the owner's deck. Two Fighting instead deal 30 damage."),
        reprints [("MEP", "87")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 0), 30)?,
    ]);

    "43" stage1("Barbaracle", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Each copy can attach one basic Fighting Energy from hand to a friendly Fighting creature once per turn. Its attack deals 80."),
        reprints [("MEP", "65")]
    => creature(Grass, 2)
        .evolves("Binacle")
        .ability(ability(None, false, |b| {
            let filter = CardFilter::BasicEnergyOfElement(Fighting);
            let host = BoardFilter::HasElement(Fighting);
            b.preconditions([
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter,
                    min: 1,
                },
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: host,
                },
            ]);
            pick(
                b,
                PickZone::Hand,
                filter,
                1,
                1,
                PickDest::AttachToMatchingActorSlots(host),
                false,
            );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 2, 1), 80)?]);

    "46" basic("Hawlucha", Fighting, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Fighting, 70 HP, Psychic weakness, free retreat. One Fighting deals 30, or 90 if any friendly Benched creature has damage counters.")
    => CardDraft {
        with_predicates: Some(por_46_hawlucha_attacks),
        ..creature(Psychic, 0)
    };

    "47" basic("Mega Zygarde ex", Fighting, 310).mega_ex()
        .cats(&[CoinFlipChance, BenchSnipeDamage, ActiveAttackDamage])
        .verified("Basic Fighting Mega ex, 310 HP, Grass weakness, retreat 2. Three Fighting deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn. Five Fighting flip once per opposing creature, dealing 150 on heads, with Weakness and Resistance only for the Active."),
        reprints [("MEP", "71"), ("POR", "104"), ("POR", "120"), ("POR", "124")]
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 3, 0), 200, |b| {
            take_30_less(b, 200)
        })?,
        attack(EnergyCost::single(Fighting, 5, 0), 0, |b| {
            b.targeted_hits(TargetedHits {
                seat: Opponent,
                filter: BoardFilter::Any,
                picks: 1,
                distinct: true,
                all_matching: true,
                per_slot_coin: true,
                base: 150,
                per_unit: 0,
                scale: DamageScale::None,
                kind: HitKind::Damage {
                    apply_wr: true,
                    ignore_effects: false,
                },
            });
        })?,
    ]);

    "48" basic("Gastly", Darkness, 70).cats(&[CoinFlipChance, ActiveAttackDamage])
        .verified("One Darkness buys a single flip. Only heads deals the printed 30 damage.")
    => creature(Fighting, 1).attacks(vec![attack(one_dark, 30, |b| {
        let done = b.declare_label();
        b.flip_coin_jump_to(done)
            .deal_active_damage(30)
            .bind_label(done);
    })?]);

    "49" stage1("Haunter", Darkness, 100).cats(&[PlaceDamageCounters])
        .verified("One Darkness adds three counters directly to the defending Active.")
    => creature(Fighting, 1)
        .evolves("Gastly")
        .attacks(vec![attack(one_dark, 0, |b| {
            b.place_counters_on_seat_active(Opponent, 3);
        })?]);

    "51" basic("Skorupi", Darkness, 80).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Basic Darkness, 80 HP, Fighting weakness, retreat 2. Two Darkness deal 20 and Poison the opposing Active.")
    => creature(Fighting, 2).attacks(vec![attack(
        EnergyCost::single(Darkness, 2, 0),
        20,
        |b| {
            b.deal_active_damage(20)
                .apply_condition(Opponent, COND_POISONED);
        },
    )?]);

    "52" stage1("Drapion", Darkness, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("Stage 1 Darkness from Skorupi, 140 HP, Fighting weakness, retreat 3. Two Darkness deal 60. Three Darkness deal 100, inflict 70 recoil on the attacker, and leave the opposing Active Paralyzed and Poisoned. Equivalent printing: https://limitlesstcg.com/cards/POR/97."),
        reprints [("POR", "97")]
    => creature(Fighting, 3).evolves("Skorupi").attacks(vec![
        plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?,
        attack(EnergyCost::single(Darkness, 3, 0), 100, |b| {
            b.deal_active_damage(100)
                .self_attack_damage(70)
                .apply_condition(Opponent, COND_PARALYZED | COND_POISONED);
        })?,
    ]);

    "54" basic("Chien-Pao", Darkness, 120).cats(&[ActiveAttackDamage, SwitchActive])
        .verified("Basic Darkness, 120 HP, Grass weakness, retreat 1. One Darkness deals 20 with an optional switch to a friendly Benched creature. Two Darkness plus Colorless deal 80, or 160 against an opposing Rule Box (ex) Active.")
    => creature(Grass, 1).attacks(vec![
        attack(one_dark, 20, |b| {
            b.deal_active_damage(20);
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
        ex_bonus_attack(EnergyCost::single(Darkness, 2, 1), 80, 80)?,
    ]);

    "55" basic("Mega Skarmory ex", Metal, 260).mega_ex().cats(&[BenchSnipeDamage])
        .verified("Basic Mega ex Metal 260 HP (3 prizes). Two Metal plus one Colorless attack: shuffle every Energy on the attacker into its owner's deck, then hit any one opposing creature for 220 (Weakness/Resistance only if that target is Active). Weak Lightning, resists Fighting, free retreat. Reprint https://limitlesstcg.com/cards/POR/106 shares this text."),
        reprints [("POR", "106")]
    => creature(Lightning, 0).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Metal, 2, 1),
        220,
        |b| {
            b.bench_snipe_damage(220).move_host_energy(
                0,
                u8::MAX,
                CardFilter::AnyEnergy,
                false,
                true,
            );
        },
    )?]);

    "56" basic("Honedge", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 70 HP. One-Colorless attack for a flat 10. Weak Fire, resists Grass, retreat 2.")
    => creature(Fire, 2)
        .resist(Grass)
        .attacks(vec![plain_attack(cost_c(1), 10)?]);

    "57" stage1("Doublade", Metal, 100).cats(&[ActiveAttackDamage])
        .verified("Two units pay for a voluntary simultaneous hand reveal. Each shown copy of Honedge, Doublade or Aegislash adds 60 damage and stays in hand."),
        reprints [("MEP", "67"), ("POR", "98")]
    => CardDraft {
        with_predicates: Some(add_weaponized_swords),
        ..creature(Fire, 2).resist(Grass).evolves("Honedge")
    };

    "58" stage2("Aegislash", Metal, 150).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Three units pay for 80. One Metal plus three other units pay for 230 and prevent this attacker from attacking on its next turn.")
    => creature(Fire, 3)
        .resist(Grass)
        .evolves("Doublade")
        .attacks(vec![
            plain_attack(cost_c(3), 80)?,
            attack(EnergyCost::single(Metal, 1, 3), 230, |b| {
                b.deal_active_damage(230)
                    .apply_host_lock(HostLockKind::CantAttack, 3);
            })?,
        ]);

    "59" basic("Klefki", Metal, 70).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Basic Metal, 70 HP, Fire weakness, Grass resistance, retreat 1. One Metal deals 30 and prevents the opposing Active from using one chosen attack during the opponent's next turn.")
    => creature(Fire, 1)
        .resist(Grass)
        .attacks(vec![attack(EnergyCost::single(Metal, 1, 0), 30, |b| {
            b.deal_active_damage(30).lock_chosen_opp_attack_slot();
        })?]);

    "60" basic("Rattata", Colorless, 40).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 40 HP, Fighting weakness, retreat 1. One Colorless deals 30 and inflicts 10 recoil on the attacker.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "61" stage1("Raticate", Colorless, 90).cats(&[ActiveAttackDamage])
        .verified("Stage 1 Colorless from Rattata, 90 HP, Fighting weakness, retreat 1. One Colorless discards the opposing Active's attached Tool(s) before dealing 20. One Colorless deals 40 for each damage counter across all friendly Benched Rattata. Equivalent printing: https://limitlesstcg.com/cards/POR/99."),
        reprints [("POR", "99")]
    => creature(Fighting, 1).evolves("Rattata").attacks(vec![
        attack(cost_c(1), 20, |b| {
            b.slot_op(SlotTarget::OppActive, SlotAction::DiscardTool)
                .deal_active_damage(20);
        })?,
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(
                0,
                40,
                DamageScale::BoardDamageCounters(
                    Actor,
                    BoardFilter::BenchHasSpecies(registry_species("Rattata")),
                ),
                false,
            );
        })?,
    ]);

    "62" basic("Meowth ex", Colorless, 170).ex()
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Benching from hand offers a Supporter search with a public reveal and shuffle. Accepting consumes the shared Last-Ditch use for the turn. After hitting for 60, return this creature and its attachments to hand."),
        reprints [("POR", "107"), ("POR", "121")]
    => creature(Fighting, 1)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, Some(1), |b| {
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
        })?)
        .attacks(vec![attack(cost_c(3), 60, |b| {
            b.deal_active_damage(60).bounce_or_shuffle_host(false);
        })?]);

    "64" basic("Bunnelby", Colorless, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Colorless, 70 HP, weak Fighting, retreat 1. One Colorless deals 10 damage.")
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "65" stage1("Diggersby", Colorless, 150).cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 1 Colorless from Bunnelby, 150 HP, weak Fighting, retreat 4. One Colorless deals 140 to the opposing Active and 30 attack damage to each friendly Benched creature (no Weakness or Resistance on the Bench). Three Colorless deal 100.")
    => creature(Fighting, 4).evolves("Bunnelby").attacks(vec![
        attack(cost_c(1), 140, |b| {
            b.deal_active_damage(140).targeted_hits(TargetedHits {
                seat: Actor,
                filter: BoardFilter::BenchOnly,
                picks: 1,
                distinct: true,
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
        plain_attack(cost_c(3), 100)?,
    ]);

    "67" basic("Furfrou", Colorless, 90).cats(&[OpponentHandRevealDiscard, ActiveAttackDamage])
        .verified("Basic Colorless, 90 HP, weak Fighting, retreat 1. One Colorless randomly discards cards from the opposing hand until at most five remain (no-op at five or fewer). One Colorless deals 30 damage.")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            // Binary decomposition of the excess above 5 covers 0..=63 (a seat holds at most 60 cards).
            for chunk in [32u8, 16, 8, 4, 2, 1] {
                b.when(
                    Condition::HandSize {
                        seat: Opponent,
                        cmp: Comparison::Gt,
                        n: POR_67_HAND_TRIM_TARGET + (chunk - 1),
                    },
                    |b| {
                        b.discard_random_hand(Opponent, chunk);
                    },
                );
            }
        })?,
        plain_attack(cost_c(1), 30)?,
    ]);

    "71" item("Crushing Hammer").cats(&[CoinFlipChance, EnergyRemoval])
        .verified("Requires opposing attached Energy. Heads lets the player choose an opposing creature and discard one of its Energy cards. Tails leaves the attachments unchanged."),
        reprints [("SVI", "168"), ("PBL", "105")]
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Opponent,
            filter: BoardFilter::HasAttachedEnergy {
                special_only: false,
            },
        })
        .on_heads(|b| {
            b.discard_opp_energy(false);
        });
    })?;

    "72" item("Energy Search").cats(&[DeckSearchAndShuffle])
        .verified("Item: find up to one Basic Energy in the deck, show it, take it into hand, then randomize the deck. Equivalent printing: https://limitlesstcg.com/cards/SVI/172."),
        reprints [("SVI", "172")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "73" item("Energy Swatter").cats(&[OpponentHandRevealDiscard])
        .verified("Item: requires a non-empty opposing hand. Reveals that hand and moves one chosen Energy card found there to the bottom of the opponent's deck (none moved if no Energy is present).")
    => trainer(|b| {
        b.precondition(Condition::HandNonEmpty(Opponent))
            .with_revealed_opp_hand(|b| {
                b.pick_from_zone(
                    Opponent,
                    PickZone::Hand,
                    CardFilter::AnyEnergy,
                    1,
                    1,
                    false,
                    PickDest::ZoneOwnerDeckBottom,
                    false,
                );
            });
    })?;

    "74" item("Hole-Digging Shovel")
        .verified("Item: requires a non-empty deck. Discards the top two cards of the owner's deck (or the single remaining card if only one is left).")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .discard_top_deck(Actor, 2);
    })?;

    "75" supporter("Jacinthe")
        .verified("Supporter: requires a damaged friendly Psychic creature. Heals 150 damage from one chosen damaged friendly Psychic creature. Equivalent printings: https://limitlesstcg.com/cards/POR/110, https://limitlesstcg.com/cards/POR/122."),
        reprints [("POR", "110"), ("POR", "122")]
    => predicate_draft(por_75_jacinthe_draft);

    "76" supporter("Judge").cats(&[HandShuffleDraw])
        .draft("Reset both hands to four; either player's remaining hand or deck can enable play."),
        reprints [("DRI", "167"), ("DRI", "222"), ("PAF", "228"), ("SVI", "176")]
    => trainer(|b| {
        b.any_preconditions([
            Condition::HandNonEmpty(Actor),
            Condition::DeckNonEmpty(Actor),
            Condition::HandNonEmpty(Opponent),
            Condition::DeckNonEmpty(Opponent),
        ])
        .shuffle_hand_into_deck(Actor)
        .shuffle_hand_into_deck(Opponent)
        .draw(Actor, 4)
        .draw(Opponent, 4);
    })?;

    "77" stadium("Lumiose City").cats(&[DeckSearchAndShuffle])
        .verified("Either player may use their turn's Stadium action to recruit a Basic into an open Bench slot. The search shuffles and ends the turn even on a miss."),
        reprints [("POR", "111")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::HasBenchSpace(Actor),
            Condition::DeckNonEmpty(Actor),
        ]);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreature { max_hp: None },
            0,
            1,
            PickDest::ActorBench,
            false,
        );
        b.shuffle_deck(Actor).end_turn_after_effect();
    })?;

    "79" supporter("Naveen").cats(&[DrawCards])
        .verified_src("limitless:POR/79; limitless:POR/112; official-rulebook-2026-02", "Supporter: before drawing you may discard any number of hand cards, then draw until you have 5 in hand; unusable if no card could be drawn this way (empty deck), and the discard must leave fewer than 5 so the draw is never empty"),
        reprints [("POR", "112")]
    => trainer(|b| {
        // Any discard still leaves a draw possible, so only an empty deck
        // makes "you can't draw any cards in this way" true at play time.
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Hand,
            CardFilter::Any,
            0,
            ANY_AMOUNT,
            PickDest::ActorDiscard,
            false,
        );
        // The card cannot resolve without drawing: while the hand is still at
        // or above the target, one more discard is mandatory. Forward-only
        // control flow, so the loop is unrolled to the largest possible hand.
        for _ in 0..NAVEEN_FORCED_DISCARDS {
            b.unless(Condition::HandSizeBelow(NAVEEN_HAND_SIZE), |b| {
                pick(
                    b,
                    PickZone::Hand,
                    CardFilter::Any,
                    1,
                    1,
                    PickDest::ActorDiscard,
                    false,
                );
            });
        }
        b.draw_until_hand_size(NAVEEN_HAND_SIZE);
    })?;

    "80" item("Poké Ball").cats(&[CoinFlipChance, DeckSearchAndShuffle])
        .verified("Item: requires a non-empty deck. Flip a coin; heads searches the deck for up to one creature, reveals it to hand, and shuffles the deck. Tails does nothing and does not shuffle.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .on_heads(|b| {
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
            });
    })?;

    "81" item("Poké Pad").cats(&[DeckSearchAndShuffle])
        .verified("Item fetching one creature without a Rule Box from the deck, shown to the opponent, then the deck is randomized; ex creatures never qualify."),
        reprints [("30C", "126"), ("POR", "113"), ("ASC", "198")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::NonRuleBoxCreature,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "82" item("Pokémon Catcher").cats(&[CoinFlipChance, SwitchActive])
        .verified("Needs an opposing Benched creature. On a heads flip the user promotes an opposing Benched creature of their choice; tails does nothing."),
        reprints [("SVI", "187"), ("DLR", "129")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Opponent))
            .on_heads(|b| {
                b.switch_active(Opponent);
            });
    })?;

    "83" item("Potion")
        .verified("Item: requires a damaged friendly creature. Heals 30 damage from one chosen damaged friendly creature.")
    => trainer(|b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: BoardFilter::Damaged,
        })
        .choose_board_slot(Actor, BoardFilter::Damaged)
        .slot_op(SlotTarget::Selected, SlotAction::Heal(30));
    })?;

    "84" supporter("Rosa's Encouragement").cats(&[DiscardRecovery])
        .verified("While behind on Prizes, recover one or two discarded Basic Energy and attach them to the same friendly Stage 2."),
        reprints [("POR", "114"), ("POR", "123")]
    => trainer(|b| {
        b.preconditions([
            Condition::MorePrizesThanOpp,
            Condition::HasBoardMatching {
                seat: Actor,
                filter: BoardFilter::Stage2,
            },
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
        ])
        .choose_board_slot(Actor, BoardFilter::Stage2);
        pick(
            b,
            PickZone::Discard,
            CardFilter::BasicEnergy,
            1,
            2,
            PickDest::AttachToSelectedSlot,
            true,
        );
    })?;

    "85" supporter("Tarragon").cats(&[DiscardRecovery])
        .verified("Recover one to four cards from the public discard pile, combining Fighting creatures of any stage with basic Fighting Energy in any proportion."),
        reprints [("POR", "116")]
    => trainer(|b| {
        let filter = CardFilter::CreatureOrBasicEnergyOfElement(Fighting);
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            filter,
            1,
            4,
            PickDest::ActorHand,
            true,
        );
    })?;

    "86" special_energy("Growing Grass Energy").typed(Grass).cats(&[ContinuousStatModifier])
        .draft("Special Energy, provides [G]; a Grass host gets +20 max HP"),
        reprints [("DLR", "133")]
    => passive(PassiveEffect::MaxHpBonusIfElement {
        element: Grass,
        amount: 20,
    });

    "87" special_energy("Rocky Fighting Energy").typed(Fighting).cats(&[ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/POR/87; official-rulebook-2026-02", "Special Energy: provides [F] while attached to any creature; prevents all effects (not damage) of opposing attacks on a Fighting host")
    => passive(PassiveEffect::PreventOppAttackEffectsIfElement { element: Fighting });

    "88" special_energy("Telepathic Psychic Energy").typed(Psychic)
        .cats(&[SpecialEnergyAttachTrigger, DeckSearchAndShuffle])
        .draft("Provides [P]; on attach from hand to [P] Pokemon, bench up to 2 Basic [P] from deck")
    => CardDraft::default().trigger(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
        b.when(Condition::HostHasElement(Psychic), |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicCreatureOfElement { element: Psychic },
                    0,
                    2,
                    PickDest::ActorBench,
                    false,
                );
                b.shuffle_deck(Actor);
            });
        });
    })?);
}
/// Single forced discards Naveen unrolls so its draw cannot come up empty. A hand never
/// exceeds one seat's card count (`MAX_CARDS / 2`), so at most that many minus
/// `NAVEEN_HAND_SIZE - 1` discards are ever needed to fall below the draw target.
pub(super) const NAVEEN_FORCED_DISCARDS: u8 =
    (prizeline_core::MAX_CARDS / 2) as u8 - (NAVEEN_HAND_SIZE - 1);

/// Hand size Naveen draws up to.
const NAVEEN_HAND_SIZE: u8 = 5;

fn add_weaponized_swords(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let species_any = ["Honedge", "Doublade", "Aegislash"].map(|name| Some(registry_species(name)));
    let filter = predicates
        .card(CardPred {
            species_any,
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks.push(attack(cost_c(2), 0, |b| {
        b.reveal_in_hand(filter, 0, u8::MAX).deal_scaled_damage(
            0,
            60,
            DamageScale::LastCount,
            false,
        );
    })?);
    Ok(draft)
}


#[allow(dead_code)]
const POR_45_MAX_DECK_MILL: u8 = (prizeline_core::MAX_CARDS / 2) as u8;

fn por_46_hawlucha_attacks(
    mut draft: CardDraft,
    predicates: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_bench = predicates
        .slot(SlotPred {
            position: Position::Bench,
            damaged: Some(true),
            ..Default::default()
        })
        .map_err(VerifyError::InvalidPredicate)?;
    draft.attacks.push(attack(cost_f(1), 30, |b| {
        b.if_else(
            Condition::HasBoardMatching {
                seat: RelSeat::Actor,
                filter: damaged_bench,
            },
            |b| {
                b.deal_active_damage(90);
            },
            |b| {
                b.deal_active_damage(30);
            },
        );
    })?);
    Ok(draft)
}

const POR_67_HAND_TRIM_TARGET: u8 = 5;

const _: () = assert!(prizeline_core::MAX_CARDS / 2 <= 63 + POR_67_HAND_TRIM_TARGET as usize);

fn por_75_jacinthe_draft(
    draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let damaged_psychic = slot_pred(
        preds,
        SlotPred {
            element: Some(Element::Psychic),
            damaged: Some(true),
            ..Default::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: damaged_psychic,
        })
        .choose_board_slot(RelSeat::Actor, damaged_psychic)
        .slot_op(SlotTarget::Selected, SlotAction::Heal(150));
    })
}
