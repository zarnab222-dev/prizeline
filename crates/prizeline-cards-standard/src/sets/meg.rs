//! `MEG` — Mega Evolution: canonical printings, reprint aliases, and card authoring.

use super::shared::{
    DURING_OPP_NEXT_TURN, EX, THROUGH_NEXT_OPPOSING_TURN, UNTIL_END_OF_NEXT_OWN_TURN, cost_f,
    registry_species, stadium_draft, trainer_draft,
};
use super::{CREATURE, TRAINER};
use crate::author::{
    AbilityDraft, CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog, trigger,
};
use crate::traits::TRAIT_MEGA;
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::bytecode::{DamageScale, HostLockKind, SlotTarget};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat, TriggerKind,
};
use prizeline_dsl::{BuildError, CreatureStage, EffectCategory, ElementType, TrainerKind};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Bulbasaur",
        canonical_set: "MEG",
        canonical_number: "1",
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/1",
            "Basic Grass, 80 HP, Fire Weakness, retreat 2. Its single-Grass attack deals 10 and stops the damaged defending Active from retreating through the opponent's following turn. Equivalent printing: https://limitlesstcg.com/cards/MEG/133.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Ivysaur",
        canonical_set: "MEG",
        canonical_number: "2",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/2",
            "Stage 1 from Bulbasaur, Grass, 110 HP, Fire Weakness, retreat 3. Its two-Grass attack deals a flat 60. Equivalent printing: https://limitlesstcg.com/cards/MEG/134.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Venusaur ex",
        canonical_set: "MEG",
        canonical_number: "3",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 380,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/3",
            "Repeatedly during its owner's turn, this Ability can transfer one Basic Grass Energy between distinct friendly hosts. Four Grass deal 240 and heal 30 on the attacker.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chikorita",
        canonical_set: "MEG",
        canonical_number: "8",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:MEG/8; official-rulebook-2026-02",
            "Basic Grass Pokemon; one vanilla 20-damage attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Bayleef",
        canonical_set: "MEG",
        canonical_number: "9",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 110,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SwitchActive,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/9",
            "Grass plus Colorless deals 50, then the opponent promotes a Bench choice if available.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Meganium",
        canonical_set: "MEG",
        canonical_number: "10",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Grass),
        hp: 160,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/10",
            "Each friendly basic Grass attachment supplies two units regardless of the number of Wild Growth abilities in play.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Celebi",
        canonical_set: "MEG",
        canonical_number: "12",
        element: Some(ElementType::Grass),
        hp: 80,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/12",
            "The first attack finds up to three Grass creatures or Stadiums in any mixture, reveals the choices, then randomizes the deck. The second deals 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Nuzleaf",
        canonical_set: "MEG",
        canonical_number: "14",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/14",
            "Evolves from Seedot. Its two attacks deal 30 for one Grass and 50 for a Grass plus one other Energy.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Scorbunny",
        canonical_set: "MEG",
        canonical_number: "26",
        element: Some(ElementType::Fire),
        hp: 70,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/26",
            "Basic Fire creature (70 HP, Water weakness, retreat 1). One Colorless flips a coin and deals 30 to the opposing Active only on heads.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Raboot",
        canonical_set: "MEG",
        canonical_number: "27",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fire),
        hp: 100,
        categories: &[EffectCategory::BenchSnipeDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/27",
            "Stage 1 Fire creature evolving from Scorbunny (100 HP, Water weakness, retreat 1). One Colorless deals 40 damage to one chosen opposing creature (applying Weakness/Resistance only to the Active).",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cinderace",
        canonical_set: "MEG",
        canonical_number: "28",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 160,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/28",
            "Evolves from Raboot, yet may be placed face down as the starting Active during setup. One Colorless hits for 50, then up to three Basic Energy from the deck attach across Benched allies in any split before a shuffle.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Kyogre",
        canonical_set: "MEG",
        canonical_number: "34",
        element: Some(ElementType::Water),
        hp: 150,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DiscardRecovery,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/34",
            "Counts discarded Basic Water cards for 20 damage each and recycles every counted card into the deck. Its 130-damage attack sheds two attached Energy units.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Snover",
        canonical_set: "MEG",
        canonical_number: "35",
        element: Some(ElementType::Water),
        hp: 90,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/35",
            "Beat hits for 10 with one Water. Icy Snow hits for 30 with two Water.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Abomasnow ex",
        canonical_set: "MEG",
        canonical_number: "36",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 350,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/36",
            "Stage 1 Water Mega ex from Snover, 350 HP, Metal weakness, retreat 4. Two Water mill six from the attacker's own deck and deal 100 per Basic Water Energy milled. Three Water deal 200 and the attacker takes 30 less, after Weakness and Resistance, next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Electrike",
        canonical_set: "MEG",
        canonical_number: "49",
        element: Some(ElementType::Lightning),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/49",
            "Thunder Jolt hits the defender for 30 and deals 10 recoil to its user.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Manectric ex",
        canonical_set: "MEG",
        canonical_number: "50",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Lightning),
        hp: 330,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/50",
            "Stage 1 Mega ex from Electrike. Two Lightning hits for 120 and blocks damage from Basic attackers to the user through the next opposing turn. Three Lightning hits for 200, or 330 when the attacker opts to discard every Energy on itself.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Abra",
        canonical_set: "MEG",
        canonical_number: "54",
        element: Some(ElementType::Psychic),
        hp: 50,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::SwitchActive,
        ],
        provenance: card_ref(
            "limitless:MEG/54; official-rulebook-2026-02",
            "10 active damage plus mandatory switch with own bench if available",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Kadabra",
        canonical_set: "MEG",
        canonical_number: "55",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 80,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:MEG/55; official-rulebook-2026-02",
            "On-evolve-from-hand optional draw 2 + 30 damage",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Alakazam",
        canonical_set: "MEG",
        canonical_number: "56",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 140,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DrawCards,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:MEG/56; official-rulebook-2026-02",
            "On-evolve-from-hand draw 3 (triggers on Rare Candy) + 2 counters/hand card",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Makuhita",
        canonical_set: "MEG",
        canonical_number: "72",
        element: Some(ElementType::Fighting),
        hp: 80,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/72; official-rulebook-2026-02",
            "Basic Fighting 80 HP; [F] 10 and [F][F] 30 vanilla attacks; weak Psychic, retreat 2",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Hariyama",
        canonical_set: "MEG",
        canonical_number: "73",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 150,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::SwitchActive,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/73; official-rulebook-2026-02",
            "Stage 1 Fighting 150 HP evolving from Makuhita; optional on-evolve-from-hand trigger switches opponent Bench to Active; [F][F][F] 210 + 70 self-damage (no W/R); weak Psychic, retreat 3",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Lunatone",
        canonical_set: "MEG",
        canonical_number: "74",
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:MEG/74; official-rulebook-2026-02",
            "Once per turn (one per player per turn across copies), with its partner species in play: discard a basic Fighting energy from hand to draw 3; [F][F] 50; weak Grass, retreat 1",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Solrock",
        canonical_set: "MEG",
        canonical_number: "75",
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/75; official-rulebook-2026-02",
            "Basic Fighting 110 HP; [F] 70 ignoring Weakness and Resistance only if partner species is on owner's Bench (otherwise does nothing); weak Grass, retreat 1",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Riolu",
        canonical_set: "MEG",
        canonical_number: "76",
        element: Some(ElementType::Fighting),
        hp: 80,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:MEG/76; official-rulebook-2026-02",
            "Basic Fighting 80 HP; [F] 30 then this attack is unusable by the attacker next turn; weak Psychic, retreat 2",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Lucario ex",
        canonical_set: "MEG",
        canonical_number: "77",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Fighting),
        hp: 340,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DiscardRecovery,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:MEG/77; official-rulebook-2026-02",
            "Mega Evolution ex Stage 1 (3 prizes); [F] 130 + attach up to 3 basic Fighting energy from discard to own bench; [F][F] 270, unusable next turn; weak Psychic, retreat 2",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Absol ex",
        canonical_set: "MEG",
        canonical_number: "86",
        element: Some(ElementType::Darkness),
        hp: 280,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::OpponentHandRevealDiscard,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/86",
            "Six counters on the defender allow the first attack to score an effect KO. The second hits for 200 and lets the attacker inspect the opposing hand and select one card to discard.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Yveltal",
        canonical_set: "MEG",
        canonical_number: "88",
        element: Some(ElementType::Darkness),
        hp: 110,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "https://limitlesstcg.com/cards/MEG/88",
            "The 20-damage attack locks the defender's retreat through its next turn. The second attack deals 110.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Mega Kangaskhan ex",
        canonical_set: "MEG",
        canonical_number: "104",
        element: Some(ElementType::Colorless),
        hp: 300,
        prize_value: 3,
        trait_mask: TRAIT_MEGA,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/104; official-rulebook-2026-02",
            "Basic Colorless Mega Evolution ex 300 HP (3 prizes); named-group once-per-turn ability while Active draws 2; [C][C][C] 200 + 50 per heads flipping until tails; weak Fighting, retreat 3",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Buneary",
        canonical_set: "MEG",
        canonical_number: "107",
        element: Some(ElementType::Colorless),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/107",
            "Basic Colorless, 70 HP, Fighting weakness, retreat 1. One Colorless makes the Defending creature's attacks deal 20 less, before Weakness and Resistance, next turn. One Colorless deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Acerola's Mischief",
        canonical_set: "MEG",
        canonical_number: "113",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/113",
            "Playable only while the opponent has at most two Prize cards left. Pick one friendly creature in play; throughout the opponent's next turn, attacks from opposing ex creatures neither damage nor affect it.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Boss's Orders",
        canonical_set: "MEG",
        canonical_number: "114",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::SwitchActive],
        provenance: card_ref(
            "limitless:MEG/114; official-rulebook-2026-02",
            "Caster chooses 1 opponent Benched Pokemon to switch with Active",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Energy Switch",
        canonical_set: "MEG",
        canonical_number: "115",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:MEG/115; official-rulebook-2026-02",
            "Move 1 Basic Energy from one of the player's Pokemon to another of their Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Fighting Gong",
        canonical_set: "MEG",
        canonical_number: "116",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:MEG/116; official-rulebook-2026-02",
            "Item: search deck for 1 basic Fighting energy or Basic Fighting creature, reveal, to hand, shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Forest of Vitality",
        canonical_set: "MEG",
        canonical_number: "117",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:MEG/117; official-rulebook-2026-02",
            "Stadium: Grass Pokemon may evolve into Grass Pokemon the turn they enter play, except on a player's first turn",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lillie's Determination",
        canonical_set: "MEG",
        canonical_number: "119",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:MEG/119; official-rulebook-2026-02",
            "Shuffle hand into deck; draw 6 (or 8 if exactly 6 prizes remain)",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Mega Signal",
        canonical_set: "MEG",
        canonical_number: "121",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/121",
            "Search the deck for at most one Mega Evolution ex creature, show it, add it to hand, then randomize the deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Mystery Garden",
        canonical_set: "MEG",
        canonical_number: "122",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/122",
            "Stadium usable once during each player's own turn: discard one Energy card from hand in order to draw until your hand holds as many cards as you have Psychic creatures in play. Unusable unless your deck is nonempty and you would draw at least one card after the discard.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Premium Power Pro",
        canonical_set: "MEG",
        canonical_number: "124",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:MEG/124; official-rulebook-2026-02",
            "Item: this turn, own Fighting attackers deal +30 to the opposing Active, added before Weakness/Resistance",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Rare Candy",
        canonical_set: "MEG",
        canonical_number: "125",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::EvolutionSkip],
        provenance: card_ref(
            "limitless:MEG/125; official-rulebook-2026-02",
            "Evolve Basic directly to Stage 2 (not turn 1, not played this turn); triggers on-evolve",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Repel",
        canonical_set: "MEG",
        canonical_number: "126",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/126",
            "Requires an occupied opposing Bench. The other player chooses which of their Benched creatures replaces their Active.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Risky Ruins",
        canonical_set: "MEG",
        canonical_number: "127",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:MEG/127; official-rulebook-2026-02",
            "Stadium: placing Basic non-Darkness Pokemon onto bench during turn puts 2 counters on it",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Strange Timepiece",
        canonical_set: "MEG",
        canonical_number: "128",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::SelfBounceOrShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/128",
            "Item: pick one own evolved Psychic creature and return one or more of the top Evolution cards on it to hand; the devolved creature cannot evolve again this turn.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Surfing Beach",
        canonical_set: "MEG",
        canonical_number: "129",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::SwitchActive],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/129",
            "On their own turn, either player can use the Stadium once to exchange a Water Active with a Water reserve.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Switch",
        canonical_set: "MEG",
        canonical_number: "130",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::SwitchActive],
        provenance: card_ref(
            "limitless:MEG/130; official-rulebook-2026-02",
            "Exchange the player's Active Pokemon with 1 of their Benched Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Ultra Ball",
        canonical_set: "MEG",
        canonical_number: "131",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:MEG/131; official-rulebook-2026-02",
            "Requires discarding 2 other hand cards; search deck for any 1 Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Wally's Compassion",
        canonical_set: "MEG",
        canonical_number: "132",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/MEG/132; official-rulebook-2026-02",
            "Supporter: heal all damage from 1 damaged friendly Mega Evolution ex and return all Energy attached to it publicly to owner's hand",
        ),
        ..TRAINER
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("MEG", "133", "MEG", "1"),
    alias("MEG", "134", "MEG", "2"),
    alias("MEG", "155", "MEG", "3"),
    alias("MEG", "177", "MEG", "3"),
    alias("MEP", "13", "MEG", "3"),
    alias("MEP", "69", "MEG", "8"),
    alias("MEP", "1", "MEG", "10"),
    alias("MEG", "157", "MEG", "36"),
    alias("MEG", "158", "MEG", "50"),
    alias("MEP", "68", "MEG", "72"),
    alias("ASC", "105", "MEG", "74"),
    alias("MEP", "4", "MEG", "74"),
    alias("ASC", "106", "MEG", "75"),
    alias("ASC", "112", "MEG", "76"),
    alias("MEP", "10", "MEG", "76"),
    alias("ASC", "113", "MEG", "77"),
    alias("MEG", "160", "MEG", "77"),
    alias("MEG", "179", "MEG", "77"),
    alias("MEG", "188", "MEG", "77"),
    alias("MEP", "12", "MEG", "77"),
    alias("MEG", "164", "MEG", "104"),
    alias("MEG", "182", "MEG", "104"),
    alias("MEP", "25", "MEG", "104"),
    alias("ASC", "180", "MEG", "113"),
    alias("MEG", "165", "MEG", "113"),
    alias("MEG", "183", "MEG", "113"),
    alias("BRS", "132", "MEG", "114"),
    alias("PAL", "172", "MEG", "114"),
    alias("CRZ", "129", "MEG", "115"),
    alias("PBL", "107", "MEG", "115"),
    alias("SIT", "212", "MEG", "115"),
    alias("SSH", "162", "MEG", "115"),
    alias("SVI", "173", "MEG", "115"),
    alias("ASC", "187", "MEG", "116"),
    alias("MEG", "168", "MEG", "116"),
    alias("ASC", "188", "MEG", "117"),
    alias("POR", "109", "MEG", "117"),
    alias("ASC", "193", "MEG", "121"),
    alias("MEG", "171", "MEG", "121"),
    alias("MEG", "172", "MEG", "122"),
    alias("ASC", "199", "MEG", "124"),
    alias("MEG", "174", "MEG", "124"),
    alias("PAF", "89", "MEG", "125"),
    alias("SVI", "191", "MEG", "125"),
    alias("30C", "127", "MEG", "130"),
    alias("CRZ", "144", "MEG", "130"),
    alias("MEW", "206", "MEG", "130"),
    alias("PFL", "123", "MEG", "130"),
    alias("SSH", "183", "MEG", "130"),
    alias("SVI", "194", "MEG", "130"),
    alias("PAF", "91", "MEG", "131"),
    alias("SVI", "196", "MEG", "131"),
    alias("MEG", "176", "MEG", "132"),
    alias("MEG", "186", "MEG", "132"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use PickDest::ActorHand;
    use PickZone::{Deck, Hand};
    use RelSeat::{Actor, Opponent};
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let water = EnergyCost::single(Water, 1, 0);
    let gc = EnergyCost::single(Element::Grass, 1, 1);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let take_30_less = |b: &mut prizeline_dsl::ProgramBuilder, damage| {
        b.deal_active_damage(damage)
            .apply_host_lock(HostLockKind::ReduceDamageTaken(30), DURING_OPP_NEXT_TURN);
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Bulbasaur
            "1" => CardDraft {
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
                    b.deal_active_damage(10)
                        .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                })?],
                ..CardDraft::default()
            },
            // Ivysaur
            "2" => CardDraft {
                weakness: Some(Fire),
                retreat: 3,
                evolves_from: Some("Bulbasaur"),
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 60)?],
                ..CardDraft::default()
            },
            // Mega Venusaur ex
            "3" => CardDraft {
                evolves_from: Some("Ivysaur"),
                retreat: 4,
                ability: Some(AbilityDraft {
                    named_group_bit: None,
                    unlimited_per_turn: true,
                    requires_opp_ko_last_turn: false,
                    program: prog(|b| {
                        let any = BoardFilter::Any;
                        let energy = CardFilter::BasicEnergyOfElement(Element::Grass);
                        b.precondition(Condition::CanMoveEnergy {
                            src: any,
                            dst: any,
                            energy,
                        })
                        .move_energy_between(any, any, energy, 1);
                    })?,
                }),
                attacks: vec![attack(
                    EnergyCost::single(Element::Grass, 4, 0),
                    240,
                    |b| {
                        b.deal_active_damage(240).heal_active(30);
                    },
                )?],
                ..base
            },
            // Chikorita
            "8" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?],
                ..CardDraft::default()
            },
            // Bayleef
            "9" => CardDraft {
                evolves_from: Some("Chikorita"),
                retreat: 2,
                attacks: vec![attack(gc, 50, |b| {
                    b.deal_active_damage(50).switch_active_filtered(
                        Opponent,
                        Opponent,
                        BoardFilter::Any,
                    );
                })?],
                ..base
            },
            // Meganium
            "10" => CardDraft {
                passive: PassiveEffect::BasicEnergyProvidesDouble(Grass),
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 2), 140)?],
                ..fire_weak_creature(2, Some("Bayleef"))
            },
            // Celebi
            "12" => CardDraft {
                attacks: vec![
                    attack(leaf, 0, |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::CreatureOrStadiumOfElement(Grass),
                            0,
                            3,
                            PickDest::ActorHand,
                            true,
                        );
                        b.shuffle_deck(Actor);
                    })?,
                    plain_attack(leaf, 30)?,
                ],
                ..fire_weak_creature(1, None)
            },
            // Nuzleaf
            "14" => CardDraft {
                evolves_from: Some("Seedot"),
                weakness: Some(Fire),
                retreat: 2,
                attacks: vec![
                    plain_attack(EnergyCost::single(Grass, 1, 0), 30)?,
                    plain_attack(EnergyCost::single(Grass, 1, 1), 50)?,
                ],
                ..CardDraft::default()
            },
            // Scorbunny
            "26" => CardDraft {
                retreat: 1,
                weakness: Some(Element::Water),
                attacks: vec![attack(EnergyCost::colorless(1), 30, |b| {
                    b.on_heads(|b| {
                        b.deal_active_damage(30);
                    });
                })?],
                ..CardDraft::default()
            },
            // Raboot
            "27" => CardDraft {
                retreat: 1,
                weakness: Some(Element::Water),
                evolves_from: Some("Scorbunny"),
                attacks: vec![attack(EnergyCost::colorless(1), 40, |b| {
                    b.bench_snipe_damage(40);
                })?],
                ..CardDraft::default()
            },
            // Cinderace
            "28" => CardDraft {
                evolves_from: Some("Raboot"),
                weakness: Some(Water),
                retreat: 0,
                setup_place_active: true,
                attacks: vec![attack(cost_c(1), 50, |b| {
                    b.deal_active_damage(50);
                    b.when(Condition::HasBenchCreature(Actor), |b| {
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::BasicEnergy,
                                0,
                                3,
                                PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                                true,
                            );
                            b.shuffle_deck(Actor);
                        });
                    });
                })?],
                ..CardDraft::default()
            },
            // Kyogre
            "34" => CardDraft {
                weakness: Some(Lightning),
                retreat: 3,
                attacks: vec![
                    attack(water, 0, |b| {
                        let basic_water = CardFilter::BasicEnergyOfElement(Water);
                        b.deal_scaled_damage(
                            0,
                            20,
                            DamageScale::ZoneCount(Actor, PickZone::Discard, basic_water),
                            false,
                        );
                        // The public discard pick clamps its mandatory quota to all available matches.
                        pick(
                            b,
                            PickZone::Discard,
                            basic_water,
                            u8::MAX,
                            u8::MAX,
                            PickDest::ActorDeck,
                            true,
                        );
                        b.when(Condition::LastCountPositive, |b| {
                            b.shuffle_deck(Actor);
                        });
                    })?,
                    attack(EnergyCost::single(Water, 2, 1), 130, |b| {
                        b.deal_active_damage(130).discard_host_energy_by_units(2);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Snover
            "35" => CardDraft {
                weakness: Some(Metal),
                retreat: 3,
                attacks: vec![
                    plain_attack(EnergyCost::single(Water, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Water, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Mega Abomasnow ex
            "36" => CardDraft {
                evolves_from: Some("Snover"),
                weakness: Some(Metal),
                retreat: 4,
                attacks: vec![
                    attack(EnergyCost::single(Water, 2, 0), 0, |b| {
                        b.discard_top_deck_count_matching(
                            Actor,
                            6,
                            CardFilter::BasicEnergyOfElement(Water),
                        )
                        .deal_scaled_damage(
                            0,
                            100,
                            DamageScale::LastCount,
                            false,
                        );
                    })?,
                    attack(EnergyCost::single(Water, 3, 0), 200, |b| {
                        take_30_less(b, 200)
                    })?,
                ],
                ..CardDraft::default()
            },
            // Electrike
            "49" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 0), 30, |b| {
                    b.deal_active_damage(30).self_attack_damage(10);
                })?],
                ..CardDraft::default()
            },
            // Mega Manectric ex
            "50" => CardDraft {
                weakness: Some(Fighting),
                evolves_from: Some("Electrike"),
                attacks: vec![
                    attack(EnergyCost::single(Lightning, 2, 0), 120, |b| {
                        b.deal_active_damage(120).apply_host_lock(
                            HostLockKind::PreventDamageFromBasic,
                            THROUGH_NEXT_OPPOSING_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Lightning, 3, 0), 200, |b| {
                        let keep = b.declare_label();
                        let discard = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[keep, discard])
                            .bind_label(keep)
                            .deal_active_damage(200)
                            .jump_to(done)
                            .bind_label(discard)
                            .deal_active_damage(330)
                            .move_host_energy(0, u8::MAX, CardFilter::AnyEnergy, false, false)
                            .bind_label(done);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Abra
            "54" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                attacks: vec![attack(cost_p(), 10, |b| {
                    b.deal_active_damage(10).switch_active(Actor);
                })?],
                ..CardDraft::default()
            },
            // Kadabra
            "55" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Abra"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.draw(Actor, 2);
                })?),
                attacks: vec![plain_attack(cost_p(), 30)?],
                ..CardDraft::default()
            },
            // Alakazam
            "56" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Kadabra"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.draw(Actor, 3);
                })?),
                attacks: vec![attack(cost_p(), 0, |b| {
                    b.place_active_counters_per_hand(2);
                })?],
                ..CardDraft::default()
            },
            // Makuhita
            "72" => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![plain_attack(cost_f(1), 10)?, plain_attack(cost_f(2), 30)?],
                ..CardDraft::default()
            },
            // Hariyama
            "73" => CardDraft {
                weakness: Some(Psychic),
                retreat: 3,
                evolves_from: Some("Makuhita"),
                trigger: Some(trigger(TriggerKind::OnEvolveFromHand, true, None, |b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                attacks: vec![attack(cost_f(3), 210, |b| {
                    b.deal_active_damage(210).self_attack_damage(70);
                })?],
                ..CardDraft::default()
            },
            // Lunatone
            "74" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                ability: Some(ability(Some(LUNAR_GROUP_BIT), false, |b| {
                    b.preconditions([
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::HasSpecies(registry_species("Solrock")),
                        },
                        Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: CardFilter::BasicEnergyOfElement(Fighting),
                            min: 1,
                        },
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::BasicEnergyOfElement(Fighting),
                        1,
                        1,
                        PickDest::ActorDiscard,
                        true,
                    );
                    b.draw(Actor, 3);
                })?),
                attacks: vec![plain_attack(cost_f(2), 50)?],
                ..CardDraft::default()
            },
            // Solrock
            "75" => {
                let lunatone = registry_species("Lunatone");
                CardDraft {
                    weakness: Some(Grass),
                    retreat: 1,
                    attacks: vec![attack(cost_f(1), 70, |b| {
                        b.when(
                            Condition::HasBoardMatching {
                                seat: Actor,
                                filter: BoardFilter::BenchHasSpecies(lunatone),
                            },
                            |b| {
                                b.deal_raw_active_damage(70, false);
                            },
                        );
                    })?],
                    ..CardDraft::default()
                }
            }
            // Riolu
            "76" => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                attacks: vec![attack(cost_f(1), 30, |b| {
                    b.deal_active_damage(30).apply_host_lock(
                        HostLockKind::CantUseAttackSlot,
                        UNTIL_END_OF_NEXT_OWN_TURN,
                    );
                })?],
                ..CardDraft::default()
            },
            // Mega Lucario ex
            "77" => CardDraft {
                weakness: Some(Psychic),
                retreat: 2,
                evolves_from: Some("Riolu"),
                attacks: vec![
                    attack(cost_f(1), 130, |b| {
                        b.deal_active_damage(130);
                        pick(
                            b,
                            PickZone::Discard,
                            CardFilter::BasicEnergyOfElement(Fighting),
                            0,
                            3,
                            PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOnly),
                            true,
                        );
                    })?,
                    attack(cost_f(2), 270, |b| {
                        b.deal_active_damage(270).apply_host_lock(
                            HostLockKind::CantUseAttackSlot,
                            UNTIL_END_OF_NEXT_OWN_TURN,
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Mega Absol ex
            "86" => CardDraft {
                weakness: Some(Grass),
                retreat: 2,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 1), 0, |b| {
                        b.when(Condition::OppActiveDamageCountersEqual(6), |b| {
                            b.ko_opp_active();
                        });
                    })?,
                    attack(EnergyCost::single(Darkness, 2, 1), 200, |b| {
                        b.deal_active_damage(200)
                            .when(Condition::HandNonEmpty(Opponent), |b| {
                                b.with_revealed_opp_hand(|b| {
                                    b.pick_from_zone(
                                        Opponent,
                                        Hand,
                                        CardFilter::Any,
                                        1,
                                        1,
                                        false,
                                        PickDest::ZoneOwnerDiscard,
                                        true,
                                    );
                                });
                            });
                    })?,
                ],
                ..CardDraft::default()
            },
            // Yveltal
            "88" => CardDraft {
                weakness: Some(Lightning),
                resistance: Some(Fighting),
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 20, |b| {
                        b.deal_active_damage(20)
                            .apply_host_lock(HostLockKind::CantRetreatOppActive, 2);
                    })?,
                    plain_attack(EnergyCost::single(Darkness, 2, 1), 110)?,
                ],
                ..CardDraft::default()
            },
            // Mega Kangaskhan ex
            "104" => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                ability: Some(ability(Some(RUN_ERRAND_GROUP_BIT), false, |b| {
                    b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                        .draw(Actor, 2);
                })?),
                attacks: vec![attack(cost_c(3), 200, |b| {
                    b.flip_coins_until_tails().deal_scaled_damage(
                        200,
                        50,
                        DamageScale::LastCount,
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            // Buneary
            "107" => CardDraft {
                weakness: Some(Fighting),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.apply_host_lock(
                            HostLockKind::OppOutgoingDamagePenalty(20),
                            DURING_OPP_NEXT_TURN,
                        );
                    })?,
                    plain_attack(cost_c(1), 10)?,
                ],
                ..CardDraft::default()
            },
            // Acerola's Mischief
            "113" => trainer_draft(|b| {
                b.precondition(Condition::OppPrizesAtMost(2))
                    .choose_board_slot(Actor, BoardFilter::Any)
                    .apply_slot_lock(
                        SlotTarget::Selected,
                        HostLockKind::PreventDamageAndEffectsFromFilter(EX),
                        THROUGH_NEXT_OPPOSING_TURN,
                    );
            })?,
            // Boss's Orders
            "114" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBenchCreature(Opponent))
                        .switch_active(Opponent);
                })?),
                ..CardDraft::default()
            },
            // Energy Switch
            "115" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasBenchCreature(Actor),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::HasAttachedEnergy {
                                special_only: false,
                            },
                        },
                    ])
                    .move_attached_energy(true);
                })?),
                ..CardDraft::default()
            },
            // Fighting Gong
            "116" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::BasicCreatureOrBasicEnergyOfElement(Fighting),
                        0,
                        1,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Forest of Vitality
            "117" => CardDraft {
                passive: PassiveEffect::AllowSameTurnEvolution { element: Grass },
                ..CardDraft::default()
            },
            // Lillie's Determination
            "119" => CardDraft {
                trainer: Some(prog(|b| {
                    b.shuffle_hand_into_deck(Actor).if_else(
                        Condition::OwnPrizesEqual(6),
                        |b| {
                            b.draw(Actor, 8);
                        },
                        |b| {
                            b.draw(Actor, 6);
                        },
                    );
                })?),
                ..CardDraft::default()
            },
            // Mega Signal
            "121" => trainer_draft(|b| {
                b.precondition(Condition::DeckNonEmpty(Actor));
                pick(
                    b,
                    Deck,
                    CardFilter::HasTrait(TRAIT_MEGA),
                    0,
                    1,
                    ActorHand,
                    true,
                );
                b.shuffle_deck(Actor);
            })?,
            // Mystery Garden
            "122" => stadium_draft(|b| {
                b.preconditions([
                    Condition::DeckNonEmpty(Actor),
                    Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Hand,
                        filter: CardFilter::AnyEnergy,
                        min: 1,
                    },
                    Condition::HandAtMostBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::HasElement(Element::Psychic),
                    },
                ])
                .pick_from_zone(
                    Actor,
                    PickZone::Hand,
                    CardFilter::AnyEnergy,
                    1,
                    1,
                    false,
                    PickDest::ActorDiscard,
                    true,
                )
                .draw_until_board_count(Actor, BoardFilter::HasElement(Element::Psychic));
            })?,
            // Premium Power Pro
            "124" => CardDraft {
                trainer: Some(prog(|b| {
                    b.add_turn_damage_boost(
                        BoardFilter::HasElement(Fighting),
                        BoardFilter::ActiveOnly,
                        30,
                    );
                })?),
                ..CardDraft::default()
            },
            // Rare Candy
            "125" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::CanEvolutionSkip)
                        .evolution_skip_basic_to_stage2();
                })?),
                ..CardDraft::default()
            },
            // Repel
            "126" => trainer_draft(|b| {
                b.precondition(Condition::HasBenchCreature(Opponent))
                    .switch_active_filtered(Opponent, Opponent, BoardFilter::Any);
            })?,
            // Risky Ruins
            "127" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnBasicNonDarknessBenchedDuringTurn,
                    false,
                    None,
                    |b| {
                        b.place_counters_on_selected_slot(2);
                    },
                )?),
                ..CardDraft::default()
            },
            // Strange Timepiece
            "128" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::EvolvedOfElement(Psychic),
                    })
                    .devolve_own_slot(Some(Psychic));
                })?),
                ..CardDraft::default()
            },
            // Surfing Beach
            "129" => CardDraft {
                stadium_ability: Some(ability(None, false, |b| {
                    let reserve = BoardFilter::BenchOfElement(Water);
                    b.preconditions([
                        Condition::OwnActiveMatches(BoardFilter::HasElement(Water)),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: reserve,
                        },
                    ])
                    .switch_active_filtered(Actor, Actor, reserve);
                })?),
                ..CardDraft::default()
            },
            // Switch
            "130" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBenchCreature(Actor))
                        .switch_active(Actor);
                })?),
                ..CardDraft::default()
            },
            // Ultra Ball
            "131" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(2),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        2,
                        2,
                        PickDest::ActorDiscard,
                        false,
                    );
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
                ..CardDraft::default()
            },
            // Wally's Compassion
            "132" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::DamagedWithTrait(TRAIT_MEGA),
                    })
                    .heal_slot_and_return_attached_energy(
                        Actor,
                        BoardFilter::DamagedWithTrait(TRAIT_MEGA),
                    );
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Once-per-turn named group shared by every copy of the draw-3 discard ability.
pub(super) const LUNAR_GROUP_BIT: u8 = 9;

/// Disjoint named-group bit for `Mega Kangaskhan ex`'s once-per-turn Active draw
/// ability (Shard 2B budget: bits 4, 5).
pub(super) const RUN_ERRAND_GROUP_BIT: u8 = 4;
