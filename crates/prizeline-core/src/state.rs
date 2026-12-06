//! Pointer-free `MatchState` (2,816 bytes, 64-byte aligned), ordered-zone
//! doubly-linked list primitives, incarnation tracking, canonical hashing,
//! and strict structural invariant checks.

use crate::rng::{RngDomain, deterministic_shuffle, keyed_bounded};
use crate::spec::{
    CardDefId, Element, EnergyKind, MatchSpec, PassiveEffect, Supertype, TrainerKind,
};
use crate::spec::{EnergyProvision, Stage};
use crate::{
    CardId, IncarnationId, MAX_BOARD_SLOTS, MAX_CARDS, MAX_EFFECTS, MAX_EVENTS, MAX_FRAMES,
    MAX_PILES, MatchOutcome, RulesetVersion, SCRATCH_BYTES, Seat,
};

// Transient failure codes used only within an action or chance resolution.
// Scratch byte reserved for replay provenance of the last successful transition.
pub(crate) const HIDDEN_CONDITION_READ: usize = 2;
pub(crate) const LIMIT_VM_STEPS: u8 = 1;
pub(crate) const LIMIT_TRIGGERS: u8 = 2;
const LIMIT_EFFECTS: u8 = 3;

/// Former stadium owner plus one while an expanded bench is being reduced.
pub(crate) const BENCH_DISCARD_PRIORITY: usize = 3;
#[path = "mixed_prizes.rs"]
mod mixed_prizes;

/// Per-seat bit: the seat knows its deck multiset (see `MatchState::deck_multiset_known`).
/// Last scratch byte, past the deferred-trigger region.
pub(crate) const DECK_MULTISET_KNOWN: usize = SCRATCH_BYTES - 1;
/// Second-attack window state for `AllowSecondAttackWhileConditionShieldStadium`:
/// `0` = normal, `1` = bonus attack window open, `2` = bonus attack used this turn.
pub(crate) const SECOND_ATTACK_STATE: usize = SCRATCH_BYTES - 2;
/// Attacking creature incarnation (`u16` little-endian) eligible for the second attack.
pub(crate) const SECOND_ATTACK_INC_LO: usize = SCRATCH_BYTES - 4;
pub(crate) const SECOND_ATTACK_INC_HI: usize = SCRATCH_BYTES - 3;
pub(crate) const SLOT_KO_BY_ATTACK_DAMAGE: u8 = 1 << 1;
pub(crate) const SLOT_KO_BY_TERA_ATTACK_DAMAGE: u8 = 1 << 2;
/// Discard-only row flag; cleared as soon as the physical card leaves discard.
pub(crate) const DISCARD_RETURN_TO_ATTACKER: u8 = 1;
pub(crate) const SLOT_CANT_EVOLVE_THIS_TURN: u8 = 1 << 3;
/// An instruction knocked out this incarnation independently of its damage counters.
pub(crate) const SLOT_KO_TRIGGER_QUEUED: u8 = 1 << 6;
pub(crate) const SLOT_MOVED_TO_ACTIVE: u8 = 1 << 5;
pub(crate) const SLOT_EFFECT_KO: u8 = 1 << 4;
pub const NONE_U8: u8 = 255;

/// Special condition bitflags on `InPlay16::special_conditions`.
pub const COND_ASLEEP: u8 = 1 << 0;
pub const COND_BURNED: u8 = 1 << 1;
pub const COND_CONFUSED: u8 = 1 << 2;
pub const COND_PARALYZED: u8 = 1 << 3;
pub const COND_POISONED: u8 = 1 << 4;

/// Mutually exclusive rotational Special Conditions (official rulebook pp. 15-16).
pub const COND_ROTATION_MASK: u8 = COND_ASLEEP | COND_CONFUSED | COND_PARALYZED;

/// Valid simultaneous conditions on a single host, including the empty set.
pub const fn valid_condition_mask(mask: u8) -> bool {
    mask & !(COND_ROTATION_MASK | COND_BURNED | COND_POISONED) == 0
        && (mask & COND_ROTATION_MASK).count_ones() <= 1
}

/// Per-seat turn flags in `Header64::flags[seat]`.
pub const STADIUM_ABILITY_USED: u8 = 1 << 6;
pub const PRIZE_REDUCTION_USED: u8 = 1 << 7;
/// Supported per-creature activation (bit 0) and promotion (bit 1) usage markers.
pub const ABILITY_USED_MASK: u8 = 0b11;
pub const SEAT_FLAG_ENERGY_ATTACHED: u8 = 1 << 0;
pub const SEAT_FLAG_SUPPORTER_PLAYED: u8 = 1 << 1;
pub const SEAT_FLAG_RETREATED: u8 = 1 << 2;
pub const SEAT_FLAG_STADIUM_PLAYED: u8 = 1 << 3;
/// True during `seat`'s turn iff at least one of `seat`'s creatures was KO'd
/// during `seat.opponent()`'s immediately preceding turn (NOT own turn or Checkup).
pub const SEAT_FLAG_KO_DURING_OPP_LAST_TURN: u8 = 1 << 4;
/// Scratch flag set ONLY when `seat`'s creature is KO'd during `seat.opponent()`'s turn.
pub const SEAT_FLAG_KO_BY_OPP_THIS_TURN: u8 = 1 << 5;

/// Reveal bitflags on `CardRow8::reveal_mask`.
pub const REVEAL_P0: u8 = 1 << 0;
pub const REVEAL_P1: u8 = 1 << 1;
pub const REVEAL_PUBLIC: u8 = 1 << 2;
/// Temporary opponent-hand reveal cleared when `RevealOppHand { active: false }` runs.
pub const REVEAL_TEMPORARY: u8 = 1 << 3;
/// Public fact: this card is known not to be in its owner's face-down Prizes pile
/// (e.g., it was previously publicly known in deck/hand before a private deck search
/// or shuffle concealed its exact location). Never exposed directly in `PlayerView`,
/// but enforced by `clone_with_permuted_hidden` so opponent resampling cannot swap it
/// into Prizes.
pub const REVEAL_KNOWN_NOT_PRIZE: u8 = 1 << 4;
/// Owner-private fact: this card is known by its owner not to be in their face-down Prizes
/// (e.g., shuffled from hand or top-deck look to bottom of deck). Never exposed to opponent
/// or enforced when resampling from opponent's perspective.
pub const REVEAL_OWNER_KNOWN_NOT_PRIZE: u8 = 1 << 5;
/// A known unordered group spans a deck interval and a prize interval after a blind deal.
pub(crate) const REVEAL_MIXED_GROUP: u8 = 1 << 6;
/// This group position has no named member known to its owner after a blind shuffle.
pub(crate) const REVEAL_OWNER_GROUP_UNKNOWN: u8 = 1 << 7;

pub(crate) fn group_member_known(owner_view: bool, mask: u8, flags: u8) -> bool {
    flags & BOTTOM_GROUP_ID_MASK != 0 && if owner_view {
        mask & REVEAL_OWNER_GROUP_UNKNOWN == 0
    } else {
        flags & (BOTTOM_GROUP_MEMBER_PUBLIC | BOTTOM_GROUP_PUBLIC) != 0
    }
}

/// Bits `0..=4` of `CardRow8::flags` hold a per-deck nonzero bottom-shuffle group ID (`1..=31`,
/// sufficient since a 60-card deck holds at most 30 groups of size >= 2); bit `5` (`0x20`) marks
/// cards belonging to an active shuffled-deck mixed pool across Deck/Hand/TempReveal/Prizes;
/// bit `6` marks an individual card whose membership is known to the opponent; bit `7` marks
/// groups whose entire multiset is known to the opponent.
pub(crate) const BOTTOM_GROUP_ID_MASK: u8 = 0x1F;
pub(crate) const FLAG_SHUFFLED_MIXED_POOL: u8 = 1 << 5;
pub(crate) const BOTTOM_GROUP_MEMBER_PUBLIC: u8 = 1 << 6;
pub(crate) const BOTTOM_GROUP_PUBLIC: u8 = 1 << 7;
/// Temporary marker on `Zone::Hand` / `Zone::TempReveal` during a partial-public
/// `TopDeckPick`/`BottomDeckPick` prompt (`gid == 0`, disjoint from any deck bottom group).
pub(crate) const SPLIT_PARTIAL_PUBLIC: u8 = BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC;
/// Variant of `SPLIT_PARTIAL_PUBLIC` for a publicly known card popped from an unordered bottom group.
pub(crate) const SPLIT_PARTIAL_PUBLIC_GROUP: u8 =
    BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC | 1;
/// Temporary marker on `Zone::Hand` / `Zone::TempReveal` for hidden members of a
/// partial-public `TopDeckPick`/`BottomDeckPick` split (`gid == 0`).
pub(crate) const SPLIT_PARTIAL_HIDDEN: u8 = BOTTOM_GROUP_MEMBER_PUBLIC;
/// Variant of `SPLIT_PARTIAL_HIDDEN` for a hidden card popped from an unordered bottom group.
pub(crate) const SPLIT_PARTIAL_HIDDEN_GROUP: u8 = BOTTOM_GROUP_MEMBER_PUBLIC | 1;

/// Public event kinds stored in `MatchState::events`.
pub const PUB_EVENT_SEARCH_REVEAL: u8 = 1;
pub const PUB_EVENT_MULLIGAN_REVEAL: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Zone {
    Deck = 0,
    Hand = 1,
    Discard = 2,
    Prizes = 3,
    LostZone = 4,
    BoardRoot = 5,
    AttachedEvolution = 6,
    AttachedEnergy = 7,
    AttachedTool = 8,
    Stadium = 9,
    TempReveal = 10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Phase {
    SetupOpening = 0,
    SetupChooseActive = 1,
    SetupChooseBench = 2,
    SetupDealPrizes = 3,
    TurnStartDraw = 4,
    Main = 5,
    AwaitPrompt = 6,
    AwaitChance = 7,
    Checkup = 8,
    Terminal = 9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PromptKind {
    None = 0,
    SetupActive = 1,
    SetupBench = 2,
    MainAction = 3,
    PromoteBenched = 4,
    ChooseOpponentBenchSwitch = 5,
    ChooseOwnBenchSwitch = 6,
    ChooseDeckSearchCard = 7,
    ChooseTopDeckKeep = 8,
    ChooseBenchSnipeTarget = 9,
    ChooseBenchCounterTarget = 10,
    ChooseOpponentEnergyDiscard = 11,
    ChooseOpponentEnergyCard = 12,
    ChooseRetreatEnergy = 13,
    ChooseMulliganDrawCount = 14,
    ChoosePrizeSlot = 15,
    VmChooseSlot = 16,
    VmChooseCardDef = 17,
    VmChooseCount = 18,
    VmConfirmTrigger = 19,
    DiscardExcessBench = 20,
    ChooseEndEffect = 21,
    ChooseTrigger = 22,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChanceKind {
    None = 0,
    SetupShuffleAndDeal = 1,
    CoinFlipAttackBonus = 2,
    CoinFlipConfusedAttack = 3,
    CoinFlipHammer = 4,
    ShuffleDeck = 5,
    CheckupBurnFlip = 6,
    CheckupSleepFlip = 7,
    VmCoinFlip = 8,
    ShuffleHandToBottom = 9,
    VmRandomHandDiscard = 10,
    ShufflePrizesToBottom = 11,
    SetupRedraw = 12,
    DamagePreventCoin = 13,
    KoSurviveCoin = 14,
    TargetHitCoin = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EffectKind {
    None = 0,
    ItemLock = 1,
    AceSpecLock = 2,
    PreventDamageAndEffectsHost,
    CantAttack,
    CantUseAttackSlot,
    CantRetreat,
    TurnDamageBoost,
    ExtraPrizeOnActiveKoIfTera = 8,
    ReduceDamageTakenHost = 9,
    OutgoingDamagePenalty = 10,
    PreventDamageFromBasic = 11,
    PreventDamageFromEvolution = 12,
    NoWeakness = 13,
    IncreaseDamageTaken = 14,
    AttackHistory = 16,
    PreventDamageAndEffectsFromFilter = 15,
}

impl EffectKind {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::ItemLock,
            2 => Self::AceSpecLock,
            3 => Self::PreventDamageAndEffectsHost,
            4 => Self::CantAttack,
            5 => Self::CantUseAttackSlot,
            6 => Self::CantRetreat,
            7 => Self::TurnDamageBoost,
            8 => Self::ExtraPrizeOnActiveKoIfTera,
            9 => Self::ReduceDamageTakenHost,
            10 => Self::OutgoingDamagePenalty,
            11 => Self::PreventDamageFromBasic,
            12 => Self::PreventDamageFromEvolution,
            13 => Self::NoWeakness,
            14 => Self::IncreaseDamageTaken,
            16 => Self::AttackHistory,
            15 => Self::PreventDamageAndEffectsFromFilter,
            _ => Self::None,
        }
    }
}

/// Pile indices inside `MatchState::piles[16]`.
#[inline]
pub const fn deck_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 0,
        Seat::P1 => 5,
    }
}

#[inline]
pub const fn hand_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 1,
        Seat::P1 => 6,
    }
}

#[inline]
pub const fn discard_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 2,
        Seat::P1 => 7,
    }
}

#[inline]
pub const fn prize_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 3,
        Seat::P1 => 8,
    }
}

#[inline]
pub const fn lost_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 4,
        Seat::P1 => 9,
    }
}

#[inline]
pub const fn reveal_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 10,
        Seat::P1 => 11,
    }
}

/// Temporary shuffle buffer pile used by `ShuffleHandToBottomDeck` across the
/// explicit `ChanceKind::ShuffleHandToBottom` macro-shuffle boundary.
#[inline]
pub const fn shuffle_buf_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 12,
        Seat::P1 => 13,
    }
}

/// Board slot indexing: P0 owns `0..9` (`0` = Active, `1..9` = Bench 0..7);
/// P1 owns `9..18` (`9` = Active, `10..18` = Bench 0..7).
#[inline]
pub const fn active_slot(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 0,
        Seat::P1 => 9,
    }
}

#[inline]
pub const fn bench_slot(seat: Seat, bench_idx: usize) -> usize {
    active_slot(seat) + 1 + bench_idx
}

#[inline]
pub const fn seat_slot_range(seat: Seat) -> core::ops::Range<usize> {
    match seat {
        Seat::P0 => 0..9,
        Seat::P1 => 9..18,
    }
}

#[inline]
pub const fn slot_owner(slot: usize) -> Seat {
    if slot < 9 { Seat::P0 } else { Seat::P1 }
}

#[inline]
pub const fn is_active_slot(slot: usize) -> bool {
    slot == 0 || slot == 9
}

#[inline]
pub const fn reveal_bit_for(seat: Seat) -> u8 {
    match seat {
        Seat::P0 => REVEAL_P0,
        Seat::P1 => REVEAL_P1,
    }
}

/// 64-byte header (zero internal padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Header64 {
    pub(crate) run_seed: u64,
    pub(crate) episode_id: u64,
    pub(crate) rng_counter: u64,
    pub(crate) ruleset: u16,
    pub(crate) turn: u16,
    pub(crate) next_incarnation: u16,
    pub(crate) chance_outcomes: u16,
    pub(crate) ko_by_attack: [bool; 2],
    pub(crate) end_turn_after_effect: bool,
    reserved: u8,
    pub(crate) turn_limit: u16,
    pub(crate) active_seat: u8,
    pub(crate) phase: u8,
    pub(crate) chooser: u8,
    pub(crate) outcome: u8,
    pub(crate) flags: [u8; 2],
    pub(crate) bench_limit: [u8; 2],
    pub(crate) mulligan_count: [u8; 2],
    pub(crate) mulligan_draws_pending: u8,
    pub(crate) stadium_card: u8,
    pub(crate) stadium_owner: u8,
    pub(crate) frame_len: u8,
    pub(crate) effect_len: u8,
    pub(crate) event_len: u8,
    pub(crate) prompt_kind: u8,
    pub(crate) chance_kind: u8,
    pub(crate) card_count: u8,
    pub(crate) deck_size_per_seat: u8,
    pub(crate) prizes_per_seat: u8,
    pub(crate) first_seat: u8,
    pub(crate) setup_done_mask: u8,
    pub(crate) pending_promote_mask: u8,
    pub(crate) checkup_stage: u8,
    pub(crate) setup_mulligan_phase: u8,
}

impl Default for Header64 {
    fn default() -> Self {
        Self {
            run_seed: 0,
            episode_id: 0,
            rng_counter: 0,
            ruleset: RulesetVersion::Standard2026_02 as u16,
            turn: 0,
            next_incarnation: 1,
            chance_outcomes: 0,
            ko_by_attack: [false; 2],
            end_turn_after_effect: false,
            reserved: 0,
            turn_limit: 0,
            active_seat: Seat::P0 as u8,
            phase: Phase::SetupOpening as u8,
            chooser: Seat::P0 as u8,
            outcome: 0,
            flags: [0, 0],
            bench_limit: [5, 5],
            mulligan_count: [0, 0],
            mulligan_draws_pending: 0,
            stadium_card: NONE_U8,
            stadium_owner: NONE_U8,
            frame_len: 0,
            effect_len: 0,
            event_len: 0,
            prompt_kind: PromptKind::None as u8,
            chance_kind: ChanceKind::None as u8,
            card_count: 0,
            deck_size_per_seat: 0,
            prizes_per_seat: 0,
            first_seat: Seat::P0 as u8,
            setup_done_mask: 0,
            pending_promote_mask: 0,
            checkup_stage: 0,
            setup_mulligan_phase: 0,
        }
    }
}

/// 8-byte physical card row (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CardRow8 {
    pub(crate) owner: u8,
    pub(crate) zone: u8,
    pub(crate) host: u8,
    pub(crate) prev: u8,
    pub(crate) next: u8,
    pub(crate) reveal_mask: u8,
    pub(crate) flags: u8,
    /// Board zone permitted by the immutable card definition (BoardRoot also permits evolution).
    board_zone: u8,
}

impl Default for CardRow8 {
    fn default() -> Self {
        Self {
            owner: 0,
            zone: Zone::Deck as u8,
            host: NONE_U8,
            prev: NONE_U8,
            next: NONE_U8,
            reveal_mask: 0,
            flags: 0,
            board_zone: NONE_U8,
        }
    }
}

/// 4-byte ordered pile anchor (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Pile4 {
    pub(crate) head: u8,
    pub(crate) tail: u8,
    pub(crate) len: u8,
    pub(crate) flags: u8,
}

impl Default for Pile4 {
    fn default() -> Self {
        Self {
            head: NONE_U8,
            tail: NONE_U8,
            len: 0,
            flags: 0,
        }
    }
}

/// 16-byte in-play board slot (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct InPlay16 {
    pub(crate) incarnation: u16,
    pub(crate) damage: u16,
    pub(crate) turn_entered: u16,
    pub(crate) root_card: u8,
    pub(crate) evo_head: u8,
    pub(crate) attach_head: u8,
    pub(crate) special_conditions: u8,
    pub(crate) ability_used_mask: u8,
    pub(crate) flags: u8,
    pub(crate) owner: u8,
    pub(crate) lethal_prize_reduction: u8,
    pub(crate) lethal_attacker: u16,
}

impl Default for InPlay16 {
    fn default() -> Self {
        Self {
            incarnation: 0,
            damage: 0,
            turn_entered: 0,
            root_card: NONE_U8,
            evo_head: NONE_U8,
            attach_head: NONE_U8,
            special_conditions: 0,
            ability_used_mask: 0,
            flags: 0,
            owner: 0,
            lethal_prize_reduction: 0,
            lethal_attacker: 0,
        }
    }
}

impl InPlay16 {
    #[inline]
    pub const fn is_occupied(&self) -> bool {
        self.incarnation != 0
    }
}

/// 32-byte continuation / VM frame (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Frame32 {
    pub(crate) program_id: u16,
    pub(crate) pc: u16,
    pub(crate) actor_incarnation: u16,
    pub(crate) fuel: u16,
    pub(crate) regs: [u16; 6],
    pub(crate) actor_seat: u8,
    pub(crate) source_card: u8,
    pub(crate) resume_tag: u8,
    pub(crate) stage: u8,
    pub(crate) flags: [u8; 8],
}

impl Frame32 {
    pub(crate) fn is_pending(&self, card: CardId) -> bool {
        let id = usize::from(card.0);
        if id < 96 {
            self.regs[id / 16] & (1 << (id % 16)) != 0
        } else {
            self.flags[(id - 96) / 8] & (1 << (id % 8)) != 0
        }
    }
    pub(crate) fn set_pending(&mut self, card: CardId, pending: bool) {
        let id = usize::from(card.0);
        if id < 96 {
            let mask = 1 << (id % 16);
            if pending {
                self.regs[id / 16] |= mask;
            } else {
                self.regs[id / 16] &= !mask;
            }
        } else {
            let mask = 1 << (id % 8);
            let flags = &mut self.flags[(id - 96) / 8];
            if pending {
                *flags |= mask;
            } else {
                *flags &= !mask;
            }
        }
    }
}

/// 16-byte lasting/delayed effect slot (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Effect16 {
    pub(crate) subject_incarnation: u16,
    pub(crate) expiry_turn: u16,
    pub(crate) param: u16,
    pub(crate) source_card: u8,
    pub(crate) kind: u8,
    pub(crate) subject_seat: u8,
    pub(crate) expiry_phase: u8,
    pub(crate) flags: u8,
    pub(crate) reserved: [u8; 5],
}

/// 8-byte public event log entry (zero padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct Event8 {
    pub(crate) amount: u16,
    pub(crate) flags: u16,
    pub(crate) kind: u8,
    pub(crate) seat: u8,
    pub(crate) slot: u8,
    pub(crate) card: u8,
}

/// Pointer-free match state snapshot (2,816 bytes, 64-byte aligned).
///
/// All internal fields are crate-private so external consumers (RL encoders,
/// belief trackers, search) can only inspect game state through `PlayerView`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(C, align(64))]
pub struct MatchState {
    pub(crate) header: Header64,
    pub(crate) cards: [CardRow8; MAX_CARDS],
    pub(crate) piles: [Pile4; MAX_PILES],
    pub(crate) board: [InPlay16; MAX_BOARD_SLOTS],
    pub(crate) frames: [Frame32; MAX_FRAMES],
    pub(crate) effects: [Effect16; MAX_EFFECTS],
    pub(crate) events: [Event8; MAX_EVENTS],
    pub(crate) scratch: [u8; SCRATCH_BYTES],
    pub(crate) ability_group_used: [u32; 2],
    pub(crate) ko_traits: [u32; 2],
    pub(crate) ko_attack_traits: [u32; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvariantError {
    CardVisitedMultipleTimes(u8),
    CardMissing(u8),
    PileLinkMismatch { pile: usize, card: u8 },
    PileLengthMismatch { pile: usize, expected: u8, actual: u8 },
    BoardSlotCorrupt { slot: usize, detail: &'static str },
    CapacityOutOfBounds(&'static str),
}

impl MatchState {
    pub(crate) fn resolution_limit(&self) -> Option<&'static str> {
        match self.scratch[1] {
            LIMIT_VM_STEPS => Some("total VM steps"),
            LIMIT_TRIGGERS => Some("deferred triggers"),
            LIMIT_EFFECTS => Some("active effects"),
            _ => None,
        }
    }

    /// Explicit snapshot helper so full-state copies stay visible in review.
    #[inline]
    pub fn snapshot(&self) -> Self {
        self.clone()
    }

    pub fn active_seat(&self) -> Seat {
        Seat::from_u8(self.header.active_seat)
    }

    pub fn chooser(&self) -> Seat {
        Seat::from_u8(self.header.chooser)
    }

    pub fn turn(&self) -> u16 {
        self.header.turn
    }

    pub fn phase(&self) -> Phase {
        Phase::from_u8(self.header.phase)
    }

    pub fn outcome(&self) -> Option<MatchOutcome> {
        match self.header.outcome {
            1 => Some(MatchOutcome::Winner(Seat::P0)),
            2 => Some(MatchOutcome::Winner(Seat::P1)),
            3 => Some(MatchOutcome::Draw),
            4 => Some(MatchOutcome::SuddenDeathTiebreak),
            _ => None,
        }
    }

    pub fn mulligan_counts(&self) -> [u8; 2] {
        self.header.mulligan_count
    }

    /// Construct an initial match state with all physical cards placed in each
    /// player's ordered deck pile (`0..deck_size` for P0, `deck_size..2*deck_size` for P1).
    pub fn new_initial(spec: &MatchSpec, run_seed: u64, episode_id: u64, first_seat: Seat) -> Self {
        let mut st = Self {
            header: Header64 {
                run_seed,
                episode_id,
                rng_counter: 0,
                ruleset: spec.format.ruleset as u16,
                turn: 0,
                next_incarnation: 1,
                chance_outcomes: 0,
                ko_by_attack: [false; 2],
                end_turn_after_effect: false,
                reserved: 0,
                turn_limit: spec.format.turn_limit,
                active_seat: first_seat as u8,
                phase: Phase::SetupOpening as u8,
                chooser: first_seat as u8,
                outcome: 0,
                flags: [0, 0],
                bench_limit: [spec.format.bench_limit; 2],
                mulligan_count: [0, 0],
                mulligan_draws_pending: 0,
                stadium_card: NONE_U8,
                stadium_owner: NONE_U8,
                frame_len: 0,
                effect_len: 0,
                event_len: 0,
                prompt_kind: PromptKind::None as u8,
                chance_kind: ChanceKind::SetupShuffleAndDeal as u8,
                card_count: spec.card_count,
                deck_size_per_seat: spec.format.deck_size_per_seat,
                prizes_per_seat: spec.format.prizes_per_seat,
                first_seat: first_seat as u8,
                setup_done_mask: 0,
                pending_promote_mask: 0,
                checkup_stage: 0,
                setup_mulligan_phase: 0,
            },
            cards: [CardRow8::default(); MAX_CARDS],
            piles: [Pile4::default(); MAX_PILES],
            board: [InPlay16::default(); MAX_BOARD_SLOTS],
            frames: [Frame32::default(); MAX_FRAMES],
            effects: [Effect16::default(); MAX_EFFECTS],
            events: [Event8::default(); MAX_EVENTS],
            scratch: [0; SCRATCH_BYTES],
            ability_group_used: [0; 2],
            ko_traits: [0; 2],
            ko_attack_traits: [0; 2],
        };

        for (slot, b) in st.board.iter_mut().enumerate() {
            b.owner = slot_owner(slot) as u8;
        }

        for (id, row) in st.cards[..spec.card_count as usize].iter_mut().enumerate() {
            let def = spec.def_of(CardId(id as u8));
            row.board_zone = match def.supertype {
                Supertype::Creature => Zone::BoardRoot as u8,
                Supertype::Energy => Zone::AttachedEnergy as u8,
                Supertype::Trainer if def.trainer_kind == Some(TrainerKind::Tool) => Zone::AttachedTool as u8,
                Supertype::Trainer => NONE_U8,
            };
        }

        let per_seat = spec.format.deck_size_per_seat as usize;
        for i in 0..per_seat {
            let cid = CardId(i as u8);
            st.cards[i].owner = Seat::P0 as u8;
            st.push_pile_back(deck_pile(Seat::P0), cid, Zone::Deck, 0);
        }
        for i in 0..per_seat {
            let cid = CardId((per_seat + i) as u8);
            st.cards[per_seat + i].owner = Seat::P1 as u8;
            st.push_pile_back(deck_pile(Seat::P1), cid, Zone::Deck, 0);
        }
        st
    }

    // --- Ordered-zone doubly-linked list primitives ---

    /// Monotonic public non-prize exclusion: once Setup finishes (`turn > 0`), any card
    /// that was publicly revealed or already marked `REVEAL_KNOWN_NOT_PRIZE` keeps
    /// `REVEAL_KNOWN_NOT_PRIZE` whenever it enters a concealed non-prize pile (`Deck`,
    /// `Hand`, `TempReveal`), so no subsequent draw, peek, split, or shuffle can lose it.
    #[inline]
    fn effective_pile_reveal_mask(turn: u16, old_mask: u8, zone: Zone, reveal_mask: u8) -> u8 {
        match zone {
            Zone::Deck | Zone::Hand | Zone::TempReveal => {
                let mut m = reveal_mask;
                if turn > 0 {
                    if old_mask & (REVEAL_PUBLIC | REVEAL_KNOWN_NOT_PRIZE) != 0 {
                        m |= REVEAL_KNOWN_NOT_PRIZE;
                    }
                    if old_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE != 0 {
                        m |= REVEAL_OWNER_KNOWN_NOT_PRIZE;
                    }
                }
                m
            }
            Zone::Prizes => {
                reveal_mask & !(REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE)
            }
            _ => reveal_mask,
        }
    }

    pub(crate) fn push_pile_back(
        &mut self,
        pile_idx: usize,
        card: CardId,
        zone: Zone,
        reveal_mask: u8,
    ) {
        let id = card.0;
        let old_tail = self.piles[pile_idx].tail;
        let turn = self.header.turn;
        let row = &mut self.cards[id as usize];
        let old_mask = row.reveal_mask;
        let old_flags = row.flags;
        let mut effective = Self::effective_pile_reveal_mask(turn, old_mask, zone, reveal_mask);
        let keep_mixed = matches!(zone, Zone::Deck | Zone::Hand | Zone::TempReveal)
            && (old_mask & REVEAL_MIXED_GROUP) != 0;
        if keep_mixed {
            effective |= old_mask & (REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
        }
        let keep_shuffled = matches!(zone, Zone::Deck | Zone::Hand | Zone::TempReveal)
            && (old_flags & FLAG_SHUFFLED_MIXED_POOL) != 0;
        row.zone = zone as u8;
        row.host = NONE_U8;
        row.prev = old_tail;
        row.next = NONE_U8;
        row.reveal_mask = effective;
        if zone != Zone::Deck {
            row.flags = if keep_mixed {
                old_flags
            } else if keep_shuffled {
                FLAG_SHUFFLED_MIXED_POOL
            } else {
                0
            };
        } else if keep_shuffled {
            row.flags |= FLAG_SHUFFLED_MIXED_POOL;
        }
        if old_tail != NONE_U8 {
            self.cards[old_tail as usize].next = id;
        } else {
            self.piles[pile_idx].head = id;
        }
        self.piles[pile_idx].tail = id;
        self.piles[pile_idx].len = self.piles[pile_idx]
            .len
            .checked_add(1)
            .expect("pile len overflow");
    }

    pub(crate) fn push_pile_front(
        &mut self,
        pile_idx: usize,
        card: CardId,
        zone: Zone,
        reveal_mask: u8,
    ) {
        let id = card.0;
        let old_head = self.piles[pile_idx].head;
        let turn = self.header.turn;
        let row = &mut self.cards[id as usize];
        let old_mask = row.reveal_mask;
        let old_flags = row.flags;
        let mut effective = Self::effective_pile_reveal_mask(turn, old_mask, zone, reveal_mask);
        let keep_mixed = matches!(zone, Zone::Deck | Zone::Hand | Zone::TempReveal)
            && (old_mask & REVEAL_MIXED_GROUP) != 0;
        if keep_mixed {
            effective |= old_mask & (REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
        }
        let keep_shuffled = matches!(zone, Zone::Deck | Zone::Hand | Zone::TempReveal)
            && (old_flags & FLAG_SHUFFLED_MIXED_POOL) != 0;
        row.zone = zone as u8;
        row.host = NONE_U8;
        row.prev = NONE_U8;
        row.next = old_head;
        row.reveal_mask = effective;
        if zone != Zone::Deck {
            row.flags = if keep_mixed {
                old_flags
            } else if keep_shuffled {
                FLAG_SHUFFLED_MIXED_POOL
            } else {
                0
            };
        } else if keep_shuffled {
            row.flags |= FLAG_SHUFFLED_MIXED_POOL;
        }
        if old_head != NONE_U8 {
            self.cards[old_head as usize].prev = id;
        } else {
            self.piles[pile_idx].tail = id;
        }
        self.piles[pile_idx].head = id;
        self.piles[pile_idx].len = self.piles[pile_idx]
            .len
            .checked_add(1)
            .expect("pile len overflow");
    }

    pub(crate) fn pop_pile_back(&mut self, pile_idx: usize) -> Option<CardId> {
        let tail = self.piles[pile_idx].tail;
        if tail == NONE_U8 {
            return None;
        }
        self.remove_from_pile(pile_idx, CardId(tail));
        Some(CardId(tail))
    }

    pub(crate) fn pop_pile_front(&mut self, pile_idx: usize) -> Option<CardId> {
        let head = self.piles[pile_idx].head;
        if head == NONE_U8 {
            return None;
        }
        self.remove_from_pile(pile_idx, CardId(head));
        Some(CardId(head))
    }

    pub(crate) fn remove_from_pile(&mut self, pile_idx: usize, card: CardId) {
        if self.cards[card.0 as usize].zone == Zone::Discard as u8 {
            self.cards[card.0 as usize].flags = 0;
        }
        let id = card.0;
        let prev = self.cards[id as usize].prev;
        let next = self.cards[id as usize].next;
        if prev != NONE_U8 {
            self.cards[prev as usize].next = next;
        } else {
            debug_assert_eq!(self.piles[pile_idx].head, id);
            self.piles[pile_idx].head = next;
        }
        if next != NONE_U8 {
            self.cards[next as usize].prev = prev;
        } else {
            debug_assert_eq!(self.piles[pile_idx].tail, id);
            self.piles[pile_idx].tail = prev;
        }
        self.cards[id as usize].prev = NONE_U8;
        self.cards[id as usize].next = NONE_U8;
        self.piles[pile_idx].len = self.piles[pile_idx]
            .len
            .checked_sub(1)
            .expect("pile len underflow");
    }

    /// Collect all `CardId`s in a pile in exact head-to-tail order into a fixed stack buffer.
    pub(crate) fn collect_pile(&self, pile_idx: usize, out: &mut [CardId; MAX_CARDS]) -> usize {
        let mut cur = self.piles[pile_idx].head;
        let mut n = 0usize;
        while cur != NONE_U8 {
            out[n] = CardId(cur);
            n += 1;
            cur = self.cards[cur as usize].next;
        }
        debug_assert_eq!(n, self.piles[pile_idx].len as usize);
        n
    }

    /// Allocate a fresh nonzero bottom-group ID (`1..=63`) unused in `deck_pile(seat)`.
    /// Because a deck holds at most 60 cards, at most 30 multi-card groups can coexist.
    pub(crate) fn next_deck_bottom_group_id(&self, seat: Seat) -> u8 {
        let mut used = [false; 64];
        for pile in [deck_pile(seat), prize_pile(seat)] {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                used[(self.cards[cur as usize].flags & BOTTOM_GROUP_ID_MASK) as usize] = true;
                cur = self.cards[cur as usize].next;
            }
        }
        (1u8..=BOTTOM_GROUP_ID_MASK)
            .find(|&id| !used[id as usize])
            .expect("deck has at most 60 cards")
    }

    #[inline]
    pub(crate) fn mixed_deck_shuffled(&self, seat: Seat) -> bool {
        (self.scratch[DECK_MULTISET_KNOWN] & (1u8 << (2 + seat as u8))) != 0
    }

    #[inline]
    pub(crate) fn set_mixed_deck_shuffled(&mut self, seat: Seat, shuffled: bool) {
        let bit = 1u8 << (2 + seat as u8);
        if shuffled {
            self.scratch[DECK_MULTISET_KNOWN] |= bit;
        } else {
            self.scratch[DECK_MULTISET_KNOWN] &= !bit;
        }
    }

    /// A later search, shuffle or private removal can destroy the original intervals.
    fn clear_mixed_groups(&mut self, seat: Seat) {
        self.set_mixed_deck_shuffled(seat, false);
        for pile in [
            deck_pile(seat),
            hand_pile(seat),
            reveal_pile(seat),
            shuffle_buf_pile(seat),
            prize_pile(seat),
        ] {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let row = &mut self.cards[cur as usize];
                row.flags &= !FLAG_SHUFFLED_MIXED_POOL;
                if row.reveal_mask & REVEAL_MIXED_GROUP != 0 {
                    row.flags = 0;
                    row.reveal_mask &= !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                }
                cur = row.next;
            }
        }
    }

    /// Shuffle only the old prizes and replace them with the same number of top cards.
    pub(crate) fn replace_prizes_from_deck(&mut self, seat: Seat) {
        let deck = deck_pile(seat);
        let prizes = prize_pile(seat);
        let mut old_deck = [CardId(0); MAX_CARDS];
        let mut old_prizes = [CardId(0); MAX_CARDS];
        let deck_len = self.collect_pile(deck, &mut old_deck);
        let count = self.collect_pile(prizes, &mut old_prizes);
        if count == 0 {
            self.clear_mixed_groups(seat);
            return;
        }
        let old_deck = &old_deck[..deck_len];
        let old_prizes = &old_prizes[..count];
        let cut = deck_len.min(count);
        let will_split_new_group = cut > 0 && cut < deck_len && {
            let gid = self.cards[old_deck[cut - 1].0 as usize].flags & BOTTOM_GROUP_ID_MASK;
            gid != 0
                && (self.cards[old_deck[cut - 1].0 as usize].reveal_mask & REVEAL_MIXED_GROUP) == 0
                && (self.cards[old_deck[cut].0 as usize].flags & BOTTOM_GROUP_ID_MASK) == gid
        };
        // Preserve a full public mixed group whose prize member(s) move into the bottom of deck
        // when no new cut-boundary mixed group replaces it, or when a previously dealt g_bot mixed
        // member sits safely below the drawn top-of-deck slice on a subsequent consecutive redeal.
        let mut was_old_full_mixed = [false; MAX_CARDS];
        let mut preserve_old_mixed = false;
        let mut preserve_gbot_mixed = false;
        if deck_len >= count && !will_split_new_group {
            let any_gbot_mixed_drawn = old_deck[..count].iter().any(|c| {
                let r = self.cards[c.0 as usize];
                (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                    && (r.flags & FLAG_SHUFFLED_MIXED_POOL) == 0
                    && (r.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
            });
            let any_gbot_mixed_retained = old_deck[count..].iter().any(|c| {
                let r = self.cards[c.0 as usize];
                (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                    && (r.flags & FLAG_SHUFFLED_MIXED_POOL) == 0
                    && (r.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
            });
            let any_shuf_full_mixed = old_prizes.iter().chain(old_deck.iter()).any(|c| {
                let r = self.cards[c.0 as usize];
                (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                    && (r.flags & BOTTOM_GROUP_PUBLIC) != 0
                    && (r.flags & FLAG_SHUFFLED_MIXED_POOL) != 0
            });
            if any_gbot_mixed_retained && !any_gbot_mixed_drawn && any_shuf_full_mixed {
                preserve_gbot_mixed = true;
            } else {
                let any_prize_full_mixed = old_prizes.iter().any(|c| {
                    let r = self.cards[c.0 as usize];
                    (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                        && (r.flags & BOTTOM_GROUP_PUBLIC) != 0
                });
                let any_deck_full_mixed = old_deck.iter().any(|c| {
                    let r = self.cards[c.0 as usize];
                    (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                        && (r.flags & BOTTOM_GROUP_PUBLIC) != 0
                });
                if any_prize_full_mixed && any_deck_full_mixed {
                    preserve_old_mixed = true;
                    for c in old_prizes {
                        let r = self.cards[c.0 as usize];
                        if (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                            && (r.flags & BOTTOM_GROUP_PUBLIC) != 0
                        {
                            was_old_full_mixed[c.0 as usize] = true;
                        }
                    }
                }
            }
        }
        if !preserve_old_mixed && !preserve_gbot_mixed {
            self.clear_mixed_groups(seat);
        }
        let known = REVEAL_PUBLIC | reveal_bit_for(seat);
        let opp_known = REVEAL_PUBLIC | reveal_bit_for(seat.opponent());
        let known_multiset = self.deck_multiset_known(seat);
        let old_prizes_known = known_multiset || deck_len == 0 || old_prizes.iter().all(|c| {
            let row = self.cards[c.0 as usize];
            row.reveal_mask & known != 0 || group_member_known(true, row.reveal_mask, row.flags)
        });

        // The order within a shuffled group is unknown. When the new prize boundary
        // cuts through it, the actual residual members must never appear as a known list.
        let mut split_group = 0;
        if cut > 0 && cut < deck_len {
            let gid = self.cards[old_deck[cut-1].0 as usize].flags & BOTTOM_GROUP_ID_MASK;
            if gid != 0
                && (self.cards[old_deck[cut - 1].0 as usize].reveal_mask & REVEAL_MIXED_GROUP) == 0
                && self.cards[old_deck[cut].0 as usize].flags & BOTTOM_GROUP_ID_MASK == gid
            {
                split_group = gid;
            }
        }
        if split_group != 0 {
            for card in old_deck {
                let row = &mut self.cards[card.0 as usize];
                if row.flags & BOTTOM_GROUP_ID_MASK == split_group {
                    row.reveal_mask |= REVEAL_MIXED_GROUP;

                }
            }
        }
        let known_new_prizes = (deck_len == count && known_multiset)
            || (deck_len >= count && old_deck[..count].iter().all(|card| {
                let row = self.cards[card.0 as usize];
                row.reveal_mask & known != 0 || (group_member_known(true, row.reveal_mask, row.flags)
                    && row.reveal_mask & REVEAL_MIXED_GROUP == 0)
            }));

        // A historical "not prized" fact may have described an unknown card in either
        // hand or deck. Clearing it only on actual deck members would condition a
        // later opponent resample on the secret locations from before the deal.
        // Retained non-pool bottom groups below `old_deck[..count]` are publicly known
        // never to enter the new prizes, so preserve their non-prize markers.
        let mut retained_gbot = [false; MAX_CARDS];
        if deck_len >= count {
            for c in &old_deck[count..] {
                let row = self.cards[c.0 as usize];
                if (row.flags & BOTTOM_GROUP_ID_MASK) != 0
                    && (row.flags & FLAG_SHUFFLED_MIXED_POOL) == 0
                {
                    retained_gbot[c.0 as usize] = true;
                }
            }
        }
        for (i, row) in self.cards[..self.header.card_count as usize]
            .iter_mut()
            .enumerate()
        {
            if row.owner == seat as u8
                && (row.zone == Zone::Hand as u8 || row.zone == Zone::Deck as u8)
                && !retained_gbot[i]
            {
                row.reveal_mask &= !(REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
            }
        }
        // Only complete shuffled groups have known membership in their new pile.
        let all_retained = deck_len >= count;
        let mut visibility = [0u8; MAX_CARDS];
        let mut old_mixed_flags = [0u8; MAX_CARDS];
        let mut old_mixed_mask = [0u8; MAX_CARDS];
        let mut opponent_count = 0;
        for c in old_prizes {
            let row = self.cards[c.0 as usize];
            old_mixed_flags[c.0 as usize] = row.flags;
            old_mixed_mask[c.0 as usize] = row.reveal_mask;
            let mut exact = row.reveal_mask & (REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            let skip_group_promote = was_old_full_mixed[c.0 as usize]
                || (preserve_gbot_mixed && (row.flags & FLAG_SHUFFLED_MIXED_POOL) != 0);
            if old_prizes_known
                || (!skip_group_promote
                    && group_member_known(true, row.reveal_mask, row.flags))
            {
                exact |= reveal_bit_for(seat);
            }
            if !skip_group_promote
                && group_member_known(false, row.reveal_mask, row.flags)
            {
                exact |= reveal_bit_for(seat.opponent());
            }
            opponent_count += usize::from(exact & opp_known != 0);
            visibility[c.0 as usize] = exact;
        }
        let group = if count > 1
            && (old_prizes.iter().any(|c| visibility[c.0 as usize] != 0) || preserve_old_mixed)
        {
            self.next_deck_bottom_group_id(seat)
        } else { 0 };
        self.shuffle_pile(prizes, Zone::Prizes, RngDomain::DeckShuffle);
        while let Some(card) = self.pop_pile_front(prizes) {
            let knowledge = visibility[card.0 as usize];
            let was_mixed = was_old_full_mixed[card.0 as usize];
            let old_f = old_mixed_flags[card.0 as usize];
            if preserve_gbot_mixed && (old_f & FLAG_SHUFFLED_MIXED_POOL) != 0 && knowledge == 0 {
                let m = if (old_mixed_mask[card.0 as usize] & REVEAL_MIXED_GROUP) != 0 {
                    REVEAL_MIXED_GROUP
                } else {
                    0
                };
                self.push_pile_back(deck, card, Zone::Deck, m);
                self.cards[card.0 as usize].flags = old_f;
                continue;
            }
            let mut mask = if was_mixed {
                REVEAL_MIXED_GROUP
            } else if count == 1 {
                knowledge
            } else if all_retained {
                if knowledge & known != 0 && knowledge & opp_known != 0 { REVEAL_KNOWN_NOT_PRIZE }
                else if knowledge & known != 0 { REVEAL_OWNER_KNOWN_NOT_PRIZE } else { 0 }
            } else if deck_len > 0 && group != 0 { REVEAL_MIXED_GROUP } else { 0 };
            if group != 0 && knowledge & known == 0 && !was_mixed {
                mask |= REVEAL_OWNER_GROUP_UNKNOWN;
            }
            self.push_pile_back(deck, card, Zone::Deck, mask);
            self.cards[card.0 as usize].flags = if was_mixed {
                if group != 0 { group } else { old_mixed_flags[card.0 as usize] }
            } else if group == 0 { 0 }
                else if opponent_count == count { group | BOTTOM_GROUP_PUBLIC }
                else if knowledge & opp_known != 0 { group | BOTTOM_GROUP_MEMBER_PUBLIC }
                else { group };
        }
        // Preserve exact top positions and complete known unordered groups, never a
        // position merely because its definition was part of a searched deck multiset.
        let formerly_known_deck_group = if known_multiset && deck_len <= count && !old_deck.is_empty()
            && old_deck.iter().all(|c| {
                let row = self.cards[c.0 as usize];
                row.reveal_mask & known == 0 && row.flags == 0
            }) {
            self.next_deck_bottom_group_id(seat)
        } else { 0 };
        for i in 0..count {
            let card = self.pop_pile_front(deck).expect("old prizes were appended");
            let row = self.cards[card.0 as usize];
            self.push_pile_back(prizes, card, Zone::Prizes, row.reveal_mask);
            self.cards[card.0 as usize].flags = if i < deck_len && row.flags == 0 {
                formerly_known_deck_group
            } else {
                row.flags
            };
        }
        self.scratch[DECK_MULTISET_KNOWN] &= !(1 << seat as u8);
        if known_new_prizes || deck_len == 0 {
            self.mark_deck_multiset_known(seat);
        }
    }

    /// Shuffle a pile in-place using the deterministic counter-based RNG.
    pub(crate) fn shuffle_pile(&mut self, pile_idx: usize, zone: Zone, domain: RngDomain) {
        let head = self.piles[pile_idx].head;
        let mut preserve_mixed_gid: Option<u8> = None;
        let mut preserve_gbot_mixed_on_shuffle = false;
        if zone == Zone::Deck && head != NONE_U8 {
            let seat = if pile_idx == deck_pile(Seat::P0) { Seat::P0 } else { Seat::P1 };
            let mut any_mixed_in_gbot = false;
            let mut dcur = head;
            while dcur != NONE_U8 {
                let drow = self.cards[dcur as usize];
                if (drow.reveal_mask & REVEAL_MIXED_GROUP) != 0
                    && (drow.flags & FLAG_SHUFFLED_MIXED_POOL) == 0
                    && (drow.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                {
                    any_mixed_in_gbot = true;
                    break;
                }
                dcur = drow.next;
            }
            if any_mixed_in_gbot {
                for p in [
                    deck_pile(seat),
                    hand_pile(seat),
                    reveal_pile(seat),
                    shuffle_buf_pile(seat),
                    prize_pile(seat),
                ] {
                    let mut cur = self.piles[p].head;
                    while cur != NONE_U8 {
                        let r = self.cards[cur as usize];
                        if (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                            && (r.flags & BOTTOM_GROUP_PUBLIC) != 0
                            && (r.flags & FLAG_SHUFFLED_MIXED_POOL) != 0
                        {
                            preserve_gbot_mixed_on_shuffle = true;
                            break;
                        }
                        cur = r.next;
                    }
                    if preserve_gbot_mixed_on_shuffle {
                        break;
                    }
                }
            } else {
                let mut pcur = self.piles[prize_pile(seat)].head;
                while pcur != NONE_U8 {
                    let prow = self.cards[pcur as usize];
                    if prow.reveal_mask & REVEAL_MIXED_GROUP != 0 {
                        preserve_mixed_gid = Some(prow.flags & BOTTOM_GROUP_ID_MASK);
                        break;
                    }
                    pcur = prow.next;
                }
            }
            if preserve_mixed_gid.is_none() && !preserve_gbot_mixed_on_shuffle {
                self.clear_mixed_groups(seat);
            }
        }
        let len = self.piles[pile_idx].len as usize;
        if len <= 1 {
            if let Some(cid) = self.pop_pile_front(pile_idx) {
                let (keep_mask, keep_flags) = if zone == Zone::Deck {
                    let row = &mut self.cards[cid.0 as usize];
                    let old_flags = row.flags;
                    let old_mask = row.reveal_mask;
                    let owner = Seat::from_u8(row.owner);
                    if (preserve_gbot_mixed_on_shuffle && (old_mask & REVEAL_MIXED_GROUP) != 0)
                        || (preserve_mixed_gid.is_some_and(|mgid| {
                            (old_mask & REVEAL_MIXED_GROUP) != 0
                                && (old_flags & BOTTOM_GROUP_ID_MASK) == mgid
                        }))
                    {
                        (old_mask, old_flags)
                    } else {
                        let shuf_bit = if preserve_mixed_gid.is_some()
                            || preserve_gbot_mixed_on_shuffle
                        {
                            old_flags & FLAG_SHUFFLED_MIXED_POOL
                        } else {
                            0
                        };
                        row.flags = 0;
                        // Shuffling a 1-card deck has a unique ordering; preserve exact visibility
                        // and promote surviving bottom-group knowledge to exact visibility.
                        let mut m = old_mask
                            & (REVEAL_PUBLIC
                                | REVEAL_P0
                                | REVEAL_P1
                                | REVEAL_KNOWN_NOT_PRIZE
                                | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                        if group_member_known(true, old_mask, old_flags) {
                            m |= reveal_bit_for(owner);
                        }
                        if (old_flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 {
                            m |= if m & reveal_bit_for(owner) != 0 { REVEAL_PUBLIC } else { reveal_bit_for(owner.opponent()) };
                        }
                        (m, shuf_bit)
                    }
                } else {
                    (0, 0)
                };
                self.push_pile_back(pile_idx, cid, zone, keep_mask);
                if zone == Zone::Deck {
                    self.cards[cid.0 as usize].flags = keep_flags;
                }
            }
            return;
        }
        let mut buf = [CardId(0); MAX_CARDS];
        let mut saved = [(0u8, 0u8); MAX_CARDS];
        let mut n = 0usize;
        while let Some(cid) = self.pop_pile_front(pile_idx) {
            if zone == Zone::Deck {
                let row = &mut self.cards[cid.0 as usize];
                saved[cid.0 as usize] = (row.reveal_mask, row.flags);
                row.flags = 0;
                row.reveal_mask &= !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
            }
            buf[n] = cid;
            n += 1;
        }
        deterministic_shuffle(
            &mut buf[..n],
            self.header.run_seed,
            self.header.episode_id,
            domain,
            &mut self.header.rng_counter,
        );
        if preserve_gbot_mixed_on_shuffle {
            let seat = if pile_idx == deck_pile(Seat::P0) { Seat::P0 } else { Seat::P1 };
            let opp_bit = reveal_bit_for(seat.opponent());
            for &cid in &buf[..n] {
                let (old_mask, old_flags) = saved[cid.0 as usize];
                if (old_mask & REVEAL_MIXED_GROUP) != 0 {
                    let keep_m = old_mask & (REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                    self.push_pile_back(pile_idx, cid, zone, keep_m);
                    self.cards[cid.0 as usize].flags = old_flags;
                } else {
                    let was_pub = (old_mask & (REVEAL_PUBLIC | opp_bit)) != 0
                        || (old_flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0;
                    let mut np = old_mask & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                    if was_pub && self.header.turn > 0 {
                        np |= REVEAL_KNOWN_NOT_PRIZE;
                    }
                    self.push_pile_back(pile_idx, cid, zone, np);
                    self.cards[cid.0 as usize].flags = old_flags & FLAG_SHUFFLED_MIXED_POOL;
                }
            }
        } else if let Some(mgid) = preserve_mixed_gid {
            let seat = if pile_idx == deck_pile(Seat::P0) { Seat::P0 } else { Seat::P1 };
            self.set_mixed_deck_shuffled(seat, true);
            let opp_bit = reveal_bit_for(seat.opponent());
            for &cid in &buf[..n] {
                let (old_mask, old_flags) = saved[cid.0 as usize];
                if (old_mask & REVEAL_MIXED_GROUP) != 0
                    && (old_flags & BOTTOM_GROUP_ID_MASK) == mgid
                {
                    let keep_m = old_mask & (REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                    self.push_pile_back(pile_idx, cid, zone, keep_m);
                    self.cards[cid.0 as usize].flags = old_flags | FLAG_SHUFFLED_MIXED_POOL;
                } else {
                    let was_pub = (old_mask & (REVEAL_PUBLIC | opp_bit)) != 0
                        || (old_flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0;
                    let mut np = old_mask & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                    if was_pub && self.header.turn > 0 {
                        np |= REVEAL_KNOWN_NOT_PRIZE;
                    }
                    self.push_pile_back(pile_idx, cid, zone, np);
                    self.cards[cid.0 as usize].flags = FLAG_SHUFFLED_MIXED_POOL;
                }
            }
        } else {
            for &cid in &buf[..n] {
                self.push_pile_back(pile_idx, cid, zone, 0);
            }
        }
    }

    /// When `deck_owner` privately removes a card from their deck, opponent no longer
    /// knows the top positions of previously publicly stacked deck cards, but still
    /// knows those cards are not in `deck_owner`'s face-down Prizes.
    pub(crate) fn conceal_opp_deck_positions_preserving_non_prize(&mut self, deck_owner: Seat) {
        let opp_bit = reveal_bit_for(deck_owner.opponent());
        let mut has_full_mixed_in_deck = false;
        let mut cur = self.piles[deck_pile(deck_owner)].head;
        while cur != NONE_U8 {
            let r = self.cards[cur as usize];
            if (r.reveal_mask & REVEAL_MIXED_GROUP) != 0 && (r.flags & BOTTOM_GROUP_PUBLIC) != 0 {
                has_full_mixed_in_deck = true;
                break;
            }
            cur = r.next;
        }
        if has_full_mixed_in_deck {
            self.set_mixed_deck_shuffled(deck_owner, true);
        } else {
            for pile in [deck_pile(deck_owner), prize_pile(deck_owner)] {
                let mut cur = self.piles[pile].head;
                while cur != NONE_U8 {
                    let row = &mut self.cards[cur as usize];
                    if row.reveal_mask & REVEAL_MIXED_GROUP != 0 {
                        row.flags &= !BOTTOM_GROUP_MEMBER_PUBLIC;
                    }
                    cur = row.next;
                }
            }
        }
        let mut cur = self.piles[deck_pile(deck_owner)].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            if (row.reveal_mask & REVEAL_MIXED_GROUP) != 0 {
                if has_full_mixed_in_deck {
                    row.flags |= FLAG_SHUFFLED_MIXED_POOL;
                }
                cur = row.next;
                continue;
            }
            if has_full_mixed_in_deck {
                row.flags |= FLAG_SHUFFLED_MIXED_POOL;
            }
            if row.reveal_mask & (REVEAL_PUBLIC | opp_bit) != 0 {
                let was_public = (row.reveal_mask & REVEAL_PUBLIC) != 0;
                row.reveal_mask &= !(REVEAL_PUBLIC | opp_bit);
                if was_public && self.header.turn > 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            if (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 {
                row.flags &= !(BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC);
                if self.header.turn > 0 && row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN == 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            cur = row.next;
        }
    }

    /// Consume one matching `REVEAL_KNOWN_NOT_PRIZE` mark from any concealed duplicate of
    /// `target_def` across `seat`'s hidden piles (`hand_pile` and `deck_pile`) when an
    /// unstarred concealed copy departs into a public zone.
    fn consume_starred_duplicate_across_hidden(&mut self, spec: &MatchSpec, seat: Seat, target_def: CardDefId) {
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        for pile in [hand_pile(seat), deck_pile(seat)] {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let row = &mut self.cards[cur as usize];
                if (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                    && (row.reveal_mask & pub_bits) == 0
                    && (row.reveal_mask & REVEAL_KNOWN_NOT_PRIZE) != 0
                    && spec.def_id_of(CardId(cur)) == target_def
                {
                    row.reveal_mask &= !REVEAL_KNOWN_NOT_PRIZE;
                    return;
                }
                cur = row.next;
            }
        }
    }

    /// Consume one matching `BOTTOM_GROUP_MEMBER_PUBLIC` or `REVEAL_KNOWN_NOT_PRIZE` mark
    /// when a non-marked duplicate leaves `deck_pile(seat)` into a public zone via a deck
    /// search (non-positional), so physical copy order never leaks into prize support.
    pub(crate) fn on_public_deck_pop(&mut self, spec: &MatchSpec, seat: Seat, cid: CardId) {
        self.on_public_deck_pop_inner(spec, seat, cid, false);
    }

    /// Positional public pop from `deck_pile(seat)` (e.g. `DiscardTopDeck`): before a deck
    /// shuffle, the popped position is exact and must not transfer mixed-group membership
    /// to an ungrouped duplicate elsewhere in deck.
    pub(crate) fn on_public_deck_pop_positional(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        cid: CardId,
    ) {
        self.on_public_deck_pop_inner(spec, seat, cid, true);
    }

    fn transfer_mixed_to_duplicate(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        cid: CardId,
        piles: &[usize],
    ) -> Option<bool> {
        let target_def = spec.def_id_of(cid);
        let flags = self.cards[cid.0 as usize].flags;
        let popped_mask = self.cards[cid.0 as usize].reveal_mask;
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        let mut dup: Option<u8> = None;
        'search: for &pile in piles {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                if cur != cid.0 {
                    let row = self.cards[cur as usize];
                    if (row.flags & BOTTOM_GROUP_ID_MASK) == 0
                        && (row.reveal_mask & (pub_bits | REVEAL_MIXED_GROUP)) == 0
                        && spec.def_id_of(CardId(cur)) == target_def
                    {
                        dup.get_or_insert(cur);
                        if (row.reveal_mask & REVEAL_KNOWN_NOT_PRIZE) != 0 {
                            dup = Some(cur);
                            break 'search;
                        }
                    }
                }
                cur = self.cards[cur as usize].next;
            }
            if dup.is_some() {
                break;
            }
        }
        let d_idx = dup?;
        let d_had_star = (self.cards[d_idx as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE) != 0;
        let d_shuf = self.cards[d_idx as usize].flags & FLAG_SHUFFLED_MIXED_POOL;
        self.cards[d_idx as usize].flags = (flags & !FLAG_SHUFFLED_MIXED_POOL) | d_shuf;
        self.cards[d_idx as usize].reveal_mask = (self.cards[d_idx as usize].reveal_mask
            & !(REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_GROUP_UNKNOWN))
            | (popped_mask & (REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN));
        self.cards[cid.0 as usize].reveal_mask &=
            !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
        self.cards[cid.0 as usize].flags = 0;
        Some(d_had_star)
    }

    fn on_public_deck_pop_inner(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        cid: CardId,
        positional: bool,
    ) {
        let flags = self.cards[cid.0 as usize].flags;
        let popped_mask = self.cards[cid.0 as usize].reveal_mask;
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        let popped_np = popped_mask & REVEAL_KNOWN_NOT_PRIZE;
        let target_def = spec.def_id_of(cid);
        let public_flags = BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC;
        let mut consumed_member = false;
        if gid != 0 {
            let mixed = popped_mask & REVEAL_MIXED_GROUP != 0;
            if mixed && (!positional || self.mixed_deck_shuffled(seat)) {
                let shuffled = self.mixed_deck_shuffled(seat);
                let search_piles: &[usize] = if shuffled {
                    &[deck_pile(seat), hand_pile(seat), reveal_pile(seat)]
                } else {
                    &[deck_pile(seat)]
                };
                if let Some(d_had_star) =
                    self.transfer_mixed_to_duplicate(spec, seat, cid, search_piles)
                {
                    if !d_had_star && popped_np == 0 {
                        self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
                    }
                    return;
                }
            }
            if (popped_mask & REVEAL_OWNER_GROUP_UNKNOWN) != 0 {
                'owner_piles: for pile in [deck_pile(seat), prize_pile(seat)] {
                    if !mixed && pile == prize_pile(seat) {
                        break;
                    }
                    let mut cur = self.piles[pile].head;
                    while cur != NONE_U8 {
                        let row = &mut self.cards[cur as usize];
                        if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                            && (row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN) == 0
                            && spec.def_id_of(CardId(cur)) == target_def
                        {
                            row.reveal_mask |= REVEAL_OWNER_GROUP_UNKNOWN;
                            break 'owner_piles;
                        }
                        cur = row.next;
                    }
                }
            }
            if (flags & public_flags) == 0 {
                'piles: for pile in [deck_pile(seat), prize_pile(seat)] {
                    if !mixed && pile == prize_pile(seat) {
                        break;
                    }
                    let mut cur = self.piles[pile].head;
                    while cur != NONE_U8 {
                        let row = &mut self.cards[cur as usize];
                        if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                            && (row.flags & BOTTOM_GROUP_MEMBER_PUBLIC) != 0
                            && spec.def_id_of(CardId(cur)) == target_def
                        {
                            row.flags &= !BOTTOM_GROUP_MEMBER_PUBLIC;
                            if !mixed {
                                row.reveal_mask =
                                    (row.reveal_mask & !REVEAL_KNOWN_NOT_PRIZE) | popped_np;
                            }
                            consumed_member = true;
                            break 'piles;
                        }
                        cur = row.next;
                    }
                }
            }
            if mixed {
                self.finish_mixed_pop(Some(spec), seat, cid, gid, true);
            }
            if consumed_member {
                return;
            }
        }
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        if (flags & public_flags) == 0
            && (popped_mask & pub_bits) == 0
            && popped_np == 0
        {
            self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
        }
    }

    /// The owner sees a drawn card. A public pop also tells the opponent which
    /// member to subtract. A private pop cannot identify any remaining named
    /// member to the opponent without disclosing the card that left.
    fn finish_mixed_pop(
        &mut self,
        spec: Option<&MatchSpec>,
        seat: Seat,
        popped: CardId,
        gid: u8,
        public: bool,
    ) {
        let popped_owner_unknown =
            (self.cards[popped.0 as usize].reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN) != 0;
        if !public && popped_owner_unknown {
            let target_def = spec.map(|s| s.def_id_of(popped));
            'xfer: for pile in [deck_pile(seat), prize_pile(seat)] {
                let mut cur = self.piles[pile].head;
                while cur != NONE_U8 {
                    let row = &mut self.cards[cur as usize];
                    if cur != popped.0
                        && (row.reveal_mask & REVEAL_MIXED_GROUP) != 0
                        && (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                        && (row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN) == 0
                        && target_def.is_none_or(|d| spec.unwrap().def_id_of(CardId(cur)) == d)
                    {
                        row.reveal_mask |= REVEAL_OWNER_GROUP_UNKNOWN;
                        if target_def.is_some() {
                            break 'xfer;
                        }
                    }
                    cur = row.next;
                }
            }
        }
        let mut spans = [0; 2];
        for (i, piles) in [
            &[deck_pile(seat), hand_pile(seat), reveal_pile(seat)][..],
            &[prize_pile(seat)][..],
        ]
        .into_iter()
        .enumerate()
        {
            for &pile in piles {
                let mut cur = self.piles[pile].head;
                while cur != NONE_U8 {
                    let row = &mut self.cards[cur as usize];
                    if cur != popped.0
                        && row.reveal_mask & REVEAL_MIXED_GROUP != 0
                        && row.flags & BOTTOM_GROUP_ID_MASK == gid
                    {
                        spans[i] += 1;
                        if !public {
                            row.flags &= !(BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC);
                        }
                    }
                    cur = row.next;
                }
            }
        }
        self.cards[popped.0 as usize].reveal_mask &=
            !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
        self.cards[popped.0 as usize].flags = 0;
        if spans.contains(&0) {
            self.set_mixed_deck_shuffled(seat, false);
            for row in &mut self.cards[..self.header.card_count as usize] {
                if row.owner == seat as u8 {
                    row.flags &= !FLAG_SHUFFLED_MIXED_POOL;
                    if row.flags & BOTTOM_GROUP_ID_MASK == gid {
                        row.reveal_mask &= !REVEAL_MIXED_GROUP;
                    }
                }
            }
        }
    }

    /// Consume one matching opponent-visible or `REVEAL_KNOWN_NOT_PRIZE` mark from another
    /// copy of the same `def_id` when an unrevealed duplicate leaves hand into a public zone,
    /// so physical hand order never leaks into `opp_revealed_hand` or prize support.
    pub(crate) fn on_public_hand_pop(&mut self, spec: &MatchSpec, seat: Seat, cid: CardId) {
        let popped_mask = self.cards[cid.0 as usize].reveal_mask;
        let popped_flags = self.cards[cid.0 as usize].flags;
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        let popped_np = popped_mask & REVEAL_KNOWN_NOT_PRIZE;
        let target_def = spec.def_id_of(cid);
        if (popped_mask & REVEAL_MIXED_GROUP) != 0 {
            let gid = popped_flags & BOTTOM_GROUP_ID_MASK;
            if let Some(d_had_star) = self.transfer_mixed_to_duplicate(
                spec,
                seat,
                cid,
                &[deck_pile(seat), hand_pile(seat), reveal_pile(seat)],
            ) {
                if !d_had_star && popped_np == 0 {
                    self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
                }
                return;
            }
            self.finish_mixed_pop(Some(spec), seat, cid, gid, true);
            return;
        }
        if (popped_mask & pub_bits) == 0 {
            let mut cur = self.piles[hand_pile(seat)].head;
            while cur != NONE_U8 {
                let row = &mut self.cards[cur as usize];
                if (row.reveal_mask & pub_bits) != 0
                    && spec.def_id_of(CardId(cur)) == target_def
                {
                    row.reveal_mask &= !pub_bits;
                    row.reveal_mask = (row.reveal_mask & !REVEAL_KNOWN_NOT_PRIZE) | popped_np;
                    return;
                }
                cur = row.next;
            }
            if popped_np == 0 {
                self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
            }
        }
    }

    /// Return `REVEAL_PUBLIC` iff `cid` (just popped from `deck_pile(seat)`) was
    /// deterministically known to the opponent at its exact deck position.
    pub(crate) fn deterministic_deck_pop_public(&self, seat: Seat, cid: CardId) -> u8 {
        let row = self.cards[cid.0 as usize];
        let gid = row.flags & BOTTOM_GROUP_ID_MASK;
        if gid == 0 {
            return row.reveal_mask & REVEAL_PUBLIC;
        }
        if (row.flags & BOTTOM_GROUP_PUBLIC) != 0 {
            let mixed = (row.reveal_mask & REVEAL_MIXED_GROUP) != 0;
            for pile in [deck_pile(seat), prize_pile(seat)] {
                if !mixed && pile == prize_pile(seat) {
                    break;
                }
                let mut cur = self.piles[pile].head;
                while cur != NONE_U8 {
                    if (self.cards[cur as usize].flags & BOTTOM_GROUP_ID_MASK) == gid {
                        return 0;
                    }
                    cur = self.cards[cur as usize].next;
                }
            }
            return REVEAL_PUBLIC;
        }
        0
    }

    /// Strip opponent-visible bottom-group tags for any group touched by a private deck pop,
    /// preserving `REVEAL_KNOWN_NOT_PRIZE` so private draws never reveal which member left deck.
    pub(crate) fn on_private_deck_pop_with_spec(
        &mut self,
        spec: Option<&MatchSpec>,
        seat: Seat,
        cid: CardId,
    ) {
        self.on_private_group_pop_with_spec(spec, deck_pile(seat), cid);
    }

    #[cfg(test)]
    pub(crate) fn on_private_group_pop(&mut self, pile: usize, cid: CardId) {
        self.on_private_group_pop_with_spec(None, pile, cid);
    }

    pub(crate) fn on_private_group_pop_with_spec(
        &mut self,
        spec: Option<&MatchSpec>,
        pile: usize,
        cid: CardId,
    ) {
        if self.cards[cid.0 as usize].reveal_mask & REVEAL_MIXED_GROUP != 0 {
            let seat = if pile == deck_pile(Seat::P0) || pile == prize_pile(Seat::P0) { Seat::P0 } else { Seat::P1 };
            if pile == deck_pile(seat) && self.mixed_deck_shuffled(seat) {
                // On a shuffled deck, a private draw/look must not leak whether the popped
                // physical copy was the mixed-group card or an ordinary deck card: transfer
                // to any ungrouped duplicate in deck, or preserve the mixed tag in hand/reveal.
                if let Some(s) = spec
                    && self
                        .transfer_mixed_to_duplicate(s, seat, cid, &[deck_pile(seat)])
                        .is_some()
                {
                    return;
                }
                return;
            }
            let gid = self.cards[cid.0 as usize].flags & BOTTOM_GROUP_ID_MASK;
            self.finish_mixed_pop(spec, seat, cid, gid, false);
            return;
        }
        let flags = self.cards[cid.0 as usize].flags;
        let owner_member = group_member_known(true, self.cards[cid.0 as usize].reveal_mask, flags);
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        if gid == 0 {
            return;
        }
        self.cards[cid.0 as usize].reveal_mask &= !REVEAL_OWNER_GROUP_UNKNOWN;
        if pile != prize_pile(Seat::P0) && pile != prize_pile(Seat::P1)
            && owner_member && (flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 && self.header.turn > 0
        {
            self.cards[cid.0 as usize].reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
        }
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                && (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0
            {
                row.flags &= !(BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC);
                if self.header.turn > 0 && row.zone != Zone::Prizes as u8
                    && row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN == 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            cur = row.next;
        }
    }

    /// Push a public event into the bounded public event ring (`events[32]`).
    pub(crate) fn record_public_event(&mut self, kind: u8, seat: Seat, def_id: CardDefId) {
        let ev = Event8 {
            amount: def_id.0,
            flags: 0,
            kind,
            seat: seat as u8,
            slot: 0,
            card: 0,
        };
        if (self.header.event_len as usize) < MAX_EVENTS {
            let idx = self.header.event_len as usize;
            self.events[idx] = ev;
            self.header.event_len += 1;
        } else {
            // Shift oldest out (bounded 32-event recent public event window).
            for i in 1..MAX_EVENTS {
                self.events[i - 1] = self.events[i];
            }
            self.events[MAX_EVENTS - 1] = ev;
        }
    }

    // --- Board slot & incarnation primitives ---

    pub(crate) fn alloc_incarnation(&mut self) -> IncarnationId {
        let id = self.header.next_incarnation;
        self.header.next_incarnation = id.checked_add(1).expect("incarnation id overflow");
        IncarnationId(id)
    }

    /// Place a Basic creature (already detached from its previous pile) onto an empty board slot.
    /// During setup, `face_down = true` hides `root_def` from the opponent until joint reveal.
    pub(crate) fn place_basic_on_slot(&mut self, slot: usize, card: CardId, face_down: bool) {
        assert!(!self.board[slot].is_occupied());
        assert_eq!(
            self.cards[card.0 as usize].board_zone,
            Zone::BoardRoot as u8
        );
        let inc = self.alloc_incarnation();
        let owner = slot_owner(slot);
        self.board[slot] = InPlay16 {
            incarnation: inc.0,
            damage: 0,
            turn_entered: self.header.turn,
            root_card: card.0,
            evo_head: NONE_U8,
            attach_head: NONE_U8,
            special_conditions: 0,
            ability_used_mask: 0,
            flags: 0,
            owner: owner as u8,
            lethal_prize_reduction: 0,
            lethal_attacker: 0,
        };
        let row = &mut self.cards[card.0 as usize];
        row.zone = Zone::BoardRoot as u8;
        row.host = slot as u8;
        row.prev = NONE_U8;
        row.next = NONE_U8;
        row.flags = 0;
        row.reveal_mask = if face_down {
            reveal_bit_for(owner)
        } else {
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
        };
    }

    /// Reveal all face-down setup board placements simultaneously before turn 1.
    pub(crate) fn reveal_all_board_slots(&mut self) {
        for slot in &self.board {
            if slot.is_occupied() {
                self.cards[slot.root_card as usize].reveal_mask =
                    REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
            }
        }
    }

    /// Evolve an occupied board slot with `evo_card` (already detached from hand).
    /// Official rulebook (Standard2026_02): evolving clears Special Conditions and
    /// creature-bound lasting effects, sets `turn_entered` to current turn, and
    /// preserves damage and attachments.
    pub(crate) fn evolve_slot(&mut self, spec: &MatchSpec, slot: usize, evo_card: CardId) {
        debug_assert!(self.board[slot].is_occupied());
        let inc = self.board[slot].incarnation;
        self.prune_incarnation_effects(inc);

        assert_eq!(
            self.cards[evo_card.0 as usize].board_zone,
            Zone::BoardRoot as u8
        );
        let prev_root = self.board[slot].root_card;
        let old_evo_head = self.board[slot].evo_head;

        {
            let r = &mut self.cards[prev_root as usize];
            r.zone = Zone::AttachedEvolution as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = old_evo_head;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        if old_evo_head != NONE_U8 {
            self.cards[old_evo_head as usize].prev = prev_root;
        }
        self.board[slot].evo_head = prev_root;

        {
            let r = &mut self.cards[evo_card.0 as usize];
            r.zone = Zone::BoardRoot as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = NONE_U8;
            r.flags = 0;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        self.board[slot].root_card = evo_card.0;
        self.board[slot].turn_entered = self.header.turn;
        self.board[slot].special_conditions = 0;
        self.board[slot].ability_used_mask = 0;
        self.discard_invalid_energy(spec, slot);
    }

    pub(crate) fn devolve(&mut self, slot: usize) {
        let top = CardId(self.board[slot].root_card);
        let next = self.board[slot].evo_head;
        let rest = self.cards[next as usize].next;
        self.prune_incarnation_effects(self.board[slot].incarnation);
        self.board[slot].root_card = next;
        self.board[slot].evo_head = rest;
        self.board[slot].special_conditions = 0;
        self.board[slot].turn_entered = self.header.turn;
        self.board[slot].ability_used_mask = 0;
        self.board[slot].flags |= SLOT_CANT_EVOLVE_THIS_TURN;
        if rest != NONE_U8 {
            self.cards[rest as usize].prev = NONE_U8;
        }
        self.cards[next as usize].next = NONE_U8;
        self.cards[next as usize].prev = NONE_U8;
        self.cards[next as usize].zone = Zone::BoardRoot as u8;
        let owner = Seat::from_u8(self.cards[top.0 as usize].owner);
        self.push_pile_back(
            hand_pile(owner),
            top,
            Zone::Hand,
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
        );
    }

    pub(crate) fn evo_depth(&self, slot: usize) -> u8 {
        let mut depth = 0u8;
        let mut cur = self.board[slot].evo_head;
        while cur != NONE_U8 {
            depth = depth.saturating_add(1);
            cur = self.cards[cur as usize].next;
        }
        depth
    }

    pub(crate) fn condition_shield(&self, spec: &MatchSpec, slot: usize) -> bool {
        if !self.board[slot].is_occupied() { return false; }
        let element = spec.def_of(CardId(self.board[slot].root_card)).element;
        if self.attachments(slot).any(|c| spec.def_of(c).energy_provision == EnergyProvision::ElementConditionShield(element)) {
            return true;
        }
        self.stadium_has(spec, PassiveEffect::ClearAndPreventConditionsWithEnergyStadium)
            && self.slot_has_attached_energy(spec, slot, false)
    }

    /// Apply a Special Condition enforcing official mutual exclusion among
    /// `{Asleep, Confused, Paralyzed}` while allowing `Poisoned`/`Burned` to stack.
    pub(crate) fn apply_special_condition(&mut self, spec: &MatchSpec, slot: usize, cond: u8) {
        if !self.board[slot].is_occupied() || self.condition_shield(spec, slot) {
            return;
        }
        if (cond & COND_ROTATION_MASK) != 0 {
            self.board[slot].special_conditions &= !COND_ROTATION_MASK;
        }
        self.board[slot].special_conditions |= cond;
    }

    /// Attach an Energy or Tool card (already detached from its previous pile) to an occupied slot.
    pub(crate) fn attach_card_to_slot(&mut self, slot: usize, card: CardId, zone: Zone) {
        assert!(self.board[slot].is_occupied());
        assert!(matches!(zone, Zone::AttachedEnergy | Zone::AttachedTool));
        assert_eq!(self.cards[card.0 as usize].board_zone, zone as u8);
        let old_head = self.board[slot].attach_head;
        {
            let r = &mut self.cards[card.0 as usize];
            r.zone = zone as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = old_head;
            r.flags = 0;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        if old_head != NONE_U8 {
            self.cards[old_head as usize].prev = card.0;
        }
        self.board[slot].attach_head = card.0;
    }

    /// Detach a specific attached card from `slot`'s `attach_head` list.
    pub(crate) fn detach_card_from_slot(&mut self, slot: usize, card: CardId) {
        let id = card.0;
        let prev = self.cards[id as usize].prev;
        let next = self.cards[id as usize].next;
        if prev != NONE_U8 {
            self.cards[prev as usize].next = next;
        } else {
            debug_assert_eq!(self.board[slot].attach_head, id);
            self.board[slot].attach_head = next;
        }
        if next != NONE_U8 {
            self.cards[next as usize].prev = prev;
        }
        self.cards[id as usize].prev = NONE_U8;
        self.cards[id as usize].next = NONE_U8;
        self.cards[id as usize].host = NONE_U8;
    }

    /// Move an entire occupied board slot (root + evolution chain + attachments)
    /// into a destination pile and prune creature-bound lasting effects.
    pub(crate) fn clear_slot_to_pile(
        &mut self,
        slot: usize,
        dest_pile: usize,
        dest_zone: Zone,
        reveal: u8,
    ) {
        debug_assert!(self.board[slot].is_occupied());
        let inc = self.board[slot].incarnation;
        self.prune_incarnation_effects(inc);

        let root = self.board[slot].root_card;
        let mut evo = self.board[slot].evo_head;
        let mut att = self.board[slot].attach_head;

        let owner = self.board[slot].owner;
        self.board[slot] = InPlay16 {
            owner,
            ..InPlay16::default()
        };

        let owner_pile = |card_owner: Seat| match dest_zone {
            Zone::Discard => discard_pile(card_owner),
            Zone::Hand => hand_pile(card_owner),
            Zone::Deck => deck_pile(card_owner),
            _ => dest_pile,
        };

        self.cards[root as usize].prev = NONE_U8;
        self.cards[root as usize].next = NONE_U8;
        self.cards[root as usize].host = NONE_U8;
        let root_dest = owner_pile(Seat::from_u8(self.cards[root as usize].owner));
        self.push_pile_back(root_dest, CardId(root), dest_zone, reveal);

        while evo != NONE_U8 {
            let next = self.cards[evo as usize].next;
            self.cards[evo as usize].prev = NONE_U8;
            self.cards[evo as usize].next = NONE_U8;
            self.cards[evo as usize].host = NONE_U8;
            let evo_dest = owner_pile(Seat::from_u8(self.cards[evo as usize].owner));
            self.push_pile_back(evo_dest, CardId(evo), dest_zone, reveal);
            evo = next;
        }

        while att != NONE_U8 {
            let next = self.cards[att as usize].next;
            self.cards[att as usize].prev = NONE_U8;
            self.cards[att as usize].next = NONE_U8;
            self.cards[att as usize].host = NONE_U8;
            let att_dest = owner_pile(Seat::from_u8(self.cards[att as usize].owner));
            self.push_pile_back(att_dest, CardId(att), dest_zone, reveal);
            att = next;
        }
    }

    /// Swap a seat's Active slot with one of its Bench slots. Moving out of Active
    /// clears Special Conditions and creature-bound lasting effects on the departing Active.
    pub(crate) fn swap_active_with_bench(&mut self, seat: Seat, bench_slot_idx: usize) {
        let act = active_slot(seat);
        debug_assert!(bench_slot_idx != act && slot_owner(bench_slot_idx) == seat);
        debug_assert!(self.board[bench_slot_idx].is_occupied());

        if self.board[act].is_occupied() {
            let inc = self.board[act].incarnation;
            self.prune_incarnation_effects(inc);
            self.board[act].special_conditions = 0;
        }

        self.board.swap(act, bench_slot_idx);
        self.board[act].flags |= SLOT_MOVED_TO_ACTIVE;
        self.rebind_slot_card_hosts(act);
        self.rebind_slot_card_hosts(bench_slot_idx);
    }

    fn rebind_slot_card_hosts(&mut self, slot: usize) {
        if !self.board[slot].is_occupied() {
            return;
        }
        let root = self.board[slot].root_card;
        self.cards[root as usize].host = slot as u8;
        let mut evo = self.board[slot].evo_head;
        while evo != NONE_U8 {
            self.cards[evo as usize].host = slot as u8;
            evo = self.cards[evo as usize].next;
        }
        let mut att = self.board[slot].attach_head;
        while att != NONE_U8 {
            self.cards[att as usize].host = slot as u8;
            att = self.cards[att as usize].next;
        }
    }

    pub(crate) fn stadium_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        (self.header.stadium_card != NONE_U8)
            .then_some(CardId(self.header.stadium_card))
            .into_iter()
            .flat_map(move |card| self.gated_effects(spec, card, slot, include))
    }

    pub(crate) fn stadium_has(&self, spec: &MatchSpec, effect: PassiveEffect) -> bool {
        self.stadium_effects(
            spec,
            active_slot(Seat::from_u8(self.header.stadium_owner)),
            |p| p == effect,
        )
        .next()
        .is_some()
    }

    fn abilities_locked_by_stadium(&self, spec: &MatchSpec, slot: usize) -> bool {
        self.stadium_effects(spec, slot, |p| {
            matches!(p, PassiveEffect::LockAbilitiesByFilter { .. })
        })
        .any(|p| {
            matches!(p, PassiveEffect::LockAbilitiesByFilter { filter }
            if !matches!(filter, crate::BoardFilter::DamagedActiveWithMinEnergy(_))
                && self.slot_matches_board_filter(spec, slot, filter))
        })
    }

    /// Raw `LockAbilitiesWhileActive` of `seat`'s Active if it is a live, public lock source
    /// (before resolving it against the opposing Active's lock).
    fn raw_active_ability_lock(&self, spec: &MatchSpec, seat: Seat) -> Option<PassiveEffect> {
        let source = active_slot(seat);
        if !self.board[source].is_occupied()
            || self.root_is_concealed(source)
            || self.abilities_locked_by_stadium(spec, source)
        {
            return None;
        }
        self.gated_effects(spec, CardId(self.board[source].root_card), source, |p| {
            matches!(p, PassiveEffect::LockAbilitiesWhileActive { .. })
        })
        .next()
    }

    /// Whether `lock`, held by `seat`'s Active, targets `slot`.
    fn lock_covers(&self, spec: &MatchSpec, seat: Seat, lock: PassiveEffect, slot: usize) -> bool {
        let PassiveEffect::LockAbilitiesWhileActive { filter, opp_active_only } = lock else {
            return false;
        };
        slot != active_slot(seat)
            && (!opp_active_only || slot == active_slot(seat.opponent()))
            && !matches!(filter, crate::BoardFilter::DamagedActiveWithMinEnergy(_))
            && self.slot_matches_board_filter(spec, slot, filter)
    }

    /// The two public Active lock sources resolved against each other: `[P0, P1]` holds each
    /// seat's lock if it is in effect. A lock is switched off when the opposing raw lock is a
    /// different ability that covers its source. When two different locks cover each other,
    /// the first player's lock takes precedence. Identical locks never affect each other
    /// (see `abilities_locked`).
    pub(crate) fn resolved_active_ability_locks(&self, spec: &MatchSpec) -> [Option<PassiveEffect>; 2] {
        let raw = [
            self.raw_active_ability_lock(spec, Seat::P0),
            self.raw_active_ability_lock(spec, Seat::P1),
        ];
        let suppressed_by_other = |seat: Seat| match (raw[seat as usize], raw[seat.opponent() as usize]) {
            (Some(own), Some(other)) => {
                own != other && self.lock_covers(spec, seat.opponent(), other, active_slot(seat))
            }
            _ => false,
        };
        let mut out = raw;
        let first = Seat::from_u8(self.header.first_seat);
        match (suppressed_by_other(first), suppressed_by_other(first.opponent())) {
            (true, true) | (false, true) => out[first.opponent() as usize] = None,
            (true, false) => out[first as usize] = None,
            (false, false) => {}
        }
        out
    }

    pub(crate) fn abilities_locked(&self, spec: &MatchSpec, slot: usize) -> bool {
        if self.abilities_locked_by_stadium(spec, slot) {
            return true;
        }
        let resolved = self.resolved_active_ability_locks(spec);
        [Seat::P0, Seat::P1].into_iter().any(|seat| {
            let raw_own = self.raw_active_ability_lock(spec, seat);
            // A raw source switched off by the opposing lock has its abilities locked.
            (slot == active_slot(seat) && resolved[seat as usize].is_none() && raw_own.is_some())
                || resolved[seat as usize].is_some_and(|lock| {
                    let other = seat.opponent();
                    // An identical opposing lock source is exempt from this lock.
                    let exempt = slot == active_slot(other)
                        && self.raw_active_ability_lock(spec, other) == Some(lock);
                    !exempt && self.lock_covers(spec, seat, lock, slot)
                })
        })
    }

    #[cfg(test)]
    pub(crate) fn root_passive(&self, spec: &MatchSpec, slot: usize) -> PassiveEffect {
        if self.board[slot].is_occupied() && !self.abilities_locked(spec, slot) {
            spec.def_of(CardId(self.board[slot].root_card)).passive
        } else {
            PassiveEffect::None
        }
    }

    /// Occupied slot whose root is a face-down setup placement (not public yet).
    pub(crate) fn root_is_concealed(&self, slot: usize) -> bool {
        self.board[slot].is_occupied()
            && self.cards[self.board[slot].root_card as usize].reveal_mask & REVEAL_PUBLIC == 0
    }

    pub(crate) fn attachments(&self, slot: usize) -> impl Iterator<Item = CardId> + '_ {
        let mut cur = self.board[slot].attach_head;
        std::iter::from_fn(move || {
            if cur == NONE_U8 {
                return None;
            }
            let card = CardId(cur);
            cur = self.cards[cur as usize].next;
            Some(card)
        })
    }

    fn gated_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        card: CardId,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        spec.def_of(card).passives().filter_map(move |p| {
            (include(p.effect)
                && p.when.is_none_or(|cond| {
                    self.eval_condition(spec, slot_owner(slot), Some(slot), 0, cond)
                }))
            .then_some(p.effect)
        })
    }

    pub(crate) fn root_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        let body = self.board[slot];
        body.is_occupied()
            .then_some(CardId(body.root_card))
            .into_iter()
            .filter(move |&card| {
                spec.def_of(card).passives().any(|p| include(p.effect))
                    && !self.abilities_locked(spec, slot)
            })
            .flat_map(move |card| self.gated_effects(spec, card, slot, include))
    }

    fn host_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        let disabled = self
            .stadium_effects(spec, slot, |p| p == PassiveEffect::DisableAllToolsStadium)
            .next()
            .is_some();
        self.root_effects(spec, slot, include).chain(
            self.attachments(slot)
                .filter(move |c| {
                    !disabled || self.cards[c.0 as usize].zone != Zone::AttachedTool as u8
                })
                .flat_map(move |c| self.gated_effects(spec, c, slot, include)),
        )
    }

    pub(crate) fn host_passives<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        self.host_effects(spec, slot, |_| true)
    }

    /// Remove up to `amount` damage from `slot`. Once the host is back below lethal, the
    /// attack-damage KO marker is cleared so the next lethal crossing records its own cause.
    pub(crate) fn reduce_slot_damage(&mut self, spec: &MatchSpec, slot: usize, amount: u16) {
        self.board[slot].damage = self.board[slot].damage.saturating_sub(amount);
        if self.board[slot].is_occupied() && self.board[slot].damage < self.effective_hp(spec, slot) {
            self.board[slot].lethal_prize_reduction = 0;
            self.board[slot].lethal_attacker = 0;
            self.board[slot].flags &= !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
        }
    }

    /// Add `amount` non-attack damage (counters, Checkup, effects) to `slot`. If the host is
    /// below lethal before the increase, any earlier attack-damage KO marker is stale: this
    /// increase, not the attack, is the cause of the next lethal crossing.
    pub(crate) fn add_slot_damage(&mut self, spec: &MatchSpec, slot: usize, amount: u16) {
        if self.board[slot].is_occupied() && self.board[slot].damage < self.effective_hp(spec, slot) {
            self.board[slot].lethal_prize_reduction = 0;
            self.board[slot].lethal_attacker = 0;
            self.board[slot].flags &= !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
        }
        self.board[slot].damage = self.board[slot].damage.saturating_add(amount);
    }

    /// Clear attack-damage KO markers of hosts back below lethal because their effective HP
    /// rose (Stadium left, Tool attached, evolution) after the attack crossed lethal.
    pub(crate) fn clear_stale_ko_markers(&mut self, spec: &MatchSpec) {
        for slot in 0..self.board.len() {
            if self.board[slot].flags & SLOT_KO_BY_ATTACK_DAMAGE != 0
                && (!self.board[slot].is_occupied()
                    || self.board[slot].damage < self.effective_hp(spec, slot))
            {
                self.board[slot].lethal_prize_reduction = 0;
                self.board[slot].lethal_attacker = 0;
                self.board[slot].flags &=
                    !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
            }
        }
    }

    /// Whether `seat` has searched its own deck in a VM pick, so it knows the deck's
    /// multiset exactly (and hence its Prizes' multiset). Nothing hidden from a seat ever
    /// enters that seat's deck and Prizes only leave to hand, so the knowledge persists;
    /// it is reset when Prizes are dealt.
    pub(crate) fn deck_multiset_known(&self, seat: Seat) -> bool {
        self.scratch[DECK_MULTISET_KNOWN] & (1 << seat as u8) != 0
    }

    pub(crate) fn mark_deck_multiset_known(&mut self, seat: Seat) {
        self.scratch[DECK_MULTISET_KNOWN] |= 1 << seat as u8;
    }

    /// Effective maximum HP of the occupied `slot` (printed HP plus Tool / Stadium modifiers).
    pub fn effective_hp(&self, spec: &MatchSpec, slot: usize) -> u16 {
        let root = spec.def_of(CardId(self.board[slot].root_card));
        let mut hp = i32::from(root.hp);
        for passive in self.host_effects(spec, slot, |p| {
            matches!(
                p,
                PassiveEffect::MaxHpBonus { .. }
                    | PassiveEffect::MaxHpBonusIfElement { .. }
                    | PassiveEffect::MaxHpBonusIfTrait { .. }
            )
        }) {
            match passive {
                PassiveEffect::MaxHpBonus { amount } => hp += i32::from(amount),
                PassiveEffect::MaxHpBonusIfTrait { trait_mask, amount }
                    if root.trait_mask & trait_mask != 0 => hp += i32::from(amount),
                PassiveEffect::MaxHpBonusIfElement { element, amount }
                    if element == root.element =>
                {
                    hp += i32::from(amount)
                }
                _ => {}
            }
        }
        for effect in self.stadium_effects(spec, slot, |p| {
            matches!(
                p,
                PassiveEffect::Stage2HpModifierStadium { .. }
                    | PassiveEffect::MaxHpModifierStadium { .. }
            )
        }) {
            match effect {
                PassiveEffect::Stage2HpModifierStadium { delta }
                    if root.stage == Some(Stage::Stage2) =>
                {
                    hp += i32::from(delta)
                }
                PassiveEffect::MaxHpModifierStadium { filter, delta }
                    if self.slot_matches_board_filter(spec, slot, filter) =>
                {
                    hp += i32::from(delta)
                }
                _ => {}
            }
        }
        hp.clamp(0, i32::from(u16::MAX)) as u16
    }

    /// Fixed, wildcard and pair-restricted Energy counts. The sum counts each unit once.
    pub fn attached_energy_pool(
        &self,
        spec: &MatchSpec,
        slot: usize,
    ) -> [u8; crate::spec::ENERGY_LANES] {
        let mut pool = [0u8; crate::spec::ENERGY_LANES];
        for card in self.attachments(slot) {
            if self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8 {
                let (index, amount) = self.energy_units(spec, slot, card);
                pool[index] = pool[index].saturating_add(amount);
            }
        }
        pool
    }

    pub(crate) fn energy_units(&self, spec: &MatchSpec, slot: usize, card: CardId) -> (usize, u8) {
        let def = spec.def_of(card);
        match def.energy_provision {
            EnergyProvision::Standard => {
                let mut amt = def.energy_amount;
                if def.energy_kind == Some(EnergyKind::Basic) {
                    let owner = slot_owner(slot);
                    let doubled = seat_slot_range(owner).any(|s| {
                        self.root_effects(spec, s, |p| p == PassiveEffect::BasicEnergyProvidesDouble(def.energy_provides)).next().is_some()
                    });
                    if doubled {
                        amt = amt.saturating_mul(2);
                    }
                }
                (def.energy_provides as usize, amt)
            }
            EnergyProvision::AnyElement(n) => (Element::COUNT, n),
            EnergyProvision::TraitRestrictedDual { trait_mask, elem_a, elem_b } => {
                let valid = spec.def_of(CardId(self.board[slot].root_card)).trait_mask & trait_mask != 0;
                (crate::spec::energy_pair_lane(elem_a, elem_b), if valid { 2 } else { 0 })
            }
            EnergyProvision::BasicHostAnyElement if spec.def_of(CardId(self.board[slot].root_card)).is_basic_creature() => (Element::COUNT, 1),
            EnergyProvision::BasicHostAnyElement | EnergyProvision::ReturnAfterHostAttackDiscard => (Element::Colorless as usize, 1),
            EnergyProvision::ElementConditionShield(e) | EnergyProvision::ElementFreeRetreat(e)
            | EnergyProvision::ElementBenchDamageShield(e)
            | EnergyProvision::ElementActiveDamageBonus { element: e, .. } => (e as usize, 1),
            EnergyProvision::Stage2AnyDual
                if spec.def_of(CardId(self.board[slot].root_card)).stage == Some(Stage::Stage2) =>
            {
                (Element::COUNT, 2)
            }
            EnergyProvision::Stage2AnyDual => (Element::Colorless as usize, 1),
            EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard => {
                let evolved = matches!(
                    spec.def_of(CardId(self.board[slot].root_card)).stage,
                    Some(Stage::Stage1 | Stage::Stage2)
                );
                (Element::Colorless as usize, if evolved { 3 } else { 1 })
            }
        }
    }

    pub(crate) fn energy_provides_element(&self, spec: &MatchSpec, slot: usize, card: CardId, element: Element) -> bool {
        let (lane, amount) = self.energy_units(spec, slot, card);
        amount > 0 && (crate::spec::energy_lane_mask(lane) & (1 << element as u8)) != 0
    }

    pub(crate) fn energy_units_matching(&self, spec: &MatchSpec, slot: usize, elements: &[Element]) -> u16 {
        let mask = elements.iter().fold(0u16, |mask, &e| mask | (1 << e as u8));
        self.attachments(slot)
            .filter(|c| self.cards[c.0 as usize].zone == Zone::AttachedEnergy as u8)
            .map(|c| self.energy_units(spec, slot, c))
            .filter(|&(lane, _)| mask == 0 || crate::spec::energy_lane_mask(lane) & mask != 0)
            .map(|(_, n)| u16::from(n))
            .sum()
    }

    pub(crate) fn energy_accepts_host(&self, spec: &MatchSpec, slot: usize, energy: &crate::CardDef) -> bool {
        self.board[slot].is_occupied() && !matches!(energy.energy_provision,
            EnergyProvision::TraitRestrictedDual { trait_mask, .. }
            if spec.def_of(CardId(self.board[slot].root_card)).trait_mask & trait_mask == 0)
    }

    pub(crate) fn discard_invalid_energy(&mut self, spec: &MatchSpec, slot: usize) {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            let card = CardId(cur);
            let row = self.cards[cur as usize];
            cur = row.next;
            if row.zone == Zone::AttachedEnergy as u8 && !self.energy_accepts_host(spec, slot, spec.def_of(card)) {
                self.detach_card_from_slot(slot, card);
                self.push_pile_back(discard_pile(Seat::from_u8(row.owner)), card, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            }
        }
    }

    /// Total attached Energy units on `slot` (0 for an empty slot).
    pub(crate) fn attached_energy_units(&self, spec: &MatchSpec, slot: usize) -> u8 {
        if !self.board[slot].is_occupied() {
            return 0;
        }
        self.attached_energy_pool(spec, slot)
            .iter()
            .copied()
            .fold(0u8, u8::saturating_add)
    }

    /// Prize cards `seat`'s opponent has already taken.
    pub(crate) fn opp_prizes_taken(&self, seat: Seat) -> u8 {
        self.header
            .prizes_per_seat
            .saturating_sub(self.piles[prize_pile(seat.opponent())].len)
    }

    /// Printed attacks first, then those of each card beneath the root in stack order.
    pub fn attack_sources<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
    ) -> impl Iterator<Item = CardId> + 'a {
        let inherit = self.board[slot].evo_head != NONE_U8
            && seat_slot_range(slot_owner(slot)).any(|s| {
                !self.root_is_concealed(s)
                    && self
                        .root_effects(spec, s, |p| p == PassiveEffect::CanUsePreEvolutionAttacks)
                        .next()
                        .is_some()
            });
        let bench = !self.root_is_concealed(slot)
            && self
                .root_effects(spec, slot, |p| p == PassiveEffect::CanUseOwnBenchAttacks)
                .next()
                .is_some();
        let mut next = self.board[slot].root_card;
        let mut under = self.board[slot].evo_head;
        std::iter::from_fn(move || {
            if next == NONE_U8 { return None; }
            let card = CardId(next);
            next = if inherit { under } else { NONE_U8 };
            if next != NONE_U8 { under = self.cards[next as usize].next; }
            Some(card)
        }).chain(seat_slot_range(slot_owner(slot)).skip(1)
            .filter(move |&s| bench && s != slot && self.board[s].is_occupied() && !self.root_is_concealed(s))
            .map(|s| CardId(self.board[s].root_card)))
    }

    pub(crate) fn attack_at(&self, spec: &MatchSpec, slot: usize, ordinal: usize) -> Option<crate::AttackDef> {
        let source = self.attack_sources(spec, slot).nth(ordinal / 2)?;
        spec.def_of(source).attacks[ordinal % 2]
    }

    /// Attack cost after continuous cost modifiers on the attacking `slot`.
    pub fn effective_attack_cost(
        &self,
        spec: &MatchSpec,
        slot: usize,
        cost: crate::spec::EnergyCost,
    ) -> crate::spec::EnergyCost {
        if !self.board[slot].is_occupied() {
            return cost;
        }
        let owner = slot_owner(slot);
        let traits = spec.def_of(CardId(self.board[slot].root_card)).trait_mask;
        let reduction = self.host_passives(spec, slot).map(|p| match p {
            PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken => self.opp_prizes_taken(owner),
            PassiveEffect::AttackCostReductionIfMorePrizes { colorless }
                if self.piles[prize_pile(owner)].len > self.piles[prize_pile(owner.opponent())].len => colorless,
            PassiveEffect::AttackCostReductionForTrait { trait_mask, colorless }
            | PassiveEffect::HostAttackModifiersForTrait { trait_mask, colorless, .. }
                if traits & trait_mask != 0 => colorless,
            _ => 0,
        }).fold(0u8, u8::saturating_add);
        let specific: u8 = cost
            .specific
            .iter()
            .filter(|&&(elem, _)| elem != Element::Colorless)
            .map(|&(_, n)| n)
            .fold(0u8, u8::saturating_add);
        let colorless = cost.total.saturating_sub(specific);
        crate::spec::EnergyCost {
            total: cost.total - colorless.min(reduction),
            specific: cost.specific,
        }
    }

    fn attack_cost_terms(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        mut cost: crate::EnergyCost,
    ) -> (crate::EnergyCost, u8) {
        use crate::spec::CostScope;
        let modifiers = |p| {
            matches!(
                p,
                PassiveEffect::AttackCostModifier { .. } | PassiveEffect::AttackCostOverride { .. }
            )
        };
        let mut delta = 0i16;
        let mut virtual_units = 0u8;
        let mut ignore_colorless = false;
        let stadium = (self.header.stadium_card != NONE_U8)
            .then_some(CardId(self.header.stadium_card))
            .into_iter()
            .flat_map(|card| self.gated_effects(spec, card, slot, modifiers));
        for effect in self.host_effects(spec, slot, modifiers).chain(stadium) {
            match effect {
                PassiveEffect::AttackCostOverride {
                    attack_slot,
                    cost: replacement,
                } if ordinal == usize::from(attack_slot) => cost = replacement,
                PassiveEffect::AttackCostModifier {
                    scope,
                    colorless_delta,
                    any_type_reduction,
                    ignore_colorless: ignore,
                } if matches!(scope, CostScope::Host)
                    || matches!(scope,CostScope::Stadium(f) if self.slot_matches_board_filter(spec,slot,f)) =>
                {
                    delta += i16::from(colorless_delta);
                    virtual_units = virtual_units.saturating_add(any_type_reduction);
                    ignore_colorless |= ignore;
                }
                _ => {}
            }
        }
        let specific = cost
            .specific
            .iter()
            .filter(|(e, _)| *e != Element::Colorless)
            .fold(0u8, |sum, (_, n)| sum.saturating_add(*n));
        let colorless = i16::from(cost.total.saturating_sub(specific));
        cost.total = specific.saturating_add(if ignore_colorless {
            0
        } else {
            (colorless + delta).clamp(0, 255) as u8
        });
        (self.effective_attack_cost(spec, slot, cost), virtual_units)
    }

    pub fn attack_cost_met(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        cost: crate::EnergyCost,
        pool: &[u8; crate::spec::ENERGY_LANES],
    ) -> bool {
        let (cost, units) = self.attack_cost_terms(spec, slot, ordinal, cost);
        if units == 0 {
            return cost.is_satisfied_by_pool(pool);
        }
        // Each waived requirement acts as one independently assignable wildcard.
        let mut provided = *pool;
        provided[Element::COUNT] = provided[Element::COUNT].saturating_add(units);
        cost.is_satisfied_by_pool(&provided)
    }

    pub(crate) fn attack_cost_total(
        &self,
        spec: &MatchSpec,
        slot: usize,
        ordinal: usize,
        cost: crate::EnergyCost,
    ) -> u8 {
        let (cost, units) = self.attack_cost_terms(spec, slot, ordinal, cost);
        cost.total.saturating_sub(units)
    }

    /// End-of-turn sweep (before the between-turns Checkup): discard every attached copy of an
    /// `EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard` Energy. Copies are only
    /// ever attached during the current turn, because each turn end removes all of them.
    /// Sweep end-of-turn-discard Energy attached anywhere on the `ending` player's board to
    /// each card's owner's discard. Copies on the opponent's board stay until the end of
    /// the opponent's own turn, whoever owns them.
    pub(crate) fn discard_end_of_turn_energy(&mut self, spec: &MatchSpec, ending: Seat) {
        for slot in seat_slot_range(ending) {
            let mut cur = self.board[slot].attach_head;
            while cur != NONE_U8 {
                let next = self.cards[cur as usize].next;
                if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                    && spec.def_of(CardId(cur)).energy_provision
                        == EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard
                {
                    self.detach_card_from_slot(slot, CardId(cur));
                    let owner = Seat::from_u8(self.cards[cur as usize].owner);
                    self.push_pile_back(
                        discard_pile(owner),
                        CardId(cur),
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                }
                cur = next;
            }
        }
    }

    /// Collect distinct Energy `CardDefId`s attached to `slot` into a small stack buffer.
    pub(crate) fn distinct_attached_energy_defs(
        &self,
        spec: &MatchSpec,
        slot: usize,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        self.distinct_attached_energy_defs_filtered(spec, slot, false, out)
    }

    /// Collect distinct attached Energy `CardDefId`s on `slot`, optionally restricted to Special Energy.
    pub(crate) fn distinct_attached_energy_defs_filtered(
        &self,
        spec: &MatchSpec,
        slot: usize,
        special_only: bool,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        let mut n = 0usize;
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8 {
                let def = spec.def_of(CardId(cur));
                if !special_only || def.energy_kind == Some(EnergyKind::Special) {
                    let d = def.id;
                    if !out[..n].contains(&d) {
                        out[n] = d;
                        n += 1;
                    }
                }
            }
            cur = self.cards[cur as usize].next;
        }
        out[..n].sort_unstable();
        n
    }

    /// Continuous board query for ACE SPEC lock: true when either a lasting
    /// `EffectKind::AceSpecLock` is active on `seat` OR the opponent controls any
    /// board creature with `PassiveEffect::LockOpponentAceSpecWhileToolAttached`
    /// that currently has a Tool attached.
    pub(crate) fn is_ace_spec_locked(&self, spec: &MatchSpec, seat: Seat) -> bool {
        if self.has_lasting_effect(EffectKind::AceSpecLock, seat, 0) {
            return true;
        }
        let opp = seat.opponent();
        seat_slot_range(opp).any(|s| {
            self.board[s].is_occupied()
                && self.slot_has_tool(s)
                && self.root_effects(spec, s, |p| p == PassiveEffect::LockOpponentAceSpecWhileToolAttached).next().is_some()
        })
    }

    pub(crate) fn find_attached_energy_by_def(
        &self,
        spec: &MatchSpec,
        slot: usize,
        def_id: CardDefId,
    ) -> Option<CardId> {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                && spec.def_id_of(CardId(cur)) == def_id
            {
                return Some(CardId(cur));
            }
            cur = self.cards[cur as usize].next;
        }
        None
    }

    /// Effective retreat cost of `slot`, accounting for Tool continuous modifiers.
    pub fn effective_retreat_cost(&self, spec: &MatchSpec, slot: usize) -> u8 {
        if !self.board[slot].is_occupied() {
            return 0;
        }
        let root_def = spec.def_of(CardId(self.board[slot].root_card));
        if (self.host_passives(spec, slot).any(|p| p == PassiveEffect::ZeroRetreatIfNoEnergy)
            && !self.slot_has_attached_energy(spec, slot, false))
            || self.attachments(slot).any(|c| spec.def_of(c).energy_provision == EnergyProvision::ElementFreeRetreat(root_def.element))
        { return 0; }
        let mut cost = root_def.retreat_cost;
        let owner = slot_owner(slot);
        let grants_free = |passive, source_seat| {
            matches!(passive, PassiveEffect::ZeroRetreatForBoardFilter { filter, both_players }
            if (source_seat == owner || both_players) && self.slot_matches_board_filter(spec, slot, filter))
        };
        let grants = |p| matches!(p, PassiveEffect::ZeroRetreatForBoardFilter { .. });
        if self
            .stadium_effects(spec, slot, grants)
            .any(|p| grants_free(p, Seat::from_u8(self.header.stadium_owner)))
            || (0..self.board.len())
                .filter(|&s| !self.root_is_concealed(s))
                .any(|s| {
                    self.root_effects(spec, s, grants)
                        .any(|p| grants_free(p, slot_owner(s)))
                })
        {
            return 0;
        }
        if is_active_slot(slot) {
            for source in seat_slot_range(owner.opponent()) {
                if self.root_is_concealed(source) {continue;}
                for effect in self.root_effects(spec,source,|p|matches!(p,PassiveEffect::IncreaseOppActiveRetreatWhileInPlay{..})) {
                    if let PassiveEffect::IncreaseOppActiveRetreatWhileInPlay{amount}=effect {cost=cost.saturating_add(amount);}
                }
            }
            for seat in [Seat::P0, Seat::P1] {
                let source = active_slot(seat);
                if !self.board[source].is_occupied() || self.root_is_concealed(source) {
                    continue;
                }
                for passive in self.host_passives(spec, source) {
                    if let PassiveEffect::RetreatCostIncreaseWhileActive {
                        amount,
                        both_actives,
                    } = passive
                        && (both_actives || owner != seat)
                    {
                        cost = cost.saturating_add(amount);
                    }
                }
            }
        }
        for passive in self.host_passives(spec, slot) {
            if let PassiveEffect::RetreatCostReduction { amount } = passive {
                cost = cost.saturating_sub(amount);
            }
        }
        cost
    }

    pub(crate) fn slot_has_tool(&self, slot: usize) -> bool {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedTool as u8 {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }

    pub(crate) fn current_bench_limit(&self, spec: &MatchSpec, seat: Seat) -> u8 {
        self.stadium_effects(spec, active_slot(seat), |p| {
            matches!(p, PassiveEffect::ExpandedBenchIfTeraInPlay { .. })
        })
        .filter_map(|p| match p {
            PassiveEffect::ExpandedBenchIfTeraInPlay { limit }
                if seat_slot_range(seat)
                    .any(|s| self.slot_matches_board_filter(spec, s, crate::BoardFilter::Tera)) =>
            {
                Some(limit)
            }
            _ => None,
        })
        .fold(spec.format.bench_limit, u8::max)
    }

    pub(crate) fn update_bench_limits(&mut self, spec: &MatchSpec) {
        for seat in [Seat::P0, Seat::P1] {
            let limit = self.current_bench_limit(spec, seat);
            if self.header.bench_limit[seat as usize] <= limit {
                self.header.bench_limit[seat as usize] = limit;
                continue;
            }
            if self
                .top_frame()
                .is_some_and(|f| f.resume_tag == crate::engine::ResumeTag::VmExec as u8)
            {
                continue;
            }
            let start = active_slot(seat) + 1;
            let split = start + usize::from(limit);
            if self.bench_count(seat) > usize::from(limit) {
                continue;
            }
            for src in split..start + 8 {
                if !self.board[src].is_occupied() {
                    continue;
                }
                let dst = (start..split)
                    .find(|&s| !self.board[s].is_occupied())
                    .expect("available bench space");
                self.board.swap(src, dst);
                self.rebind_slot_card_hosts(dst);
            }
            self.header.bench_limit[seat as usize] = limit;
        }
    }

    pub(crate) fn first_empty_bench_slot(&self, seat: Seat) -> Option<usize> {
        let limit = self.header.bench_limit[seat as usize] as usize;
        for b in 0..limit {
            let s = bench_slot(seat, b);
            if !self.board[s].is_occupied() {
                return Some(s);
            }
        }
        None
    }

    pub(crate) fn bench_count(&self, seat: Seat) -> usize {
        let limit = self.header.bench_limit[seat as usize] as usize;
        (0..limit)
            .filter(|&b| self.board[bench_slot(seat, b)].is_occupied())
            .count()
    }

    /// Check seat-wide (`incarnation == 0`) or creature-bound (`incarnation == id`) lasting effect.
    pub(crate) fn has_lasting_effect(
        &self,
        kind: EffectKind,
        seat: Seat,
        incarnation: u16,
    ) -> bool {
        self.effects
            .iter()
            .take(self.header.effect_len as usize)
            .any(|e| {
                e.kind == kind as u8
                    && e.subject_seat == seat as u8
                    && (e.subject_incarnation == 0 || e.subject_incarnation == incarnation)
            })
    }

    pub(crate) fn push_effect(&mut self, effect: Effect16) {
        let idx = self.header.effect_len as usize;
        if idx == MAX_EFFECTS {
            self.scratch[1] = LIMIT_EFFECTS;
            return;
        }
        self.effects[idx] = effect;
        self.header.effect_len += 1;
    }

    pub(crate) fn prune_incarnation_effects(&mut self, incarnation: u16) {
        if incarnation == 0 {
            return;
        }
        let len = self.header.effect_len as usize;
        let mut write = 0usize;
        for read in 0..len {
            let e = self.effects[read];
            if e.subject_incarnation != incarnation {
                self.effects[write] = e;
                write += 1;
            }
        }
        for e in self.effects.iter_mut().take(len).skip(write) {
            *e = Effect16::default();
        }
        self.header.effect_len = write as u8;
    }

    pub(crate) fn expire_effects(&mut self, turn: u16, phase: Phase) {
        let mut write = 0usize;
        let len = self.header.effect_len as usize;
        for read in 0..len {
            let e = self.effects[read];
            let expired =
                e.expiry_turn < turn || (e.expiry_turn == turn && e.expiry_phase == phase as u8);
            if !expired {
                self.effects[write] = e;
                write += 1;
            }
        }
        for e in self.effects.iter_mut().take(len).skip(write) {
            *e = Effect16::default();
        }
        self.header.effect_len = write as u8;
    }

    /// Set a new Stadium card (already removed from hand), discarding any prior Stadium.
    pub(crate) fn discard_stadium(&mut self, spec: &MatchSpec) {
        if self
            .stadium_effects(spec, active_slot(self.active_seat()), |p| {
                matches!(p, PassiveEffect::ExpandedBenchIfTeraInPlay { .. })
            })
            .next()
            .is_some()
        {
            self.scratch[BENCH_DISCARD_PRIORITY] = 1 + self.header.stadium_owner;
        }
        let mut cur = self.header.stadium_card;
        while cur != NONE_U8 {
            let next = self.cards[cur as usize].next;
            let old = CardId(cur);
            let old_owner = Seat::from_u8(self.cards[old.0 as usize].owner);
            self.push_pile_back(
                discard_pile(old_owner),
                old,
                Zone::Discard,
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
            );
            cur = next;
        }
        self.header.stadium_card = NONE_U8;
        self.header.stadium_owner = NONE_U8;
        self.header.flags[0] &= !STADIUM_ABILITY_USED;
        self.header.flags[1] &= !STADIUM_ABILITY_USED;
    }

    pub(crate) fn play_stadium(&mut self, spec: &MatchSpec, owner: Seat, card: CardId) {
        self.discard_stadium(spec);
        self.header.stadium_card = card.0;
        self.header.stadium_owner = owner as u8;
        let row = &mut self.cards[card.0 as usize];
        row.zone = Zone::Stadium as u8;
        row.host = NONE_U8;
        row.prev = NONE_U8;
        row.next = NONE_U8;
        row.flags = 0;
        row.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
    }

    pub(crate) fn find_combined_stadium_partner(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        played: &crate::spec::CardDef,
    ) -> Option<CardId> {
        let opp_bit = reveal_bit_for(seat.opponent());
        let mut best: Option<(CardDefId, bool, CardId)> = None;
        let mut cur = self.piles[hand_pile(seat)].head;
        while cur != NONE_U8 {
            let cid = CardId(cur);
            let other = spec.def_of(cid);
            if other.is_combined_stadium
                && other.species_id == played.species_id
                && other.id != played.id
            {
                let is_pub =
                    (self.cards[cur as usize].reveal_mask & (REVEAL_PUBLIC | opp_bit)) != 0;
                let better = match best {
                    None => true,
                    Some((best_def, best_pub, best_cid)) => {
                        other.id < best_def
                            || (other.id == best_def
                                && ((is_pub && !best_pub)
                                    || (is_pub == best_pub && cid.0 < best_cid.0)))
                    }
                };
                if better {
                    best = Some((other.id, is_pub, cid));
                }
            }
            cur = self.cards[cur as usize].next;
        }
        best.map(|(_, _, cid)| cid)
    }

    pub(crate) fn play_combined_stadium(
        &mut self,
        spec: &MatchSpec,
        owner: Seat,
        card_a: CardId,
        card_b: CardId,
    ) {
        let (first, second) = if spec.def_id_of(card_a) <= spec.def_id_of(card_b) {
            (card_a, card_b)
        } else {
            (card_b, card_a)
        };
        self.discard_stadium(spec);
        self.header.stadium_card = first.0;
        self.header.stadium_owner = owner as u8;
        let row1 = &mut self.cards[first.0 as usize];
        row1.zone = Zone::Stadium as u8;
        row1.host = NONE_U8;
        row1.prev = NONE_U8;
        row1.next = second.0;
        row1.flags = 0;
        row1.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        let row2 = &mut self.cards[second.0 as usize];
        row2.zone = Zone::Stadium as u8;
        row2.host = NONE_U8;
        row2.prev = first.0;
        row2.next = NONE_U8;
        row2.flags = 0;
        row2.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
    }

    /// Verify 100% physical card conservation, doubly-linked list integrity,
    /// board topology, and live-length bounds.
    pub fn verify_invariants(&self) -> Result<(), InvariantError> {
        if self.played_supporter_traits() != 0
            && self.seat_flags(self.active_seat()) & SEAT_FLAG_SUPPORTER_PLAYED == 0
        {
            return Err(InvariantError::CapacityOutOfBounds(
                "supporter traits without a played supporter",
            ));
        }
        let count = self.header.card_count as usize;
        if count > MAX_CARDS {
            return Err(InvariantError::CapacityOutOfBounds("card_count"));
        }
        if self.header.frame_len as usize > MAX_FRAMES {
            return Err(InvariantError::CapacityOutOfBounds("frame_len"));
        }
        if self.header.effect_len as usize > MAX_EFFECTS {
            return Err(InvariantError::CapacityOutOfBounds("effect_len"));
        }
        if self.header.event_len as usize > MAX_EVENTS {
            return Err(InvariantError::CapacityOutOfBounds("event_len"));
        }
        if (self.scratch[0] as usize) > crate::vm::MAX_DEFERRED_TRIGGERS {
            return Err(InvariantError::CapacityOutOfBounds("deferred_triggers"));
        }

        for (index, row) in self.scratch
            [4..4 + usize::from(self.scratch[0]) * crate::vm::DEFERRED_ENTRY_BYTES]
            .as_chunks::<{ crate::vm::DEFERRED_ENTRY_BYTES }>()
            .0
            .iter()
            .enumerate()
        {
            if row[0] & 0x7e != 0
                || (index == 0 && row[0] & 0x80 != 0)
                || usize::from(row[2]) >= count
            {
                return Err(InvariantError::CapacityOutOfBounds(
                    "deferred trigger provenance",
                ));
            }
        }

        use crate::engine::ResumeTag;
        let frames = &self.frames[..usize::from(self.header.frame_len)];
        for (i, f) in frames.iter().enumerate() {
            match ResumeTag::from_u8(f.resume_tag) {
                ResumeTag::AttackDamage => {
                    if f.stage > 2
                        || f.flags[..2].iter().any(|&slot| {
                            !self
                                .board
                                .get(usize::from(slot))
                                .is_some_and(|b| b.is_occupied())
                        })
                        || f.regs[0] == 0
                    {
                        return Err(InvariantError::CapacityOutOfBounds("pending hit"));
                    }
                }
                ResumeTag::PrivateSelection
                | ResumeTag::EndTriggerSet
                | ResumeTag::EndDiscardSet => {
                    if (self.header.card_count..MAX_CARDS as u8).any(|id| f.is_pending(CardId(id)))
                    {
                        return Err(InvariantError::CapacityOutOfBounds("pending card set"));
                    }
                    if f.resume_tag == ResumeTag::PrivateSelection as u8 {
                        let Some(vm) = frames.get(i + 1).filter(|vm| {
                            vm.resume_tag == ResumeTag::VmExec as u8
                                && vm.actor_seat == f.actor_seat
                        }) else {
                            return Err(InvariantError::CapacityOutOfBounds(
                                "unbound private selection",
                            ));
                        };
                        let marked = (0..self.header.card_count)
                            .filter(|&id| f.is_pending(CardId(id)))
                            .count();
                        if marked != usize::from(vm.flags[4])
                            || vm.flags[4] > vm.flags[5]
                            || vm.flags[5] > vm.flags[6]
                        {
                            return Err(InvariantError::CapacityOutOfBounds(
                                "private selection progress",
                            ));
                        }
                    }
                    if f.resume_tag == ResumeTag::EndTriggerSet as u8
                        && !frames
                            .get(i + 1)
                            .is_some_and(|g| g.resume_tag == ResumeTag::EndDiscardSet as u8)
                    {
                        return Err(InvariantError::CapacityOutOfBounds("unpaired end effects"));
                    }
                }
                _ => {}
            }
        }
        for (slot, body) in self.board.iter().enumerate() {
            if !body.is_occupied() && body.flags & SLOT_MOVED_TO_ACTIVE != 0 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "movement on empty slot",
                });
            }
            if (body.lethal_attacker != 0
                || body.lethal_prize_reduction != 0
                || body.flags & SLOT_KO_TRIGGER_QUEUED != 0)
                && body.flags & SLOT_KO_BY_ATTACK_DAMAGE == 0
            {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "missing attack damage cause",
                });
            }
        }
        let mut seen = [false; MAX_CARDS];
        let mut mark = |id: u8| -> Result<(), InvariantError> {
            if (id as usize) >= count {
                return Err(InvariantError::CapacityOutOfBounds("card id out of range"));
            }
            if seen[id as usize] {
                return Err(InvariantError::CardVisitedMultipleTimes(id));
            }
            seen[id as usize] = true;
            Ok(())
        };

        for (p_idx, pile) in self.piles.iter().enumerate() {
            let mut cur = pile.head;
            let mut prev = NONE_U8;
            let mut n = 0u8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if row.prev != prev {
                    return Err(InvariantError::PileLinkMismatch {
                        pile: p_idx,
                        card: cur,
                    });
                }
                prev = cur;
                cur = row.next;
                n = n.saturating_add(1);
                if n > self.header.card_count {
                    return Err(InvariantError::PileLinkMismatch {
                        pile: p_idx,
                        card: prev,
                    });
                }
            }
            if prev != pile.tail {
                return Err(InvariantError::PileLinkMismatch {
                    pile: p_idx,
                    card: prev,
                });
            }
            if n != pile.len {
                return Err(InvariantError::PileLengthMismatch {
                    pile: p_idx,
                    expected: pile.len,
                    actual: n,
                });
            }
        }

        for (slot_idx, slot) in self.board.iter().enumerate() {
            if !slot.is_occupied() {
                if slot.root_card != NONE_U8
                    || slot.evo_head != NONE_U8
                    || slot.attach_head != NONE_U8
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "empty slot holds card links",
                    });
                }
                continue;
            }
            if slot.root_card == NONE_U8 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: slot_idx,
                    detail: "occupied slot missing root_card",
                });
            }
            mark(slot.root_card)?;
            let r = &self.cards[slot.root_card as usize];
            if r.zone != Zone::BoardRoot as u8 || r.board_zone != r.zone || r.host != slot_idx as u8 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: slot_idx,
                    detail: "root card zone/host mismatch",
                });
            }

            let mut cur = slot.evo_head;
            let mut prev = NONE_U8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if row.zone != Zone::AttachedEvolution as u8
                    || row.board_zone != Zone::BoardRoot as u8
                    || row.host != slot_idx as u8
                    || row.prev != prev
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "evolution chain corrupt",
                    });
                }
                prev = cur;
                cur = row.next;
            }

            let mut cur = slot.attach_head;
            let mut prev = NONE_U8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if (row.zone != Zone::AttachedEnergy as u8 && row.zone != Zone::AttachedTool as u8)
                    || row.zone != row.board_zone
                    || row.host != slot_idx as u8
                    || row.prev != prev
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "attachment chain corrupt",
                    });
                }
                prev = cur;
                cur = row.next;
            }
        }

        let mut cur = self.header.stadium_card;
        let mut prev = NONE_U8;
        while cur != NONE_U8 {
            mark(cur)?;
            let row = &self.cards[cur as usize];
            if row.zone != Zone::Stadium as u8 || row.prev != prev {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: 0,
                    detail: "stadium card zone mismatch",
                });
            }
            prev = cur;
            cur = row.next;
        }

        for (i, &was_seen) in seen.iter().enumerate().take(count) {
            if !was_seen {
                return Err(InvariantError::CardMissing(i as u8));
            }
        }
        Ok(())
    }

    /// Canonical 64-bit full-state hash over live logical fields only (never struct
    /// padding or dead slots). For trusted simulation, replay, and open-info puzzles.
    /// (Imperfect-information search MUST key on `PlayerView::infoset_hash`, never this.)
    pub fn canonical_hash(&self, spec: &MatchSpec, include_rng: bool) -> u64 {
        let mut h = FnvHasher::new();
        if include_rng {
            h.write_u64(self.header.run_seed);
            h.write_u64(self.header.episode_id);
            h.write_u64(self.header.rng_counter);
        }
        h.write_u16(self.header.ruleset);
        h.write_u8(spec.format.allow_turn1_attack as u8);
        h.write_u8(spec.format.allow_turn1_supporter as u8);
        h.write_u8(self.header.first_seat);
        h.write_u8(spec.format.opening_hand_size);
        h.write_u8(self.header.prizes_per_seat);
        h.write_u16(self.header.turn);
        h.write_u16(self.header.next_incarnation);
        h.write_u16(self.header.chance_outcomes);
        h.write_u16(self.ability_group_used[0] as u16);
        h.write_u16(self.ability_group_used[1] as u16);
        if self.ability_group_used.iter().any(|&mask| mask > u16::MAX.into()) || self.ko_traits != [0; 2]
            || self.header.ko_by_attack != [false; 2] || self.header.end_turn_after_effect
        {
            h.write_bytes(b"turn-history");
            for i in 0..2 {
                h.write_bytes(&self.ability_group_used[i].to_le_bytes());
                h.write_bytes(&self.ko_traits[i].to_le_bytes());
                h.write_bytes(&self.ko_attack_traits[i].to_le_bytes());
                h.write_u8(self.header.ko_by_attack[i] as u8);
            }
            h.write_u8(self.header.end_turn_after_effect as u8);
        }
        h.write_u16(self.header.turn_limit);
        h.write_u8(self.header.active_seat);
        h.write_u8(self.header.phase);
        h.write_u8(self.header.chooser);
        h.write_u8(self.header.outcome);
        h.write_bytes(&self.header.flags);
        h.write_bytes(&self.header.bench_limit);
        h.write_bytes(&self.header.mulligan_count);
        h.write_u8(self.header.mulligan_draws_pending);
        h.write_u8(self.header.prompt_kind);
        h.write_u8(self.header.chance_kind);
        h.write_u8(self.header.setup_done_mask);
        h.write_u8(self.header.pending_promote_mask);
        h.write_u8(self.header.checkup_stage);
        h.write_u8(self.header.setup_mulligan_phase);
        if self.scratch[SECOND_ATTACK_STATE] != 0
            || self.scratch[SECOND_ATTACK_INC_LO] != 0
            || self.scratch[SECOND_ATTACK_INC_HI] != 0
        {
            h.write_u8(0xB4);
            h.write_u8(self.scratch[SECOND_ATTACK_STATE]);
            h.write_u8(self.scratch[SECOND_ATTACK_INC_LO]);
            h.write_u8(self.scratch[SECOND_ATTACK_INC_HI]);
        }

        if self.header.stadium_card != NONE_U8 {
            h.write_u8(1);
            h.write_u8(self.header.stadium_owner);
            let mut cur = self.header.stadium_card;
            while cur != NONE_U8 {
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
        } else {
            h.write_u8(0);
        }

        if self.played_supporter_traits() != 0 {
            h.write_u8(0xBA);
            h.write_bytes(&self.played_supporter_traits().to_le_bytes());
        }
        for p_idx in 0..MAX_PILES {
            h.write_u8(self.piles[p_idx].len);
            let mut cur = self.piles[p_idx].head;
            while cur != NONE_U8 {
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u8(self.cards[cur as usize].reveal_mask);
                if self.cards[cur as usize].flags != 0 {
                    h.write_u8(self.cards[cur as usize].flags);
                }
                cur = self.cards[cur as usize].next;
            }
        }

        for slot in &self.board {
            if !slot.is_occupied() {
                h.write_u8(0);
                continue;
            }
            h.write_u8(1);
            h.write_u16(slot.incarnation);
            h.write_u16(slot.damage);
            h.write_u16(slot.turn_entered);
            h.write_u8(slot.special_conditions);
            h.write_u8(slot.ability_used_mask);
            h.write_u8(self.cards[slot.root_card as usize].owner);
            let ko_bits = slot.flags
                & (SLOT_KO_BY_ATTACK_DAMAGE
                    | SLOT_KO_BY_TERA_ATTACK_DAMAGE
                    | SLOT_CANT_EVOLVE_THIS_TURN | SLOT_EFFECT_KO | SLOT_MOVED_TO_ACTIVE | SLOT_KO_TRIGGER_QUEUED);
            if slot.lethal_attacker != 0 { h.write_u16(slot.lethal_attacker); h.write_u8(slot.lethal_prize_reduction); }
            if ko_bits != 0 {
                h.write_u8(ko_bits);
            }
            h.write_u8(self.cards[slot.root_card as usize].reveal_mask);
            h.write_u16(spec.def_id_of(CardId(slot.root_card)).0);
            let mut cur = slot.evo_head;
            while cur != NONE_U8 {
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
            let mut cur = slot.attach_head;
            while cur != NONE_U8 {
                h.write_u8(self.cards[cur as usize].zone);
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
        }

        h.write_u8(self.header.frame_len);
        for f in self.frames.iter().take(self.header.frame_len as usize) {
            h.write_u16(f.program_id);
            h.write_u16(f.pc);
            h.write_u16(f.actor_incarnation);
            h.write_u16(f.fuel);
            let set=matches!(crate::engine::ResumeTag::from_u8(f.resume_tag),crate::engine::ResumeTag::EndTriggerSet|crate::engine::ResumeTag::EndDiscardSet|crate::engine::ResumeTag::PrivateSelection);
            if set {
                let mut selected:Vec<_>=(0..self.header.card_count).map(CardId).filter(|&id|f.is_pending(id)).map(|c|{
                    let row=self.cards[usize::from(c.0)];
                    (spec.def_id_of(c),row.owner,row.zone,row.host,row.reveal_mask)
                }).collect();
                selected.sort_unstable();
                h.write_u8(selected.len() as u8);
                for (id,owner,zone,host,mask) in selected {h.write_u16(id.0);h.write_bytes(&[owner,zone,host,mask]);}
            } else {for r in f.regs {h.write_u16(r);}}
            if matches!(crate::engine::ResumeTag::from_u8(f.resume_tag),
                crate::engine::ResumeTag::VmExec | crate::engine::ResumeTag::VmConfirmTrigger |
                crate::engine::ResumeTag::DeckSearchHand | crate::engine::ResumeTag::DeckSearchBench) {
                h.write_u16(if f.source_card < self.header.card_count { spec.def_id_of(CardId(f.source_card)).0 } else { u16::MAX });
            }
            h.write_u8(f.actor_seat);
            h.write_u8(f.resume_tag);
            h.write_u8(f.stage);
            if set {h.write_bytes(&f.flags[3..]);}
            else if f.resume_tag==crate::engine::ResumeTag::VmExec as u8 && f.stage==2 && spec.program(crate::ProgramId(f.program_id)).instrs.get(usize::from(f.pc))==Some(&crate::Instr::GuessHiddenStat) {
                let card=CardId(f.flags[4]);
                h.write_bytes(&f.flags[..4]);h.write_u16(spec.def_id_of(card).0);h.write_u8(self.cards[usize::from(card.0)].reveal_mask);h.write_bytes(&f.flags[5..]);
            } else {h.write_bytes(&f.flags);}
        }

        h.write_u8(self.header.effect_len);
        for e in self.effects.iter().take(self.header.effect_len as usize) {
            h.write_u16(e.subject_incarnation);
            h.write_u16(e.expiry_turn);
            h.write_u16(e.param);
            h.write_u8(e.kind);
            h.write_u8(e.subject_seat);
            h.write_u8(e.expiry_phase);
            h.write_u8(e.flags);
            if matches!(EffectKind::from_u8(e.kind), EffectKind::TurnDamageBoost | EffectKind::PreventDamageAndEffectsFromFilter | EffectKind::AttackHistory) { h.write_bytes(&e.reserved[..2]); }
        }

        h.write_u8(self.header.event_len);
        for ev in self.events.iter().take(self.header.event_len as usize) {
            h.write_u16(ev.amount);
            h.write_u16(ev.flags);
            h.write_u8(ev.kind);
            h.write_u8(ev.seat);
            h.write_u8(ev.slot);
        }

        if self.scratch[BENCH_DISCARD_PRIORITY] != 0 {
            h.write_u8(self.scratch[BENCH_DISCARD_PRIORITY]);
        }
        if self.scratch[DECK_MULTISET_KNOWN] != 0 {
            h.write_u8(0xD5);
            h.write_u8(self.scratch[DECK_MULTISET_KNOWN]);
        }
        let deferred_len = self.scratch[0] as usize;
        if deferred_len > 0 {
            h.write_u8(deferred_len as u8);
            let end = (4 + deferred_len * crate::vm::DEFERRED_ENTRY_BYTES).min(SCRATCH_BYTES);
            h.write_bytes(&self.scratch[4..end]);
        }

        h.finish()
    }

    /// Permute all cards hidden from `viewer`, respecting exact viewer-known constraints
    /// (known bottom-of-deck cards, active deck-search multiset, and kept setup opening
    /// hands containing >=1 Basic).
    pub fn clone_with_permuted_hidden(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        perm_seed: u64,
    ) -> Self {
        let mut cloned = self.snapshot();
        let mut ctr = 0u64;
        let opp = viewer.opponent();

        // 1. Viewer's own hidden Deck + Prizes (cards known to viewer, such as
        //    bottom-of-deck peeks, keep `reveal_bit_for(viewer)` and are untouched).
        let search_owner = self.active_deck_search_owner(spec, viewer);
        let viewer_searching_own_deck =
            search_owner == Some(viewer)
                || self.is_vm_deck_split_attach_slot(spec, viewer)
                || self.deck_multiset_known(viewer);
        if viewer_searching_own_deck {
            cloned.permute_hidden_piles(
                spec,
                &[(deck_pile(viewer), Zone::Deck)],
                viewer,
                perm_seed,
                &mut ctr,
            );
            cloned.permute_hidden_piles(
                spec,
                &[(prize_pile(viewer), Zone::Prizes)],
                viewer,
                perm_seed.wrapping_add(3),
                &mut ctr,
            );
        } else {
            cloned.permute_hidden_piles(
                spec,
                &[
                    (deck_pile(viewer), Zone::Deck),
                    (prize_pile(viewer), Zone::Prizes),
                ],
                viewer,
                perm_seed,
                &mut ctr,
            );
        }

        // 2. Opponent's hidden Deck + Hand + Prizes. During setup before opponent
        //    has placed their Active, preserve the constraint that opponent's kept
        //    opening hand contains >=1 Basic creature.
        if search_owner == Some(opp) {
            cloned.permute_hidden_piles(
                spec,
                &[(deck_pile(opp), Zone::Deck)],
                viewer,
                perm_seed.wrapping_add(1),
                &mut ctr,
            );
            cloned.permute_hidden_piles(
                spec,
                &[
                    (hand_pile(opp), Zone::Hand),
                    (prize_pile(opp), Zone::Prizes),
                    (reveal_pile(opp), Zone::TempReveal),
                    (shuffle_buf_pile(opp), Zone::TempReveal),
                ],
                viewer,
                perm_seed.wrapping_add(2),
                &mut ctr,
            );
        } else {
            let guess_species = self.announced_species(spec).filter(|_| self.chooser() == viewer);
            let before_draw = guess_species.is_some().then(|| cloned.snapshot());
            loop {
                cloned.permute_hidden_piles(
                    spec,
                    &[
                        (deck_pile(opp), Zone::Deck),
                        (hand_pile(opp), Zone::Hand),
                        (prize_pile(opp), Zone::Prizes),
                        (reveal_pile(opp), Zone::TempReveal),
                        (shuffle_buf_pile(opp), Zone::TempReveal),
                    ],
                    viewer,
                    perm_seed.wrapping_add(1),
                    &mut ctr,
                );
                if let Some(species) = guess_species {
                    // Condition a uniform concealed deal and a uniformly designated hand
                    // position on the announced species. Includes already-revealed cards.
                    let hand = cloned.piles[hand_pile(opp)];
                    let pos = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, &mut ctr, hand.len.into());
                    let mut chosen = hand.head;
                    for _ in 0..pos { chosen = cloned.cards[chosen as usize].next; }
                    let def = spec.def_of(CardId(chosen));
                    if def.supertype == crate::Supertype::Creature && def.species_id == species {
                        let card = cloned.find_first_in_pile_by_def(spec, hand_pile(opp),def.id).expect("sampled hand card");
                        cloned.top_frame_mut().expect("guess frame").flags[4] = card.0;
                        break;
                    }
                } else {
                    break;
                }
                cloned = before_draw.as_ref().expect("conditional hidden draw").snapshot();
            }
        }
        if cloned.pending_pair_search(spec, opp)
            && let Some(frame) = cloned.top_frame()
            && frame.stage == 2
            && let crate::Instr::SearchDeckPairToHand { first, .. } =
                spec.program(crate::ProgramId(frame.program_id)).instrs[frame.pc as usize]
        {
            let source_species = cloned.vm_source_species(spec);
            let mut defs = [CardDefId(0); MAX_CARDS];
            let mut nd = 0usize;
            let mut cur = cloned.piles[deck_pile(opp)].head;
            while cur != NONE_U8 {
                let c = CardId(cur);
                let def_id = spec.def_id_of(c);
                if spec.def(def_id).matches_in(spec, first, source_species)
                    && !defs[..nd].contains(&def_id)
                {
                    defs[nd] = def_id;
                    nd += 1;
                }
                cur = cloned.cards[cur as usize].next;
            }
            defs[..nd].sort_unstable();
            let choice = keyed_bounded(
                perm_seed.wrapping_add(37),
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                &mut ctr,
                (nd + 1) as u64,
            ) as usize;
            let sampled = if choice == 0 {
                NONE_U8
            } else {
                cloned.deck_search_copy(spec, opp, defs[choice - 1]).0
            };
            cloned.top_frame_mut().expect("vm frame").flags[1] = sampled;
        }
        cloned.sample_group_picks(spec, viewer, perm_seed);
        cloned
    }

    fn permute_hidden_piles(
        &mut self,
        spec: &MatchSpec,
        piles: &[(usize, Zone)],
        viewer: Seat,
        perm_seed: u64,
        ctr: &mut u64,
    ) {
        let held_attachment = self.hidden_attachment_constraint(spec, viewer);
        let mapping = self.arrange_partial_mixed_group(spec, piles, viewer, perm_seed, ctr, held_attachment);
        let group_knowledge = mixed_prizes::GroupKnowledge::for_piles(self, piles, viewer);
        let known_mask = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut has_full_mixed = false;
        for &(pile, _) in piles {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let r = self.cards[cur as usize];
                if (r.reveal_mask & known_mask) == 0
                    && (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                    && !(group_knowledge.owns && (r.reveal_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0)
                    && group_knowledge.full(r.flags)
                {
                    has_full_mixed = true;
                    break;
                }
                cur = r.next;
            }
            if has_full_mixed {
                break;
            }
        }
        let mut hidden = [CardId(0); MAX_CARDS];
        let mut is_prize_pos = [false; MAX_CARDS];
        let mut is_filtered_pick_pos = [false; MAX_CARDS];
        let top_pick_filter = self
            .active_top_deck_pick_filter(spec, viewer.opponent())
            .filter(|&(f, _, _)| f != crate::CardFilter::Any);
        let mut bottom_hidden = [CardId(0); MAX_CARDS];
        let mut bottom_tags = [0u8; MAX_CARDS];
        let mut bottom_pos = [0usize; MAX_CARDS];
        let mut n_bottom = 0usize;
        let mut split_hidden = [CardId(0); MAX_CARDS];
        let mut split_is_hand = [false; MAX_CARDS];
        let mut n_split = 0usize;
        let mut partial_pub = [CardId(0); MAX_CARDS];
        let mut partial_pub_flag = [0u8; MAX_CARDS];
        let mut n_partial_pub = 0usize;
        let mut partial_hid_idx = [0usize; MAX_CARDS];
        let mut partial_hid_flag = [0u8; MAX_CARDS];
        let mut n_partial_hid = 0usize;
        let mut partial_slot_is_hand = [false; MAX_CARDS];
        let mut n_partial_slots = 0usize;
        let mut positions = [(CardId(0), 0u8, 0u8); MAX_CARDS];
        let mut ends = [0; MAX_PILES];
        let mut n = 0;
        let mut n_hidden = 0;
        let opp_hand = hand_pile(viewer.opponent());
        for (i, &(pile, zone)) in piles.iter().enumerate() {
            let pile_len = self.piles[pile].len as usize;
            let filt_start = if pile == opp_hand {
                top_pick_filter.map(|(_, _, picked)| pile_len.saturating_sub(picked))
            } else {
                None
            };
            let mut pos_in_pile = 0usize;
            while let Some(site) = self.pop_pile_front(pile) {
                let is_filt_slot = filt_start.is_some_and(|s| pos_in_pile >= s);
                pos_in_pile += 1;
                let site_shuffled_flag = self.cards[site.0 as usize].flags & FLAG_SHUFFLED_MIXED_POOL;
                let card = mapping.as_ref().map_or(site, |m| m[site.0 as usize]);
                let mask = self.cards[card.0 as usize].reveal_mask;
                let btag =
                    (self.cards[card.0 as usize].flags & !FLAG_SHUFFLED_MIXED_POOL) | site_shuffled_flag;
                let base_btag = btag & !FLAG_SHUFFLED_MIXED_POOL;
                positions[n] = (card, mask, btag);
                n += 1;
                if mask & known_mask == 0 {
                    let is_full_mixed_card = (mask & REVEAL_MIXED_GROUP) != 0
                        && has_full_mixed
                        && !(group_knowledge.owns && (mask & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0);
                    let is_known_bottom = is_full_mixed_card
                        || (matches!(zone, Zone::Deck | Zone::Prizes)
                            && (btag & BOTTOM_GROUP_ID_MASK) != 0
                            && group_knowledge.full_with_mask(mask, btag));
                    let is_public_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (mask & REVEAL_MIXED_GROUP) == 0
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (btag & BOTTOM_GROUP_ID_MASK) != 0
                        && (btag & BOTTOM_GROUP_PUBLIC) != 0
                        && (btag & BOTTOM_GROUP_MEMBER_PUBLIC) == 0;
                    let is_partial_split_pub = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (mask & REVEAL_MIXED_GROUP) == 0
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (base_btag == SPLIT_PARTIAL_PUBLIC
                            || base_btag == SPLIT_PARTIAL_PUBLIC_GROUP);
                    let is_partial_split_hid = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (mask & REVEAL_MIXED_GROUP) == 0
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (base_btag == SPLIT_PARTIAL_HIDDEN
                            || base_btag == SPLIT_PARTIAL_HIDDEN_GROUP);
                    if is_known_bottom {
                        bottom_hidden[n_bottom] = card;
                        bottom_tags[n_bottom] = if is_full_mixed_card {
                            0x80
                        } else {
                            btag & BOTTOM_GROUP_ID_MASK
                        };
                        bottom_pos[n_bottom] = n - 1;
                        n_bottom += 1;
                    } else if is_public_split {
                        split_hidden[n_split] = card;
                        split_is_hand[n_split] = zone == Zone::Hand;
                        n_split += 1;
                    } else if is_partial_split_pub {
                        partial_pub[n_partial_pub] = card;
                        partial_pub_flag[n_partial_pub] = btag;
                        n_partial_pub += 1;
                        partial_slot_is_hand[n_partial_slots] = zone == Zone::Hand;
                        n_partial_slots += 1;
                    } else if is_partial_split_hid {
                        partial_slot_is_hand[n_partial_slots] = zone == Zone::Hand;
                        n_partial_slots += 1;
                        partial_hid_idx[n_partial_hid] = n_hidden;
                        partial_hid_flag[n_partial_hid] = btag;
                        n_partial_hid += 1;
                        hidden[n_hidden] = card;
                        is_prize_pos[n_hidden] = false;
                        n_hidden += 1;
                    } else if matches!(zone, Zone::Deck | Zone::Prizes)
                        && group_knowledge.member(mask, btag)
                    {
                        // Pinned to its contiguous `gid` run during opponent resampling;
                        // handled in the rebuild loop alongside unknown partners from `hidden`.
                    } else {
                        hidden[n_hidden] = card;
                        is_prize_pos[n_hidden] = zone == Zone::Prizes;
                        is_filtered_pick_pos[n_hidden] = is_filt_slot;
                        n_hidden += 1;
                    }
                }
            }
            ends[i] = n;
        }
        if n_split > 1 {
            split_hidden[..n_split].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
            let n_hand_slots = split_is_hand[..n_split].iter().filter(|&&h| h).count();
            if n_hand_slots > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let mut elig = [CardId(0); MAX_CARDS];
                let mut inelig = [CardId(0); MAX_CARDS];
                let (mut ne, mut ni) = (0usize, 0usize);
                for &c in &split_hidden[..n_split] {
                    if spec.def_of(c).matches_in(spec, filter, source_species) {
                        elig[ne] = c;
                        ne += 1;
                    } else {
                        inelig[ni] = c;
                        ni += 1;
                    }
                }
                debug_assert!(ne >= n_hand_slots);
                deterministic_shuffle(
                    &mut elig[..ne],
                    perm_seed.wrapping_add(11),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let mut rest = [CardId(0); MAX_CARDS];
                let mut nr = 0usize;
                for &c in &elig[n_hand_slots..ne] {
                    rest[nr] = c;
                    nr += 1;
                }
                for &c in &inelig[..ni] {
                    rest[nr] = c;
                    nr += 1;
                }
                deterministic_shuffle(
                    &mut rest[..nr],
                    perm_seed.wrapping_add(17),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let (mut hi, mut ri) = (0usize, 0usize);
                for k in 0..n_split {
                    if split_is_hand[k] {
                        split_hidden[k] = elig[hi];
                        hi += 1;
                    } else {
                        split_hidden[k] = rest[ri];
                        ri += 1;
                    }
                }
            } else {
                deterministic_shuffle(
                    &mut split_hidden[..n_split],
                    perm_seed.wrapping_add(11),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
            }
        }
        // Shuffle each physically contiguous bottom-group run strictly within its own boundaries.
        let mut mixed_done = [false; 64];
        let mut run_start = 0usize;
        while run_start < n_bottom {
            let tag = bottom_tags[run_start];
            if tag & 0x80 != 0 {
                let gid = (tag & BOTTOM_GROUP_ID_MASK) as usize;
                if !mixed_done[gid] {
                    let mut members = [CardId(0); MAX_CARDS];
                    let mut length = 0;
                    for i in run_start..n_bottom {
                        if bottom_tags[i] == tag {
                            members[length] = bottom_hidden[i];
                            length += 1;
                        }
                    }
                    members[..length].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
                    let mut mixed_ctr = 0u64;
                    deterministic_shuffle(&mut members[..length], perm_seed.wrapping_add(7),
                        0xDEAD_BEEF, RngDomain::DeckShuffle, &mut mixed_ctr);
                    let mut ordering = members[..length].iter();
                    // Assign non-pool (prize / g_bot) slots before shuffled-pool slots so the
                    // mapping is invariant to which pile the shuffled-pool member currently inhabits.
                    for want_pool in [false, true] {
                        for i in run_start..n_bottom {
                            if bottom_tags[i] == tag
                                && ((positions[bottom_pos[i]].2 & FLAG_SHUFFLED_MIXED_POOL) != 0)
                                    == want_pool
                            {
                                bottom_hidden[i] = *ordering.next().expect("mixed group member");
                            }
                        }
                    }
                    mixed_done[gid] = true;
                }
                run_start += 1;
                continue;
            }
            let mut run_end = run_start + 1;
            while run_end < n_bottom
                && bottom_tags[run_end] == tag
                && bottom_pos[run_end] == bottom_pos[run_end - 1] + 1
            {
                run_end += 1;
            }
            if run_end - run_start > 1 {
                bottom_hidden[run_start..run_end]
                    .sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
                deterministic_shuffle(
                    &mut bottom_hidden[run_start..run_end],
                    perm_seed.wrapping_add(7),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
            }
            run_start = run_end;
        }
        // Concealed pile position (traversal order) that must receive a card
        // matching the held-attachment constraint.
        let held_pos = held_attachment
            .and_then(|(held, ..)| hidden[..n_hidden].iter().position(|&c| c == held));
        // During setup the opponent's concealed roots are Basic draws from the
        // same pool as their concealed piles. Occupancy and incarnations stay put.
        let opp = viewer.opponent();
        let setup_hand = piles
            .iter()
            .position(|&(p, _)| p == hand_pile(opp))
            .filter(|_| {
                matches!(
                    self.phase(),
                    Phase::SetupChooseActive | Phase::SetupChooseBench | Phase::SetupDealPrizes
                ) || (self.phase()==Phase::AwaitChance && self.header.chance_kind==ChanceKind::SetupRedraw as u8 && self.chooser()!=opp) || self.header.prompt_kind == PromptKind::ChooseMulliganDrawCount as u8
            });
        let mut hidden_slots: Vec<_> = seat_slot_range(opp)
            .filter(|&slot| {
                let root = self.board[slot].root_card;
                setup_hand.is_some()
                    && root != NONE_U8
                    && self.cards[root as usize].reveal_mask & known_mask == 0
            })
            .collect();
        // Fill narrower bench positions first. Every eligible bench root is also
        // eligible to start Active, while some Active starters can never start Benched.
        if spec.card_defs.iter().any(|d| d.setup_place_active) {
            hidden_slots.sort_by_key(|&s| is_active_slot(s));
        }
        for &slot in &hidden_slots {
            hidden[n_hidden] = CardId(self.board[slot].root_card);
            n_hidden += 1;
        }
        // Canonical concealed population: equal-information roots sharing a nonce
        // must sample identical worlds regardless of prior concealed traversal order.
        hidden[..n_hidden].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
        for slot in hidden_slots {
            let mut eligible = hidden[..n_hidden]
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    let def = spec.def_of(**c);
                    if is_active_slot(slot) { def.can_start_active() } else { def.is_basic_creature() && !def.enter_only_via_effect }
                });
            let count = eligible.clone().count();
            let choice = keyed_bounded(
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
                count as u64,
            );
            let (index, &card) = eligible
                .nth(choice as usize)
                .expect("concealed Basic");
            n_hidden -= 1;
            hidden.swap(index, n_hidden);
            self.board[slot].root_card = card.0;
            let row = &mut self.cards[card.0 as usize];
            row.zone = Zone::BoardRoot as u8;
            row.host = slot as u8;
            row.next = NONE_U8;
            row.prev = NONE_U8;
            row.reveal_mask = reveal_bit_for(opp);
        }
        let pool = &mut hidden[..n_hidden];
        let is_starred = |c: CardId| {
            let m = self.cards[c.0 as usize].reveal_mask;
            (m & REVEAL_KNOWN_NOT_PRIZE) != 0
                || (self.cards[c.0 as usize].owner == viewer as u8
                    && (m & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0)
        };
        let n_p = is_prize_pos[..n_hidden].iter().filter(|&&p| p).count();
        let n_s_init = pool.iter().filter(|&&c| is_starred(c)).count();
        let n_filt = is_filtered_pick_pos[..n_hidden].iter().filter(|&&f| f).count();
        if n_p > 0 && n_s_init > 0 && n_filt > 0
            && let Some((filter, source_species, _)) = top_pick_filter
        {
            fn binom_u128(n: usize, k: usize) -> u128 {
                if k > n {
                    return 0;
                }
                let k = k.min(n - k);
                let mut acc = 1u128;
                for i in 1..=k {
                    acc = acc * (n - k + i) as u128 / i as u128;
                }
                acc
            }
            let matches_f = |c: CardId| spec.def_of(c).matches_filter_from(filter, source_species);
            let mut u_elig = [CardId(0); MAX_CARDS];
            let mut u_inelig = [CardId(0); MAX_CARDS];
            let mut s_elig = [CardId(0); MAX_CARDS];
            let mut s_inelig = [CardId(0); MAX_CARDS];
            let (mut n_ue, mut n_ui, mut n_se, mut n_si) = (0, 0, 0, 0);
            for &c in pool.iter() {
                match (is_starred(c), matches_f(c)) {
                    (false, true) => { u_elig[n_ue] = c; n_ue += 1; }
                    (false, false) => { u_inelig[n_ui] = c; n_ui += 1; }
                    (true, true) => { s_elig[n_se] = c; n_se += 1; }
                    (true, false) => { s_inelig[n_si] = c; n_si += 1; }
                }
            }
            let x_lo = n_p.saturating_sub(n_ui);
            let x_hi = n_p.min(n_ue).min((n_ue + n_se).saturating_sub(n_filt));
            let mut weights = [0u128; MAX_CARDS];
            let mut total_w = 0u128;
            for (x, slot) in weights.iter_mut().enumerate().take(x_hi + 1).skip(x_lo) {
                let w = binom_u128(n_ue, x)
                    * binom_u128(n_ui, n_p - x)
                    * binom_u128(n_ue - x + n_se, n_filt);
                *slot = w;
                total_w += w;
            }
            let chosen_x = if x_lo == x_hi {
                x_lo
            } else {
                let target = if total_w <= u64::MAX as u128 {
                    keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, total_w as u64)
                        as u128
                } else {
                    let shift = 128 - total_w.leading_zeros();
                    let hi_bits = shift - 64;
                    let hi_bound = 1u64 << hi_bits;
                    loop {
                        let hi = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, hi_bound);
                        let lo = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, u64::MAX);
                        let v = ((hi as u128) << 64) | (lo as u128);
                        if v < total_w {
                            break v;
                        }
                    }
                };
                let mut acc = 0u128;
                let mut res = x_lo;
                for (x, &w) in weights.iter().enumerate().take(x_hi + 1).skip(x_lo) {
                    acc += w;
                    if target < acc {
                        res = x;
                        break;
                    }
                }
                res
            };
            deterministic_shuffle(&mut u_elig[..n_ue], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            deterministic_shuffle(&mut u_inelig[..n_ui], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut prize_cards = [CardId(0); MAX_CARDS];
            let mut np_c = 0usize;
            for &c in &u_elig[..chosen_x] { prize_cards[np_c] = c; np_c += 1; }
            for &c in &u_inelig[..n_p - chosen_x] { prize_cards[np_c] = c; np_c += 1; }
            deterministic_shuffle(&mut prize_cards[..np_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut np_elig = [CardId(0); MAX_CARDS];
            let mut n_npe = 0usize;
            for &c in &u_elig[chosen_x..n_ue] { np_elig[n_npe] = c; n_npe += 1; }
            for &c in &s_elig[..n_se] { np_elig[n_npe] = c; n_npe += 1; }
            deterministic_shuffle(&mut np_elig[..n_npe], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut rest_np = [CardId(0); MAX_CARDS];
            let mut n_rnp = 0usize;
            for &c in &np_elig[n_filt..n_npe] { rest_np[n_rnp] = c; n_rnp += 1; }
            for &c in &u_inelig[n_p - chosen_x..n_ui] { rest_np[n_rnp] = c; n_rnp += 1; }
            for &c in &s_inelig[..n_si] { rest_np[n_rnp] = c; n_rnp += 1; }
            deterministic_shuffle(&mut rest_np[..n_rnp], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let (mut pi, mut fi, mut ri) = (0usize, 0usize, 0usize);
            for h in 0..n_hidden {
                if is_prize_pos[h] {
                    pool[h] = prize_cards[pi];
                    pi += 1;
                } else if is_filtered_pick_pos[h] {
                    pool[h] = np_elig[fi];
                    fi += 1;
                } else {
                    pool[h] = rest_np[ri];
                    ri += 1;
                }
            }
        } else if n_p > 0 && n_s_init > 0 {
            // Exact uniform resampling over valid bijections where starred non-prize
            // cards never enter `Zone::Prizes` (and `held_attachment`, if active, is satisfied).
            let mut starred = [CardId(0); MAX_CARDS];
            let mut unstarred = [CardId(0); MAX_CARDS];
            let (mut n_s, mut n_u) = (0usize, 0usize);
            for &c in pool.iter() {
                if is_starred(c) {
                    starred[n_s] = c;
                    n_s += 1;
                } else {
                    unstarred[n_u] = c;
                    n_u += 1;
                }
            }
            debug_assert!(n_u >= n_p);
            let mut chosen_held: Option<(usize, CardId)> = None;
            if let Some((_, filter, element)) = held_attachment
                && let Some(hpos) = held_pos
            {
                debug_assert!(!is_prize_pos[hpos]);
                let eligible = |card: CardId| {
                    let def = spec.def_of(card);
                    def.matches_in(spec, filter, None) && element.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
                };
                let elig_s = starred[..n_s].iter().copied().filter(|&c| eligible(c)).count();
                let elig_u = unstarred[..n_u].iter().copied().filter(|&c| eligible(c)).count();
                let w_s = n_u as u64;
                let w_u = (n_u - n_p) as u64;
                let total_w = (elig_s as u64) * w_s + (elig_u as u64) * w_u;
                let pick = keyed_bounded(
                    perm_seed,
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                    total_w,
                );
                if pick < (elig_s as u64) * w_s {
                    let nth = (pick / w_s) as usize;
                    let (pos, &card) = starred[..n_s]
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| eligible(**c))
                        .nth(nth)
                        .expect("eligible starred card");
                    starred.copy_within(pos + 1..n_s, pos);
                    n_s -= 1;
                    chosen_held = Some((hpos, card));
                } else {
                    let nth = ((pick - (elig_s as u64) * w_s) / w_u) as usize;
                    let (pos, &card) = unstarred[..n_u]
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| eligible(**c))
                        .nth(nth)
                        .expect("eligible unstarred card");
                    unstarred.copy_within(pos + 1..n_u, pos);
                    n_u -= 1;
                    chosen_held = Some((hpos, card));
                }
            }
            deterministic_shuffle(
                &mut unstarred[..n_u],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            let mut non_prize = [CardId(0); MAX_CARDS];
            let mut n_np = 0usize;
            for &c in &unstarred[n_p..n_u] {
                non_prize[n_np] = c;
                n_np += 1;
            }
            for &c in &starred[..n_s] {
                non_prize[n_np] = c;
                n_np += 1;
            }
            deterministic_shuffle(
                &mut non_prize[..n_np],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            let (mut p_idx, mut np_idx) = (0usize, 0usize);
            for h in 0..n_hidden {
                if let Some((hpos, card)) = chosen_held
                    && h == hpos
                {
                    pool[h] = card;
                } else if is_prize_pos[h] {
                    pool[h] = unstarred[p_idx];
                    p_idx += 1;
                } else {
                    pool[h] = non_prize[np_idx];
                    np_idx += 1;
                }
            }
            debug_assert_eq!(p_idx, n_p);
            debug_assert_eq!(np_idx, n_np);
        } else if let Some((_, filter, element)) = held_attachment
            && let Some(index) = held_pos
        {
            // Sample the constrained position first; uniformly permute everything else.
            let eligible = |card: &CardId| {
                let def = spec.def_of(*card);
                def.matches_in(spec, filter, None) && element.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
            };
            let count = pool.iter().copied().filter(eligible).count();
            let choice = keyed_bounded(
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
                count as u64,
            );
            let (sample, _) = pool
                .iter()
                .enumerate()
                .filter(|(_, card)| eligible(card))
                .nth(choice as usize)
                .expect("held card is eligible");
            pool.swap(sample, n_hidden - 1);
            deterministic_shuffle(
                &mut pool[..n_hidden - 1],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            pool.swap(index, n_hidden - 1);
        } else if n_filt > 0
            && let Some((filter, source_species, _)) = top_pick_filter
        {
            let mut elig = [CardId(0); MAX_CARDS];
            let mut inelig = [CardId(0); MAX_CARDS];
            let (mut ne, mut ni) = (0usize, 0usize);
            for &c in pool.iter() {
                if spec.def_of(c).matches_filter_from(filter, source_species) {
                    elig[ne] = c;
                    ne += 1;
                } else {
                    inelig[ni] = c;
                    ni += 1;
                }
            }
            debug_assert!(ne >= n_filt);
            deterministic_shuffle(&mut elig[..ne], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut rest = [CardId(0); MAX_CARDS];
            let mut nr = 0usize;
            for &c in &elig[n_filt..ne] { rest[nr] = c; nr += 1; }
            for &c in &inelig[..ni] { rest[nr] = c; nr += 1; }
            deterministic_shuffle(&mut rest[..nr], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let (mut fi, mut ri) = (0usize, 0usize);
            for h in 0..n_hidden {
                if is_filtered_pick_pos[h] {
                    pool[h] = elig[fi];
                    fi += 1;
                } else {
                    pool[h] = rest[ri];
                    ri += 1;
                }
            }
        } else {
            deterministic_shuffle(pool, perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
        }

        if let Some(i) = setup_hand.filter(|_| !self.board[active_slot(opp)].is_occupied()) {
            let start = if i == 0 { 0 } else { ends[i - 1] };
            let hand = &positions[start..ends[i]];
            let known_basic = hand.iter().any(|&(card, mask, _)| {
                mask & known_mask != 0 && spec.def_of(card).can_start_active()
            });
            if !known_basic {
                let concealed = |p: &&(CardId, u8, u8)| p.1 & known_mask == 0;
                let offset = positions[..start].iter().filter(concealed).count();
                let length = hand.iter().filter(concealed).count();
                // Condition the uniform permutation on the publicly known keep.
                while !pool[offset..offset + length]
                    .iter()
                    .any(|&c| spec.def_of(c).can_start_active())
                {
                    deterministic_shuffle(
                        pool,
                        perm_seed,
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                    );
                }
            }
        }
        // Assemble partial-public split slots (pinned public members + fresh hidden partners)
        // using the exact hidden indices of the partial-split slots so `is_prize_pos` stays
        // aligned, and ensure enough filter-matching hidden partners are drawn for `Zone::Hand`.
        let mut partial_out = [(CardId(0), 0u8, 0u8); MAX_CARDS];
        if n_partial_slots > 0 {
            let n_hand = partial_slot_is_hand[..n_partial_slots]
                .iter()
                .filter(|&&h| h)
                .count();
            if n_hand > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let matches_f = |c: CardId| spec.def_of(c).matches_filter_from(filter, source_species);
                let pub_elig = partial_pub[..n_partial_pub]
                    .iter()
                    .filter(|&&c| matches_f(c))
                    .count();
                let need_hid_elig = n_hand.saturating_sub(pub_elig);
                let mut cur_hid_elig = partial_hid_idx[..n_partial_hid]
                    .iter()
                    .filter(|&&idx| matches_f(hidden[idx]))
                    .count();
                while cur_hid_elig < need_hid_elig {
                    let Some(j) = (0..n_partial_hid)
                        .find(|&j| !matches_f(hidden[partial_hid_idx[j]]))
                    else {
                        break;
                    };
                    let p_idx = partial_hid_idx[j];
                    let mut p_starred = is_starred(hidden[p_idx]);
                    let mut swap_cands = [0usize; MAX_CARDS];
                    let mut n_sc = 0usize;
                    for q in 0..n_hidden {
                        if partial_hid_idx[..n_partial_hid].contains(&q) || Some(q) == held_pos {
                            continue;
                        }
                        if matches_f(hidden[q]) && (!is_prize_pos[q] || !p_starred) {
                            swap_cands[n_sc] = q;
                            n_sc += 1;
                        }
                    }
                    if n_sc == 0 && p_starred {
                        // All remaining eligible cards sit in prizes while `p_idx` holds a starred
                        // card. Swap `p_idx` with an unstarred non-prize card first so prizes stay unstarred.
                        if let Some(r) = (0..n_hidden).find(|&r| {
                            !is_prize_pos[r]
                                && !is_starred(hidden[r])
                                && !partial_hid_idx[..n_partial_hid].contains(&r)
                                && Some(r) != held_pos
                        }) {
                            hidden.swap(p_idx, r);
                            p_starred = false;
                            for q in 0..n_hidden {
                                if partial_hid_idx[..n_partial_hid].contains(&q)
                                    || Some(q) == held_pos
                                {
                                    continue;
                                }
                                if matches_f(hidden[q]) && (!is_prize_pos[q] || !p_starred) {
                                    swap_cands[n_sc] = q;
                                    n_sc += 1;
                                }
                            }
                        }
                    }
                    debug_assert!(n_sc > 0, "must have eligible hidden partner for partial split");
                    let pick = keyed_bounded(
                        perm_seed.wrapping_add(29),
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                        n_sc as u64,
                    ) as usize;
                    hidden.swap(p_idx, swap_cands[pick]);
                    cur_hid_elig += 1;
                }
            }
            let mut members = [(CardId(0), 0u8, 0u8); MAX_CARDS];
            let mut nm = 0usize;
            for j in 0..n_partial_pub {
                let c = partial_pub[j];
                let m = self.cards[c.0 as usize].reveal_mask;
                members[nm] = (c, m, partial_pub_flag[j]);
                nm += 1;
            }
            let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
            let opp_mask = reveal_bit_for(viewer.opponent());
            for j in 0..n_partial_hid {
                let c = hidden[partial_hid_idx[j]];
                let keep_np = self.cards[c.0 as usize].reveal_mask & strip_bits;
                members[nm] = (c, opp_mask | keep_np, partial_hid_flag[j]);
                nm += 1;
            }
            members[..nm].sort_unstable_by_key(|&(c, _, _)| (spec.def_id_of(c), c.0));
            if n_hand > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let mut elig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let mut inelig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let (mut ne, mut ni) = (0usize, 0usize);
                for &entry in &members[..nm] {
                    if spec
                        .def_of(entry.0)
                        .matches_in(spec, filter, source_species)
                    {
                        elig[ne] = entry;
                        ne += 1;
                    } else {
                        inelig[ni] = entry;
                        ni += 1;
                    }
                }
                debug_assert!(ne >= n_hand);
                deterministic_shuffle(
                    &mut elig[..ne],
                    perm_seed.wrapping_add(19),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let mut rest = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let mut nr = 0usize;
                for &e in &elig[n_hand..ne] {
                    rest[nr] = e;
                    nr += 1;
                }
                for &e in &inelig[..ni] {
                    rest[nr] = e;
                    nr += 1;
                }
                deterministic_shuffle(
                    &mut rest[..nr],
                    perm_seed.wrapping_add(23),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let (mut hi, mut ri) = (0usize, 0usize);
                for k in 0..n_partial_slots {
                    if partial_slot_is_hand[k] {
                        partial_out[k] = elig[hi];
                        hi += 1;
                    } else {
                        partial_out[k] = rest[ri];
                        ri += 1;
                    }
                }
            } else {
                deterministic_shuffle(
                    &mut members[..nm],
                    perm_seed.wrapping_add(19),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                partial_out[..nm].copy_from_slice(&members[..nm]);
            }
        }
        let mut replacements = hidden[..n_hidden].iter();
        let mut bottom_replacements = bottom_hidden[..n_bottom].iter();
        let mut split_replacements = split_hidden[..n_split].iter();
        let mut partial_replacements = partial_out[..n_partial_slots].iter();
        let mut start = 0;
        for (i, &(pile, zone)) in piles.iter().enumerate() {
            let mut idx = start;
            let end = ends[i];
            while idx < end {
                let (original, mask, bgroup) = positions[idx];
                let gid = bgroup & BOTTOM_GROUP_ID_MASK;
                if matches!(zone, Zone::Deck | Zone::Prizes)
                    && mask & known_mask == 0
                    && ((mask & REVEAL_MIXED_GROUP) == 0 || has_full_mixed)
                    && gid != 0
                    && !group_knowledge.full(bgroup)
                {
                    let mut run_end = idx + 1;
                    let mut has_member_pub =
                        (mask & REVEAL_MIXED_GROUP) == 0 && group_knowledge.member(mask, bgroup);
                    while run_end < end {
                        let (_, m2, bg2) = positions[run_end];
                        if (m2 & known_mask) != 0
                            || (bg2 & BOTTOM_GROUP_ID_MASK) != gid
                            || group_knowledge.full(bg2)
                        {
                            break;
                        }
                        if (m2 & REVEAL_MIXED_GROUP) == 0 && group_knowledge.member(m2, bg2) {
                            has_member_pub = true;
                        }
                        run_end += 1;
                    }
                    if has_member_pub {
                        let run_len = run_end - idx;
                        let mut run_cards = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                        let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
                        for (k, &(orig_c, orig_m, orig_bg)) in
                            positions[idx..run_end].iter().enumerate()
                        {
                            if (orig_m & REVEAL_MIXED_GROUP) != 0 && has_full_mixed {
                                let c = *bottom_replacements
                                    .next()
                                    .expect("one replacement per mixed-group position");
                                run_cards[k] = (c, orig_m, orig_bg);
                            } else if group_knowledge.member(orig_m, orig_bg) {
                                let c_mask = self.cards[orig_c.0 as usize].reveal_mask;
                                run_cards[k] = (orig_c, c_mask, orig_bg);
                            } else {
                                let c = *replacements
                                    .next()
                                    .expect("one replacement per hidden position");
                                let keep_not_prize = self.cards[c.0 as usize].reveal_mask
                                    & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                                run_cards[k] = (c, (orig_m & !strip_bits) | keep_not_prize, gid);
                            }
                        }
                        if run_len > 1 {
                            run_cards[..run_len]
                                .sort_unstable_by_key(|&(c, _, _)| (spec.def_id_of(c), c.0));
                            deterministic_shuffle(
                                &mut run_cards[..run_len],
                                perm_seed.wrapping_add(13),
                                0xDEAD_BEEF,
                                RngDomain::DeckShuffle,
                                ctr,
                            );
                        }
                        for &(card, out_mask, out_group) in &run_cards[..run_len] {
                            self.cards[card.0 as usize].flags = out_group;
                            self.push_pile_back(pile, card, zone, out_mask);
                            if zone == Zone::Prizes { self.cards[card.0 as usize].flags = out_group; }
                        }
                        idx = run_end;
                        continue;
                    }
                }
                let (card, out_mask, out_group) = if mask & known_mask == 0 {
                    let is_full_mixed_card = (mask & REVEAL_MIXED_GROUP) != 0
                        && has_full_mixed
                        && !(group_knowledge.owns && (mask & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0);
                    let is_known_bottom = is_full_mixed_card
                        || (matches!(zone, Zone::Deck | Zone::Prizes)
                            && gid != 0
                            && group_knowledge.full_with_mask(mask, bgroup));
                    let is_public_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (mask & REVEAL_MIXED_GROUP) == 0
                        && self.cards[original.0 as usize].owner != viewer as u8
                        && gid != 0
                        && (bgroup & BOTTOM_GROUP_PUBLIC) != 0
                        && (bgroup & BOTTOM_GROUP_MEMBER_PUBLIC) == 0;
                    let base_bgroup = bgroup & !FLAG_SHUFFLED_MIXED_POOL;
                    let is_partial_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (mask & REVEAL_MIXED_GROUP) == 0
                        && self.cards[original.0 as usize].owner != viewer as u8
                        && (base_bgroup == SPLIT_PARTIAL_PUBLIC
                            || base_bgroup == SPLIT_PARTIAL_PUBLIC_GROUP
                            || base_bgroup == SPLIT_PARTIAL_HIDDEN
                            || base_bgroup == SPLIT_PARTIAL_HIDDEN_GROUP);
                    if mask & REVEAL_MIXED_GROUP != 0
                        && group_knowledge.member(mask, bgroup)
                        && !is_known_bottom
                    {
                        (original, mask, bgroup)
                    } else if is_known_bottom {
                        let c = *bottom_replacements
                            .next()
                            .expect("one replacement per known-bottom position");
                        if is_full_mixed_card {
                            (c, mask, bgroup)
                        } else {
                            let c_mask = self.cards[c.0 as usize].reveal_mask;
                            let c_flags = self.cards[c.0 as usize].flags;
                            (c, c_mask, c_flags)
                        }
                    } else if is_public_split {
                        let c = *split_replacements
                            .next()
                            .expect("one replacement per public-split position");
                        let c_mask = self.cards[c.0 as usize].reveal_mask;
                        let c_flags = self.cards[c.0 as usize].flags;
                        (c, c_mask, c_flags)
                    } else if is_partial_split {
                        if base_bgroup == SPLIT_PARTIAL_HIDDEN
                            || base_bgroup == SPLIT_PARTIAL_HIDDEN_GROUP
                        {
                            let _ = replacements.next();
                        }
                        *partial_replacements
                            .next()
                            .expect("one replacement per partial-split position")
                    } else {
                        let c = *replacements
                            .next()
                            .expect("one replacement per hidden position");
                        let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
                        let keep_not_prize = self.cards[c.0 as usize].reveal_mask
                            & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                        let orig_shuf = self.cards[c.0 as usize].flags & FLAG_SHUFFLED_MIXED_POOL;
                        let shuf_bit = if zone == Zone::Prizes {
                            bgroup & FLAG_SHUFFLED_MIXED_POOL
                        } else if keep_not_prize != 0
                            || (mask & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE)) != 0
                        {
                            orig_shuf
                        } else {
                            bgroup & FLAG_SHUFFLED_MIXED_POOL
                        };
                        let group = if mask & REVEAL_MIXED_GROUP != 0 {
                            gid | shuf_bit
                        } else {
                            shuf_bit
                        };
                        (c, (mask & !strip_bits) | keep_not_prize, group)
                    }
                } else {
                    (original, mask, bgroup)
                };
                let mask = if (out_group & !FLAG_SHUFFLED_MIXED_POOL) == 0 {
                    out_mask & !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN)
                } else {
                    out_mask
                };
                // Clear transient flags before push so `push_pile_back` does not inherit stale card state.
                self.cards[card.0 as usize].flags = 0;
                self.cards[card.0 as usize].reveal_mask &=
                    !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                self.push_pile_back(pile, card, zone, mask);
                self.cards[card.0 as usize].flags =
                    if matches!(zone, Zone::Deck | Zone::Prizes | Zone::Hand | Zone::TempReveal) {
                        out_group
                    } else {
                        0
                    };
                idx += 1;
            }
            start = end;
        }
        // Uniformly permute cards that belong to an active shuffled-deck mixed pool across
        // all `FLAG_SHUFFLED_MIXED_POOL` slots (Deck, Hand, TempReveal, ShuffleBuf, and new Prizes).
        let owner = if group_knowledge.owns {
            viewer
        } else {
            viewer.opponent()
        };
        if self.mixed_deck_shuffled(owner) {
            // Canonically shuffle any contiguous retained `g_bot` run containing a non-pool mixed
            // card for both owner and opponent so internal run order never depends on hidden history.
            if piles.iter().any(|&(p, _)| p == deck_pile(owner)) {
                let mut d_all = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let mut nd = 0usize;
                while let Some(c) = self.pop_pile_front(deck_pile(owner)) {
                    let r = self.cards[c.0 as usize];
                    d_all[nd] = (c, r.reveal_mask, r.flags);
                    nd += 1;
                }
                let mut i = 0usize;
                let mut gbot_ctr = 0u64;
                while i < nd {
                    let gid = d_all[i].2 & BOTTOM_GROUP_ID_MASK;
                    if (d_all[i].1 & known_mask) == 0
                        && (d_all[i].2 & FLAG_SHUFFLED_MIXED_POOL) == 0
                        && gid != 0
                    {
                        let mut j = i + 1;
                        while j < nd
                            && (d_all[j].1 & known_mask) == 0
                            && (d_all[j].2 & FLAG_SHUFFLED_MIXED_POOL) == 0
                            && (d_all[j].2 & BOTTOM_GROUP_ID_MASK) == gid
                        {
                            j += 1;
                        }
                        let has_gbot_mixed = d_all[i..j].iter().any(|&(_, m, f)| {
                            (m & REVEAL_MIXED_GROUP) != 0
                                && (f & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                        });
                        if has_gbot_mixed && j - i > 1 {
                            d_all[i..j].sort_unstable_by_key(|&(c, _, _)| (spec.def_id_of(c), c.0));
                            deterministic_shuffle(
                                &mut d_all[i..j],
                                perm_seed.wrapping_add(39),
                                0xDEAD_BEEF,
                                RngDomain::DeckShuffle,
                                &mut gbot_ctr,
                            );
                        }
                        i = j;
                    } else {
                        i += 1;
                    }
                }
                for &(c, m, f) in &d_all[..nd] {
                    self.cards[c.0 as usize].flags = 0;
                    self.cards[c.0 as usize].reveal_mask &=
                        !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                    self.push_pile_back(deck_pile(owner), c, Zone::Deck, m);
                    self.cards[c.0 as usize].flags = f;
                }
            }
            let mut pool_cards = [(CardId(0), 0u8, 0u8); MAX_CARDS];
            let mut n_pool = 0usize;
            let mut pile_bufs = [[(CardId(0), 0u8, 0u8); MAX_CARDS]; 5];
            let mut pile_lens = [0usize; 5];
            let mut slot_marks = [[false; MAX_CARDS]; 5];
            let mut slot_filtered = [[false; MAX_CARDS]; 5];
            let target_piles = [
                (deck_pile(owner), Zone::Deck),
                (hand_pile(owner), Zone::Hand),
                (reveal_pile(owner), Zone::TempReveal),
                (shuffle_buf_pile(owner), Zone::TempReveal),
                (prize_pile(owner), Zone::Prizes),
            ];
            let mut present = [false; 5];
            for (pi, &(tp, _)) in target_piles.iter().enumerate() {
                if !piles.iter().any(|&(p, _)| p == tp) {
                    continue;
                }
                present[pi] = true;
                while let Some(c) = self.pop_pile_front(tp) {
                    let r = self.cards[c.0 as usize];
                    let entry = (c, r.reveal_mask, r.flags);
                    let pos = pile_lens[pi];
                    pile_bufs[pi][pos] = entry;
                    let is_owner_bottom = group_knowledge.owns
                        && (r.flags & BOTTOM_GROUP_ID_MASK) != 0
                        && group_knowledge.full(r.flags)
                        && ((r.reveal_mask & REVEAL_MIXED_GROUP) == 0
                            || (r.reveal_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0);
                    if (r.reveal_mask & known_mask) == 0
                        && (r.flags & FLAG_SHUFFLED_MIXED_POOL) != 0
                        && !is_owner_bottom
                    {
                        slot_marks[pi][pos] = true;
                        pool_cards[n_pool] = entry;
                        n_pool += 1;
                    }
                    pile_lens[pi] += 1;
                }
            }
            let mut n_req = 0usize;
            let pool_pick_filter = if viewer != owner {
                top_pick_filter
            } else {
                None
            };
            if let Some((_, _, picked)) = pool_pick_filter
                && present[1]
            {
                let start = pile_lens[1].saturating_sub(picked);
                for pos in start..pile_lens[1] {
                    if slot_marks[1][pos] {
                        slot_filtered[1][pos] = true;
                        n_req += 1;
                    }
                }
            }
            if n_pool > 1 {
                pool_cards[..n_pool].sort_unstable_by_key(|&(c, m, _)| {
                    (spec.def_id_of(c), (m & REVEAL_MIXED_GROUP) != 0, c.0)
                });
                if n_req > 0
                    && let Some((filter, source_species, _)) = pool_pick_filter
                {
                    let mut elig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let mut inelig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let (mut ne, mut ni) = (0usize, 0usize);
                    for &entry in &pool_cards[..n_pool] {
                        if spec
                            .def_of(entry.0)
                            .matches_filter_from(filter, source_species)
                        {
                            elig[ne] = entry;
                            ne += 1;
                        } else {
                            inelig[ni] = entry;
                            ni += 1;
                        }
                    }
                    debug_assert!(ne >= n_req);
                    deterministic_shuffle(
                        &mut elig[..ne],
                        perm_seed.wrapping_add(31),
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                    );
                    let mut rest = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let mut nr = 0usize;
                    for &e in &elig[n_req..ne] {
                        rest[nr] = e;
                        nr += 1;
                    }
                    for &e in &inelig[..ni] {
                        rest[nr] = e;
                        nr += 1;
                    }
                    deterministic_shuffle(
                        &mut rest[..nr],
                        perm_seed.wrapping_add(33),
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                    );
                    let (mut fi, mut ri) = (0usize, 0usize);
                    for pi in 0..5 {
                        if !present[pi] {
                            continue;
                        }
                        for pos in 0..pile_lens[pi] {
                            if slot_filtered[pi][pos] {
                                pile_bufs[pi][pos] = elig[fi];
                                fi += 1;
                            } else if slot_marks[pi][pos] {
                                pile_bufs[pi][pos] = rest[ri];
                                ri += 1;
                            }
                        }
                    }
                } else {
                    let mut pool_ctr = 0u64;
                    deterministic_shuffle(
                        &mut pool_cards[..n_pool],
                        perm_seed.wrapping_add(31),
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        &mut pool_ctr,
                    );
                    let mut pk = 0usize;
                    for pi in 0..5 {
                        if !present[pi] {
                            continue;
                        }
                        for pos in 0..pile_lens[pi] {
                            if slot_marks[pi][pos] {
                                pile_bufs[pi][pos] = pool_cards[pk];
                                pk += 1;
                            }
                        }
                    }
                }
            }
            let owner_bit = reveal_bit_for(owner);
            for (pi, &(tp, tz)) in target_piles.iter().enumerate() {
                if !present[pi] {
                    continue;
                }
                for (pos, &(c, m, f)) in pile_bufs[pi][..pile_lens[pi]].iter().enumerate() {
                    let out_m = if slot_marks[pi][pos] {
                        match tz {
                            Zone::Hand | Zone::TempReveal => m | owner_bit,
                            Zone::Deck => m & !owner_bit,
                            Zone::Prizes => {
                                m & !(owner_bit
                                    | REVEAL_KNOWN_NOT_PRIZE
                                    | REVEAL_OWNER_KNOWN_NOT_PRIZE)
                            }
                            _ => m,
                        }
                    } else {
                        m
                    };
                    self.cards[c.0 as usize].flags = 0;
                    self.cards[c.0 as usize].reveal_mask &=
                        !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                    self.push_pile_back(tp, c, tz, out_m);
                    self.cards[c.0 as usize].flags = f;
                }
            }
            // After a post-redeal deck shuffle dissolves g_bot, uniformly permute unknown deck
            // cards within `deck_pile(owner)` so non-pool g_bot members have no fixed position.
            if present[0] {
                let mut has_gbot_mixed = false;
                let mut has_non_mixed_group = false;
                let mut cur = self.piles[deck_pile(owner)].head;
                while cur != NONE_U8 {
                    let r = self.cards[cur as usize];
                    if (r.reveal_mask & REVEAL_MIXED_GROUP) != 0
                        && (r.flags & FLAG_SHUFFLED_MIXED_POOL) == 0
                        && (r.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                    {
                        has_gbot_mixed = true;
                    } else if (r.reveal_mask & REVEAL_MIXED_GROUP) == 0
                        && (r.flags & BOTTOM_GROUP_ID_MASK) != 0
                    {
                        has_non_mixed_group = true;
                    }
                    cur = r.next;
                }
                if has_gbot_mixed && !has_non_mixed_group {
                    let mut all_d = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let mut unk_d = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let mut is_unk = [false; MAX_CARDS];
                    let (mut nd, mut nu) = (0usize, 0usize);
                    while let Some(c) = self.pop_pile_front(deck_pile(owner)) {
                        let r = self.cards[c.0 as usize];
                        let entry = (c, r.reveal_mask, r.flags);
                        all_d[nd] = entry;
                        if (r.reveal_mask & known_mask) == 0 {
                            is_unk[nd] = true;
                            unk_d[nu] = entry;
                            nu += 1;
                        }
                        nd += 1;
                    }
                    if nu > 1 {
                        unk_d[..nu].sort_unstable_by_key(|&(c, m, _)| {
                            (spec.def_id_of(c), (m & REVEAL_MIXED_GROUP) != 0, c.0)
                        });
                        let mut deck_ctr = 0u64;
                        deterministic_shuffle(
                            &mut unk_d[..nu],
                            perm_seed.wrapping_add(35),
                            0xDEAD_BEEF,
                            RngDomain::DeckShuffle,
                            &mut deck_ctr,
                        );
                        let mut uk = 0usize;
                        for pos in 0..nd {
                            if is_unk[pos] {
                                all_d[pos] = unk_d[uk];
                                uk += 1;
                            }
                        }
                    }
                    for &(c, m, f) in &all_d[..nd] {
                        self.cards[c.0 as usize].flags = 0;
                        self.cards[c.0 as usize].reveal_mask &=
                            !(REVEAL_MIXED_GROUP | REVEAL_OWNER_GROUP_UNKNOWN);
                        self.push_pile_back(deck_pile(owner), c, Zone::Deck, m);
                        self.cards[c.0 as usize].flags = f;
                    }
                }
            }
        }
    }

    pub(crate) fn find_first_in_pile_by_def(
        &self,
        spec: &MatchSpec,
        pile_idx: usize,
        def_id: CardDefId,
    ) -> Option<CardId> {
        // Prefer publicly revealed copies first so playing/discarding a CardDefId from hand
        // never leaks whether a concealed duplicate sits earlier in the hand's linked list.
        let mut fallback = None;
        let mut cur = self.piles[pile_idx].head;
        while cur != NONE_U8 {
            let cid = CardId(cur);
            if spec.def_id_of(cid) == def_id {
                if self.cards[cur as usize].reveal_mask & REVEAL_PUBLIC != 0 {
                    return Some(cid);
                }
                if fallback.is_none() {
                    fallback = Some(cid);
                }
            }
            cur = self.cards[cur as usize].next;
        }
        fallback
    }

    pub(crate) fn find_attached_energy_on_slot(&self, slot: usize) -> Option<CardId> {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8 {
                return Some(CardId(cur));
            }
            cur = self.cards[cur as usize].next;
        }
        None
    }

    pub(crate) fn slot_has_attached_energy(
        &self,
        spec: &MatchSpec,
        slot: usize,
        special_only: bool,
    ) -> bool {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                && (!special_only
                    || spec.def_of(CardId(cur)).energy_kind == Some(EnergyKind::Special))
            {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }
}

impl Seat {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        if v == 0 { Self::P0 } else { Self::P1 }
    }
}

impl Phase {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::SetupOpening,
            1 => Self::SetupChooseActive,
            2 => Self::SetupChooseBench,
            3 => Self::SetupDealPrizes,
            4 => Self::TurnStartDraw,
            5 => Self::Main,
            6 => Self::AwaitPrompt,
            7 => Self::AwaitChance,
            8 => Self::Checkup,
            _ => Self::Terminal,
        }
    }
}

impl PromptKind {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::SetupActive,
            2 => Self::SetupBench,
            3 => Self::MainAction,
            4 => Self::PromoteBenched,
            5 => Self::ChooseOpponentBenchSwitch,
            6 => Self::ChooseOwnBenchSwitch,
            7 => Self::ChooseDeckSearchCard,
            8 => Self::ChooseTopDeckKeep,
            9 => Self::ChooseBenchSnipeTarget,
            10 => Self::ChooseBenchCounterTarget,
            11 => Self::ChooseOpponentEnergyDiscard,
            12 => Self::ChooseOpponentEnergyCard,
            13 => Self::ChooseRetreatEnergy,
            14 => Self::ChooseMulliganDrawCount,
            15 => Self::ChoosePrizeSlot,
            16 => Self::VmChooseSlot,
            17 => Self::VmChooseCardDef,
            18 => Self::VmChooseCount,
            19 => Self::VmConfirmTrigger,
            20 => Self::DiscardExcessBench,
            21 => Self::ChooseEndEffect,
            22 => Self::ChooseTrigger,
            _ => Self::None,
        }
    }
}

impl ChanceKind {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::SetupShuffleAndDeal,
            2 => Self::CoinFlipAttackBonus,
            3 => Self::CoinFlipConfusedAttack,
            4 => Self::CoinFlipHammer,
            5 => Self::ShuffleDeck,
            6 => Self::CheckupBurnFlip,
            7 => Self::CheckupSleepFlip,
            8 => Self::VmCoinFlip,
            9 => Self::ShuffleHandToBottom,
            10 => Self::VmRandomHandDiscard,
            11 => Self::ShufflePrizesToBottom,
            12 => Self::SetupRedraw,
            13 => Self::DamagePreventCoin,
            14 => Self::KoSurviveCoin,
            15 => Self::TargetHitCoin,
            _ => Self::None,
        }
    }
}

pub(crate) struct FnvHasher(u64);

impl FnvHasher {
    pub(crate) const fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }
    #[inline]
    pub(crate) fn write_u8(&mut self, b: u8) {
        self.0 ^= b as u64;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
    }
    #[inline]
    pub(crate) fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub(crate) fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u8(b);
        }
    }
    #[inline]
    pub(crate) const fn finish(self) -> u64 {
        self.0
    }
}

impl std::hash::Hasher for FnvHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.write_bytes(bytes);
    }
    fn finish(&self) -> u64 {
        self.0
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
    fn write_isize(&mut self, value: isize) {
        self.write_u64(value as i64 as u64);
    }
    fn write_u16(&mut self, value: u16) {
        self.write_bytes(&value.to_le_bytes());
    }
    fn write_u32(&mut self, value: u32) {
        self.write_bytes(&value.to_le_bytes());
    }
    fn write_u64(&mut self, value: u64) {
        self.write_bytes(&value.to_le_bytes());
    }
}

// ---------------------------------------------------------------------------
// M1 env hooks: read-only observation accessors, CTDE privileged bags, and
// settled main-phase reconstruction. Appended so the 2,816 B layout and every
// existing contract above stay untouched.
// ---------------------------------------------------------------------------

/// Public, IP-free descriptor of one lasting effect (board-slot addressed, never
/// incarnation or physical-card addressed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SettledEffect {
    pub kind: EffectKind,
    pub subject_seat: Seat,
    /// `None` = seat-wide effect; `Some(slot)` = bound to the creature on `slot`.
    pub subject_slot: Option<u8>,
    pub expiry_turn: u16,
    pub expiry_phase: Phase,
    pub param: u16,
    /// Auxiliary 16-bit payload (e.g. defining instruction PC for `TurnDamageBoost`).
    pub extra: u16,
    /// Board slot of the creature that created the effect, when still in play.
    pub source_slot: Option<u8>,
}

/// One board slot of a settled main-phase snapshot. Cards are `(CardDefId, ext_id)`
/// pairs; `under_evolutions` lists the evolution chain most-recent-first (the same
/// order `BoardSlotView::under_evolutions` reports).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettledBoardSlot<'a> {
    pub root: Option<(CardDefId, i32)>,
    pub under_evolutions: &'a [(CardDefId, i32)],
    pub attached_energy: &'a [(CardDefId, i32)],
    pub attached_tools: &'a [(CardDefId, i32)],
    pub damage: u16,
    pub special_conditions: u8,
    pub turn_entered: u16,
    pub ability_used_mask: u8,
    pub moved_to_active_this_turn: bool,
    pub cant_evolve_this_turn: bool,
}

/// Public KO history, indexed by the seat that lost the creatures. During that
/// seat's turn this covers the preceding opponent turn. During the opponent's
/// turn it accumulates KOs so far. Checkup is excluded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettledMainHistory {
    pub ko_by_attack: [bool; 2],
    pub ko_traits: [u32; 2],
    pub ko_attack_traits: [u32; 2],
    pub played_supporter_traits: u32,
}

/// Complete settled main-phase position (no pending prompt, frame, or chance node).
/// Per-seat arrays are indexed by `Seat as usize`; `deck` is ordered top-first.
#[derive(Debug, Clone, Copy)]
pub struct SettledMainSnapshot<'a> {
    pub run_seed: u64,
    pub episode_id: u64,
    pub turn: u16,
    pub first_seat: Seat,
    pub active_seat: Seat,
    pub flags: [u8; 2],
    pub bench_limit: [u8; 2],
    pub ability_group_used: [u32; 2],
    pub effects: &'a [SettledEffect],
    pub stadium: Option<(CardDefId, i32, Seat)>,
    /// Second half of a combined 2-card Stadium in play (owned by the same seat as `stadium`).
    pub stadium_partner: Option<(CardDefId, i32)>,
    /// True when the active player is inside a post-first-attack bonus attack window
    /// (`AllowSecondAttackWhileConditionShieldStadium`: only `Attack` and `EndTurn` are legal).
    pub second_attack_only: bool,
    pub board_slots: &'a [SettledBoardSlot<'a>; MAX_BOARD_SLOTS],
    pub hand: [&'a [(CardDefId, i32)]; 2],
    pub discard: [&'a [(CardDefId, i32)]; 2],
    pub lost: [&'a [(CardDefId, i32)]; 2],
    pub deck: [&'a [(CardDefId, i32)]; 2],
    pub prizes: [&'a [(CardDefId, i32)]; 2],
}

/// Assigns physical `CardId`s by matching `(owner, def_id)` against unused
/// `spec.card_to_def` entries of the owner's half, recording each `ext_id`.
struct SettledCardAllocator {
    used: [bool; MAX_CARDS],
    ext_ids: [i32; MAX_CARDS],
    per_seat: usize,
}

impl SettledCardAllocator {
    fn take(
        &mut self,
        spec: &MatchSpec,
        owner: Seat,
        card: (CardDefId, i32),
    ) -> Result<CardId, InvariantError> {
        let base = owner as usize * self.per_seat;
        for id in base..base + self.per_seat {
            if !self.used[id] && spec.card_to_def[id] == card.0 {
                self.used[id] = true;
                self.ext_ids[id] = card.1;
                return Ok(CardId(id as u8));
            }
        }
        Err(InvariantError::CapacityOutOfBounds(
            "settled card multiset does not match MatchSpec::card_to_def",
        ))
    }
}

const SETTLED_PUBLIC: u8 = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;

type SettledPile<'a> = &'a [(CardDefId, i32)];

impl MatchState {
    /// Per-seat turn flags (`SEAT_FLAG_*`).
    pub fn seat_flags(&self, seat: Seat) -> u8 {
        self.header.flags[seat as usize]
    }

    /// Current Bench capacity of `seat`.
    pub fn bench_limit(&self, seat: Seat) -> u8 {
        self.header.bench_limit[seat as usize]
    }

    /// Stadium in play as `(definition, owner)`.
    pub fn stadium(&self, spec: &MatchSpec) -> Option<(CardDefId, Seat)> {
        (self.header.stadium_card != NONE_U8).then(|| {
            (
                spec.def_id_of(CardId(self.header.stadium_card)),
                Seat::from_u8(self.header.stadium_owner),
            )
        })
    }

    /// Second half of a combined 2-card Stadium in play, if any.
    pub fn stadium_partner(&self, spec: &MatchSpec) -> Option<CardDefId> {
        if self.header.stadium_card == NONE_U8 {
            return None;
        }
        let next = self.cards[self.header.stadium_card as usize].next;
        (next != NONE_U8).then(|| spec.def_id_of(CardId(next)))
    }

    /// Current prompt kind (`PromptKind::None` outside decisions).
    pub fn prompt_kind(&self) -> PromptKind {
        PromptKind::from_u8(self.header.prompt_kind)
    }

    /// Publicly announced VM prompt substage and source/destination slots
    /// (identical to `PlayerView::prompt_context`).
    pub fn prompt_context(&self, spec: &MatchSpec) -> Option<[u8; 3]> {
        self.vm_prompt_context(spec)
    }

    /// Named once-per-turn ability group bits used by `seat` this turn.
    pub fn ability_group_used(&self, seat: Seat) -> u32 {
        self.ability_group_used[seat as usize]
    }

    /// Public KO evidence captured for both seats.
    pub(crate) fn played_supporter_traits(&self) -> u32 {
        u32::from_le_bytes(std::array::from_fn(|i| self.piles[i].flags))
    }

    pub(crate) fn set_played_supporter_traits(&mut self, traits: u32) {
        for (pile, byte) in self.piles.iter_mut().zip(traits.to_le_bytes()) {
            pile.flags = byte;
        }
    }

    pub fn settled_main_history(&self) -> SettledMainHistory {
        SettledMainHistory {
            ko_by_attack: self.header.ko_by_attack,
            ko_traits: self.ko_traits,
            played_supporter_traits: self.played_supporter_traits(),
            ko_attack_traits: self.ko_attack_traits,
        }
    }

    /// Public per-copy ability usage on an occupied board slot.
    pub fn slot_ability_used_mask(&self, slot: usize) -> Option<u8> {
        self.board.get(slot).filter(|s| s.is_occupied()).map(|s| s.ability_used_mask)
    }

    /// Public view of every active lasting effect, slot-addressed.
    pub fn active_effects_view(&self) -> Vec<SettledEffect> {
        self.effect_descriptors().collect()
    }

    pub(crate) fn effect_descriptors(&self) -> impl Iterator<Item = SettledEffect> + '_ {
        let slot_of_incarnation = |inc: u16| {
            (inc != 0)
                .then(|| {
                    self.board
                        .iter()
                        .position(|b| b.is_occupied() && b.incarnation == inc)
                        .map(|s| s as u8)
                })
                .flatten()
        };
        let slot_of_card = |card: u8| {
            (card != NONE_U8)
                .then(|| {
                    self.board
                        .iter()
                        .position(|b| b.is_occupied() && b.root_card == card)
                        .map(|s| s as u8)
                })
                .flatten()
        };
        self.effects
            .iter()
            .take(self.header.effect_len as usize)
            .map(move |e| SettledEffect {
                kind: EffectKind::from_u8(e.kind),
                subject_seat: Seat::from_u8(e.subject_seat),
                subject_slot: slot_of_incarnation(e.subject_incarnation),
                expiry_turn: e.expiry_turn,
                expiry_phase: Phase::from_u8(e.expiry_phase),
                param: e.param,
                extra: u16::from_le_bytes([e.reserved[0], e.reserved[1]]),
                source_slot: slot_of_card(e.source_card),
            })
    }

    /// Sorted (`CardDefId`) multisets of `viewer`'s opponent hand and `viewer`'s own
    /// prizes for centralized-training privileged critics. Order-free by
    /// construction; returns the number of entries written to each buffer
    /// (`min(pile_len, out.len())`). Never feed this into a policy observation.
    #[cfg(feature = "ctde-privileged")]
    pub fn ctde_privileged_bags_sorted(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        opp_hand_out: &mut [CardDefId],
        own_prizes_out: &mut [CardDefId],
    ) -> (usize, usize) {
        (
            self.write_pile_defs_sorted(spec, hand_pile(viewer.opponent()), opp_hand_out),
            self.write_pile_defs_sorted(spec, prize_pile(viewer), own_prizes_out),
        )
    }

    /// Like `ctde_privileged_bags_sorted`, but each physical copy carries its
    /// printing-specific `deck_ext_ids[CardId]`, so aliased printings keep their
    /// own external id. Sorted by `(def_id, ext_id)`.
    #[cfg(feature = "ctde-privileged")]
    pub fn ctde_privileged_bags_with_ext(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        deck_ext_ids: &[i32; MAX_CARDS],
        opp_hand_out: &mut [crate::view::VisibleCardRef],
        own_prizes_out: &mut [crate::view::VisibleCardRef],
    ) -> (usize, usize) {
        let write = |pile: usize, out: &mut [crate::view::VisibleCardRef]| {
            let mut buf = [crate::view::VisibleCardRef { def_id: CardDefId(0), ext_id: 0 }; MAX_CARDS];
            let mut n = 0usize;
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                buf[n] = crate::view::VisibleCardRef {
                    def_id: spec.def_id_of(CardId(cur)),
                    ext_id: deck_ext_ids[cur as usize],
                };
                n += 1;
                cur = self.cards[cur as usize].next;
            }
            buf[..n].sort_unstable();
            let w = n.min(out.len());
            out[..w].copy_from_slice(&buf[..w]);
            w
        };
        (
            write(hand_pile(viewer.opponent()), opp_hand_out),
            write(prize_pile(viewer), own_prizes_out),
        )
    }

    #[cfg(feature = "ctde-privileged")]
    fn write_pile_defs_sorted(&self, spec: &MatchSpec, pile: usize, out: &mut [CardDefId]) -> usize {
        let mut buf = [CardDefId(0); MAX_CARDS];
        let mut n = 0usize;
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            buf[n] = spec.def_id_of(CardId(cur));
            n += 1;
            cur = self.cards[cur as usize].next;
        }
        buf[..n].sort_unstable();
        let w = n.min(out.len());
        out[..w].copy_from_slice(&buf[..w]);
        w
    }

    /// Reconstruct a settled `Phase::Main` position from public descriptors plus a
    /// sampled hidden world. Physical `CardId`s are allocated by exact
    /// `spec.card_to_def` alignment per owner; the returned array maps every
    /// `CardId` to its caller-supplied `ext_id`. Any count, multiset, board, effect,
    /// or turn-parity violation returns `Err` (never panics), and the result is
    /// checked by `verify_invariants`.
    pub fn from_settled_main_snapshot(
        spec: &MatchSpec,
        snap: &SettledMainSnapshot<'_>,
    ) -> Result<(Self, [i32; MAX_CARDS]), InvariantError> {
        // Older clients supplied the previous-turn flag for either seat. Only the
        // acting seat's previous-turn window is live in a settled Main position.
        let mut legacy = *snap;
        legacy.flags[legacy.active_seat.opponent() as usize] &= !SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        Self::from_settled_main_snapshot_with_history(spec, &legacy, SettledMainHistory::default())
    }

    /// Reconstruct the snapshot including the kinds of opponent-turn KOs witnessed.
    pub fn from_settled_main_snapshot_with_history(
        spec: &MatchSpec,
        snap: &SettledMainSnapshot<'_>,
        history: SettledMainHistory,
    ) -> Result<(Self, [i32; MAX_CARDS]), InvariantError> {
        for owner in [Seat::P0, Seat::P1] {
            let seat = owner as usize;
            let active = owner == snap.active_seat;
            let previous = snap.flags[seat] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0;
            let current = snap.flags[seat] & SEAT_FLAG_KO_BY_OPP_THIS_TURN != 0;
            if previous && (!active || snap.turn <= 1) || current && active {
                return Err(InvariantError::CapacityOutOfBounds("KO flags outside opponent-turn window"));
            }
            if snap.flags[seat] & STADIUM_ABILITY_USED != 0 && snap.stadium.is_none() {
                return Err(InvariantError::CapacityOutOfBounds("stadium usage without a stadium"));
            }
            if (history.ko_by_attack[seat] || history.ko_traits[seat] != 0) && !(previous || current) {
                return Err(InvariantError::CapacityOutOfBounds("KO evidence without a KO"));
            }
            if history.ko_attack_traits[seat] & !history.ko_traits[seat] != 0
                || history.ko_attack_traits[seat] != 0 && !history.ko_by_attack[seat]
            {
                return Err(InvariantError::CapacityOutOfBounds("contradictory KO history"));
            }
        }
        if snap.effects.len() > MAX_EFFECTS {
            return Err(InvariantError::CapacityOutOfBounds("effects"));
        }
        if snap.turn == 0 {
            return Err(InvariantError::CapacityOutOfBounds(
                "settled main snapshot requires turn >= 1",
            ));
        }
        let expected_active = if snap.turn % 2 == 1 {
            snap.first_seat
        } else {
            snap.first_seat.opponent()
        };
        if snap.active_seat != expected_active {
            return Err(InvariantError::CapacityOutOfBounds(
                "active_seat inconsistent with turn parity and first_seat",
            ));
        }
        if snap.bench_limit.iter().any(|&b| b as usize > MAX_BOARD_SLOTS / 2 - 1) {
            return Err(InvariantError::CapacityOutOfBounds("bench_limit"));
        }
        // Every definition id must index `spec.card_defs` before any `spec.def` lookup.
        let n_defs = spec.card_defs.len();
        let in_range = |cards: &[(CardDefId, i32)]| cards.iter().all(|c| (c.0.0 as usize) < n_defs);
        let slots_ok = snap.board_slots.iter().all(|bs| {
            bs.root.is_none_or(|r| (r.0.0 as usize) < n_defs)
                && in_range(bs.under_evolutions)
                && in_range(bs.attached_energy)
                && in_range(bs.attached_tools)
        });
        let piles_ok = [snap.hand, snap.discard, snap.lost, snap.deck, snap.prizes]
            .iter()
            .all(|seats| seats.iter().all(|p| in_range(p)));
        if !slots_ok
            || !piles_ok
            || snap.stadium.is_some_and(|(def, _, _)| def.0 as usize >= n_defs)
            || snap.stadium_partner.is_some_and(|(def, _)| def.0 as usize >= n_defs)
        {
            return Err(InvariantError::CapacityOutOfBounds(
                "settled CardDefId out of range of MatchSpec::card_defs",
            ));
        }

        let mut st = Self::new_initial(spec, snap.run_seed, snap.episode_id, snap.first_seat);
        for seat in [Seat::P0, Seat::P1] {
            while st.pop_pile_front(deck_pile(seat)).is_some() {}
        }
        st.header.turn = snap.turn;
        st.header.active_seat = snap.active_seat as u8;
        st.header.chooser = snap.active_seat as u8;
        st.header.phase = Phase::Main as u8;
        st.header.prompt_kind = PromptKind::MainAction as u8;
        st.header.chance_kind = ChanceKind::None as u8;
        st.header.chance_outcomes = 0;
        st.header.ko_by_attack = history.ko_by_attack;
        st.ko_traits = history.ko_traits;
        st.set_played_supporter_traits(history.played_supporter_traits);
        st.ko_attack_traits = history.ko_attack_traits;
        st.header.bench_limit = snap.bench_limit;
        st.ability_group_used = snap.ability_group_used;
        st.header.setup_done_mask = 0b11;
        if snap.second_attack_only {
            st.scratch[SECOND_ATTACK_STATE] = 1;
        }

        let mut alloc = SettledCardAllocator {
            used: [false; MAX_CARDS],
            ext_ids: [0; MAX_CARDS],
            per_seat: spec.format.deck_size_per_seat as usize,
        };

        for seat in [Seat::P0, Seat::P1] {
            if snap.board_slots[active_slot(seat)].root.is_none() {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: active_slot(seat),
                    detail: "settled main snapshot requires both Active creatures",
                });
            }
        }
        for (slot, bs) in snap.board_slots.iter().enumerate() {
            st.place_settled_slot(spec, &mut alloc, slot, bs)?;
        }
        if snap.second_attack_only {
            let [lo, hi] = st.board[active_slot(snap.active_seat)]
                .incarnation
                .to_le_bytes();
            st.scratch[SECOND_ATTACK_INC_LO] = lo;
            st.scratch[SECOND_ATTACK_INC_HI] = hi;
        }

        if let Some((def, ext, owner)) = snap.stadium {
            let sdef = spec.def(def);
            if sdef.trainer_kind != Some(TrainerKind::Stadium) {
                return Err(InvariantError::CapacityOutOfBounds("stadium card is not a Stadium"));
            }
            if sdef.is_combined_stadium {
                let Some((pdef, pext)) = snap.stadium_partner else {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "combined stadium requires stadium_partner",
                    ));
                };
                let partner_def = spec.def(pdef);
                if !partner_def.is_combined_stadium
                    || partner_def.species_id != sdef.species_id
                    || pdef == def
                {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "invalid combined stadium partner",
                    ));
                }
                let cid_a = alloc.take(spec, owner, (def, ext))?;
                let cid_b = alloc.take(spec, owner, (pdef, pext))?;
                st.play_combined_stadium(spec, owner, cid_a, cid_b);
            } else {
                if snap.stadium_partner.is_some() {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "non-combined stadium cannot have stadium_partner",
                    ));
                }
                let cid = alloc.take(spec, owner, (def, ext))?;
                st.play_stadium(spec, owner, cid);
            }
        } else if snap.stadium_partner.is_some() {
            return Err(InvariantError::CapacityOutOfBounds(
                "stadium_partner requires stadium",
            ));
        }
        // Installing the Stadium clears the old Stadium's usage. Restore the
        // snapshot's turn flags after installation so they describe this Stadium.
        st.header.flags = snap.flags;
        // Knock-out check against effective HP, after every Tool and the Stadium is installed.
        for slot in 0..MAX_BOARD_SLOTS {
            if st.board[slot].is_occupied() && st.board[slot].damage >= st.effective_hp(spec, slot) {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "settled creature is already knocked out",
                });
            }
        }

        for seat in [Seat::P0, Seat::P1] {
            let s = seat as usize;
            let piles: [(SettledPile<'_>, usize, Zone, u8); 5] = [
                (snap.hand[s], hand_pile(seat), Zone::Hand, reveal_bit_for(seat)),
                (snap.discard[s], discard_pile(seat), Zone::Discard, SETTLED_PUBLIC),
                (snap.lost[s], lost_pile(seat), Zone::LostZone, SETTLED_PUBLIC),
                (snap.deck[s], deck_pile(seat), Zone::Deck, 0),
                (snap.prizes[s], prize_pile(seat), Zone::Prizes, 0),
            ];
            for (cards, pile, zone, mask) in piles {
                for &card in cards {
                    let cid = alloc.take(spec, seat, card)?;
                    st.push_pile_back(pile, cid, zone, mask);
                }
            }
        }

        if let Some(id) = alloc.used[..spec.card_count as usize]
            .iter()
            .position(|&used| !used)
        {
            return Err(InvariantError::CardMissing(id as u8));
        }

        for e in snap.effects {
            if e.kind == EffectKind::None {
                return Err(InvariantError::CapacityOutOfBounds("effect kind None"));
            }
            if matches!(e.kind, EffectKind::TurnDamageBoost | EffectKind::PreventDamageAndEffectsFromFilter) {
                let valid = spec
                    .programs
                    .get(e.param as usize)
                    .and_then(|p| p.instrs.get(e.extra as usize))
                    .is_some_and(|ins| match e.kind {
                        EffectKind::TurnDamageBoost => matches!(ins,crate::Instr::AddTurnDamageBoost { .. }),
                        _ => matches!(ins,crate::Instr::ApplySlotLock {kind:crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(_),..}
                            | crate::Instr::ApplyHostLock {kind:crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(_),..})
                    });
                if !valid {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "invalid TurnDamageBoost program or instruction reference",
                    ));
                }
            }
            if e.kind == EffectKind::AttackHistory && (e.subject_slot.is_some() || usize::from(e.extra) >= 2 || spec.card_defs.get(usize::from(e.param)).and_then(|d| d.attacks[usize::from(e.extra)]).is_none()) {
                return Err(InvariantError::CapacityOutOfBounds("invalid attack history"));
            }
            let subject_incarnation = match e.subject_slot {
                None => 0,
                Some(s) => {
                    let s = s as usize;
                    if s >= MAX_BOARD_SLOTS
                        || !st.board[s].is_occupied()
                        || slot_owner(s) != e.subject_seat
                    {
                        return Err(InvariantError::BoardSlotCorrupt {
                            slot: s.min(MAX_BOARD_SLOTS - 1),
                            detail: "effect subject slot empty or owned by the other seat",
                        });
                    }
                    st.board[s].incarnation
                }
            };
            let source_card = match e.source_slot {
                None => NONE_U8,
                Some(s) if (s as usize) < MAX_BOARD_SLOTS && st.board[s as usize].is_occupied() => {
                    st.board[s as usize].root_card
                }
                Some(s) => {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: (s as usize).min(MAX_BOARD_SLOTS - 1),
                        detail: "effect source slot empty",
                    });
                }
            };
            let idx = st.header.effect_len as usize;
            let [ex_lo, ex_hi] = e.extra.to_le_bytes();
            st.effects[idx] = Effect16 {
                subject_incarnation,
                expiry_turn: e.expiry_turn,
                param: e.param,
                source_card,
                kind: e.kind as u8,
                subject_seat: e.subject_seat as u8,
                expiry_phase: e.expiry_phase as u8,
                flags: 0,
                reserved: [ex_lo, ex_hi, 0, 0, 0],
            };
            st.header.effect_len += 1;
        }

        st.verify_invariants()?;
        Ok((st, alloc.ext_ids))
    }

    fn place_settled_slot(
        &mut self,
        spec: &MatchSpec,
        alloc: &mut SettledCardAllocator,
        slot: usize,
        bs: &SettledBoardSlot<'_>,
    ) -> Result<(), InvariantError> {
        let corrupt = |detail| InvariantError::BoardSlotCorrupt { slot, detail };
        if bs.ability_used_mask & !ABILITY_USED_MASK != 0 {
            return Err(corrupt("unsupported per-copy usage bits"));
        }
        let owner = slot_owner(slot);
        let Some(root) = bs.root else {
            let carries = !bs.under_evolutions.is_empty()
                || !bs.attached_energy.is_empty()
                || !bs.attached_tools.is_empty()
                || bs.damage != 0
                || bs.special_conditions != 0 || bs.ability_used_mask != 0;
            return if carries {
                Err(corrupt("empty settled slot carries cards or state"))
            } else {
                Ok(())
            };
        };
        if !is_active_slot(slot) {
            let bench_idx = slot - active_slot(owner) - 1;
            if bench_idx >= self.header.bench_limit[owner as usize] as usize {
                return Err(corrupt("bench slot beyond bench_limit"));
            }
        }
        let root_def = spec.def(root.0);
        if root_def.supertype != Supertype::Creature {
            return Err(corrupt("root card is not a creature"));
        }
        let cid = alloc.take(spec, owner, root)?;
        self.place_basic_on_slot(slot, cid, false);

        let mut prev = NONE_U8;
        for &evo in bs.under_evolutions {
            if spec.def(evo.0).supertype != Supertype::Creature {
                return Err(corrupt("evolution card is not a creature"));
            }
            let e = alloc.take(spec, owner, evo)?.0;
            let row = &mut self.cards[e as usize];
            row.zone = Zone::AttachedEvolution as u8;
            row.host = slot as u8;
            row.prev = prev;
            row.next = NONE_U8;
            row.reveal_mask = SETTLED_PUBLIC;
            if prev == NONE_U8 {
                self.board[slot].evo_head = e;
            } else {
                self.cards[prev as usize].next = e;
            }
            prev = e;
        }

        let mut attached = [(CardId(0), Zone::AttachedEnergy); MAX_CARDS];
        let mut n = 0usize;
        for &card in bs.attached_energy {
            if spec.def(card.0).supertype != Supertype::Energy {
                return Err(corrupt("attached energy card is not an Energy"));
            }
            if !self.energy_accepts_host(spec, slot, spec.def(card.0)) {
                return Err(corrupt("attached Energy rejects this host"));
            }
            attached[n] = (alloc.take(spec, owner, card)?, Zone::AttachedEnergy);
            n += 1;
        }
        for &card in bs.attached_tools {
            if spec.def(card.0).trainer_kind != Some(TrainerKind::Tool) {
                return Err(corrupt("attached tool card is not a Tool"));
            }
            attached[n] = (alloc.take(spec, owner, card)?, Zone::AttachedTool);
            n += 1;
        }
        // `attach_card_to_slot` pushes at the head; attach in reverse to keep input order.
        for &(card, zone) in attached[..n].iter().rev() {
            self.attach_card_to_slot(slot, card, zone);
        }

        let b = &mut self.board[slot];
        b.damage = bs.damage;
        b.special_conditions = bs.special_conditions;
        b.turn_entered = bs.turn_entered;
        b.ability_used_mask = bs.ability_used_mask;
        if bs.moved_to_active_this_turn {
            b.flags |= SLOT_MOVED_TO_ACTIVE;
        }
        if bs.cant_evolve_this_turn {
            b.flags |= SLOT_CANT_EVOLVE_THIS_TURN;
        }
        Ok(())
    }
}
