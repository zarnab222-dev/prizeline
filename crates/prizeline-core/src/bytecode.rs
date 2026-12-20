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
    AttachToChosenActorSlots = 7,
    /// Per-card attachment choice restricted to matching friendly hosts.
    AttachToMatchingActorSlots(BoardFilter) = 8,
    /// Hold picked cards aside, then place them on top of the actor's deck with the
    /// first-picked card on top (the chooser fixes the order by picking order). For
    /// `src == Deck` the deck is shuffled (explicit `ChanceKind::ShuffleDeck`) *before*
    /// the held cards are placed, so authors must not emit a separate `ShuffleDeck`.
    /// Requires `zone_owner == Actor`.
    ActorTopDeckOrdered = 9,
    /// Attach picked Energy card(s) directly to the program's host board slot.
    AttachToHost = 10,
    /// Place the chosen hand card on the bottom of its zone owner's deck.
    ZoneOwnerDeckBottom = 11,
    ZoneOwnerBench = 12,
    ActorBenchAnyStage = 13,
    /// Reveal the entire chosen group together, keeping the cards in hand.
    RevealInHand = 14,
    /// Commit the search, then choose a single legal host for every selected energy.
    AttachAllToOneChosenSlot(BoardFilter) = 15,
    /// Replace the root card of the frame's selected actor slot with the picked creature,
    /// keeping the slot's incarnation, attachments, damage, conditions, turn entered, and
    /// lasting effects; the old root goes to its owner's discard. Requires `max <= 1`.
    SwapSelectedSlotRoot = 16,
    /// Reveal the chosen cards together without moving them. LastCount is the number
    /// of distinct elements in this group, regardless of the number of copies.
    RevealInHandCountElements = 17,
}

impl PickDest {
    pub const fn is_hand_reveal(self) -> bool {
        matches!(self, Self::RevealInHand | Self::RevealInHandCountElements)
    }

    pub(crate) const fn is_group_selection(self) -> bool {
        self.is_hand_reveal() || matches!(self, Self::AttachAllToOneChosenSlot(_))
    }
}

/// Predicate over in-play board slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardFilter {
    Pred(u16),
    Any,
    ActiveOnly,
    BenchOnly,
    Basic,
    Stage1,
    Stage2,
    Damaged,
    RuleBox,
    HasSpecies(u16),
    HasTrait(u32),
    BenchOfElement(Element),
    BenchAndNonRuleBox,
    Tera,
    HasElement(Element),
    HasAttachedEnergy {
        special_only: bool,
    },
    /// Stage 1 or Stage 2 creature.
    Evolution,
    /// Rule-box creature whose `trait_mask` shares no bit with the mask.
    RuleBoxWithoutTrait(u32),
    /// Creature whose `trait_mask` intersects the mask and whose element matches.
    HasTraitAndElement(u32, Element),
    /// Creature that currently has at least one Tool attached.
    HasTool,
    /// Benched creature whose `trait_mask` intersects the mask.
    BenchWithTrait(u32),
    /// Benched creature of `Element` whose species differs from the program source's species.
    BenchOfElementExcludingSourceSpecies(Element),
    /// Damaged creature (`damage > 0`) whose `trait_mask` intersects the mask.
    DamagedWithTrait(u32),
    /// Benched creature matching the specified species id.
    BenchHasSpecies(u16),
    /// Active creature with damage > 0 and at least `min_energy` attached Energy units.
    DamagedActiveWithMinEnergy(u8),
    /// Evolved (has at least 1 card underneath) creature of the specified element.
    EvolvedOfElement(Element),
    EvolutionOfElement(Element),
    BenchAndRuleBox,
    ActiveAndRuleBox,
    ActiveWithTrait(u32),
    TwoSpecies(u16, u16),
    BasicWithTrait(u32),
    /// Matches only the current ability/program host slot.
    HostOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    Lt,
    Eq,
    Gt,
}

/// Pure boolean predicate checked both at legality time (`preconditions`) and runtime (`JumpIf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    OppAttackDamageKoLastTurn,
    OppKoLastTurnWithTrait(u32),
    OppAttackDamageKoLastTurnWithTrait(u32),
    OwnActiveHasAbilityWithTrait(u32),
    AllOwnBoardMatch(BoardFilter),
    OwnActiveMatches(BoardFilter),
    ActiveMatches {
        seat: RelSeat,
        filter: BoardFilter,
    },
    HostMatches(BoardFilter),
    HostRemainingHpAtMost(u16),
    HandSize {
        seat: RelSeat,
        cmp: Comparison,
        n: u8,
    },
    HandSizesEqual,
    SupporterPlayedThisTurn {
        trait_mask: u32,
    },
    HostMovedToActiveThisTurn,
    AttackUsedLastOwnTurn {
        def: crate::CardDefId,
        slot: u8,
    },
    AttackUnusedLastOwnTurn {
        def: crate::CardDefId,
        slot: u8,
    },
    HostDamageCountersAtLeast(u8),
    HandSizeExactExcludingSelf(u8),
    /// The acting player's first turn (global turn one or two).
    FirstTurnOnly,
    OppKoLastTurn,
    OppActiveHasSpecialCondition,
    OppActiveDamageCountersEqual(u8),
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
    CanSearchAndEvolveFromDeck,
    DeckNonEmpty(RelSeat),
    /// True iff the previous `Draw` / `ShuffleHand*` moved >= 1 card.
    LastCountPositive,
    OppActiveHasRuleBox,
    StadiumInPlay,
    HostHasSpecialCondition,
    LastCountAtLeast(u8),
    BoardCountAtLeast {
        seat: RelSeat,
        filter: BoardFilter,
        min: u8,
    },
    /// The effect host occupies its owner's Active slot.
    HostIsActive,
    /// The effect host has at least one Special Condition bit in the mask (e.g. `COND_POISONED`).
    HostHasCondition(u8),
    /// The effect host has at least 1 damage counter (`damage > 0`).
    HostDamaged,
    /// Public hand-size check: actor's hand (excluding a Trainer currently being played from hand)
    /// contains strictly fewer than `count` cards.
    HandSizeBelow(u8),
    /// Opponent has strictly `count` Prize cards remaining.
    OppPrizesEqual(u8),
    /// Effect host has at least `extra` attached Energy units beyond the current attack's effective total cost.
    HostExtraEnergyAtLeast(u8),
    /// Effect host has at least `min` attached Energy cards matching `filter`.
    HostAttachedEnergyCardsAtLeast {
        filter: CardFilter,
        min: u8,
    },
    /// Effect host has at least `min` attached Energy units (optionally providing `element`).
    HostEnergyUnitsAtLeast {
        element: Option<Element>,
        min: u8,
    },
    /// Actor has a source slot matching `src` with an attached Energy matching `energy` and a distinct destination slot matching `dst`.
    CanMoveEnergy {
        src: BoardFilter,
        dst: BoardFilter,
        energy: CardFilter,
    },
    /// Public hand-size check: actor's hand (excluding a Trainer currently being played from hand)
    /// has at most as many cards as `seat` has board slots matching `filter`.
    HandAtMostBoardMatching {
        seat: RelSeat,
        filter: BoardFilter,
    },
    /// Public playability check for deck evolution search: actor has a nonempty deck and at least
    /// one board slot matching `target` (respecting `ignore_timing` and devolution locks) for
    /// which the match catalog contains an evolution card matching `card`.
    CanSearchEvolution {
        target: BoardFilter,
        card: CardFilter,
        ignore_timing: bool,
    },
    /// A Stadium is in play and its (first) card matches the filter.
    StadiumMatches(CardFilter),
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
    OnMoveBenchToActive = 5,
    OnMoveActiveToBench = 6,
    OnOwnerAttachEnergyFromHand = 7,
    OnHostKnockedOutByOppAttack = 8,
    OnOwnerEndOfTurn = 9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TriggerDef {
    pub kind: TriggerKind,
    pub optional: bool,
    /// Optional once-per-turn named ability group bit (`0..32`).
    pub named_group_bit: Option<u8>,
    pub program: ProgramId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DamageScale {
    HostEnergyOfElement(Option<Element>),
    /// Count attached Energy cards (not units) on host providing `Element`.
    HostEnergyCardsProviding(Element),
    OppActiveDamageCounters,
    BoardDamageCounters(RelSeat, BoardFilter),
    HandSize(RelSeat),
    BoardEnergy {
        seat: RelSeat,
        filter: BoardFilter,
        element: Option<Element>,
    },
    OppActiveRetreatCost,
    None,
    BoardCount(RelSeat, BoardFilter),
    ZoneCount(RelSeat, PickZone, CardFilter),
    LastCount,
    /// Benched creatures across both players.
    BothBenchCount,
    /// Attached Energy units across both Active slots.
    BothActivesAttachedEnergy,
    /// Damage counters (`damage / 10`) on the effect host.
    HostDamageCounters,
    /// Prize cards the opponent has already taken (`prizes_per_seat - remaining`).
    OppPrizesTaken,
    /// Attached Energy units across the actor's board: units providing the element
    /// (plus any-type units), or all units for `None` / `Some(Colorless)`.
    OwnBoardEnergyOfElement(Option<Element>),
    /// Attached Energy units on the opponent's Active slot.
    OppActiveAttachedEnergy,
    /// Attached Energy units across the actor's board providing either of two distinct elements
    /// (wildcard units counted once).
    OwnBoardEnergyOfTwoElements(Element, Element),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TopDeckRest {
    Bottom,
    ShuffleIntoDeck,
    Discard,
    ShuffleToBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostLockKind {
    PreventDamageAndEffects,
    CantAttack,
    CantUseAttackSlot,
    CantRetreatOppActive,
    ReduceDamageTaken(u16),
    OppOutgoingDamagePenalty(u16),
    PreventDamageFromBasic,
    PreventDamageFromEvolution,
    PreventDamageAndEffectsFromFilter(BoardFilter),
    NoWeakness,
    IncreaseDamageTaken(u16),
    /// Whenever the host is damaged by an opposing attack (even if Knocked Out), put this
    /// many damage counters on the attacking creature.
    RetaliateCounters(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttackerAction {
    KnockOut,
    PlaceCounters(u8),
    ApplyCondition(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotTarget {
    Host,
    Selected,
    OppActive,
    TriggerSubject,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SlotAction {
    Heal(u16),
    /// Heal `amount` damage only if the target slot is a Rule Box creature.
    HealIfRuleBox(u16),
    ClearConditions,
    DiscardTool,
    DiscardEnergy { special_only: bool },
    /// Move every damage counter from the target to the opponent's Active
    /// (blocked by damage-counter movement locks and the Active's effect shields).
    MoveAllCountersToOppActive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HitKind {
    Damage {
        apply_wr: bool,
        ignore_effects: bool,
    },
    Counters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TargetedHits {
    pub seat: RelSeat,
    pub filter: BoardFilter,
    pub picks: u8,
    pub distinct: bool,
    pub all_matching: bool,
    pub per_slot_coin: bool,
    pub base: u16,
    pub per_unit: u16,
    pub scale: DamageScale,
    pub kind: HitKind,
}

/// Capability-checked flat bytecode instructions (zero heap allocation in execution).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Instr {
    /// Commit the ordered set of hosts before inspecting the deck. Each may
    /// receive one matching basic Energy. Apply the Active condition after shuffling.
    SearchAttachToChosenBoard { board_filter: BoardFilter, energy: Element, max_hosts: u8, active_condition: u8 },
    CopyOppActiveAttackIfTera,
    EndTurnAfterEffect,
    HealActivePerDiscardedCopy { base: u16, per_copy: u16 },
    ReplacePrizesFromDeck,
    DealScaledDamage {
        base: u16,
        per_unit: u16,
        scale: DamageScale,
        ignore_defender_effects: bool,
    },
    FlipCoinsUntilTails,
    DrawPerLastCount {
        per_card: u8,
    },
    HealActivePerLastCount {
        per_card: u16,
    },
    SelfKoHost,
    PlaceCountersOnChosenOppSlot {
        counters: u8,
    },
    PlaceCountersOnSeatActive {
        seat: RelSeat,
        counters: u8,
    },
    TopDeckPick {
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
        reveal_public: bool,
        dest: PickDest,
    },
    DiscardHandExactly { seat: RelSeat, count: u8 },
    DiscardTopDeckCountMatching { seat: RelSeat, count: u8, filter: CardFilter },
    RevealTopToBench { seat: RelSeat, look: u8, max: u8, filter: CardFilter },
    DrawUntilScaledHandSize { base: u8, scale: DamageScale },
    DrawUntilBoardCount { seat: RelSeat, filter: BoardFilter },
    DiscardHandDownTo {
        seat: RelSeat,
        target_size: u8,
    },
    DiscardOwnBoardEnergyFiltered {
        filter: CardFilter,
        board_filter: BoardFilter,
        min: u8,
        max: u8,
    },
    DiscardHostEnergyByUnits {
        min_units: u8,
        element: Option<Element>,
        to_deck: bool,
    },
    /// Declare the host's Energy cards, resolve a single hit with their modifiers
    /// still in effect, then discard the declared cards (Compendium ruling 2002).
    HitWithEnergyDiscard {
        damage: u16,
        units: u8,
        element: Option<Element>,
        choose_target: bool,
    },
    MoveHostEnergyUnitsToChosenBench {
        units: u8,
    },
    MoveOppEnergyBetweenOppSlots,
    MoveAttachedEnergyFiltered {
        element: Element,
    },
    HealBoardFiltered {
        filter: BoardFilter,
        amount: u16,
    },
    SearchAndEvolveFromDeck,
    /// Search the actor's deck for one evolution of its current host and evolve it immediately.
    SearchAndEvolveHostFromDeck,
    ClearHostConditions,
    SwapHostWithDeckCard { filter: CardFilter },
    GuessHiddenStat,
    CopyOppAttack {filter:BoardFilter},
    CopyLastDiscardedAttack {filter:CardFilter},
    ApplySlotLock { target: SlotTarget, kind: HostLockKind, turns_ahead: u8 },
    TargetedHits(TargetedHits),
    SearchEvolution { target: BoardFilter, card: CardFilter, ignore_timing: bool, chain_stage2: bool },
    MoveEnergyBetween { src: BoardFilter, dst: BoardFilter, energy: CardFilter, max: u8 },
    SlotOp { target: SlotTarget, action: SlotAction },
    BounceSlots { seat: RelSeat, filter: BoardFilter, count: u8, all_except_chosen: bool, to_deck: bool },
    ActOnAttacker { action: AttackerAction },
    SearchDeckTripleToHand { filters: [CardFilter; 3] },
    SearchDeckPairToHand {
        first: CardFilter,
        second: CardFilter,
    },
    MoveOppActiveEnergyToBench,
    MoveAttachedEnergy {
        basic_only: bool,
    },
    DiscardStadium,
    DevolveOwnSlot {
        element: Option<Element>,
    },
    ApplyHostLock {
        kind: HostLockKind,
        turns_ahead: u8,
    },
    AddTurnDamageBoost {
        attacker_filter: BoardFilter,
        defender_filter: BoardFilter,
        amount: u16,
    },
    ChooseMode {
        count: u8,
        jump_targets: [u16; 3],
        mode_conds: [Option<Condition>; 3],
    },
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
    /// Like `TopDeckPick`, but looks at the bottom `look` cards of the actor's deck.
    BottomDeckPick {
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
        reveal_public: bool,
    },
    /// Discard `min..=max` attached Tools, one chosen board slot at a time (`Done` stops early
    /// once at least `min` have been discarded), from `seat`'s board or from both boards;
    /// writes the discarded count to `last_count`.
    DiscardTools {
        seat: RelSeat,
        both_players: bool,
        min: u8,
        max: u8,
    },
    /// Discard up to `max` Energy cards attached anywhere on the actor's board (`Done` stops
    /// early); writes the discarded card count to `last_count`.
    DiscardOwnBoardEnergy {
        max: u8,
        basic_only: bool,
    },
    /// Switch a matching actor Benched creature into the Active slot, optionally Poisoning it.
    SwitchOwnMatchingBenchToActive {
        filter: BoardFilter,
        poison_new_active: bool,
    },
    /// Move up to `max_counters` damage counters one at a time between the opponent's
    /// creatures (source then distinct destination per counter; `Done` stops early).
    MoveOppDamageCounters {
        max_counters: u8,
    },
    /// Choose 1 of `seat`'s creatures matching `filter`, heal all its damage, then discard
    /// (or return to owner's hand when `return_to_hand`) all Energy attached to it;
    /// writes the moved Energy count to `last_count`.
    HealSlotAndDiscardAttachedEnergy {
        seat: RelSeat,
        filter: BoardFilter,
        return_to_hand: bool,
    },
    /// Draw cards until the actor has `count` cards in hand (no-op if already `>= count`);
    /// writes actual drawn count to `last_count`.
    DrawUntilHandSize {
        count: u8,
    },
    /// Heal `amount` damage from every occupied creature on `seat`'s board.
    HealBoard {
        seat: RelSeat,
        amount: u16,
    },
    /// Move 1 attached Energy (or Basic Energy only) from the effect host to 1 of actor's Benched creatures.
    MoveHostEnergyToBench {
        basic_only: bool,
    },
    /// Place `counters` damage counters on every opposing creature in play (respecting effect shields
    /// and bench counter Stadium).
    PlaceCountersOnEachOppSlot {
        counters: u8,
    },
    /// Deal `damage` attack recoil damage to the effect host (ignores W/R and opponent-only triggers).
    SelfAttackDamage {
        damage: u16,
    },
    /// Deal active attack damage ignoring Weakness and Resistance (and defender effects when flagged).
    DealRawActiveDamage {
        base: u16,
        ignore_defender_effects: bool,
    },
    /// Choose 1 attack of a matching friendly Benched creature and execute it as this attack
    /// (non-recursive: skips attacks whose program contains `CopyBenchAttack`).
    CopyBenchAttack {
        filter: BoardFilter,
    },
    /// Optionally switch host to Active (when `switch_host_to_active`), then move any number
    /// of attached Energy cards from actor's other board slots onto host (`Done` finishes).
    MoveOwnEnergyToHost {
        switch_host_to_active: bool,
    },
    /// Move `min..=max` matching attached Energy cards from the effect host to Discard
    /// (`!to_hand && !to_deck`), Hand (`to_hand`, publicly revealed), or Deck (`to_deck`, shuffled);
    /// writes moved card count to `last_count`. When `max == u8::MAX`, moves all matching Energy.
    MoveHostEnergy {
        min: u8,
        max: u8,
        filter: CardFilter,
        to_hand: bool,
        to_deck: bool,
    },
    /// Choose `min_targets..=max_targets` distinct friendly board slots matching `board_filter`;
    /// for each chosen slot, attach 1 matching Energy from `src` (deck/hand/discard), applying
    /// optional side effects (`counters_on_attached`, `poison_if_active`, `heal_amount`).
    /// When `src == Deck`, emits an explicit `ChanceKind::ShuffleDeck` at the end.
    AttachToDistinctTargets {
        src: PickZone,
        card_filter: CardFilter,
        board_filter: BoardFilter,
        min_targets: u8,
        max_targets: u8,
        counters_on_attached: u8,
        poison_if_active: bool,
        heal_amount: u16,
    },
    /// Discard up to `count` cards from the top of `seat`'s deck; writes discarded count to `last_count`.
    DiscardTopDeck {
        seat: RelSeat,
        count: u8,
    },
    /// Publicly discard the top `count` cards of the actor's deck, then return one
    /// of those cards to hand if possible. Writes the recovered count to `last_count`.
    DiscardTopAndRecover { count: u8 },
    /// Discard up to `count` random cards from `seat`'s hand (one exact uniform Chance node per card);
    /// writes discarded count to `last_count`.
    DiscardRandomHand {
        seat: RelSeat,
        count: u8,
    },
    /// Deal attack damage once per distinct matching opposing target, up to board availability.
    BenchSnipeFiltered {
        damage: u16,
        filter: BoardFilter,
        ignore_wr_and_effects: bool,
        max_targets: u8,
    },
    /// Allocate all picks, permitting repeats. Resolve one damage calculation per chosen slot,
    /// without weakness or resistance, with normal damage prevention and reduction.
    AllocateOppDamage { damage_per_pick: u16, picks: u8 },
    DealScaledDamageOpts {
        base: u16,
        per_unit: u16,
        scale: DamageScale,
        apply_weakness: bool,
        apply_resistance: bool,
        ignore_defender_effects: bool,
    },
    DealActiveDamageOpts {
        base: u16,
        apply_weakness: bool,
        apply_resistance: bool,
        ignore_defender_effects: bool,
    },
    KoOppActive,
    SwitchActiveFiltered { seat: RelSeat, chooser: RelSeat, filter: BoardFilter },
    LockChosenOppAttackSlot,
    MultiplyOppCounters {
        min_targets: u8,
        max_targets: u8,
        multiplier: u8,
    },
    /// Discard every attached Tool (`tools`) and/or Special Energy (`special_energy`) from each
    /// of `seat`'s creatures, skipping creatures shielded from effects. No choices.
    DiscardAllAttachments {
        seat: RelSeat,
        tools: bool,
        special_energy: bool,
    },
}

impl Instr {
    /// Number of distinct opcodes; every `opcode_id()` is `< OPCODE_COUNT`.
    pub const OPCODE_COUNT: u8 = 103;

    /// Dense opcode index (`0..OPCODE_COUNT`) for op-saturation tracking.
    pub const fn opcode_id(&self) -> u8 {
        match self {
            Self::DealScaledDamage { .. } => 26,
            Self::FlipCoinsUntilTails => 27,
            Self::DrawPerLastCount { .. } => 28,
            Self::HealActivePerLastCount { .. } => 29,
            Self::SelfKoHost => 30,
            Self::PlaceCountersOnChosenOppSlot { .. } => 31,
            Self::PlaceCountersOnSeatActive { .. } => 32,
            Self::TopDeckPick { .. } => 33,
            Self::MoveOppActiveEnergyToBench => 34,
            Self::MoveAttachedEnergy { .. } => 35,
            Self::DiscardStadium => 36,
            Self::DevolveOwnSlot { .. } => 37,
            Self::ApplyHostLock { .. } => 38,
            Self::AddTurnDamageBoost { .. } => 39,
            Self::ChooseMode { .. } => 40,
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
            Self::BottomDeckPick { .. } => 41,
            Self::DiscardTools { .. } => 42,
            Self::DiscardOwnBoardEnergy { .. } => 43,
            Self::SwitchOwnMatchingBenchToActive { .. } => 44,
            Self::MoveOppDamageCounters { .. } => 45,
            Self::HealSlotAndDiscardAttachedEnergy { .. } => 46,
            Self::DrawUntilHandSize { .. } => 47,
            Self::HealBoard { .. } => 48,
            Self::MoveHostEnergyToBench { .. } => 49,
            Self::PlaceCountersOnEachOppSlot { .. } => 50,
            Self::SelfAttackDamage { .. } => 51,
            Self::DealRawActiveDamage { .. } => 52,
            Self::CopyBenchAttack { .. } => 53,
            Self::MoveOwnEnergyToHost { .. } => 54,
            Self::MoveHostEnergy { .. } => 55,
            Self::AttachToDistinctTargets { .. } => 56,
            Self::DiscardTopDeck { .. } => 57,
            Self::DiscardRandomHand { .. } => 58,
            Self::MultiplyOppCounters { .. } => 59,
            Self::BenchSnipeFiltered { .. } => 60,
            Self::DealActiveDamageOpts { .. } => 61,
            Self::KoOppActive => 62,
            Self::SwitchActiveFiltered { .. } => 63,
            Self::LockChosenOppAttackSlot => 64,
            Self::AllocateOppDamage { .. } => 65,
            Self::DiscardHandDownTo { .. } => 66,
            Self::DiscardOwnBoardEnergyFiltered { .. } => 67,
            Self::DiscardHostEnergyByUnits { .. } => 68,
            Self::MoveHostEnergyUnitsToChosenBench { .. } => 69,
            Self::MoveOppEnergyBetweenOppSlots => 70,
            Self::MoveAttachedEnergyFiltered { .. } => 71,
            Self::HealBoardFiltered { .. } => 72,
            Self::SearchAndEvolveFromDeck => 73,
            Self::SearchDeckPairToHand { .. } => 74,
            Self::SearchDeckTripleToHand { .. } => 83,
            Self::SwapHostWithDeckCard { .. } => 88,
            Self::GuessHiddenStat => 87,
            Self::CopyOppAttack {..} => 96,
            Self::CopyLastDiscardedAttack {..} => 97,
            Self::ApplySlotLock { .. } => 95,
            Self::TargetedHits(_) => 94,
            Self::SearchEvolution { .. } => 92,
            Self::MoveEnergyBetween { .. } => 93,
            Self::SlotOp { .. } => 90,
            Self::BounceSlots { .. } => 91,
            Self::ActOnAttacker { .. } => 89,
            Self::DiscardHandExactly { .. } => 84,
            Self::DiscardTopDeckCountMatching { .. } => 85,
            Self::RevealTopToBench { .. } => 98,
            Self::DrawUntilScaledHandSize { .. } => 99,
            Self::DrawUntilBoardCount { .. } => 86,
            Self::CopyOppActiveAttackIfTera => 75,
            Self::EndTurnAfterEffect => 76,
            Self::HealActivePerDiscardedCopy { .. } => 77,
            Self::ReplacePrizesFromDeck => 78,
            Self::DealScaledDamageOpts { .. } => 79,
            Self::SearchAndEvolveHostFromDeck => 80,
            Self::ClearHostConditions => 81,
            Self::SearchAttachToChosenBoard { .. } => 82,
            Self::DiscardAllAttachments { .. } => 100,
            Self::HitWithEnergyDiscard { .. } => 101,
            Self::DiscardTopAndRecover { .. } => 102,
        }
    }

    /// Statically declared visibility class of this operation.
    pub const fn visibility(&self) -> Visibility {
        match self {
            Self::SearchAndEvolveFromDeck
            | Self::SearchEvolution { .. }
            | Self::SearchAndEvolveHostFromDeck
            | Self::SearchAttachToChosenBoard { .. }
            | Self::SwapHostWithDeckCard { .. }
            | Self::GuessHiddenStat
            | Self::SearchDeckTripleToHand { .. }
            | Self::SearchDeckPairToHand { .. }
            | Self::DiscardHandExactly { .. }
            | Self::DrawUntilBoardCount { .. } | Self::DrawUntilScaledHandSize { .. } | Self::RevealTopToBench { .. }
            | Self::DiscardHandDownTo { .. }
            | Self::TopDeckPick { .. }
            | Self::ReplacePrizesFromDeck
            | Self::BottomDeckPick { .. }
            | Self::DrawPerLastCount { .. }
            | Self::Draw { .. }
            | Self::DrawUntilHandSize { .. }
            | Self::TopDeckSplit { .. } => Visibility::Hidden,
            Self::TargetedHits(TargetedHits { scale: DamageScale::ZoneCount(_, PickZone::Deck | PickZone::Hand, _), .. }) |
            Self::DealScaledDamageOpts { scale: DamageScale::ZoneCount(_, PickZone::Deck | PickZone::Hand, _), .. } |
            Self::DealScaledDamage { scale: DamageScale::ZoneCount(_, PickZone::Deck | PickZone::Hand, _), .. } => Visibility::Hidden,
            Self::PickFromZone { dest, .. } if dest.is_group_selection() => Visibility::Hidden,
            Self::PickFromZone {
                src: PickZone::Deck,
                reveal_public: false,
                ..
            } => Visibility::Hidden,
            _ => Visibility::Public,
        }
    }
}

// `CompiledProgram::op_mask` is a `u128`; keep headroom within 128 distinct opcodes.
const _: () = assert!(Instr::OPCODE_COUNT <= 128);

/// Verified, flat compiled bytecode program stored in `MatchSpec::programs`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompiledProgram {
    pub any_preconditions: Vec<Condition>,
    pub preconditions: Vec<Condition>,
    pub instrs: Vec<Instr>,
    pub max_fuel: u16,
    /// Bitmask of distinct `Instr::opcode_id()` values used by this program.
    pub op_mask: u128,
}

impl CompiledProgram {
    pub fn from_instrs(preconditions: Vec<Condition>, instrs: Vec<Instr>) -> Self {
        let mut op_mask = 0u128;
        for ins in &instrs {
            op_mask |= 1u128 << ins.opcode_id();
        }
        let max_fuel = (instrs.len() as u16).saturating_add(4);
        Self {
            preconditions,
            any_preconditions: Vec::new(),
            instrs,
            max_fuel,
            op_mask,
        }
    }
}
