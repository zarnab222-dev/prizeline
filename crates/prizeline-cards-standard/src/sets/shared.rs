//! Authoring helpers used by more than one set module.

use crate::author::{AbilityDraft, AttackDraft, CardDraft, prog};
use prizeline_core::RelSeat::{Actor, Opponent};
use prizeline_core::predicates::{Predicates, SlotPred};
use prizeline_core::spec::EnergyProvision;
use prizeline_core::{
    BoardFilter, CardFilter, CompiledProgram, Condition, Element, EnergyCost, PassiveEffect,
    PickZone,
};
use prizeline_dsl::{BuildError, ProgramBuilder, VerifyError};

/// Opposing Active ex (or V; none is registered). Pinned by `rule_box_means_ex_and_no_v_is_registered`.
pub(super) const ACTIVE_EX: BoardFilter = BoardFilter::ActiveAndRuleBox;

/// Bound for "any amount" / "whole hand": exceeds every zone (`MAX_CARDS` is 120).
pub(super) const ANY_AMOUNT: u8 = u8::MAX;

pub(super) const BASIC: CardFilter = CardFilter::BasicCreature { max_hp: None };

pub(super) const BASIC_LIGHTNING: CardFilter = CardFilter::BasicEnergyOfElement(Element::Lightning);

/// Lasting effects expire at the start of turn `now + turns_ahead`.
pub(super) const DURING_OPP_NEXT_TURN: u8 = 2;

/// Opposing Active ex filter. Every Rule Box creature in the 2026-02 Standard pool is an ex
/// (enforced by `every_rule_box_creature_in_the_pool_is_an_ex`), so `RuleBox` is exact.
pub(super) const EX: BoardFilter = BoardFilter::RuleBox;

/// Host-lock horizon that ends after the next opposing turn.
pub(super) const THROUGH_NEXT_OPPOSING_TURN: u8 = 2;

/// "During your next turn": expires at the start of the actor's turn after next.
pub(super) const UNTIL_END_OF_NEXT_OWN_TURN: u8 = 3;

pub(super) fn checked(
    preds: &Predicates,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<CompiledProgram, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    b.build_with_predicates(preds)
}

pub(super) const fn cost_f(n: u8) -> EnergyCost {
    EnergyCost::single(Element::Fighting, n, 0)
}

pub(super) fn creature(
    weakness: Element,
    resistance: Option<Element>,
    retreat: u8,
    evolves_from: Option<&'static str>,
    attacks: Vec<AttackDraft>,
) -> CardDraft {
    CardDraft {
        weakness: Some(weakness),
        resistance,
        retreat,
        evolves_from,
        attacks,
        ..CardDraft::default()
    }
}

pub(super) fn discarded(filter: CardFilter, min: u8) -> Condition {
    Condition::HasZoneMatching {
        seat: Actor,
        zone: PickZone::Discard,
        filter,
        min,
    }
}

pub(super) fn energy(provision: EnergyProvision) -> CardDraft {
    CardDraft {
        energy_provision: provision,
        ..CardDraft::default()
    }
}

pub(super) const fn opp_has(filter: BoardFilter) -> Condition {
    Condition::HasBoardMatching {
        seat: Opponent,
        filter,
    }
}

pub(super) fn passive(passive: PassiveEffect) -> CardDraft {
    CardDraft {
        passive,
        ..CardDraft::default()
    }
}

/// Draft whose trainer program needs catalog predicates interned at pool compile time.
pub(super) fn predicate_draft(
    compile: fn(CardDraft, &mut Predicates) -> Result<CardDraft, BuildError>,
) -> CardDraft {
    CardDraft {
        with_predicates: Some(compile),
        ..CardDraft::default()
    }
}

pub(super) fn predicated_trainer(
    draft: CardDraft,
    preds: &Predicates,
    f: impl FnOnce(&mut ProgramBuilder),
) -> Result<CardDraft, BuildError> {
    let mut b = ProgramBuilder::new();
    f(&mut b);
    Ok(CardDraft {
        trainer: Some(b.build_with_predicates(preds)?),
        ..draft
    })
}

/// Species id `compile_standard_card_pool` assigns to `name` (first registry
/// index + 1). Returns `0`, which no species ever uses, when `name` is not in
/// the registry, so a board check against it is never satisfied.
pub(super) fn registry_species(name: &str) -> u16 {
    crate::all_standard_cards()
        .iter()
        .position(|e| e.canonical_name == name)
        .map_or(0, |i| i as u16 + 1)
}

pub(super) fn slot_pred(preds: &mut Predicates, pred: SlotPred) -> Result<BoardFilter, BuildError> {
    preds
        .slot(pred)
        .map_err(|e| BuildError::Verify(VerifyError::InvalidPredicate(e)))
}

pub(super) fn stadium_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        stadium_ability: Some(AbilityDraft {
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            program: prog(f)?,
        }),
        ..CardDraft::default()
    })
}

pub(super) fn trainer(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}

pub(super) fn trainer_draft(f: impl FnOnce(&mut ProgramBuilder)) -> Result<CardDraft, BuildError> {
    Ok(CardDraft {
        trainer: Some(prog(f)?),
        ..CardDraft::default()
    })
}
