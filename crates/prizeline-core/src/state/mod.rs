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

mod piles;
mod board;
mod energy;
mod invariants;
mod hash;
mod hidden;
mod settled;

// Transient failure codes used only within an action or chance resolution.
// Scratch byte reserved for replay provenance of the last successful transition.
pub(crate) const HIDDEN_CONDITION_READ: usize = 2;
pub(crate) const LIMIT_VM_STEPS: u8 = 1;
pub(crate) const LIMIT_TRIGGERS: u8 = 2;
const LIMIT_EFFECTS: u8 = 3;

/// Former stadium owner plus one while an expanded bench is being reduced.
pub(crate) const BENCH_DISCARD_PRIORITY: usize = 3;

/// Full owner-known single-pile group metadata (every nonzero group id lives in one pile).
#[derive(Clone, Copy)]
struct GroupKnowledge {
    owns: bool,
    owner_partial: u64,
}

impl GroupKnowledge {
    fn for_piles(state: &MatchState, piles: &[(usize, Zone)], viewer: Seat) -> Self {
        let owns = piles
            .iter()
            .any(|&(p, _)| p == deck_pile(viewer) || p == prize_pile(viewer));
        let mut owner_partial = 0;
        if owns {
            for p in [deck_pile(viewer), prize_pile(viewer)] {
                let mut cur = state.piles[p].head;
                while cur != NONE_U8 {
                    let row = state.cards[cur as usize];
                    if row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN != 0 {
                        owner_partial |= 1u64 << (row.flags & BOTTOM_GROUP_ID_MASK);
                    }
                    cur = row.next;
                }
            }
        }
        Self { owns, owner_partial }
    }
    fn full(self, flags: u8) -> bool {
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        gid != 0
            && if self.owns {
                self.owner_partial & (1u64 << gid) == 0
            } else {
                flags & BOTTOM_GROUP_PUBLIC != 0
            }
    }
    fn member(self, mask: u8, flags: u8) -> bool {
        group_member_known(self.owns, mask, flags)
    }
}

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
/// Slot evolved earlier this turn (blocks evolve-timing overrides such as `ignore_timing`, cleared at turn start).
pub(crate) const SLOT_EVOLVED_THIS_TURN: u8 = 1 << 7;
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
/// Modifier on `COND_POISONED`: Checkup places `HEAVY_POISON_COUNTERS` instead of 1
/// base counter. Only valid alongside `COND_POISONED`; a later plain Poison replaces it.
pub const COND_POISON_HEAVY: u8 = 1 << 5;
/// Base Checkup counters for a `COND_POISON_HEAVY` host.
pub const HEAVY_POISON_COUNTERS: u16 = 16;

/// Mutually exclusive rotational Special Conditions (official rulebook pp. 15-16).
pub const COND_ROTATION_MASK: u8 = COND_ASLEEP | COND_CONFUSED | COND_PARALYZED;

/// Valid simultaneous conditions on a single host, including the empty set.
pub const fn valid_condition_mask(mask: u8) -> bool {
    mask & !(COND_ROTATION_MASK | COND_BURNED | COND_POISONED | COND_POISON_HEAVY) == 0
        && (mask & COND_ROTATION_MASK).count_ones() <= 1
        && (mask & COND_POISON_HEAVY == 0 || mask & COND_POISONED != 0)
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
/// This group position has no named member known to its owner after a blind shuffle.
pub(crate) const REVEAL_OWNER_GROUP_UNKNOWN: u8 = 1 << 7;

pub(crate) fn group_member_known(owner_view: bool, mask: u8, flags: u8) -> bool {
    flags & BOTTOM_GROUP_ID_MASK != 0 && if owner_view {
        mask & REVEAL_OWNER_GROUP_UNKNOWN == 0
    } else {
        flags & (BOTTOM_GROUP_MEMBER_PUBLIC | BOTTOM_GROUP_PUBLIC) != 0
    }
}

/// Bits `0..=4` of `CardRow8::flags` hold a per-deck nonzero single-pile group ID (`1..=31`,
/// sufficient since a 60-card deck holds at most 30 groups of size >= 2);
/// bit `6` marks an individual card whose membership is known to the opponent; bit `7` marks
/// groups whose entire multiset is known to the opponent.
pub(crate) const BOTTOM_GROUP_ID_MASK: u8 = 0x1F;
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
    /// Played Item or Supporter, public, while its effect resolves (deferred-discard specs).
    Resolving = 11,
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
    /// Seat lock: the subject seat cannot evolve by playing creatures from hand.
    EvolveFromHandLock = 17,
    /// Seat lock: the subject seat's Poisoned Active cannot retreat.
    PoisonedCantRetreat = 18,
    /// Host lock: whenever the subject is damaged by an opposing attack, put `param`
    /// damage counters on the attacking creature.
    RetaliateCounters = 19,
    /// Once-per-turn uses on a replaced root. `param` is the canonical definition,
    /// `extra` the per-creature usage bits. The current root uses the board mask.
    AbilityHistory = 20,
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
            17 => Self::EvolveFromHandLock,
            18 => Self::PoisonedCantRetreat,
            19 => Self::RetaliateCounters,
            20 => Self::AbilityHistory,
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

/// Pile holding `seat`'s played Item or Supporter while its effect resolves. Always
/// empty unless the spec opts into deferred Trainer discard, so legacy states and
/// hashes are unchanged.
#[inline]
pub const fn resolving_pile(seat: Seat) -> usize {
    match seat {
        Seat::P0 => 14,
        Seat::P1 => 15,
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
    /// Public read-only ordered-card snapshot used by downstream presentation layers.
    ///
    /// This exposes only definition and external-printing identities that are already
    /// represented by the existing view APIs; hidden-information policy is the caller's
    /// responsibility.
    pub fn ordered_pile_with_ext(
        &self,
        spec: &MatchSpec,
        pile: usize,
        deck_ext_ids: &[i32; MAX_CARDS],
    ) -> Vec<(CardDefId, i32)> {
        let mut out = Vec::with_capacity(self.piles[pile].len as usize);
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            let card = CardId(cur);
            out.push((
                spec.def_id_of(card),
                deck_ext_ids[cur as usize],
            ));
            cur = self.cards[cur as usize].next;
        }
        out
    }

    pub(crate) fn await_prompt(&mut self, chooser: Seat, prompt: PromptKind) {
        self.header.chooser = chooser as u8;
        self.header.prompt_kind = prompt as u8;
        self.header.phase = Phase::AwaitPrompt as u8;
    }

    pub(crate) fn await_chance(&mut self, kind: ChanceKind, outcomes: u16) {
        self.header.phase = Phase::AwaitChance as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = kind as u8;
        self.header.chance_outcomes = outcomes;
    }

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
    /// Effect modifier bits (bit 0: preserve Trainer shield on switch; bit 1: program-id lock).
    pub flags: u8,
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
    pub evolved_this_turn: bool,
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

const REVEAL_ALL: u8 = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;

type SettledPile<'a> = &'a [(CardDefId, i32)];

impl MatchState {
    /// Per-seat turn flags (`SEAT_FLAG_*`).
    pub fn seat_flags(&self, seat: Seat) -> u8 {
        self.header.flags[seat as usize]
    }

    /// Seat that takes turn 1.
    pub fn first_seat(&self) -> Seat {
        Seat::from_u8(self.header.first_seat)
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

    /// Publicly revealed Item or Supporter whose effect is still resolving, with its
    /// owner. Always `None` unless the spec opts into deferred Trainer discard.
    pub fn resolving_trainer(&self, spec: &MatchSpec) -> Option<(CardDefId, Seat)> {
        self.resolving_card().map(|(id, seat)| (spec.def_id_of(id), seat))
    }

    pub(crate) fn resolving_card(&self) -> Option<(CardId, Seat)> {
        [Seat::P0, Seat::P1].into_iter().find_map(|seat| {
            let head = self.piles[resolving_pile(seat)].head;
            (head != NONE_U8).then_some((CardId(head), seat))
        })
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
                flags: e.flags,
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
}
