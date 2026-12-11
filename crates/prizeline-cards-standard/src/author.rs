//! Shared Standard card authoring and verified pool compilation.

use crate::{
    StandardCardEntry,
    worlds_2026::{CompiledCardPool, Worlds2026Error, render_card_text},
};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    AbilityDef, AttackDef, AttackEffect, CardDef, CardDefId, CardFilter, CompiledProgram,
    Condition, Element, EnergyCost, EnergyKind, Instr, PassiveEffect, PickDest, PickZone, RelSeat,
    SimpleEffect, Stage, Supertype, TrainerKind as TrainerDefKind, TriggerDef, TriggerKind,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, ElementType, ProgramBuilder, ProgramRegistry,
};

/// Inert placeholder `SimpleEffect` stored on program-backed abilities. The engine
/// dispatches `AbilityDef::program` whenever it is `Some`, so this is never executed.
const PROGRAM_BACKED_ABILITY: SimpleEffect = SimpleEffect::Draw { count: 0 };

pub fn compile_standard_card_pool() -> Result<CompiledCardPool, Worlds2026Error> {
    compile_cards(crate::all_standard_cards())
}

/// Compile `cards` into a dense pool where `card_defs[i].id == CardDefId(i)`.
pub(crate) fn compile_cards(cards: &[StandardCardEntry]) -> Result<CompiledCardPool, Worlds2026Error> {
    compile_cards_with(cards, crate::sets::author_card)
}

/// [`compile_cards`] with an explicit authoring function (tests inject synthetic printings).
pub(crate) fn compile_cards_with(
    cards: &[StandardCardEntry],
    author_card: impl Fn(&StandardCardEntry) -> Option<Result<CardDraft, BuildError>>,
) -> Result<CompiledCardPool, Worlds2026Error> {
    let mut species = std::collections::HashMap::new();
    for (idx, entry) in cards.iter().enumerate() {
        species
            .entry(entry.canonical_name)
            .or_insert(idx as u16 + 1);
    }
    let mut predicates = prizeline_core::predicates::Predicates::default();
    let mut registry = ProgramRegistry::new();
    let card_count = cards.len();
    let mut card_defs = Vec::with_capacity(card_count);
    let mut card_text = Vec::with_capacity(card_count);

    for (idx, entry) in cards.iter().enumerate() {
        let card = entry.canonical_name;
        let draft = authored_card(&author_card, entry, &mut predicates)?;

        let evolves_from_species = match draft.evolves_from {
            None => None,
            Some(base) => Some(
                species
                    .get(base)
                    .copied()
                    .ok_or(Worlds2026Error::UnknownEvolutionBase { card, base })?,
            ),
        };

        // Program admission order per card: ability, stadium ability, attacks, trainer, trigger.
        let mut progs = Vec::new();
        for ab in [&draft.ability, &draft.stadium_ability]
            .into_iter()
            .flatten()
        {
            progs.push(ab.program.clone());
        }
        for atk in &draft.attacks {
            progs.push(atk.program.clone());
        }
        if let Some(tp) = &draft.trainer {
            progs.push(tp.clone());
        }
        if let Some(tr) = &draft.trigger {
            progs.push(tr.program.clone());
        }

        let ruling = &entry.provenance.ruling;
        let ids = if progs.is_empty() {
            registry
                .register_empty_card(Some(ruling))
                .map_err(|err| Worlds2026Error::Admission { card, err })?;
            Vec::new()
        } else {
            registry
                .register_card_programs(progs, Some(ruling))
                .map_err(|err| Worlds2026Error::Admission { card, err })?
        };
        let mut ids = ids.into_iter();

        let mut compile_ability = |ab: &AbilityDraft| AbilityDef {
            is_self_ko: ab
                .program
                .instrs
                .iter()
                .any(|i| matches!(i, Instr::SelfKoHost)),
            named_group_bit: ab.named_group_bit,
            unlimited_per_turn: ab.unlimited_per_turn,
            requires_opp_ko_last_turn: ab.requires_opp_ko_last_turn,
            effect: PROGRAM_BACKED_ABILITY,
            program: ids.next(),
        };
        let ability = draft.ability.as_ref().map(&mut compile_ability);
        let stadium_ability = draft.stadium_ability.as_ref().map(compile_ability);
        let mut attacks = [None, None];
        for (slot, atk) in attacks.iter_mut().zip(draft.attacks.iter()) {
            *slot = Some(AttackDef {
                usable_turn_one_going_first: atk.usable_turn_one_going_first,
                cost: atk.cost,
                base_damage: atk.base_damage,
                effect: AttackEffect::None,
                program: ids.next(),
            });
        }
        let trainer_program = draft.trainer.as_ref().and_then(|_| ids.next());
        let trigger = draft.trigger.as_ref().map(|tr| TriggerDef {
            kind: tr.kind,
            optional: tr.optional,
            named_group_bit: tr.named_group_bit,
            program: ids.next().expect("trigger program id allocated"),
        });

        let element = entry.element.map_or(Element::Colorless, to_core_element);
        let def = CardDef {
            hand_bench_condition: draft.hand_bench_condition,
            id: CardDefId(idx as u16),
            species_id: species[card],
            supertype: to_core_supertype(entry.supertype),
            stage: entry.stage.map(to_core_stage),
            evolves_from_species,
            trainer_kind: entry.trainer_kind.map(to_core_trainer_kind),
            energy_kind: entry.energy_kind.map(to_core_energy_kind),
            element,
            hp: entry.hp,
            weakness: draft.weakness,
            resistance: draft.resistance,
            retreat_cost: draft.retreat,
            prize_value: entry.prize_value,
            has_rule_box: entry.has_rule_box,
            is_tera: entry.is_tera,
            is_ace_spec: entry.is_ace_spec,
            energy_provision: draft.energy_provision,
            trait_mask: entry.trait_mask,
            stadium_ability,
            energy_provides: element,
            energy_amount: u8::from(entry.supertype == CardSupertype::Energy),
            attacks,
            ability,
            trainer_effect: None,
            trainer_program,
            trigger,
            passive_when: draft.passive_when,
            second_passive: draft.second_passive,
            passive: draft.passive,
            setup_place_active: draft.setup_place_active,
            enter_only_via_effect: draft.enter_only_via_effect,
            evolution_alias: draft.evolution_alias,
            allow_turn_one_first_supporter: draft.allow_turn_one_first_supporter,
            is_combined_stadium: draft.is_combined_stadium,
        };
        card_text.push(render_card_text(entry, &def, registry.programs()));
        card_defs.push(def);
    }

    let op_saturation = registry.op_saturation_report();
    Ok(CompiledCardPool {
        predicates,
        card_defs,
        programs: registry.into_programs(),
        card_text,
        display_names: cards.iter().map(|entry| entry.canonical_name.to_owned()).collect(),
        op_saturation,
    })
}

fn authored_card(
    author_card: &impl Fn(&StandardCardEntry) -> Option<Result<CardDraft, BuildError>>,
    entry: &StandardCardEntry,
    predicates: &mut prizeline_core::predicates::Predicates,
) -> Result<CardDraft, Worlds2026Error> {
    let card = entry.canonical_name;
    let draft = author_card(entry)
        .ok_or(Worlds2026Error::UnauthoredCard { card })?
        .map_err(|err| Worlds2026Error::Build { card, err })?;
    if let Some(compile) = draft.with_predicates {
        compile(draft, predicates).map_err(|err| Worlds2026Error::Build { card, err })
    } else {
        Ok(draft)
    }
}

pub(crate) struct AbilityDraft {
    pub(crate) named_group_bit: Option<u8>,
    pub(crate) unlimited_per_turn: bool,
    pub(crate) requires_opp_ko_last_turn: bool,
    pub(crate) program: CompiledProgram,
}

pub(crate) struct AttackDraft {
    pub(crate) usable_turn_one_going_first: bool,
    pub(crate) cost: EnergyCost,
    pub(crate) base_damage: u16,
    pub(crate) program: CompiledProgram,
}

pub(crate) struct TriggerDraft {
    pub(crate) kind: TriggerKind,
    pub(crate) optional: bool,
    pub(crate) named_group_bit: Option<u8>,
    pub(crate) program: CompiledProgram,
}

type PredicateAuthor =
    fn(CardDraft, &mut prizeline_core::predicates::Predicates) -> Result<CardDraft, BuildError>;

pub struct CardDraft {
    pub(crate) with_predicates: Option<PredicateAuthor>,
    pub(crate) weakness: Option<Element>,
    pub(crate) resistance: Option<Element>,
    pub(crate) retreat: u8,
    pub(crate) evolves_from: Option<&'static str>,
    pub(crate) hand_bench_condition: Option<Condition>,
    pub(crate) ability: Option<AbilityDraft>,
    pub(crate) stadium_ability: Option<AbilityDraft>,
    pub(crate) energy_provision: EnergyProvision,
    pub(crate) attacks: Vec<AttackDraft>,
    pub(crate) trainer: Option<CompiledProgram>,
    pub(crate) trigger: Option<TriggerDraft>,
    pub(crate) passive: PassiveEffect,
    pub(crate) passive_when: Option<Condition>,
    pub(crate) second_passive: Option<prizeline_core::spec::GatedPassive>,
    pub(crate) setup_place_active: bool,
    pub(crate) enter_only_via_effect: bool,
    pub(crate) evolution_alias: Option<(u16, prizeline_core::CardFilter)>,
    pub(crate) allow_turn_one_first_supporter: bool,
    pub(crate) is_combined_stadium: bool,
}

impl CardDraft {
    pub(crate) fn resist(self, element: Element) -> Self {
        Self {
            resistance: Some(element),
            ..self
        }
    }

    pub(crate) fn evolves(self, base: &'static str) -> Self {
        Self {
            evolves_from: Some(base),
            ..self
        }
    }

    pub(crate) fn ability(self, ability: AbilityDraft) -> Self {
        Self {
            ability: Some(ability),
            ..self
        }
    }

    pub(crate) fn passive(self, passive: PassiveEffect) -> Self {
        Self { passive, ..self }
    }

    pub(crate) fn trigger(self, trigger: TriggerDraft) -> Self {
        Self {
            trigger: Some(trigger),
            ..self
        }
    }

    pub(crate) fn attacks(self, attacks: Vec<AttackDraft>) -> Self {
        Self { attacks, ..self }
    }

    pub fn gated_passive(mut self, when: Option<Condition>, effect: PassiveEffect) -> Self {
        self.passive_when = when;
        self.passive = effect;
        self
    }

    pub fn passive2(mut self, when: Option<Condition>, effect: PassiveEffect) -> Self {
        self.second_passive = Some(prizeline_core::spec::GatedPassive { when, effect });
        self
    }
}

impl Default for CardDraft {
    fn default() -> Self {
        Self {
            weakness: None,
            resistance: None,
            retreat: 0,
            evolves_from: None,
            hand_bench_condition: None,
            ability: None,
            stadium_ability: None,
            energy_provision: EnergyProvision::Standard,
            attacks: Vec::new(),
            trainer: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            with_predicates: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
        }
    }
}

pub(crate) fn prog(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CompiledProgram, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    b.build()
}

pub(crate) fn attack(
    cost: EnergyCost,
    base_damage: u16,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<AttackDraft, BuildError> {
    Ok(AttackDraft {
        usable_turn_one_going_first: false,
        cost,
        base_damage,
        program: prog(f)?,
    })
}

/// Attack whose only effect is active damage with Weakness / Resistance.
pub(crate) fn plain_attack(cost: EnergyCost, damage: u16) -> Result<AttackDraft, BuildError> {
    attack(cost, damage, |b| {
        b.deal_active_damage(damage);
    })
}

pub(crate) fn ability(
    named_group_bit: Option<u8>,
    requires_opp_ko_last_turn: bool,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<AbilityDraft, BuildError> {
    Ok(AbilityDraft {
        named_group_bit,
        unlimited_per_turn: false,
        requires_opp_ko_last_turn,
        program: prog(f)?,
    })
}

pub(crate) fn trigger(
    kind: TriggerKind,
    optional: bool,
    named_group_bit: Option<u8>,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<TriggerDraft, BuildError> {
    Ok(TriggerDraft {
        kind,
        optional,
        named_group_bit,
        program: prog(f)?,
    })
}

// Energy cost shorthands.
pub(crate) const fn cost_c(n: u8) -> EnergyCost {
    EnergyCost::colorless(n)
}
pub(crate) const fn cost_p() -> EnergyCost {
    EnergyCost::single(Element::Psychic, 1, 0)
}
pub(crate) const fn cost_rp() -> EnergyCost {
    EnergyCost::dual(Element::Fire, 1, Element::Psychic, 1, 0)
}

/// Shorthand for an actor-owned `PickFromZone` with no distinct-element constraint.
pub(crate) fn pick(
    b: &mut ProgramBuilder,
    src: PickZone,
    filter: CardFilter,
    min: u8,
    max: u8,
    dest: PickDest,
    reveal_public: bool,
) {
    b.pick_from_zone(
        RelSeat::Actor,
        src,
        filter,
        min,
        max,
        false,
        dest,
        reveal_public,
    );
}

pub(crate) const fn to_core_element(e: ElementType) -> Element {
    match e {
        ElementType::Colorless => Element::Colorless,
        ElementType::Grass => Element::Grass,
        ElementType::Fire => Element::Fire,
        ElementType::Water => Element::Water,
        ElementType::Lightning => Element::Lightning,
        ElementType::Psychic => Element::Psychic,
        ElementType::Fighting => Element::Fighting,
        ElementType::Darkness => Element::Darkness,
        ElementType::Metal => Element::Metal,
        ElementType::Dragon => Element::Dragon,
    }
}

const fn to_core_supertype(s: CardSupertype) -> Supertype {
    match s {
        CardSupertype::Creature => Supertype::Creature,
        CardSupertype::Trainer => Supertype::Trainer,
        CardSupertype::Energy => Supertype::Energy,
    }
}

const fn to_core_stage(s: CreatureStage) -> Stage {
    match s {
        CreatureStage::Basic => Stage::Basic,
        CreatureStage::Stage1 => Stage::Stage1,
        CreatureStage::Stage2 => Stage::Stage2,
    }
}

const fn to_core_trainer_kind(k: prizeline_dsl::TrainerKind) -> TrainerDefKind {
    match k {
        prizeline_dsl::TrainerKind::Item => TrainerDefKind::Item,
        prizeline_dsl::TrainerKind::Supporter => TrainerDefKind::Supporter,
        prizeline_dsl::TrainerKind::Stadium => TrainerDefKind::Stadium,
        prizeline_dsl::TrainerKind::Tool => TrainerDefKind::Tool,
    }
}

const fn to_core_energy_kind(k: prizeline_dsl::EnergyKind) -> EnergyKind {
    match k {
        prizeline_dsl::EnergyKind::Basic => EnergyKind::Basic,
        prizeline_dsl::EnergyKind::Special => EnergyKind::Special,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worlds_2026::worlds_2026_cards;

    #[test]
    fn second_printing_shares_species_but_uses_its_own_draft_and_metadata() {
        let extra = [StandardCardEntry {
            canonical_number: "test",
            provenance: crate::card_ref("test", "synthetic second printing"),
            prize_value: 3,
            trait_mask: crate::traits::TRAIT_MEGA,
            ..worlds_2026_cards()[0].clone()
        }];
        let cards: Vec<_> = worlds_2026_cards().iter().chain(&extra).cloned().collect();
        let pool = compile_cards_with(&cards, |entry| {
            if entry.canonical_number == "test" {
                Some(Ok(CardDraft {
                    retreat: 4,
                    ..CardDraft::default()
                }))
            } else {
                crate::sets::author_card(entry)
            }
        })
        .unwrap();
        let first = &pool.card_defs[0];
        let second = pool.card_defs.last().unwrap();
        assert_ne!(first.id, second.id);
        assert_eq!(first.species_id, second.species_id);
        assert_eq!(
            pool.card_defs[1].evolves_from_species,
            Some(second.species_id)
        );
        assert_eq!(second.retreat_cost, 4);
        assert_eq!(second.prize_value, 3);
        assert_eq!(second.trait_mask, crate::traits::TRAIT_MEGA);
    }

    #[test]
    fn every_standard_printing_resolves_to_its_compiled_definition() {
        let cards = crate::all_standard_cards();
        let pool = compile_standard_card_pool().unwrap();
        assert_eq!(cards.len(), pool.card_defs.len());
        for (idx, entry) in cards.iter().enumerate() {
            let printing = crate::PrintingId::new(entry.canonical_set, entry.canonical_number);
            assert_eq!(crate::resolve_printing(&printing), Some(idx));
            assert_eq!(pool.card_defs[idx].id, CardDefId(idx as u16));
        }
        for alias in crate::sets::all_aliases() {
            let printing = crate::PrintingId::new(alias.set, alias.number);
            let target = crate::lookup_card(&printing).expect("alias target must exist");
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (alias.canonical_set, alias.canonical_number)
            );
        }
    }
}
