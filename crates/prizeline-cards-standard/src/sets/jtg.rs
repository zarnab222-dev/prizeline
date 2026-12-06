//! `JTG` — Journey Together: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    ACTIVE_EX, BASIC, BASIC_LIGHTNING, UNTIL_END_OF_NEXT_OWN_TURN, checked, opp_has,
    predicate_draft, slot_pred, trainer, trainer_draft,
};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_HOP, TRAIT_IONO, TRAIT_LILLIE, TRAIT_N};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::Opponent;
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::{
    BoardFilter, COND_BURNED, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest,
    PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Blaziken ex",
        canonical_set: "JTG",
        canonical_number: "24",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 320,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:JTG/24; official-rulebook-2026-02",
            "Recover a basic Energy onto any ally; the attack locks its user on its next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Volcanion ex",
        canonical_set: "JTG",
        canonical_number: "31",
        element: Some(ElementType::Fire),
        hp: 220,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ApplySpecialCondition,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/31",
            "Each Active copy can burn the defender once per turn. Its attack hits for 160 before transferring one of its Energy to its owner's Bench.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iono's Voltorb",
        canonical_set: "JTG",
        canonical_number: "47",
        element: Some(ElementType::Lightning),
        hp: 70,
        trait_mask: TRAIT_IONO,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/47",
            "Two Colorless deal 20 plus 20 per Lightning Energy unit attached across the attacker owner's Iono's creatures.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tapu Koko ex",
        canonical_set: "JTG",
        canonical_number: "51",
        element: Some(ElementType::Lightning),
        hp: 200,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:JTG/51; official-rulebook-2026-02",
            "Basic Lightning ex, 200 HP, weak Fighting, free retreat; [L][C] does 60 plus 20 per creature on its owner's Bench",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iono's Tadbulb",
        canonical_set: "JTG",
        canonical_number: "52",
        element: Some(ElementType::Lightning),
        hp: 60,
        trait_mask: TRAIT_IONO,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/52",
            "Tiny Charge hits for 30 and costs one Lightning plus one Colorless.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iono's Bellibolt ex",
        canonical_set: "JTG",
        canonical_number: "53",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 280,
        prize_value: 2,
        trait_mask: TRAIT_IONO,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/53",
            "Stage 1 ex from Iono's Tadbulb. Ability with no per-turn cap moves one Basic Lightning from hand onto any Iono's creature of the owner. Three Lightning plus one Colorless hits for 230 and the user cannot attack on its next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iono's Wattrel",
        canonical_set: "JTG",
        canonical_number: "54",
        element: Some(ElementType::Lightning),
        hp: 60,
        trait_mask: TRAIT_IONO,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/54",
            "Quick Attack resolves one damage hit, 30 on heads or 10 on tails.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iono's Kilowattrel",
        canonical_set: "JTG",
        canonical_number: "55",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 120,
        trait_mask: TRAIT_IONO,
        categories: &[
            EffectCategory::EnergyRemoval,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/55",
            "Flashing Draw spends one Basic Lightning attached to its user to refill the hand to six. Each copy can use it once per turn. Mach Bolt hits for 70.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lillie's Clefairy ex",
        canonical_set: "JTG",
        canonical_number: "56",
        element: Some(ElementType::Psychic),
        hp: 190,
        prize_value: 2,
        trait_mask: TRAIT_LILLIE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/56",
            "Its continuous ability changes opposing Dragons' Weakness to Psychic. Its attack deals 20 plus 20 for every occupied Bench slot across both sides.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lillie's Cutiefly",
        canonical_set: "JTG",
        canonical_number: "66",
        element: Some(ElementType::Psychic),
        hp: 30,
        trait_mask: TRAIT_LILLIE,
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/66",
            "Basic Psychic owner-trait creature, 30 HP, Metal weakness, free retreat. One Psychic removes 10 damage from the attacker; no damage dealt.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lillie's Ribombee",
        canonical_set: "JTG",
        canonical_number: "67",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 70,
        trait_mask: TRAIT_LILLIE,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/67",
            "Evolves from Lillie's Cutiefly. On evolving from hand its owner may reveal the opposing hand and move any Basic creatures there onto the opposing Bench. One Psychic deals 50. Equivalent printings: https://limitlesstcg.com/cards/SVP/183, https://limitlesstcg.com/cards/JTG/164.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Swinub",
        canonical_set: "JTG",
        canonical_number: "77",
        element: Some(ElementType::Fighting),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/77",
            "Basic Fighting 70 HP. One-Colorless attack with no damage: bench up to 2 Basic creatures found in the deck, then shuffle (skipped entirely with a full Bench or an empty deck). One-Fighting attack for a flat 10. Weak Grass, no Resistance, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Piloswine",
        canonical_set: "JTG",
        canonical_number: "78",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/78",
            "Stage 1 from Swinub, Fighting 100 HP. One-Colorless attack for a flat 20; two-Fighting attack for a flat 50. Weak Grass, no Resistance, retreat 3.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mamoswine ex",
        canonical_set: "JTG",
        canonical_number: "79",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fighting),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/79",
            "Stage 2 ex from Piloswine, Fighting 340 HP. Per-copy once-per-turn ability: tutor one creature card from the deck, reveal it, take it into hand, shuffle. Two-Fighting attack for 180 plus 40 per Stage 2 creature on the attacker's own Bench. Weak Grass, no Resistance, retreat 4.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Purrloin",
        canonical_set: "JTG",
        canonical_number: "96",
        element: Some(ElementType::Darkness),
        hp: 70,
        trait_mask: TRAIT_N,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::OpponentHandRevealDiscard,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/96",
            "After dealing 30, reveal the opposing hand. The attacking player selects one card to place beneath the opponent's deck.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Zorua",
        canonical_set: "JTG",
        canonical_number: "97",
        element: Some(ElementType::Darkness),
        hp: 70,
        trait_mask: TRAIT_N,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/JTG/97",
            "One Darkness pays for a 20-damage attack.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Zoroark ex",
        canonical_set: "JTG",
        canonical_number: "98",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 2,
        trait_mask: TRAIT_N,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/98",
            "Each copy can pay one hand card for two draws once per turn. The two-Darkness attack executes a printed attack of a friendly Benched N's creature with Zoroark as attacker. Reprints: https://limitlesstcg.com/cards/JTG/175 https://limitlesstcg.com/cards/JTG/185 https://limitlesstcg.com/cards/JTG/189 https://limitlesstcg.com/cards/ASC/137 https://limitlesstcg.com/cards/ASC/286.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Magearna",
        canonical_set: "JTG",
        canonical_number: "107",
        element: Some(ElementType::Metal),
        hp: 90,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/107",
            "While this host is Active, each Energy card attached from its controller's hand heals the recipient by 90. One unit pays for 20 damage followed by a two-card draw.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Zacian ex",
        canonical_set: "JTG",
        canonical_number: "111",
        element: Some(ElementType::Metal),
        hp: 230,
        prize_value: 2,
        trait_mask: TRAIT_HOP,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/111",
            "Basic ex. The one-Colorless strike hits the defender for 30 and one opposing reserve for 30 without Weakness or Resistance. The three-Metal-plus-one strike hits for 240 and is unusable on the user's following turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "N's Reshiram",
        canonical_set: "JTG",
        canonical_number: "116",
        element: Some(ElementType::Dragon),
        hp: 130,
        trait_mask: TRAIT_N,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/116",
            "The first attack converts each damage counter on the attacker into 20 base damage. The second hits for a fixed 170.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Snorlax",
        canonical_set: "JTG",
        canonical_number: "117",
        element: Some(ElementType::Colorless),
        hp: 150,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/117",
            "Continuous ability: the owner's Hop's attackers add 30 against the opposing Active before Weakness and Resistance, and extra copies add nothing more. Three Colorless hits for 140 with 80 recoil.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dunsparce",
        canonical_set: "JTG",
        canonical_number: "120",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:JTG/120; official-rulebook-2026-02",
            "Self-switch attack and vanilla attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dudunsparce ex",
        canonical_set: "JTG",
        canonical_number: "121",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 270,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:JTG/121; official-rulebook-2026-02",
            "First attack counts opposing ex in play; second bypasses defensive effects.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Wooloo",
        canonical_set: "JTG",
        canonical_number: "135",
        element: Some(ElementType::Colorless),
        hp: 70,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/135",
            "Smash Kick costs three Colorless and hits the defender for 50.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Dubwool",
        canonical_set: "JTG",
        canonical_number: "136",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 120,
        trait_mask: TRAIT_HOP,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/136",
            "Defiant Horn lets the evolving player promote an opposing reserve when evolving from hand. Headbutt hits for 80.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hop's Cramorant",
        canonical_set: "JTG",
        canonical_number: "138",
        element: Some(ElementType::Colorless),
        hp: 110,
        trait_mask: TRAIT_HOP,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/138",
            "Fickle Spitting deals 120 damage only when the opponent has three or four prizes left.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Black Belt's Training",
        canonical_set: "JTG",
        canonical_number: "143",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/143",
            "For the rest of this turn the user's attacks deal 40 extra damage to an opposing Active ex (V creatures excluded), added before Weakness/Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Brock's Scouting",
        canonical_set: "JTG",
        canonical_number: "146",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/JTG/146",
            "The deck search retrieves up to two Basics or a single Evolution. Show successful picks before shuffling.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hop's Bag",
        canonical_set: "JTG",
        canonical_number: "147",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/147",
            "Item: bench zero to two Basic Hop's creatures found in the deck, then shuffle.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hop's Choice Band",
        canonical_set: "JTG",
        canonical_number: "148",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/148",
            "Tool: a Hop's host pays one fewer Colorless for its attacks and adds 30 against the opposing Active before Weakness and Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Levincia",
        canonical_set: "JTG",
        canonical_number: "150",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/150",
            "The turn player can activate the Stadium once to recover one or two discarded Basic Lightning cards into hand.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lillie's Pearl",
        canonical_set: "JTG",
        canonical_number: "151",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/151",
            "Reduce the opponent's Prize award by one when their attack damage KOs the attached creature and it bears Lillie's affiliation.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "N's Castle",
        canonical_set: "JTG",
        canonical_number: "152",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/JTG/152",
            "A creature bearing the N affiliation retreats freely on either side.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "N's PP Up",
        canonical_set: "JTG",
        canonical_number: "153",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/153",
            "Move one Basic Energy from your discard pile to a Pokémon with the N trait on your Bench. Equivalent printings: https://limitlesstcg.com/cards/ASC/195 and https://limitlesstcg.com/cards/ASC/262.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Postwick",
        canonical_set: "JTG",
        canonical_number: "154",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/154",
            "Stadium: every Hop's attacker on either side adds 30 against the opposing Active before Weakness and Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Redeemable Ticket",
        canonical_set: "JTG",
        canonical_number: "156",
        trainer_kind: Some(TrainerKind::Item),
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/156",
            "Randomize the remaining prizes as a group below the deck, then rebuild the same number of face-down prizes from the top.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Ruffian",
        canonical_set: "JTG",
        canonical_number: "157",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::EnergyRemoval],
        provenance: verified(
            "https://limitlesstcg.com/cards/JTG/157",
            "Pick one opposing creature carrying a Tool or a Special Energy; discard one Tool and one Special Energy from that same creature, as much as it has (both must come from one creature).",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Spiky Energy",
        canonical_set: "JTG",
        canonical_number: "159",
        energy_kind: Some(EnergyKind::Special),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:JTG/159; official-rulebook-2026-02",
            "Special Energy, provides [C]; when its Active host is damaged by an opposing attack (even if knocked out), 2 counters on the attacker",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("ASC", "70", "JTG", "53"),
    alias("ASC", "279", "JTG", "53"),
    alias("JTG", "172", "JTG", "53"),
    alias("JTG", "183", "JTG", "53"),
    alias("JTG", "188", "JTG", "53"),
    alias("SVP", "194", "JTG", "53"),
    alias("ASC", "71", "JTG", "54"),
    alias("ASC", "231", "JTG", "54"),
    alias("ASC", "72", "JTG", "55"),
    alias("JTG", "163", "JTG", "55"),
    alias("SVP", "182", "JTG", "55"),
    alias("ASC", "76", "JTG", "56"),
    alias("ASC", "280", "JTG", "56"),
    alias("JTG", "173", "JTG", "56"),
    alias("JTG", "184", "JTG", "56"),
    alias("SVP", "195", "JTG", "56"),
    alias("JTG", "164", "JTG", "67"),
    alias("SVP", "183", "JTG", "67"),
    alias("ASC", "136", "JTG", "97"),
    alias("SVP", "189", "JTG", "97"),
    alias("ASC", "137", "JTG", "98"),
    alias("ASC", "286", "JTG", "98"),
    alias("JTG", "175", "JTG", "98"),
    alias("JTG", "185", "JTG", "98"),
    alias("JTG", "189", "JTG", "98"),
    alias("JTG", "176", "JTG", "111"),
    alias("JTG", "186", "JTG", "111"),
    alias("SVP", "193", "JTG", "111"),
    alias("SVP", "184", "JTG", "117"),
    alias("JTG", "178", "JTG", "121"),
    alias("JTG", "170", "JTG", "135"),
    alias("ASC", "177", "JTG", "138"),
    alias("ASC", "255", "JTG", "143"),
    alias("JTG", "144", "JTG", "143"),
    alias("JTG", "145", "JTG", "143"),
    alias("PRE", "96", "JTG", "143"),
    alias("PRE", "97", "JTG", "143"),
    alias("PRE", "98", "JTG", "143"),
    alias("PRE", "99", "JTG", "143"),
    alias("SVP", "219", "JTG", "143"),
    alias("SVP", "220", "JTG", "143"),
    alias("JTG", "179", "JTG", "146"),
    alias("ASC", "195", "JTG", "153"),
    alias("ASC", "262", "JTG", "153"),
    alias("JTG", "181", "JTG", "157"),
    alias("JTG", "190", "JTG", "159"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::ActorHand;
    use PickZone::Deck;
    use RelSeat::{Actor, Opponent};
    let fire_colorless = EnergyCost::single(Fire, 1, 1);
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Blaziken ex
            "24" => CardDraft {
                evolves_from: Some("Combusken"),
                weakness: Some(Water),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![attack(fire_colorless, 200, |b| {
                    b.deal_active_damage(200)
                        .apply_host_lock(HostLockKind::CantAttack, 3);
                })?],
                ..CardDraft::default()
            },
            // Volcanion ex
            "31" => CardDraft {
                weakness: Some(Water),
                retreat: 3,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostIsActive)
                        .apply_condition(Opponent, COND_BURNED);
                })?),
                attacks: vec![attack(EnergyCost::single(Fire, 2, 1), 160, |b| {
                    b.deal_active_damage(160).move_host_energy_to_bench(false);
                })?],
                ..CardDraft::default()
            },
            // Iono's Voltorb
            "47" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(2), 20, |b| {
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
                })?],
                ..CardDraft::default()
            },
            // Tapu Koko ex
            "51" => CardDraft {
                weakness: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 1), 60, |b| {
                    b.deal_scaled_damage(
                        60,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Iono's Tadbulb
            "52" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 1, 1), 30)?],
                ..CardDraft::default()
            },
            // Iono's Bellibolt ex
            "53" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Iono's Tadbulb"),
                ability: Some(AbilityDraft {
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
                }),
                attacks: vec![attack(EnergyCost::single(Lightning, 3, 1), 230, |b| {
                    b.deal_active_damage(230)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            // Iono's Wattrel
            "54" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 10, |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(30);
                        },
                        |b| {
                            b.deal_active_damage(10);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            // Iono's Kilowattrel
            "55" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Iono's Wattrel"),
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Lightning, 1, 2), 70)?],
                ..CardDraft::default()
            },
            // Lillie's Clefairy ex
            "56" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                passive: PassiveEffect::OppWeaknessOverrideTo {
                    target_element: Dragon,
                    new_weakness: Psychic,
                },
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 1), 20, |b| {
                    b.deal_scaled_damage(20, 20, DamageScale::BothBenchCount, false);
                })?],
                ..CardDraft::default()
            },
            // Lillie's Cutiefly
            "66" => CardDraft {
                weakness: Some(Metal),
                retreat: 0,
                attacks: vec![attack(cost_p(), 0, |b| {
                    b.heal_active(10);
                })?],
                ..CardDraft::default()
            },
            // Lillie's Ribombee
            "67" => CardDraft {
                evolves_from: Some("Lillie's Cutiefly"),
                weakness: Some(Metal),
                retreat: 0,
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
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
                })?),
                attacks: vec![plain_attack(cost_p(), 50)?],
                ..CardDraft::default()
            },
            // Swinub
            "77" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Piloswine
            "78" => CardDraft {
                weakness: Some(Grass),
                retreat: 3,
                evolves_from: Some("Swinub"),
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    plain_attack(EnergyCost::single(Fighting, 2, 0), 50)?,
                ],
                ..CardDraft::default()
            },
            // Mamoswine ex
            "79" => CardDraft {
                weakness: Some(Grass),
                retreat: 4,
                evolves_from: Some("Piloswine"),
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![attack(EnergyCost::single(Fighting, 2, 0), 180, |b| {
                    // The attacker is this Stage 2 itself in the Active Spot, so counting every
                    // own Stage 2 in play counts it exactly once: 140 + 40 * (bench Stage 2 + 1)
                    // equals the printed 180 + 40 per benched Stage 2.
                    b.deal_scaled_damage(
                        140,
                        40,
                        DamageScale::BoardCount(Actor, BoardFilter::Stage2),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // N's Purrloin
            "96" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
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
                })?],
                ..CardDraft::default()
            },
            // N's Zorua
            "97" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::single(Darkness, 1, 0), 20)?],
                ..CardDraft::default()
            },
            // N's Zoroark ex
            "98" => CardDraft {
                evolves_from: Some("N's Zorua"),
                weakness: Some(Grass),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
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
                })?),
                attacks: vec![attack(EnergyCost::single(Darkness, 2, 0), 0, |b| {
                    b.copy_bench_attack(BoardFilter::BenchWithTrait(TRAIT_N));
                })?],
                ..CardDraft::default()
            },
            // Magearna
            "107" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 1,
                trigger: Some(trigger(
                    TriggerKind::OnOwnerAttachEnergyFromHand,
                    false,
                    None,
                    |b| {
                        b.precondition(Condition::HostIsActive)
                            .slot_op(SlotTarget::TriggerSubject, SlotAction::Heal(90));
                    },
                )?),
                attacks: vec![attack(cost_c(1), 20, |b| {
                    b.deal_active_damage(20).draw(Actor, 2);
                })?],
                ..Default::default()
            },
            // Hop's Zacian ex
            "111" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(cost_c(1), 30, |b| {
                        b.bench_snipe_filtered(30, BoardFilter::BenchOnly, false, 1)
                            .deal_active_damage(30);
                    })?,
                    attack(EnergyCost::single(Metal, 3, 1), 240, |b| {
                        b.deal_active_damage(240).apply_host_lock(
                            HostLockKind::CantUseAttackSlot,
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // N's Reshiram
            "116" => CardDraft {
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::dual(Fire, 1, Lightning, 1, 0), 0, |b| {
                        b.deal_scaled_damage(0, 20, DamageScale::HostDamageCounters, false);
                    })?,
                    plain_attack(EnergyCost::dual(Fire, 2, Lightning, 1, 1), 170)?,
                ],
                ..CardDraft::default()
            },
            // Hop's Snorlax
            "117" => CardDraft {
                weakness: Some(Fighting),
                retreat: 4,
                passive: PassiveEffect::DamageBoostForBoardFilter {
                    filter: BoardFilter::HasTrait(TRAIT_HOP),
                    amount: HOP_BOOST,
                    non_stacking: true,
                    both_players: false,
                },
                attacks: vec![attack(cost_c(3), 140, |b| {
                    b.deal_active_damage(140).self_attack_damage(80);
                })?],
                ..CardDraft::default()
            },
            // Dunsparce
            "120" => CardDraft {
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
            // Dudunsparce ex
            "121" => CardDraft {
                evolves_from: Some("Dunsparce"),
                weakness: Some(Fighting),
                retreat: 3,
                attacks: vec![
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
                ],
                ..CardDraft::default()
            },
            // Hop's Wooloo
            "135" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![plain_attack(cost_c(3), 50)?],
                ..CardDraft::default()
            },
            // Hop's Dubwool
            "136" => CardDraft {
                weakness: Some(Fighting),
                retreat: 2,
                evolves_from: Some("Hop's Wooloo"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                attacks: vec![plain_attack(cost_c(3), 80)?],
                ..CardDraft::default()
            },
            // Hop's Cramorant
            "138" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 120, |b| {
                    let hit = b.declare_label();
                    b.jump_if_to(Condition::OppPrizesEqual(3), hit)
                        .jump_if_to(Condition::OppPrizesEqual(4), hit)
                        .halt()
                        .bind_label(hit)
                        .deal_active_damage(120);
                })?],
                ..CardDraft::default()
            },
            // Black Belt's Training
            "143" => trainer_draft(|b| {
                b.add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 40);
            })?,
            // Brock's Scouting
            "146" => trainer(|b| {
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
            })?,
            // Hop's Bag
            "147" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Hop's Choice Band
            "148" => CardDraft {
                passive: PassiveEffect::HostAttackModifiersForTrait {
                    trait_mask: TRAIT_HOP,
                    colorless: 1,
                    damage: HOP_BOOST,
                },
                ..CardDraft::default()
            },
            // Levincia
            "150" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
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
                })?),
                ..CardDraft::default()
            },
            // Lillie's Pearl
            "151" => CardDraft {
                passive: PassiveEffect::ReducePrizeTakenByOneForTrait {
                    trait_mask: TRAIT_LILLIE,
                },
                ..CardDraft::default()
            },
            // N's Castle
            "152" => CardDraft {
                passive: PassiveEffect::ZeroRetreatForBoardFilter {
                    filter: BoardFilter::HasTrait(TRAIT_N),
                    both_players: true,
                },
                ..CardDraft::default()
            },
            // N's PP Up
            "153" => CardDraft {
                trainer: Some(prog(|b| {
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
                })?),
                ..CardDraft::default()
            },
            // Postwick
            "154" => CardDraft {
                passive: PassiveEffect::DamageBoostForBoardFilter {
                    filter: BoardFilter::HasTrait(TRAIT_HOP),
                    amount: HOP_BOOST,
                    non_stacking: false,
                    both_players: true,
                },
                ..CardDraft::default()
            },
            // Redeemable Ticket
            "156" => CardDraft {
                trainer: Some(prog(|b| {
                    b.replace_prizes_from_deck();
                })?),
                ..Default::default()
            },
            // Ruffian
            "157" => predicate_draft(ruffian),
            // Spiky Energy
            "159" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.place_counters_on_seat_active(RelSeat::Opponent, 2);
                    },
                )?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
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
