//! `POR` — Perfect Order: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use prizeline_core::bytecode::{
    Comparison, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::spec::CostScope;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, VerifyError,
};

define_set! {
    "POR";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use RelSeat::{Actor, Opponent};
        let water = EnergyCost::single(Water, 1, 0);
        let one_dark = EnergyCost::single(Darkness, 1, 0);
        let grass = EnergyCost::single(Grass, 1, 0);
        let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
            b.deal_active_damage(damage)
                .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
        };
    }

    "7" basic("Scatterbug", Grass, 40).cats(&[ActiveAttackDamage])
        .verified("One Grass deals 20 damage.")
    => creature(Fire, 1).attacks(vec![plain_attack(grass, 20)?]);

    "8" stage1("Spewpa", Grass, 80).cats(&[CoinFlipChance])
        .verified("One Grass flips for protection. Heads shields the attacker from opposing attack damage and effects through the opponent's next turn.")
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
            b.deal_active_damage(240).slot_op(
                SlotTarget::OppActive,
                SlotAction::DiscardEnergy {
                    special_only: false,
                },
            );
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

    "18" basic("Seel", Water, 80).cats(&[ActiveAttackDamage])
        .verified("One Water pays for 10 damage. Two Water pay for 30.")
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
        .verified("Hits the Active for 120 and a single opposing Bench target for 50. Its 210 damage bypasses defensive effects, weakness and resistance.")
    => creature(Lightning, 2).evolves("Staryu").attacks(vec![
        attack(water, 120, |b| {
            b.deal_active_damage(120)
                .bench_snipe_filtered(50, BoardFilter::BenchOnly, false, 1);
        })?,
        attack(cost_c(3), 210, |b| {
            b.deal_raw_active_damage(210, true);
        })?,
    ]);

    "42" basic("Binacle", Fighting, 80).cats(&[DrawCards, ActiveAttackDamage])
        .verified("One Fighting draws two from the owner's deck. Two Fighting instead deal 30 damage.")
    => creature(Grass, 2).attacks(vec![
        attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
            b.draw(Actor, 2);
        })?,
        plain_attack(EnergyCost::single(Fighting, 2, 0), 30)?,
    ]);

    "43" stage1("Barbaracle", Fighting, 130).cats(&[ActiveAttackDamage])
        .verified("Each copy can attach one basic Fighting Energy from hand to a friendly Fighting creature once per turn. Its attack deals 80.")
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

    "62" basic("Meowth ex", Colorless, 170).ex()
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage, SelfBounceOrShuffle])
        .draft("On-bench named-group-limited Supporter search + self-bounce attack")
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

    "71" item("Crushing Hammer").cats(&[CoinFlipChance, EnergyRemoval])
        .draft("Flip coin; on heads discard 1 Energy from 1 opponent Pokemon"),
        reprints [("SVI", "168")]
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
        .verified("Either player may use their turn's Stadium action to recruit a Basic into an open Bench slot. The search shuffles and ends the turn even on a miss.")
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

    "81" item("Poké Pad").cats(&[DeckSearchAndShuffle])
        .verified("Item fetching one creature without a Rule Box from the deck, shown to the opponent, then the deck is randomized; ex creatures never qualify.")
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

    "84" supporter("Rosa's Encouragement").cats(&[DiscardRecovery])
        .draft("Playable only if more prizes than opp; attach up to 2 Basic Energy from discard to 1 Stage 2")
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
        .verified("Recover one to four cards from the public discard pile, combining Fighting creatures of any stage with basic Fighting Energy in any proportion.")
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
