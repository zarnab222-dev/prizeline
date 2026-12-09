//! Immutable predicates shared by card definitions and effects in one match catalog.

use crate::bytecode::DamageScale;
use crate::{
    BoardFilter, CardDef, CardFilter, CompiledProgram, Condition, Element, Instr, PassiveEffect,
    PickDest, SimpleEffect, Stage, Supertype,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Position {
    #[default]
    Any,
    Active,
    Bench,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SlotPred {
    pub position: Position,
    pub stage_mask: u8,
    pub element: Option<Element>,
    pub trait_any: u32,
    pub rule_box: Option<bool>,
    pub intrinsic_bench_damage_shield: Option<bool>,
    pub damaged: Option<bool>,
    pub live_ability: Option<bool>,
    pub has_tool: Option<bool>,
    pub has_special_energy: Option<bool>,
    pub missing_condition_mask: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CardPred {
    pub supertype_mask: u8,
    pub trainer_kind_mask: u8,
    pub stage_mask: u8,
    pub element: Option<Element>,
    pub trait_any: u32,
    pub rule_box: Option<bool>,
    pub has_ability: Option<bool>,
    pub species_any: [Option<u16>; 3],
    pub max_hp: Option<u16>,
}

impl CardPred {
    pub fn matches(&self, d: &CardDef) -> bool {
        (self.supertype_mask == 0 || self.supertype_mask & (1 << d.supertype as u8) != 0)
            && (self.trainer_kind_mask == 0
                || d.trainer_kind
                    .is_some_and(|k| self.trainer_kind_mask & (1 << k as u8) != 0))
            && (self.stage_mask == 0
                || d.stage
                    .is_some_and(|s| self.stage_mask & (1 << s as u8) != 0))
            && self.element.is_none_or(|e| d.element == e)
            && (self.trait_any == 0 || self.trait_any & d.trait_mask != 0)
            && self.rule_box.is_none_or(|b| b == d.has_rule_box)
            && self
                .has_ability
                .is_none_or(|b| b == d.has_printed_ability())
            && (self.species_any == [None; 3] || self.species_any.contains(&Some(d.species_id)))
            && self
                .max_hp
                .is_none_or(|cap| d.supertype == Supertype::Creature && d.hp <= cap)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Predicates {
    slots: Vec<SlotPred>,
    cards: Vec<CardPred>,
}

fn intern<T: PartialEq>(values: &mut Vec<T>, value: T) -> Result<u16, &'static str> {
    let index = values
        .iter()
        .position(|p| *p == value)
        .unwrap_or(values.len());
    let id = u16::try_from(index).map_err(|_| "predicate catalog full")?;
    if index == values.len() {
        values.push(value);
    }
    Ok(id)
}

impl Predicates {
    pub fn slot(&mut self, p: SlotPred) -> Result<BoardFilter, &'static str> {
        intern(&mut self.slots, p).map(BoardFilter::Pred)
    }

    pub fn card(&mut self, p: CardPred) -> Result<CardFilter, &'static str> {
        intern(&mut self.cards, p).map(CardFilter::Pred)
    }

    pub(crate) fn slot_pred(&self, id: u16) -> Option<&SlotPred> {
        self.slots.get(usize::from(id))
    }
    pub(crate) fn card_pred(&self, id: u16) -> Option<&CardPred> {
        self.cards.get(usize::from(id))
    }

    fn check_board(&self, filter: BoardFilter) -> Result<(), &'static str> {
        if let BoardFilter::Pred(id) = filter {
            self.slot_pred(id).ok_or("unknown board predicate")?;
        }
        Ok(())
    }

    fn check_card(&self, filter: CardFilter, dest: PickDest) -> Result<(), &'static str> {
        let CardFilter::Pred(id) = filter else {
            return Ok(());
        };
        let p = self.card_pred(id).ok_or("unknown card predicate")?;
        let creatures = p.supertype_mask == 1 << Supertype::Creature as u8 || p.stage_mask != 0;
        let compatible = match dest {
            PickDest::AttachAllToOneChosenSlot(_)
            | PickDest::AttachToHost
            | PickDest::AttachToSelectedSlot
            | PickDest::AttachToMatchingActorSlots(_)
            | PickDest::SplitHandAndAttach
            | PickDest::AttachToChosenActorSlots => {
                p.supertype_mask == 1 << Supertype::Energy as u8
            }
            PickDest::ActorBenchAnyStage => creatures,
            PickDest::ActorBench | PickDest::ZoneOwnerBench | PickDest::SwapSelectedSlotRoot => {
                creatures && p.stage_mask == 1 << Stage::Basic as u8
            }
            _ => true,
        };
        if compatible {
            Ok(())
        } else {
            Err("incompatible card predicate for destination")
        }
    }

    fn condition(&self, c: Condition) -> Result<(), &'static str> {
        match c {
            Condition::OwnActiveMatches(f)
            | Condition::HostMatches(f)
            | Condition::AllOwnBoardMatch(f)
            | Condition::ActiveMatches { filter: f, .. }
            | Condition::HasBoardMatching { filter: f, .. }
            | Condition::BoardCountAtLeast { filter: f, .. }
            | Condition::HandAtMostBoardMatching { filter: f, .. } => self.check_board(f),
            Condition::HasZoneMatching { filter, .. }
            | Condition::HostAttachedEnergyCardsAtLeast { filter, .. } => {
                self.check_card(filter, PickDest::ActorHand)
            }
            Condition::CanMoveEnergy { src, dst, energy } => {
                self.check_board(src)?;
                self.check_board(dst)?;
                self.check_card(energy, PickDest::ActorHand)
            }
            Condition::CanSearchEvolution { target, card, .. } => {
                self.check_board(target)?;
                self.check_card(card, PickDest::ActorHand)
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn definition(&self, def: &CardDef) -> Result<(), &'static str> {
        if let Some((_, filter)) = def.evolution_alias {
            self.check_card(filter, PickDest::ActorHand)?;
        }
        for ability in [def.ability, def.stadium_ability].into_iter().flatten() {
            self.simple(ability.effect)?;
        }
        if let Some(effect) = def.trainer_effect {
            self.simple(effect)?;
        }
        if let Some(cond) = def.hand_bench_condition {
            self.condition(cond)?;
        }
        for passive in def.passives() {
            if let Some(cond) = passive.when {
                self.condition(cond)?;
            }
            self.passive(passive.effect)?;
        }
        Ok(())
    }

    fn passive(&self, effect: PassiveEffect) -> Result<(), &'static str> {
        match effect {
            PassiveEffect::AttackCostModifier {
                scope: crate::spec::CostScope::Stadium(f),
                ..
            } => self.check_board(f),
            PassiveEffect::ReducePrizeTakenForFilter {
                victim, attacker, ..
            } => {
                self.check_board(victim)?;
                self.check_board(attacker)
            }
            PassiveEffect::LockAbilitiesByFilter { filter }
            | PassiveEffect::LockAbilitiesWhileActive { filter, .. } => {
                self.check_board(filter)?;
                if let BoardFilter::Pred(id) = filter
                    && self.slot_pred(id).unwrap().live_ability.is_some()
                {
                    return Err("ability locks cannot depend on live abilities");
                }
                Ok(())
            }
            PassiveEffect::ActiveDamageBoostWhileCondition { cond, .. } => self.condition(cond),
            PassiveEffect::PreventDamageFromOppBoardFilter(f)
            | PassiveEffect::HostDamageBoostVsFilter { defender: f, .. }
            | PassiveEffect::ZeroRetreatForBoardFilter { filter: f, .. }
            | PassiveEffect::RequireRelativeBoardCountToAttack { filter: f, .. }
            | PassiveEffect::RequireBoardCountToAttack { filter: f, .. }
            | PassiveEffect::DamageBoostForBoardFilter { filter: f, .. }
            | PassiveEffect::PreventOppAttackEffectsForBoardFilter { filter: f }
            | PassiveEffect::MaxHpModifierStadium { filter: f, .. } => self.check_board(f),
            _ => Ok(()),
        }
    }

    fn simple(&self, effect: SimpleEffect) -> Result<(), &'static str> {
        match effect {
            SimpleEffect::SearchDeckToHand { filter, .. } => {
                self.check_card(filter, PickDest::ActorHand)
            }
            SimpleEffect::SearchDeckToBench { filter, .. } => {
                self.check_card(filter, PickDest::ActorBench)
            }
            _ => Ok(()),
        }
    }

    pub fn program(&self, p: &CompiledProgram) -> Result<(), &'static str> {
        for &c in p.preconditions.iter().chain(&p.any_preconditions) {
            self.condition(c)?;
        }
        for &ins in &p.instrs {
            if let Instr::TargetedHits(h) = ins {
                self.check_board(h.filter)?;
            }
            match ins {
                Instr::SearchEvolution { target, card, .. } => {
                    self.check_board(target)?;
                    self.check_card(card, PickDest::ActorHand)?;
                }
                Instr::MoveEnergyBetween {
                    src, dst, energy, ..
                } => {
                    self.check_board(src)?;
                    self.check_board(dst)?;
                    self.check_card(energy, PickDest::AttachToHost)?;
                }
                Instr::ApplySlotLock {
                    kind: crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(f),
                    ..
                }
                | Instr::ApplyHostLock {
                    kind: crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(f),
                    ..
                } => self.check_board(f)?,
                Instr::JumpIf { cond, .. } => self.condition(cond)?,
                Instr::ChooseMode { mode_conds, .. } => {
                    for c in mode_conds.into_iter().flatten() {
                        self.condition(c)?;
                    }
                }
                Instr::PickFromZone { filter, dest, .. }
                | Instr::TopDeckPick { filter, dest, .. } => {
                    self.check_card(filter, dest)?;
                    if let PickDest::AttachToMatchingActorSlots(f)
                    | PickDest::AttachAllToOneChosenSlot(f) = dest
                    {
                        self.check_board(f)?;
                    }
                }
                Instr::MoveHostEnergy { filter, .. } => {
                    self.check_card(filter, PickDest::AttachToHost)?
                }
                Instr::AttachToDistinctTargets {
                    board_filter,
                    card_filter,
                    ..
                }
                | Instr::DiscardOwnBoardEnergyFiltered {
                    board_filter,
                    filter: card_filter,
                    ..
                } => {
                    self.check_board(board_filter)?;
                    self.check_card(card_filter, PickDest::AttachToHost)?;
                }
                Instr::RevealTopToBench { filter, .. } => {
                    self.check_card(filter, PickDest::ZoneOwnerBench)?
                }
                Instr::CopyLastDiscardedAttack { filter }
                | Instr::BottomDeckPick { filter, .. }
                | Instr::SwapHostWithDeckCard { filter }
                | Instr::DiscardTopDeckCountMatching { filter, .. } => {
                    self.check_card(filter, PickDest::ActorHand)?
                }
                Instr::SearchDeckPairToHand { first, second } => {
                    for f in [first, second] {
                        self.check_card(f, PickDest::ActorHand)?;
                    }
                }
                Instr::SearchDeckTripleToHand { filters } => {
                    for f in filters {
                        self.check_card(f, PickDest::ActorHand)?;
                    }
                }
                Instr::AddTurnDamageBoost {
                    attacker_filter,
                    defender_filter,
                    ..
                } => {
                    self.check_board(attacker_filter)?;
                    self.check_board(defender_filter)?;
                }
                Instr::ChooseBoardSlot { filter, .. }
                | Instr::SwitchOwnMatchingBenchToActive { filter, .. }
                | Instr::SwitchActiveFiltered { filter, .. }
                | Instr::HealSlotAndDiscardAttachedEnergy { filter, .. }
                | Instr::DrawUntilBoardCount { filter, .. }
                | Instr::BounceSlots { filter, .. }
                | Instr::CopyOppAttack { filter }
                | Instr::HealBoardFiltered { filter, .. }
                | Instr::CopyBenchAttack { filter }
                | Instr::BenchSnipeFiltered { filter, .. }
                | Instr::SearchAttachToChosenBoard {
                    board_filter: filter,
                    ..
                } => self.check_board(filter)?,
                Instr::DrawUntilScaledHandSize { scale, .. }
                | Instr::TargetedHits(crate::bytecode::TargetedHits { scale, .. })
                | Instr::DealScaledDamage { scale, .. }
                | Instr::DealScaledDamageOpts { scale, .. } => match scale {
                    DamageScale::BoardCount(_, f)
                    | DamageScale::BoardDamageCounters(_, f)
                    | DamageScale::BoardEnergy { filter: f, .. } => self.check_board(f)?,
                    DamageScale::ZoneCount(_, _, f) => self.check_card(f, PickDest::ActorHand)?,
                    _ => {}
                },
                _ => {}
            }
        }
        Ok(())
    }
}
