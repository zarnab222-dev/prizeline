//! IP-free synthetic 60-card fixtures (generic creature/trainer/energy archetypes)
//! for tests, benches, and downstream ABI smoke tests. Not real cards.

use prizeline_core::{
    AbilityDef, AttackDef, AttackEffect, CardDef, CardDefId, CardFilter, Element, EnergyCost,
    FormatConfig, PassiveEffect, SimpleEffect, Stage, Supertype, TrainerKind,
};

use crate::CardPool;
use crate::vocab::VocabRemap;

pub const FX_BASIC_FIRE: CardDefId = CardDefId(0);
pub const FX_BASIC_WATER: CardDefId = CardDefId(1);
pub const FX_STAGE1_FIRE: CardDefId = CardDefId(2);
pub const FX_BASIC_DRAWER: CardDefId = CardDefId(3);
pub const FX_FIRE_ENERGY: CardDefId = CardDefId(4);
pub const FX_WATER_ENERGY: CardDefId = CardDefId(5);
pub const FX_ITEM_DRAW: CardDefId = CardDefId(6);
pub const FX_SUPPORTER_REFRESH: CardDefId = CardDefId(7);
pub const FX_ITEM_SEARCH: CardDefId = CardDefId(8);
pub const FX_TOOL_LIGHTEN: CardDefId = CardDefId(9);
pub const FX_STADIUM_WARD: CardDefId = CardDefId(10);
pub const FX_ITEM_COIN_DISCARD: CardDefId = CardDefId(11);
pub const FX_ITEM_PEEK: CardDefId = CardDefId(12);
pub const FX_SUPPORTER_GUST: CardDefId = CardDefId(13);

const fn atk(cost: EnergyCost, base_damage: u16, effect: AttackEffect) -> Option<AttackDef> {
    Some(AttackDef {
        usable_turn_one_going_first: false,
        cost,
        base_damage,
        effect,
        program: None,
    })
}

#[allow(clippy::too_many_arguments)]
const fn creature(
    id: CardDefId,
    stage: Stage,
    evolves_from_species: Option<u16>,
    element: Element,
    hp: u16,
    weakness: Option<Element>,
    retreat_cost: u8,
    attacks: [Option<AttackDef>; 2],
    ability: Option<AbilityDef>,
) -> CardDef {
    CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        id,
        species_id: id.0,
        supertype: Supertype::Creature,
        stage: Some(stage),
        evolves_from_species,
        trainer_kind: None,
        energy_kind: None,
        element,
        hp,
        weakness,
        resistance: None,
        retreat_cost,
        prize_value: 1,
        has_rule_box: false,
        is_tera: false,
        is_ace_spec: false,
        trait_mask: 0,
        energy_provides: Element::Colorless,
        energy_amount: 0,
        energy_provision: prizeline_core::spec::EnergyProvision::Standard,
        attacks,
        ability,
        stadium_ability: None,
        trainer_effect: None,
        trainer_program: None,
        trigger: None,
        passive_when: None,
        second_passive: None,
        passive: PassiveEffect::None,
    }
}

const fn trainer(
    id: CardDefId,
    kind: TrainerKind,
    effect: Option<SimpleEffect>,
    passive: PassiveEffect,
) -> CardDef {
    CardDef {
        hand_bench_condition: None,
        setup_place_active: false,
        enter_only_via_effect: false,
        evolution_alias: None,
        allow_turn_one_first_supporter: false,
        is_combined_stadium: false,
        id,
        species_id: id.0,
        supertype: Supertype::Trainer,
        stage: None,
        evolves_from_species: None,
        trainer_kind: Some(kind),
        energy_kind: None,
        element: Element::Colorless,
        hp: 0,
        weakness: None,
        resistance: None,
        retreat_cost: 0,
        prize_value: 0,
        has_rule_box: false,
        is_tera: false,
        is_ace_spec: false,
        trait_mask: 0,
        energy_provides: Element::Colorless,
        energy_amount: 0,
        energy_provision: prizeline_core::spec::EnergyProvision::Standard,
        attacks: [None, None],
        ability: None,
        stadium_ability: None,
        trainer_effect: effect,
        trainer_program: None,
        trigger: None,
        passive_when: None,
        second_passive: None,
        passive,
    }
}

/// Synthetic definitions (dense ids `0..14`).
pub fn synthetic_card_defs() -> Vec<CardDef> {
    vec![
        creature(
            FX_BASIC_FIRE,
            Stage::Basic,
            None,
            Element::Fire,
            70,
            Some(Element::Water),
            1,
            [
                atk(EnergyCost::colorless(1), 20, AttackEffect::None),
                atk(
                    EnergyCost::single(Element::Fire, 1, 1),
                    40,
                    AttackEffect::CoinFlipBonusDamage { bonus_damage: 20 },
                ),
            ],
            None,
        ),
        creature(
            FX_BASIC_WATER,
            Stage::Basic,
            None,
            Element::Water,
            90,
            Some(Element::Lightning),
            2,
            [
                atk(EnergyCost::colorless(2), 30, AttackEffect::SwitchSelfWithBench),
                atk(EnergyCost::single(Element::Water, 2, 1), 60, AttackEffect::None),
            ],
            None,
        ),
        creature(
            FX_STAGE1_FIRE,
            Stage::Stage1,
            Some(FX_BASIC_FIRE.0),
            Element::Fire,
            130,
            Some(Element::Water),
            2,
            [
                atk(EnergyCost::single(Element::Fire, 2, 1), 90, AttackEffect::None),
                atk(
                    EnergyCost::colorless(1),
                    10,
                    AttackEffect::DrawAfterAttack { count: 1 },
                ),
            ],
            None,
        ),
        creature(
            FX_BASIC_DRAWER,
            Stage::Basic,
            None,
            Element::Colorless,
            60,
            None,
            1,
            [atk(EnergyCost::colorless(1), 10, AttackEffect::None), None],
            Some(AbilityDef {
                named_group_bit: None,
                unlimited_per_turn: false,
                requires_opp_ko_last_turn: false,
                is_self_ko: false,
                effect: SimpleEffect::Draw { count: 1 },
                program: None,
            }),
        ),
        CardDef::basic_energy(FX_FIRE_ENERGY, FX_FIRE_ENERGY.0, Element::Fire),
        CardDef::basic_energy(FX_WATER_ENERGY, FX_WATER_ENERGY.0, Element::Water),
        trainer(
            FX_ITEM_DRAW,
            TrainerKind::Item,
            Some(SimpleEffect::Draw { count: 2 }),
            PassiveEffect::None,
        ),
        trainer(
            FX_SUPPORTER_REFRESH,
            TrainerKind::Supporter,
            Some(SimpleEffect::ShuffleHandAndDraw { count: 5 }),
            PassiveEffect::None,
        ),
        trainer(
            FX_ITEM_SEARCH,
            TrainerKind::Item,
            Some(SimpleEffect::SearchDeckToHand {
                filter: CardFilter::AnyCreature,
                min_count: 0,
                max_count: 1,
                reveal_public: true,
            }),
            PassiveEffect::None,
        ),
        trainer(
            FX_TOOL_LIGHTEN,
            TrainerKind::Tool,
            None,
            PassiveEffect::RetreatCostReduction { amount: 1 },
        ),
        trainer(
            FX_STADIUM_WARD,
            TrainerKind::Stadium,
            None,
            PassiveEffect::PreventBenchCountersStadium,
        ),
        trainer(
            FX_ITEM_COIN_DISCARD,
            TrainerKind::Item,
            Some(SimpleEffect::CoinFlipDiscardOppEnergy),
            PassiveEffect::None,
        ),
        trainer(
            FX_ITEM_PEEK,
            TrainerKind::Item,
            Some(SimpleEffect::TopDeckSplit { look: 3 }),
            PassiveEffect::None,
        ),
        trainer(
            FX_SUPPORTER_GUST,
            TrainerKind::Supporter,
            Some(SimpleEffect::SwitchOpponentActive),
            PassiveEffect::None,
        ),
    ]
}

/// Standard-format synthetic pool.
pub fn synthetic_card_pool() -> CardPool {
    CardPool {
        predicates:Default::default(),
        format: FormatConfig::STANDARD_2026_02,
        card_defs: synthetic_card_defs(),
        programs: Vec::new(),
        display_names: synthetic_card_defs().iter().map(|d| format!("Card {}", d.id.0)).collect(),
    }
}

fn expand(parts: &[(CardDefId, usize)]) -> Vec<u16> {
    let out: Vec<u16> = parts
        .iter()
        .flat_map(|&(d, n)| core::iter::repeat_n(d.0, n))
        .collect();
    assert_eq!(out.len(), 60, "synthetic deck must hold 60 cards");
    out
}

/// Fire-leaning synthetic 60-card list.
pub fn deck_fire() -> Vec<u16> {
    expand(&[
        (FX_BASIC_FIRE, 6),
        (FX_STAGE1_FIRE, 4),
        (FX_BASIC_DRAWER, 4),
        (FX_BASIC_WATER, 3),
        (FX_FIRE_ENERGY, 14),
        (FX_WATER_ENERGY, 6),
        (FX_ITEM_DRAW, 4),
        (FX_SUPPORTER_REFRESH, 4),
        (FX_ITEM_SEARCH, 3),
        (FX_TOOL_LIGHTEN, 2),
        (FX_STADIUM_WARD, 2),
        (FX_ITEM_COIN_DISCARD, 2),
        (FX_ITEM_PEEK, 2),
        (FX_SUPPORTER_GUST, 4),
    ])
}

/// Water-leaning synthetic 60-card list.
pub fn deck_water() -> Vec<u16> {
    expand(&[
        (FX_BASIC_WATER, 6),
        (FX_BASIC_FIRE, 4),
        (FX_STAGE1_FIRE, 2),
        (FX_BASIC_DRAWER, 4),
        (FX_WATER_ENERGY, 10),
        (FX_FIRE_ENERGY, 10),
        (FX_ITEM_DRAW, 4),
        (FX_SUPPORTER_REFRESH, 4),
        (FX_ITEM_SEARCH, 4),
        (FX_TOOL_LIGHTEN, 2),
        (FX_STADIUM_WARD, 2),
        (FX_ITEM_COIN_DISCARD, 2),
        (FX_ITEM_PEEK, 2),
        (FX_SUPPORTER_GUST, 4),
    ])
}

/// Base printing id of a synthetic definition.
pub const fn base_ext(def: u16) -> i32 {
    1000 + 10 * def as i32
}

/// Per-physical-card printing ids: energies alternate between two printings
/// (reprint aliasing); everything else uses its base printing.
pub fn ext_ids_for(deck_def: &[u16]) -> Vec<i32> {
    let mut seen = [0usize; 64];
    deck_def
        .iter()
        .map(|&d| {
            let k = seen[d as usize];
            seen[d as usize] += 1;
            if d == FX_FIRE_ENERGY.0 || d == FX_WATER_ENERGY.0 {
                base_ext(d) + (k % 2) as i32
            } else {
                base_ext(d)
            }
        })
        .collect()
}

/// `[seat0, seat1]` def ids for one match.
pub fn match_decks(seat0: &[u16], seat1: &[u16]) -> Vec<u16> {
    seat0.iter().chain(seat1).copied().collect()
}

/// Synthetic vocabulary: base printing per definition and explicit attack ids for
/// the basic fire creature's base printing (others use the definition fallback).
pub fn synthetic_vocab() -> VocabRemap {
    let defs = synthetic_card_defs();
    let mut v = VocabRemap::identity(&defs);
    v.card_def_to_ext = defs.iter().map(|d| base_ext(d.id.0)).collect();
    v.attack_by_ext = vec![(base_ext(FX_BASIC_FIRE.0), [9001, 9002])];
    v
}
