//! `ASC` — Ascended Heroes: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    ANY_AMOUNT, BASIC_LIGHTNING, THROUGH_NEXT_OPPOSING_TURN, UNTIL_END_OF_NEXT_OWN_TURN, creature,
    energy, trainer,
};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog};
use crate::traits::{TRAIT_HOP, TRAIT_MEGA, TRAIT_N, TRAIT_TEAM_ROCKET, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotTarget};
use prizeline_core::spec::{CostScope, EnergyProvision};
use prizeline_core::{
    BoardFilter, COND_ASLEEP, COND_PARALYZED, CardFilter, Condition, EffectKind, Element,
    EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, ProgramBuilder, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Chikorita",
        canonical_set: "ASC",
        canonical_number: "8",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/8",
            "One Colorless reduces the defender's outgoing damage by 20 on its next turn. Two Grass deal 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Bayleef",
        canonical_set: "ASC",
        canonical_number: "9",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/9",
            "Two Grass units pay for a 60-damage attack.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Meganium ex",
        canonical_set: "ASC",
        canonical_number: "10",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 360,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/10",
            "Three Colorless pay for 70 damage plus 50 per Grass unit on the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Budew",
        canonical_set: "ASC",
        canonical_number: "16",
        element: Some(ElementType::Grass),
        hp: 30,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:ASC/16; official-rulebook-2026-02",
            "Zero-energy attack applying next-turn opponent Item lock",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Charmander",
        canonical_set: "ASC",
        canonical_number: "20",
        element: Some(ElementType::Fire),
        hp: 80,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/20",
            "Fire Claws hits for 30 with one Fire and one additional Energy.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Charizard Y ex",
        canonical_set: "ASC",
        canonical_number: "22",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 360,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/22",
            "Mega Evolution ex (three Prizes). Two Fire plus one more: pay three Energy units off the attacker, then hit any single opposing creature for 280; Weakness and Resistance only count against the Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Psyduck",
        canonical_set: "ASC",
        canonical_number: "39",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:ASC/39; official-rulebook-2026-02",
            "Suppress self-knockout abilities on both sides of the field.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Snorunt",
        canonical_set: "ASC",
        canonical_number: "46",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/46",
            "Deals 10 for one Water and has Metal weakness.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Froslass ex",
        canonical_set: "ASC",
        canonical_number: "47",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 310,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/47",
            "Scales by 50 per opposing hand card. Its other attack deals 150 and inflicts Sleep.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Regice ex",
        canonical_set: "ASC",
        canonical_number: "48",
        element: Some(ElementType::Water),
        hp: 230,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/48",
            "The first attack attaches up to two Basic Water Energy cards from discard onto itself. The second deals 140, discards two Energy units from itself, and leaves the opposing Active Paralyzed.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tynamo",
        canonical_set: "ASC",
        canonical_number: "59",
        element: Some(ElementType::Lightning),
        hp: 40,
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/59",
            "Hold Still removes one damage counter from the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Eelektrik",
        canonical_set: "ASC",
        canonical_number: "60",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 90,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/60",
            "Dynamotor recovers one discarded Basic Lightning onto a friendly reserve. Each copy can activate once per turn. Electric Ball hits for 50.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Eelektross ex",
        canonical_set: "ASC",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Lightning),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/61",
            "Two Lightning hit two different opposing creatures for 60 each (Weakness and Resistance only on the Active). Three Lightning deal 190, then the attacker may discard two Lightning Energy units from itself to Paralyze the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Stunfisk",
        canonical_set: "ASC",
        canonical_number: "62",
        element: Some(ElementType::Lightning),
        hp: 110,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/62",
            "One Lightning deals 30; the defender cannot retreat during the next opposing turn and takes 100 more attack damage, after Weakness and Resistance, during the attacker owner's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tapu Koko",
        canonical_set: "ASC",
        canonical_number: "67",
        element: Some(ElementType::Lightning),
        hp: 120,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/67",
            "One Lightning, usable on the first turn even when going first, discards the whole hand then draws five. Two Lightning plus Colorless deal 130 and discard two Energy units from the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Marill",
        canonical_set: "ASC",
        canonical_number: "83",
        element: Some(ElementType::Psychic),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/83",
            "Hide costs one Colorless and deals no damage; on heads the user is shielded from opposing attack damage and attack effects through the next opposing turn. Flop costs Psychic plus Colorless for 20. Metal weakness, retreat 1.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Azumarill ex",
        canonical_set: "ASC",
        canonical_number: "84",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 270,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/84",
            "Evolves from Marill. Bubble Gathering repeatedly moves one Energy card from another friendly creature to this host when a valid transfer exists. Three Colorless deal 60 plus 40 per Psychic Energy unit attached to this host.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Phantump",
        canonical_set: "ASC",
        canonical_number: "95",
        element: Some(ElementType::Psychic),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/95",
            "Splashing Dodge hits for 10. Heads shields the attacker against opposing attack damage and effects through the next opposing turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Trevenant",
        canonical_set: "ASC",
        canonical_number: "96",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 140,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/96",
            "Stage 1 from Hop's Phantump. The one-Colorless attack hits for 30, or 130 when attack damage knocked out one of the user's Hop's creatures during the previous opposing turn. Psychic plus two Colorless hits for 90 and pins the defender in place through the next opposing turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Koraidon ex",
        canonical_set: "ASC",
        canonical_number: "121",
        element: Some(ElementType::Fighting),
        hp: 230,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/121; https://pkmncards.com/?s=koraidon+ex+ascended (tags: ex, Tera; no Ancient)",
            "Basic Fighting Tera ex, 230 HP, weak Psychic, retreat 2; the Tera rule shields it from all attack damage while Benched. [F][C] deals 50, or 170 when one of the attacker's creatures was Knocked Out by attack damage during the opponent's previous turn. [F][F][C] deals 200 and this creature cannot use that same attack during its owner's next turn. No other English printing.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Honchkrow",
        canonical_set: "ASC",
        canonical_number: "127",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 130,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/127",
            "Rocket Feathers throws away any number of Team Rocket Supporters from the hand and hits for 60 per card thrown away. Hammer In is a flat 100.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Fezandipiti ex",
        canonical_set: "ASC",
        canonical_number: "142",
        element: Some(ElementType::Darkness),
        hp: 210,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::DrawCards, EffectCategory::BenchSnipeDamage],
        provenance: card_ref(
            "limitless:ASC/142; official-rulebook-2026-02",
            "Last-turn-KO gated named-group draw 3 + 100 snipe to any opp slot",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dratini",
        canonical_set: "ASC",
        canonical_number: "150",
        element: Some(ElementType::Dragon),
        hp: 80,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/150",
            "Headbutt hits for 30 with one Water and one Lightning.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dragonair",
        canonical_set: "ASC",
        canonical_number: "151",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Dragon),
        hp: 100,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/151",
            "Each energized copy can search once per turn, showing the Evolution it takes into hand before shuffling. Tail Snap hits for 60.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Dragonite ex",
        canonical_set: "ASC",
        canonical_number: "152",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Dragon),
        hp: 370,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/152",
            "Each copy can bring a friendly Bench member forward once per turn, including itself. Its attack hits for 330 before the attacker sheds two Energy units.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Zekrom",
        canonical_set: "ASC",
        canonical_number: "155",
        element: Some(ElementType::Dragon),
        hp: 130,
        trait_mask: TRAIT_N,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/ASC/155",
            "The first attack bypasses effects on the defender. Using the second prevents either attack on the next friendly turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Audino ex",
        canonical_set: "ASC",
        canonical_number: "172",
        element: Some(ElementType::Colorless),
        hp: 270,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/172",
            "First attack: all three coins resolve before one hidden deck search for at most two basic Energy per heads, each attached to any friendly creature; the deck is randomized afterwards on every coin outcome. Second attack: 20 base plus 80 per Energy unit on the opposing Active. Mega rule box gives up three Prizes. Equivalent printing: https://limitlesstcg.com/cards/ASC/253.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Air Balloon",
        canonical_set: "ASC",
        canonical_number: "181",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:ASC/181; official-rulebook-2026-02",
            "Tool reducing attached Pokemon Retreat Cost by 2",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Canari",
        canonical_set: "ASC",
        canonical_number: "185",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/185",
            "Playing it requires discarding one other hand card as a cost, paid first. Then publicly fetch zero to four Lightning creatures from the deck and randomize it. Equivalent printings: https://limitlesstcg.com/cards/ASC/257 and https://limitlesstcg.com/cards/ASC/291.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Night Stretcher",
        canonical_set: "ASC",
        canonical_number: "196",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:ASC/196; official-rulebook-2026-02",
            "Recover 1 Pokemon or Basic Energy from discard to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Nighttime Mine",
        canonical_set: "ASC",
        canonical_number: "197",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/197",
            "While this Stadium is in play, attacks of every Tera creature on both sides need one additional Colorless Energy.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Tool Scrapper",
        canonical_set: "ASC",
        canonical_number: "212",
        trainer_kind: Some(TrainerKind::Item),
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/212",
            "Discard one or two attached Tools across either player's board. The minimum of one is confirmed by the card-specific example in rule D-05 (https://trainers-asia.portal-pokemon.com/sg/wp-content/uploads/sites/6/2025/10/EN_advanced_manual-2025.pdf#page=41). Equivalent printings: https://limitlesstcg.com/cards/DRX/116, https://limitlesstcg.com/cards/RCL/168, https://limitlesstcg.com/cards/RCL/208, https://limitlesstcg.com/cards/WHT/85, and https://limitlesstcg.com/cards/CRI/115.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Prism Energy",
        canonical_set: "ASC",
        canonical_number: "216",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/ASC/216",
            "One unit: Colorless in general, but on a Basic host that single unit may stand in for any type. Same mechanics: https://limitlesstcg.com/cards/BLK/86.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "4", "ASC", "16"),
    alias("ASC", "226", "ASC", "39"),
    alias("MEP", "7", "ASC", "39"),
    alias("BLK", "30", "ASC", "59"),
    alias("BLK", "113", "ASC", "59"),
    alias("BLK", "31", "ASC", "60"),
    alias("BLK", "114", "ASC", "60"),
    alias("ASC", "266", "ASC", "61"),
    alias("ASC", "278", "ASC", "61"),
    alias("ASC", "232", "ASC", "83"),
    alias("ASC", "237", "ASC", "96"),
    alias("SFA", "38", "ASC", "142"),
    alias("MEP", "31", "ASC", "155"),
    alias("ASC", "253", "ASC", "172"),
    alias("ASC", "257", "ASC", "185"),
    alias("ASC", "291", "ASC", "185"),
    alias("SFA", "61", "ASC", "196"),
    alias("CRI", "115", "ASC", "212"),
    alias("DRX", "116", "ASC", "212"),
    alias("RCL", "168", "ASC", "212"),
    alias("RCL", "208", "ASC", "212"),
    alias("WHT", "85", "ASC", "212"),
    alias("BLK", "86", "ASC", "216"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::{ActorDiscard, ActorHand};
    use PickZone::{Deck, Hand};
    use RelSeat::Actor;
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let water = EnergyCost::single(Water, 1, 0);
    let dragon_cost = EnergyCost::dual(Water, 1, Lightning, 1, 0);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Chikorita
            "8" => CardDraft {
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.apply_host_lock(HostLockKind::OppOutgoingDamagePenalty(20), 2);
                    })?,
                    plain_attack(EnergyCost::single(Element::Grass, 2, 0), 30)?,
                ],
                ..base
            },
            // Bayleef
            "9" => CardDraft {
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?],
                ..fire_weak_creature(2, Some("Chikorita"))
            },
            // Mega Meganium ex
            "10" => CardDraft {
                attacks: vec![attack(cost_c(3), 70, |b| {
                    b.deal_scaled_damage(
                        70,
                        50,
                        DamageScale::HostEnergyOfElement(Some(Grass)),
                        false,
                    );
                })?],
                ..fire_weak_creature(2, Some("Bayleef"))
            },
            // Budew
            "16" => CardDraft {
                weakness: Some(Fire),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 10, |b| {
                    b.deal_active_damage(10)
                        .add_seat_lock(EffectKind::ItemLock, 2);
                })?],
                ..CardDraft::default()
            },
            // Charmander
            "20" => CardDraft {
                retreat: 1,
                weakness: Some(Element::Water),
                attacks: vec![plain_attack(EnergyCost::single(Element::Fire, 1, 1), 30)?],
                ..CardDraft::default()
            },
            // Mega Charizard Y ex
            "22" => CardDraft {
                weakness: Some(Element::Water),
                retreat: 1,
                evolves_from: Some("Charmeleon"),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 1), 280, |b| {
                    b.bench_snipe_filtered(280, BoardFilter::Any, false, 1)
                        .discard_host_energy_by_units(3);
                })?],
                ..CardDraft::default()
            },
            // Psyduck
            "39" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                passive: PassiveEffect::LockSelfKoAbilities,
                attacks: vec![plain_attack(cost_c(2), 20)?],
                ..CardDraft::default()
            },
            // Snorunt
            "46" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![plain_attack(water, 10)?],
                ..CardDraft::default()
            },
            // Mega Froslass ex
            "47" => CardDraft {
                evolves_from: Some("Snorunt"),
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(water, 0, |b| {
                        b.deal_scaled_damage(0, 50, DamageScale::HandSize(Opponent), false);
                    })?,
                    attack(EnergyCost::single(Water, 1, 2), 150, |b| {
                        b.deal_active_damage(150)
                            .apply_condition(Opponent, COND_ASLEEP);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Regice ex
            "48" => CardDraft {
                weakness: Some(Element::Metal),
                retreat: 3,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        pick(
                            b,
                            PickZone::Discard,
                            CardFilter::BasicEnergyOfElement(Water),
                            0,
                            2,
                            PickDest::AttachToHost,
                            true,
                        );
                    })?,
                    attack(EnergyCost::single(Water, 1, 3), 140, |b| {
                        b.deal_active_damage(140)
                            .discard_host_energy_by_units(2)
                            .apply_condition(Opponent, COND_PARALYZED);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Tynamo
            "59" => CardDraft {
                weakness: Some(Fighting),
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.heal_active(10);
                })?],
                ..CardDraft::default()
            },
            // Eelektrik
            "60" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Tynamo"),
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HasBenchCreature(Actor),
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Discard,
                            filter: BASIC_LIGHTNING,
                            min: 1,
                        },
                    ]);
                    pick(
                        b,
                        PickZone::Discard,
                        BASIC_LIGHTNING,
                        1,
                        1,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                        false,
                    );
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 2, 1), 50)?],
                ..CardDraft::default()
            },
            // Mega Eelektross ex
            "61" => CardDraft {
                evolves_from: Some("Eelektrik"),
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 2, 0), 0, |b| {
                        b.bench_snipe_filtered(60, BoardFilter::Any, false, 2);
                    })?,
                    attack(EnergyCost::single(Lightning, 3, 0), 190, |b| {
                        // Mode 0 declines; mode 1 (offered only with two Lightning units
                        // attached) pays the discard and Paralyzes the opposing Active.
                        let decline = b.declare_label();
                        let shock = b.declare_label();
                        let done = b.declare_label();
                        b.deal_active_damage(190)
                            .choose_mode_to_when(&[
                                (None, decline),
                                (
                                    Some(Condition::HostEnergyUnitsAtLeast {
                                        element: Some(Lightning),
                                        min: 2,
                                    }),
                                    shock,
                                ),
                            ])
                            .bind_label(decline)
                            .jump_to(done)
                            .bind_label(shock)
                            .discard_host_element_energy_by_units(2, Lightning)
                            .apply_condition(Opponent, COND_PARALYZED)
                            .bind_label(done);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Stunfisk
            "62" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
                    b.deal_active_damage(30)
                        .apply_host_lock(
                            HostLockKind::CantRetreatOppActive,
                            THROUGH_NEXT_OPPOSING_TURN,
                        )
                        .apply_slot_lock(
                            SlotTarget::OppActive,
                            HostLockKind::IncreaseDamageTaken(100),
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                })?],
                ..CardDraft::default()
            },
            // Tapu Koko
            "67" => {
                let mut fast_flight = attack(EnergyCost::single(Lightning, 1, 0), 0, |b| {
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
                    b.draw(Actor, 5);
                })?;
                fast_flight.usable_turn_one_going_first = true;
                CardDraft {
                    weakness: Some(Fighting),
                    retreat: 1,
                    attacks: vec![
                        fast_flight,
                        attack(EnergyCost::single(Lightning, 2, 1), 130, |b| {
                            b.deal_active_damage(130).discard_host_energy_by_units(2);
                        })?,
                    ],
                    ..CardDraft::default()
                }
            }
            // Marill
            "83" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.on_heads(|b| {
                            b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                        });
                    })?,
                    plain_attack(EnergyCost::single(Psychic, 1, 1), 20)?,
                ],
                ..CardDraft::default()
            },
            // Azumarill ex
            "84" => CardDraft {
                evolves_from: Some("Marill"),
                weakness: Some(Metal),
                retreat: 2,
                ability: Some(AbilityDraft {
                    named_group_bit: None,
                    unlimited_per_turn: true,
                    requires_opp_ko_last_turn: false,
                    program: prog(|b| {
                        let energy = CardFilter::AnyEnergy;
                        b.precondition(Condition::CanMoveEnergy {
                            src: BoardFilter::Any,
                            dst: BoardFilter::HostOnly,
                            energy,
                        })
                        .move_energy_between(
                            BoardFilter::Any,
                            BoardFilter::HostOnly,
                            energy,
                            1,
                        );
                    })?,
                }),
                attacks: vec![attack(cost_c(3), 60, |b| {
                    b.deal_scaled_damage(
                        60,
                        40,
                        DamageScale::HostEnergyOfElement(Some(Psychic)),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Hop's Phantump
            "95" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 10, |b| {
                    b.deal_active_damage(10).on_heads(|b| {
                        b.apply_host_lock(HostLockKind::PreventDamageAndEffects, 2);
                    });
                })?],
                ..CardDraft::default()
            },
            // Hop's Trevenant
            "96" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Hop's Phantump"),
                attacks: vec![
                    attack(cost_c(1), 30, |b| {
                        b.if_else(
                            Condition::OppAttackDamageKoLastTurnWithTrait(TRAIT_HOP),
                            |b| {
                                b.deal_active_damage(130);
                            },
                            |b| {
                                b.deal_active_damage(30);
                            },
                        );
                    })?,
                    attack(EnergyCost::single(Psychic, 1, 2), 90, |b| {
                        b.deal_active_damage(90).apply_host_lock(
                            HostLockKind::CantRetreatOppActive,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Koraidon ex
            "121" => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![
                    attack(
                        EnergyCost::single(Fighting, 1, 1),
                        ORICHALCUM_FANG_BASE,
                        |b| {
                            b.if_else(
                                Condition::OppAttackDamageKoLastTurn,
                                |b| {
                                    b.deal_active_damage(
                                        ORICHALCUM_FANG_BASE + ORICHALCUM_FANG_BONUS,
                                    );
                                },
                                |b| {
                                    b.deal_active_damage(ORICHALCUM_FANG_BASE);
                                },
                            );
                        },
                    )?,
                    attack(EnergyCost::single(Fighting, 2, 1), 200, |b| {
                        b.deal_active_damage(200).apply_host_lock(
                            HostLockKind::CantUseAttackSlot,
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Team Rocket's Honchkrow
            "127" => creature(
                Lightning,
                Some(Fighting),
                1,
                Some(MURKROW),
                vec![
                    attack(EnergyCost::colorless(2), 0, |b| {
                        pick(
                            b,
                            PickZone::Hand,
                            CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                            0,
                            ANY_NUMBER,
                            PickDest::ActorDiscard,
                            true,
                        );
                        b.deal_scaled_damage(0, 60, DamageScale::LastCount, false);
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 1, 2), 100)?,
                ],
            ),
            // Fezandipiti ex
            "142" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                ability: Some(ability(Some(0), true, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .draw(Actor, 3);
                })?),
                attacks: vec![attack(cost_c(3), 100, |b| {
                    b.bench_snipe_damage(100);
                })?],
                ..CardDraft::default()
            },
            // Dratini
            "150" => CardDraft {
                retreat: 2,
                attacks: vec![plain_attack(dragon_cost, 30)?],
                ..CardDraft::default()
            },
            // Dragonair
            "151" => CardDraft {
                retreat: 2,
                evolves_from: Some("Dratini"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostHasEnergy(Colorless))
                        .precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::EvolutionCreature,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(dragon_cost, 60)?],
                ..CardDraft::default()
            },
            // Mega Dragonite ex
            "152" => CardDraft {
                evolves_from: Some("Dragonair"),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HasBenchCreature(Actor))
                        .switch_active(Actor);
                })?),
                attacks: vec![attack(
                    EnergyCost::dual(Water, 1, Lightning, 2, 0),
                    330,
                    |b| {
                        b.deal_active_damage(330).discard_host_energy_by_units(2);
                    },
                )?],
                ..CardDraft::default()
            },
            // N's Zekrom
            "155" => CardDraft {
                retreat: 2,
                attacks: vec![
                    attack(cost_c(3), 70, |b| {
                        b.deal_scaled_damage(70, 0, DamageScale::None, true);
                    })?,
                    attack(EnergyCost::dual(Fire, 1, Lightning, 2, 1), 250, |b| {
                        b.deal_active_damage(250)
                            .apply_host_lock(HostLockKind::CantAttack, 3);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Mega Audino ex
            "172" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, kaleidowaltz)?,
                    attack(cost_c(3), 20, |b| {
                        b.deal_scaled_damage(20, 80, DamageScale::OppActiveAttachedEnergy, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Air Balloon
            "181" => CardDraft {
                passive: PassiveEffect::RetreatCostReduction { amount: 2 },
                ..CardDraft::default()
            },
            // Canari
            "185" => trainer(|b| {
                b.preconditions([
                    Condition::HasHandDiscardable(1),
                    Condition::DeckNonEmpty(Actor),
                ]);
                pick(b, Hand, CardFilter::Any, 1, 1, ActorDiscard, false);
                pick(
                    b,
                    Deck,
                    CardFilter::CreatureOfElement(Lightning),
                    0,
                    4,
                    ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            })?,
            // Night Stretcher
            "196" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::CreatureOrBasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::CreatureOrBasicEnergy,
                        1,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Nighttime Mine
            "197" => CardDraft {
                passive: PassiveEffect::AttackCostModifier {
                    scope: CostScope::Stadium(BoardFilter::Tera),
                    colorless_delta: 1,
                    any_type_reduction: 0,
                    ignore_colorless: false,
                },
                ..CardDraft::default()
            },
            // Tool Scrapper
            "212" => CardDraft {
                trainer: Some(prog(|b| {
                    b.any_preconditions([Actor, Opponent].map(|seat| {
                        Condition::HasBoardMatching {
                            seat,
                            filter: BoardFilter::HasTool,
                        }
                    }))
                    .discard_tools_range(Opponent, true, 1, 2);
                })?),
                ..CardDraft::default()
            },
            // Prism Energy
            "216" => energy(EnergyProvision::BasicHostAnyElement),
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Upper bound for "any number" of hand discards; the VM clamps it to the hand size.
const ANY_NUMBER: u8 = 60;

pub(super) const MURKROW: &str = "Team Rocket's Murkrow";

/// Orichalcum Fang base damage and its bonus after a Knock Out by attack damage.
const ORICHALCUM_FANG_BASE: u16 = 50;

const ORICHALCUM_FANG_BONUS: u16 = 120;

/// Three coins resolve first; a single search then takes up to two basic Energy per heads.
/// All tails performs neither search nor shuffle (official rulebook §E-19).
fn kaleidowaltz(b: &mut ProgramBuilder) {
    let [t, ht, tt, six, four, two, shuffle, done] = [(); 8].map(|()| b.declare_label());
    b.flip_coin_jump_to(t) // first coin
        .flip_coin_jump_to(ht)
        .flip_coin_jump_to(four) // H H T
        .jump_to(six) // H H H
        .bind_label(ht)
        .flip_coin_jump_to(two) // H T T
        .jump_to(four) // H T H
        .bind_label(t)
        .flip_coin_jump_to(tt)
        .flip_coin_jump_to(two) // T H T
        .jump_to(four) // T H H
        .bind_label(tt)
        .flip_coin_jump_to(done) // T T T: no search, no shuffle
        .jump_to(two); // T T H
    for (label, max) in [(six, 6), (four, 4), (two, 2)] {
        b.bind_label(label);
        pick(
            b,
            PickZone::Deck,
            CardFilter::BasicEnergy,
            0,
            max,
            PickDest::AttachToChosenActorSlots,
            false,
        );
        if max > 2 {
            b.jump_to(shuffle);
        }
    }
    b.bind_label(shuffle).shuffle_deck(Actor).bind_label(done);
}
