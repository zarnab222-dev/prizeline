//! `SSP` — Surging Sparks: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack, trigger};
use crate::traits::TRAIT_TERA;
use crate::{
    PrintingId, resolve_printing,
};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotTarget, TopDeckRest};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_CONFUSED, CardDefId, CardFilter, Condition, Element, EnergyCost,
    PassiveEffect, PickDest, PickZone, RelSeat, Stage, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "SSP";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickDest::{ActorBench, ActorDiscard, ActorHand};
        use PickZone::{Deck, Discard};
        use RelSeat::Actor;
        let fire = EnergyCost::single(Element::Fire, 1, 0);
    }

    "13" basic("Rellor", Grass, 40).cats(&[DrawCards, ActiveAttackDamage])
        .verified("A different card from the TEF 23 Rellor. Basic Grass, 40 HP, weak Fire, retreat 1. One Colorless draws one card. One Grass deals 10. Equivalent printing: https://limitlesstcg.com/cards/DRI/24."),
        reprints [("DRI", "24")]
    => creature(Fire, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.draw(Actor, 1);
        })?,
        plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
    ]);

    "21" basic("Victini", Fire, 70).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Each copy adds 10 before type modifiers when a friendly Fire Evolution hits the defending Active. Its own attack hits for 30.")
    => creature(Water, 1)
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::EvolutionOfElement(Fire),
            amount: 10,
            non_stacking: false,
            both_players: false,
        })
        .attacks(vec![plain_attack(EnergyCost::single(Fire, 1, 1), 30)?]);

    "32" basic("Charcadet", Fire, 70).cats(&[ActiveAttackDamage])
        .verified("Will-O-Wisp hits for 20 with one Fire.")
    => creature(Element::Water, 1).attacks(vec![plain_attack(fire, 20)?]);

    "36" stage1("Ceruledge ex", Fire, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, ActiveAttackDamage, EnergyRemoval])
        .verified("Tera ex (two Prizes), shielded from all attack damage on the Bench. One Fire scores 30 plus 20 per Energy card in its owner's discard; Fire, Psychic and Metal score 280 and then strip every Energy off the attacker.")
    => creature(Element::Water, 2)
        .evolves("Charcadet")
        .attacks(vec![
            attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                b.deal_scaled_damage(
                    30,
                    20,
                    DamageScale::ZoneCount(
                        RelSeat::Actor,
                        PickZone::Discard,
                        CardFilter::AnyEnergy,
                    ),
                    false,
                );
            })?,
            attack(
                EnergyCost::triple(Fire, 1, Psychic, 1, Metal, 1, 0),
                280,
                |b| {
                    b.deal_active_damage(280).move_host_energy(
                        0,
                        ANY_AMOUNT,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                },
            )?,
        ]);

    "56" basic("Chien-Pao", Water, 120)
        .cats(&[ReactiveTrigger, ActiveAttackDamage, SelfBounceOrShuffle])
        .verified("Basic Water, 120 HP, weak Metal, retreat 1. Optional on-bench-from-hand trigger discards whichever Stadium is in play (offered only while one is). [W][W][C] deals 120, then returns one Energy card attached to the attacker to its owner's hand. Alias SVP/152 checked identical."),
        reprints [("SVP", "152")]
    => creature(Metal, 1)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::StadiumInPlay).discard_stadium();
        })?)
        .attacks(vec![attack(EnergyCost::single(Water, 2, 1), 120, |b| {
            b.deal_active_damage(120)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
        })?]);

    "75" basic("Smoochum", Psychic, 30).cats(&[DeckSearchAndShuffle])
        .verified("Delightful Kiss requires no Energy. Select zero, one or two basic Psychic Energy from the deck for a single friendly benched recipient, then shuffle.")
    => creature(Darkness, 0)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(0), 0, |b| {
            b.attach_all_to_one_chosen_slot(
                CardFilter::BasicEnergyOfElement(Psychic),
                2,
                BoardFilter::BenchOnly,
            );
        })?]);

    "76" basic("Latias ex", Psychic, 210).ex()
        .cats(&[ContinuousStatModifier, ActiveAttackDamage, PlayRestrictionLock])
        .draft("Owner's Basic Pokemon retreat for free; 200 damage then this Pokemon cannot attack on its owner's next turn"),
        reprints [("SSP", "220"), ("SSP", "239")]
    => CardDraft {
        // Lasting effects expire at the start of turn `now + turns_ahead`, so 3
        // spans the owner's next turn and is gone by the one after it.
        attacks: vec![attack(EnergyCost::single(Psychic, 2, 1), 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?],
        ..creature(Darkness, 2)
            .resist(Fighting)
            .passive(PassiveEffect::ZeroRetreatForBoardFilter {
                filter: BoardFilter::Basic,
                both_players: false,
            })
    };

    "86" stage1("Sylveon ex", Psychic, 270).ex().tera()
        .cats(&[PreventBenchAttackDamage, PlayRestrictionLock, ActiveAttackDamage])
        .verified("Stage 1 Psychic Tera ex from Eevee, 270 HP, Metal weakness, retreat 2. Psychic plus two Colorless deal 160 and the Defending creature's attacks deal 100 less, before Weakness and Resistance, next turn. Water, Lightning and Psychic shuffle two chosen opposing Benched creatures with their attachments into that deck, unless a friendly creature used this attack during the previous own turn."),
        reprints [("PRE", "41"), ("PRE", "156")]
    => creature(Metal, 2).evolves("Eevee").attacks(vec![
        attack(EnergyCost::single(Psychic, 1, 2), 160, |b| {
            b.deal_active_damage(160).apply_host_lock(
                HostLockKind::OppOutgoingDamagePenalty(100),
                DURING_OPP_NEXT_TURN,
            );
        })?,
        attack(
            EnergyCost::triple(Water, 1, Lightning, 1, Psychic, 1, 0),
            0,
            |b| {
                b.precondition(Condition::AttackUnusedLastOwnTurn {
                    def: def_of("SSP", "86"),
                    slot: 1,
                })
                .bounce_slots(Opponent, BoardFilter::BenchOnly, 2, false, true);
            },
        )?,
    ]);

    "87" basic("Dedenne", Psychic, 70).cats(&[DiscardRecovery, ActiveAttackDamage])
        .draft("Attack recovering 1 Trainer from discard to hand + vanilla attack")
    => creature(Metal, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(
                Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Discard,
                    filter: CardFilter::AnyTrainer,
                    min: 1,
                },
                |b| {
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyTrainer,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                },
            );
        })?,
        plain_attack(cost_p(), 30)?,
    ]);

    "100" stage2("Annihilape", Fighting, 140).cats(&[ActiveAttackDamage, ApplySpecialCondition])
        .verified("A different card from the PBL 41 Annihilape. Stage 2 Fighting from Primeape, 140 HP, weak Psychic, retreat 2. One Fighting deals 130, then the attacker is Confused. Fighting plus Colorless knocks out both Active creatures; an opposing Active shielded from attack effects survives while the attacker is still knocked out.")
    => creature(Psychic, 2).evolves("Primeape").attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 130, |b| {
            b.deal_active_damage(130).apply_condition(Actor, COND_CONFUSED);
        })?,
        attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
            b.ko_opp_active().self_ko_host();
        })?,
    ]);

    "111" basic("Passimian", Fighting, 110).cats(&[ActiveAttackDamage])
        .verified_src("limitless:SSP/111; official-rulebook-2026-02", "Basic Fighting, 110 HP, weak Psychic, retreat 1; [F][C] does 20 damage per Basic creature its owner has in play")
    => creature(Psychic, 1).attacks(vec![attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
        b.deal_scaled_damage(
            0,
            20,
            DamageScale::BoardCount(Actor, BoardFilter::Basic),
            false,
        );
    })?]);

    "117" basic("Deino", Darkness, 70).cats(&[ActiveAttackDamage])
        .verified("Stomp Off mills one opposing card. Bite hits for 20.")
    => creature(Grass, 1).attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.discard_top_deck(Opponent, 1);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
    ]);

    "118" stage1("Zweilous", Darkness, 100).cats(&[ActiveAttackDamage])
        .verified("Stomp Off mills two opposing cards. Darkness Fang hits for 60.")
    => creature(Grass, 2).evolves("Deino").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
            b.discard_top_deck(Opponent, 2);
        })?,
        plain_attack(EnergyCost::single(Darkness, 1, 2), 60)?,
    ]);

    "119" stage2("Hydreigon ex", Darkness, 330).ex().tera()
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, PreventBenchAttackDamage])
        .verified("The 200 hit mills three opposing cards. The other attack assigns 130 to the defender and 130 apiece to two distinct opposing Bench members, or as many as are present. Tera protects this creature from attack damage while Benched.")
    => creature(Grass, 3).evolves("Zweilous").attacks(vec![
        attack(EnergyCost::single(Darkness, 1, 1), 200, |b| {
            b.deal_active_damage(200).discard_top_deck(Opponent, 3);
        })?,
        attack(
            EnergyCost::triple(Psychic, 1, Darkness, 1, Metal, 1, 1),
            130,
            |b| {
                b.deal_active_damage(130).bench_snipe_filtered(
                    130,
                    BoardFilter::BenchOnly,
                    false,
                    2,
                );
            },
        )?,
    ]);

    "130" stage1("Archaludon ex", Metal, 300).ex()
        .cats(&[ReactiveTrigger, DiscardRecovery, ActiveAttackDamage, ContinuousStatModifier])
        .verified("Evolution from hand permits attaching zero to two discarded basic Metal Energy, with a friendly Metal recipient chosen for each. Three Metal units pay for 220 and suppress the attacker's Weakness through the opponent's next turn."),
        reprints [("SSP", "224"), ("SSP", "241")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Duraludon")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            let metal = CardFilter::BasicEnergyOfElement(Metal);
            b.precondition(Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: metal,
                min: 1,
            });
            pick(
                b,
                PickZone::Discard,
                metal,
                0,
                2,
                PickDest::AttachToMatchingActorSlots(BoardFilter::HasElement(Metal)),
                true,
            );
        })?)
        .attacks(vec![attack(EnergyCost::single(Metal, 3, 0), 220, |b| {
            b.deal_active_damage(220)
                .apply_host_lock(HostLockKind::NoWeakness, 2);
        })?]);

    "143" basic("Eevee", Colorless, 50).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Colorless, 50 HP, Fighting weakness, retreat 1. While Active it may evolve on its owner's first turn or the turn it came into play. Two Colorless deal 30 and 10 to itself."),
        reprints [("PRE", "74"), ("SVP", "173")]
    => CardDraft {
        weakness: Some(Fighting),
        retreat: 1,
        attacks: vec![attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).self_attack_damage(10);
        })?],
        ..CardDraft::default()
    }
    .gated_passive(None, PassiveEffect::EvolveIgnoringTimingWhileActive);

    "145" basic("Slakoth", Colorless, 60).cats(&[PlayRestrictionLock])
        .verified("Take It Easy removes up to six damage counters from its user and prevents that user from retreating on its next turn. SSP 212 is the alternate art."),
        reprints [("SSP", "212")]
    => creature(Fighting, 2).attacks(vec![attack(cost_c(1), 0, |b| {
        b.heal_active(60)
            .apply_slot_lock(SlotTarget::Host, HostLockKind::CantRetreatOppActive, 3);
    })?]);

    "146" stage1("Vigoroth", Colorless, 90).cats(&[ActiveAttackDamage])
        .verified("Slakoth evolves into this Stage 1. Slashing Claw hits the opposing Active for 50 at a cost of two Colorless.")
    => creature(Fighting, 2)
        .evolves("Slakoth")
        .attacks(vec![plain_attack(cost_c(2), 50)?]);

    "147" stage2("Slaking ex", Colorless, 340).ex()
        .cats(&[PlayRestrictionLock, ActiveAttackDamage, EnergyRemoval])
        .verified("Born to Slack restricts attacks to opponents with an ex or V on the field. Great Swing hits for 280, then the attacker discards one of its Energy. SSP 227 has the same mechanics."),
        reprints [("SSP", "227")]
    => CardDraft {
        // The Standard pool's rule-box creatures are exactly its ex creatures.
        passive: PassiveEffect::RequireRelativeBoardCountToAttack {
            seat: RelSeat::Opponent,
            filter: BoardFilter::RuleBox,
            min: 1,
        },
        ..creature(Fighting, 4)
            .evolves("Vigoroth")
            .attacks(vec![attack(cost_c(2), 280, |b| {
                b.deal_active_damage(280).discard_host_energy_by_units(1);
            })?])
    };

    "151" basic("Bouffalant", Colorless, 130).cats(&[ActiveAttackDamage, ReactiveTrigger, EnergyRemoval])
        .verified("A different card from the SCR 119 Bouffalant. Basic Colorless, 130 HP, weak Fighting, retreat 2. Two Colorless deal 40; during the opponent's next turn, each time attack damage from an opposing creature hits this creature (even if it is Knocked Out) put 6 damage counters on the attacking creature. The effect ends if this creature leaves the Active Spot or evolves. Four Colorless deal 150 and discard 2 Energy from the attacker.")
    => creature(Fighting, 2).attacks(vec![
        attack(cost_c(2), 40, |b| {
            b.deal_active_damage(40)
                .apply_host_lock(HostLockKind::RetaliateCounters(6), DURING_OPP_NEXT_TURN);
        })?,
        attack(cost_c(4), 150, |b| {
            b.deal_active_damage(150).discard_host_energy_by_units(2);
        })?,
    ]);

    "162" tool("Amulet of Hope").ace_spec().cats(&[ReactiveTrigger, DeckSearchAndShuffle])
        .verified("ACE SPEC Tool. When the holder is Knocked Out by damage from an opposing attack, its owner takes up to three cards of their choice from the deck into hand, then randomizes the deck.")
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnHostKnockedOutByOppAttack,
        false,
        None,
        |b| {
            b.pick_from_zone(
                Actor,
                PickZone::Deck,
                CardFilter::Any,
                1,
                3,
                false,
                PickDest::ActorHand,
                false,
            )
            .shuffle_deck(Actor);
        },
    )?);

    "164" item("Brilliant Blender").ace_spec().cats(&[DeckSearchAndShuffle])
        .verified("ACE SPEC. Privately search the deck, send one through five chosen cards to the discard pile, then randomize the deck.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, Deck, CardFilter::Any, 1, 5, ActorDiscard, false);
        b.shuffle_deck(Actor);
    })?;

    "167" supporter("Clemont's Quick Wit")
        .verified("Remove up to 60 damage from every Lightning creature the user has in play; needs at least one damaged friendly Lightning creature."),
        reprints [("SSP", "229"), ("SSP", "243")]
    => CardDraft {
        with_predicates: Some(clemonts_quick_wit),
        ..CardDraft::default()
    };

    "169" tool("Counter Gain").cats(&[ContinuousStatModifier])
        .verified("While its owner has strictly more Prize cards left than the opponent, the host's attacks need one fewer Colorless; typed requirements never shrink. Same mechanics: https://limitlesstcg.com/cards/SSP/249, https://limitlesstcg.com/cards/ASC/186, https://limitlesstcg.com/cards/ASC/259."),
        reprints [("ASC", "186"), ("ASC", "259"), ("SSP", "249")]
    => passive(PassiveEffect::AttackCostReductionIfMorePrizes { colorless: 1 });

    // Every Rule Box Pokemon legal under the 2026-02 Standard rotation is a
    // Pokemon ex, so the Rule Box filter selects exactly the printed targets.
    "170" supporter("Cyrano").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for up to 3 Pokemon ex to hand, then shuffle"),
        reprints [("SSP", "230")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::RuleBoxCreature,
            0,
            3,
            PickDest::ActorHand,
            true,
        );
        b.shuffle_deck(Actor);
    })?;

    "175" item("Dusk Ball").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/SSP/175; official-rulebook-2026-02", "Item: inspect bottom 7 cards of deck, optionally move 1 creature to hand, and shuffle remaining cards back into deck")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .bottom_deck_pick_revealed(
                7,
                0,
                1,
                CardFilter::AnyCreature,
                TopDeckRest::ShuffleIntoDeck,
            );
    })?;

    "177" stadium("Gravity Mountain").cats(&[ContinuousStatModifier])
        .draft("Stadium: every Stage 2 creature in play (both sides) has -30 max HP"),
        reprints [("SSP", "250")]
    => passive(PassiveEffect::Stage2HpModifierStadium { delta: -30 });

    "179" supporter("Lisia's Appeal").cats(&[SwitchActive, ApplySpecialCondition])
        .verified("Needs a Basic on the opposing Bench. The user picks one to swap into the opposing Active spot; only if that swap happens does the new Active become Confused."),
        reprints [("SSP", "234"), ("SSP", "246")]
    => predicate_draft(lisias_appeal);

    "180" stadium("Lively Stadium").cats(&[ContinuousStatModifier])
        .verified("While in play, every Basic creature on both sides has 30 more maximum HP.")
    => passive(PassiveEffect::MaxHpModifierStadium {
        filter: BoardFilter::Basic,
        delta: 30,
    });

    "183" item("Miracle Headset").ace_spec().cats(&[DiscardRecovery])
        .verified("ACE SPEC. Return one or two Supporters from the public discard pile to hand; playable only while the discard holds a Supporter.")
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: Discard,
            filter: CardFilter::Supporter,
            min: 1,
        });
        pick(b, Discard, CardFilter::Supporter, 1, 2, ActorHand, true);
    })?;

    "185" item("Precious Trolley").ace_spec().cats(&[DeckSearchAndShuffle])
        .draft_src("https://limitlesstcg.com/cards/SSP/185", "Bench any number of Basics from the deck within available space, then randomize the remaining deck.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(b, Deck, BASIC, 0, 8, ActorBench, false);
        b.shuffle_deck(Actor);
    })?;

    // Own-seat switches are never effect-shielded, so with a Benched creature the
    // swap always happens and the draw is never reached without it.
    "187" supporter("Surfer").cats(&[SwitchActive, DrawCards])
        .verified("Needs a friendly Benched creature. Swap the user's Active for a Benched creature they pick; only after that swap, draw until the hand holds five cards."),
        reprints [("ASC", "200"), ("ASC", "293"), ("SSP", "235")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Actor))
            .switch_active(Actor)
            .draw_until_hand_size(5);
    })?;

    "189" item("Tera Orb").cats(&[DeckSearchAndShuffle])
        .verified("Item. Restricted search for at most one Tera creature, shown publicly and taken to hand, then the deck is randomized.")
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            Deck,
            CardFilter::HasTrait(TRAIT_TERA),
            0,
            1,
            ActorHand,
            true,
        );
        b.when(Condition::DeckNonEmpty(Actor), |b| {
            b.shuffle_deck(Actor);
        });
    })?;

    // Official ruling: Tyme needs at least one creature card in hand.
    "190" supporter("Tyme").cats(&[DrawCards])
        .verified("Needs a creature card in hand. The user secretly sets one aside and names it; the opponent guesses its printed HP, then it is shown and kept in hand. A right guess lets the opponent draw four, a wrong one lets the user draw four."),
        reprints [("PRE", "143")]
    => trainer(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Hand,
            filter: CardFilter::AnyCreature,
            min: 1,
        })
        .guess_hidden_stat()
        .if_else(
            Condition::LastCountPositive,
            |b| {
                b.draw(Opponent, TYME_DRAW);
            },
            |b| {
                b.draw(Actor, TYME_DRAW);
            },
        );
    })?;

    "191" special_energy("Enriching Energy").typed(Colorless).ace_spec()
        .cats(&[SpecialEnergyAttachTrigger, DrawCards])
        .draft("ACE SPEC Special Energy; provides [C]; on attach from hand draw 4")
    => CardDraft::default().trigger(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
        b.draw(Actor, 4);
    })?);
}


const TYME_DRAW: u8 = 4;

fn clemonts_quick_wit(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let damaged_lightning = slot_pred(
        preds,
        SlotPred {
            element: Some(Element::Lightning),
            damaged: Some(true),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HasBoardMatching {
            seat: Actor,
            filter: damaged_lightning,
        })
        .heal_board_filtered(BoardFilter::HasElement(Element::Lightning), 60);
    })
}

fn def_of(set: &str, number: &str) -> CardDefId {
    CardDefId(resolve_printing(&PrintingId::new(set, number)).expect("registered printing") as u16)
}

fn lisias_appeal(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let benched_basic = slot_pred(
        preds,
        SlotPred {
            position: SlotPosition::Bench,
            stage_mask: 1 << Stage::Basic as u8,
            ..SlotPred::default()
        },
    )?;
    d.trainer = Some(checked(preds, |b| {
        b.precondition(opp_has(benched_basic))
            .switch_active_filtered(Opponent, Actor, BoardFilter::Basic);
        // `SwitchActiveFiltered` reports a completed swap through `last_count`.
        b.when(Condition::LastCountPositive, |b| {
            b.apply_condition(Opponent, COND_CONFUSED);
        });
    })?);
    Ok(d)
}
