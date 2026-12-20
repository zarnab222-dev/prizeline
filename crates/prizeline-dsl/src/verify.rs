//! Strict static admission verifier for compiled bytecode programs and provenance citations.
//!
//! Guarantees at admission time:
//! - non-empty instruction stream terminated by `Instr::Halt`,
//! - strictly forward-only in-bounds control flow (statically proves acyclicity / termination),
//! - valid `PickFromZone` bounds and legal source/destination combinations,
//! - balanced `RevealOppHand` open/close across all reachable execution paths,
//! - hidden-zone read permissions: no reads of the opponent's deck, opponent-hand
//!   picks only where the reveal dataflow proves the hand is open, and no
//!   content predicates over the opponent's hand or deck,
//! - `PickFromZone` filters that can only match cards the destination accepts,
//! - strictly positive counts on counting/healing/look operations,
//! - sufficient `max_fuel` and exact `op_mask`,
//! - non-empty `RulingRef` provenance fields.

use prizeline_core::bytecode::DamageScale;
use std::fmt;

use prizeline_core::{
    CardFilter, CompiledProgram, Condition, Instr, PickDest, PickZone, RelSeat, Stage,
};

use crate::RulingRef;

/// Specific reason a `RevealOppHand` balance check failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevealBalanceError {
    /// Opponent hand remained revealed along a path reaching `Instr::Halt`.
    LeakedAtHalt,
    /// `RevealOppHand { active: true }` executed when opponent hand was already revealed.
    NestedOpen,
    /// `RevealOppHand { active: false }` executed when opponent hand was not revealed.
    CloseWithoutOpen,
}

impl fmt::Display for RevealBalanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeakedAtHalt => write!(f, "opponent hand remains revealed at Halt"),
            Self::NestedOpen => write!(f, "RevealOppHand(true) while opponent hand is already revealed"),
            Self::CloseWithoutOpen => {
                write!(f, "RevealOppHand(false) while opponent hand is not revealed")
            }
        }
    }
}

/// Location of a forbidden hidden-zone read inside a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenReadSite {
    /// `CompiledProgram::preconditions[index]`.
    Precondition { index: usize },
    /// `CompiledProgram::instrs[pc]`.
    Instr { pc: usize },
}

impl fmt::Display for HiddenReadSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Precondition { index } => write!(f, "precondition {index}"),
            Self::Instr { pc } => write!(f, "instruction at pc {pc}"),
        }
    }
}

/// Static admission failure returned by `verify_program` or `verify_ruling_ref`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    InvalidPredicate(&'static str),
    EmptyProgram,
    ProgramTooLarge {
        len: usize,
    },
    MissingTerminalHalt,
    InvalidConditionMask {
        pc: usize,
    },
    InvalidSeatLock {
        pc: usize,
    },
    InvalidModeCount {
        pc: usize,
        count: u8,
    },
    NonForwardJump {
        pc: usize,
        target_pc: u16,
    },
    JumpOutOfBounds {
        pc: usize,
        target_pc: u16,
        len: usize,
    },
    InvalidPickBounds {
        pc: usize,
        min: u8,
        max: u8,
    },
    ForbiddenPickDeckToOwnerDiscard {
        pc: usize,
    },
    /// `PickDest::ActorTopDeckOrdered` from a zone the actor does not own.
    ForbiddenCrossOwnerTopDeck {
        pc: usize,
    },
    /// Private `PickDest::ActorTopDeckOrdered` with a filter, distinct elements, or a public
    /// source: the opponent could not resample the held cards consistently.
    ConstrainedPrivateTopDeck {
        pc: usize,
    },
    UnbalancedRevealOppHand {
        pc: usize,
        reason: RevealBalanceError,
    },
    /// Reads card identities in the opponent's `zone` without a proven public reveal.
    HiddenZoneReadViolation {
        site: HiddenReadSite,
        zone: PickZone,
    },
    /// `filter` admits cards that `dest` cannot legally receive.
    IncompatibleFilterForDest {
        pc: usize,
        filter: CardFilter,
        dest: PickDest,
    },
    NonPositiveCount {
        pc: usize,
        op: &'static str,
    },
    InsufficientFuel {
        max_fuel: u16,
        instr_count: usize,
    },
    OpMaskMismatch {
        expected: u128,
        actual: u128,
    },
    EmptyRulingSource,
    EmptyRulingNote,
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPredicate(reason) => write!(f,"invalid predicate: {reason}"),
            Self::EmptyProgram => write!(f, "program instruction stream must not be empty"),
            Self::ProgramTooLarge { len } => {
                write!(f, "program length {len} exceeds maximum addressable u16::MAX")
            }
            Self::MissingTerminalHalt => write!(f, "program must terminate with Instr::Halt"),
            Self::InvalidConditionMask { pc } => write!(f, "invalid condition mask at step {pc}"),
            Self::InvalidSeatLock { pc } => write!(f, "invalid seat lock at step {pc}"),
            Self::InvalidModeCount { pc, count } => write!(f, "invalid mode count {count} at step {pc}"),
            Self::NonForwardJump { pc, target_pc } => {
                write!(
                    f,
                    "instruction at pc {pc} has non-forward jump target {target_pc} (must be > {pc})"
                )
            }
            Self::JumpOutOfBounds { pc, target_pc, len } => {
                write!(
                    f,
                    "instruction at pc {pc} jumps to out-of-bounds target {target_pc} (len = {len})"
                )
            }
            Self::InvalidPickBounds { pc, min, max } => {
                write!(
                    f,
                    "PickFromZone at pc {pc} has invalid bounds min={min}, max={max} (require max > 0 and min <= max)"
                )
            }
            Self::ForbiddenPickDeckToOwnerDiscard { pc } => {
                write!(
                    f,
                    "PickFromZone at pc {pc} forbids PickDest::ZoneOwnerDiscard when src == PickZone::Deck"
                )
            }
            Self::ForbiddenCrossOwnerTopDeck { pc } => write!(
                f,
                "PickFromZone at pc {pc} puts cards from a zone the actor does not own on top of the actor's deck"
            ),
            Self::ConstrainedPrivateTopDeck { pc } => write!(
                f,
                "PickFromZone at pc {pc} privately puts constrained cards on top of the deck; reveal them or pick unconstrained"
            ),
            Self::UnbalancedRevealOppHand { pc, reason } => {
                write!(f, "unbalanced RevealOppHand at pc {pc}: {reason}")
            }
            Self::HiddenZoneReadViolation { site, zone } => {
                write!(
                    f,
                    "{site} reads card identities in the opponent's hidden {zone:?} zone without a proven RevealOppHand"
                )
            }
            Self::IncompatibleFilterForDest { pc, filter, dest } => {
                write!(
                    f,
                    "PickFromZone at pc {pc} has filter {filter:?} that admits cards {dest:?} cannot receive"
                )
            }
            Self::NonPositiveCount { pc, op } => {
                write!(f, "{op} at pc {pc} requires a strictly positive count/amount")
            }
            Self::InsufficientFuel {
                max_fuel,
                instr_count,
            } => {
                write!(
                    f,
                    "program max_fuel ({max_fuel}) must be >= instruction count ({instr_count})"
                )
            }
            Self::OpMaskMismatch { expected, actual } => {
                write!(
                    f,
                    "program op_mask mismatch: expected 0x{expected:08x}, found 0x{actual:08x}"
                )
            }
            Self::EmptyRulingSource => write!(f, "RulingRef::source must not be empty"),
            Self::EmptyRulingNote => write!(f, "RulingRef::note must not be empty"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// Verify that a `RulingRef` carries non-empty provenance metadata.
pub fn verify_ruling_ref(ruling: &RulingRef) -> Result<(), VerifyError> {
    if ruling.source.trim().is_empty() {
        return Err(VerifyError::EmptyRulingSource);
    }
    if ruling.note.trim().is_empty() {
        return Err(VerifyError::EmptyRulingNote);
    }
    Ok(())
}

/// Statically verify a compiled bytecode program prior to admission into a `MatchSpec`.
pub fn verify_program_with_predicates(
    prog: &CompiledProgram,
    predicates: &prizeline_core::predicates::Predicates,
) -> Result<(), VerifyError> {
    verify_program(prog)?;
    predicates
        .program(prog)
        .map_err(VerifyError::InvalidPredicate)
}

pub fn verify_program(prog: &CompiledProgram) -> Result<(), VerifyError> {
    let len = prog.instrs.len();
    if len == 0 {
        return Err(VerifyError::EmptyProgram);
    }
    if len > u16::MAX as usize {
        return Err(VerifyError::ProgramTooLarge { len });
    }
    if prog.instrs.last() != Some(&Instr::Halt) {
        return Err(VerifyError::MissingTerminalHalt);
    }

    for (index, &cond) in prog
        .preconditions
        .iter()
        .chain(&prog.any_preconditions)
        .enumerate()
    {
        if let Some(zone) = hidden_zone_read_by_condition(cond) {
            return Err(VerifyError::HiddenZoneReadViolation {
                site: HiddenReadSite::Precondition { index },
                zone,
            });
        }
    }
    let filtered_any_hand_preconds = prog
        .any_preconditions
        .iter()
        .any(|&c| {
            matches!(
                c,
                Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter,
                    min,
                } if min > 0 && filter != CardFilter::Any
            )
        });
    if filtered_any_hand_preconds {
        return Err(VerifyError::ConstrainedPrivateTopDeck { pc: 0 });
    }
    let filtered_hand_preconds = prog
        .preconditions
        .iter()
        .filter(|&&c| {
            matches!(
                c,
                Condition::HasZoneMatching {
                    seat: RelSeat::Actor,
                    zone: PickZone::Hand,
                    filter,
                    min,
                } if min > 0 && filter != CardFilter::Any
            )
        })
        .count();
    if filtered_hand_preconds > 1 {
        return Err(VerifyError::ConstrainedPrivateTopDeck { pc: 0 });
    }

    let mut expected_mask = 0u128;

    for (pc, &instr) in prog.instrs.iter().enumerate() {
        expected_mask |= 1u128 << instr.opcode_id();

        if let Instr::JumpIf { cond, .. } = instr
            && let Some(zone) = hidden_zone_read_by_condition(cond)
        {
            return Err(VerifyError::HiddenZoneReadViolation {
                site: HiddenReadSite::Instr { pc },
                zone,
            });
        }

        match instr {
            Instr::AddSeatLock { kind, .. }
                if !matches!(
                    kind,
                    prizeline_core::EffectKind::None
                        | prizeline_core::EffectKind::ItemLock
                        | prizeline_core::EffectKind::AceSpecLock
                        | prizeline_core::EffectKind::ExtraPrizeOnActiveKoIfTera
                        | prizeline_core::EffectKind::EvolveFromHandLock
                        | prizeline_core::EffectKind::PoisonedCantRetreat
                ) =>
            {
                return Err(VerifyError::InvalidSeatLock { pc });
            }
            Instr::ChooseMode {
                count,
                jump_targets,
                mode_conds,
            } => {
                if !(2..=3).contains(&count) {
                    return Err(VerifyError::InvalidModeCount { pc, count });
                }
                for (i, &target_pc) in jump_targets[..count as usize].iter().enumerate() {
                    if let Some(cond) = mode_conds[i] {
                        if let Some(zone) = hidden_zone_read_by_condition(cond) {
                            return Err(VerifyError::HiddenZoneReadViolation {
                                site: HiddenReadSite::Instr { pc },
                                zone,
                            });
                        }
                        if matches!(
                            cond,
                            Condition::HasZoneMatching {
                                zone: PickZone::Deck | PickZone::Hand,
                                ..
                            } | Condition::CanEvolutionSkip
                        ) {
                            let zone = match cond {
                                Condition::HasZoneMatching { zone, .. } => zone,
                                _ => PickZone::Hand,
                            };
                            return Err(VerifyError::HiddenZoneReadViolation {
                                site: HiddenReadSite::Instr { pc },
                                zone,
                            });
                        }
                    }
                    if usize::from(target_pc) <= pc {
                        return Err(VerifyError::NonForwardJump { pc, target_pc });
                    }
                    if usize::from(target_pc) >= len {
                        return Err(VerifyError::JumpOutOfBounds { pc, target_pc, len });
                    }
                }
            }
            Instr::DealScaledDamage {
                scale:
                    DamageScale::ZoneCount(
                        RelSeat::Opponent,
                        zone @ (PickZone::Deck | PickZone::Hand),
                        _,
                    ),
                ..
            }
            | Instr::DrawUntilScaledHandSize {scale: DamageScale::ZoneCount(RelSeat::Opponent, zone @ (PickZone::Deck | PickZone::Hand), _), ..}
            | Instr::TargetedHits(prizeline_core::bytecode::TargetedHits {scale: DamageScale::ZoneCount(RelSeat::Opponent, zone @ (PickZone::Deck | PickZone::Hand), _), ..})
            | Instr::DealScaledDamageOpts {
                scale:
                    DamageScale::ZoneCount(
                        RelSeat::Opponent,
                        zone @ (PickZone::Deck | PickZone::Hand),
                        _,
                    ),
                ..
            } => {
                return Err(VerifyError::HiddenZoneReadViolation {
                    site: HiddenReadSite::Instr { pc },
                    zone,
                });
            }
            Instr::TopDeckPick {
                look,
                min,
                max,
                filter,
                dest,
                reveal_public,
                ..
            } => {
                if max == 0 || min > max || max > look {
                    return Err(VerifyError::InvalidPickBounds { pc, min, max });
                }
                match dest {
                    PickDest::ActorHand => {
                        if !reveal_public && filter != CardFilter::Any {
                            return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                        }
                    }
                    PickDest::AttachToHost | PickDest::AttachToChosenActorSlots => {
                        if !matches!(
                            filter,
                            CardFilter::Pred(_) | CardFilter::AnyEnergy
                                | CardFilter::BasicEnergy
                                | CardFilter::BasicEnergyOfElement(_)
                                | CardFilter::BasicEnergyOfEitherElement(..)
                                | CardFilter::SpecialEnergy
                                | CardFilter::EnergyProviding(_)
                        ) {
                            return Err(VerifyError::IncompatibleFilterForDest { pc, filter, dest });
                        }
                    }
                    _ => return Err(VerifyError::IncompatibleFilterForDest { pc, filter, dest }),
                }
            }
            Instr::DiscardOwnBoardEnergyFiltered { filter, min, max, .. } => {
                if max == 0 || min > max {
                    return Err(VerifyError::InvalidPickBounds { pc, min, max });
                }
                if !matches!(
                    filter,
                    CardFilter::Pred(_)
                        | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err(VerifyError::IncompatibleFilterForDest {
                        pc,
                        filter,
                        dest: PickDest::AttachToHost,
                    });
                }
            }
            Instr::HealBoardFiltered { amount: 0, .. } => return Err(VerifyError::NonPositiveCount { pc, op: "HealBoardFiltered" }),
            Instr::DiscardHostEnergyByUnits { min_units: 0, .. } => return Err(VerifyError::NonPositiveCount { pc, op: "DiscardHostEnergyByUnits" }),
            Instr::DiscardTopAndRecover { count: 0 } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "DiscardTopAndRecover" });
            }
            Instr::HitWithEnergyDiscard { units: 0, .. }
            | Instr::HitWithEnergyDiscard { damage: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "HitWithEnergyDiscard" });
            }
            Instr::MoveHostEnergyUnitsToChosenBench { units: 0 } => return Err(VerifyError::NonPositiveCount { pc, op: "MoveHostEnergyUnitsToChosenBench" }),
            Instr::MoveHostEnergy {
                min,
                max,
                filter,
                to_hand,
                to_deck,
            } => {
                if max == 0 || min > max || (to_hand && to_deck) {
                    return Err(VerifyError::InvalidPickBounds { pc, min, max });
                }
                if !matches!(
                    filter,
                    CardFilter::Pred(_) | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err(VerifyError::IncompatibleFilterForDest {
                        pc,
                        filter,
                        dest: PickDest::AttachToHost,
                    });
                }
            }
            Instr::SearchAttachToChosenBoard { active_condition, .. }
                if !prizeline_core::state::valid_condition_mask(active_condition) => {
                return Err(VerifyError::InvalidConditionMask { pc });
            }
            Instr::SearchAttachToChosenBoard { max_hosts, .. } if !(1..=9).contains(&max_hosts) => {
                return Err(VerifyError::InvalidPickBounds { pc, min: 0, max: max_hosts });
            }
            Instr::AttachToDistinctTargets {
                card_filter,
                min_targets,
                max_targets,
                ..
            } => {
                if max_targets == 0 || min_targets > max_targets {
                    return Err(VerifyError::InvalidPickBounds {
                        pc,
                        min: min_targets,
                        max: max_targets,
                    });
                }
                if !matches!(
                    card_filter,
                    CardFilter::Pred(_) | CardFilter::AnyEnergy
                        | CardFilter::BasicEnergy
                        | CardFilter::BasicEnergyOfElement(_)
                        | CardFilter::BasicEnergyOfEitherElement(..)
                        | CardFilter::SpecialEnergy
                        | CardFilter::EnergyProviding(_)
                ) {
                    return Err(VerifyError::IncompatibleFilterForDest {
                        pc,
                        filter: card_filter,
                        dest: PickDest::AttachToChosenActorSlots,
                    });
                }
            }
            Instr::MoveEnergyBetween { max: 0, .. } | Instr::BounceSlots { count: 0, .. } | Instr::DiscardTopDeck { count: 0, .. } | Instr::DiscardTopDeckCountMatching { count: 0, .. } | Instr::DiscardHandExactly { count: 0, .. } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "DiscardTopDeck",
                });
            }
            Instr::DiscardRandomHand { count: 0, .. } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "DiscardRandomHand",
                });
            }
            Instr::BenchSnipeFiltered { max_targets: 0, .. }
            | Instr::BenchSnipeFiltered { damage: 0, .. }
            | Instr::TargetedHits(prizeline_core::bytecode::TargetedHits { picks: 0, all_matching: false, .. })
            | Instr::AllocateOppDamage { picks: 0, .. }
            | Instr::AllocateOppDamage { damage_per_pick: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "targeted damage" });
            }
            Instr::MultiplyOppCounters {
                min_targets,
                max_targets,
                multiplier,
            } if min_targets > max_targets || max_targets == 0 || multiplier < 2 => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "MultiplyOppCounters",
                });
            }
            Instr::BottomDeckPick {
                look,
                min,
                max,
                filter,
                reveal_public,
                ..
            } => {
                if max == 0 || min > max || max > look {
                    return Err(VerifyError::InvalidPickBounds { pc, min, max });
                }
                if !reveal_public && filter != CardFilter::Any {
                    return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                }
            }
            Instr::DiscardTools { max: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "DiscardTools" });
            }
            Instr::DiscardTools { min, max, .. } if min > max => {
                return Err(VerifyError::InvalidPickBounds { pc, min, max });
            }
            Instr::DiscardOwnBoardEnergy { max: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "DiscardOwnBoardEnergy" });
            }
            Instr::MoveOppDamageCounters { max_counters: 0 } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "MoveOppDamageCounters" });
            }
            Instr::DrawUntilHandSize { count: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "DrawUntilHandSize",
                });
            }
            Instr::HealBoard { amount: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "HealBoard" });
            }
            Instr::PlaceCountersOnEachOppSlot { counters: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "PlaceCountersOnEachOppSlot",
                });
            }
            Instr::SelfAttackDamage { damage: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "SelfAttackDamage",
                });
            }
            Instr::Jump { target_pc }
            | Instr::JumpIf { target_pc, .. }
            | Instr::FlipCoinJump {
                on_tails_pc: target_pc,
            } => {
                let target = target_pc as usize;
                if target <= pc {
                    return Err(VerifyError::NonForwardJump { pc, target_pc });
                }
                if target >= len {
                    return Err(VerifyError::JumpOutOfBounds { pc, target_pc, len });
                }
            }
            Instr::PickFromZone {
                zone_owner,
                src,
                filter,
                min,
                max,
                distinct_elements,
                dest,
                reveal_public,
            } => {
                if max == 0 || min > max {
                    return Err(VerifyError::InvalidPickBounds { pc, min, max });
                }
                if dest.is_hand_reveal() && (zone_owner != RelSeat::Actor || src != PickZone::Hand)
                    || matches!(dest, PickDest::AttachAllToOneChosenSlot(_)) && (zone_owner != RelSeat::Actor || src != PickZone::Deck)
                { return Err(VerifyError::IncompatibleFilterForDest { pc, filter, dest }); }
                if dest.is_hand_reveal() && min > 0 && filter != CardFilter::Any {
                    let guarded = prog.preconditions.iter().any(|&c| {
                        matches!(
                            c,
                            Condition::HasZoneMatching {
                                seat: RelSeat::Actor,
                                zone: PickZone::Hand,
                                filter: pf,
                                min: pm,
                            } if pf == filter && pm >= min
                        )
                    });
                    let count = prog.instrs.iter().filter(|&&i| {
                        matches!(
                            i,
                            Instr::PickFromZone {
                                dest: PickDest::RevealInHand | PickDest::RevealInHandCountElements,
                                min: m,
                                filter: f,
                                ..
                            } if m > 0 && f != CardFilter::Any
                        )
                    }).count();
                    if pc != 0 || (distinct_elements && min > 1) || !guarded || count > 1 {
                        return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                    }
                }
                if dest == PickDest::ActorTopDeckOrdered
                    && !reveal_public
                    && (filter != CardFilter::Any || distinct_elements || src == PickZone::Discard)
                {
                    return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                }
                if src == PickZone::Deck
                    && dest == PickDest::ActorHand
                    && !reveal_public
                    && (filter != CardFilter::Any || distinct_elements)
                {
                    return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                }
                if dest == PickDest::ZoneOwnerDeckBottom
                    && (src != PickZone::Hand
                        || (zone_owner == RelSeat::Actor
                            && !reveal_public
                            && (filter != CardFilter::Any || distinct_elements)))
                {
                    return Err(VerifyError::IncompatibleFilterForDest { pc, filter, dest });
                }
                if src == PickZone::Deck && dest == PickDest::ZoneOwnerDiscard {
                    return Err(VerifyError::ForbiddenPickDeckToOwnerDiscard { pc });
                }
                if dest == PickDest::ActorTopDeckOrdered && zone_owner != RelSeat::Actor {
                    return Err(VerifyError::ForbiddenCrossOwnerTopDeck { pc });
                }
                // Opponent-hand picks are gated by the reveal dataflow in `verify_reveal_dataflow`.
                if zone_owner == RelSeat::Opponent && src == PickZone::Deck {
                    return Err(VerifyError::HiddenZoneReadViolation {
                        site: HiddenReadSite::Instr { pc },
                        zone: PickZone::Deck,
                    });
                }
                if !filter_fits_dest(filter, dest) {
                    return Err(VerifyError::IncompatibleFilterForDest { pc, filter, dest });
                }
            }
            Instr::GuessHiddenStat => {
                let guarded = prog.preconditions.iter().any(|&c| {
                    matches!(
                        c,
                        Condition::HasZoneMatching {
                            seat: RelSeat::Actor,
                            zone: PickZone::Hand,
                            filter: CardFilter::AnyCreature,
                            min,
                        } if min >= 1
                    )
                });
                let count = prog
                    .instrs
                    .iter()
                    .filter(|i| matches!(i, Instr::GuessHiddenStat))
                    .count();
                if pc != 0 || !guarded || count > 1 {
                    return Err(VerifyError::ConstrainedPrivateTopDeck { pc });
                }
            }
            Instr::DrawPerLastCount { per_card: 0 }
            | Instr::HealActivePerLastCount { per_card: 0 }
            | Instr::PlaceCountersOnChosenOppSlot { counters: 0 }
            | Instr::PlaceCountersOnSeatActive { counters: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "count" });
            }
            Instr::Draw { count: 0, .. } => {
                return Err(VerifyError::NonPositiveCount { pc, op: "Draw" });
            }
            Instr::TopDeckSplit { look: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "TopDeckSplit",
                });
            }
            Instr::MoveDamageCounters { max_counters: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "MoveDamageCounters",
                });
            }
            Instr::PlaceCountersOnSelectedSlot { counters: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "PlaceCountersOnSelectedSlot",
                });
            }
            Instr::DistributeBenchCounters { counters: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "DistributeBenchCounters",
                });
            }
            Instr::PlaceActiveCountersPerHand {
                counters_per_card: 0,
            } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "PlaceActiveCountersPerHand",
                });
            }
            Instr::HealActive { amount: 0 } => {
                return Err(VerifyError::NonPositiveCount {
                    pc,
                    op: "HealActive",
                });
            }
            _ => {}
        }
    }

    if (prog.max_fuel as usize) < len {
        return Err(VerifyError::InsufficientFuel {
            max_fuel: prog.max_fuel,
            instr_count: len,
        });
    }

    if prog.op_mask != expected_mask {
        return Err(VerifyError::OpMaskMismatch {
            expected: expected_mask,
            actual: prog.op_mask,
        });
    }

    verify_reveal_dataflow(&prog.instrs)?;
    Ok(())
}

/// Hidden zone whose card identities `cond` would read, if any.
///
/// The match is exhaustive on purpose: a new `Condition` variant fails to compile
/// here until it is classified as a public or hidden read.
fn hidden_zone_read_by_condition(cond: Condition) -> Option<PickZone> {
    match cond {
        Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: zone @ (PickZone::Hand | PickZone::Deck),
            ..
        } => Some(zone),
        Condition::HasZoneMatching { .. }
        | Condition::OppAttackDamageKoLastTurn
        | Condition::OwnActiveHasAbilityWithTrait(_)
        | Condition::OppAttackDamageKoLastTurnWithTrait(_)
        | Condition::OppKoLastTurnWithTrait(_)
        | Condition::AllOwnBoardMatch(_)
        | Condition::ActiveMatches { .. } | Condition::HostMatches(_) | Condition::HostRemainingHpAtMost(_)
        | Condition::SupporterPlayedThisTurn { .. } | Condition::AttackUsedLastOwnTurn {..} | Condition::AttackUnusedLastOwnTurn {..} | Condition::HostMovedToActiveThisTurn | Condition::HandSizesEqual | Condition::HandSize { .. }
        | Condition::OwnActiveMatches(_)
        | Condition::HostDamageCountersAtLeast(_)
        | Condition::HandSizeExactExcludingSelf(_)
        | Condition::FirstTurnOnly
        | Condition::CanSearchAndEvolveFromDeck
        | Condition::OppActiveHasSpecialCondition
        | Condition::OppActiveDamageCountersEqual(_)
        | Condition::OppKoLastTurn
        | Condition::MorePrizesThanOpp
        | Condition::OppPrizesAtMost(_)
        | Condition::OwnPrizesEqual(_)
        | Condition::HostHasEnergy(_)
        | Condition::HostHasElement(_)
        | Condition::HasHandDiscardable(_)
        | Condition::HandNonEmpty(_)
        | Condition::HasBenchSpace(_)
        | Condition::HasBenchCreature(_)
        | Condition::HasBoardMatching { .. }
        | Condition::CanEvolutionSkip
        | Condition::DeckNonEmpty(_)
        | Condition::OppActiveHasRuleBox
        | Condition::StadiumInPlay
        | Condition::StadiumMatches(_)
        | Condition::HostHasSpecialCondition
        | Condition::LastCountAtLeast(_)
        | Condition::BoardCountAtLeast { .. }
        | Condition::LastCountPositive
        | Condition::HostIsActive
        | Condition::HostHasCondition(_)
        | Condition::HostDamaged
        | Condition::HandSizeBelow(_)
        | Condition::OppPrizesEqual(_)
        | Condition::HostExtraEnergyAtLeast(_)
        | Condition::HostAttachedEnergyCardsAtLeast { .. }
        | Condition::HostEnergyUnitsAtLeast { .. }
        | Condition::CanMoveEnergy { .. }
        | Condition::HandAtMostBoardMatching { .. }
        | Condition::CanSearchEvolution { .. } => None,
    }
}

/// True iff every card `filter` can match is a card `dest` can legally receive.
fn filter_fits_dest(filter: CardFilter, dest: PickDest) -> bool {
    match dest {
        PickDest::ActorBenchAnyStage => matches!(filter, CardFilter::Pred(_) | CardFilter::AnyCreature | CardFilter::StageCreature { .. }
            | CardFilter::EvolutionCreature | CardFilter::HasSpecies(_) | CardFilter::SameSpeciesAsSource),
        PickDest::ActorBench | PickDest::ZoneOwnerBench => matches!(
            filter,
            CardFilter::Pred(_) | CardFilter::BasicCreature { .. }
                | CardFilter::BasicCreatureOfElement { .. }
                | CardFilter::BasicCreatureWithTrait(_)
                | CardFilter::BasicCreatureMaxHpOfElement { .. }
                | CardFilter::StageCreature {
                    stage: Stage::Basic
                }
                | CardFilter::SameSpeciesAsSource
        ),
        PickDest::AttachAllToOneChosenSlot(_) | PickDest::AttachToMatchingActorSlots(_)
        | PickDest::AttachToChosenActorSlots
        | PickDest::AttachToSelectedSlot
        | PickDest::AttachToHost
        | PickDest::SplitHandAndAttach => {
            matches!(
                filter,
                CardFilter::BasicEnergy
                    | CardFilter::Pred(_)
                    | CardFilter::AnyEnergy
                    | CardFilter::BasicEnergyOfElement(_)
                    | CardFilter::BasicEnergyOfEitherElement(..)
            )
        }
        PickDest::RevealInHand | PickDest::RevealInHandCountElements | PickDest::ActorHand
        | PickDest::ActorDeck
        | PickDest::ActorDiscard
        | PickDest::ZoneOwnerDeckBottom
        | PickDest::ZoneOwnerDiscard
        | PickDest::ActorTopDeckOrdered => true,
        PickDest::SwapSelectedSlotRoot => matches!(
            filter,
            CardFilter::Pred(_)
                | CardFilter::BasicCreature { .. }
                | CardFilter::BasicCreatureOfElement { .. }
        ),
    }
}

/// Exact DAG dataflow check over `(pc, opp_hand_revealed)` proving `RevealOppHand`
/// is balanced on every reachable path, never leaked at any `Instr::Halt`, and
/// definitely open at every `PickFromZone` reading the opponent's hand.
///
/// An opponent-hand pick that no path reaches is rejected too: nothing proves a
/// reveal there, and dead hidden-zone reads have no legitimate use.
fn verify_reveal_dataflow(instrs: &[Instr]) -> Result<(), VerifyError> {
    const STATE_CLOSED: u8 = 0b01;
    const STATE_OPEN: u8 = 0b10;

    let mut reachable = vec![0u8; instrs.len()];
    reachable[0] = STATE_CLOSED;

    for (pc, &instr) in instrs.iter().enumerate() {
        let state = reachable[pc];
        if state != STATE_OPEN
            && matches!(
                instr,
                Instr::PickFromZone {
                    zone_owner: RelSeat::Opponent,
                    src: PickZone::Hand,
                    ..
                }
            )
        {
            return Err(VerifyError::HiddenZoneReadViolation {
                site: HiddenReadSite::Instr { pc },
                zone: PickZone::Hand,
            });
        }
        if state == 0 {
            continue;
        }

        match instr {
            Instr::Halt => {
                if (state & STATE_OPEN) != 0 {
                    return Err(VerifyError::UnbalancedRevealOppHand {
                        pc,
                        reason: RevealBalanceError::LeakedAtHalt,
                    });
                }
            }
            Instr::RevealOppHand { active: true } => {
                if (state & STATE_OPEN) != 0 {
                    return Err(VerifyError::UnbalancedRevealOppHand {
                        pc,
                        reason: RevealBalanceError::NestedOpen,
                    });
                }
                reachable[pc + 1] |= STATE_OPEN;
            }
            Instr::RevealOppHand { active: false } => {
                if (state & STATE_CLOSED) != 0 {
                    return Err(VerifyError::UnbalancedRevealOppHand {
                        pc,
                        reason: RevealBalanceError::CloseWithoutOpen,
                    });
                }
                reachable[pc + 1] |= STATE_CLOSED;
            }
            Instr::CopyLastDiscardedAttack { .. } | Instr::CopyOppAttack { .. } | Instr::CopyBenchAttack { .. } | Instr::CopyOppActiveAttackIfTera => {
                if (state & STATE_OPEN) != 0 {
                    return Err(VerifyError::UnbalancedRevealOppHand {
                        pc,
                        reason: RevealBalanceError::NestedOpen,
                    });
                }
                reachable[pc + 1] |= state;
            }
            Instr::ChooseMode {
                count,
                jump_targets,
                mode_conds,
            } => {
                let n = usize::from(count.min(3));
                for &target in &jump_targets[..n] {
                    reachable[target as usize] |= state;
                }
                if mode_conds[..n].iter().all(Option::is_some) && pc + 1 < instrs.len() {
                    reachable[pc + 1] |= state;
                }
            }
            Instr::Jump { target_pc } => {
                reachable[target_pc as usize] |= state;
            }
            Instr::JumpIf { target_pc, .. }
            | Instr::FlipCoinJump {
                on_tails_pc: target_pc,
            } => {
                reachable[pc + 1] |= state;
                reachable[target_pc as usize] |= state;
            }
            _ => {
                reachable[pc + 1] |= state;
            }
        }
    }

    Ok(())
}
