//! `TWM` — Twilight Masquerade: canonical printings, reprint aliases, and card authoring.

use super::shared::{ACTIVE_EX, UNTIL_END_OF_NEXT_OWN_TURN, energy, stadium_draft, trainer_draft};
use super::{CREATURE, ENERGY, TRAINER};
use crate::author::{
    CardDraft, ability, attack, cost_c, cost_p, cost_rp, pick, plain_attack, prog, trigger,
};
use crate::traits::{TRAIT_ANCIENT, TRAIT_FESTIVAL, TRAIT_FUTURE, TRAIT_TERA};
use crate::{PrintingAlias, StandardCardEntry, alias, card_ref, verified};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::bytecode::{
    AttackerAction, DamageScale, HitKind, HostLockKind, SlotAction, SlotTarget, TargetedHits,
    TopDeckRest,
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, COND_BURNED, COND_CONFUSED, COND_POISONED, CardFilter, Condition, Element,
    EnergyCost, PassiveEffect, PickDest, PickZone, RelSeat, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CreatureStage, EffectCategory, ElementType, EnergyKind, ProgramBuilder, TrainerKind,
};

pub(super) const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Grookey",
        canonical_set: "TWM",
        canonical_number: "14",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/14",
            "One Grass pays for 10 damage. Two Grass pay for 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Thwackey",
        canonical_set: "TWM",
        canonical_number: "15",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/15",
            "Each copy can privately tutor one card per turn while its Active has a working Festival Lead. Two Grass pay for a 50-damage hit.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "TWM",
        canonical_number: "17",
        element: Some(ElementType::Grass),
        hp: 40,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: card_ref(
            "limitless:TWM/17; official-rulebook-2026-02",
            "Grass printing: 10 damage, plus 20 more on a heads coin flip",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dipplin",
        canonical_set: "TWM",
        canonical_number: "18",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 80,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/18",
            "Each friendly bench slot occupied adds 20 damage. Festival Grounds permits a second attack, including after a replacement is promoted.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Poltchageist",
        canonical_set: "TWM",
        canonical_number: "20",
        element: Some(ElementType::Grass),
        hp: 30,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::PreventBenchCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/20",
            "On the Bench, its Ability shields only itself against damage and effects from opposing attacks. One Grass deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Sinistcha",
        canonical_set: "TWM",
        canonical_number: "22",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/22",
            "Either attack costs one Grass. Divide four counters across the opposing board, or discard zero to three attached Grass-providing cards from friendly hosts for 70 damage apiece.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Sinistcha ex",
        canonical_set: "TWM",
        canonical_number: "23",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 240,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::DiscardRecovery,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/23",
            "One Colorless places two counters per discarded Basic Grass on a single enemy, then recycles all counted cards into the deck. Grass plus Colorless deals 120 and heals 30 on every friendly creature.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Teal Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "25",
        element: Some(ElementType::Grass),
        hp: 210,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "limitless:TWM/25; limitless:TWM/190; limitless:TWM/211; limitless:TWM/221; limitless:PRE/12; limitless:PRE/145; limitless:PRE/177; limitless:SVP/166; official-rulebook-2026-02",
            "Basic Grass Tera ex, 210 HP, weak Fire, retreat 1; Teal Dance (once during your turn, per copy) attaches a Basic Grass Energy from hand to itself and, if attached, draws a card; [G][G][G] Myriad Leaf Shower does 30 plus 30 per Energy attached to both Active creatures",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chandelure",
        canonical_set: "TWM",
        canonical_number: "38",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fire),
        hp: 130,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/38",
            "Evolves from Lampent. Once per turn each player may be made to draw one card. One Fire deals 30 per card in the opposing hand.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chi-Yu",
        canonical_set: "TWM",
        canonical_number: "39",
        element: Some(ElementType::Fire),
        hp: 110,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TWM/39; official-rulebook-2026-02",
            "Draw two or attack for 60; a Stadium doubles the latter's base damage and is discarded.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Goldeen",
        canonical_set: "TWM",
        canonical_number: "44",
        element: Some(ElementType::Water),
        hp: 50,
        trait_mask: TRAIT_FESTIVAL,
        categories: &[
            EffectCategory::CoinFlipChance,
            EffectCategory::EnergyRemoval,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/44",
            "Festival Lead lets it attack twice while Festival Grounds is in play, including after a knockout and promotion. Two Colorless deal 10, then flip once; heads discards one Energy from the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Froslass",
        canonical_set: "TWM",
        canonical_number: "53",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 90,
        categories: &[
            EffectCategory::PlaceDamageCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/53",
            "Stage 1 from Snorunt. Passive Ability: each Checkup, every creature in play on either side that has an Ability gets one damage counter, Froslass copies excepted. Attack: Water plus one Colorless for 60. Same mechanics: https://limitlesstcg.com/cards/TWM/174, https://limitlesstcg.com/cards/SVP/117.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Froakie",
        canonical_set: "TWM",
        canonical_number: "56",
        element: Some(ElementType::Water),
        hp: 60,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/56",
            "May recruit up to two Basics sharing its name from deck to open Bench slots. Its other attack deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Finizen",
        canonical_set: "TWM",
        canonical_number: "59",
        element: Some(ElementType::Water),
        hp: 70,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/59",
            "One Water deals 30 and prevents the attacker from attacking on its next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Palafin",
        canonical_set: "TWM",
        canonical_number: "60",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 100,
        categories: &[
            EffectCategory::ReactiveTrigger,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/60",
            "Once during its owner's turn, moving from Active to Bench may swap in a Palafin ex searched from deck; attachments, damage, and time in play stay on the slot, the old card goes to the deck, and the deck is shuffled. Water plus Colorless deals 30.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Palafin ex",
        canonical_set: "TWM",
        canonical_number: "61",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Water),
        hp: 340,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/61",
            "Enters play only through Palafin's swap Ability. One Water deals 250 and the attacker cannot attack during its owner's next turn.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Wellspring Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "64",
        element: Some(ElementType::Water),
        hp: 210,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
            EffectCategory::SelfBounceOrShuffle,
            EffectCategory::BenchSnipeDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/64",
            "Basic Water Tera ex, 210 HP, weak Lightning, retreat 1; the Tera rule shields it from all attack damage while Benched. [C] deals 20 and the defending Active cannot retreat during the opponent's next turn. [W][C][C] deals 100, then the attacker may return 3 of its attached Energy cards to its owner's deck (shuffled); only if it does, 120 more goes to one chosen opposing Benched creature (no Weakness/Resistance on the Bench). Aliases TWM/194, TWM/213, PRE/27, PRE/152 checked identical.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Iron Thorns ex",
        canonical_set: "TWM",
        canonical_number: "77",
        element: Some(ElementType::Lightning),
        hp: 230,
        prize_value: 2,
        trait_mask: TRAIT_FUTURE,
        has_rule_box: true,
        categories: &[
            EffectCategory::PlayRestrictionLock,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/77; official-rulebook-2026-02",
            "Basic Lightning ex 230 HP (2 prizes, Future trait); while Active, non-Future Rule Box creatures on both boards have no Abilities; [L][C][C] 140 + move 1 Energy from this attacker to 1 friendly Bench slot; weak Fighting, retreat 4",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Abra",
        canonical_set: "TWM",
        canonical_number: "80",
        element: Some(ElementType::Psychic),
        hp: 40,
        categories: &[
            EffectCategory::SelfBounceOrShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/80",
            "Its controller may use the ability from the Active Spot during their turn to shuffle the creature and its attachments into their deck. Its attack deals 10.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Alakazam",
        canonical_set: "TWM",
        canonical_number: "82",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Psychic),
        hp: 140,
        categories: &[
            EffectCategory::ApplySpecialCondition,
            EffectCategory::MoveDamageCounters,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/82",
            "The first attack Confuses the opposing Active and permits optional redistribution of opposing damage counters. The second deals 10 plus 50 per Energy unit on the opposing Active.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Enamorus",
        canonical_set: "TWM",
        canonical_number: "93",
        element: Some(ElementType::Psychic),
        hp: 120,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/93",
            "The first attack deals 30. The second deals 200 if a type is present on both boards, including either Bench, and 80 otherwise.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Munkidori",
        canonical_set: "TWM",
        canonical_number: "95",
        element: Some(ElementType::Psychic),
        hp: 110,
        categories: &[
            EffectCategory::MoveDamageCounters,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: card_ref(
            "limitless:TWM/95; official-rulebook-2026-02",
            "Darkness-gated once-per-turn move up to 3 counters + Confused attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Greninja ex",
        canonical_set: "TWM",
        canonical_number: "106",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Fighting),
        hp: 310,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::EnergyRemoval,
            EffectCategory::BenchSnipeDamage,
            EffectCategory::PreventBenchAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/106",
            "After 170 damage, the attacker may privately fetch one card and shuffle. The other attack hits two distinct opposing targets for 120 apiece (one if alone) before discarding two attached Energy units.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Okidogi",
        canonical_set: "TWM",
        canonical_number: "111",
        element: Some(ElementType::Fighting),
        hp: 130,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/111",
            "Two Fighting units pay for a 70-damage attack. Providing Darkness on this host raises its HP ceiling by 100 and adds 100 to its attacks against the opposing Active before type modifiers.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Cornerstone Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "112",
        element: Some(ElementType::Fighting),
        hp: 210,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/112",
            "Opposing attackers with an Ability deal no damage to this host. Its 140 damage bypasses W/R and defensive effects.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Brute Bonnet",
        canonical_set: "TWM",
        canonical_number: "118",
        element: Some(ElementType::Darkness),
        hp: 120,
        trait_mask: TRAIT_ANCIENT,
        categories: &[
            EffectCategory::ApplySpecialCondition,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/118",
            "The first attack inflicts Poison. The second starts at 50 and gains another 50 per existing counter on the defender.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Heatran",
        canonical_set: "TWM",
        canonical_number: "123",
        element: Some(ElementType::Metal),
        hp: 140,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::EnergyRemoval,
            EffectCategory::ReactiveTrigger,
            EffectCategory::ApplySpecialCondition,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/123",
            "An opposing attack that damages an Active Heatran burns its attacker, including on a knockout. Steel Burst consumes every attached card providing Metal and scores 50 per card.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "TWM",
        canonical_number: "126",
        element: Some(ElementType::Dragon),
        hp: 40,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TWM/126; official-rulebook-2026-02",
            "Dragon printing: attack searching the deck for 1 Pokemon to hand, plus a vanilla 30-damage attack",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dreepy",
        canonical_set: "TWM",
        canonical_number: "128",
        element: Some(ElementType::Dragon),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:TWM/128; official-rulebook-2026-02",
            "Basic Dragon Pokemon; two vanilla attacks",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Drakloak",
        canonical_set: "TWM",
        canonical_number: "129",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Dragon),
        hp: 90,
        categories: &[
            EffectCategory::TopDeckSplit,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TWM/129; official-rulebook-2026-02",
            "Once-per-turn top-2 peek: 1 to hand, 1 to bottom of deck",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Dragapult ex",
        canonical_set: "TWM",
        canonical_number: "130",
        stage: Some(CreatureStage::Stage2),
        element: Some(ElementType::Dragon),
        hp: 320,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlaceDamageCounters,
        ],
        provenance: card_ref(
            "limitless:TWM/130; official-rulebook-2026-02",
            "Tera bench attack-damage prevention + 200 active + 6 bench counters",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tatsugiri",
        canonical_set: "TWM",
        canonical_number: "131",
        element: Some(ElementType::Dragon),
        hp: 70,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/131",
            "Only while Active, privately inspect up to the first six cards, show at most one Supporter taken into hand, and shuffle the rest into the deck. The attack hits for 50. Equivalent printings: https://limitlesstcg.com/cards/TWM/186 and https://limitlesstcg.com/cards/SVP/118.",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Bloodmoon Ursaluna ex",
        canonical_set: "TWM",
        canonical_number: "141",
        element: Some(ElementType::Colorless),
        hp: 260,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/141; official-rulebook-2026-02",
            "Basic Colorless ex 260 HP (2 prizes); passive reduces Colorless attack cost by 1 per Prize taken by opponent; [C][C][C][C][C] 240 and cannot attack on owner's next turn; weak Fighting, retreat 3",
        ),
        ..CREATURE
    },
    StandardCardEntry {
        canonical_name: "Accompanying Flute",
        canonical_set: "TWM",
        canonical_number: "142",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/142",
            "Reveal the opponent's top five cards; the user may bench any of the Basic creatures among them onto the opponent's side, and the rest are shuffled back into that deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Bug Catching Set",
        canonical_set: "TWM",
        canonical_number: "143",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/143",
            "Inspect seven. Move zero to two revealed Grass creatures or basic Grass Energy to hand, then shuffle the remaining deck.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Carmine",
        canonical_set: "TWM",
        canonical_number: "145",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/145",
            "Supporter that is legal on the very first turn of the player who starts. Its player throws away the rest of their hand, then draws five.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Community Center",
        canonical_set: "TWM",
        canonical_number: "146",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/146",
            "Once per player's turn, after that player has played a Supporter from hand this turn, they may remove 10 damage from each of their creatures. Unusable when none of their creatures is damaged.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Enhanced Hammer",
        canonical_set: "TWM",
        canonical_number: "148",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::EnergyRemoval],
        provenance: card_ref(
            "limitless:TWM/148; official-rulebook-2026-02",
            "Discard 1 Special Energy attached to 1 opponent Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Festival Grounds",
        canonical_set: "TWM",
        canonical_number: "149",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/149",
            "An attached Energy clears existing conditions and shields its host against new ones on either side.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Handheld Fan",
        canonical_set: "TWM",
        canonical_number: "150",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ReactiveTrigger],
        provenance: card_ref(
            "limitless:TWM/150; official-rulebook-2026-02",
            "Active host taking attack damage redirects an attacking Energy to its owner's Bench.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Hassel",
        canonical_set: "TWM",
        canonical_number: "151",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/151",
            "Gated on a friendly Knock Out during the previous opposing turn. Privately keep one to three of the first eight deck cards, then randomize the rest back in.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Jamming Tower",
        canonical_set: "TWM",
        canonical_number: "153",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::PlayRestrictionLock],
        provenance: card_ref(
            "limitless:TWM/153; official-rulebook-2026-02",
            "Suspend attached Tool effects for both players.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Kieran",
        canonical_set: "TWM",
        canonical_number: "154",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[
            EffectCategory::SwitchActive,
            EffectCategory::ContinuousStatModifier,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/154",
            "Pick one mode: swap the user's Active with a Benched creature they pick (offered only with a Bench), or for the rest of this turn the user's attacks deal 30 extra damage to an opposing Active ex or V, added before Weakness/Resistance.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lana's Aid",
        canonical_set: "TWM",
        canonical_number: "155",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:TWM/155; official-rulebook-2026-02",
            "Recover up to 3 non-Rule-Box Pokemon and/or Basic Energy from discard to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lucian",
        canonical_set: "TWM",
        canonical_number: "157",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[
            EffectCategory::HandShuffleDraw,
            EffectCategory::CoinFlipChance,
        ],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/157",
            "Both hands go to the bottom of their decks in random order. If at least one card moved, each seat flips once and draws six on heads or three on tails.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Lucky Helmet",
        canonical_set: "TWM",
        canonical_number: "158",
        trainer_kind: Some(TrainerKind::Tool),
        categories: &[EffectCategory::ReactiveTrigger, EffectCategory::DrawCards],
        provenance: card_ref(
            "limitless:TWM/158; official-rulebook-2026-02",
            "Tool: when Active host is damaged by opp attack (even if KO'd), draw 2",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Scoop Up Cyclone",
        canonical_set: "TWM",
        canonical_number: "162",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::SelfBounceOrShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/162",
            "ACE SPEC. Return one of the user's creatures, with every card attached to or under it, to the hand.",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Secret Box",
        canonical_set: "TWM",
        canonical_number: "163",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/163; official-rulebook-2026-02",
            "ACE SPEC Item: requires discarding 3 other hand cards; search deck for up to 1 Item, 1 Tool, 1 Supporter, and 1 Stadium, reveal to hand, then shuffle",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Unfair Stamp",
        canonical_set: "TWM",
        canonical_number: "165",
        trainer_kind: Some(TrainerKind::Item),
        is_ace_spec: true,
        categories: &[EffectCategory::HandShuffleDraw],
        provenance: card_ref(
            "limitless:TWM/165; official-rulebook-2026-02",
            "ACE SPEC; gated on opp KO last turn; both shuffle hand, draw 5 / 2",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Boomerang Energy",
        canonical_set: "TWM",
        canonical_number: "166",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: verified(
            "https://limitlesstcg.com/cards/TWM/166",
            "One Colorless unit. When its own host's attack effect sends it to the discard, it is reattached to that host once the attack finishes; other discards (retreat payment, opposing effects) keep it in the pile.",
        ),
        ..ENERGY
    },
    StandardCardEntry {
        canonical_name: "Legacy Energy",
        canonical_set: "TWM",
        canonical_number: "167",
        energy_kind: Some(EnergyKind::Special),
        element: Some(ElementType::Colorless),
        is_ace_spec: true,
        provenance: card_ref(
            "limitless:TWM/167; official-rulebook-2026-02",
            "One flexible unit; the first qualifying attack-damage knockout reduces the prize award.",
        ),
        ..ENERGY
    },
];

/// Functional reprints that resolve to a canonical printing in this set.
pub(super) const PRINTING_ALIASES: &[PrintingAlias] = &[
    alias("PRE", "10", "TWM", "18"),
    alias("TWM", "170", "TWM", "18"),
    alias("TWM", "171", "TWM", "20"),
    alias("TWM", "189", "TWM", "23"),
    alias("TWM", "210", "TWM", "23"),
    alias("PRE", "12", "TWM", "25"),
    alias("PRE", "145", "TWM", "25"),
    alias("PRE", "177", "TWM", "25"),
    alias("SVP", "166", "TWM", "25"),
    alias("TWM", "190", "TWM", "25"),
    alias("TWM", "211", "TWM", "25"),
    alias("TWM", "221", "TWM", "25"),
    alias("PRE", "20", "TWM", "44"),
    alias("SVP", "117", "TWM", "53"),
    alias("TWM", "174", "TWM", "53"),
    alias("PRE", "151", "TWM", "61"),
    alias("SVP", "126", "TWM", "61"),
    alias("TWM", "193", "TWM", "61"),
    alias("PRE", "27", "TWM", "64"),
    alias("PRE", "152", "TWM", "64"),
    alias("TWM", "194", "TWM", "64"),
    alias("TWM", "213", "TWM", "64"),
    alias("PRE", "32", "TWM", "77"),
    alias("TWM", "196", "TWM", "77"),
    alias("PRE", "57", "TWM", "111"),
    alias("SFA", "74", "TWM", "111"),
    alias("PRE", "58", "TWM", "112"),
    alias("TWM", "185", "TWM", "126"),
    alias("SVP", "118", "TWM", "131"),
    alias("TWM", "186", "TWM", "131"),
    alias("PRE", "168", "TWM", "141"),
    alias("SVP", "177", "TWM", "141"),
    alias("TWM", "202", "TWM", "141"),
    alias("TWM", "216", "TWM", "141"),
    alias("TWM", "222", "TWM", "141"),
    alias("PRE", "102", "TWM", "143"),
    alias("PRE", "108", "TWM", "149"),
    alias("TWM", "205", "TWM", "151"),
    alias("ASC", "261", "TWM", "153"),
    alias("DRI", "243", "TWM", "153"),
    alias("PRE", "113", "TWM", "154"),
    alias("PRE", "174", "TWM", "154"),
    alias("TWM", "206", "TWM", "154"),
    alias("TWM", "218", "TWM", "154"),
    alias("TWM", "208", "TWM", "157"),
    alias("PLB", "95", "TWM", "162"),
    alias("PRE", "128", "TWM", "162"),
];

pub(super) fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water};
    use RelSeat::{Actor, Opponent};
    let fire_colorless = EnergyCost::single(Fire, 1, 1);
    let fire_weak_creature = |retreat, evolves_from| CardDraft {
        weakness: Some(Element::Fire),
        retreat,
        evolves_from,
        ..CardDraft::default()
    };
    let leaf = EnergyCost::single(Grass, 1, 0);
    let water = EnergyCost::single(Water, 1, 0);
    let grass = EnergyCost::single(Element::Grass, 1, 0);
    let gc = EnergyCost::single(Element::Grass, 1, 1);
    let base = CardDraft {
        weakness: Some(Element::Fire),
        retreat: 1,
        ..CardDraft::default()
    };
    let build = || -> Result<Option<CardDraft>, BuildError> {
        Ok(Some(match entry.canonical_number {
            // Grookey
            "14" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![
                    plain_attack(EnergyCost::single(Grass, 1, 0), 10)?,
                    plain_attack(EnergyCost::single(Grass, 2, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Thwackey
            "15" => CardDraft {
                evolves_from: Some("Grookey"),
                weakness: Some(Fire),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::OwnActiveHasAbilityWithTrait(TRAIT_FESTIVAL),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::Any,
                        1,
                        1,
                        PickDest::ActorHand,
                        false,
                    );
                    b.shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(EnergyCost::single(Grass, 2, 0), 50)?],
                ..Default::default()
            },
            // Applin
            "17" => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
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
            // Dipplin
            "18" => CardDraft {
                passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
                attacks: vec![attack(leaf, 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                        false,
                    );
                })?],
                ..fire_weak_creature(2, Some("Applin"))
            },
            // Poltchageist
            "20" => CardDraft {
                passive: PassiveEffect::PreventBenchDamageAndEffectsToSelf,
                attacks: vec![plain_attack(grass, 10)?],
                ..base
            },
            // Sinistcha
            "22" => CardDraft {
                evolves_from: Some("Poltchageist"),
                attacks: vec![
                    attack(grass, 0, |b| {
                        b.targeted_hits(counters(4, 1, 0, DamageScale::None));
                    })?,
                    attack(grass, 0, |b| {
                        b.discard_own_board_energy_filtered(
                            CardFilter::EnergyProviding(Element::Grass),
                            BoardFilter::Any,
                            0,
                            3,
                        )
                        .deal_scaled_damage(
                            0,
                            70,
                            DamageScale::LastCount,
                            false,
                        );
                    })?,
                ],
                ..base
            },
            // Sinistcha ex
            "23" => CardDraft {
                evolves_from: Some("Poltchageist"),
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        let filter = CardFilter::BasicEnergyOfElement(Element::Grass);
                        b.when(
                            Condition::HasZoneMatching {
                                seat: Actor,
                                zone: PickZone::Discard,
                                filter,
                                min: 1,
                            },
                            |b| {
                                b.targeted_hits(counters(
                                    1,
                                    0,
                                    2,
                                    DamageScale::ZoneCount(Actor, PickZone::Discard, filter),
                                ));
                                pick(
                                    b,
                                    PickZone::Discard,
                                    filter,
                                    u8::MAX,
                                    u8::MAX,
                                    PickDest::ActorDeck,
                                    true,
                                );
                                b.shuffle_deck(Actor);
                            },
                        );
                    })?,
                    attack(gc, 120, |b| {
                        b.deal_active_damage(120).heal_board(Actor, 30);
                    })?,
                ],
                ..base
            },
            // Teal Mask Ogerpon ex
            "25" => {
                let grass = CardFilter::BasicEnergyOfElement(Grass);
                CardDraft {
                    weakness: Some(Fire),
                    retreat: 1,
                    // "Once during your turn" binds each copy separately: no named group.
                    ability: Some(ability(None, false, |b| {
                        b.precondition(Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: grass,
                            min: 1,
                        });
                        // The precondition guarantees the attach, so the draw that is
                        // conditional on attaching always follows (an empty deck draws 0).
                        pick(
                            b,
                            PickZone::Hand,
                            grass,
                            1,
                            1,
                            PickDest::AttachToHost,
                            false,
                        );
                        b.draw(Actor, 1);
                    })?),
                    attacks: vec![attack(EnergyCost::single(Grass, 3, 0), 30, |b| {
                        b.deal_scaled_damage(30, 30, DamageScale::BothActivesAttachedEnergy, false);
                    })?],
                    ..CardDraft::default()
                }
            }
            // Chandelure
            "38" => CardDraft {
                evolves_from: Some("Lampent"),
                weakness: Some(Water),
                retreat: 2,
                ability: Some(ability(None, false, |b| {
                    b.any_preconditions([
                        Condition::DeckNonEmpty(Actor),
                        Condition::DeckNonEmpty(Opponent),
                    ])
                    .draw(Actor, 1)
                    .draw(Opponent, 1);
                })?),
                attacks: vec![attack(EnergyCost::single(Fire, 1, 0), 0, |b| {
                    b.deal_scaled_damage(0, 30, DamageScale::HandSize(Opponent), false);
                })?],
                ..CardDraft::default()
            },
            // Chi-Yu
            "39" => CardDraft {
                weakness: Some(Water),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        b.draw(Actor, 2);
                    })?,
                    attack(fire_colorless, 60, |b| {
                        b.if_else(
                            Condition::StadiumInPlay,
                            |b| {
                                b.deal_active_damage(120).discard_stadium();
                            },
                            |b| {
                                b.deal_active_damage(60);
                            },
                        );
                    })?,
                ],
                ..CardDraft::default()
            },
            // Goldeen
            "44" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                passive: PassiveEffect::AllowSecondAttackWhileConditionShieldStadium,
                attacks: vec![attack(cost_c(2), 10, |b| {
                    b.deal_active_damage(10).on_heads(|b| {
                        b.slot_op(
                            SlotTarget::OppActive,
                            SlotAction::DiscardEnergy {
                                special_only: false,
                            },
                        );
                    });
                })?],
                ..CardDraft::default()
            },
            // Froslass
            "53" => CardDraft {
                evolves_from: Some("Snorunt"),
                weakness: Some(Metal),
                retreat: 1,
                passive: PassiveEffect::CheckupPlaceCountersOnAbilities { counters: 1 },
                attacks: vec![plain_attack(EnergyCost::single(Water, 1, 1), 60)?],
                ..CardDraft::default()
            },
            // Froakie
            "56" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(water, 0, |b| {
                        b.when(Condition::HasBenchSpace(Actor), |b| {
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::SameSpeciesAsSource,
                                0,
                                2,
                                PickDest::ActorBench,
                                false,
                            );
                            b.shuffle_deck(Actor);
                        });
                    })?,
                    plain_attack(water, 10)?,
                ],
                ..CardDraft::default()
            },
            // Finizen
            "59" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Water, 1, 0), 30, |b| {
                    b.deal_active_damage(30)
                        .apply_host_lock(HostLockKind::CantAttack, 3);
                })?],
                ..CardDraft::default()
            },
            // Palafin
            "60" => {
                let palafin_ex = registry_species("Palafin ex")?;
                CardDraft {
                    evolves_from: Some("Finizen"),
                    weakness: Some(Lightning),
                    retreat: 1,
                    trigger: Some(trigger(
                        TriggerKind::OnMoveActiveToBench,
                        true,
                        None,
                        |b| {
                            b.precondition(Condition::DeckNonEmpty(Actor))
                                .swap_host_with_deck_card(CardFilter::HasSpecies(palafin_ex));
                        },
                    )?),
                    attacks: vec![plain_attack(EnergyCost::single(Water, 1, 1), 30)?],
                    ..CardDraft::default()
                }
            }
            // Palafin ex
            "61" => CardDraft {
                evolves_from: Some("Finizen"),
                weakness: Some(Lightning),
                retreat: 2,
                enter_only_via_effect: true,
                attacks: vec![attack(EnergyCost::single(Water, 1, 0), 250, |b| {
                    b.deal_active_damage(250)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            // Wellspring Mask Ogerpon ex
            "64" => CardDraft {
                weakness: Some(Lightning),
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 20, |b| {
                        b.deal_active_damage(20).apply_host_lock(
                            HostLockKind::CantRetreatOppActive,
                            UNTIL_END_OF_OPP_NEXT_TURN,
                        );
                    })?,
                    attack(EnergyCost::single(Water, 1, 2), 100, |b| {
                        // Mode 0 declines; mode 1 (offered only while 3 Energy cards are
                        // attached) pays the shuffle and earns the Bench hit.
                        let decline = b.declare_label();
                        let pump = b.declare_label();
                        let done = b.declare_label();
                        b.deal_active_damage(100)
                            .choose_mode_to_when(&[
                                (None, decline),
                                (
                                    Some(Condition::HostEnergyUnitsAtLeast {
                                        element: None,
                                        min: TORRENTIAL_PUMP_SHUFFLE,
                                    }),
                                    pump,
                                ),
                            ])
                            .bind_label(decline)
                            .jump_to(done)
                            .bind_label(pump)
                            .shuffle_host_energy_by_units_to_deck(TORRENTIAL_PUMP_SHUFFLE)
                            .bench_snipe_filtered(120, BoardFilter::BenchOnly, false, 1)
                            .bind_label(done);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Iron Thorns ex
            "77" => CardDraft {
                weakness: Some(Fighting),
                retreat: 4,
                passive: PassiveEffect::LockAbilitiesWhileActive {
                    filter: BoardFilter::RuleBoxWithoutTrait(TRAIT_FUTURE),
                    opp_active_only: false,
                },
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 2), 140, |b| {
                    b.deal_active_damage(140).move_host_energy_to_bench(false);
                })?],
                ..CardDraft::default()
            },
            // Abra
            "80" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::HostIsActive)
                        .bounce_or_shuffle_host(true)
                        .shuffle_deck(Actor);
                })?),
                attacks: vec![plain_attack(cost_p(), 10)?],
                ..CardDraft::default()
            },
            // Alakazam
            "82" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Kadabra"),
                attacks: vec![
                    attack(cost_p(), 0, |b| {
                        b.apply_condition(Opponent, COND_CONFUSED)
                            .move_opp_damage_counters(u8::MAX)
                            // An expanded Bench can hold more than one byte's worth of counters.
                            .when(Condition::LastCountAtLeast(u8::MAX), |b| {
                                b.move_opp_damage_counters(u8::MAX);
                            });
                    })?,
                    attack(cost_p(), 10, |b| {
                        b.deal_scaled_damage(10, 50, DamageScale::OppActiveAttachedEnergy, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Enamorus
            "93" => CardDraft {
                weakness: Some(Metal),
                retreat: 1,
                attacks: vec![
                    plain_attack(cost_c(1), 30)?,
                    attack(EnergyCost::single(Psychic, 1, 2), 80, shared_type_attack)?,
                ],
                ..CardDraft::default()
            },
            // Munkidori
            "95" => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([
                        Condition::HostHasEnergy(Darkness),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::Damaged,
                        },
                    ])
                    .move_damage_counters(3);
                })?),
                attacks: vec![attack(EnergyCost::single(Psychic, 1, 1), 60, |b| {
                    b.deal_active_damage(60)
                        .apply_condition(Opponent, COND_CONFUSED);
                })?],
                ..CardDraft::default()
            },
            // Greninja ex
            "106" => CardDraft {
                evolves_from: Some("Frogadier"),
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![
                    attack(water, 170, |b| {
                        b.deal_active_damage(170);
                        b.when(Condition::DeckNonEmpty(Actor), |b| {
                            let skip = b.declare_label();
                            let search = b.declare_label();
                            b.choose_mode_to(&[skip, search]).bind_label(search);
                            pick(
                                b,
                                PickZone::Deck,
                                CardFilter::Any,
                                1,
                                1,
                                PickDest::ActorHand,
                                false,
                            );
                            b.shuffle_deck(Actor).bind_label(skip);
                        });
                    })?,
                    attack(EnergyCost::single(Water, 1, 2), 0, |b| {
                        // Attached Energy modifiers still apply during damage calculation.
                        // https://www.pokemon-card.com/rules/faq/search.php?freeword=ぶんしんれんだ&regulation_faq_main_item1=all
                        b.bench_snipe_filtered(120, BoardFilter::Any, false, 2)
                            .discard_host_energy_by_units(2);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Okidogi
            "111" => {
                let dark = Condition::HostHasEnergy(Darkness);
                CardDraft {
                    weakness: Some(Psychic),
                    retreat: 2,
                    attacks: vec![plain_attack(EnergyCost::single(Fighting, 2, 0), 70)?],
                    ..Default::default()
                }
                .gated_passive(Some(dark), PassiveEffect::MaxHpBonus { amount: 100 })
                .passive2(
                    Some(dark),
                    PassiveEffect::HostDamageBoostVsFilter {
                        defender: BoardFilter::ActiveOnly,
                        require_non_rule_box: false,
                        amount: 100,
                    },
                )
            }
            // Cornerstone Mask Ogerpon ex
            "112" => CardDraft {
                weakness: Some(Grass),
                retreat: 1,
                passive: PassiveEffect::PreventDamageFromOppWithAbility,
                attacks: vec![attack(EnergyCost::single(Fighting, 1, 2), 140, |b| {
                    b.deal_raw_active_damage(140, true);
                })?],
                ..CardDraft::default()
            },
            // Brute Bonnet
            "118" => CardDraft {
                weakness: Some(Grass),
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::single(Darkness, 1, 0), 0, |b| {
                        b.apply_condition(Opponent, COND_POISONED);
                    })?,
                    attack(EnergyCost::single(Darkness, 3, 0), 50, |b| {
                        b.deal_scaled_damage(50, 50, DamageScale::OppActiveDamageCounters, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Heatran
            "123" => CardDraft {
                weakness: Some(Fire),
                resistance: Some(Grass),
                retreat: 4,
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.act_on_attacker(AttackerAction::ApplyCondition(COND_BURNED));
                    },
                )?),
                attacks: vec![attack(EnergyCost::single(Metal, 1, 2), 0, |b| {
                    b.move_host_energy(
                        0,
                        u8::MAX,
                        CardFilter::EnergyProviding(Metal),
                        false,
                        false,
                    )
                    .deal_scaled_damage(0, 50, DamageScale::LastCount, false);
                })?],
                ..CardDraft::default()
            },
            // Applin
            "126" => CardDraft {
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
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
                    })?,
                    plain_attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // Dreepy
            "128" => CardDraft {
                retreat: 1,
                attacks: vec![plain_attack(cost_p(), 10)?, plain_attack(cost_rp(), 40)?],
                ..CardDraft::default()
            },
            // Drakloak
            "129" => CardDraft {
                retreat: 1,
                evolves_from: Some("Dreepy"),
                ability: Some(ability(None, false, |b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_split(2);
                })?),
                attacks: vec![plain_attack(cost_rp(), 70)?],
                ..CardDraft::default()
            },
            // Dragapult ex
            "130" => CardDraft {
                retreat: 1,
                evolves_from: Some("Drakloak"),
                attacks: vec![
                    plain_attack(cost_c(1), 70)?,
                    attack(cost_rp(), 200, |b| {
                        b.deal_active_damage(200).distribute_bench_counters(6);
                    })?,
                ],
                ..CardDraft::default()
            },
            // Tatsugiri
            "131" => CardDraft {
                retreat: 1,
                ability: Some(ability(None, false, |b| {
                    b.preconditions([Condition::HostIsActive, Condition::DeckNonEmpty(Actor)])
                        .top_deck_pick_revealed(
                            6,
                            0,
                            1,
                            CardFilter::Supporter,
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                attacks: vec![plain_attack(EnergyCost::dual(Fire, 1, Water, 1, 0), 50)?],
                ..CardDraft::default()
            },
            // Bloodmoon Ursaluna ex
            "141" => CardDraft {
                weakness: Some(Fighting),
                retreat: 3,
                passive: PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken,
                attacks: vec![attack(cost_c(5), 240, |b| {
                    b.deal_active_damage(240)
                        .apply_host_lock(HostLockKind::CantAttack, UNTIL_END_OF_NEXT_OWN_TURN);
                })?],
                ..CardDraft::default()
            },
            // Accompanying Flute
            "142" => trainer_draft(|b| {
                b.preconditions([
                    Condition::DeckNonEmpty(Opponent),
                    Condition::HasBenchSpace(Opponent),
                ])
                .reveal_top_to_bench(
                    Opponent,
                    5,
                    5,
                    CardFilter::BasicCreature { max_hp: None },
                );
            })?,
            // Bug Catching Set
            "143" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_revealed(
                            7,
                            0,
                            2,
                            CardFilter::CreatureOrBasicEnergyOfElement(Grass),
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                ..CardDraft::default()
            },
            // Carmine
            "145" => CardDraft {
                allow_turn_one_first_supporter: true,
                trainer: Some(prog(|b| {
                    b.any_preconditions([
                        Condition::DeckNonEmpty(RelSeat::Actor),
                        Condition::HasHandDiscardable(1),
                    ])
                    .discard_hand_down_to(RelSeat::Actor, 0)
                    .draw(RelSeat::Actor, 5);
                })?),
                ..CardDraft::default()
            },
            // Community Center
            "146" => stadium_draft(|b| {
                b.preconditions([
                    Condition::SupporterPlayedThisTurn { trait_mask: 0 },
                    Condition::HasBoardMatching {
                        seat: Actor,
                        filter: BoardFilter::Damaged,
                    },
                ])
                .heal_board(Actor, 10);
            })?,
            // Enhanced Hammer
            "148" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBoardMatching {
                        seat: Opponent,
                        filter: BoardFilter::HasAttachedEnergy { special_only: true },
                    })
                    .discard_opp_energy(true);
                })?),
                ..CardDraft::default()
            },
            // Festival Grounds
            "149" => CardDraft {
                passive: PassiveEffect::ClearAndPreventConditionsWithEnergyStadium,
                ..CardDraft::default()
            },
            // Handheld Fan
            "150" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.move_opp_active_energy_to_bench();
                    },
                )?),
                ..CardDraft::default()
            },
            // Hassel
            "151" => trainer_draft(|b| {
                b.preconditions([Condition::OppKoLastTurn, Condition::DeckNonEmpty(Actor)])
                    .top_deck_pick(8, 1, 3, CardFilter::Any, TopDeckRest::ShuffleIntoDeck);
            })?,
            // Jamming Tower
            "153" => CardDraft {
                passive: PassiveEffect::DisableAllToolsStadium,
                ..CardDraft::default()
            },
            // Kieran
            "154" => trainer_draft(|b| {
                let switch = b.declare_label();
                let boost = b.declare_label();
                b.choose_mode_to_when(&[
                    (Some(Condition::HasBenchCreature(Actor)), switch),
                    (None, boost),
                ])
                .bind_label(switch)
                .switch_active(Actor)
                .halt()
                .bind_label(boost)
                .add_turn_damage_boost(BoardFilter::Any, ACTIVE_EX, 30);
            })?,
            // Lana's Aid
            "155" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::NonRuleBoxOrBasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::NonRuleBoxOrBasicEnergy,
                        1,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            // Lucian
            "157" => trainer_draft(|b| {
                let actor_moved = b.declare_label();
                let draws = b.declare_label();
                b.any_preconditions([
                    Condition::HasHandDiscardable(1),
                    Condition::HandNonEmpty(Opponent),
                ])
                .shuffle_hand_to_bottom_deck(Actor)
                .jump_if_to(Condition::LastCountPositive, actor_moved)
                .shuffle_hand_to_bottom_deck(Opponent)
                .jump_if_to(Condition::LastCountPositive, draws)
                .halt()
                .bind_label(actor_moved)
                .shuffle_hand_to_bottom_deck(Opponent)
                .bind_label(draws);
                for seat in [Actor, Opponent] {
                    b.coin_flip(
                        |b| {
                            b.draw(seat, 6);
                        },
                        |b| {
                            b.draw(seat, 3);
                        },
                    );
                }
            })?,
            // Lucky Helmet
            "158" => CardDraft {
                trigger: Some(trigger(
                    TriggerKind::OnActiveDamagedByOppAttack,
                    false,
                    None,
                    |b| {
                        b.draw(Actor, 2);
                    },
                )?),
                ..CardDraft::default()
            },
            // Scoop Up Cyclone
            "162" => trainer_draft(|b| {
                b.bounce_slots(Actor, BoardFilter::Any, 1, false, false);
            })?,
            // Secret Box
            "163" => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasHandDiscardable(3),
                        Condition::DeckNonEmpty(Actor),
                    ]);
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        3,
                        3,
                        PickDest::ActorDiscard,
                        false,
                    );
                    for filter in [
                        CardFilter::Item,
                        CardFilter::Tool,
                        CardFilter::Supporter,
                        CardFilter::Stadium,
                    ] {
                        pick(b, PickZone::Deck, filter, 0, 1, PickDest::ActorHand, true);
                    }
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // Unfair Stamp
            "165" => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::OppKoLastTurn)
                        .shuffle_hand_into_deck(Actor)
                        .shuffle_hand_into_deck(Opponent)
                        .draw(Actor, 5)
                        .draw(Opponent, 2);
                })?),
                ..CardDraft::default()
            },
            // Boomerang Energy
            "166" => energy(EnergyProvision::ReturnAfterHostAttackDiscard),
            // Legacy Energy
            "167" => CardDraft {
                energy_provision: EnergyProvision::AnyElement(1),
                passive: PassiveEffect::ReducePrizeTakenByOneOncePerGame,
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    };
    build().transpose()
}

/// Energy cards Torrential Pump shuffles back as its optional cost.
const TORRENTIAL_PUMP_SHUFFLE: u8 = 3;

/// A lock placed on the opposing Active lasts through the opponent's next turn only.
const UNTIL_END_OF_OPP_NEXT_TURN: u8 = 2;

fn counters(picks: u8, base: u16, per_unit: u16, scale: DamageScale) -> TargetedHits {
    TargetedHits {
        seat: Opponent,
        filter: BoardFilter::Any,
        picks,
        distinct: false,
        all_matching: false,
        per_slot_coin: false,
        base,
        per_unit,
        scale,
        kind: HitKind::Counters,
    }
}

/// Species id `compile_standard_card_pool` assigns to `name` (first registry index + 1).
fn registry_species(name: &str) -> Result<u16, BuildError> {
    crate::all_standard_cards()
        .iter()
        .position(|e| e.canonical_name == name)
        .map(|i| i as u16 + 1)
        .ok_or(BuildError::Verify(
            prizeline_dsl::VerifyError::InvalidPredicate("missing registered species"),
        ))
}

fn shared_type_attack(b: &mut ProgramBuilder) {
    use Element::{
        Colorless, Darkness, Dragon, Fighting, Fire, Grass, Lightning, Metal, Psychic, Water,
    };

    let bonus = b.declare_label();
    let end = b.declare_label();
    for element in [
        Colorless, Grass, Fire, Water, Lightning, Psychic, Fighting, Darkness, Metal, Dragon,
    ] {
        let filter = BoardFilter::HasElement(element);
        b.when(
            Condition::HasBoardMatching {
                seat: Actor,
                filter,
            },
            |b| {
                b.jump_if_to(
                    Condition::HasBoardMatching {
                        seat: Opponent,
                        filter,
                    },
                    bonus,
                );
            },
        );
    }
    b.deal_active_damage(80)
        .jump_to(end)
        .bind_label(bonus)
        .deal_active_damage(200)
        .bind_label(end);
}
