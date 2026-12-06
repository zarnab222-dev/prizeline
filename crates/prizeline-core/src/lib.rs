//! Core pointer-free match state, rules FSM boundary, and visibility contracts.
//!
//! This crate is strictly IP-free: it contains no franchise names, artwork, or
//! real-card definitions.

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

/// Monotonic identity assigned each time a Pokemon enters play so leaving and
/// returning to play never revives a stale lasting effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct IncarnationId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Header64 {
    pub raw: [u8; 64],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CardRow8 {
    pub raw: [u8; 8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Pile4 {
    pub raw: [u8; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct InPlay16 {
    pub raw: [u8; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Frame32 {
    pub raw: [u8; 32],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Effect16 {
    pub raw: [u8; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Event8 {
    pub raw: [u8; 8],
}

/// Pointer-free baseline snapshot layout (2,816 bytes, 64-byte aligned).
///
/// Field internals will be refined against the frozen v0.1 card corpus while
/// keeping exact size/alignment and zero-allocation invariants enforced by CI.
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct MatchState {
    pub header: Header64,
    pub cards: [CardRow8; MAX_CARDS],
    pub piles: [Pile4; MAX_PILES],
    pub board: [InPlay16; MAX_BOARD_SLOTS],
    pub frames: [Frame32; MAX_FRAMES],
    pub effects: [Effect16; MAX_EFFECTS],
    pub events: [Event8; MAX_EVENTS],
    pub scratch: [u8; SCRATCH_BYTES],
}

impl MatchState {
    /// Explicit snapshot helper so full-state copies stay visible in review.
    #[inline]
    pub fn snapshot(&self) -> Self {
        self.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchOutcome {
    Winner(Seat),
    Draw,
}

/// Resumable kernel step boundary shared by simulation and exact search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Decision { chooser: Seat },
    Chance { outcomes: u16 },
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
