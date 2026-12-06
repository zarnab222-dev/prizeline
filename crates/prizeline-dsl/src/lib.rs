//! Clean-room typed card-effect IR, static admission validator, bytecode VM,
//! and auto-rendered card text.
//!
//! Strictly IP-free: contains no real-card data or third-party simulator schemas.

use prizeline_core::Visibility;

/// Provenance citation required for every admitted mechanic or card definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulingRef {
    pub source: &'static str,
    pub note: &'static str,
}

/// Capability-checked IR opcode metadata (v0.1 scaffold).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    MoveCard,
    DealAttackDamage,
    PlaceDamageCounters,
    Draw,
    Shuffle,
    CoinFlip,
}

impl OpKind {
    pub const fn default_visibility(self) -> Visibility {
        match self {
            Self::MoveCard
            | Self::DealAttackDamage
            | Self::PlaceDamageCounters
            | Self::Shuffle
            | Self::CoinFlip => Visibility::Public,
            Self::Draw => Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_defaults_to_hidden_visibility() {
        assert_eq!(OpKind::Draw.default_visibility(), Visibility::Hidden);
        assert_eq!(OpKind::CoinFlip.default_visibility(), Visibility::Public);
    }
}
