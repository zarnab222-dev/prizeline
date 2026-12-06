//! `POR` — Perfect Order: canonical printings, reprint aliases, and card authoring.

use super::shared::{ANY_AMOUNT, DURING_OPP_NEXT_TURN, trainer_draft};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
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
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind, VerifyError,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Scatterbug",
        canonical_set: "POR",
        canonical_number: "7",
        element: Some(ElementType::Grass),
        hp: 40,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/7",
            "One Grass deals 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Spewpa",
        canonical_set: "POR",
        canonical_number: "8",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[EffectCategory::CoinFlipChance],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/8",
            "One Grass flips for protection. Heads shields the attacker from opposing attack damage and effects through the opponent's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Vivillon",
        canonical_set: "POR",
        canonical_number: "9",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 120,
        categories: &[
            EffectCategory::HandShuffleDraw,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/9",
            "Each copy can bottom the opponent's nonempty hand in random order once per turn, then the opponent draws four. One Grass deals 60, or 120 with a Stadium.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dartrix",
        canonical_set: "POR",
        canonical_number: "11",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/11",
            "One Grass deals 20. Three Colorless deal 90 to a chosen opposing creature, then discard every Energy attached to the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Decidueye ex",
        canonical_set: "POR",
        canonical_number: "12",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 320,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/12",
            "Stage 2 Grass ex from Dartrix, 320 HP, Fire weakness, retreat 2. While the opponent holds exactly four cards its attacks ignore every Colorless in their costs. Grass plus three Colorless deal 240 and discard one Energy from the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Seel",
        canonical_set: "POR",
        canonical_number: "18",
        element: Some(ElementType::Water),
        hp: 80,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/18",
            "One Water pays for 10 damage. Two Water pay for 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dewgong",
        canonical_set: "POR",
        canonical_number: "19",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 130,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/19",
            "Evolves from Seel. Wash Out repeatedly moves one Water-providing Energy from a Benched ally to the owner's Active creature when a valid transfer exists. Two Water deal 60.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Staryu",
        canonical_set: "POR",
        canonical_number: "20",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/20",
            "Deals 20 for one Water and has Lightning weakness.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Starmie ex",
        canonical_set: "POR",
        canonical_number: "21",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 330,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/21",
            "Hits the Active for 120 and a single opposing Bench target for 50. Its 210 damage bypasses defensive effects, weakness and resistance.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Binacle",
        canonical_set: "POR",
        canonical_number: "42",
        element: Some(ElementType::Fighting),
        hp: 80,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/42",
            "One Fighting draws two from the owner's deck. Two Fighting instead deal 30 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Barbaracle",
        canonical_set: "POR",
        canonical_number: "43",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 130,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/43",
            "Each copy can attach one basic Fighting Energy from hand to a friendly Fighting creature once per turn. Its attack deals 80.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Zygarde ex",
        canonical_set: "POR",
        canonical_number: "47",
        element: Some(ElementType::Fighting),
        hp: 310,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/47",
            "Basic Fighting Mega ex, 310 HP, Grass weakness, retreat 2. Three Fighting deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn. Five Fighting flip once per opposing creature, dealing 150 on heads, with Weakness and Resistance only for the Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Gastly",
        canonical_set: "POR",
        canonical_number: "48",
        element: Some(ElementType::Darkness),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/48",
            "One Darkness buys a single flip. Only heads deals the printed 30 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Haunter",
        canonical_set: "POR",
        canonical_number: "49",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 100,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/49",
            "One Darkness adds three counters directly to the defending Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Skarmory ex",
        canonical_set: "POR",
        canonical_number: "55",
        element: Some(ElementType::Metal),
        hp: 260,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::BenchSnipeDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/55",
            "Basic Mega ex Metal 260 HP (3 prizes). Two Metal plus one Colorless attack: shuffle every Energy on the attacker into its owner's deck, then hit any one opposing creature for 220 (Weakness/Resistance only if that target is Active). Weak Lightning, resists Fighting, free retreat. Reprint https://limitlesstcg.com/cards/POR/106 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Honedge",
        canonical_set: "POR",
        canonical_number: "56",
        element: Some(ElementType::Metal),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/56",
            "Basic Metal 70 HP. One-Colorless attack for a flat 10. Weak Fire, resists Grass, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Doublade",
        canonical_set: "POR",
        canonical_number: "57",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Metal),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/57",
            "Two units pay for a voluntary simultaneous hand reveal. Each shown copy of Honedge, Doublade or Aegislash adds 60 damage and stays in hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Aegislash",
        canonical_set: "POR",
        canonical_number: "58",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Metal),
        hp: 150,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/58",
            "Three units pay for 80. One Metal plus three other units pay for 230 and prevent this attacker from attacking on its next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Meowth ex",
        canonical_set: "POR",
        canonical_number: "62",
        element: Some(ElementType::Colorless),
        hp: 170,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SelfBounceOrShuffle,
        ],
        provenance: card_ref(
            "limitless:POR/62; official-rulebook-2026-02",
            "On-bench named-group-limited Supporter search + self-bounce attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Crushing Hammer",
        canonical_set: "POR",
        canonical_number: "71",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::EnergyRemoval,
        ],
        provenance: card_ref(
            "limitless:POR/71; official-rulebook-2026-02",
            "Flip coin; on heads discard 1 Energy from 1 opponent Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Energy Search",
        canonical_set: "POR",
        canonical_number: "72",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/72",
            "Item: find up to one Basic Energy in the deck, show it, take it into hand, then randomize the deck. Equivalent printing: https://limitlesstcg.com/cards/SVI/172.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Judge",
        canonical_set: "POR",
        canonical_number: "76",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:POR/76; official-rulebook-2026-02",
            "Reset both hands to four; either player's remaining hand or deck can enable play.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lumiose City",
        canonical_set: "POR",
        canonical_number: "77",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/77",
            "Either player may use their turn's Stadium action to recruit a Basic into an open Bench slot. The search shuffles and ends the turn even on a miss.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Naveen",
        canonical_set: "POR",
        canonical_number: "79",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "limitless:POR/79; limitless:POR/112; official-rulebook-2026-02",
            "Supporter: before drawing you may discard any number of hand cards, then draw until you have 5 in hand; unusable if no card could be drawn this way (empty deck), and the discard must leave fewer than 5 so the draw is never empty",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Poké Pad",
        canonical_set: "POR",
        canonical_number: "81",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:POR/81; official-rulebook-2026-02",
            "Search deck for 1 non-Rule-Box Pokemon to hand and shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Pokémon Catcher",
        canonical_set: "POR",
        canonical_number: "82",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::CoinFlipChance, EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/82",
            "Needs an opposing Benched creature. On a heads flip the user promotes an opposing Benched creature of their choice; tails does nothing.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Rosa's Encouragement",
        canonical_set: "POR",
        canonical_number: "84",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:POR/84; official-rulebook-2026-02",
            "Playable only if more prizes than opp; attach up to 2 Basic Energy from discard to 1 Stage 2",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tarragon",
        canonical_set: "POR",
        canonical_number: "85",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/85",
            "Recover one to four cards from the public discard pile, combining Fighting creatures of any stage with basic Fighting Energy in any proportion.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Growing Grass Energy",
        canonical_set: "POR",
        canonical_number: "86",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Grass),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:POR/86; official-rulebook-2026-02",
            "Special Energy, provides [G]; a Grass host gets +20 max HP",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Rocky Fighting Energy",
        canonical_set: "POR",
        canonical_number: "87",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Fighting),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/POR/87; official-rulebook-2026-02",
            "Special Energy: provides [F] while attached to any creature; prevents all effects (not damage) of opposing attacks on a Fighting host",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Telepathic Psychic Energy",
        canonical_set: "POR",
        canonical_number: "88",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Psychic),
        categories: &[
            EffectCategory::SpecialEnergyAttachTrigger,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: card_ref(
            "limitless:POR/88; official-rulebook-2026-02",
            "Provides [P]; on attach from hand to [P] Pokemon, bench up to 2 Basic [P] from deck",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("POR", "100", "POR", "12"),
    alias("MEP", "71", "POR", "47"),
    alias("POR", "104", "POR", "47"),
    alias("POR", "120", "POR", "47"),
    alias("POR", "124", "POR", "47"),
    alias("POR", "106", "POR", "55"),
    alias("MEP", "67", "POR", "57"),
    alias("POR", "98", "POR", "57"),
    alias("SVI", "168", "POR", "71"),
    alias("SVI", "172", "POR", "72"),
    alias("DRI", "167", "POR", "76"),
    alias("DRI", "222", "POR", "76"),
    alias("PAF", "228", "POR", "76"),
    alias("SVI", "176", "POR", "76"),
    alias("POR", "112", "POR", "79"),
    alias("SVI", "187", "POR", "82"),
    alias("DLR", "133", "POR", "86"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use RelSeat::{Actor, Opponent};
    let water = EnergyCost::single(Water, 1, 0);
    let one_dark = EnergyCost::single(Darkness, 1, 0);
    let grass = EnergyCost::single(Grass, 1, 0);
    let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
        b.deal_active_damage(damage)
            .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Scatterbug
            "7" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(grass, 20)?],
                ..CardDraft::default()
            },
            // Spewpa
            "8" => CardDraft {
                evolves_from: Some("Scatterbug"),
                weakness: Some(Fire),
                retreat: 3,
                attacks: vec![attack(grass, 0, |b| {
                    b.on_heads(|b| {
                        b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                    });
                })?],
                ..CardDraft::default()
            },
            // Vivillon
            "9" => CardDraft {
                evolves_from: Some("Spewpa"),
                weakness: Some(Fire),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HandNonEmpty(Opponent))
                        .shuffle_hand_to_bottom_deck(Opponent)
                        .when(Condition::LastCountPositive, |b| {
                            b.draw(Opponent, 4);
                        });
                })?),
                attacks: vec![attack(grass, 60, |b| {
                    b.if_else(
                        Condition::StadiumInPlay,
                        |b| {
                            b.deal_active_damage(120);
                        },
                        |b| {
                            b.deal_active_damage(60);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Dartrix
            "11" => CardDraft {
                evolves_from: Some("Rowlet"),
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Decidueye ex
            "12" => CardDraft {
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
            ),
            // Seel
            "18" => CardDraft {
                weakness: Some(Lightning),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Dewgong
            "19" => CardDraft {
                evolves_from: Some("Seel"),
                weakness: Some(Element::Lightning),
                retreat: 2,
                ability: Some(AbilityDraft {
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
                }),
                attacks: vec![plain_attack(EnergyCost::single(Water, 2, 0), 60)?],
                ..CardDraft::default()
            },
            // Staryu
            "20" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![plain_attack(water, 20)?],
                ..CardDraft::default()
            },
            // Mega Starmie ex
            "21" => CardDraft {
                evolves_from: Some("Staryu"),
                weakness: Some(Lightning),
                retreat: 2,
                attacks: vec![
                    attack(water, 120, |b| {
                        b.deal_active_damage(120).bench_snipe_filtered(
                            50,
                            BoardFilter::BenchOnly,
                            false,
                            1,
                        );
                    })?,
                    attack(cost_c(3), 210, |b| {
                        b.deal_raw_active_damage(210, true);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Binacle
            "42" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Fighting, 1, 0), 0, |b| {
                        b.draw(Actor, 2);
                    })?,
                    plain_attack(EnergyCost::single(Fighting, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Barbaracle
            "43" => CardDraft {
                evolves_from: Some("Binacle"),
                weakness: Some(Grass),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 2, 1), 80)?],
                ..CardDraft::default()
            },
            // Mega Zygarde ex
            "47" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Gastly
            "48" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(one_dark, 30, |b| {
                    let done = b.declare_label();
                    b.flip_coin_jump_to(done)
                        .deal_active_damage(30)
                        .bind_label(done);
                })?],
                ..CardDraft::default()
            },
            // Haunter
            "49" => CardDraft {
                evolves_from: Some("Gastly"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(one_dark, 0, |b| {
                    b.place_counters_on_seat_active(Opponent, 3);
                })?],
                ..CardDraft::default()
            },
            // Mega Skarmory ex
            "55" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::single(Metal, 2, 1), 220, |b| {
                    b.bench_snipe_damage(220).move_host_energy(
                        0,
                        u8::MAX,
                        CardFilter::AnyEnergy,
                        false,
                        true,
                    );
                })?],
                ..CardDraft::default()
            },
            // Honedge
            "56" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![plain_attack(cost_c(1), 10)?],
                ..CardDraft::default()
            },
            // Doublade
            "57" => CardDraft {
                evolves_from: Some("Honedge"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                with_predicates: Some(add_weaponized_swords),
                ..Default::default()
            },
            // Aegislash
            "58" => CardDraft {
                evolves_from: Some("Doublade"),
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 3,
                attacks: vec![
                    plain_attack(cost_c(3), 80)?,
                    attack(EnergyCost::single(Metal, 1, 3), 230, |b| {
                        b.deal_active_damage(230)
                            .apply_host_lock(HostLockKind::CantAttack, 3);
                    })?,
                ],
                ..Default::default()
            },
            // Meowth ex
            "62" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                trigger: Some(trigger(TriggerKind::OnBenchFromHand, true, Some(1), |b| {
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
                })?),
                attacks: vec![attack(cost_c(3), 60, |b| {
                    b.deal_active_damage(60).bounce_or_shuffle_host(false);
                })?],
                ..CardDraft::default()
            },
            // Crushing Hammer
            "71" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy {
                            special_only: false,
                        },
                    })
                    .on_heads(|b| {
                        b.discard_opp_energy(false);
                    });
                })?),
                ..CardDraft::default()
            },
            // Energy Search
            "72" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Judge
            "76" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Lumiose City
            "77" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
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
                })?),
                ..Default::default()
            },
            // Naveen
            "79" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Poké Pad
            "81" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Pokémon Catcher
            "82" => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Opponent))
                    .on_heads(|b| {
                        b.switch_active(Opponent);
                    });
            })?,
            // Rosa's Encouragement
            "84" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Tarragon
            "85" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Growing Grass Energy
            "86" => CardDraft {
                passive: PassiveEffect::MaxHpBonusIfElement {
                    element: Grass,
                    amount: 20,
                },
                ..CardDraft::default()
            },
            // Rocky Fighting Energy
            "87" => CardDraft {
                passive: PassiveEffect::PreventOppAttackEffectsIfElement { element: Fighting },
                ..CardDraft::default()
            },
            // Telepathic Psychic Energy
            "88" => CardDraft {
                trigger: Some(trigger(TriggerKind::OnAttachFromHand, false, None, |b| {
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
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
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
    let species_any = ["Honedge", "Doublade", "Aegislash"].map(|name| {
        Some(
            crate::worlds_2026::card_def_id(name)
                .expect("registered sword evolution line")
                .0
                + 1,
        )
    });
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
