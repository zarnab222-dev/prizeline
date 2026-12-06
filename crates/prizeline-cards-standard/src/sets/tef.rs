//! `TEF` — Temporal Forces: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    ANY_AMOUNT, EX, UNTIL_END_OF_NEXT_OWN_TURN, checked, passive, predicate_draft, trainer,
    trainer_draft,
};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger};
use crate::traits::{TRAIT_ANCIENT, TRAIT_FUTURE};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{Comparison, DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::predicates::{CardPred, Predicates};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, MAX_BOARD_SLOTS, PassiveEffect,
    PickDest, PickZone, RelSeat, Supertype, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind, VerifyError,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Seedot",
        canonical_set: "TEF",
        canonical_number: "3",
        element: Some(ElementType::Grass),
        hp: 60,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/3",
            "The Grass attack reduces incoming attack damage by 30 after type modifiers for the opponent's next turn. Two Colorless pay for 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Shiftry",
        canonical_set: "TEF",
        canonical_number: "5",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 150,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/5",
            "For one Grass, the attacker selects three opposing Bench occupants to stay. Shuffle the other Bench stacks into their owner's deck. Two Colorless deal 140 and return one attached Energy to hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Rellor",
        canonical_set: "TEF",
        canonical_number: "23",
        element: Some(ElementType::Grass),
        hp: 50,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/23",
            "Basic Grass, 50 HP, Fire weakness, retreat 1. One Colorless pays for 30 to the defender plus 10 recoil to the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Rabsca",
        canonical_set: "TEF",
        canonical_number: "24",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::PreventBenchCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/24",
            "Opposing attacks cannot damage or apply effects to the friendly Bench. For one Grass, deal 10 plus 30 per Energy unit on the defender.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iron Leaves ex",
        canonical_set: "TEF",
        canonical_number: "25",
        element: Some(ElementType::Grass),
        hp: 220,
        prize_value: 2,
        trait_mask: TRAIT_FUTURE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/25; https://pkmncards.com/card/iron-leaves-ex-temporal-forces-tef-025/ (Future tag)",
            "Future Basic Grass ex, 220 HP, weak Fire, retreat 1. Optional on-bench-from-hand trigger: swap it into the Active Spot, then optionally pull any number of attached Energy cards from the owner's other creatures onto it. [G][G][C] deals 180 and locks this creature out of attacking during its owner's next turn. Aliases SVP/128, TEF/186, TEF/203, TEF/213, PRE/176 checked identical.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Flutter Mane",
        canonical_set: "TEF",
        canonical_number: "78",
        element: Some(ElementType::Psychic),
        hp: 90,
        trait_mask: TRAIT_ANCIENT,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/78",
            "In the Active Spot, this Ancient creature suppresses the opposing Active's other abilities and leaves Midnight Fluttering in effect. Its attack deals 90 and distributes two counters among opposing Bench slots.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iron Crown ex",
        canonical_set: "TEF",
        canonical_number: "81",
        element: Some(ElementType::Psychic),
        hp: 220,
        prize_value: 2,
        trait_mask: TRAIT_FUTURE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/81; https://pkmncards.com/card/iron-crown-ex-temporal-forces-tef-191/ (Future tag)",
            "Future Basic Psychic ex, 220 HP, weak Darkness, resists Fighting, retreat 2. Ability: attacks by the owner's Future creatures other than any copy of this card deal 20 more to the opposing Active before Weakness/Resistance (each copy in play adds its own 20). [P][C][C] deals 50 to each of 2 different chosen opposing creatures, ignoring Weakness, Resistance, and every effect on those targets. Aliases SVP/146, TEF/191, TEF/206, TEF/216, PRE/158 checked identical.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Relicanth",
        canonical_set: "TEF",
        canonical_number: "84",
        element: Some(ElementType::Fighting),
        hp: 100,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/84",
            "Basic Fighting 100 HP. Passive ability: each of its owner's evolved creatures may also use the attacks printed on the cards beneath it, still paying their Energy costs. Fighting plus Colorless attack for a flat 30. Weak Grass, retreat 1. Reprint https://limitlesstcg.com/cards/TEF/173 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Drilbur",
        canonical_set: "TEF",
        canonical_number: "85",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/85",
            "Basic Fighting 70 HP, distinct from the PBL 46 printing. Optional trigger when benched from hand on its owner's turn: pick up to 3 basic Fighting Energy from the deck, send them to the discard pile, shuffle. Fighting plus Colorless attack for 20. Weak Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Beldum",
        canonical_set: "TEF",
        canonical_number: "113",
        element: Some(ElementType::Metal),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/113",
            "Basic Metal 70 HP. One-Metal attack for 10; Metal plus two Colorless attack for 50 that also puts 10 recoil on the attacker. Weak Fire, resists Grass, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Metang",
        canonical_set: "TEF",
        canonical_number: "114",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 100,
        categories: &[
            EffectCategory::TopDeckSplit,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/114",
            "Stage 1 from Beldum, Metal 100 HP. Per-copy once-per-turn ability: inspect the top 4 of the deck, attach any of the basic Metal Energy seen there to own creatures in any split, then shuffle the remainder and place it under the deck. Metal plus two Colorless attack for 60. Weak Fire, resists Grass, retreat 2. Promo reprint https://limitlesstcg.com/cards/SVP/90 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Raging Bolt ex",
        canonical_set: "TEF",
        canonical_number: "123",
        element: Some(ElementType::Dragon),
        hp: 240,
        prize_value: 2,
        trait_mask: TRAIT_ANCIENT,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "limitless:TEF/123; pkmncards:raging-bolt-ex-temporal-forces-tef-123 (Ancient tag); official-rulebook-2026-02",
            "Ancient Basic Dragon ex, 240 HP, no Weakness, retreat 3; [C] discards the whole hand then draws 6; [L][F] lets the attacker discard any number of Basic Energy from its own board for 70 damage each",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dunsparce",
        canonical_set: "TEF",
        canonical_number: "128",
        element: Some(ElementType::Colorless),
        hp: 60,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: card_ref(
            "limitless:TEF/128; official-rulebook-2026-02",
            "Free retreat; second attack grants the attacker protection on heads.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dudunsparce",
        canonical_set: "TEF",
        canonical_number: "129",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 140,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::SelfBounceOrShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TEF/129; official-rulebook-2026-02",
            "Draw 3 then shuffle self + attached into deck (incarnation reset)",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Buddy-Buddy Poffin",
        canonical_set: "TEF",
        canonical_number: "144",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:TEF/144; official-rulebook-2026-02",
            "Search deck for up to 2 Basic Pokemon with <=70 HP onto Bench; triggers Risky Ruins",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Ciphermaniac's Codebreaking",
        canonical_set: "TEF",
        canonical_number: "145",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/145; official-rulebook-2026-02",
            "Supporter: search deck for 2 cards privately, shuffle remaining deck, and place those 2 cards on top in chosen order",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Eri",
        canonical_set: "TEF",
        canonical_number: "146",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::OpponentHandRevealDiscard],
        provenance: card_ref(
            "limitless:TEF/146; official-rulebook-2026-02",
            "Opponent reveals hand; caster discards up to 2 Item cards found",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Explorer's Guidance",
        canonical_set: "TEF",
        canonical_number: "147",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::TopDeckSplit],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/TEF/147",
            "Keep two of the first six cards if available. The unselected cards enter the discard pile.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Full Metal Lab",
        canonical_set: "TEF",
        canonical_number: "148",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/148",
            "Stadium: every Metal creature on either side takes 30 less damage from opposing attacks, applied after Weakness/Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hand Trimmer",
        canonical_set: "TEF",
        canonical_number: "150",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::OpponentHandRevealDiscard],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/150",
            "Each player with more than five cards in hand chooses and discards down to five, the opponent first. Unplayable when neither hand exceeds five (the played Item excluded).",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hero's Cape",
        canonical_set: "TEF",
        canonical_number: "152",
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec: true,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:TEF/152; official-rulebook-2026-02",
            "ACE SPEC Tool: the attached Pokemon has 100 more maximum HP",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Maximum Belt",
        canonical_set: "TEF",
        canonical_number: "154",
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec: true,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/154",
            "ACE SPEC Tool (printed ACE SPEC banner). Any host adds 50 to its attack damage against an opposing Active ex, ahead of Weakness and Resistance. Same mechanics: https://limitlesstcg.com/cards/PRE/117.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Morty's Conviction",
        canonical_set: "TEF",
        canonical_number: "155",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/155",
            "Cost: discard one other hand card. Then draw as many cards as the opponent has Benched creatures; unplayable when that count or the deck is zero.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Prime Catcher",
        canonical_set: "TEF",
        canonical_number: "157",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::SwitchActive],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/TEF/157",
            "The user selects the opposing replacement first. After that switch, replace the friendly Active if there is a Bench.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Rescue Board",
        canonical_set: "TEF",
        canonical_number: "159",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/159",
            "Host's Retreat Cost drops by one Colorless; while the host has 30 or less HP remaining, it retreats for free.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Salvatore",
        canonical_set: "TEF",
        canonical_number: "160",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TEF/160",
            "Search your deck for a creature with no printed Ability that evolves from one of your creatures in play and evolve it, then shuffle. Works during a player's first turn or on a creature put into play this turn, but not on a creature that already evolved or devolved this turn.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Mist Energy",
        canonical_set: "TEF",
        canonical_number: "161",
        energy_kind: Some(EnergyKind::Special),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:TEF/161; official-rulebook-2026-02",
            "Special Energy, provides [C]; prevents effects (not damage) of opposing attacks on its host",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Neo Upper Energy",
        canonical_set: "TEF",
        canonical_number: "162",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        is_ace_spec: true,
        provenance: card_ref(
            "limitless:TEF/162; official-rulebook-2026-02",
            "Stage 2 hosts receive two flexible units; other hosts receive one colorless unit.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("TEF", "163", "TEF", "5"),
    alias("PRE", "176", "TEF", "25"),
    alias("SVP", "128", "TEF", "25"),
    alias("TEF", "186", "TEF", "25"),
    alias("TEF", "203", "TEF", "25"),
    alias("TEF", "213", "TEF", "25"),
    alias("PRE", "158", "TEF", "81"),
    alias("SVP", "146", "TEF", "81"),
    alias("TEF", "191", "TEF", "81"),
    alias("TEF", "206", "TEF", "81"),
    alias("TEF", "216", "TEF", "81"),
    alias("TEF", "173", "TEF", "84"),
    alias("SVP", "90", "TEF", "114"),
    alias("PRE", "166", "TEF", "123"),
    alias("SVP", "145", "TEF", "123"),
    alias("TEF", "196", "TEF", "123"),
    alias("TEF", "208", "TEF", "123"),
    alias("TEF", "218", "TEF", "123"),
    alias("PRE", "79", "TEF", "128"),
    alias("PRE", "104", "TEF", "145"),
    alias("TEF", "198", "TEF", "145"),
    alias("PRE", "107", "TEF", "147"),
    alias("TEF", "200", "TEF", "147"),
    alias("PRE", "117", "TEF", "154"),
    alias("TEF", "201", "TEF", "155"),
    alias("TEF", "211", "TEF", "155"),
    alias("PRE", "119", "TEF", "157"),
    alias("PRE", "126", "TEF", "159"),
    alias("TWM", "225", "TEF", "159"),
    alias("TEF", "202", "TEF", "160"),
    alias("TEF", "212", "TEF", "160"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
    use PickDest::ActorDiscard;
    use PickZone::Hand;
    use RelSeat::{Actor, Opponent};
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Seedot
            "3" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Grass, 1, 0), 0, |b| {
                        b.apply_host_lock(HostLockKind::ReduceDamageTaken(30), 2);
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            // Shiftry
            "5" => CardDraft {
                evolves_from: Some("Nuzleaf"),
                retreat: 2,
                attacks: vec![
                    attack(grass, 0, |b| {
                        b.bounce_slots(Opponent, BoardFilter::BenchOnly, 3, true, true);
                    })?,
                    attack(cost_c(2), 140, |b| {
                        b.deal_active_damage(140).move_host_energy(
                            1,
                            1,
                            CardFilter::AnyEnergy,
                            true,
                            false,
                        );
                    })?,
                ],
                ..base
            },
            // Rellor
            "23" => CardDraft {
                weakness: Some(Element::Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::colorless(1), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            // Rabsca
            "24" => CardDraft {
                passive: PassiveEffect::PreventBenchDamageAndEffectsAll,
                attacks: vec![attack(leaf, 10, |b| {
                    b.deal_scaled_damage(10, 30, DamageScale::OppActiveAttachedEnergy, false);
                })?],
                ..fire_weak_creature(1, Some("Rellor"))
            },
            // Iron Leaves ex
            "25" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                // Accepting the trigger is the "switch"; the Energy pull after it is
                // optional per pick (`Done`), and only reads the owner's other creatures.
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
                    b.move_own_energy_to_host(true);
                })?),
                attacks: vec![attack(EnergyCost::single(Grass, 2, 1), 180, |b| {
                    b.deal_active_damage(180)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            // Flutter Mane
            "78" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                passive: PassiveEffect::LockAbilitiesWhileActive {
                    filter: BoardFilter::Any,
                    opp_active_only: true,
                },
                attacks: vec![attack(cost_c(3), 90, |b| {
                    b.deal_active_damage(90).distribute_bench_counters(2);
                })?],
                ..CardDraft::default()
            },
            // Iron Crown ex
            "81" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                // Excluding the source's species skips every copy of this card.
                passive: PassiveEffect::DamageBoostForTraitExcludingSelf {
                    trait_mask: TRAIT_FUTURE,
                    amount: 20,
                },
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 2), 0, |b| {
                    b.bench_snipe_filtered(50, BoardFilter::Any, true, 2);
                })?],
                ..CardDraft::default()
            },
            // Relicanth
            "84" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                passive: PassiveEffect::CanUsePreEvolutionAttacks,
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 30)?],
                ..CardDraft::default()
            },
            // Drilbur
            "85" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, None, |b| {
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
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 1), 20)?],
                ..CardDraft::default()
            },
            // Beldum
            "113" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                attacks: vec![
                    plain_attack(EnergyCost::single(Metal, 1, 0), 10)?,
                    attack(EnergyCost::single(Metal, 1, 2), 50, |b| {
                        b.deal_active_damage(50).self_attack_damage(10);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Metang
            "114" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                evolves_from: Some("Beldum"),
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Metal, 1, 2), 60)?],
                ..CardDraft::default()
            },
            // Raging Bolt ex
            "123" => CardDraft {
                retreat: 3,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Dunsparce
            "128" => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![
                    plain_attack(cost_c(1), 10)?,
                    attack(cost_c(2), 30, |b| {
                        b.deal_active_damage(30).on_heads(|b| {
                            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                        });
                    })?,
                ],
                ..CardDraft::default()
            },
            // Dudunsparce
            "129" => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                evolves_from: Some("Dunsparce"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .draw(Actor, 3)
                        .when(Condition::LastCountPositive, |b| {
                            b.bounce_or_shuffle_host(true).shuffle_deck(Actor);
                        });
                })?),
                attacks: vec![plain_attack(cost_c(3), 90)?],
                ..CardDraft::default()
            },
            // Buddy-Buddy Poffin
            "144" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Ciphermaniac's Codebreaking
            "145" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Eri
            "146" => CardDraft {
                // min = 1: discarding is compulsory when >= 1 Item is revealed (the VM
                // clamps the minimum to the Items available; with 0 Items the reveal
                // still pauses at an observable `Done`-only prompt).
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Explorer's Guidance
            "147" => trainer(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor))
                    .top_deck_pick(6, 2, 2, CardFilter::Any, TopDeckRest::Discard);
            })?,
            // Full Metal Lab
            "148" => CardDraft {
                passive: PassiveEffect::DamageReductionForElementStadium {
                    element: Metal,
                    amount: 30,
                },
                ..CardDraft::default()
            },
            // Hand Trimmer
            // `HandSize` counts the played Item while legality is checked, hence `> 6` for the
            // user's own hand; the program runs after the Item has left the hand.
            "150" => trainer_draft(|b| {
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
            })?,
            // Hero's Cape
            "152" => CardDraft {
                passive: PassiveEffect::MaxHpBonus { amount: 100 },
                ..CardDraft::default()
            },
            // Maximum Belt
            "154" => passive(PassiveEffect::HostDamageBoostVsFilter {
                defender: EX,
                require_non_rule_box: false,
                amount: 50,
            }),
            // Morty's Conviction
            "155" => trainer_draft(|b| {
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
            })?,
            // Prime Catcher
            "157" => trainer(|b| {
                b.precondition(Condition::HasBenchCreature(Opponent))
                    .switch_active(Opponent)
                    .switch_active(Actor);
            })?,
            // Rescue Board
            // "No Retreat Cost" overrides every increase, so the gated waiver clamps to zero.
            "159" => CardDraft {
                passive: PassiveEffect::RetreatCostReduction { amount: 1 },
                ..CardDraft::default()
            }
            .passive2(
                Some(Condition::HostRemainingHpAtMost(30)),
                PassiveEffect::RetreatCostReduction { amount: u8::MAX },
            ),
            // Salvatore
            "160" => predicate_draft(salvatore_program),
            // Mist Energy
            "161" => CardDraft {
                passive: PassiveEffect::PreventOppAttackEffects,
                ..CardDraft::default()
            },
            // Neo Upper Energy
            "162" => CardDraft {
                energy_provision: EnergyProvision::Stage2AnyDual,
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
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
        b.precondition(Condition::DeckNonEmpty(Actor))
            .search_evolution(BoardFilter::Any, no_ability, true, false);
    })?);
    Ok(d)
}
