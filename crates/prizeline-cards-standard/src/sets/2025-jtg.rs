//! `JTG` — Journey Together: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger,
};
use crate::traits::{TRAIT_HOP, TRAIT_IONO, TRAIT_LILLIE, TRAIT_N};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_BURNED, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::BuildError;

define_set! {
    "JTG";
    prelude {
        use Element::{Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
        use PickDest::ActorHand;
        use PickZone::Deck;
        use RelSeat::{Actor, Opponent};
        let fire_colorless = EnergyCost::single(Fire, 1, 1);
    }

    "24" stage2("Blaziken ex", Fire, 320).ex()
        .cats(&[DiscardRecovery, ActiveAttackDamage, PlayRestrictionLock])
        .draft("Recover a basic Energy onto any ally; the attack locks its user on its next turn.")
    => creature(Water, 2)
        .evolves("Combusken")
        .ability(ability(None, false, |b| {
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
                PickDest::AttachToChosenActorSlots,
                true,
            );
        })?)
        .attacks(vec![attack(fire_colorless, 200, |b| {
            b.deal_active_damage(200)
                .apply_host_lock(HostLockKind::CantAttack, 3);
        })?]);

    "26" basic("N's Darumaka", Fire, 80).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .verified("Basic Fire N's creature, 80 HP, weak Water, retreat 2. Two Colorless deal 20. Two Fire plus Colorless deal 50. Equivalent printing: https://limitlesstcg.com/cards/ASC/32."),
        reprints [("ASC", "32")]
    => creature(Water, 2).attacks(vec![
        plain_attack(cost_c(2), 20)?,
        plain_attack(EnergyCost::single(Fire, 2, 1), 50)?,
    ]);

    "27" stage1("N's Darmanitan", Fire, 140).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage, EnergyRemoval])
        .verified("Stage 1 Fire N's creature from N's Darumaka, 140 HP, weak Water, retreat 3. Two Colorless deal 30 per Basic Energy card in the opponent's discard pile. Two Fire plus Colorless deal 90, discard every Energy from the attacker, and deal 90 to one opposing Benched creature (no Weakness or Resistance on the Bench). Equivalent printings: https://limitlesstcg.com/cards/SVP/181, https://limitlesstcg.com/cards/ASC/33."),
        reprints [("ASC", "33"), ("SVP", "181")]
    => creature(Water, 3).evolves("N's Darumaka").attacks(vec![
        attack(cost_c(2), 0, |b| {
            b.deal_scaled_damage(
                0,
                30,
                DamageScale::ZoneCount(Opponent, PickZone::Discard, CardFilter::BasicEnergy),
                false,
            );
        })?,
        attack(EnergyCost::single(Fire, 2, 1), 90, |b| {
            b.deal_active_damage(90)
                .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                .bench_snipe_filtered(90, BoardFilter::BenchOnly, false, 1);
        })?,
    ]);

    "31" basic("Volcanion ex", Fire, 220).ex().cats(&[ApplySpecialCondition, ActiveAttackDamage])
        .verified("Each Active copy can burn the defender once per turn. Its attack hits for 160 before transferring one of its Energy to its owner's Bench.")
    => creature(Water, 3)
        .ability(ability(None, false, |b| {
            b.precondition(Condition::HostIsActive)
                .apply_condition(Opponent, COND_BURNED);
        })?)
        .attacks(vec![attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
            b.deal_active_damage(160).move_host_energy_to_bench(false);
        })?]);

    "47" basic("Iono's Voltorb", Lightning, 70).traits(TRAIT_IONO).cats(&[ActiveAttackDamage])
        .verified("Two Colorless deal 20 plus 20 per Lightning Energy unit attached across the attacker owner's Iono's creatures.")
    => creature(Fighting, 1).attacks(vec![attack(cost_c(2), 20, |b| {
        b.deal_scaled_damage(
            20,
            20,
            DamageScale::BoardEnergy {
                seat: Actor,
                filter: BoardFilter::HasTrait(TRAIT_IONO),
                element: Some(Lightning),
            },
            false,
        );
    })?]);

    "51" basic("Tapu Koko ex", Lightning, 200).ex().cats(&[ActiveAttackDamage])
        .verified_src("limitless:JTG/51; official-rulebook-2026-02", "Basic Lightning ex, 200 HP, weak Fighting, free retreat; [L][C] does 60 plus 20 per creature on its owner's Bench")
    => creature(Fighting, 0).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 1),
        60,
        |b| {
            b.deal_scaled_damage(
                60,
                20,
                DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                false,
            );
        },
    )?]);

    "52" basic("Iono's Tadbulb", Lightning, 60).traits(TRAIT_IONO).cats(&[ActiveAttackDamage])
        .verified("Tiny Charge hits for 30 and costs one Lightning plus one Colorless."),
        reprints [("ASC", "69")]
    => creature(Fighting, 2).attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?]);

    "53" stage1("Iono's Bellibolt ex", Lightning, 280).ex().traits(TRAIT_IONO)
        .cats(&[ActiveAttackDamage])
        .verified("Stage 1 ex from Iono's Tadbulb. Ability with no per-turn cap moves one Basic Lightning from hand onto any Iono's creature of the owner. Three Lightning plus one Colorless hits for 230 and the user cannot attack on its next turn."),
        reprints [("ASC", "70"), ("ASC", "279"), ("JTG", "172"), ("JTG", "183"), ("JTG", "188"), ("SVP", "194")]
    => creature(Fighting, 2)
        .evolves("Iono's Tadbulb")
        .ability(AbilityDraft {
            unlimited_per_turn: true,
            ..ability(None, false, |b| {
                b.precondition(Condition::HasZoneMatching {
                    seat: Actor,
                    zone: PickZone::Hand,
                    filter: BASIC_LIGHTNING,
                    min: 1,
                });
                pick(
                    b,
                    PickZone::Hand,
                    BASIC_LIGHTNING,
                    1,
                    1,
                    PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_IONO)),
                    true,
                );
            })?
        })
        .attacks(vec![attack(
            EnergyCost::single(Lightning, 3, 1),
            230,
            |b| {
                b.deal_active_damage(230)
                    .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
            },
        )?]);

    "54" basic("Iono's Wattrel", Lightning, 60).traits(TRAIT_IONO)
        .cats(&[ActiveAttackDamage, CoinFlipChance])
        .verified("Quick Attack resolves one damage hit, 30 on heads or 10 on tails."),
        reprints [("ASC", "71"), ("ASC", "231")]
    => creature(Lightning, 1).resist(Fighting).attacks(vec![attack(
        EnergyCost::single(Lightning, 1, 0),
        10,
        |b| {
            b.coin_flip(
                |b| {
                    b.deal_active_damage(30);
                },
                |b| {
                    b.deal_active_damage(10);
                },
            );
        },
    )?]);

    "55" stage1("Iono's Kilowattrel", Lightning, 120).traits(TRAIT_IONO)
        .cats(&[EnergyRemoval, DrawCards, ActiveAttackDamage])
        .verified("Flashing Draw spends one Basic Lightning attached to its user to refill the hand to six. Each copy can use it once per turn. Mach Bolt hits for 70."),
        reprints [("ASC", "72"), ("JTG", "163"), ("SVP", "182")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .evolves("Iono's Wattrel")
        .ability(ability(None, false, |b| {
            b.preconditions([
                Condition::HostAttachedEnergyCardsAtLeast {
                    filter: BASIC_LIGHTNING,
                    min: 1,
                },
                Condition::HandSizeBelow(6),
                Condition::DeckNonEmpty(Actor),
            ])
            .move_host_energy(1, 1, BASIC_LIGHTNING, false, false)
            .draw_until_hand_size(6);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Lightning, 1, 2), 70)?]);

    "56" basic("Lillie's Clefairy ex", Psychic, 190).ex().traits(TRAIT_LILLIE)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Its continuous ability changes opposing Dragons' Weakness to Psychic. Its attack deals 20 plus 20 for every occupied Bench slot across both sides."),
        reprints [("ASC", "76"), ("ASC", "280"), ("JTG", "173"), ("JTG", "184"), ("SVP", "195")]
    => creature(Metal, 1)
        .passive(PassiveEffect::OppWeaknessOverrideTo {
            target_element: Dragon,
            new_weakness: Psychic,
        })
        .attacks(vec![attack(EnergyCost::single(Psychic, 1, 1), 20, |b| {
            b.deal_scaled_damage(20, 20, DamageScale::BothBenchCount, false);
        })?]);

    "66" basic("Lillie's Cutiefly", Psychic, 30).traits(TRAIT_LILLIE)
        .verified("Basic Psychic owner-trait creature, 30 HP, Metal weakness, free retreat. One Psychic removes 10 damage from the attacker; no damage dealt.")
    => creature(Metal, 0).attacks(vec![attack(cost_p(), 0, |b| {
        b.heal_active(10);
    })?]);

    "67" stage1("Lillie's Ribombee", Psychic, 70).traits(TRAIT_LILLIE)
        .cats(&[ReactiveTrigger, ActiveAttackDamage])
        .verified("Evolves from Lillie's Cutiefly. On evolving from hand its owner may reveal the opposing hand and move any Basic creatures there onto the opposing Bench. One Psychic deals 50. Equivalent printings: https://limitlesstcg.com/cards/SVP/183, https://limitlesstcg.com/cards/JTG/164."),
        reprints [("JTG", "164"), ("SVP", "183")]
    => creature(Metal, 0)
        .evolves("Lillie's Cutiefly")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.with_revealed_opp_hand(|b| {
                b.pick_from_zone(
                    Opponent,
                    PickZone::Hand,
                    CardFilter::BasicCreature { max_hp: None },
                    0,
                    u8::MAX,
                    false,
                    PickDest::ZoneOwnerBench,
                    true,
                );
            });
        })?)
        .attacks(vec![plain_attack(cost_p(), 50)?]);

    "77" basic("Swinub", Fighting, 70).cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting 70 HP. One-Colorless attack with no damage: bench up to 2 Basic creatures found in the deck, then shuffle (skipped entirely with a full Bench or an empty deck). One-Fighting attack for a flat 10. Weak Grass, no Resistance, retreat 2.")
    => creature(Grass, 2).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.when(Condition::HasBenchSpace(Actor), |b| {
                b.when(Condition::DeckNonEmpty(Actor), |b| {
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreature { max_hp: None },
                        0,
                        2,
                        PickDest::ActorBench,
                        false,
                    );
                    b.shuffle_deck(Actor);
                });
            });
        })?,
        plain_attack(EnergyCost::single(Fighting, 1, 0), 10)?,
    ]);

    "78" stage1("Piloswine", Fighting, 100).cats(&[ActiveAttackDamage])
        .verified("Stage 1 from Swinub, Fighting 100 HP. One-Colorless attack for a flat 20; two-Fighting attack for a flat 50. Weak Grass, no Resistance, retreat 3.")
    => creature(Grass, 3).evolves("Swinub").attacks(vec![
        plain_attack(cost_c(1), 20)?,
        plain_attack(EnergyCost::single(Fighting, 2, 0), 50)?,
    ]);

    "79" stage2("Mamoswine ex", Fighting, 340).ex()
        .cats(&[DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Stage 2 ex from Piloswine, Fighting 340 HP. Per-copy once-per-turn ability: tutor one creature card from the deck, reveal it, take it into hand, shuffle. Two-Fighting attack for 180 plus 40 per Stage 2 creature on the attacker's own Bench. Weak Grass, no Resistance, retreat 4.")
    => creature(Grass, 4)
        .evolves("Piloswine")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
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
        })?)
        .attacks(vec![attack(
            EnergyCost::single(Fighting, 2, 0),
            180,
            |b| {
                // The attacker is this Stage 2 itself in the Active Spot, so counting every
                // own Stage 2 in play counts it exactly once: 140 + 40 * (bench Stage 2 + 1)
                // equals the printed 180 + 40 per benched Stage 2.
                b.deal_scaled_damage(
                    140,
                    40,
                    DamageScale::BoardCount(Actor, BoardFilter::Stage2),
                    false,
                );
            },
        )?]);

    "96" basic("N's Purrloin", Darkness, 70).traits(TRAIT_N)
        .cats(&[ActiveAttackDamage, OpponentHandRevealDiscard])
        .verified("After dealing 30, reveal the opposing hand. The attacking player selects one card to place beneath the opponent's deck.")
    => creature(Grass, 1).attacks(vec![attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
        b.deal_active_damage(30).with_revealed_opp_hand(|b| {
            b.pick_from_zone(
                Opponent,
                PickZone::Hand,
                CardFilter::Any,
                1,
                1,
                false,
                PickDest::ZoneOwnerDeckBottom,
                false,
            );
        });
    })?]);

    "97" basic("N's Zorua", Darkness, 70).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .draft_src("https://limitlesstcg.com/cards/JTG/97", "One Darkness pays for a 20-damage attack."),
        reprints [("ASC", "136"), ("SVP", "189")]
    => creature(Grass, 1).attacks(vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?]);

    "98" stage1("N's Zoroark ex", Darkness, 280).ex().traits(TRAIT_N)
        .cats(&[DrawCards, ActiveAttackDamage])
        .verified("Each copy can pay one hand card for two draws once per turn. The two-Darkness attack executes a printed attack of a friendly Benched N's creature with Zoroark as attacker. Reprints: https://limitlesstcg.com/cards/JTG/175 https://limitlesstcg.com/cards/JTG/185 https://limitlesstcg.com/cards/JTG/189 https://limitlesstcg.com/cards/ASC/137 https://limitlesstcg.com/cards/ASC/286."),
        reprints [("ASC", "137"), ("ASC", "286"), ("JTG", "175"), ("JTG", "185"), ("JTG", "189")]
    => creature(Grass, 2)
        .evolves("N's Zorua")
        .ability(ability(None, false, |b| {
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
            b.draw(Actor, 2);
        })?)
        .attacks(vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
            b.copy_bench_attack(BoardFilter::BenchWithTrait(TRAIT_N));
        })?]);

    "107" basic("Magearna", Metal, 90).cats(&[ReactiveTrigger, ActiveAttackDamage, DrawCards])
        .verified("While this host is Active, each Energy card attached from its controller's hand heals the recipient by 90. One unit pays for 20 damage followed by a two-card draw.")
    => creature(Fire, 1)
        .resist(Grass)
        .trigger(trigger(
            TriggerKind::OnOwnerAttachEnergyFromHand,
            false,
            None,
            |b| {
                b.precondition(Condition::HostIsActive)
                    .slot_op(SlotTarget::TriggerSubject, SlotAction::Heal(90));
            },
        )?)
        .attacks(vec![attack(cost_c(1), 20, |b| {
            b.deal_active_damage(20).draw(Actor, 2);
        })?]);

    "111" basic("Hop's Zacian ex", Metal, 230).ex().traits(TRAIT_HOP)
        .cats(&[ActiveAttackDamage, BenchSnipeDamage])
        .verified("Basic ex. The one-Colorless strike hits the defender for 30 and one opposing reserve for 30 without Weakness or Resistance. The three-Metal-plus-one strike hits for 240 and is unusable on the user's following turn."),
        reprints [("JTG", "176"), ("JTG", "186"), ("SVP", "193")]
    => creature(Fire, 2).resist(Grass).attacks(vec![
        attack(cost_c(1), 30, |b| {
            b.bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1)
                .deal_active_damage(30);
        })?,
        attack(EnergyCost::single(Metal, 3, 1), 240, |b| {
            b.deal_active_damage(240)
                .apply_host_lock(HostLockKind::CantUseAttackSlot, UNTIL_END_OF_NEXT_OWN_TURN);
        })?,
    ]);

    "116" basic("N's Reshiram", Dragon, 130).traits(TRAIT_N).cats(&[ActiveAttackDamage])
        .verified("The first attack converts each damage counter on the attacker into 20 base damage. The second hits for a fixed 170."),
        reprints [("ASC", "154")]
    => no_weakness(2).attacks(vec![
        attack(EnergyCost::dual(Fire, 1, Lightning, 1, 0), 0, |b| {
            b.deal_scaled_damage(0, 20, DamageScale::HostDamageCounters, false);
        })?,
        plain_attack(EnergyCost::dual(Fire, 2, Lightning, 1, 1), 170)?,
    ]);

    "117" basic("Hop's Snorlax", Colorless, 150).traits(TRAIT_HOP)
        .cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Continuous ability: the owner's Hop's attackers add 30 against the opposing Active before Weakness and Resistance, and extra copies add nothing more. Three Colorless hits for 140 with 80 recoil."),
        reprints [("SVP", "184")]
    => creature(Fighting, 4)
        .passive(PassiveEffect::DamageBoostForBoardFilter {
            filter: BoardFilter::HasTrait(TRAIT_HOP),
            amount: HOP_BOOST,
            non_stacking: true,
            both_players: false,
        })
        .attacks(vec![attack(cost_c(3), 140, |b| {
            b.deal_active_damage(140).self_attack_damage(80);
        })?]);

    "120" basic("Dunsparce", Colorless, 70).cats(&[SwitchActive, ActiveAttackDamage])
        .draft("Self-switch attack and vanilla attack")
    => creature(Fighting, 1).attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.switch_active(Actor);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "121" stage1("Dudunsparce ex", Colorless, 270).ex().cats(&[ActiveAttackDamage])
        .draft("First attack counts opposing ex in play; second bypasses defensive effects."),
        reprints [("JTG", "178")]
    => creature(Fighting, 3).evolves("Dunsparce").attacks(vec![
        attack(cost_c(1), 0, |b| {
            b.deal_scaled_damage(
                0,
                60,
                DamageScale::BoardCount(Opponent, BoardFilter::RuleBox),
                false,
            );
        })?,
        attack(cost_c(3), 150, |b| {
            b.deal_scaled_damage(150, 0, DamageScale::None, true);
        })?,
    ]);

    "135" basic("Hop's Wooloo", Colorless, 70).traits(TRAIT_HOP).cats(&[ActiveAttackDamage])
        .verified("Smash Kick costs three Colorless and hits the defender for 50."),
        reprints [("JTG", "170")]
    => creature(Fighting, 1).attacks(vec![plain_attack(cost_c(3), 50)?]);

    "136" stage1("Hop's Dubwool", Colorless, 120).traits(TRAIT_HOP)
        .cats(&[ReactiveTrigger, SwitchActive, ActiveAttackDamage])
        .verified("Defiant Horn lets the evolving player promote an opposing reserve when evolving from hand. Headbutt hits for 80.")
    => creature(Fighting, 2)
        .evolves("Hop's Wooloo")
        .trigger(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
            b.precondition(Condition::HasBenchCreature(Opponent))
                .switch_active(Opponent);
        })?)
        .attacks(vec![plain_attack(cost_c(3), 80)?]);

    "138" basic("Hop's Cramorant", Colorless, 110).traits(TRAIT_HOP).cats(&[ActiveAttackDamage])
        .verified("Fickle Spitting deals 120 damage only when the opponent has three or four prizes left."),
        reprints [("ASC", "177")]
    => creature(Lightning, 1)
        .resist(Fighting)
        .attacks(vec![attack(cost_c(1), 120, |b| {
            let hit = b.declare_label();
            b.jump_if_to(Condition::OppPrizesEqual(3), hit)
                .jump_if_to(Condition::OppPrizesEqual(4), hit)
                .halt()
                .bind_label(hit)
                .deal_active_damage(120);
        })?]);

    "143" supporter("Black Belt's Training").cats(&[ContinuousStatModifier])
        .verified("For the rest of this turn the user's attacks deal 40 extra damage to an opposing Active ex (V creatures excluded), added before Weakness/Resistance."),
        reprints [("ASC", "255"), ("JTG", "144"), ("JTG", "145"), ("PRE", "96"), ("PRE", "97"), ("PRE", "98"), ("PRE", "99"), ("SVP", "219"), ("SVP", "220")]
    => trainer(|b| {
        b.add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 40);
    })?;

    "146" supporter("Brock's Scouting").cats(&[DeckSearchAndShuffle])
        .draft_src("https://limitlesstcg.com/cards/JTG/146", "The deck search retrieves up to two Basics or a single Evolution. Show successful picks before shuffling."),
        reprints [("JTG", "179")]
    => trainer(|b| {
        let basics = b.declare_label();
        let evolution = b.declare_label();
        let shuffle = b.declare_label();
        b.precondition(Condition::DeckNonEmpty(Actor))
            .choose_mode_to(&[basics, evolution])
            .bind_label(basics);
        pick(b, Deck, BASIC, 0, 2, ActorHand, true);
        b.jump_to(shuffle).bind_label(evolution);
        pick(
            b,
            Deck,
            CardFilter::EvolutionCreature,
            0,
            1,
            ActorHand,
            true,
        );
        b.bind_label(shuffle).shuffle_deck(Actor);
    })?;

    "147" item("Hop's Bag").cats(&[DeckSearchAndShuffle])
        .verified("Item: bench zero to two Basic Hop's creatures found in the deck, then shuffle.")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreatureWithTrait(TRAIT_HOP),
            0,
            2,
            PickDest::ActorBench,
            false,
        );
        b.shuffle_deck(Actor);
    })?;

    "148" tool("Hop's Choice Band").cats(&[ContinuousStatModifier])
        .verified("Tool: a Hop's host pays one fewer Colorless for its attacks and adds 30 against the opposing Active before Weakness and Resistance.")
    => passive(PassiveEffect::HostAttackModifiersForTrait {
        trait_mask: TRAIT_HOP,
        colorless: 1,
        damage: HOP_BOOST,
    });

    "150" stadium("Levincia").cats(&[DiscardRecovery])
        .verified("The turn player can activate the Stadium once to recover one or two discarded Basic Lightning cards into hand.")
    => stadium_draft(|b| {
        b.precondition(Condition::HasZoneMatching {
            seat: Actor,
            zone: PickZone::Discard,
            filter: BASIC_LIGHTNING,
            min: 1,
        });
        pick(
            b,
            PickZone::Discard,
            BASIC_LIGHTNING,
            1,
            2,
            PickDest::ActorHand,
            true,
        );
    })?;

    "151" tool("Lillie's Pearl").cats(&[ContinuousStatModifier])
        .verified("Reduce the opponent's Prize award by one when their attack damage KOs the attached creature and it bears Lillie's affiliation.")
    => passive(PassiveEffect::ReducePrizeTakenByOneForTrait {
        trait_mask: TRAIT_LILLIE,
    });

    "152" stadium("N's Castle").cats(&[ContinuousStatModifier])
        .draft_src("https://limitlesstcg.com/cards/JTG/152", "A creature bearing the N affiliation retreats freely on either side.")
    => passive(PassiveEffect::ZeroRetreatForBoardFilter {
        filter: BoardFilter::HasTrait(TRAIT_N),
        both_players: true,
    });

    "153" item("N's PP Up").cats(&[DiscardRecovery])
        .verified("Move one Basic Energy from your discard pile to a Pokémon with the N trait on your Bench. Equivalent printings: https://limitlesstcg.com/cards/ASC/195 and https://limitlesstcg.com/cards/ASC/262."),
        reprints [("ASC", "195"), ("ASC", "262")]
    => trainer(|b| {
        let bench = BoardFilter::BenchWithTrait(TRAIT_N);
        b.preconditions([
            Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
            Condition::HasBoardMatching {
                seat: Actor,
                filter: bench,
            },
        ]);
        pick(
            b,
            PickZone::Discard,
            CardFilter::BasicEnergy,
            1,
            1,
            PickDest::AttachToMatchingActorSlots(bench),
            false,
        );
    })?;

    "154" stadium("Postwick").cats(&[ContinuousStatModifier])
        .verified("Stadium: every Hop's attacker on either side adds 30 against the opposing Active before Weakness and Resistance.")
    => passive(PassiveEffect::DamageBoostForBoardFilter {
        filter: BoardFilter::HasTrait(TRAIT_HOP),
        amount: HOP_BOOST,
        non_stacking: false,
        both_players: true,
    });

    "156" item("Redeemable Ticket")
        .verified("Randomize the remaining prizes as a group below the deck, then rebuild the same number of face-down prizes from the top.")
    => trainer(|b| {
        b.replace_prizes_from_deck();
    })?;

    "157" supporter("Ruffian").cats(&[EnergyRemoval])
        .verified("Pick one opposing creature carrying a Tool or a Special Energy; discard one Tool and one Special Energy from that same creature, as much as it has (both must come from one creature)."),
        reprints [("JTG", "181")]
    => predicate_draft(ruffian);

    "159" special_energy("Spiky Energy").cats(&[ReactiveTrigger, PlaceDamageCounters])
        .draft("Special Energy, provides [C]; when its Active host is damaged by an opposing attack (even if knocked out), 2 counters on the attacker"),
        reprints [("JTG", "190")]
    => CardDraft::default().trigger(trigger(
        TriggerKind::OnActiveDamagedByOppAttack,
        false,
        None,
        |b| {
            b.place_counters_on_seat_active(RelSeat::Opponent, 2);
        },
    )?);
}
const HOP_BOOST: u16 = 30;

fn ruffian(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let tool = BoardFilter::HasTool;
    let special = BoardFilter::HasAttachedEnergy { special_only: true };
    // Partition the eligible creatures (Tool, or Special Energy without a Tool) so each
    // target is reachable through exactly one mode.
    let special_without_tool = slot_pred(
        preds,
        SlotPred {
            has_tool: Some(false),
            has_special_energy: Some(true),
            ..SlotPred::default()
        },
    )?;
    d.trainer = Some(checked(preds, |b| {
        b.any_preconditions([opp_has(tool), opp_has(special)]);
        let (with_tool, without_tool, chosen) =
            (b.declare_label(), b.declare_label(), b.declare_label());
        b.choose_mode_to_when(&[
            (Some(opp_has(tool)), with_tool),
            (Some(opp_has(special_without_tool)), without_tool),
        ]);
        b.bind_label(with_tool);
        b.choose_board_slot(Opponent, tool).jump_to(chosen);
        b.bind_label(without_tool);
        b.choose_board_slot(Opponent, special_without_tool);
        b.bind_label(chosen);
        b.slot_op(SlotTarget::Selected, SlotAction::DiscardTool)
            .slot_op(
                SlotTarget::Selected,
                SlotAction::DiscardEnergy { special_only: true },
            );
    })?);
    Ok(d)
}
