//! `PFL` — Phantasmal Flames: canonical printings, reprint aliases, and card authoring.

use super::shared::{ANY_AMOUNT, discarded, trainer};
use super::{CREATURE, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{AttackerAction, DamageScale, HostLockKind};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, Stage, TriggerKind,
};
use prizeline_dsl::{BuildError, CreatureStage, EffectCategory, ElementType, TrainerKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Charmander",
        canonical_set: "PFL",
        canonical_number: "11",
        element: Some(ElementType::Fire),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/11",
            "Retreats for free while no Energy is attached; one Fire pays for a 20-damage hit.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Charmeleon",
        canonical_set: "PFL",
        canonical_number: "12",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/12",
            "The evolution of Charmander needs one Fire for its 40-damage attack.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Charizard X ex",
        canonical_set: "PFL",
        canonical_number: "13",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 360,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/13",
            "Mega Evolution ex (three Prizes). Two Fire: the attacker may throw away any number of Fire-providing Energy cards from anywhere on its own board, scoring 90 per card thrown away.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Moltres",
        canonical_set: "PFL",
        canonical_number: "14",
        element: Some(ElementType::Fire),
        hp: 120,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:PFL/14; official-rulebook-2026-02",
            "Attack gains 90 against an opposing Active ex.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Oricorio ex",
        canonical_set: "PFL",
        canonical_number: "18",
        element: Some(ElementType::Fire),
        hp: 190,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/18",
            "ex (two Prizes). With a Fire Mega Evolution ex on its owner's board, its Ability may be used any number of times a turn to put one Basic Fire Energy from hand on a Benched Fire creature. Two Fire plus one more hit for 110.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mamoswine",
        canonical_set: "PFL",
        canonical_number: "25",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Water),
        hp: 180,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/25",
            "The first attack hits for 120, doubled if it removes a Stadium. The second hits for 200 and sheds attachments covering two Energy units.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Piplup",
        canonical_set: "PFL",
        canonical_number: "27",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:PFL/27; official-rulebook-2026-02",
            "Basic Water 70 HP; [C] search a Supporter, reveal, to hand, shuffle; [C][C] 20; weak Lightning, retreat 1",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Prinplup",
        canonical_set: "PFL",
        canonical_number: "28",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/28",
            "Stage 1 from Piplup, Water 100 HP. One-Colorless attack for a flat 20. Three-Colorless attack with no base damage that instead hits one opposing Benched creature for 70 (Weakness/Resistance never apply on the Bench). Weak Lightning, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Haunter",
        canonical_set: "PFL",
        canonical_number: "55",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/55",
            "One Darkness deals 40 damage to the defending Active with the usual type modifiers.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Gengar ex",
        canonical_set: "PFL",
        canonical_number: "56",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Darkness),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/56",
            "Mega ex (three Prizes), evolving from Haunter. While in play, an opposing ex that knocks out one of its owner's Darkness creatures with attack damage takes one Prize fewer; several copies still subtract only one. Two Darkness hit for 230, then one attached Energy must shift from the attacker to a Benched ally. Equivalent printings: https://limitlesstcg.com/cards/MEP/73, https://limitlesstcg.com/cards/ASC/125, https://limitlesstcg.com/cards/ASC/269, https://limitlesstcg.com/cards/ASC/284.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Carvanha",
        canonical_set: "PFL",
        canonical_number: "60",
        element: Some(ElementType::Darkness),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/60",
            "The attack deals 30 damage to the defending Active and 10 recoil damage to the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Sharpedo ex",
        canonical_set: "PFL",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 330,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/61",
            "Evolves from Carvanha and gives up three Prizes. The first attack hits for 70 and draws two cards. The second hits for 120, with a flat 150 bonus when the attacker has damage counters. Equivalent printings: https://limitlesstcg.com/cards/PFL/113 and https://limitlesstcg.com/cards/PFL/127.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Toxel",
        canonical_set: "PFL",
        canonical_number: "67",
        element: Some(ElementType::Darkness),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/67",
            "Recruit zero to two Basics from the deck to available Bench slots and randomize the deck after the search. A full Bench ends the attack before the search (https://asia.pokemon-card.com/my/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=31). The other attack hits for 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Toxtricity",
        canonical_set: "PFL",
        canonical_number: "68",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 140,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::PlaceDamageCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/68",
            "Once per turn per copy, search for a Basic Darkness Energy for a friendly Darkness bench occupant. Shuffle, then give the recipient two counters if an attachment succeeded. Its attack hits for 100.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Empoleon ex",
        canonical_set: "PFL",
        canonical_number: "70",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Metal),
        hp: 320,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/70",
            "Stage 2 ex from Prinplup, Metal 320 HP (2 prizes). Passive ability: every non-damage effect of the opponent's attacks on this creature is prevented. Two Metal plus one Colorless attack for 210; through the opponent's next turn the attacker takes 60 less attack damage after Weakness/Resistance. Weak Fire, resists Grass, retreat 2. Reprint https://limitlesstcg.com/cards/PFL/114 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Buneary",
        canonical_set: "PFL",
        canonical_number: "83",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/83",
            "One Colorless switches the attacker with a friendly Bench choice when available. Two Colorless deal 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Lopunny ex",
        canonical_set: "PFL",
        canonical_number: "84",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 330,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/84",
            "Stage 1 Colorless Mega ex from Buneary, 330 HP, Fighting weakness, retreat 1. One Colorless deals 60, or 230 if it moved from the Bench to the Active Spot this turn. Two Colorless deal 160 ignoring effects on the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Battle Cage",
        canonical_set: "PFL",
        canonical_number: "85",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::PreventBenchCounters],
        provenance: card_ref(
            "limitless:PFL/85; official-rulebook-2026-02",
            "Stadium: prevents opp attack/ability damage counters on either bench",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Blowtorch",
        canonical_set: "PFL",
        canonical_number: "86",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::EnergyRemoval],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/86",
            "Pay one Basic Fire Energy from hand. Remove one opposing attached Tool or Special Energy, or the current Stadium. Same mechanics: https://limitlesstcg.com/cards/PFL/117.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Dawn",
        canonical_set: "PFL",
        canonical_number: "87",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:PFL/87; official-rulebook-2026-02",
            "Search deck for up to 1 Basic, 1 Stage 1, and 1 Stage 2 Pokemon to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Firebreather",
        canonical_set: "PFL",
        canonical_number: "89",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/89",
            "Choose zero to seven Basic Fire Energy from the deck for the hand. Show each selection and shuffle after the search.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Jumbo Ice Cream",
        canonical_set: "PFL",
        canonical_number: "91",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/91",
            "Item: remove up to 80 damage from the player's own Active, only when that Active carries 3 or more Energy units (playable only if it is damaged). Reprint https://limitlesstcg.com/cards/CRI/109 shares this text.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Punk Helmet",
        canonical_set: "PFL",
        canonical_number: "92",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/PFL/92",
            "While a Darkness host sits in the Active spot and takes damage from an opposing attack, even a knockout, the attacker gets four damage counters.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Wondrous Patch",
        canonical_set: "PFL",
        canonical_number: "94",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/PFL/94",
            "A discarded basic Psychic Energy goes to a friendly Psychic creature on the Bench.",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PFL", "98", "PFL", "27"),
    alias("ASC", "125", "PFL", "56"),
    alias("ASC", "269", "PFL", "56"),
    alias("ASC", "284", "PFL", "56"),
    alias("MEP", "73", "PFL", "56"),
    alias("PFL", "113", "PFL", "61"),
    alias("PFL", "127", "PFL", "61"),
    alias("PFL", "114", "PFL", "70"),
    alias("PFL", "115", "PFL", "84"),
    alias("PFL", "128", "PFL", "84"),
    alias("PFL", "117", "PFL", "86"),
    alias("CRI", "109", "PFL", "91"),
    alias("PFL", "121", "PFL", "92"),
    alias("POR", "117", "PFL", "94"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickZone::Discard;
    use RelSeat::Actor;
    let fire = EnergyCost::single(Fire, 1, 0);
    let fire_mega = BoardFilter::HasTraitAndElement(TRAIT_MEGA, Fire);
    let one_dark = EnergyCost::single(Darkness, 1, 0);
    let dark2 = EnergyCost::single(Darkness, 2, 0);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Charmander
            "11" => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                passive: PassiveEffect::ZeroRetreatIfNoEnergy,
                attacks: vec![plain_attack(EnergyCost::single(Fire, 1, 0), 20)?],
                ..CardDraft::default()
            },
            // Charmeleon
            "12" => CardDraft {
                retreat: 2,
                weakness: Some(Element::Water),
                evolves_from: Some("Charmander"),
                attacks: vec![plain_attack(fire, 40)?],
                ..CardDraft::default()
            },
            // Mega Charizard X ex
            "13" => CardDraft {
                weakness: Some(Element::Water),
                retreat: 2,
                evolves_from: Some("Charmeleon"),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 0), 0, |b| {
                    b.discard_own_board_energy_filtered(
                        CardFilter::EnergyProviding(Fire),
                        BoardFilter::Any,
                        0,
                        ANY_AMOUNT,
                    )
                    .deal_scaled_damage(0, 90, DamageScale::LastCount, false);
                })?],
                ..CardDraft::default()
            },
            // Moltres
            "14" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                attacks: vec![attack(fire, 20, |b| {
                    b.if_else(
                        Condition::OppActiveHasRuleBox,
                        |b| {
                            b.deal_active_damage(110);
                        },
                        |b| {
                            b.deal_active_damage(20);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Oricorio ex
            "18" => {
                let bench_fire = BoardFilter::BenchOfElement(Fire);
                let basic_fire = CardFilter::BasicEnergyOfElement(Fire);
                CardDraft {
                    weakness: Some(Element::Water),
                    retreat: 1,
                    ability: Some(AbilityDraft {
                        named_group_bit: None,
                        unlimited_per_turn: true,
                        requires_opp_ko_last_turn: false,
                        program: prog(|b| {
                            b.preconditions([
                                Condition::HasBoardMatching {
                                    seat: RelSeat::Actor,
                                    filter: fire_mega,
                                },
                                Condition::HasBoardMatching {
                                    seat: RelSeat::Actor,
                                    filter: bench_fire,
                                },
                                Condition::HasZoneMatching {
                                    seat: RelSeat::Actor,
                                    zone: PickZone::Hand,
                                    filter: basic_fire,
                                    min: 1,
                                },
                            ]);
                            pick(
                                b,
                                PickZone::Hand,
                                basic_fire,
                                1,
                                1,
                                PickDest::AttachToMatchingActorSlots(bench_fire),
                                false,
                            );
                        })?,
                    }),
                    attacks: vec![plain_attack(EnergyCost::single(Fire, 2, 1), 110)?],
                    ..CardDraft::default()
                }
            }
            // Mamoswine
            "25" => CardDraft {
                evolves_from: Some("Piloswine"),
                weakness: Some(Metal),
                retreat: 4,
                attacks: vec![
                    attack(cost_c(3), 120, |b| {
                        b.if_else(
                            Condition::StadiumInPlay,
                            |b| {
                                b.deal_active_damage(240).discard_stadium();
                            },
                            |b| {
                                b.deal_active_damage(120);
                            },
                        );
                    })?,
                    attack(EnergyCost::single(Water, 1, 3), 200, |b| {
                        b.deal_active_damage(200).discard_host_energy_by_units(2);
                    })?,
                ],
                ..Default::default()
            },
            // Piplup
            "27" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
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
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            // Prinplup
            "28" => CardDraft {
                weakness: Some(Lightning),
                retreat: 2,
                evolves_from: Some("Piplup"),
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    attack(cost_c(3), 0, |b| {
                        b.bench_snipe_filtered(70, BoardFilter::BenchOnly, false, 1);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Haunter
            "55" => CardDraft {
                evolves_from: Some("Gastly"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(one_dark, 40)?],
                ..CardDraft::default()
            },
            // Mega Gengar ex
            "56" => CardDraft {
                evolves_from: Some("Haunter"),
                weakness: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::ReducePrizeTakenForFilter {
                    victim: BoardFilter::HasElement(Darkness),
                    attacker: BoardFilter::RuleBox,
                    non_stacking: true,
                },
                attacks: vec![attack(dark2, 230, |b| {
                    b.deal_active_damage(230).move_host_energy_to_bench(false);
                })?],
                ..CardDraft::default()
            },
            // Carvanha
            "60" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            // Mega Sharpedo ex
            "61" => CardDraft {
                weakness: Some(Grass),
                evolves_from: Some("Carvanha"),
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 70, |b| {
                        b.deal_active_damage(70).draw(Actor, 2);
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 0), 120, |b| {
                        b.if_else(
                            Condition::HostDamaged,
                            |b| {
                                b.deal_active_damage(270);
                            },
                            |b| {
                                b.deal_active_damage(120);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Toxel
            "67" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                        b.when(Condition::HasBenchSpace(Actor), |b| {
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
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 1, 1), 20)?,
                ],
                ..CardDraft::default()
            },
            // Toxtricity
            "68" => CardDraft {
                evolves_from: Some("Toxel"),
                weakness: Some(Fighting),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    let bench = BoardFilter::BenchOfElement(Darkness);
                    b.preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: bench,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergyOfElement(Darkness),
                        0,
                        1,
                        PickDest::AttachToMatchingActorSlots(bench),
                        true,
                    );
                    b.shuffle_deck(Actor).place_counters_on_selected_slot(2);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Darkness, 2, 1), 100)?],
                ..CardDraft::default()
            },
            // Empoleon ex
            "70" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                evolves_from: Some("Prinplup"),
                passive: PassiveEffect::PreventOppAttackEffects,
                attacks: vec![attack(EnergyCost::single(Metal, 2, 1), 210, |b| {
                    b.deal_active_damage(210)
                        .apply_host_lock(HostLockKind::ReduceDamageTaken(60), 2);
                })?],
                ..CardDraft::default()
            },
            // Buneary
            "83" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.switch_active(Actor);
                    })?,
                    plain_attack(cost_c(2), 20)?,
                ],
                ..CardDraft::default()
            },
            // Mega Lopunny ex
            "84" => CardDraft {
                evolves_from: Some("Buneary"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 60, |b| {
                        let boosted = b.declare_label();
                        let done = b.declare_label();
                        b.jump_if_to(Condition::HostMovedToActiveThisTurn, boosted)
                            .deal_active_damage(60)
                            .jump_to(done)
                            .bind_label(boosted)
                            .deal_active_damage(230)
                            .bind_label(done);
                    })?,
                    attack(cost_c(2), 160, |b| {
                        b.deal_active_damage_opts(160, true, true, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Battle Cage
            "85" => CardDraft {
                passive: PassiveEffect::PreventBenchCountersStadium,
                ..CardDraft::default()
            },
            // Blowtorch
            "86" => CardDraft {
                trainer: Some(prog(|b| {
                    let fire = CardFilter::BasicEnergyOfElement(Fire);
                    let tool = Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasTool,
                    };
                    let special = Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy { special_only: true },
                    };
                    let stadium = Condition::StadiumInPlay;
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: fire,
                        min: 1,
                    })
                    .any_preconditions([tool, special, stadium]);
                    pick(b, PickZone::Hand, fire, 1, 1, PickDest::ActorDiscard, false);
                    let remove_tool = b.declare_label();
                    let remove_energy = b.declare_label();
                    let remove_stadium = b.declare_label();
                    b.choose_mode_to_when(&[
                        (Some(tool), remove_tool),
                        (Some(special), remove_energy),
                        (Some(stadium), remove_stadium),
                    ])
                    .bind_label(remove_tool)
                    .discard_tools_range(Opponent, false, 1, 1)
                    .halt()
                    .bind_label(remove_energy)
                    .discard_opp_energy(true)
                    .halt()
                    .bind_label(remove_stadium)
                    .discard_stadium();
                })?),
                ..CardDraft::default()
            },
            // Dawn
            "87" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    for stage in [Stage::Basic, Stage::Stage1, Stage::Stage2] {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::StageCreature { stage },
                            0,
                            1,
                            PickDest::ActorHand,
                            true,
                        );
                    }
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Firebreather
            "89" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergyOfElement(Element::Fire),
                        0,
                        7,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(RelSeat::Actor);
                })?),
                ..CardDraft::default()
            },
            // Jumbo Ice Cream
            "91" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::DamagedActiveWithMinEnergy(3),
                    })
                    .heal_active(80);
                })?),
                ..CardDraft::default()
            },
            // Punk Helmet
            // The Tool rides along with its host, so the element test at dispatch reads the
            // damaged creature even after a knockout or an intervening switch.
            "92" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.when(Condition::HostHasElement(Element::Darkness), |b| {
                            b.act_on_attacker(AttackerAction::PlaceCounters(4));
                        });
                    },
                )?),
                ..CardDraft::default()
            },
            // Wondrous Patch
            "94" => trainer(|b| {
                let energy = CardFilter::BasicEnergyOfElement(Psychic);
                let host = BoardFilter::BenchOfElement(Psychic);
                b.preconditions([
                    discarded(energy, 1),
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: host,
                    },
                ]);
                pick(
                    b,
                    Discard,
                    energy,
                    1,
                    1,
                    PickDest::AttachToMatchingActorSlots(host),
                    false,
                );
            })?,
            _ => return Ok(None),
        }))
    };
    build().transpose()
}
