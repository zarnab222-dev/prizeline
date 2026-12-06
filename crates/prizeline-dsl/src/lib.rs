//! Clean-room typed card-effect IR, reusable effect-category building blocks,
//! static admission validator, bytecode VM, and auto-rendered card text.
//!
//! Strictly IP-free: contains no real-card data or third-party simulator schemas.

use prizeline_core::Visibility;

/// Provenance citation required for every admitted mechanic or card definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulingRef {
    pub source: &'static str,
    pub note: &'static str,
}

/// High-level card supertypes (IP-free structural classification).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CardSupertype {
    Creature = 0,
    Trainer = 1,
    Energy = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CreatureStage {
    Basic = 0,
    Stage1 = 1,
    Stage2 = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TrainerKind {
    Item = 0,
    Supporter = 1,
    Stadium = 2,
    Tool = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EnergyKind {
    Basic = 0,
    Special = 1,
}

/// Elemental types (generic symbolic codes matching public tournament notation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ElementType {
    Colorless = 0,
    Grass = 1,
    Fire = 2,
    Water = 3,
    Lightning = 4,
    Psychic = 5,
    Fighting = 6,
    Darkness = 7,
    Metal = 8,
    Dragon = 9,
}

/// Reusable card-effect building blocks surfaced by the v0.1 tournament pair.
///
/// Every admitted card compiles down to combinations of these engine primitives
/// rather than bespoke per-card kernel hacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectCategory {
    /// Vanilla attack damage with standard Active Weakness/Resistance.
    ActiveAttackDamage,
    /// Targeted attack damage to any opponent board slot (no W/R on bench).
    BenchSnipeDamage,
    /// Place damage counters (effect of attack/ability/stadium; bypasses W/R & damage prevention).
    PlaceDamageCounters,
    /// Move existing damage counters between board slots.
    MoveDamageCounters,
    /// Pre-commit prevention of attack damage (e.g., bench protection / Tera bench rule).
    PreventBenchAttackDamage,
    /// Pre-commit prevention of damage counters placed on bench by opponent attacks/abilities.
    PreventBenchCounters,
    /// Search deck with filter, reveal, move to hand/bench/attach, then shuffle.
    DeckSearchAndShuffle,
    /// Inspect top-N of deck and split between hand and bottom of deck (no shuffle).
    TopDeckSplit,
    /// Recover filtered cards from discard pile to hand, deck, or board attachment.
    DiscardRecovery,
    /// Shuffle hand into deck (or bottom of deck) and draw N cards.
    HandShuffleDraw,
    /// Reveal opponent hand and discard matching cards.
    OpponentHandRevealDiscard,
    /// Draw N cards (unconditional, on-evolve, on-attach, on-damaged, or post-KO gated).
    DrawCards,
    /// Switch active with bench (self or opponent).
    SwitchActive,
    /// Return self + attached cards to hand or shuffle into deck (incarnation reset).
    SelfBounceOrShuffle,
    /// Skip Stage 1 evolution directly from Basic to Stage 2.
    EvolutionSkip,
    /// Discard attached energy (direct or gated by coin flip `Chance` node).
    EnergyRemoval,
    /// Coin-flip `Chance` branch.
    CoinFlipChance,
    /// Apply a Special Condition (e.g., Confused).
    ApplySpecialCondition,
    /// Turn-scoped or continuous play restriction (Item lock, ACE SPEC lock).
    PlayRestrictionLock,
    /// Continuous stat modifier (e.g., retreat cost reduction from Tool).
    ContinuousStatModifier,
    /// On-enter-bench or on-attack-damage reactive trigger.
    ReactiveTrigger,
    /// Special energy providing typed energy + on-attach effect.
    SpecialEnergyAttachTrigger,
}

/// Capability-checked IR opcode metadata (v0.1 scaffold; expanded in Stage 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    MoveCard,
    DealAttackDamage,
    PlaceDamageCounters,
    MoveDamageCounters,
    Draw,
    Shuffle,
    PutBottomDeck,
    CoinFlip,
    SwitchBoard,
    ApplyCondition,
    AddLastingEffect,
    SearchDeck,
    PeekTopDeck,
    DiscardAttached,
}

impl OpKind {
    pub const fn default_visibility(self) -> Visibility {
        match self {
            Self::MoveCard
            | Self::DealAttackDamage
            | Self::PlaceDamageCounters
            | Self::MoveDamageCounters
            | Self::Shuffle
            | Self::PutBottomDeck
            | Self::CoinFlip
            | Self::SwitchBoard
            | Self::ApplyCondition
            | Self::AddLastingEffect
            | Self::DiscardAttached => Visibility::Public,
            Self::Draw | Self::SearchDeck | Self::PeekTopDeck => Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_defaults_to_hidden_visibility() {
        assert_eq!(OpKind::Draw.default_visibility(), Visibility::Hidden);
        assert_eq!(OpKind::SearchDeck.default_visibility(), Visibility::Hidden);
        assert_eq!(OpKind::PeekTopDeck.default_visibility(), Visibility::Hidden);
        assert_eq!(OpKind::CoinFlip.default_visibility(), Visibility::Public);
    }
}
