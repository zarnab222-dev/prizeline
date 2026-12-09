//! Core pointer-free match state, rules FSM boundary, and visibility contracts.
//!
//! This crate is strictly IP-free: it contains no franchise names, artwork, or
//! real-card definitions (enforced by `prizeline-cards-standard`'s `ip_firewall` test).
//!
//! # Layout
//!
//! - [`spec`]: immutable match inputs (`CardDef`, `MatchSpec`, `FormatConfig`, effect enums).
//! - [`state`]: the fixed-size [`MatchState`] (2,816 B, 64-byte aligned) and its primitives.
//!   `state/mod.rs` holds the row types, flags, and accessors; `piles` (ordered zones and
//!   deck/prize bookkeeping), `board` (slots, attachments, locks, lasting effects), `energy`
//!   (HP, energy units, attack and retreat costs), `invariants`, `hash`, `hidden`
//!   (information-set resampling), and `settled` (snapshot import/export) extend it.
//! - [`engine`]: the rules FSM over `MatchState`. `engine/mod.rs` holds `advance` and frame
//!   plumbing; `legal` enumerates actions, `apply` applies actions and chance outcomes,
//!   `combat` resolves attacks, damage, and knockouts, and `turn` covers setup, draw,
//!   end-of-turn effects, and checkup.
//! - [`bytecode`] and [`vm`]: the card-effect instruction set and its interpreter. `vm/mod.rs`
//!   holds VM types and free helpers; `exec` is the main loop, `filters` evaluates conditions,
//!   `triggers` queues deferred triggers, `legal`/`prompts` drive pending VM prompts, `pick`,
//!   `helpers`, and `frames` support them, and `visibility` answers noninterference queries.
//!   VM regression tests live in `vm/tests/`.
//! - [`view`]: per-seat observations (`PlayerView`) and the `Action` vocabulary.
//! - [`predicates`], [`rng`], [`replay`], [`puzzle`]: shared card predicates, keyed
//!   deterministic randomness, dual replay logs, and exact tactical-puzzle solvers.
//!
//! # Where new work goes
//!
//! Cards never live here: real cards are authored in `prizeline-cards-standard` and synthetic
//! ones in `prizeline-cards-micro`. A missing mechanic becomes a generic primitive here (an
//! `Instr` in [`bytecode`] executed in `vm/exec.rs`, or a `PassiveEffect` in [`spec`]) plus a
//! `ProgramBuilder` method in `prizeline-dsl`, tested on the synthetic set first.

pub mod bytecode;
pub mod engine;
pub mod predicates;
pub mod puzzle;
pub mod replay;
pub mod rng;
pub mod spec;
pub mod state;
pub mod view;
pub mod vm;

#[cfg(test)]
pub(crate) mod test_support;

pub use bytecode::{
    BoardFilter, CompiledProgram, Condition, Instr, PickDest, PickZone, ProgramId, RelSeat,
    TriggerDef, TriggerKind,
};
pub use engine::StepError;
pub use rng::{RngDomain, deterministic_shuffle, keyed_bounded, keyed_u64};
pub use spec::{
    AbilityDef, AttackDef, AttackEffect, CardDef, CardDefId, CardFilter, Element, EnergyCost,
    EnergyKind, FormatConfig, MatchSpec, PassiveEffect, SimpleEffect, Stage, Supertype,
    TrainerKind,
};
pub use state::{
    COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISON_HEAVY, COND_POISONED,
    CardRow8, ChanceKind, Effect16, HEAVY_POISON_COUNTERS, EffectKind, Event8, Frame32, Header64, InPlay16, InvariantError, MatchState, NONE_U8,
    Phase, Pile4, PromptKind, Zone, active_slot, bench_slot, deck_pile, discard_pile, hand_pile,
    lost_pile, prize_pile, reveal_pile,
};
pub use state::{SettledBoardSlot, SettledEffect, SettledMainHistory, SettledMainSnapshot};
pub use view::{Action, ActionList, BoardSlotView, MAX_INLINE_ACTIONS, PlayerView, PublicEvent};
pub use view::{VisibleBoardSlotRefs, VisibleCardRef, VisibleCardRefs};

pub const MAX_CARDS: usize = 120;
pub const MAX_PILES: usize = 16;
pub const MAX_BOARD_SLOTS: usize = 18;
pub const MAX_FRAMES: usize = 16;
pub const MAX_EFFECTS: usize = 32;
pub const MAX_EVENTS: usize = 32;
pub const SCRATCH_BYTES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Seat {
    P0 = 0,
    P1 = 1,
}

impl Seat {
    #[inline]
    pub const fn opponent(self) -> Self {
        match self {
            Self::P0 => Self::P1,
            Self::P1 => Self::P0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Visibility {
    Public = 0,
    Owner(Seat),
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum RulesetVersion {
    /// Official ruleset pinned to the February 2026 rules update.
    Standard2026_02 = 1,
}

/// Stable physical-card identifier within a 120-card match (`0..120`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct CardId(pub u8);

/// Monotonic identity assigned each time a creature enters play so leaving and
/// returning to play never revives a stale lasting effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct IncarnationId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchOutcome {
    Winner(Seat),
    /// Turn-cap draw (synthetic bounded games).
    Draw,
    /// Simultaneous equal win conditions under Standard2026_02 (triggers 6-prize tiebreaker game).
    SuddenDeathTiebreak,
}

/// Distinguishes exact finite discrete chance distributions from macro shuffles
/// so exact solvers never mistake a seed-conditioned shuffle for a 1-outcome node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChanceSpec {
    /// Fair coin flip: `0` = tails (1/2), `1` = heads (1/2).
    FairCoin,
    /// Exact uniform discrete choice over `0..outcomes` (e.g., random card from hand).
    UniformChoice,
    /// Macro deck shuffle (sampled in simulation; factored/weighted in exact traversal).
    MacroShuffle { seat: Seat, pile_len: u8 },
    /// Opening setup shuffle & deal (sampled in simulation; factored in exact traversal).
    OpeningDeal,
}

/// Resumable kernel step boundary shared by simulation and exact search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepOutcome {
    Decision { chooser: Seat },
    Chance { spec: ChanceSpec, outcomes: u16 },
    Terminal { outcome: MatchOutcome },
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn match_state_layout_contract() {
        assert_eq!(size_of::<Header64>(), 64);
        assert_eq!(size_of::<CardRow8>(), 8);
        assert_eq!(size_of::<Pile4>(), 4);
        assert_eq!(size_of::<InPlay16>(), 16);
        assert_eq!(size_of::<Frame32>(), 32);
        assert_eq!(size_of::<Effect16>(), 16);
        assert_eq!(size_of::<Event8>(), 8);
        assert_eq!(align_of::<MatchState>(), 64);
        assert_eq!(size_of::<MatchState>(), 2_816);
    }

    #[test]
    fn seat_opponent_is_involution() {
        assert_eq!(Seat::P0.opponent(), Seat::P1);
        assert_eq!(Seat::P1.opponent(), Seat::P0);
    }
}
