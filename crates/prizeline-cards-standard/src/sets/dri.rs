//! `DRI` — Destined Rivals: canonical printings, reprint aliases, and card authoring.

use super::shared::{creature, discarded, trainer};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_CYNTHIA, TRAIT_ETHAN, TRAIT_MARNIE, TRAIT_TEAM_ROCKET};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{DamageScale, SlotAction, SlotTarget};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, ProgramBuilder, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Yanma",
        canonical_set: "DRI",
        canonical_number: "2",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/2",
            "One Colorless forces the opposing Active to the Bench with the opponent picking its replacement; Grass plus one more hits for 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Yanmega ex",
        canonical_set: "DRI",
        canonical_number: "3",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 280,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/3",
            "ex (two Prizes). Once a turn, on moving up from its owner's Bench to Active, it may pull up to three Basic Grass Energy from the deck onto itself before a shuffle. Three Grass plus one more hit for 210 and shift three Energy units onto one Benched ally.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Roselia",
        canonical_set: "DRI",
        canonical_number: "7",
        element: Some(ElementType::Grass),
        hp: 70,
        trait_mask: TRAIT_CYNTHIA,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/7",
            "Cynthia-trait Basic whose only attack is a one-Colorless hit for 20.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Roserade",
        canonical_set: "DRI",
        canonical_number: "8",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 130,
        trait_mask: TRAIT_CYNTHIA,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/8",
            "Evolves from Cynthia's Roselia. While it is in play and its Ability is active, attacks by the owner's Cynthia-trait creatures, itself included, add 30 against the opposing Active before Weakness and Resistance. Each copy adds its own 30. The attack hits for 80. Equivalent printing: https://limitlesstcg.com/cards/DRI/184.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Shaymin",
        canonical_set: "DRI",
        canonical_number: "10",
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:DRI/10; official-rulebook-2026-02",
            "Prevents opp attack damage to non-Rule-Box bench (does not stop counters)",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dwebble",
        canonical_set: "DRI",
        canonical_number: "11",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/11",
            "Basic Grass 70 HP. One-Colorless attack with no damage: find a card in the deck that evolves from this creature, evolve this creature with it, then shuffle. Weak Fire, retreat 2.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Crustle",
        canonical_set: "DRI",
        canonical_number: "12",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 150,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/12",
            "Stage 1 from Dwebble, Grass 150 HP. Passive ability: all damage done to this creature by attacks from opposing ex creatures is prevented. Grass plus two Colorless attack for 120 whose damage ignores every effect on the opponent's Active (Weakness/Resistance still apply). Weak Fire, retreat 3. Reprint https://limitlesstcg.com/cards/DRI/186 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Tarountula",
        canonical_set: "DRI",
        canonical_number: "19",
        element: Some(ElementType::Grass),
        hp: 50,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/19",
            "Take Down hits the defender for 30 before type modifiers and the attacker for 10 recoil.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Spidops",
        canonical_set: "DRI",
        canonical_number: "20",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 130,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/20",
            "Each copy can recover one Basic Energy onto itself per turn. Rocket Rush counts friendly Team Rocket creatures, including the attacker, at 30 damage apiece.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Smoliv",
        canonical_set: "DRI",
        canonical_number: "21",
        element: Some(ElementType::Grass),
        hp: 60,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/21",
            "One Colorless pays for 10 damage to the defending Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dolliv",
        canonical_set: "DRI",
        canonical_number: "22",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 90,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/22",
            "One Grass removes up to four damage counters from a friendly target. Two Colorless deal 40.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Arboliva ex",
        canonical_set: "DRI",
        canonical_number: "23",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 310,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::BenchSnipeDamage,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/23",
            "One Grass allocates six shares of 20 damage across enemy targets, combining repeated choices and ignoring type modifiers. Three Colorless deal 160 and clear the attacker's conditions.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ethan's Cyndaquil",
        canonical_set: "DRI",
        canonical_number: "32",
        element: Some(ElementType::Fire),
        hp: 70,
        trait_mask: TRAIT_ETHAN,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/32",
            "Ethan-trait Basic. Its single attack hits the defending Active for 30, then the attacker puts one of its own attached Energy cards in the discard pile.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ethan's Quilava",
        canonical_set: "DRI",
        canonical_number: "33",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 100,
        trait_mask: TRAIT_ETHAN,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/33",
            "Each copy can fetch one Ethan's Adventure per turn. Show the selected card, move it to hand, and shuffle. Its attack hits for 40.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ethan's Typhlosion",
        canonical_set: "DRI",
        canonical_number: "34",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 170,
        trait_mask: TRAIT_ETHAN,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/34",
            "The cheaper attack starts at 40 and adds 60 per discarded copy of Ethan's Adventure on the attacker's side. The other attack hits for 160.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ethan's Ho-Oh ex",
        canonical_set: "DRI",
        canonical_number: "39",
        element: Some(ElementType::Fire),
        hp: 230,
        prize_value: 2,
        trait_mask: TRAIT_ETHAN,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/39; official-rulebook-2026-02",
            "Basic Fire ex 230 HP (2 prizes, Ethan's trait); per-copy once-per-turn ability attaches 1-2 Basic Fire Energy from hand to 1 Benched Ethan's creature; [R][R][R][R] 160 + heal 50 from each friendly creature; weak Water, retreat 2",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Torchic",
        canonical_set: "DRI",
        canonical_number: "40",
        element: Some(ElementType::Fire),
        hp: 70,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:DRI/40; official-rulebook-2026-02",
            "Choose between drawing one and dealing ten.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Combusken",
        canonical_set: "DRI",
        canonical_number: "41",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: card_ref(
            "limitless:DRI/41; official-rulebook-2026-02",
            "Second attack sums two independent flips before weakness and resistance.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Articuno",
        canonical_set: "DRI",
        canonical_number: "51",
        element: Some(ElementType::Water),
        hp: 120,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/51",
            "While in play and its Ability is live, non-damage effects of opposing attacks cannot touch its owner's Basic Team Rocket creatures. Dark Frost hits for 60, doubled to 120 when any Team Rocket Energy card is attached to it.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ethan's Pichu",
        canonical_set: "DRI",
        canonical_number: "71",
        element: Some(ElementType::Lightning),
        hp: 30,
        trait_mask: TRAIT_ETHAN,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/71",
            "Ethan-trait Basic with zero Retreat. Its attack costs no Energy, hits for 30, then draws one card.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Zeraora",
        canonical_set: "DRI",
        canonical_number: "78",
        element: Some(ElementType::Lightning),
        hp: 100,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/78",
            "Basic Lightning, 100 HP, weak Fighting, retreat 1. [C] deals 20. [L][L][L] discards every Energy attached to the attacker, then deals 210 to one chosen opposing Benched ex (no Weakness/Resistance on the Bench; Bench protection still applies). Every rule-box creature in the registered pool is an ex. No other English printing.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Mewtwo ex",
        canonical_set: "DRI",
        canonical_number: "81",
        element: Some(ElementType::Psychic),
        hp: 280,
        prize_value: 2,
        trait_mask: TRAIT_TEAM_ROCKET,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/81",
            "Two-Prize Rule Box creature. Its Ability bars it from attacking until its owner has at least four Team Rocket creatures in play (itself included). Erasure Ball: optionally throw away as many as two Energy cards from friendly Benched creatures, then hit for 160 plus 60 per card thrown away.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Chingling",
        canonical_set: "DRI",
        canonical_number: "85",
        element: Some(ElementType::Psychic),
        hp: 30,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::OpponentHandRevealDiscard],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/85",
            "Basic Team Rocket Psychic 30 HP. Zero-cost attack: one uniformly random card from the opponent's hand goes to their discard pile. Weak Darkness, resists Fighting, free retreat.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Mimikyu",
        canonical_set: "DRI",
        canonical_number: "87",
        element: Some(ElementType::Psychic),
        hp: 60,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/87",
            "Gemstone Mimicry runs one chosen attack of the opposing Active as its own, without paying that attack's cost, only when that Active is a Tera creature; otherwise it does nothing.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Gible",
        canonical_set: "DRI",
        canonical_number: "102",
        element: Some(ElementType::Fighting),
        hp: 70,
        trait_mask: TRAIT_CYNTHIA,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/102",
            "Its 20-damage attack keeps the Weakness multiplier and bypasses Resistance.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Gabite",
        canonical_set: "DRI",
        canonical_number: "103",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 100,
        trait_mask: TRAIT_CYNTHIA,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/103",
            "Each copy can fetch one Cynthia-trait creature per turn. Show the selection, move it to hand, and shuffle. Its attack hits for 40.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Garchomp ex",
        canonical_set: "DRI",
        canonical_number: "104",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fighting),
        hp: 330,
        prize_value: 2,
        trait_mask: TRAIT_CYNTHIA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DrawCards,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/104",
            "After the 100-damage hit, the attacker can refill its hand to six. The 260-damage hit sends every Energy on the attacker to discard.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Murkrow",
        canonical_set: "DRI",
        canonical_number: "127",
        element: Some(ElementType::Darkness),
        hp: 80,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/127",
            "Deceit fetches one Supporter from the deck, shown to both players, and randomizes the deck. Torment hits for 30 and picks one attack of the opposing Active; that creature cannot use it during the opponent's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Spiritomb",
        canonical_set: "DRI",
        canonical_number: "129",
        element: Some(ElementType::Darkness),
        hp: 70,
        trait_mask: TRAIT_CYNTHIA,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/129",
            "Each counter on a friendly Benched Cynthia-trait creature contributes 10 damage. Skip Weakness and apply Resistance normally.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Marnie's Impidimp",
        canonical_set: "DRI",
        canonical_number: "134",
        element: Some(ElementType::Darkness),
        hp: 70,
        trait_mask: TRAIT_MARNIE,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/134",
            "Basic Darkness with the Marnie trait, 70 HP, Grass Weakness, retreat 1. A one-Colorless attack draws one card with no damage; a one-Darkness attack deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Marnie's Morgrem",
        canonical_set: "DRI",
        canonical_number: "135",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Darkness),
        hp: 100,
        trait_mask: TRAIT_MARNIE,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/135",
            "Stage 1 from the Marnie-trait Impidimp, Darkness with the Marnie trait, 100 HP, Grass Weakness, retreat 1. Its two-Darkness attack deals a flat 60.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Marnie's Grimmsnarl ex",
        canonical_set: "DRI",
        canonical_number: "136",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Darkness),
        hp: 320,
        prize_value: 2,
        trait_mask: TRAIT_MARNIE,
        has_rule_box: true,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/136",
            "Stage 2 ex from Marnie's Morgrem, Darkness 320 HP (2 prizes), Marnie trait. Optional trigger when evolved from hand on its owner's turn: pull up to 5 basic Darkness Energy from the deck, attach them among own Marnie-trait creatures in any split, then shuffle. Two-Darkness attack for 180 that also hits one opposing Benched creature for 30 (no Weakness/Resistance on the Bench). Weak Grass, retreat 2. Reprint https://limitlesstcg.com/cards/ASC/287 shares this text.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Porygon",
        canonical_set: "DRI",
        canonical_number: "153",
        element: Some(ElementType::Colorless),
        hp: 60,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::OpponentHandRevealDiscard],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/153",
            "One unit pays for an attack with no damage. The attacker discards one hand card if possible. Only after that discard does the defender's controller choose a discard from their own hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Porygon2",
        canonical_set: "DRI",
        canonical_number: "154",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Colorless),
        hp: 90,
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/154",
            "For three units, count the attacking player's discarded Team Rocket Supporters, including duplicates. Each contributes 20 damage.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cynthia's Power Weight",
        canonical_set: "DRI",
        canonical_number: "162",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/162",
            "This Tool raises its holder's maximum HP by 70 while the holder has the Cynthia trait.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Energy Recycler",
        canonical_set: "DRI",
        canonical_number: "164",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/DRI/164",
            "Return one through five basic Energy from the public discard to the deck, then randomize it.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Ethan's Adventure",
        canonical_set: "DRI",
        canonical_number: "165",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/165; official-rulebook-2026-02",
            "Supporter: search deck for up to 3 in any combination of Ethan's creatures and Basic Fire Energy, reveal to hand, then shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Sacred Ash",
        canonical_set: "DRI",
        canonical_number: "168",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:DRI/168; official-errata-2026-01",
            "Shuffle 1 to 5 Pokemon of the player's choice from discard pile into deck (2026-01 erratum)",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Spikemuth Gym",
        canonical_set: "DRI",
        canonical_number: "169",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/169",
            "Stadium usable by whichever player is taking the turn, once in each of their turns: find up to one Marnie-trait Pokémon in the deck, show it, take it into hand, and randomize the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Archer",
        canonical_set: "DRI",
        canonical_number: "170",
        trainer_kind: Some(TrainerKind::Supporter),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/170",
            "Only playable right after the opponent's turn in which a friendly Team Rocket creature was Knocked Out. Both hands go back into their decks and are randomized; the user then draws five and the opponent three.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Ariana",
        canonical_set: "DRI",
        canonical_number: "171",
        trainer_kind: Some(TrainerKind::Supporter),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/171",
            "Refills the hand to five cards, or to eight when every friendly creature in play is a Team Rocket creature. Unplayable with an empty deck or when it would draw nothing.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Factory",
        canonical_set: "DRI",
        canonical_number: "173",
        trainer_kind: Some(TrainerKind::Stadium),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/173",
            "Stadium usable once in each player's own turn, by whichever player's turn it is, only after that player has played a Team Rocket's Supporter from hand this turn: they may draw two cards.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Giovanni",
        canonical_set: "DRI",
        canonical_number: "174",
        trainer_kind: Some(TrainerKind::Supporter),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/174",
            "Needs a Team Rocket Active and a Team Rocket on the Bench; the user swaps them, then picks which opposing Benched creature becomes the opposing Active (skipped if that Bench is empty).",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Petrel",
        canonical_set: "DRI",
        canonical_number: "176",
        trainer_kind: Some(TrainerKind::Supporter),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:DRI/176; official-rulebook-2026-02",
            "Supporter: search deck for 1 Trainer, reveal, to hand, shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Proton",
        canonical_set: "DRI",
        canonical_number: "177",
        trainer_kind: Some(TrainerKind::Supporter),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/177",
            "Exempt from the first-player opening-turn Supporter ban. Fetch as many as three Basic Team Rocket creatures from the deck, shown to both players, then randomize the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Transceiver",
        canonical_set: "DRI",
        canonical_number: "178",
        trainer_kind: Some(TrainerKind::Item),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/178",
            "Search the deck for up to one Team Rocket Supporter, reveal it to hand, then shuffle.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Watchtower",
        canonical_set: "DRI",
        canonical_number: "180",
        trainer_kind: Some(TrainerKind::Stadium),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: card_ref(
            "limitless:DRI/180; official-rulebook-2026-02",
            "Suppress abilities of in-play Colorless creatures on either side.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Team Rocket's Energy",
        canonical_set: "DRI",
        canonical_number: "182",
        energy_kind: Some(EnergyKind::Special),
        trait_mask: TRAIT_TEAM_ROCKET,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/DRI/182",
            "Only a Rocket host can keep this attachment. Its two units can pay Psychic, Darkness, or a mix of both.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("DRI", "184", "DRI", "8"),
    alias("DRI", "186", "DRI", "12"),
    alias("ASC", "18", "DRI", "19"),
    alias("ASC", "19", "DRI", "20"),
    alias("DRI", "187", "DRI", "20"),
    alias("DRI", "207", "DRI", "23"),
    alias("ASC", "26", "DRI", "39"),
    alias("DRI", "209", "DRI", "39"),
    alias("DRI", "230", "DRI", "39"),
    alias("DRI", "239", "DRI", "39"),
    alias("ASC", "79", "DRI", "81"),
    alias("ASC", "281", "DRI", "81"),
    alias("DRI", "213", "DRI", "81"),
    alias("DRI", "231", "DRI", "81"),
    alias("DRI", "240", "DRI", "81"),
    alias("SVP", "205", "DRI", "81"),
    alias("SVP", "216", "DRI", "81"),
    alias("ASC", "97", "DRI", "87"),
    alias("ASC", "238", "DRI", "87"),
    alias("ASC", "126", "DRI", "127"),
    alias("DRI", "200", "DRI", "127"),
    alias("ASC", "287", "DRI", "136"),
    alias("POR", "108", "DRI", "164"),
    alias("DRI", "221", "DRI", "165"),
    alias("DRI", "236", "DRI", "165"),
    alias("ASC", "201", "DRI", "170"),
    alias("DRI", "223", "DRI", "170"),
    alias("ASC", "202", "DRI", "171"),
    alias("DRI", "224", "DRI", "171"),
    alias("DRI", "237", "DRI", "171"),
    alias("ASC", "203", "DRI", "173"),
    alias("ASC", "204", "DRI", "174"),
    alias("DRI", "225", "DRI", "174"),
    alias("DRI", "238", "DRI", "174"),
    alias("ASC", "207", "DRI", "176"),
    alias("DRI", "226", "DRI", "176"),
    alias("ASC", "208", "DRI", "177"),
    alias("DRI", "227", "DRI", "177"),
    alias("ASC", "210", "DRI", "180"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Colorless, Darkness, Fighting, Fire, Grass, Lightning, Psychic, Water};
    use PickDest::ActorDeck;
    use PickZone::Discard;
    use RelSeat::Actor;
    let fire = EnergyCost::single(Fire, 1, 0);
    let fire_colorless = EnergyCost::single(Fire, 1, 1);
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Yanma
            "2" => CardDraft {
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                attacks: vec![
                    attack(EnergyCost::colorless(1), 0, |b| {
                        b.switch_active_filtered(
                            RelSeat::Opponent,
                            RelSeat::Opponent,
                            BoardFilter::Any,
                        );
                    })?,
                    plain_attack(EnergyCost::single(Grass, 1, 1), 30)?,
                ],
                ..CardDraft::default()
            },
            // Yanmega ex
            "3" => CardDraft {
                weakness: Some(Element::Lightning),
                resistance: Some(Element::Fighting),
                retreat: 1,
                evolves_from: Some("Yanma"),
                trigger: Some(trigger(
                    TriggerKind::OnMoveBenchToActive,
                    true,
                    None,
                    |b| {
                        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor));
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::BasicEnergyOfElement(Grass),
                            0,
                            3,
                            PickDest::AttachToHost,
                            true,
                        );
                        b.shuffle_deck(RelSeat::Actor);
                    },
                )?),
                attacks: vec![attack(EnergyCost::single(Grass, 3, 1), 210, |b| {
                    b.deal_active_damage(210)
                        .move_host_energy_units_to_chosen_bench(3);
                })?],
                ..CardDraft::default()
            },
            // Cynthia's Roselia
            "7" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::colorless(1), 20)?],
                ..CardDraft::default()
            },
            // Cynthia's Roserade
            "8" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                evolves_from: Some("Cynthia's Roselia"),
                passive: PassiveEffect::DamageBoostForTrait {
                    trait_mask: TRAIT_CYNTHIA,
                    amount: 30,
                },
                attacks: vec![plain_attack(EnergyCost::single(Grass, 1, 2), 80)?],
                ..CardDraft::default()
            },
            // Shaymin
            "10" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                passive: PassiveEffect::PreventBenchAttackDamageNonRuleBox,
                attacks: vec![plain_attack(cost_c(2), 30)?],
                ..CardDraft::default()
            },
            // Dwebble
            "11" => CardDraft {
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.search_and_evolve_host_from_deck();
                })?],
                ..CardDraft::default()
            },
            // Crustle
            "12" => CardDraft {
                weakness: Some(Fire),
                retreat: 3,
                evolves_from: Some("Dwebble"),
                passive: PassiveEffect::PreventDamageFromOppRuleBox,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 2), 120, |b| {
                    b.deal_active_damage_opts(120, true, true, true);
                })?],
                ..CardDraft::default()
            },
            // Team Rocket's Tarountula
            "19" => creature(
                Fire,
                None,
                1,
                None,
                vec![attack(EnergyCost::single(Grass, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
            ),
            // Team Rocket's Spidops
            "20" => CardDraft {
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
                        PickDest::AttachToHost,
                        false,
                    );
                })?),
                ..creature(
                    Fire,
                    None,
                    2,
                    Some(TAROUNTULA),
                    vec![attack(EnergyCost::single(Grass, 1, 1), 0, |b| {
                        b.deal_scaled_damage(0, 30, DamageScale::BoardCount(Actor, ROCKET), false);
                    })?],
                )
            },
            // Smoliv
            "21" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(cost_c(1), 10)?],
                ..CardDraft::default()
            },
            // Dolliv
            "22" => CardDraft {
                evolves_from: Some("Smoliv"),
                attacks: vec![
                    attack(grass, 0, |b| {
                        b.choose_board_slot(Actor, BoardFilter::Any)
                            .slot_op(SlotTarget::Selected, SlotAction::Heal(40));
                    })?,
                    plain_attack(cost_c(2), 40)?,
                ],
                ..base
            },
            // Arboliva ex
            "23" => CardDraft {
                evolves_from: Some("Dolliv"),
                retreat: 2,
                attacks: vec![
                    attack(grass, 0, |b| {
                        b.allocate_opp_damage(20, 6);
                    })?,
                    attack(cost_c(3), 160, |b| {
                        b.deal_active_damage(160).clear_host_conditions();
                    })?,
                ],
                ..base
            },
            // Ethan's Cyndaquil
            "32" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Fire, 1, 0), 30, |b| {
                    b.deal_active_damage(30).move_host_energy(
                        1,
                        1,
                        CardFilter::AnyEnergy,
                        false,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Ethan's Quilava
            "33" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                evolves_from: Some("Ethan's Cyndaquil"),
                ability: Some(search_ability(adventure_filter())?),
                attacks: vec![plain_attack(EnergyCost::single(Fire, 1, 0), 40)?],
                ..CardDraft::default()
            },
            // Ethan's Typhlosion
            "34" => CardDraft {
                weakness: Some(Water),
                retreat: 2,
                evolves_from: Some("Ethan's Quilava"),
                attacks: vec![
                    attack(EnergyCost::single(Fire, 1, 0), 40, |b| {
                        b.deal_scaled_damage(
                            40,
                            60,
                            DamageScale::ZoneCount(Actor, PickZone::Discard, adventure_filter()),
                            false,
                        );
                    })?,
                    plain_attack(EnergyCost::single(Fire, 2, 1), 160)?,
                ],
                ..CardDraft::default()
            },
            // Ethan's Ho-Oh ex
            "39" => CardDraft {
                weakness: Some(Water),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::BenchWithTrait(TRAIT_ETHAN),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: CardFilter::BasicEnergyOfElement(Fire),
                            min: 1,
                        },
                    ])
                    .choose_board_slot(Actor, BoardFilter::BenchWithTrait(TRAIT_ETHAN));
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::BasicEnergyOfElement(Fire),
                        1,
                        2,
                        PickDest::AttachToSelectedSlot,
                        true,
                    );
                })?),
                attacks: vec![attack(EnergyCost::single(Fire, 4, 0), 160, |b| {
                    b.deal_active_damage(160).heal_board(Actor, 50);
                })?],
                ..CardDraft::default()
            },
            // Torchic
            "40" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(fire, 10)?,
                ],
                ..CardDraft::default()
            },
            // Combusken
            "41" => CardDraft {
                evolves_from: Some("Torchic"),
                weakness: Some(Water),
                retreat: 2,
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    attack(fire_colorless, 0, |b| {
                        b.coin_flip(
                            |b| {
                                b.coin_flip(
                                    |b| {
                                        b.deal_active_damage(80);
                                    },
                                    |b| {
                                        b.deal_active_damage(40);
                                    },
                                );
                            },
                            |b| {
                                b.on_heads(|b| {
                                    b.deal_active_damage(40);
                                });
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Team Rocket's Articuno
            "51" => CardDraft {
                passive: PassiveEffect::PreventOppAttackEffectsForBoardFilter {
                    filter: BoardFilter::BasicWithTrait(TRAIT_TEAM_ROCKET),
                },
                ..creature(
                    Lightning,
                    Some(Fighting),
                    1,
                    None,
                    vec![attack(EnergyCost::single(Water, 1, 2), 60, |b| {
                        b.if_else(
                            Condition::HostAttachedEnergyCardsAtLeast {
                                filter: CardFilter::HasTrait(TRAIT_TEAM_ROCKET),
                                min: 1,
                            },
                            |b| {
                                b.deal_active_damage(120);
                            },
                            |b| {
                                b.deal_active_damage(60);
                            },
                        );
                    })?],
                )
            },
            // Ethan's Pichu
            "71" => CardDraft {
                weakness: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 30, |b| {
                    b.deal_active_damage(30).draw(Actor, 1);
                })?],
                ..CardDraft::default()
            },
            // Zeraora
            "78" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    plain_attack(cost_c(1), 20)?,
                    attack(EnergyCost::single(Lightning, 3, 0), 0, |b| {
                        b.move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                            .bench_snipe_filtered(210, BoardFilter::BenchAndRuleBox, false, 1);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Team Rocket's Mewtwo ex
            "81" => CardDraft {
                passive: PassiveEffect::RequireBoardCountToAttack {
                    filter: ROCKET,
                    min: MEWTWO_MIN_ROCKETS,
                },
                ..creature(
                    Darkness,
                    Some(Fighting),
                    3,
                    None,
                    vec![attack(EnergyCost::single(Psychic, 2, 1), 160, |b| {
                        b.discard_own_board_energy_filtered(
                            CardFilter::AnyEnergy,
                            BoardFilter::BenchOnly,
                            0,
                            2,
                        )
                        .deal_scaled_damage(
                            160,
                            60,
                            DamageScale::LastCount,
                            false,
                        );
                    })?],
                )
            },
            // Team Rocket's Chingling
            "85" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::FREE, 0, |b| {
                    b.discard_random_hand(Opponent, 1);
                })?],
                ..CardDraft::default()
            },
            // Team Rocket's Mimikyu
            "87" => creature(
                Darkness,
                Some(Fighting),
                0,
                None,
                vec![attack(EnergyCost::single(Psychic, 1, 1), 0, |b| {
                    b.copy_opp_active_attack_if_tera();
                })?],
            ),
            // Cynthia's Gible
            "102" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Fighting, 1, 0), 20, |b| {
                    b.deal_active_damage_opts(20, true, false, false);
                })?],
                ..CardDraft::default()
            },
            // Cynthia's Gabite
            "103" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                evolves_from: Some("Cynthia's Gible"),
                ability: Some(search_ability(CardFilter::CreatureWithTrait(
                    TRAIT_CYNTHIA,
                ))?),
                attacks: vec![plain_attack(EnergyCost::single(Fighting, 1, 0), 40)?],
                ..CardDraft::default()
            },
            // Cynthia's Garchomp ex
            "104" => CardDraft {
                weakness: Some(Grass),
                retreat: 0,
                evolves_from: Some("Cynthia's Gabite"),
                attacks: vec![
                    attack(EnergyCost::single(Fighting, 1, 0), 100, |b| {
                        b.deal_active_damage(100);
                        b.unless(Condition::HandSizeBelow(6), |b| {
                            b.halt();
                        });
                        b.unless(Condition::DeckNonEmpty(Actor), |b| {
                            b.halt();
                        });
                        let draw = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[done, draw])
                            .bind_label(draw)
                            .draw_until_hand_size(6)
                            .bind_label(done);
                    })?,
                    attack(EnergyCost::single(Fighting, 2, 0), 260, |b| {
                        b.deal_active_damage(260).move_host_energy(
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
            // Team Rocket's Murkrow
            "127" => creature(
                Lightning,
                Some(Fighting),
                1,
                None,
                vec![
                    attack(EnergyCost::colorless(1), 0, |b| {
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
                    attack(EnergyCost::single(Darkness, 1, 1), 30, |b| {
                        b.deal_active_damage(30).lock_chosen_opp_attack_slot();
                    })?,
                ],
            ),
            // Cynthia's Spiritomb
            "129" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![attack(EnergyCost::colorless(1), 0, |b| {
                    b.deal_scaled_damage_opts(
                        0,
                        10,
                        DamageScale::BoardDamageCounters(
                            Actor,
                            BoardFilter::BenchWithTrait(TRAIT_CYNTHIA),
                        ),
                        false,
                        true,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Marnie's Impidimp
            "134" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 1);
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 1, 0), 10)?,
                ],
                ..CardDraft::default()
            },
            // Marnie's Morgrem
            "135" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                evolves_from: Some("Marnie's Impidimp"),
                attacks: vec![plain_attack(EnergyCost::single(Darkness, 2, 0), 60)?],
                ..CardDraft::default()
            },
            // Marnie's Grimmsnarl ex
            "136" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                evolves_from: Some("Marnie's Morgrem"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicEnergyOfElement(Darkness),
                        0,
                        5,
                        PickDest::AttachToMatchingActorSlots(BoardFilter::HasTrait(TRAIT_MARNIE)),
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![attack(EnergyCost::single(Darkness, 2, 0), 180, |b| {
                    b.deal_active_damage(180).bench_snipe_filtered(
                        30,
                        BoardFilter::BenchOnly,
                        false,
                        1,
                    );
                })?],
                ..CardDraft::default()
            },
            // Team Rocket's Porygon
            "153" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.discard_hand_exactly(Actor, 1)
                        .when(Condition::LastCountPositive, |b| {
                            b.discard_hand_exactly(Opponent, 1);
                        });
                })?],
                ..Default::default()
            },
            // Team Rocket's Porygon2
            "154" => CardDraft {
                evolves_from: Some("Team Rocket's Porygon"),
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_c(3), 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::ZoneCount(
                            Actor,
                            PickZone::Discard,
                            CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                        ),
                        false,
                    );
                })?],
                ..Default::default()
            },
            // Cynthia's Power Weight
            "162" => CardDraft {
                passive: PassiveEffect::MaxHpBonusIfTrait {
                    trait_mask: TRAIT_CYNTHIA,
                    amount: 70,
                },
                ..CardDraft::default()
            },
            // Energy Recycler
            "164" => trainer(|b| {
                b.precondition(discarded(CardFilter::BasicEnergy, 1));
                pick(b, Discard, CardFilter::BasicEnergy, 1, 5, ActorDeck, false);
                b.shuffle_deck(Actor);
            })?,
            // Ethan's Adventure
            "165" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::CreatureWithTraitOrBasicEnergyOfElement(TRAIT_ETHAN, Fire),
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Sacred Ash
            "168" => CardDraft {
                // 1..=5 per the 2026-01 erratum: the player may stop after any pick
                // from 1 up to min(5, matching cards in discard).
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::AnyCreature,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::AnyCreature,
                        1,
                        5,
                        PickDest::ActorDeck,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Spikemuth Gym
            "169" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::HasTrait(TRAIT_MARNIE),
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Team Rocket's Archer
            "170" => supporter(|b| {
                b.precondition(Condition::OppKoLastTurnWithTrait(TRAIT_TEAM_ROCKET))
                    .any_preconditions([
                        Condition::HandNonEmpty(Actor),
                        Condition::DeckNonEmpty(Actor),
                        Condition::HandNonEmpty(Opponent),
                        Condition::DeckNonEmpty(Opponent),
                    ])
                    .shuffle_hand_into_deck(Actor)
                    .shuffle_hand_into_deck(Opponent)
                    .draw(Actor, 5)
                    .draw(Opponent, 3);
            })?,
            // Team Rocket's Ariana
            // Playable only when it draws: deck non-empty and the applicable target exceeds
            // the hand (the base target implies the larger one).
            "171" => supporter(|b| {
                let all_rocket = Condition::AllOwnBoardMatch(ROCKET);
                b.preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HandSizeBelow(ARIANA_FULL),
                ])
                .any_preconditions([Condition::HandSizeBelow(ARIANA_BASE), all_rocket])
                .if_else(
                    all_rocket,
                    |b| {
                        b.draw_until_hand_size(ARIANA_FULL);
                    },
                    |b| {
                        b.draw_until_hand_size(ARIANA_BASE);
                    },
                );
            })?,
            // Team Rocket's Factory
            "173" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::SupporterPlayedThisTurn {
                            trait_mask: TRAIT_TEAM_ROCKET,
                        },
                        Condition::DeckNonEmpty(Actor),
                    ])
                    .draw(Actor, 2);
                })?),
                ..CardDraft::default()
            },
            // Team Rocket's Giovanni
            // Own-seat switches are never effect-shielded, so the preconditions guarantee the
            // first swap; the opposing switch is skipped only when that Bench is empty.
            "174" => supporter(|b| {
                let rocket_bench = BoardFilter::BenchWithTrait(TRAIT_TEAM_ROCKET);
                b.preconditions([
                    Condition::OwnActiveMatches(ROCKET),
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: rocket_bench,
                    },
                ])
                .switch_active_filtered(Actor, Actor, rocket_bench)
                .switch_active(Opponent);
            })?,
            // Team Rocket's Petrel
            "176" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::AnyTrainer,
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Team Rocket's Proton
            "177" => CardDraft {
                allow_turn_one_first_supporter: true,
                ..supporter(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreatureWithTrait(TRAIT_TEAM_ROCKET),
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?
            },
            // Team Rocket's Transceiver
            "178" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::SupporterWithTrait(TRAIT_TEAM_ROCKET),
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        b.shuffle_deck(Actor);
                    });
                })?),
                ..Default::default()
            },
            // Team Rocket's Watchtower
            "180" => CardDraft {
                passive: PassiveEffect::LockAbilitiesByFilter {
                    filter: BoardFilter::HasElement(Colorless),
                },
                ..CardDraft::default()
            },
            // Team Rocket's Energy
            "182" => CardDraft {
                energy_provision: EnergyProvision::TraitRestrictedDual {
                    trait_mask: TRAIT_TEAM_ROCKET,
                    elem_a: Psychic,
                    elem_b: Darkness,
                },
                ..Default::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Ariana's default and all-Team-Rocket hand-size targets.
const ARIANA_BASE: u8 = 5;

const ARIANA_FULL: u8 = 8;

/// Team Rocket's creatures needed in play before Mewtwo ex may attack.
const MEWTWO_MIN_ROCKETS: u8 = 4;

const ROCKET: BoardFilter = BoardFilter::HasTrait(TRAIT_TEAM_ROCKET);

pub(super) const TAROUNTULA: &str = "Team Rocket's Tarountula";

fn adventure_filter() -> CardFilter {
    // The pool assigns one species per name, using its first definition index plus one.
    let adventure =
        crate::worlds_2026::card_def_id("Ethan's Adventure").expect("registered Supporter");
    CardFilter::HasSpecies(adventure.0 + 1)
}

fn search_ability(filter: CardFilter) -> Result<AbilityDraft, BuildError> {
    ability(None, false, |b| {
        b.precondition(Condition::DeckNonEmpty(Actor));
        pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
        b.shuffle_deck(Actor);
    })
}

fn supporter(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}
