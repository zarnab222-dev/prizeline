//! Zero-allocation resumable bytecode VM and reactive trigger scheduler.
//!
//! Executes flat `CompiledProgram` bytecode directly on `MatchState::frames[16]`
//! and `MatchState::scratch[128]` with exact suspension/resume across `Decision`
//! and `Chance` boundaries. Strictly IP-free.

use crate::bytecode::{
    BoardFilter, Condition, Instr, PickDest, PickZone, ProgramId, RelSeat, TriggerKind,
};
use crate::bytecode::{DamageScale, HostLockKind, SlotAction, SlotTarget, TopDeckRest};
use crate::engine::{KoWindow, ResumeTag};
use crate::rng::RngDomain;
use crate::spec::{CardDef, CardDefId, CardFilter, Element, MatchSpec, Stage, Supertype};
use crate::state::{
    ChanceKind, Effect16, Frame32, LIMIT_TRIGGERS, LIMIT_VM_STEPS, MatchState, NONE_U8,
    PUB_EVENT_SEARCH_REVEAL, Phase, PromptKind, REVEAL_P0, REVEAL_P1, REVEAL_PUBLIC,
    REVEAL_TEMPORARY, SEAT_FLAG_KO_DURING_OPP_LAST_TURN, Zone, active_slot, bench_slot, deck_pile,
    discard_pile, hand_pile, is_active_slot, prize_pile, reveal_bit_for, reveal_pile,
    seat_slot_range, shuffle_buf_pile, slot_owner,
};
use crate::view::{Action, ActionList};
use crate::{CardId, MAX_CARDS, Seat};

mod triggers;
mod filters;
mod visibility;
mod energy_hit;
mod exec;
mod legal;
mod prompts;
mod helpers;
mod pick;
mod frames;

/// Maximum queued deferred triggers stored inside `MatchState::scratch[128]`.
pub(crate) const MAX_DEFERRED_TRIGGERS: usize = (crate::SCRATCH_BYTES - 4) / DEFERRED_ENTRY_BYTES;
const MAX_TOTAL_VM_STEPS: usize = 256;
/// Byte width of each serialized `DeferredTrigger` in the scratch FIFO.
pub(crate) const DEFERRED_ENTRY_BYTES: usize = 5;
const _: () = assert!(4 + MAX_DEFERRED_TRIGGERS * DEFERRED_ENTRY_BYTES <= crate::state::DECK_MULTISET_KNOWN);

/// Bit in `Frame32::flags[3]` recording that this VM frame activated `RevealOppHand`.
const VM_FLAG_OPP_REVEAL: u8 = 1 << 7;
const VM_RECENT_DISCARD: u8 = 1 << 5;
const VM_DISCARD_OPP: u8 = 1 << 6;
/// Mask in `Frame32::flags[3]` storing `VmContext`.
const VM_FLAG_CONTEXT_MASK: u8 = 0x0F;

/// Execution completion context for a VM program or deferred trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum VmContext {
    Main = 0,
    Attack = 1,
    EndTurn = 2,
}

impl VmContext {
    #[inline]
    pub(crate) const fn from_u8(v: u8) -> Self {
        match v & VM_FLAG_CONTEXT_MASK {
            1 => Self::Attack,
            2 => Self::EndTurn,
            _ => Self::Main,
        }
    }
}

/// The source definition supplies the immutable program and trigger configuration.
struct DeferredTrigger {
    actor_seat: Seat,
    host_slot: u8,
    source_card: u8,
    /// Host incarnation for board triggers, attacking incarnation for damage triggers.
    host_incarnation: u16,
}

#[inline]
pub(crate) const fn resolve_seat(actor: Seat, rel: RelSeat) -> Seat {
    match rel {
        RelSeat::Actor => actor,
        RelSeat::Opponent => actor.opponent(),
    }
}

#[inline]
pub(crate) const fn pick_zone_pile(seat: Seat, zone: PickZone) -> usize {
    match zone {
        PickZone::Deck => deck_pile(seat),
        PickZone::Hand => hand_pile(seat),
        PickZone::Discard => discard_pile(seat),
    }
}

/// Return true iff `s2_def` (Stage 2) can evolution-skip directly onto `basic_def` (Basic)
/// via a matching Stage 1 link in `spec.card_defs` (or direct species link if Stage 1 omitted).
pub(crate) fn stage2_can_skip_onto_basic(
    spec: &MatchSpec,
    basic_def: &CardDef,
    s2_def: &CardDef,
) -> bool {
    if !basic_def.is_basic_creature()
        || s2_def.enter_only_via_effect
        || s2_def.supertype != Supertype::Creature
        || s2_def.stage != Some(Stage::Stage2)
    {
        return false;
    }
    let Some(s1_species) = s2_def.evolves_from_species else {
        return false;
    };
    if s1_species == basic_def.species_id {
        return true;
    }
    spec.card_defs.iter().any(|d| {
        d.supertype == Supertype::Creature
            && d.stage == Some(Stage::Stage1)
            && d.species_id == s1_species
            && d.evolves_from_species == Some(basic_def.species_id)
    })
}

fn board_energy_filter(ins: Instr) -> CardFilter {
    match ins {
        Instr::DiscardOwnBoardEnergyFiltered { filter, .. } => filter,
        Instr::DiscardOwnBoardEnergy { basic_only: true, .. } => CardFilter::BasicEnergy,
        Instr::DiscardOwnBoardEnergy { basic_only: false, .. } => CardFilter::AnyEnergy,
        _ => unreachable!("expected board energy selection"),
    }
}

impl Frame32 {
    // Nine per-slot allocation counts fit in five words of instruction-local storage.
    fn target_picks(&self, relative_slot: usize) -> u8 {
        self.regs[relative_slot / 2].to_le_bytes()[relative_slot % 2]
    }

    fn add_target_pick(&mut self, relative_slot: usize) {
        let mut counts = self.regs[relative_slot / 2].to_le_bytes();
        counts[relative_slot % 2] += 1;
        self.regs[relative_slot / 2] = u16::from_le_bytes(counts);
        self.flags[4] += 1;
    }
}

// A trigger with an independent subject resolves its host from the source card.
const TRIGGER_SOURCE_HOST: u8 = NONE_U8 - 1;

#[cfg(test)]
mod tests;
