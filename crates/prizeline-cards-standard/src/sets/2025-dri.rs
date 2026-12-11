//! `DRI` — Destined Rivals: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, trigger,
};
use crate::traits::{TRAIT_CYNTHIA, TRAIT_ETHAN, TRAIT_MARNIE, TRAIT_TEAM_ROCKET};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, SlotAction, SlotTarget};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "DRI";
    prelude {
        use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};
        use PickDest::ActorDeck;
        use PickZone::Discard;
        use RelSeat::Actor;
        let fire = EnergyCost::single(Fire, 1, 0);
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
    }

    "2" basic("Yanma", Grass, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .verified("One Colorless forces the opposing Active to the Bench with the opponent picking its replacement; Grass plus one more hits for 30.")
    => creature(Element::Lightning, 1)
        .resist(Element::Fighting)
        .attacks(vec![
            attack(EnergyCost::colorless(1), 0, |b| {
                b.switch_active_filtered(RelSeat::Opponent, RelSeat::Opponent, BoardFilter::Any);
            })?,
            plain_attack(EnergyCost::single(Grass, 1, 1), 30)?,
        ]);

    "3" stage1("Yanmega ex", Grass, 280).ex()
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("ex (two Prizes). Once a turn, on moving up from its owner's Bench to Active, it may pull up to three Basic Grass Energy from the deck onto itself before a shuffle. Three Grass plus one more hit for 210 and shift three Energy units onto one Benched ally.")
    => creature(Element::Lightning, 1)
        .resist(Element::Fighting)
        .evolves("Yanma")
        .trigger(trigger(
            TriggerKind::OnMoveBenchToActive,
            true,
            None,
            |b| {
                b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                pick(
                    b,
                    PickZone::Deck,
                    CardFilter::BasicEnergyOfElement(Grass),
                    0,
                    3,
                    PickDest::AttachToHost,
                    true,
                );
                b.shuffle_deck(RelSeat::Actor);
            },
        )?)
        .attacks(vec![attack(EnergyCost::single(Grass, 3, 1), 210, |b| {
            b.deal_active_damage(210)
                .move_host_energy_units_to_chosen_bench(3);
        })?]);

    "7" basic("Cynthia's Roselia", Grass, 70).traits(TRAIT_CYNTHIA).cats(&[ActiveAttackDamage])
        .verified("Cynthia-trait Basic whose only attack is a one-Colorless hit for 20.")
    => creature(Fire, 1).attacks(vec![plain_attack(EnergyCost::colorless(1), 20)?]);

    "8" stage1("Cynthia's Roserade", Grass, 130).traits(TRAIT_CYNTHIA)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Evolves from Cynthia's Roselia. While it is in play and its Ability is active, attacks by the owner's Cynthia-trait creatures, itself included, add 30 against the opposing Active before Weakness and Resistance. Each copy adds its own 30. The attack hits for 80. Equivalent printing: https://limitlesstcg.com/cards/DRI/184."),
        reprints [("DRI", "184")]
    => creature(Fire, 1)
        .evolves("Cynthia's Roselia")
        .passive(PassiveEffect::DamageBoostForTrait {
            trait_mask: TRAIT_CYNTHIA,
            amount: 30,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Grass, 1, 2), 80)?]);

    "10" basic("Shaymin", Grass, 80).cats(&[PreventBenchAttackDamage, ActiveAttackDamage])
        .draft("Prevents opp attack damage to non-Rule-Box bench (does not stop counters)")
    => creature(Fire, 1)
        .passive(PassiveEffect::PreventBenchAttackDamageNonRuleBox)
        .attacks(vec![plain_attack(cost_c(2), 30)?]);

    "11" basic("Dwebble", Grass, 70).cats(&[DeckSearchAndShuffle])
        .verified("Basic Grass 70 HP. One-Colorless attack with no damage: find a card in the deck that evolves from this creature, evolve this creature with it, then shuffle. Weak Fire, retreat 2.")
    => creature(Fire, 2).attacks(vec![attack(cost_c(1), 0, |b| {
        b.search_and_evolve_host_from_deck();
    })?]);

    "12" stage1("Crustle", Grass, 150).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Stage 1 from Dwebble, Grass 150 HP. Passive ability: all damage done to this creature by attacks from opposing ex creatures is prevented. Grass plus two Colorless attack for 120 whose damage ignores every effect on the opponent's Active (Weakness/Resistance still apply). Weak Fire, retreat 3. Reprint https://limitlesstcg.com/cards/DRI/186 shares this text."),
        reprints [("DRI", "186")]
    => creature(Fire, 3)
        .evolves("Dwebble")
        .passive(PassiveEffect::PreventDamageFromOppRuleBox)
        .attacks(vec![attack(EnergyCost::single(Grass, 1, 2), 120, |b| {
            b.deal_active_damage_opts(120, true, true, true);
        })?]);

    "19" basic("Team Rocket's Tarountula", Grass, 50).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Take Down hits the defender for 30 before type modifiers and the attacker for 10 recoil."),
        reprints [("ASC", "18")]
    => creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "20" stage1("Team Rocket's Spidops", Grass, 130).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DiscardRecovery, ActiveAttackDamage])
        .verified("Each copy can recover one Basic Energy onto itself per turn. Rocket Rush counts friendly Team Rocket creatures, including the attacker, at 30 damage apiece."),
        reprints [("ASC", "19"), ("DRI", "187")]
    => CardDraft {
        ability: Some(ability(None, false, |b| {
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            });
            pick(
                b,
                PickZone::Discard,
                CardFilter::BasicEnergy,
                1,
                1,
                PickDest::AttachToHost,
                false,
            );
        })?),
        ..creature(Fire, 2).evolves(TAROUNTULA).attacks(vec![attack(
            EnergyCost::single(Grass, 1, 1),
            0,
            |b| {
                b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, ROCKET), false);
            },
        )?])
    };

    "21" basic("Smoliv", Grass, 60).cats(&[ActiveAttackDamage])
        .verified("One Colorless pays for 10 damage to the defending Active.")
    => creature(Fire, 1).attacks(vec![plain_attack(cost_c(1), 10)?]);

    "22" stage1("Dolliv", Grass, 90).cats(&[ActiveAttackDamage])
        .verified("One Grass removes up to four damage counters from a friendly target. Two Colorless deal 40.")
    => creature(Fire, 1).evolves("Smoliv").attacks(vec![
        attack(grass, 0, |b| {
            b.choose_board_slot(Actor, BoardFilter::Any)
                .slot_op(SlotTarget::Selected, SlotAction::Heal(40));
        })?,
        plain_attack(cost_c(2), 40)?,
    ]);

    "23" stage2("Arboliva ex", Grass, 310).ex().cats(&[BenchSnipeDamage, ActiveAttackDamage])
        .verified("One Grass allocates six shares of 20 damage across enemy targets, combining repeated choices and ignoring type modifiers. Three Colorless deal 160 and clear the attacker's conditions."),
        reprints [("DRI", "207")]
    => creature(Fire, 2).evolves("Dolliv").attacks(vec![
        attack(grass, 0, |b| {
            b.allocate_opp_damage(20, 6);
        })?,
        attack(cost_c(3), 160, |b| {
            b.deal_active_damage(160).clear_host_conditions();
        })?,
    ]);

    "32" basic("Ethan's Cyndaquil", Fire, 70).traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Ethan-trait Basic. Its single attack hits the defending Active for 30, then the attacker puts one of its own attached Energy cards in the discard pile.")
    => creature(Water, 1).attacks(vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
        b.deal_active_damage(30)
            .move_host_energy(1, 1, CardFilter::AnyEnergy, false, false);
    })?]);

    "33" stage1("Ethan's Quilava", Fire, 100).traits(TRAIT_ETHAN)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can fetch one Ethan's Adventure per turn. Show the selected card, move it to hand, and shuffle. Its attack hits for 40.")
    => creature(Water, 1)
        .evolves("Ethan's Cyndaquil")
        .ability(search_ability(adventure_filter())?)
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 0), 40)?]);

    "34" stage2("Ethan's Typhlosion", Fire, 170).traits(TRAIT_ETHAN).cats(&[ActiveAttackDamage])
        .verified("The cheaper attack starts at 40 and adds 60 per discarded copy of Ethan's Adventure on the attacker's side. The other attack hits for 160.")
    => creature(Water, 2).evolves("Ethan's Quilava").attacks(vec![
        attack(EnergyCost::single(Fire, 1, 0), 40, |b| {
            b.deal_scaled_damage(
                40,
                60,
                DamageScale::ZoneCount(Actor, PickZone::Discard, adventure_filter()),
                false,
            );
        })?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 160)?,
    ]);

    "39" basic("Ethan's Ho-Oh ex", Fire, 230).ex().traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, ContinuousStatModifier])
        .verified_src("https://limitlesstcg.com/cards/DRI/39; official-rulebook-2026-02", "Basic Fire ex 230 HP (2 prizes, Ethan's trait); per-copy once-per-turn ability attaches 1-2 Basic Fire Energy from hand to 1 Benched Ethan's creature; [R][R][R][R] 160 + heal 50 from each friendly creature; weak Water, retreat 2"),
        reprints [("ASC", "26"), ("DRI", "209"), ("DRI", "230"), ("DRI", "239")]
    => creature(Water, 2)
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HasBoardMatching {
                    seat: Actor,
                    filter: BoardFilter::BenchWithTrait(TRAIT_ETHAN),
                },
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: CardFilter::BasicEnergyOfElement(Fire),
                    min: 1,
                },
            ])
            .choose_board_slot(Actor, BoardFilter::BenchWithTrait(TRAIT_ETHAN));
            pick(
                b,
                PickZone::Hand,
                CardFilter::BasicEnergyOfElement(Fire),
                1,
                2,
                PickDest::AttachToSelectedSlot,
                true,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 4, 0), 160, |b| {
            b.deal_active_damage(160).heal_board(Actor, 50);
        })?]);

    "40" basic("Torchic", Fire, 70).cats(&[DrawCards, ActiveAttackDamage])
        .draft("Choose between drawing one and dealing ten.")
    => creature(Water, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(fire, 10)?,
    ]);

    "41" stage1("Combusken", Fire, 100).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Second attack sums two independent flips before weakness and resistance.")
    => creature(Water, 2).evolves("Torchic").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(fire_colorless, 0, |b| {
            b.coin_flip(
                |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(80);
                        },
                        |b| {
                            b.deal_active_damage(40);
                        },
                    );
                },
                |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(40);
                    });
                },
            );
        })?,
    ]);

    "51" basic("Team Rocket's Articuno", Water, 120).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("While in play and its Ability is live, non-damage effects of opposing attacks cannot touch its owner's Basic Team Rocket creatures. Dark Frost hits for 60, doubled to 120 when any Team Rocket Energy card is attached to it.")
    => CardDraft {
        passive: PassiveEffect::PreventOppAttackEffectsForBoardFilter {
            filter: BoardFilter::BasicWithTrait(TRAIT_TEAM_ROCKET),
        },
        ..creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Water, 1, 2),
            60,
            |b| {
                b.if_else(
                    Condition::HostAttachedEnergyCardsAtLeast {
                        filter: CardFilter::HasTrait(TRAIT_TEAM_ROCKET),
                        min: 1,
                    },
                    |b| {
                        b.deal_active_damage(120);
                    },
                    |b| {
                        b.deal_active_damage(60);
                    },
                );
            },
        )?])
    };

    "71" basic("Ethan's Pichu", Lightning, 30).traits(TRAIT_ETHAN)
        .cats(&[ActiveAttackDamage, DrawCards])
        .verified("Ethan-trait Basic with zero Retreat. Its attack costs no Energy, hits for 30, then draws one card.")
    => creature(Fighting, 0).attacks(vec![attack(EnergyCost::FREE, 30, |b| {
        b.deal_active_damage(30).draw(Actor, 1);
    })?]);

    "78" basic("Zeraora", Lightning, 100)
        .cats(&[ActiveAttackDamage, EnergyRemoval, BenchSnipeDamage])
        .verified("Basic Lightning, 100 HP, weak Fighting, retreat 1. [C] deals 20. [L][L][L] discards every Energy attached to the attacker, then deals 210 to one chosen opposing Benched ex (no Weakness/Resistance on the Bench; Bench protection still applies). Every rule-box creature in the registered pool is an ex. No other English printing.")
    => creature(Fighting, 1).attacks(vec![
        plain_attack(cost_c(1), 20)?,
        attack(EnergyCost::single(Lightning, 3, 0), 0, |b| {
            b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bench_snipe_filtered(210, BoardFilter::BenchAndRuleBox, false, 1);
        })?,
    ]);

    "81" basic("Team Rocket's Mewtwo ex", Psychic, 280).ex().traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier, EnergyRemoval, ActiveAttackDamage])
        .verified("Two-Prize Rule Box creature. Its Ability bars it from attacking until its owner has at least four Team Rocket creatures in play (itself included). Erasure Ball: optionally throw away as many as two Energy cards from friendly Benched creatures, then hit for 160 plus 60 per card thrown away."),
        reprints [("ASC", "79"), ("ASC", "281"), ("DRI", "213"), ("DRI", "231"), ("DRI", "240"), ("SVP", "205"), ("SVP", "216")]
    => CardDraft {
        passive: PassiveEffect::RequireBoardCountToAttack {
            filter: ROCKET,
            min: MEWTWO_MIN_ROCKETS,
        },
        ..creature(Darkness, 3).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Psychic, 2, 1),
            160,
            |b| {
                b.discard_own_board_energy_filtered(
                    CardFilter::AnyEnergy,
                    BoardFilter::BenchOnly,
                    0,
                    2,
                )
                .deal_scaled_damage(160, 60, DamageScale::LastCount, false);
            },
        )?])
    };

    "82" basic("Team Rocket's Wobbuffet", Psychic, 110).traits(TRAIT_TEAM_ROCKET)
        .cats(&[MoveDamageCounters, ActiveAttackDamage])
        .verified("Basic Psychic Team Rocket's creature, 110 HP, weak Darkness, resists Fighting, retreat 2. Psychic plus Colorless moves every damage counter from one chosen friendly Benched Team Rocket's creature to the opposing Active (moving counters is not damage; counter-movement locks and the defender's attack-effect shields stop it). Psychic plus two Colorless deal 70. Equivalent printing: https://limitlesstcg.com/cards/SVP/203."),
        reprints [("SVP", "203")]
    => creature(Darkness, 2).resist(Fighting).attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
            let rockets = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
            b.when(Condition::HasBoardMatching { seat: Actor, filter: rockets }, |b| {
                b.choose_board_slot(Actor, rockets)
                    .slot_op(SlotTarget::Selected, SlotAction::MoveAllCountersToOppActive);
            });
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 70)?,
    ]);

    "85" basic("Team Rocket's Chingling", Psychic, 30).traits(TRAIT_TEAM_ROCKET)
        .cats(&[OpponentHandRevealDiscard])
        .verified("Basic Team Rocket Psychic 30 HP. Zero-cost attack: one uniformly random card from the opponent's hand goes to their discard pile. Weak Darkness, resists Fighting, free retreat.")
    => creature(Darkness, 0)
        .resist(Fighting)
        .attacks(vec![attack(EnergyCost::FREE, 0, |b| {
            b.discard_random_hand(Opponent, 1);
        })?]);

    "87" basic("Team Rocket's Mimikyu", Psychic, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("Gemstone Mimicry runs one chosen attack of the opposing Active as its own, without paying that attack's cost, only when that Active is a Tera creature; otherwise it does nothing."),
        reprints [("ASC", "97"), ("ASC", "238")]
    => creature(Darkness, 0).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Psychic, 1, 1),
        0,
        |b| {
            b.copy_opp_active_attack_if_tera();
        },
    )?]);

    "102" basic("Cynthia's Gible", Fighting, 70).traits(TRAIT_CYNTHIA).cats(&[ActiveAttackDamage])
        .verified("Its 20-damage attack keeps the Weakness multiplier and bypasses Resistance.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Fighting, 1, 0), 20, |b| {
        b.deal_active_damage_opts(20, true, false, false);
    })?]);

    "103" stage1("Cynthia's Gabite", Fighting, 100).traits(TRAIT_CYNTHIA)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Each copy can fetch one Cynthia-trait creature per turn. Show the selection, move it to hand, and shuffle. Its attack hits for 40.")
    => creature(Grass, 1)
        .evolves("Cynthia's Gible")
        .ability(search_ability(CardFilter::CreatureWithTrait(
            TRAIT_CYNTHIA,
        ))?)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 40)?]);

    "104" stage2("Cynthia's Garchomp ex", Fighting, 330).ex().traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage, DrawCards, EnergyRemoval])
        .verified("After the 100-damage hit, the attacker can refill its hand to six. The 260-damage hit sends every Energy on the attacker to discard.")
    => creature(Grass, 0).evolves("Cynthia's Gabite").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 100, |b| {
            b.deal_active_damage(100);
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
        attack(EnergyCost::single(Fighting, 2, 0), 260, |b| {
            b.deal_active_damage(260).move_host_energy(
                0,
                u8::MAX,
                CardFilter::AnyEnergy,
                false,
                false,
            );
        })?,
    ]);

    "127" basic("Team Rocket's Murkrow", Darkness, 80).traits(TRAIT_TEAM_ROCKET)
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage, PlayRestrictionLock])
        .verified("Deceit fetches one Supporter from the deck, shown to both players, and randomizes the deck. Torment hits for 30 and picks one attack of the opposing Active; that creature cannot use it during the opponent's next turn."),
        reprints [("ASC", "126"), ("DRI", "200")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![
        attack(EnergyCost::colorless(1), 0, |b| {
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
        attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
            b.deal_active_damage(30).lock_chosen_opp_attack_slot();
        })?,
    ]);

    "129" basic("Cynthia's Spiritomb", Darkness, 70).traits(TRAIT_CYNTHIA)
        .cats(&[ActiveAttackDamage])
        .verified("Each counter on a friendly Benched Cynthia-trait creature contributes 10 damage. Skip Weakness and apply Resistance normally.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::colorless(1), 0, |b| {
        b.deal_scaled_damage_opts(
            0,
            10,
            DamageScale::BoardDamageCounters(Actor, BoardFilter::BenchWithTrait(TRAIT_CYNTHIA)),
            false,
            true,
            false,
        );
    })?]);

    "134" basic("Marnie's Impidimp", Darkness, 70).traits(TRAIT_MARNIE)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, retreat 1. A one-Colorless attack draws one card with no damage; a one-Darkness attack deals 10.")
    => creature(Grass, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
    ]);

    "135" stage1("Marnie's Morgrem", Darkness, 100).traits(TRAIT_MARNIE).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from the Marnie-trait Impidimp, Darkness with the Marnie trait, 100 HP, Grass Weakness, retreat 1. Its two-Darkness attack deals a flat 60.")
    => creature(Grass, 1)
        .evolves("Marnie's Impidimp")
        .attacks(vec![plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?]);

    "136" stage2("Marnie's Grimmsnarl ex", Darkness, 320).ex().traits(TRAIT_MARNIE)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage, BenchSnipeDamage])
        .verified("Stage 2 ex from Marnie's Morgrem, Darkness 320 HP (2 prizes), Marnie trait. Optional trigger when evolved from hand on its owner's turn: pull up to 5 basic Darkness Energy from the deck, attach them among own Marnie-trait creatures in any split, then shuffle. Two-Darkness attack for 180 that also hits one opposing Benched creature for 30 (no Weakness/Resistance on the Bench). Weak Grass, retreat 2. Reprint https://limitlesstcg.com/cards/ASC/287 shares this text."),
        reprints [("ASC", "287")]
    => creature(Grass, 2)
        .evolves("Marnie's Morgrem")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Darkness),
                0,
                5,
                PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_MARNIE)),
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Darkness, 2, 0),
            180,
            |b| {
                b.deal_active_damage(180).bench_snipe_filtered(
                    30,
                    BoardFilter::BenchOnly,
                    false,
                    1,
                );
            },
        )?]);

    "153" basic("Team Rocket's Porygon", Colorless, 60).traits(TRAIT_TEAM_ROCKET)
        .cats(&[OpponentHandRevealDiscard])
        .verified("One unit pays for an attack with no damage. The attacker discards one hand card if possible. Only after that discard does the defender's controller choose a discard from their own hand.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(1), 0, |b| {
        b.discard_hand_exactly(Actor, 1)
            .when(Condition::LastCountPositive, |b| {
                b.discard_hand_exactly(Opponent, 1);
            });
    })?]);

    "154" stage1("Team Rocket's Porygon2", Colorless, 90).traits(TRAIT_TEAM_ROCKET)
        .cats(&[ActiveAttackDamage])
        .verified("For three units, count the attacking player's discarded Team Rocket Supporters, including duplicates. Each contributes 20 damage.")
    => creature(Fighting, 1)
        .evolves("Team Rocket's Porygon")
        .attacks(vec![attack(cost_c(3), 0, |b| {
            b.deal_scaled_damage(
                0,
                20,
                DamageScale::ZoneCount(
                    Actor,
                    PickZone::Discard,
                    CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                ),
                false,
            );
        })?]);

    "162" tool("Cynthia's Power Weight").cats(&[ContinuousStatModifier])
        .verified("This Tool raises its holder's maximum HP by 70 while the holder has the Cynthia trait.")
    => passive(PassiveEffect::MaxHpBonusIfTrait {
        trait_mask: TRAIT_CYNTHIA,
        amount: 70,
    });

    "164" item("Energy Recycler").cats(&[DiscardRecovery])
        .draft_src("https://limitlesstcg.com/cards/DRI/164", "Return one through five basic Energy from the public discard to the deck, then randomize it."),
        reprints [("POR", "108")]
    => trainer(|b| {
        b.precondition(discarded(CardFilter::BasicEnergy, 1));
        pick(b, Discard, CardFilter::BasicEnergy, 1, 5, ActorDeck, false);
        b.shuffle_deck(Actor);
    })?;

    "165" supporter("Ethan's Adventure").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/DRI/165; official-rulebook-2026-02", "Supporter: search deck for up to 3 in any combination of Ethan's creatures and Basic Fire Energy, reveal to hand, then shuffle"),
        reprints [("DRI", "221"), ("DRI", "236")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::CreatureWithTraitOrBasicEnergyOfElement(TRAIT_ETHAN, Fire),
            0,
            3,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    // 1..=5 per the 2026-01 erratum: the player may stop after any pick
    // from 1 up to min(5, matching cards in discard).
    "168" item("Sacred Ash").cats(&[DiscardRecovery])
        .draft_src("limitless:DRI/168; official-errata-2026-01", "Shuffle 1 to 5 Pokemon of the player's choice from discard pile into deck (2026-01 erratum)")
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: CardFilter::AnyCreature,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            CardFilter::AnyCreature,
            1,
            5,
            PickDest::ActorDeck,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "169" stadium("Spikemuth Gym").cats(&[DeckSearchAndShuffle])
        .verified("Stadium usable by whichever player is taking the turn, once in each of their turns: find up to one Marnie-trait Pokémon in the deck, show it, take it into hand, and randomize the deck.")
    => stadium_draft(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::HasTrait(TRAIT_MARNIE),
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "170" supporter("Team Rocket's Archer").traits(TRAIT_TEAM_ROCKET).cats(&[HandShuffleDraw])
        .verified("Only playable right after the opponent's turn in which a friendly Team Rocket creature was Knocked Out. Both hands go back into their decks and are randomized; the user then draws five and the opponent three."),
        reprints [("ASC", "201"), ("DRI", "223")]
    => trainer(|b| {
        b.precondition(Condition::OppKoLastTurnWithTrait(TRAIT_TEAM_ROCKET))
            .any_preconditions([
                Condition::HandNonEmpty(Actor),
                Condition::DeckNonEmpty(Actor),
                Condition::HandNonEmpty(Opponent),
                Condition::DeckNonEmpty(Opponent),
            ])
            .shuffle_hand_into_deck(Actor)
            .shuffle_hand_into_deck(Opponent)
            .draw(Actor, 5)
            .draw(Opponent, 3);
    })?;

    // Playable only when it draws: deck non-empty and the applicable target exceeds
    // the hand (the base target implies the larger one).
    "171" supporter("Team Rocket's Ariana").traits(TRAIT_TEAM_ROCKET).cats(&[DrawCards])
        .verified("Refills the hand to five cards, or to eight when every friendly creature in play is a Team Rocket creature. Unplayable with an empty deck or when it would draw nothing."),
        reprints [("ASC", "202"), ("DRI", "224"), ("DRI", "237")]
    => trainer(|b| {
        let all_rocket = Condition::AllOwnBoardMatch(ROCKET);
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HandSizeBelow(ARIANA_FULL),
        ])
        .any_preconditions([Condition::HandSizeBelow(ARIANA_BASE), all_rocket])
        .if_else(
            all_rocket,
            |b| {
                b.draw_until_hand_size(ARIANA_FULL);
            },
            |b| {
                b.draw_until_hand_size(ARIANA_BASE);
            },
        );
    })?;

    "173" stadium("Team Rocket's Factory").traits(TRAIT_TEAM_ROCKET).cats(&[DrawCards])
        .verified("Stadium usable once in each player's own turn, by whichever player's turn it is, only after that player has played a Team Rocket's Supporter from hand this turn: they may draw two cards."),
        reprints [("ASC", "203")]
    => stadium_draft(|b| {
        b.preconditions([
            Condition::SupporterPlayedThisTurn {
                trait_mask: TRAIT_TEAM_ROCKET,
            },
            Condition::DeckNonEmpty(Actor),
        ])
        .draw(Actor, 2);
    })?;

    // Own-seat switches are never effect-shielded, so the preconditions guarantee the
    // first swap; the opposing switch is skipped only when that Bench is empty.
    "174" supporter("Team Rocket's Giovanni").traits(TRAIT_TEAM_ROCKET).cats(&[SwitchActive])
        .verified("Needs a Team Rocket Active and a Team Rocket on the Bench; the user swaps them, then picks which opposing Benched creature becomes the opposing Active (skipped if that Bench is empty)."),
        reprints [("ASC", "204"), ("DRI", "225"), ("DRI", "238")]
    => trainer(|b| {
        let rocket_bench = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
        b.preconditions([
            Condition::OwnActiveMatches(ROCKET),
            Condition::HasBoardMatching {
                seat: Actor,
                filter: rocket_bench,
            },
        ])
        .switch_active_filtered(Actor, Actor, rocket_bench)
        .switch_active(Opponent);
    })?;

    "176" supporter("Team Rocket's Petrel").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Supporter fetching one Trainer of any kind from the deck, shown to the opponent, then the deck is randomized."),
        reprints [("ASC", "207"), ("DRI", "226")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::AnyTrainer,
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "177" supporter("Team Rocket's Proton").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Exempt from the first-player opening-turn Supporter ban. Fetch as many as three Basic Team Rocket creatures from the deck, shown to both players, then randomize the deck."),
        reprints [("ASC", "208"), ("DRI", "227")]
    => CardDraft {
        allow_turn_one_first_supporter: true,
        ..trainer(|b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicCreatureWithTrait(TRAIT_TEAM_ROCKET),
                0,
                3,
                PickDest::ActorHand,
                true,
            );
            b.shuffle_deck(Actor);
        })?
    };

    "178" item("Team Rocket's Transceiver").traits(TRAIT_TEAM_ROCKET).cats(&[DeckSearchAndShuffle])
        .verified("Search the deck for up to one Team Rocket Supporter, reveal it to hand, then shuffle.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
            0,
            1,
            PickDest::ActorHand,
            true,
        );
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.shuffle_deck(Actor);
        });
    })?;

    "180" stadium("Team Rocket's Watchtower").traits(TRAIT_TEAM_ROCKET).cats(&[PlayRestrictionLock])
        .draft("Suppress abilities of in-play Colorless creatures on either side."),
        reprints [("ASC", "210")]
    => passive(PassiveEffect::LockAbilitiesByFilter {
        filter: BoardFilter::HasElement(Colorless),
    });

    "182" special_energy("Team Rocket's Energy").traits(TRAIT_TEAM_ROCKET)
        .cats(&[ContinuousStatModifier])
        .verified("Only a Rocket host can keep this attachment. Its two units can pay Psychic, Darkness, or a mix of both.")
    => energy(EnergyProvision::TraitRestrictedDual {
        trait_mask: TRAIT_TEAM_ROCKET,
        elem_a: Psychic,
        elem_b: Darkness,
    });
}


/// Ariana's default and all-Team-Rocket hand-size targets.
const ARIANA_BASE: u8 = 5;

const ARIANA_FULL: u8 = 8;

/// Team Rocket's creatures needed in play before Mewtwo ex may attack.
const MEWTWO_MIN_ROCKETS: u8 = 4;

const ROCKET: BoardFilter = BoardFilter::HasTrait(TRAIT_TEAM_ROCKET);

pub(super) const TAROUNTULA: &str = "Team Rocket's Tarountula";

fn adventure_filter() -> CardFilter {
    CardFilter::HasSpecies(registry_species("Ethan's Adventure"))
}

fn search_ability(filter: CardFilter) -> Result<AbilityDraft, BuildError> {
    ability(None, false, |b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
        b.shuffle_deck(Actor);
    })
}

