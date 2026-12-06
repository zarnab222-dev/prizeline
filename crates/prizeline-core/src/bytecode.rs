//! Flat, capability-checked card-effect bytecode IR executed directly by the
//! zero-allocation resumable VM in `prizeline-core`.
//!
//! Strictly IP-free: all instructions represent generic TCG building blocks
//! with statically declared visibility and bounded forward-only control flow.

use crate::spec::{CardFilter, Element};
use crate::state::EffectKind;
use crate::Visibility;

/// Dense identifier for a compiled effect program in `MatchSpec::programs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(transparent)]
pub struct ProgramId(pub u16);

/// Relative seat reference inside a card program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RelSeat {
    Actor = 0,
    Opponent = 1,
}

/// Zone source for unified `PickFromZone` card selection ops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PickZone {
    Deck = 0,
    Hand = 1,
    Discard = 2,
}

/// Destination for cards selected by `PickFromZone`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PickDest {
    ActorHand = 0,
    ActorBench = 1,
    ActorDeck = 2,
    ActorDiscard = 3,
    ZoneOwnerDiscard = 4,
    AttachToSelectedSlot = 5,
    SplitHandAndAttach = 6,
}

/// Predicate over in-play board slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardFilter {
    Any,
    ActiveOnly,
    BenchOnly,
    Basic,
    Stage1,
    Stage2,
    Damaged,
    HasElement(Element),
    HasAttachedEnergy { special_only: bool },
}

/// Pure boolean predicate checked both at legality time (`preconditions`) and runtime (`JumpIf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    OppKoLastTurn,
    MorePrizesThanOpp,
    OppPrizesAtMost(u8),
    OwnPrizesEqual(u8),
    HostHasEnergy(Element),
    HostHasElement(Element),
    /// Actor has at least `count` other cards in hand (excluding the card being played).
    HasHandDiscardable(u8),
    /// Public hand-size check: `seat`'s hand contains >= 1 card (does not inspect card identities).
    HandNonEmpty(RelSeat),
    HasBenchSpace(RelSeat),
    HasBenchCreature(RelSeat),
    HasZoneMatching {
        seat: RelSeat,
        zone: PickZone,
        filter: CardFilter,
        min: u8,
    },
    HasBoardMatching {
        seat: RelSeat,
        filter: BoardFilter,
    },
    /// Actor can legally skip Stage 1 (turn > 2, Basic in play entered before this turn, matching Stage 2 in hand).
    CanEvolutionSkip,
    DeckNonEmpty(RelSeat),
    /// True iff the previous `Draw` / `ShuffleHand*` moved >= 1 card.
    LastCountPositive,
}

/// Reactive trigger timing windows (pinned to Standard2026_02 deferral semantics).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TriggerKind {
    /// Fires when this Basic creature is played from hand onto the Bench.
    OnBenchFromHand = 0,
    /// Fires when this Evolution creature is played from hand to evolve (including evolution skip).
    OnEvolveFromHand = 1,
    /// Fires when this Special Energy is attached from hand to a creature.
    OnAttachFromHand = 2,
    /// Stadium trigger: fires whenever any player puts a Basic non-Darkness creature onto Bench during their turn.
    OnBasicNonDarknessBenchedDuringTurn = 3,
    /// Tool trigger: fires when host is Active and damaged by opponent's attack (even if KO'd).
    OnActiveDamagedByOppAttack = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TriggerDef {
    pub kind: TriggerKind,
    pub optional: bool,
    /// Optional once-per-turn named ability group bit (`0..16`).
    pub named_group_bit: Option<u8>,
    pub program: ProgramId,
}

/// Capability-checked flat bytecode instructions (zero heap allocation in execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Instr {
    Noop,
    Halt,
    /// Unconditional forward jump (`target_pc > current_pc`).
    Jump {
        target_pc: u16,
    },
    /// Conditional forward jump (`target_pc > current_pc`).
    JumpIf {
        cond: Condition,
        target_pc: u16,
    },
    /// Fair coin flip (`ChanceSpec::FairCoin`); jumps to `on_tails_pc` on tails (`0`), falls through on heads (`1`).
    FlipCoinJump {
        on_tails_pc: u16,
    },
    /// Draw up to `count` cards; writes actual drawn count to frame `last_count`.
    Draw {
        seat: RelSeat,
        count: u8,
    },
    /// Move seat's hand into deck and emit `ChanceKind::ShuffleDeck`; sets `last_count` = moved.
    ShuffleHandIntoDeck {
        seat: RelSeat,
    },
    /// Move seat's hand to a temporary buffer, shuffle via chance node, append to bottom of deck; sets `last_count` = moved.
    ShuffleHandToBottomDeck {
        seat: RelSeat,
    },
    /// Shuffle seat's deck via explicit `ChanceKind::ShuffleDeck`.
    ShuffleDeck {
        seat: RelSeat,
    },
    /// Peek top `look` cards of actor's deck, pick 1 to hand, put rest on bottom (known to actor).
    TopDeckSplit {
        look: u8,
    },
    /// Temporarily toggle public reveal of opponent's hand during program execution.
    RevealOppHand {
        active: bool,
    },
    /// Prompt actor to pick a matching board slot, storing it in frame `selected_slot`.
    ChooseBoardSlot {
        seat: RelSeat,
        filter: BoardFilter,
    },
    /// Unified zone selection building block (Deck/Hand/Discard -> Hand/Bench/Deck/Discard/Attach/Split).
    PickFromZone {
        zone_owner: RelSeat,
        src: PickZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        distinct_elements: bool,
        dest: PickDest,
        reveal_public: bool,
    },
    /// Deal active attack damage with Weakness & Resistance (fires on-damaged Tool triggers on >0 damage).
    DealActiveDamage {
        base: u16,
    },
    /// Deal targeted attack damage to any opponent board slot (W/R only on Active; respects bench damage shields).
    BenchSnipeDamage {
        damage: u16,
    },
    /// Place `counters_per_card * actor_hand.len()` damage counters on opponent's Active.
    PlaceActiveCountersPerHand {
        counters_per_card: u8,
    },
    /// Distribute `counters` damage counters across opponent's Bench (blocked by bench counter Stadium).
    DistributeBenchCounters {
        counters: u8,
    },
    /// Move up to `max_counters` damage counters from 1 actor slot to 1 opponent slot (respects bench counter Stadium).
    MoveDamageCounters {
        max_counters: u8,
    },
    /// Place `counters` damage counters onto the frame's `selected_slot`.
    PlaceCountersOnSelectedSlot {
        counters: u8,
    },
    /// Switch `seat`'s Active with one of `seat`'s Bench (chosen by actor).
    SwitchActive {
        seat: RelSeat,
    },
    /// Move actor's host board slot + evolutions + attachments to Hand (`to_deck=false`) or Deck (`to_deck=true`, incarnation reset).
    BounceOrShuffleHost {
        to_deck: bool,
    },
    /// Evolution skip: choose eligible own Basic and matching Stage 2 in hand, evolving directly and firing `OnEvolveFromHand`.
    EvolutionSkipBasicToStage2,
    /// Discard 1 Energy (or Special Energy only) from an opponent's board slot (choosing energy type if >1 distinct).
    DiscardOppEnergy {
        special_only: bool,
    },
    /// Apply Special Condition bit(s) to `seat`'s Active (enforcing rotational mutual exclusion).
    ApplyCondition {
        seat: RelSeat,
        cond: u8,
    },
    /// Add a turn-scoped seat lock (e.g., Item lock expiring `turn + turns_ahead`).
    AddSeatLock {
        kind: EffectKind,
        turns_ahead: u8,
    },
    /// Heal `amount` damage from actor's Active slot.
    HealActive {
        amount: u16,
    },
}

impl Instr {
    /// Dense opcode index (`0..26`) for op-saturation tracking.
    pub const fn opcode_id(&self) -> u8 {
        match self {
            Self::Noop => 0,
            Self::Halt => 1,
            Self::Jump { .. } => 2,
            Self::JumpIf { .. } => 3,
            Self::FlipCoinJump { .. } => 4,
            Self::Draw { .. } => 5,
            Self::ShuffleHandIntoDeck { .. } => 6,
            Self::ShuffleHandToBottomDeck { .. } => 7,
            Self::ShuffleDeck { .. } => 8,
            Self::TopDeckSplit { .. } => 9,
            Self::RevealOppHand { .. } => 10,
            Self::ChooseBoardSlot { .. } => 11,
            Self::PickFromZone { .. } => 12,
            Self::DealActiveDamage { .. } => 13,
            Self::BenchSnipeDamage { .. } => 14,
            Self::PlaceActiveCountersPerHand { .. } => 15,
            Self::DistributeBenchCounters { .. } => 16,
            Self::MoveDamageCounters { .. } => 17,
            Self::PlaceCountersOnSelectedSlot { .. } => 18,
            Self::SwitchActive { .. } => 19,
            Self::BounceOrShuffleHost { .. } => 20,
            Self::EvolutionSkipBasicToStage2 => 21,
            Self::DiscardOppEnergy { .. } => 22,
            Self::ApplyCondition { .. } => 23,
            Self::AddSeatLock { .. } => 24,
            Self::HealActive { .. } => 25,
        }
    }

    /// Statically declared visibility class of this operation.
    pub const fn visibility(&self) -> Visibility {
        match self {
            Self::Draw { .. } | Self::TopDeckSplit { .. } => Visibility::Hidden,
            Self::PickFromZone {
                src: PickZone::Deck,
                reveal_public: false,
                ..
            } => Visibility::Hidden,
            _ => Visibility::Public,
        }
    }
}

/// Verified, flat compiled bytecode program stored in `MatchSpec::programs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledProgram {
    pub preconditions: Vec<Condition>,
    pub instrs: Vec<Instr>,
    pub max_fuel: u16,
    /// Bitmask of distinct `Instr::opcode_id()` values used by this program.
    pub op_mask: u32,
}

impl CompiledProgram {
    pub fn from_instrs(preconditions: Vec<Condition>, instrs: Vec<Instr>) -> Self {
        let mut op_mask = 0u32;
        for ins in &instrs {
            op_mask |= 1u32 << ins.opcode_id();
        }
        let max_fuel = (instrs.len() as u16).saturating_add(4);
        Self {
            preconditions,
            instrs,
            max_fuel,
            op_mask,
        }
    }
}
