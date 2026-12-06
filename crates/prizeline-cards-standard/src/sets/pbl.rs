//! `PBL`: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    THROUGH_NEXT_OPPOSING_TURN, discarded, energy, predicated_trainer, registry_species, slot_pred,
};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{CardDraft, attack, cost_c, cost_p, pick, plain_attack, prog};
use crate::traits::{TRAIT_HIDE_N_SNEAK, TRAIT_MEGA};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind};
use prizeline_core::predicates::{Position as SlotPosition, Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_CONFUSED, CardFilter, Condition, Element, EnergyCost, PassiveEffect,
    PickDest, PickZone, RelSeat,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Poltchageist",
        canonical_set: "PBL",
        canonical_number: "5",
        element: Some(ElementType::Grass),
        hp: 30,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "limitless:PBL/5; official-rulebook-2026-02",
            "Basic Grass, 30 HP, weak Fire, free retreat; Hide 'n' Sneak prevents all effects of opposing attacks and Abilities done to it (damage is not an effect); [C] places 1 damage counter on the opponent's Active",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Sinistcha",
        canonical_set: "PBL",
        canonical_number: "6",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 60,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "limitless:PBL/6; official-rulebook-2026-02",
            "Stage 1 Grass (from Poltchageist), 60 HP, weak Fire, retreat 1; Hide 'n' Sneak; [C] places 4 damage counters on each of the opponent's creatures if its owner has 6 or more creatures with Hide 'n' Sneak in the discard pile (threshold, not scaling)",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Charcadet",
        canonical_set: "PBL",
        canonical_number: "11",
        element: Some(ElementType::Fire),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/11",
            "Best Punch hits for 40 on heads and has no effect on tails.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Goldeen",
        canonical_set: "PBL",
        canonical_number: "13",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/13",
            "Two Colorless pay for a 30-damage attack.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Electrike",
        canonical_set: "PBL",
        canonical_number: "23",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/23",
            "Collect draws one for a Lightning. Tackle hits for 30 with two Lightning.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Manectric",
        canonical_set: "PBL",
        canonical_number: "24",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 120,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/24",
            "Stage 1 from Electrike. Two Lightning hits for 50 and blocks damage from Evolution attackers to the user through the next opposing turn. Three Lightning hits for 110, disregarding effects on the defender.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Shuppet",
        canonical_set: "PBL",
        canonical_number: "33",
        element: Some(ElementType::Psychic),
        hp: 50,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:PBL/33; official-rulebook-2026-02",
            "Basic Psychic, 50 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 10",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Banette",
        canonical_set: "PBL",
        canonical_number: "34",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 80,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified(
            "limitless:PBL/34; official-rulebook-2026-02",
            "Stage 1 Psychic (from Shuppet), 80 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 80, then you may search the deck for any card, put it into hand, and shuffle",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Spiritomb",
        canonical_set: "PBL",
        canonical_number: "35",
        element: Some(ElementType::Psychic),
        hp: 60,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/35",
            "With at least thirteen Hide 'n' Sneak creatures in its owner's discard, select two distinct opposing creatures, or the sole target available. Bring each target's counter total to four times its previous value.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Litwick",
        canonical_set: "PBL",
        canonical_number: "36",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/36",
            "Basic Psychic, 70 HP, Darkness weakness, Fighting resistance, retreat 1. One Psychic for 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lampent",
        canonical_set: "PBL",
        canonical_number: "37",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 90,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/37",
            "Evolves from Litwick. One Psychic searches the deck for at most three more of this species and benches them directly, then shuffles.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Chandelure ex",
        canonical_set: "PBL",
        canonical_number: "38",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/38",
            "Mega ex (three Prizes), evolving from Lampent. From anywhere in play, each copy adds one Colorless to the opposing Active's Retreat Cost. Two Psychic hit for 130 plus 50 per Colorless in that modified Retreat Cost. Equivalent printings: https://limitlesstcg.com/cards/PBL/99, https://limitlesstcg.com/cards/PBL/115.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dhelmise",
        canonical_set: "PBL",
        canonical_number: "39",
        element: Some(ElementType::Psychic),
        hp: 140,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/PBL/39",
            "At least four creatures with the specified ability in the user's discard raise base damage from 30 to 170.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Annihilape",
        canonical_set: "PBL",
        canonical_number: "41",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 150,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/41",
            "When attack damage would knock out this host, heads leaves it at 10 HP. Two Psychic units pay for 100 Active damage and five counters on one opposing Benched creature.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mankey",
        canonical_set: "PBL",
        canonical_number: "42",
        element: Some(ElementType::Fighting),
        hp: 50,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/42",
            "Basic Fighting creature (50 HP, Psychic weakness, retreat 1). One Colorless deals 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Primeape",
        canonical_set: "PBL",
        canonical_number: "43",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/43",
            "Stage 1 Fighting creature evolving from Mankey (110 HP, Psychic weakness, retreat 2). Two Colorless deal 50 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Drilbur",
        canonical_set: "PBL",
        canonical_number: "46",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:PBL/46; official-rulebook-2026-02",
            "Basic Fighting 70 HP; [C] bench up to 2 Basics from deck then shuffle; [C][C][C] 50; weak Grass, retreat 2",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Darkrai ex",
        canonical_set: "PBL",
        canonical_number: "48",
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/48",
            "A damaged friendly Bench member raises the first hit from 110 to 220. The second attack scores an effect KO against a defender with any Special Condition.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chi-Yu",
        canonical_set: "PBL",
        canonical_number: "59",
        element: Some(ElementType::Darkness),
        hp: 90,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/59",
            "Deal 20 below two counters on the attacker and 110 from two counters onward. Omit the Weakness adjustment and retain Resistance.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Excadrill ex",
        canonical_set: "PBL",
        canonical_number: "65",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 340,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/65",
            "Stage 1 Mega ex from Drilbur, Metal 340 HP (3 prizes). Two-Metal attack for 90 that mills the top 2 of the opponent's deck. Three-Metal attack for 200, or 330 when the attacker holds at least 2 Energy beyond that cost. Weak Fire, resists Grass, retreat 4. Reprint https://limitlesstcg.com/cards/PBL/103 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dark Bell",
        canonical_set: "PBL",
        canonical_number: "75",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::ApplySpecialCondition],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/75",
            "Each Active creature, on either side, that is not Darkness becomes Confused; unplayable when both Actives are Darkness.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Gladion's Final Battle",
        canonical_set: "PBL",
        canonical_number: "77",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/77",
            "Playable only as the final card in hand. For the rest of this turn, attacks by the user's creatures without a Rule Box deal 80 extra damage to the opposing Active, added before Weakness/Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Gwynn",
        canonical_set: "PBL",
        canonical_number: "78",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: card_ref(
            "limitless:PBL/78; official-rulebook-2026-02",
            "Discard one or two non-rule-box creatures for three draws each; an empty deck permits the discard.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Shadowy Darkness Energy",
        canonical_set: "PBL",
        canonical_number: "83",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Darkness),
        categories: &[EffectCategory::PreventBenchAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/83",
            "Counts as one Darkness unit while attached. While a Darkness host sits on the Bench, opposing attacks deal it no damage; no protection in the Active Spot.",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Voltaic Lightning Energy",
        canonical_set: "PBL",
        canonical_number: "84",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Lightning),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PBL/84",
            "Counts as one Lightning unit while attached. A Lightning host adds 20 to its attack damage against the opposing Active, applied ahead of Weakness and Resistance.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PBL", "89", "PBL", "24"),
    alias("PBL", "99", "PBL", "38"),
    alias("PBL", "115", "PBL", "38"),
    alias("MEP", "84", "PBL", "39"),
    alias("PBL", "91", "PBL", "39"),
    alias("PBL", "103", "PBL", "65"),
    alias("PBL", "106", "PBL", "75"),
    alias("PBL", "108", "PBL", "77"),
    alias("PBL", "118", "PBL", "77"),
    alias("PBL", "109", "PBL", "78"),
    alias("PBL", "119", "PBL", "78"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic};
    use RelSeat::{Actor, Opponent};
    let fire = EnergyCost::single(Element::Fire, 1, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Poltchageist
            "5" => CardDraft {
                weakness: Some(Fire),
                retreat: 0,
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.place_counters_on_seat_active(Opponent, 1);
                })?],
                ..CardDraft::default()
            },
            // Sinistcha
            "6" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                evolves_from: Some("Poltchageist"),
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.when(SIX_HIDE_N_SNEAK_IN_DISCARD, |b| {
                        b.place_counters_on_each_opp_slot(4);
                    });
                })?],
                ..CardDraft::default()
            },
            // Charcadet
            "11" => CardDraft {
                retreat: 2,
                weakness: Some(Element::Water),
                attacks: vec![attack(fire, 40, |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(40);
                    });
                })?],
                ..CardDraft::default()
            },
            // Goldeen
            "13" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![plain_attack(cost_c(2), 30)?],
                ..CardDraft::default()
            },
            // Electrike
            "23" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(EnergyCost::single(Lightning, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Manectric
            "24" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Electrike"),
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 2, 0), 50, |b| {
                        b.deal_active_damage(50).apply_host_lock(
                            HostLockKind::PreventDamageFromEvolution,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Lightning, 3, 0), 110, |b| {
                        b.deal_active_damage_opts(110, true, true, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Shuppet
            "33" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                passive: HIDE_N_SNEAK,
                attacks: vec![plain_attack(cost_p(), 10)?],
                ..CardDraft::default()
            },
            // Banette
            "34" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Shuppet"),
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_p(), 80, |b| {
                    b.deal_active_damage(80);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        let skip = b.declare_label();
                        let search = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[skip, search])
                            .bind_label(skip)
                            .jump_to(done)
                            .bind_label(search);
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            1,
                            PickDest::ActorHand,
                            false,
                        );
                        b.shuffle_deck(Actor).bind_label(done);
                    });
                })?],
                ..CardDraft::default()
            },
            // Spiritomb
            "35" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(
                    EnergyCost::single(Element::Psychic, 1, 0),
                    0,
                    |b| {
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter: CardFilter::CreatureWithTrait(TRAIT_HIDE_N_SNEAK),
                                min: 13,
                            },
                            |b| {
                                b.multiply_opp_counters_with_min(2, 2, 4);
                            },
                        );
                    },
                )?],
                ..CardDraft::default()
            },
            // Litwick
            "36" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(cost_p(), 20)?],
                ..CardDraft::default()
            },
            // Lampent
            "37" => CardDraft {
                evolves_from: Some("Litwick"),
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_p(), 0, |b| {
                    b.when(Condition::HasBenchSpace(Actor), |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::HasSpecies(registry_species("Lampent")),
                                0,
                                3,
                                PickDest::ActorBenchAnyStage,
                                true,
                            );
                            b.shuffle_deck(Actor);
                        });
                    });
                })?],
                ..CardDraft::default()
            },
            // Mega Chandelure ex
            "38" => CardDraft {
                evolves_from: Some("Lampent"),
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount: 1 },
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 0), 130, |b| {
                    b.deal_scaled_damage(130, 50, DamageScale::OppActiveRetreatCost, false);
                })?],
                ..CardDraft::default()
            },
            // Dhelmise
            "39" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 3,
                attacks: vec![attack(cost_p(), 30, |b| {
                    b.if_else(
                        discarded(CardFilter::HasTrait(TRAIT_HIDE_N_SNEAK), 4),
                        |b| {
                            b.deal_active_damage(170);
                        },
                        |b| {
                            b.deal_active_damage(30);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Annihilape
            "41" => CardDraft {
                evolves_from: Some("Primeape"),
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::CoinFlipSurviveKo { hp_left: 10 },
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 0), 100, |b| {
                    b.deal_active_damage(100)
                        .when(Condition::HasBenchCreature(Opponent), |b| {
                            b.choose_board_slot(Opponent, BoardFilter::BenchOnly)
                                .place_counters_on_selected_slot(5);
                        });
                })?],
                ..Default::default()
            },
            // Mankey
            "42" => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![crate::author::plain_attack(cost_c(1), 20)?],
                ..CardDraft::default()
            },
            // Primeape
            "43" => CardDraft {
                evolves_from: Some("Mankey"),
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![crate::author::plain_attack(cost_c(2), 50)?],
                ..CardDraft::default()
            },
            // Drilbur
            "46" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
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
                    })?,
                    plain_attack(cost_c(3), 50)?,
                ],
                ..CardDraft::default()
            },
            // Mega Darkrai ex
            "48" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 2, 0), 110, |b| {
                        let [base, bonus, done] = [(); 3].map(|()| b.declare_label());
                        // Two damaged friendlies guarantee a damaged Bench. With only
                        // one, the bonus applies precisely when the Active is healthy.
                        b.jump_if_to(
                            Condition::BoardCountAtLeast {
                                seat: Actor,
                                filter: BoardFilter::Damaged,
                                min: 2,
                            },
                            bonus,
                        );
                        b.jump_if_to(Condition::OwnActiveMatches(BoardFilter::Damaged), base)
                            .jump_if_to(
                                Condition::HasBoardMatching {
                                    seat: Actor,
                                    filter: BoardFilter::Damaged,
                                },
                                bonus,
                            )
                            .bind_label(base)
                            .deal_active_damage(110)
                            .jump_to(done)
                            .bind_label(bonus)
                            .deal_active_damage(220)
                            .bind_label(done);
                    })?,
                    attack(EnergyCost::single(Darkness, 3, 0), 0, |b| {
                        b.when(Condition::OppActiveHasSpecialCondition, |b| {
                            b.ko_opp_active();
                        });
                    })?,
                ],
                ..CardDraft::default()
            },
            // Chi-Yu
            "59" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 0), 20, |b| {
                    b.if_else(
                        Condition::HostDamageCountersAtLeast(2),
                        |b| {
                            b.deal_active_damage_opts(110, false, true, false);
                        },
                        |b| {
                            b.deal_active_damage_opts(20, false, true, false);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Mega Excadrill ex
            "65" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 4,
                evolves_from: Some("Drilbur"),
                attacks: vec![
                    attack(EnergyCost::single(Metal, 2, 0), 90, |b| {
                        b.deal_active_damage(90).discard_top_deck(Opponent, 2);
                    })?,
                    attack(EnergyCost::single(Metal, 3, 0), 200, |b| {
                        b.if_else(
                            Condition::HostExtraEnergyAtLeast(2),
                            |b| {
                                b.deal_active_damage(330);
                            },
                            |b| {
                                b.deal_active_damage(200);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Dark Bell
            "75" => CardDraft {
                with_predicates: Some(dark_bell),
                ..CardDraft::default()
            },
            // Gladion's Final Battle
            "77" => CardDraft {
                with_predicates: Some(gladions_final_battle),
                ..CardDraft::default()
            },
            // Gwynn
            "78" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::NonRuleBoxCreature,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::NonRuleBoxCreature,
                        1,
                        2,
                        PickDest::ActorDiscard,
                        false,
                    );
                    b.draw_per_last_count(3);
                })?),
                ..CardDraft::default()
            },
            // Shadowy Darkness Energy
            "83" => energy(EnergyProvision::ElementBenchDamageShield(Darkness)),
            // Voltaic Lightning Energy
            "84" => energy(EnergyProvision::ElementActiveDamageBonus {
                element: Lightning,
                amount: 20,
            }),
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// "Prevent all effects of your opponent's Pokémon's attacks and Abilities done to
/// this Pokémon. (Damage is not an effect.)"
const HIDE_N_SNEAK: PassiveEffect = PassiveEffect::PreventOppAttackAndAbilityEffects;

/// Every element a non-Darkness creature can have.
const NON_DARKNESS: [Element; 9] = [
    Element::Colorless,
    Element::Grass,
    Element::Fire,
    Element::Water,
    Element::Lightning,
    Element::Psychic,
    Element::Fighting,
    Element::Metal,
    Element::Dragon,
];

/// Creatures with Hide 'n' Sneak in the Sinistcha owner's discard pile.
const SIX_HIDE_N_SNEAK_IN_DISCARD: Condition = Condition::HasZoneMatching {
    seat: RelSeat::Actor,
    zone: PickZone::Discard,
    filter: CardFilter::HasTrait(TRAIT_HIDE_N_SNEAK),
    min: 6,
};

const fn active_is(seat: prizeline_core::RelSeat, element: Element) -> Condition {
    Condition::ActiveMatches {
        seat,
        filter: BoardFilter::HasElement(element),
    }
}

fn dark_bell(draft: CardDraft, preds: &mut Predicates) -> Result<CardDraft, BuildError> {
    let mut unconfused = Vec::with_capacity(NON_DARKNESS.len());
    for e in NON_DARKNESS {
        unconfused.push(slot_pred(
            preds,
            SlotPred {
                position: SlotPosition::Active,
                element: Some(e),
                missing_condition_mask: COND_CONFUSED,
                ..SlotPred::default()
            },
        )?);
    }
    predicated_trainer(draft, preds, |b| {
        b.any_preconditions([Actor, Opponent].into_iter().flat_map(|seat| {
            unconfused
                .iter()
                .map(move |&filter| Condition::ActiveMatches { seat, filter })
        }));
        for seat in [Actor, Opponent] {
            b.unless(active_is(seat, Element::Darkness), |b| {
                b.apply_condition(seat, COND_CONFUSED);
            });
        }
    })
}

fn gladions_final_battle(
    draft: CardDraft,
    preds: &mut Predicates,
) -> Result<CardDraft, BuildError> {
    let no_rule_box = slot_pred(
        preds,
        SlotPred {
            rule_box: Some(false),
            ..SlotPred::default()
        },
    )?;
    predicated_trainer(draft, preds, |b| {
        b.precondition(Condition::HandSizeExactExcludingSelf(0))
            .add_turn_damage_boost(no_rule_box, BoardFilter::ActiveOnly, 80);
    })
}
