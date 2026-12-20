//! `MEG` — Mega Evolution: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use crate::traits::TRAIT_MEGA;
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotTarget};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_BURNED, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "MEG";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickDest::ActorHand;
        use PickZone::{Deck, Hand};
        use RelSeat::{Actor, Opponent};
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

    "14" stage1("Nuzleaf", Grass, 100).cats(&[ActiveAttackDamage])
        .verified("Evolves from Seedot. Its two attacks deal 30 for one Grass and 50 for a Grass plus one other Energy.")
    => creature(Fire, 2).evolves("Seedot").attacks(vec![
        plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
        plain_attack(EnergyCost::single(Grass, 1, 1), 50)?,
    ]);

    "22" stage1("Mega Camerupt ex", Fire, 340).mega_ex().cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("Mega Evolution ex Stage 1 from Numel (3 Prizes), 340 HP, weak Water, retreat 4. One Fire deals 80, or 240 while the opposing Active is Burned. Fire plus three Colorless deal 280 and discard 2 Energy from the attacker. Equivalent printing: https://limitlesstcg.com/cards/MEG/156."),
        reprints [("MEG", "156")]
    => CardDraft {
        with_predicates: Some(mega_camerupt_attacks),
        ..creature(Water, 4).evolves("Numel")
    };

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
        .verified("Beat hits for 10 with one Water. Icy Snow hits for 30 with two Water.")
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
        .draft("On-evolve-from-hand draw 3 (triggers on Rare Candy) + 2 counters/hand card")
    => creature(Darkness, 1)
        .resist(Fighting)
        .evolves("Kadabra")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.draw(Actor, 3);
        })?)
        .attacks(vec![attack(cost_p(), 0, |b| {
            b.place_active_counters_per_hand(2);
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

    "86" basic("Mega Absol ex", Darkness, 280).mega_ex()
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("Six counters on the defender allow the first attack to score an effect KO. The second hits for 200 and lets the attacker inspect the opposing hand and select one card to discard.")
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
        reprints [("ASC", "192")]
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
        reprints [("PAF", "89"), ("SVI", "191")]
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
