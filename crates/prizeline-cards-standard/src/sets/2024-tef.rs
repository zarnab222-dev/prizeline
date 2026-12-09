//! `TEF` — Temporal Forces: canonical printings, reprint aliases, and card authoring.

use super::shared::*;
use crate::author::{CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, trigger};
use crate::traits::TRAIT_FUTURE;
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{Comparison, DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, EffectKind, Element, EnergyCost, MAX_BOARD_SLOTS, PassiveEffect,
    PickDest, PickZone, RelSeat, Supertype, TriggerKind,
};
use prizeline_dsl::{
    BuildError, VerifyError,
};

define_set! {
    "TEF";
    prelude {
        use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
        use PickDest::ActorDiscard;
        use PickZone::Hand;
        use RelSeat::{Actor, Opponent};
        let leaf = EnergyCost::single(Grass, 1, 0);
        let grass = EnergyCost::single(Element::Grass, 1, 0);
    }

    "3" basic("Seedot", Grass, 60).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("The Grass attack reduces incoming attack damage by 30 after type modifiers for the opponent's next turn. Two Colorless pay for 20 damage.")
    => creature(Fire, 1).attacks(vec![
        attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
            b.apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
        })?,
        plain_attack(cost_c(2), 20)?,
    ]);

    "5" stage2("Shiftry", Grass, 150).cats(&[ActiveAttackDamage, EnergyRemoval])
        .verified("For one Grass, the attacker selects three opposing Bench occupants to stay. Shuffle the other Bench stacks into their owner's deck. Two Colorless deal 140 and return one attached Energy to hand."),
        reprints [("TEF", "163")]
    => creature(Fire, 2).evolves("Nuzleaf").attacks(vec![
        attack(grass, 0, |b| {
            b.bounce_slots(Opponent, BoardFilter::BenchOnly, 3, true, true);
        })?,
        attack(cost_c(2), 140, |b| {
            b.deal_active_damage(140)
                .move_host_energy(1, 1, CardFilter::AnyEnergy, true, false);
        })?,
    ]);

    "23" basic("Rellor", Grass, 50).cats(&[ActiveAttackDamage])
        .verified("Basic Grass, 50 HP, Fire weakness, retreat 1. One Colorless pays for 30 to the defender plus 10 recoil to the attacker.")
    => creature(Element::Fire, 1).attacks(vec![attack(EnergyCost::colorless(1), 30, |b| {
        b.deal_active_damage(30).self_attack_damage(10);
    })?]);

    "24" stage1("Rabsca", Grass, 70)
        .cats(&[ActiveAttackDamage, PreventBenchAttackDamage, PreventBenchCounters])
        .verified("Opposing attacks cannot damage or apply effects to the friendly Bench. For one Grass, deal 10 plus 30 per Energy unit on the defender.")
    => creature(Fire, 1)
        .evolves("Rellor")
        .passive(PassiveEffect::PreventBenchDamageAndEffectsAll)
        .attacks(vec![attack(leaf, 10, |b| {
            b.deal_scaled_damage(10, 30, DamageScale::OppActiveAttachedEnergy, false);
        })?]);

    "25" basic("Iron Leaves ex", Grass, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ReactiveTrigger, SwitchActive, ActiveAttackDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/25; https://pkmncards.com/card/iron-leaves-ex-temporal-forces-tef-025/ (Future tag)", "Future Basic Grass ex, 220 HP, weak Fire, retreat 1. Optional on-bench-from-hand trigger: swap it into the Active Spot, then optionally pull any number of attached Energy cards from the owner's other creatures onto it. [G][G][C] deals 180 and locks this creature out of attacking during its owner's next turn. Aliases SVP/128, TEF/186, TEF/203, TEF/213, PRE/176 checked identical."),
        reprints [("PRE", "176"), ("SVP", "128"), ("TEF", "186"), ("TEF", "203"), ("TEF", "213")]
    => CardDraft {
        // Accepting the trigger is the "switch"; the Energy pull after it is
        // optional per pick (`Done`), and only reads the owner's other creatures.
        trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.move_own_energy_to_host(true);
        })?),
        ..creature(Fire, 1).attacks(vec![attack(EnergyCost::single(Grass, 2, 1), 180, |b| {
            b.deal_active_damage(180)
                .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
        })?])
    };

    "68" basic("Bronzor", Psychic, 80).cats(&[ActiveAttackDamage])
        .verified("Basic Psychic, 80 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 10, plus 30 more while the opposing Active is a Psychic creature. Equivalent printing: https://limitlesstcg.com/cards/TEF/170."),
        reprints [("TEF", "170")]
    => creature(Darkness, 3).resist(Fighting).attacks(vec![attack(cost_p(), 10, |b| {
        b.if_else(
            Condition::ActiveMatches { seat: Opponent, filter: BoardFilter::HasElement(Psychic) },
            |b| {
                b.deal_active_damage(40);
            },
            |b| {
                b.deal_active_damage(10);
            },
        );
    })?]);

    "69" stage1("Bronzong", Psychic, 110).cats(&[ActiveAttackDamage, PlayRestrictionLock])
        .verified("Stage 1 from Bronzor, 110 HP, weak Darkness, resists Fighting, retreat 3. One Psychic deals 30 and, during the opponent's next turn, bars them from playing creatures from hand to evolve (Items that put an evolution onto a creature and deck evolutions are not plays from hand to evolve). Psychic plus two Colorless deals 100.")
    => creature(Darkness, 3).resist(Fighting).evolves("Bronzor").attacks(vec![
        attack(cost_p(), 30, |b| {
            b.deal_active_damage(30)
                .add_seat_lock(EffectKind::EvolveFromHandLock, DURING_OPP_NEXT_TURN);
        })?,
        plain_attack(EnergyCost::single(Psychic, 1, 2), 100)?,
    ]);

    "78" basic("Flutter Mane", Psychic, 90).traits(TRAIT_ANCIENT)
        .cats(&[PlayRestrictionLock, ActiveAttackDamage, PlaceDamageCounters])
        .verified("In the Active Spot, this Ancient creature suppresses the opposing Active's other abilities and leaves Midnight Fluttering in effect. Its attack deals 90 and distributes two counters among opposing Bench slots.")
    => creature(Metal, 1)
        .passive(PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::Any,
            opp_active_only: true,
        })
        .attacks(vec![attack(cost_c(3), 90, |b| {
            b.deal_active_damage(90).distribute_bench_counters(2);
        })?]);

    "81" basic("Iron Crown ex", Psychic, 220).ex().traits(TRAIT_FUTURE)
        .cats(&[ContinuousStatModifier, BenchSnipeDamage])
        .verified_src("https://limitlesstcg.com/cards/TEF/81; https://pkmncards.com/card/iron-crown-ex-temporal-forces-tef-191/ (Future tag)", "Future Basic Psychic ex, 220 HP, weak Darkness, resists Fighting, retreat 2. Ability: attacks by the owner's Future creatures other than any copy of this card deal 20 more to the opposing Active before Weakness/Resistance (each copy in play adds its own 20). [P][C][C] deals 50 to each of 2 different chosen opposing creatures, ignoring Weakness, Resistance, and every effect on those targets. Aliases SVP/146, TEF/191, TEF/206, TEF/216, PRE/158 checked identical."),
        reprints [("PRE", "158"), ("SVP", "146"), ("TEF", "191"), ("TEF", "206"), ("TEF", "216")]
    => CardDraft {
        // Excluding the source's species skips every copy of this card.
        passive: PassiveEffect::DamageBoostForTraitExcludingSelf {
            trait_mask: TRAIT_FUTURE,
            amount: 20,
        },
        ..creature(Darkness, 2).resist(Fighting).attacks(vec![attack(
            EnergyCost::single(Psychic, 1, 2),
            0,
            |b| {
                b.bench_snipe_filtered(50, BoardFilter::Any, true, 2);
            },
        )?])
    };

    "84" basic("Relicanth", Fighting, 100).cats(&[ContinuousStatModifier, ActiveAttackDamage])
        .verified("Basic Fighting 100 HP. Passive ability: each of its owner's evolved creatures may also use the attacks printed on the cards beneath it, still paying their Energy costs. Fighting plus Colorless attack for a flat 30. Weak Grass, retreat 1. Reprint https://limitlesstcg.com/cards/TEF/173 shares this text."),
        reprints [("TEF", "173")]
    => creature(Grass, 1)
        .passive(PassiveEffect::CanUsePreEvolutionAttacks)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?]);

    "85" basic("Drilbur", Fighting, 70)
        .cats(&[ReactiveTrigger, DeckSearchAndShuffle, ActiveAttackDamage])
        .verified("Basic Fighting 70 HP, distinct from the PBL 46 printing. Optional trigger when benched from hand on its owner's turn: pick up to 3 basic Fighting Energy from the deck, send them to the discard pile, shuffle. Fighting plus Colorless attack for 20. Weak Grass, retreat 1.")
    => creature(Grass, 1)
        .trigger(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor));
            pick(
                b,
                PickZone::Deck,
                CardFilter::BasicEnergyOfElement(Fighting),
                0,
                3,
                PickDest::ActorDiscard,
                true,
            );
            b.shuffle_deck(Actor);
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?]);

    "113" basic("Beldum", Metal, 70).cats(&[ActiveAttackDamage])
        .verified("Basic Metal 70 HP. One-Metal attack for 10; Metal plus two Colorless attack for 50 that also puts 10 recoil on the attacker. Weak Fire, resists Grass, retreat 1.")
    => creature(Fire, 1).resist(Grass).attacks(vec![
        plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
        attack(EnergyCost::single(Metal, 1, 2), 50, |b| {
            b.deal_active_damage(50).self_attack_damage(10);
        })?,
    ]);

    "114" stage1("Metang", Metal, 100).cats(&[TopDeckSplit, ActiveAttackDamage])
        .verified("Stage 1 from Beldum, Metal 100 HP. Per-copy once-per-turn ability: inspect the top 4 of the deck, attach any of the basic Metal Energy seen there to own creatures in any split, then shuffle the remainder and place it under the deck. Metal plus two Colorless attack for 60. Weak Fire, resists Grass, retreat 2. Promo reprint https://limitlesstcg.com/cards/SVP/90 shares this text."),
        reprints [("SVP", "90")]
    => creature(Fire, 2)
        .resist(Grass)
        .evolves("Beldum")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .top_deck_pick_to(
                    4,
                    0,
                    4,
                    CardFilter::BasicEnergyOfElement(Metal),
                    TopDeckRest::ShuffleToBottom,
                    false,
                    PickDest::AttachToChosenActorSlots,
                );
        })?)
        .attacks(vec![plain_attack(EnergyCost::single(Metal, 1, 2), 60)?]);

    "123" basic("Raging Bolt ex", Dragon, 240).ex().traits(TRAIT_ANCIENT)
        .cats(&[DrawCards, EnergyRemoval, ActiveAttackDamage])
        .verified_src("limitless:TEF/123; pkmncards:raging-bolt-ex-temporal-forces-tef-123 (Ancient tag); official-rulebook-2026-02", "Ancient Basic Dragon ex, 240 HP, no Weakness, retreat 3; [C] discards the whole hand then draws 6; [L][F] lets the attacker discard any number of Basic Energy from its own board for 70 damage each"),
        reprints [("PRE", "166"), ("SVP", "145"), ("TEF", "196"), ("TEF", "208"), ("TEF", "218")]
    => no_weakness(3).attacks(vec![
        attack(EnergyCost::colorless(1), 0, |b| {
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
            b.draw(Actor, 6);
        })?,
        attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
            b.discard_own_board_energy(ANY_AMOUNT, true)
                .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
        })?,
    ]);

    "128" basic("Dunsparce", Colorless, 60).cats(&[ActiveAttackDamage, CoinFlipChance])
        .draft("Free retreat; second attack grants the attacker protection on heads."),
        reprints [("PRE", "79")]
    => creature(Fighting, 0).attacks(vec![
        plain_attack(cost_c(1), 10)?,
        attack(cost_c(2), 30, |b| {
            b.deal_active_damage(30).on_heads(|b| {
                b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
            });
        })?,
    ]);

    "129" stage1("Dudunsparce", Colorless, 140)
        .cats(&[DrawCards, SelfBounceOrShuffle, ActiveAttackDamage])
        .draft("Draw 3 then shuffle self + attached into deck (incarnation reset)")
    => creature(Fighting, 3)
        .evolves("Dunsparce")
        .ability(ability(None, false, |b| {
            b.precondition(Condition::DeckNonEmpty(Actor))
                .draw(Actor, 3)
                .when(Condition::LastCountPositive, |b| {
                    b.bounce_or_shuffle_host(true).shuffle_deck(Actor);
                });
        })?)
        .attacks(vec![plain_attack(cost_c(3), 90)?]);

    "144" item("Buddy-Buddy Poffin").cats(&[DeckSearchAndShuffle])
        .draft("Search deck for up to 2 Basic Pokemon with <=70 HP onto Bench; triggers Risky Ruins")
    => trainer(|b| {
        b.preconditions([
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchSpace(Actor),
        ]);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicCreature { max_hp: Some(70) },
            0,
            2,
            PickDest::ActorBench,
            false,
        );
        b.shuffle_deck(Actor);
    })?;

    "145" supporter("Ciphermaniac's Codebreaking").cats(&[DeckSearchAndShuffle])
        .verified_src("https://limitlesstcg.com/cards/TEF/145; official-rulebook-2026-02", "Supporter: search deck for 2 cards privately, shuffle remaining deck, and place those 2 cards on top in chosen order"),
        reprints [("PRE", "104"), ("TEF", "198")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(
            b,
            PickZone::Deck,
            CardFilter::Any,
            2,
            2,
            PickDest::ActorTopDeckOrdered,
            false,
        );
    })?;

    // min = 1: discarding is compulsory when >= 1 Item is revealed (the VM
    // clamps the minimum to the Items available; with 0 Items the reveal
    // still pauses at an observable `Done`-only prompt).
    "146" supporter("Eri").cats(&[OpponentHandRevealDiscard])
        .draft("Opponent reveals hand; caster discards up to 2 Item cards found")
    => trainer(|b| {
        b.precondition(Condition::HandNonEmpty(Opponent));
        b.with_revealed_opp_hand(|b| {
            b.pick_from_zone(
                Opponent,
                PickZone::Hand,
                CardFilter::Item,
                1,
                2,
                false,
                PickDest::ZoneOwnerDiscard,
                true,
            );
        });
    })?;

    "147" supporter("Explorer's Guidance").cats(&[TopDeckSplit])
        .draft_src("https://limitlesstcg.com/cards/TEF/147", "Keep two of the first six cards if available. The unselected cards enter the discard pile."),
        reprints [("PRE", "107"), ("TEF", "200")]
    => trainer(|b| {
        b.precondition(Condition::DeckNonEmpty(Actor))
            .top_deck_pick(6, 2, 2, CardFilter::Any, TopDeckRest::Discard);
    })?;

    "148" stadium("Full Metal Lab").cats(&[ContinuousStatModifier])
        .verified("Stadium: every Metal creature on either side takes 30 less damage from opposing attacks, applied after Weakness/Resistance.")
    => passive(PassiveEffect::DamageReductionForElementStadium {
        element: Metal,
        amount: 30,
    });

    // `HandSize` counts the played Item while legality is checked, hence `> 6` for the
    // user's own hand; the program runs after the Item has left the hand.
    "150" item("Hand Trimmer").cats(&[OpponentHandRevealDiscard])
        .verified("Each player with more than five cards in hand chooses and discards down to five, the opponent first. Unplayable when neither hand exceeds five (the played Item excluded).")
    => trainer(|b| {
        b.any_preconditions([
            Condition::HandSize {
                seat: Opponent,
                cmp: Comparison::Gt,
                n: HAND_TRIMMER_SIZE,
            },
            Condition::HandSize {
                seat: Actor,
                cmp: Comparison::Gt,
                n: HAND_TRIMMER_SIZE + 1,
            },
        ])
        .discard_hand_down_to(Opponent, HAND_TRIMMER_SIZE)
        .discard_hand_down_to(Actor, HAND_TRIMMER_SIZE);
    })?;

    "152" tool("Hero's Cape").ace_spec().cats(&[ContinuousStatModifier])
        .draft("ACE SPEC Tool: the attached Pokemon has 100 more maximum HP")
    => passive(PassiveEffect::MaxHpBonus { amount: 100 });

    "154" tool("Maximum Belt").ace_spec().cats(&[ContinuousStatModifier])
        .verified("ACE SPEC Tool (printed ACE SPEC banner). Any host adds 50 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PRE/117."),
        reprints [("PRE", "117")]
    => passive(PassiveEffect::HostDamageBoostVsFilter {
        defender: EX,
        require_non_rule_box: false,
        amount: 50,
    });

    "155" supporter("Morty's Conviction").cats(&[DrawCards])
        .verified("Cost: discard one other hand card. Then draw as many cards as the opponent has Benched creatures; unplayable when that count or the deck is zero."),
        reprints [("TEF", "201"), ("TEF", "211")]
    => trainer(|b| {
        b.preconditions([
            Condition::HasHandDiscardable(1),
            Condition::DeckNonEmpty(Actor),
            Condition::HasBenchCreature(Opponent),
        ]);
        pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
        // One draw of exactly the opposing Bench size (largest matching rung wins).
        let end = b.declare_label();
        for n in (1..=MAX_BENCH).rev() {
            b.when(opp_bench_at_least(n), |b| {
                b.draw(Actor, n).jump_to(end);
            });
        }
        b.bind_label(end);
    })?;

    "156" stadium("Perilous Jungle").cats(&[PlaceDamageCounters, ContinuousStatModifier])
        .verified("Stadium. During each Pokemon Checkup, every Poisoned creature in play (both players) that is not a Darkness creature takes 2 more damage counters from Poison.")
    => passive(PassiveEffect::ExtraPoisonCheckupStadium { counters: 2, exempt: Darkness });

    "157" item("Prime Catcher").ace_spec().cats(&[SwitchActive])
        .draft_src("https://limitlesstcg.com/cards/TEF/157", "The user selects the opposing replacement first. After that switch, replace the friendly Active if there is a Bench."),
        reprints [("PRE", "119")]
    => trainer(|b| {
        b.precondition(Condition::HasBenchCreature(Opponent))
            .switch_active(Opponent)
            .switch_active(Actor);
    })?;

    // "No Retreat Cost" overrides every increase, so the gated waiver clamps to zero.
    "159" tool("Rescue Board").cats(&[ContinuousStatModifier])
        .verified("Host's Retreat Cost drops by one Colorless; while the host has 30 or less HP remaining, it retreats for free."),
        reprints [("PRE", "126"), ("TWM", "225")]
    => CardDraft {
        passive: PassiveEffect::RetreatCostReduction { amount: 1 },
        ..CardDraft::default()
    }
    .passive2(
        Some(Condition::HostRemainingHpAtMost(30)),
        PassiveEffect::RetreatCostReduction { amount: u8::MAX },
    );

    "160" supporter("Salvatore").cats(&[DeckSearchAndShuffle])
        .verified("Search your deck for a creature with no printed Ability that evolves from one of your creatures in play and evolve it, then shuffle. Works during a player's first turn or on a creature put into play this turn, but not on a creature that already evolved or devolved this turn."),
        reprints [("TEF", "202"), ("TEF", "212")]
    => predicate_draft(salvatore_program);

    "161" special_energy("Mist Energy").cats(&[ContinuousStatModifier])
        .draft("Special Energy, provides [C]; prevents effects (not damage) of opposing attacks on its host")
    => passive(PassiveEffect::PreventOppAttackEffects);

    "162" special_energy("Neo Upper Energy").typed(Colorless).ace_spec()
        .draft("Stage 2 hosts receive two flexible units; other hosts receive one colorless unit.")
    => energy(EnergyProvision::Stage2AnyDual);
}


const HAND_TRIMMER_SIZE: u8 = 5;

/// `PickFromZone` bound that clamps to every eligible card (forced whole-hand discard).
/// Largest Bench a seat can ever hold (board slots per seat minus the Active slot).
pub(super) const MAX_BENCH: u8 = (MAX_BOARD_SLOTS / 2 - 1) as u8;

const fn opp_bench_at_least(min: u8) -> Condition {
    Condition::BoardCountAtLeast {
        seat: Opponent,
        filter: BoardFilter::BenchOnly,
        min,
    }
}

fn salvatore_program(mut d: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let no_ability = preds
        .card(CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            has_ability: Some(false),
            ..CardPred::default()
        })
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))?;
    d.trainer = Some(checked(preds, |b| {
        b.precondition(Condition::CanSearchEvolution {
            target: BoardFilter::Any,
            card: no_ability,
            ignore_timing: true,
        })
        .search_evolution(BoardFilter::Any, no_ability, true, false);
    })?);
    Ok(d)
}
