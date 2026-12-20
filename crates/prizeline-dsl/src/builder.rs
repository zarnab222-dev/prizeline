//! Ergonomic typed effect DSL (`EffectStmt`) and forward-jump-patching `ProgramBuilder`
//! that compile directly into verified `prizeline_core::CompiledProgram` bytecode.

use std::fmt;

use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
use prizeline_core::{
    BoardFilter, CardFilter, CompiledProgram, Condition, EffectKind, Element, Instr, PickDest,
    PickZone, RelSeat,
};

use crate::verify::{VerifyError, verify_program};

/// Forward-only label handle allocated by `ProgramBuilder::declare_label`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Label(usize);

/// Errors emitted while assembling or verifying a program via `ProgramBuilder` / `compile_program`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    UnknownLabel(Label),
    DuplicateLabel(Label),
    UnboundLabel(Label),
    BackwardJump { pc: usize, target_pc: usize },
    ProgramTooLarge { len: usize },
    Verify(VerifyError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownLabel(lbl) => write!(f, "unknown label id {}", lbl.0),
            Self::DuplicateLabel(lbl) => write!(f, "label id {} bound more than once", lbl.0),
            Self::UnboundLabel(lbl) => write!(f, "referenced label id {} was never bound", lbl.0),
            Self::BackwardJump { pc, target_pc } => {
                write!(
                    f,
                    "non-forward jump from pc {pc} to pc {target_pc} (forward-only control flow required)"
                )
            }
            Self::ProgramTooLarge { len } => {
                write!(f, "program length {len} exceeds u16::MAX")
            }
            Self::Verify(err) => write!(f, "static verification failed: {err}"),
        }
    }
}

impl std::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Verify(err) => Some(err),
            _ => None,
        }
    }
}

impl From<VerifyError> for BuildError {
    fn from(value: VerifyError) -> Self {
        Self::Verify(value)
    }
}

/// Structured, declarative card-effect AST compiled by `compile_program` or `ProgramBuilder::stmt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectStmt {
    Seq(Vec<EffectStmt>),
    /// Execute `then_body` only when `cond` holds.
    When {
        cond: Condition,
        then_body: Vec<EffectStmt>,
    },
    /// Execute `body` only when `cond` does NOT hold.
    Unless {
        cond: Condition,
        body: Vec<EffectStmt>,
    },
    /// Execute `then_body` when `cond` holds, otherwise `else_body`.
    IfElse {
        cond: Condition,
        then_body: Vec<EffectStmt>,
        else_body: Vec<EffectStmt>,
    },
    /// Flip a fair coin: execute `heads` on heads, `tails` on tails.
    CoinFlip {
        heads: Vec<EffectStmt>,
        tails: Vec<EffectStmt>,
    },
    /// Scoped balanced `RevealOppHand(true)` .. body .. `RevealOppHand(false)`.
    WithRevealedOppHand(Vec<EffectStmt>),
    Draw {
        seat: RelSeat,
        count: u8,
    },
    ShuffleHandIntoDeck {
        seat: RelSeat,
    },
    ShuffleHandToBottomDeck {
        seat: RelSeat,
    },
    ShuffleDeck {
        seat: RelSeat,
    },
    TopDeckSplit {
        look: u8,
    },
    ChooseBoardSlot {
        seat: RelSeat,
        filter: BoardFilter,
    },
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
    DealActiveDamage {
        base: u16,
    },
    BenchSnipeDamage {
        damage: u16,
    },
    BenchSnipeFiltered {
        damage: u16, filter: BoardFilter, ignore_wr_and_effects: bool, max_targets: u8,
    },
    AllocateOppDamage { damage_per_pick: u16, picks: u8 },
    DealActiveDamageOpts {
        base: u16, apply_weakness: bool, apply_resistance: bool, ignore_defender_effects: bool,
    },
    DealScaledDamageOpts {
        base: u16, per_unit: u16, scale: DamageScale, apply_weakness: bool, apply_resistance: bool,
        ignore_defender_effects: bool,
    },
    KoOppActive,
    SwitchActiveFiltered { seat: RelSeat, chooser: RelSeat, filter: BoardFilter },
    LockChosenOppAttackSlot,
    MultiplyOppCounters { min_targets: u8, max_targets: u8, multiplier: u8 },
    PlaceActiveCountersPerHand {
        counters_per_card: u8,
    },
    DistributeBenchCounters {
        counters: u8,
    },
    MoveDamageCounters {
        max_counters: u8,
    },
    PlaceCountersOnSelectedSlot {
        counters: u8,
    },
    SwitchActive {
        seat: RelSeat,
    },
    BounceOrShuffleHost {
        to_deck: bool,
    },
    EvolutionSkipBasicToStage2,
    DiscardOppEnergy {
        special_only: bool,
    },
    ApplyCondition {
        seat: RelSeat,
        cond: u8,
    },
    AddSeatLock {
        kind: EffectKind,
        turns_ahead: u8,
    },
    HealActive {
        amount: u16,
    },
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
    CopyOppActiveAttackIfTera,
    EndTurnAfterEffect,
    HealActivePerDiscardedCopy { base: u16, per_copy: u16 },
    ReplacePrizesFromDeck,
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
    },
    BottomDeckPick {
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
    },
    DiscardTools {
        seat: RelSeat,
        both_players: bool,
        max: u8,
    },
    DiscardOwnBoardEnergy {
        max: u8,
        basic_only: bool,
    },
    SwitchOwnMatchingBenchToActive {
        filter: BoardFilter,
        poison_new_active: bool,
    },
    MoveOppDamageCounters {
        max_counters: u8,
    },
    HealSlotAndDiscardAttachedEnergy {
        seat: RelSeat,
        filter: BoardFilter,
    },
    DrawUntilHandSize {
        count: u8,
    },
    HealBoard {
        seat: RelSeat,
        amount: u16,
    },
    MoveHostEnergyToBench {
        basic_only: bool,
    },
    PlaceCountersOnEachOppSlot {
        counters: u8,
    },
    SelfAttackDamage {
        damage: u16,
    },
    DealRawActiveDamage {
        base: u16,
        ignore_defender_effects: bool,
    },
    Raw(Instr),
}

#[derive(Debug, Clone, Copy)]
struct LabelSlot {
    bound_pc: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
enum PatchKind {
    Jump,
    JumpIf,
    FlipCoinJump,
    Mode(usize),
}

#[derive(Debug, Clone, Copy)]
struct PatchSite {
    instr_idx: usize,
    label: Label,
    kind: PatchKind,
}

/// Fluent, forward-jump-patching builder for `CompiledProgram`.
#[derive(Debug, Default)]
pub struct ProgramBuilder {
    any_preconditions: Vec<Condition>,
    preconditions: Vec<Condition>,
    instrs: Vec<Instr>,
    labels: Vec<LabelSlot>,
    patches: Vec<PatchSite>,
    error: Option<BuildError>,
}

impl ProgramBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn precondition(&mut self, cond: Condition) -> &mut Self {
        self.preconditions.push(cond);
        self
    }

    pub fn preconditions(&mut self, conds: impl IntoIterator<Item = Condition>) -> &mut Self {
        self.preconditions.extend(conds);
        self
    }

    pub fn any_preconditions(&mut self, conds: impl IntoIterator<Item = Condition>) -> &mut Self {
        self.any_preconditions.extend(conds);
        self
    }

    /// Allocate a fresh unbound forward label.
    pub fn declare_label(&mut self) -> Label {
        let id = self.labels.len();
        self.labels.push(LabelSlot { bound_pc: None });
        Label(id)
    }

    /// Bind `label` to the next instruction index to be emitted.
    pub fn bind_label(&mut self, label: Label) -> &mut Self {
        let pc = self.instrs.len();
        match self.labels.get_mut(label.0) {
            None => self.record_error(BuildError::UnknownLabel(label)),
            Some(slot) if slot.bound_pc.is_some() => {
                self.record_error(BuildError::DuplicateLabel(label));
            }
            Some(slot) => slot.bound_pc = Some(pc),
        }
        self
    }

    /// Emit an unconditional forward jump to `label`.
    pub fn jump_to(&mut self, label: Label) -> &mut Self {
        self.check_forward_label(label);
        let instr_idx = self.instrs.len();
        self.instrs.push(Instr::Jump { target_pc: 0 });
        self.patches.push(PatchSite {
            instr_idx,
            label,
            kind: PatchKind::Jump,
        });
        self
    }

    /// Emit a conditional forward jump to `label` when `cond` holds.
    pub fn jump_if_to(&mut self, cond: Condition, label: Label) -> &mut Self {
        self.check_forward_label(label);
        let instr_idx = self.instrs.len();
        self.instrs.push(Instr::JumpIf { cond, target_pc: 0 });
        self.patches.push(PatchSite {
            instr_idx,
            label,
            kind: PatchKind::JumpIf,
        });
        self
    }

    /// Emit a fair coin flip that falls through on heads and jumps to `on_tails` on tails.
    pub fn flip_coin_jump_to(&mut self, on_tails: Label) -> &mut Self {
        self.check_forward_label(on_tails);
        let instr_idx = self.instrs.len();
        self.instrs.push(Instr::FlipCoinJump { on_tails_pc: 0 });
        self.patches.push(PatchSite {
            instr_idx,
            label: on_tails,
            kind: PatchKind::FlipCoinJump,
        });
        self
    }

    /// Structured conditional: execute `then_branch` iff `cond` is true.
    pub fn when<F>(&mut self, cond: Condition, then_branch: F) -> &mut Self
    where
        F: FnOnce(&mut Self),
    {
        let then_lbl = self.declare_label();
        let end_lbl = self.declare_label();
        self.jump_if_to(cond, then_lbl);
        self.jump_to(end_lbl);
        self.bind_label(then_lbl);
        then_branch(self);
        self.bind_label(end_lbl);
        self
    }

    /// Structured negated conditional: execute `body` iff `cond` is false.
    pub fn unless<F>(&mut self, cond: Condition, body: F) -> &mut Self
    where
        F: FnOnce(&mut Self),
    {
        let end_lbl = self.declare_label();
        self.jump_if_to(cond, end_lbl);
        body(self);
        self.bind_label(end_lbl);
        self
    }

    /// Structured two-branch conditional: execute `then_branch` if `cond`, else `else_branch`.
    pub fn if_else<F, G>(&mut self, cond: Condition, then_branch: F, else_branch: G) -> &mut Self
    where
        F: FnOnce(&mut Self),
        G: FnOnce(&mut Self),
    {
        let then_lbl = self.declare_label();
        let end_lbl = self.declare_label();
        self.jump_if_to(cond, then_lbl);
        else_branch(self);
        self.jump_to(end_lbl);
        self.bind_label(then_lbl);
        then_branch(self);
        self.bind_label(end_lbl);
        self
    }

    /// Structured coin flip: execute `heads_branch` on heads, `tails_branch` on tails.
    pub fn coin_flip<F, G>(&mut self, heads_branch: F, tails_branch: G) -> &mut Self
    where
        F: FnOnce(&mut Self),
        G: FnOnce(&mut Self),
    {
        let tails_lbl = self.declare_label();
        let end_lbl = self.declare_label();
        self.flip_coin_jump_to(tails_lbl);
        heads_branch(self);
        let jump_patch_pos = self.patches.len();
        let jump_instr_pos = self.instrs.len();
        self.jump_to(end_lbl);
        self.bind_label(tails_lbl);
        let tails_start = self.instrs.len();
        tails_branch(self);
        if self.instrs.len() == tails_start {
            // Tails branch emitted no instructions: elide the trailing unconditional Jump.
            self.instrs.truncate(jump_instr_pos);
            self.patches.truncate(jump_patch_pos);
            self.labels[tails_lbl.0].bound_pc = Some(jump_instr_pos);
        }
        self.bind_label(end_lbl);
        self
    }

    /// Structured coin flip with only a heads branch.
    pub fn on_heads<F>(&mut self, heads_branch: F) -> &mut Self
    where
        F: FnOnce(&mut Self),
    {
        let end_lbl = self.declare_label();
        self.flip_coin_jump_to(end_lbl);
        heads_branch(self);
        self.bind_label(end_lbl);
        self
    }

    /// Structured coin flip with only a tails branch.
    pub fn on_tails<F>(&mut self, tails_branch: F) -> &mut Self
    where
        F: FnOnce(&mut Self),
    {
        self.coin_flip(|_| {}, tails_branch)
    }

    /// Scoped balanced opponent-hand reveal block (`RevealOppHand(true)` .. `body` .. `RevealOppHand(false)`).
    pub fn with_revealed_opp_hand<F>(&mut self, body: F) -> &mut Self
    where
        F: FnOnce(&mut Self),
    {
        self.reveal_opp_hand(true);
        body(self);
        self.reveal_opp_hand(false);
        self
    }

    /// Emit a single raw instruction.
    pub fn emit(&mut self, instr: Instr) -> &mut Self {
        self.instrs.push(instr);
        self
    }

    pub fn noop(&mut self) -> &mut Self {
        self.emit(Instr::Noop)
    }

    pub fn halt(&mut self) -> &mut Self {
        self.emit(Instr::Halt)
    }

    pub fn draw(&mut self, seat: RelSeat, count: u8) -> &mut Self {
        self.emit(Instr::Draw { seat, count })
    }

    pub fn shuffle_hand_into_deck(&mut self, seat: RelSeat) -> &mut Self {
        self.emit(Instr::ShuffleHandIntoDeck { seat })
    }

    pub fn shuffle_hand_to_bottom_deck(&mut self, seat: RelSeat) -> &mut Self {
        self.emit(Instr::ShuffleHandToBottomDeck { seat })
    }

    pub fn shuffle_deck(&mut self, seat: RelSeat) -> &mut Self {
        self.emit(Instr::ShuffleDeck { seat })
    }

    pub fn top_deck_split(&mut self, look: u8) -> &mut Self {
        self.emit(Instr::TopDeckSplit { look })
    }

    pub fn reveal_opp_hand(&mut self, active: bool) -> &mut Self {
        self.emit(Instr::RevealOppHand { active })
    }

    pub fn choose_board_slot(&mut self, seat: RelSeat, filter: BoardFilter) -> &mut Self {
        self.emit(Instr::ChooseBoardSlot { seat, filter })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pick_from_zone(
        &mut self,
        zone_owner: RelSeat,
        src: PickZone,
        filter: CardFilter,
        min: u8,
        max: u8,
        distinct_elements: bool,
        dest: PickDest,
        reveal_public: bool,
    ) -> &mut Self {
        self.emit(Instr::PickFromZone {
            zone_owner,
            src,
            filter,
            min,
            max,
            distinct_elements,
            dest,
            reveal_public,
        })
    }

    pub fn deal_active_damage(&mut self, base: u16) -> &mut Self {
        self.emit(Instr::DealActiveDamage { base })
    }

    pub fn bench_snipe_damage(&mut self, damage: u16) -> &mut Self {
        self.emit(Instr::BenchSnipeDamage { damage })
    }

    pub fn place_active_counters_per_hand(&mut self, counters_per_card: u8) -> &mut Self {
        self.emit(Instr::PlaceActiveCountersPerHand { counters_per_card })
    }

    pub fn distribute_bench_counters(&mut self, counters: u8) -> &mut Self {
        self.emit(Instr::DistributeBenchCounters { counters })
    }

    pub fn move_damage_counters(&mut self, max_counters: u8) -> &mut Self {
        self.emit(Instr::MoveDamageCounters { max_counters })
    }

    pub fn place_counters_on_selected_slot(&mut self, counters: u8) -> &mut Self {
        self.emit(Instr::PlaceCountersOnSelectedSlot { counters })
    }

    pub fn switch_active(&mut self, seat: RelSeat) -> &mut Self {
        self.emit(Instr::SwitchActive { seat })
    }

    pub fn bounce_or_shuffle_host(&mut self, to_deck: bool) -> &mut Self {
        self.emit(Instr::BounceOrShuffleHost { to_deck })
    }

    pub fn evolution_skip_basic_to_stage2(&mut self) -> &mut Self {
        self.emit(Instr::EvolutionSkipBasicToStage2)
    }

    pub fn discard_opp_energy(&mut self, special_only: bool) -> &mut Self {
        self.emit(Instr::DiscardOppEnergy { special_only })
    }

    pub fn apply_condition(&mut self, seat: RelSeat, cond: u8) -> &mut Self {
        self.emit(Instr::ApplyCondition { seat, cond })
    }

    pub fn add_seat_lock(&mut self, kind: EffectKind, turns_ahead: u8) -> &mut Self {
        self.emit(Instr::AddSeatLock { kind, turns_ahead })
    }

    pub fn copy_opp_active_attack_if_tera(&mut self) -> &mut Self {
        self.emit(Instr::CopyOppActiveAttackIfTera)
    }

    pub fn end_turn_after_effect(&mut self) -> &mut Self {
        self.emit(Instr::EndTurnAfterEffect)
    }

    pub fn heal_active_per_discarded_copy(&mut self, base: u16, per_copy: u16) -> &mut Self {
        self.emit(Instr::HealActivePerDiscardedCopy { base, per_copy })
    }

    pub fn replace_prizes_from_deck(&mut self) -> &mut Self {
        self.emit(Instr::ReplacePrizesFromDeck)
    }

    pub fn heal_active(&mut self, amount: u16) -> &mut Self {
        self.emit(Instr::HealActive { amount })
    }

    pub fn deal_scaled_damage(
        &mut self,
        base: u16,
        per_unit: u16,
        scale: DamageScale,
        ignore_defender_effects: bool,
    ) -> &mut Self {
        self.emit(Instr::DealScaledDamage {
            base,
            per_unit,
            scale,
            ignore_defender_effects,
        })
    }

    pub fn flip_coins_until_tails(&mut self) -> &mut Self {
        self.emit(Instr::FlipCoinsUntilTails)
    }

    pub fn draw_per_last_count(&mut self, per_card: u8) -> &mut Self {
        self.emit(Instr::DrawPerLastCount { per_card })
    }

    pub fn heal_active_per_last_count(&mut self, per_card: u16) -> &mut Self {
        self.emit(Instr::HealActivePerLastCount { per_card })
    }

    pub fn self_ko_host(&mut self) -> &mut Self {
        self.emit(Instr::SelfKoHost)
    }

    pub fn place_counters_on_chosen_opp_slot(&mut self, counters: u8) -> &mut Self {
        self.emit(Instr::PlaceCountersOnChosenOppSlot { counters })
    }

    pub fn place_counters_on_seat_active(&mut self, seat: RelSeat, counters: u8) -> &mut Self {
        self.emit(Instr::PlaceCountersOnSeatActive { seat, counters })
    }

    pub fn top_deck_pick(
        &mut self,
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
    ) -> &mut Self {
        self.emit(Instr::TopDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public: false,
            dest: PickDest::ActorHand,
        })
    }

    pub fn top_deck_pick_revealed(
        &mut self,
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
    ) -> &mut Self {
        self.emit(Instr::TopDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public: true,
            dest: PickDest::ActorHand,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn top_deck_pick_to(
        &mut self,
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
        reveal_public: bool,
        dest: PickDest,
    ) -> &mut Self {
        self.emit(Instr::TopDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public,
            dest,
        })
    }

    pub fn move_opp_active_energy_to_bench(&mut self) -> &mut Self {
        self.emit(Instr::MoveOppActiveEnergyToBench)
    }

    pub fn move_attached_energy(&mut self, basic_only: bool) -> &mut Self {
        self.emit(Instr::MoveAttachedEnergy { basic_only })
    }

    pub fn discard_stadium(&mut self) -> &mut Self {
        self.emit(Instr::DiscardStadium)
    }

    pub fn devolve_own_slot(&mut self, element: Option<Element>) -> &mut Self {
        self.emit(Instr::DevolveOwnSlot { element })
    }

    pub fn apply_host_lock(&mut self, kind: HostLockKind, turns_ahead: u8) -> &mut Self {
        self.emit(Instr::ApplyHostLock { kind, turns_ahead })
    }

    pub fn add_turn_damage_boost(
        &mut self,
        attacker_filter: BoardFilter,
        defender_filter: BoardFilter,
        amount: u16,
    ) -> &mut Self {
        self.emit(Instr::AddTurnDamageBoost {
            attacker_filter,
            defender_filter,
            amount,
        })
    }

    pub fn choose_mode_to(&mut self, labels: &[Label]) -> &mut Self {
        let pc = self.instrs.len();
        if !(2..=3).contains(&labels.len()) {
            self.record_error(BuildError::Verify(VerifyError::InvalidModeCount {
                pc,
                count: u8::try_from(labels.len()).unwrap_or(u8::MAX),
            }));
            return self;
        }
        for (index, &label) in labels.iter().enumerate() {
            self.check_forward_label(label);
            self.patches.push(PatchSite {
                instr_idx: pc,
                label,
                kind: PatchKind::Mode(index),
            });
        }
        self.choose_mode(labels.len() as u8, [0; 3])
    }

    pub fn choose_mode_to_when(&mut self, branches: &[(Option<Condition>, Label)]) -> &mut Self {
        let pc = self.instrs.len();
        if !(2..=3).contains(&branches.len()) {
            self.record_error(BuildError::Verify(VerifyError::InvalidModeCount {
                pc,
                count: u8::try_from(branches.len()).unwrap_or(u8::MAX),
            }));
            return self;
        }
        let mut mode_conds = [None; 3];
        for (index, &(cond, label)) in branches.iter().enumerate() {
            mode_conds[index] = cond;
            self.check_forward_label(label);
            self.patches.push(PatchSite {
                instr_idx: pc,
                label,
                kind: PatchKind::Mode(index),
            });
        }
        self.emit(Instr::ChooseMode {
            count: branches.len() as u8,
            jump_targets: [0; 3],
            mode_conds,
        })
    }

    pub fn choose_mode(&mut self, count: u8, jump_targets: [u16; 3]) -> &mut Self {
        self.emit(Instr::ChooseMode {
            count,
            jump_targets,
            mode_conds: [None; 3],
        })
    }

    pub fn copy_bench_attack(&mut self, filter: BoardFilter) -> &mut Self {
        self.emit(Instr::CopyBenchAttack { filter })
    }

    pub fn move_own_energy_to_host(&mut self, switch_host_to_active: bool) -> &mut Self {
        self.emit(Instr::MoveOwnEnergyToHost {
            switch_host_to_active,
        })
    }

    pub fn move_host_energy(
        &mut self,
        min: u8,
        max: u8,
        filter: CardFilter,
        to_hand: bool,
        to_deck: bool,
    ) -> &mut Self {
        self.emit(Instr::MoveHostEnergy {
            min,
            max,
            filter,
            to_hand,
            to_deck,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn attach_to_distinct_targets(
        &mut self,
        src: PickZone,
        card_filter: CardFilter,
        board_filter: BoardFilter,
        min_targets: u8,
        max_targets: u8,
        counters_on_attached: u8,
        poison_if_active: bool,
        heal_amount: u16,
    ) -> &mut Self {
        self.emit(Instr::AttachToDistinctTargets {
            src,
            card_filter,
            board_filter,
            min_targets,
            max_targets,
            counters_on_attached,
            poison_if_active,
            heal_amount,
        })
    }

    pub fn discard_top_deck(&mut self, seat: RelSeat, count: u8) -> &mut Self {
        self.emit(Instr::DiscardTopDeck { seat, count })
    }

    pub fn discard_top_and_recover(&mut self, count: u8) -> &mut Self {
        self.emit(Instr::DiscardTopAndRecover { count })
    }

    pub fn discard_random_hand(&mut self, seat: RelSeat, count: u8) -> &mut Self {
        self.emit(Instr::DiscardRandomHand { seat, count })
    }

    pub fn bench_snipe_filtered(
        &mut self,
        damage: u16,
        filter: BoardFilter,
        ignore_wr_and_effects: bool,
        max_targets: u8,
    ) -> &mut Self {
        self.emit(Instr::BenchSnipeFiltered {
            damage,
            filter,
            ignore_wr_and_effects,
            max_targets,
        })
    }

    pub fn allocate_opp_damage(&mut self, damage_per_pick: u16, picks: u8) -> &mut Self {
        self.emit(Instr::AllocateOppDamage {
            damage_per_pick,
            picks,
        })
    }

    pub fn deal_scaled_damage_opts(
        &mut self,
        base: u16,
        per_unit: u16,
        scale: DamageScale,
        apply_weakness: bool,
        apply_resistance: bool,
        ignore_defender_effects: bool,
    ) -> &mut Self {
        self.emit(Instr::DealScaledDamageOpts {
            base,
            per_unit,
            scale,
            apply_weakness,
            apply_resistance,
            ignore_defender_effects,
        })
    }

    pub fn deal_active_damage_opts(
        &mut self,
        base: u16,
        apply_weakness: bool,
        apply_resistance: bool,
        ignore_defender_effects: bool,
    ) -> &mut Self {
        self.emit(Instr::DealActiveDamageOpts {
            base,
            apply_weakness,
            apply_resistance,
            ignore_defender_effects,
        })
    }

    pub fn discard_all_attachments(
        &mut self,
        seat: RelSeat,
        tools: bool,
        special_energy: bool,
    ) -> &mut Self {
        self.emit(Instr::DiscardAllAttachments {
            seat,
            tools,
            special_energy,
        })
    }

    pub fn ko_opp_active(&mut self) -> &mut Self {
        self.emit(Instr::KoOppActive)
    }

    pub fn switch_active_filtered(
        &mut self,
        seat: RelSeat,
        chooser: RelSeat,
        filter: BoardFilter,
    ) -> &mut Self {
        self.emit(Instr::SwitchActiveFiltered {
            seat,
            chooser,
            filter,
        })
    }

    pub fn lock_chosen_opp_attack_slot(&mut self) -> &mut Self {
        self.emit(Instr::LockChosenOppAttackSlot)
    }

    pub fn multiply_opp_counters(&mut self, max_targets: u8, multiplier: u8) -> &mut Self {
        self.multiply_opp_counters_with_min(0, max_targets, multiplier)
    }

    pub fn multiply_opp_counters_with_min(
        &mut self,
        min_targets: u8,
        max_targets: u8,
        multiplier: u8,
    ) -> &mut Self {
        self.emit(Instr::MultiplyOppCounters {
            min_targets,
            max_targets,
            multiplier,
        })
    }

    pub fn bottom_deck_pick(
        &mut self,
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
    ) -> &mut Self {
        self.emit(Instr::BottomDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public: false,
        })
    }

    pub fn bottom_deck_pick_revealed(
        &mut self,
        look: u8,
        min: u8,
        max: u8,
        filter: CardFilter,
        rest_dest: TopDeckRest,
    ) -> &mut Self {
        self.emit(Instr::BottomDeckPick {
            look,
            min,
            max,
            filter,
            rest_dest,
            reveal_public: true,
        })
    }

    pub fn discard_tools(&mut self, seat: RelSeat, both_players: bool, max: u8) -> &mut Self {
        self.discard_tools_range(seat, both_players, 0, max)
    }

    pub fn discard_tools_range(
        &mut self,
        seat: RelSeat,
        both_players: bool,
        min: u8,
        max: u8,
    ) -> &mut Self {
        self.emit(Instr::DiscardTools {
            seat,
            both_players,
            min,
            max,
        })
    }

    pub fn discard_own_board_energy(&mut self, max: u8, basic_only: bool) -> &mut Self {
        self.emit(Instr::DiscardOwnBoardEnergy { max, basic_only })
    }

    pub fn switch_own_matching_bench_to_active(
        &mut self,
        filter: BoardFilter,
        poison_new_active: bool,
    ) -> &mut Self {
        self.emit(Instr::SwitchOwnMatchingBenchToActive {
            filter,
            poison_new_active,
        })
    }

    pub fn move_opp_damage_counters(&mut self, max_counters: u8) -> &mut Self {
        self.emit(Instr::MoveOppDamageCounters { max_counters })
    }

    pub fn heal_slot_and_discard_attached_energy(
        &mut self,
        seat: RelSeat,
        filter: BoardFilter,
    ) -> &mut Self {
        self.emit(Instr::HealSlotAndDiscardAttachedEnergy {
            seat,
            filter,
            return_to_hand: false,
        })
    }

    pub fn heal_slot_and_return_attached_energy(
        &mut self,
        seat: RelSeat,
        filter: BoardFilter,
    ) -> &mut Self {
        self.emit(Instr::HealSlotAndDiscardAttachedEnergy {
            seat,
            filter,
            return_to_hand: true,
        })
    }

    pub fn draw_until_hand_size(&mut self, count: u8) -> &mut Self {
        self.emit(Instr::DrawUntilHandSize { count })
    }

    pub fn heal_board(&mut self, seat: RelSeat, amount: u16) -> &mut Self {
        self.emit(Instr::HealBoard { seat, amount })
    }

    pub fn draw_until_scaled_hand_size(&mut self, base: u8, scale: DamageScale) -> &mut Self {
        self.emit(Instr::DrawUntilScaledHandSize { base, scale })
    }
    pub fn reveal_top_to_bench(
        &mut self,
        seat: RelSeat,
        look: u8,
        max: u8,
        filter: CardFilter,
    ) -> &mut Self {
        self.emit(Instr::RevealTopToBench {
            seat,
            look,
            max,
            filter,
        })
    }
    pub fn reveal_in_hand(&mut self, filter: CardFilter, min: u8, max: u8) -> &mut Self {
        self.pick_from_zone(
            RelSeat::Actor,
            PickZone::Hand,
            filter,
            min,
            max,
            false,
            PickDest::RevealInHand,
            true,
        )
    }
    /// Allow repeated elements and count each element once after the entire group is revealed.
    pub fn reveal_in_hand_count_elements(&mut self, filter: CardFilter, max: u8) -> &mut Self {
        self.pick_from_zone(
            RelSeat::Actor,
            PickZone::Hand,
            filter,
            0,
            max,
            false,
            PickDest::RevealInHandCountElements,
            true,
        )
    }
    pub fn attach_all_to_one_chosen_slot(
        &mut self,
        card: CardFilter,
        max: u8,
        host: BoardFilter,
    ) -> &mut Self {
        self.pick_from_zone(
            RelSeat::Actor,
            PickZone::Deck,
            card,
            0,
            max,
            false,
            PickDest::AttachAllToOneChosenSlot(host),
            true,
        )
    }
    pub fn draw_until_board_count(&mut self, seat: RelSeat, filter: BoardFilter) -> &mut Self {
        self.emit(Instr::DrawUntilBoardCount { seat, filter })
    }

    pub fn discard_top_deck_count_matching(
        &mut self,
        seat: RelSeat,
        count: u8,
        filter: CardFilter,
    ) -> &mut Self {
        self.emit(Instr::DiscardTopDeckCountMatching {
            seat,
            count,
            filter,
        })
    }

    pub fn discard_hand_exactly(&mut self, seat: RelSeat, count: u8) -> &mut Self {
        self.emit(Instr::DiscardHandExactly { seat, count })
    }

    pub fn discard_hand_down_to(&mut self, seat: RelSeat, target_size: u8) -> &mut Self {
        self.emit(Instr::DiscardHandDownTo { seat, target_size })
    }

    pub fn discard_own_board_energy_filtered(
        &mut self,
        filter: CardFilter,
        board_filter: BoardFilter,
        min: u8,
        max: u8,
    ) -> &mut Self {
        self.emit(Instr::DiscardOwnBoardEnergyFiltered {
            filter,
            board_filter,
            min,
            max,
        })
    }

    /// Choose the host's Energy before damage, discarding it after the hit resolves.
    pub fn hit_with_energy_discard(
        &mut self,
        damage: u16,
        units: u8,
        element: Option<Element>,
        choose_target: bool,
    ) -> &mut Self {
        self.emit(Instr::HitWithEnergyDiscard {
            damage,
            units,
            element,
            choose_target,
        })
    }

    pub fn discard_host_energy_by_units(&mut self, min_units: u8) -> &mut Self {
        self.emit(Instr::DiscardHostEnergyByUnits {
            min_units,
            element: None,
            to_deck: false,
        })
    }

    pub fn discard_host_element_energy_by_units(
        &mut self,
        min_units: u8,
        element: Element,
    ) -> &mut Self {
        self.emit(Instr::DiscardHostEnergyByUnits {
            min_units,
            element: Some(element),
            to_deck: false,
        })
    }

    pub fn shuffle_host_energy_by_units_to_deck(&mut self, min_units: u8) -> &mut Self {
        self.emit(Instr::DiscardHostEnergyByUnits {
            min_units,
            element: None,
            to_deck: true,
        })
    }

    pub fn move_host_energy_units_to_chosen_bench(&mut self, units: u8) -> &mut Self {
        self.emit(Instr::MoveHostEnergyUnitsToChosenBench { units })
    }

    pub fn move_opp_energy_between_opp_slots(&mut self) -> &mut Self {
        self.emit(Instr::MoveOppEnergyBetweenOppSlots)
    }

    pub fn move_attached_energy_filtered(&mut self, element: Element) -> &mut Self {
        self.emit(Instr::MoveAttachedEnergyFiltered { element })
    }

    pub fn heal_board_filtered(&mut self, filter: BoardFilter, amount: u16) -> &mut Self {
        self.emit(Instr::HealBoardFiltered { filter, amount })
    }

    pub fn search_and_evolve_host_from_deck(&mut self) -> &mut Self {
        self.emit(Instr::SearchAndEvolveHostFromDeck)
    }

    pub fn clear_host_conditions(&mut self) -> &mut Self {
        self.emit(Instr::ClearHostConditions)
    }

    pub fn search_and_evolve_from_deck(&mut self) -> &mut Self {
        self.emit(Instr::SearchAndEvolveFromDeck)
    }

    pub fn search_attach_to_chosen_board(
        &mut self,
        board_filter: BoardFilter,
        energy: Element,
        max_hosts: u8,
        active_condition: u8,
    ) -> &mut Self {
        self.emit(Instr::SearchAttachToChosenBoard {
            board_filter,
            energy,
            max_hosts,
            active_condition,
        })
    }

    pub fn swap_host_with_deck_card(&mut self, filter: CardFilter) -> &mut Self {
        self.emit(Instr::SwapHostWithDeckCard { filter })
    }

    pub fn act_on_attacker(
        &mut self,
        action: prizeline_core::bytecode::AttackerAction,
    ) -> &mut Self {
        self.emit(Instr::ActOnAttacker { action })
    }

    pub fn slot_op(
        &mut self,
        target: prizeline_core::bytecode::SlotTarget,
        action: prizeline_core::bytecode::SlotAction,
    ) -> &mut Self {
        self.emit(Instr::SlotOp { target, action })
    }

    pub fn bounce_slots(
        &mut self,
        seat: RelSeat,
        filter: BoardFilter,
        count: u8,
        all_except_chosen: bool,
        to_deck: bool,
    ) -> &mut Self {
        self.emit(Instr::BounceSlots {
            seat,
            filter,
            count,
            all_except_chosen,
            to_deck,
        })
    }

    pub fn search_evolution(
        &mut self,
        target: BoardFilter,
        card: CardFilter,
        ignore_timing: bool,
        chain_stage2: bool,
    ) -> &mut Self {
        self.emit(Instr::SearchEvolution {
            target,
            card,
            ignore_timing,
            chain_stage2,
        })
    }

    pub fn move_energy_between(
        &mut self,
        src: BoardFilter,
        dst: BoardFilter,
        energy: CardFilter,
        max: u8,
    ) -> &mut Self {
        self.emit(Instr::MoveEnergyBetween {
            src,
            dst,
            energy,
            max,
        })
    }

    pub fn targeted_hits(&mut self, hits: prizeline_core::bytecode::TargetedHits) -> &mut Self {
        self.emit(Instr::TargetedHits(hits))
    }

    pub fn apply_slot_lock(
        &mut self,
        target: prizeline_core::bytecode::SlotTarget,
        kind: HostLockKind,
        turns_ahead: u8,
    ) -> &mut Self {
        self.emit(Instr::ApplySlotLock {
            target,
            kind,
            turns_ahead,
        })
    }

    pub fn copy_opp_attack(&mut self, filter: BoardFilter) -> &mut Self {
        self.emit(Instr::CopyOppAttack { filter })
    }

    pub fn copy_last_discarded_attack(&mut self, filter: CardFilter) -> &mut Self {
        self.emit(Instr::CopyLastDiscardedAttack { filter })
    }

    pub fn guess_hidden_stat(&mut self) -> &mut Self {
        self.emit(Instr::GuessHiddenStat)
    }

    pub fn search_deck_triple_to_hand(&mut self, filters: [CardFilter; 3]) -> &mut Self {
        self.emit(Instr::SearchDeckTripleToHand { filters })
    }

    pub fn search_deck_pair_to_hand(&mut self, first: CardFilter, second: CardFilter) -> &mut Self {
        self.emit(Instr::SearchDeckPairToHand { first, second })
    }

    pub fn move_host_energy_to_bench(&mut self, basic_only: bool) -> &mut Self {
        self.emit(Instr::MoveHostEnergyToBench { basic_only })
    }

    pub fn place_counters_on_each_opp_slot(&mut self, counters: u8) -> &mut Self {
        self.emit(Instr::PlaceCountersOnEachOppSlot { counters })
    }

    pub fn self_attack_damage(&mut self, damage: u16) -> &mut Self {
        self.emit(Instr::SelfAttackDamage { damage })
    }

    pub fn deal_raw_active_damage(
        &mut self,
        base: u16,
        ignore_defender_effects: bool,
    ) -> &mut Self {
        self.emit(Instr::DealRawActiveDamage {
            base,
            ignore_defender_effects,
        })
    }

    /// Lower a single declarative `EffectStmt` into this builder.
    pub fn stmt(&mut self, stmt: &EffectStmt) -> &mut Self {
        match stmt {
            EffectStmt::Seq(stmts) => self.stmts(stmts),
            EffectStmt::When { cond, then_body } => self.when(*cond, |b| {
                b.stmts(then_body);
            }),
            EffectStmt::Unless { cond, body } => self.unless(*cond, |b| {
                b.stmts(body);
            }),
            EffectStmt::IfElse {
                cond,
                then_body,
                else_body,
            } => self.if_else(
                *cond,
                |b| {
                    b.stmts(then_body);
                },
                |b| {
                    b.stmts(else_body);
                },
            ),
            EffectStmt::CoinFlip { heads, tails } => self.coin_flip(
                |b| {
                    b.stmts(heads);
                },
                |b| {
                    b.stmts(tails);
                },
            ),
            EffectStmt::WithRevealedOppHand(body) => self.with_revealed_opp_hand(|b| {
                b.stmts(body);
            }),
            EffectStmt::Draw { seat, count } => self.draw(*seat, *count),
            EffectStmt::ShuffleHandIntoDeck { seat } => self.shuffle_hand_into_deck(*seat),
            EffectStmt::ShuffleHandToBottomDeck { seat } => self.shuffle_hand_to_bottom_deck(*seat),
            EffectStmt::ShuffleDeck { seat } => self.shuffle_deck(*seat),
            EffectStmt::TopDeckSplit { look } => self.top_deck_split(*look),
            EffectStmt::ChooseBoardSlot { seat, filter } => self.choose_board_slot(*seat, *filter),
            EffectStmt::PickFromZone {
                zone_owner,
                src,
                filter,
                min,
                max,
                distinct_elements,
                dest,
                reveal_public,
            } => self.pick_from_zone(
                *zone_owner,
                *src,
                *filter,
                *min,
                *max,
                *distinct_elements,
                *dest,
                *reveal_public,
            ),
            EffectStmt::DealActiveDamage { base } => self.deal_active_damage(*base),
            EffectStmt::BenchSnipeDamage { damage } => self.bench_snipe_damage(*damage),
            EffectStmt::BenchSnipeFiltered { damage, filter, ignore_wr_and_effects, max_targets } =>
                self.bench_snipe_filtered(*damage, *filter, *ignore_wr_and_effects, *max_targets),
            EffectStmt::AllocateOppDamage { damage_per_pick, picks } => self.allocate_opp_damage(*damage_per_pick, *picks),
            EffectStmt::DealActiveDamageOpts { base, apply_weakness, apply_resistance, ignore_defender_effects } =>
                self.deal_active_damage_opts(*base, *apply_weakness, *apply_resistance, *ignore_defender_effects),
            EffectStmt::DealScaledDamageOpts { base, per_unit, scale, apply_weakness, apply_resistance, ignore_defender_effects } =>
                self.deal_scaled_damage_opts(*base, *per_unit, *scale, *apply_weakness, *apply_resistance, *ignore_defender_effects),
            EffectStmt::KoOppActive => self.ko_opp_active(),
            EffectStmt::SwitchActiveFiltered { seat, chooser, filter } => self.switch_active_filtered(*seat, *chooser, *filter),
            EffectStmt::LockChosenOppAttackSlot => self.lock_chosen_opp_attack_slot(),
            EffectStmt::MultiplyOppCounters { min_targets, max_targets, multiplier } =>
                self.multiply_opp_counters_with_min(*min_targets, *max_targets, *multiplier),
            EffectStmt::PlaceActiveCountersPerHand { counters_per_card } => {
                self.place_active_counters_per_hand(*counters_per_card)
            }
            EffectStmt::DistributeBenchCounters { counters } => {
                self.distribute_bench_counters(*counters)
            }
            EffectStmt::MoveDamageCounters { max_counters } => {
                self.move_damage_counters(*max_counters)
            }
            EffectStmt::PlaceCountersOnSelectedSlot { counters } => {
                self.place_counters_on_selected_slot(*counters)
            }
            EffectStmt::SwitchActive { seat } => self.switch_active(*seat),
            EffectStmt::BounceOrShuffleHost { to_deck } => self.bounce_or_shuffle_host(*to_deck),
            EffectStmt::EvolutionSkipBasicToStage2 => self.evolution_skip_basic_to_stage2(),
            EffectStmt::DiscardOppEnergy { special_only } => self.discard_opp_energy(*special_only),
            EffectStmt::ApplyCondition { seat, cond } => self.apply_condition(*seat, *cond),
            EffectStmt::AddSeatLock { kind, turns_ahead } => {
                self.add_seat_lock(*kind, *turns_ahead)
            }
            EffectStmt::HealActive { amount } => self.heal_active(*amount),
            EffectStmt::DealScaledDamage { base, per_unit, scale, ignore_defender_effects } => self.deal_scaled_damage(*base, *per_unit, *scale, *ignore_defender_effects),
            EffectStmt::FlipCoinsUntilTails => self.flip_coins_until_tails(),
            EffectStmt::DrawPerLastCount { per_card } => self.draw_per_last_count(*per_card),
            EffectStmt::HealActivePerLastCount { per_card } => self.heal_active_per_last_count(*per_card),
            EffectStmt::CopyOppActiveAttackIfTera => self.copy_opp_active_attack_if_tera(),
            EffectStmt::EndTurnAfterEffect => self.end_turn_after_effect(),
            EffectStmt::HealActivePerDiscardedCopy { base, per_copy } => self.heal_active_per_discarded_copy(*base, *per_copy),
            EffectStmt::ReplacePrizesFromDeck => self.replace_prizes_from_deck(),
            EffectStmt::SelfKoHost => self.self_ko_host(),
            EffectStmt::PlaceCountersOnChosenOppSlot { counters } => self.place_counters_on_chosen_opp_slot(*counters),
            EffectStmt::PlaceCountersOnSeatActive { seat, counters } => self.place_counters_on_seat_active(*seat, *counters),
            EffectStmt::TopDeckPick { look, min, max, filter, rest_dest } => self.top_deck_pick(*look, *min, *max, *filter, *rest_dest),
            EffectStmt::MoveOppActiveEnergyToBench => self.move_opp_active_energy_to_bench(),
            EffectStmt::MoveAttachedEnergy { basic_only } => self.move_attached_energy(*basic_only),
            EffectStmt::DiscardStadium => self.discard_stadium(),
            EffectStmt::DevolveOwnSlot { element } => self.devolve_own_slot(*element),
            EffectStmt::ApplyHostLock { kind, turns_ahead } => self.apply_host_lock(*kind, *turns_ahead),
            EffectStmt::AddTurnDamageBoost { attacker_filter, defender_filter, amount } => self.add_turn_damage_boost(*attacker_filter, *defender_filter, *amount),
            EffectStmt::ChooseMode { count, jump_targets } => self.choose_mode(*count, *jump_targets),
            EffectStmt::BottomDeckPick { look, min, max, filter, rest_dest } => {
                self.bottom_deck_pick(*look, *min, *max, *filter, *rest_dest)
            }
            EffectStmt::DiscardTools { seat, both_players, max } => {
                self.discard_tools(*seat, *both_players, *max)
            }
            EffectStmt::DiscardOwnBoardEnergy { max, basic_only } => {
                self.discard_own_board_energy(*max, *basic_only)
            }
            EffectStmt::SwitchOwnMatchingBenchToActive { filter, poison_new_active } => {
                self.switch_own_matching_bench_to_active(*filter, *poison_new_active)
            }
            EffectStmt::MoveOppDamageCounters { max_counters } => {
                self.move_opp_damage_counters(*max_counters)
            }
            EffectStmt::HealSlotAndDiscardAttachedEnergy { seat, filter } => {
                self.heal_slot_and_discard_attached_energy(*seat, *filter)
            }
            EffectStmt::DrawUntilHandSize { count } => self.draw_until_hand_size(*count),
            EffectStmt::HealBoard { seat, amount } => self.heal_board(*seat, *amount),
            EffectStmt::MoveHostEnergyToBench { basic_only } => {
                self.move_host_energy_to_bench(*basic_only)
            }
            EffectStmt::PlaceCountersOnEachOppSlot { counters } => {
                self.place_counters_on_each_opp_slot(*counters)
            }
            EffectStmt::SelfAttackDamage { damage } => self.self_attack_damage(*damage),
            EffectStmt::DealRawActiveDamage {
                base,
                ignore_defender_effects,
            } => self.deal_raw_active_damage(*base, *ignore_defender_effects),
            EffectStmt::Raw(instr) => self.emit(*instr),
        }
    }

    /// Lower a slice of declarative `EffectStmt`s sequentially.
    pub fn stmts(&mut self, stmts: &[EffectStmt]) -> &mut Self {
        for stmt in stmts {
            self.stmt(stmt);
        }
        self
    }

    /// Patch all forward jumps, append terminal `Instr::Halt` if needed, and return
    /// the compiled program WITHOUT running `verify_program`.
    ///
    /// Drains the builder state back to empty so both one-line fluent chains
    /// (`ProgramBuilder::new().draw(...).build_unverified()`) and multi-statement
    /// builders work seamlessly.
    pub fn build_unverified(&mut self) -> Result<CompiledProgram, BuildError> {
        let mut this = std::mem::take(self);
        if let Some(err) = this.error.take() {
            return Err(err);
        }

        let end_pc = this.instrs.len();
        let label_targets_end = this
            .labels
            .iter()
            .any(|slot| slot.bound_pc == Some(end_pc));
        if this.instrs.is_empty()
            || this.instrs.last() != Some(&Instr::Halt)
            || label_targets_end
        {
            this.instrs.push(Instr::Halt);
        }

        if this.instrs.len() > u16::MAX as usize {
            return Err(BuildError::ProgramTooLarge {
                len: this.instrs.len(),
            });
        }

        for patch in &this.patches {
            let slot = this
                .labels
                .get(patch.label.0)
                .ok_or(BuildError::UnknownLabel(patch.label))?;
            let target_pc = slot.bound_pc.ok_or(BuildError::UnboundLabel(patch.label))?;
            if target_pc <= patch.instr_idx {
                return Err(BuildError::BackwardJump {
                    pc: patch.instr_idx,
                    target_pc,
                });
            }
            let target_u16 = target_pc as u16;
            match (&mut this.instrs[patch.instr_idx], patch.kind) {
                (Instr::ChooseMode { jump_targets, .. }, PatchKind::Mode(index)) => jump_targets[index] = target_u16,
                (Instr::Jump { target_pc: dst }, PatchKind::Jump) => *dst = target_u16,
                (Instr::JumpIf { target_pc: dst, .. }, PatchKind::JumpIf) => *dst = target_u16,
                (Instr::FlipCoinJump { on_tails_pc: dst }, PatchKind::FlipCoinJump) => {
                    *dst = target_u16;
                }
                _ => unreachable!("patch site instruction kind mismatch"),
            }
        }

        let mut prog = CompiledProgram::from_instrs(this.preconditions, this.instrs);
        prog.any_preconditions = this.any_preconditions;
        Ok(prog)
    }

    /// Patch all forward jumps, finalize with `Instr::Halt`, and run strict static verification.
    pub fn build(&mut self) -> Result<CompiledProgram, BuildError> {
        let prog = self.build_unverified()?;
        verify_program(&prog)?;
        Ok(prog)
    }

    pub fn build_with_predicates(
        &mut self,
        predicates: &prizeline_core::predicates::Predicates,
    ) -> Result<CompiledProgram, BuildError> {
        let p = self.build_unverified()?;
        crate::verify_program_with_predicates(&p, predicates)?;
        Ok(p)
    }

    fn record_error(&mut self, err: BuildError) {
        if self.error.is_none() {
            self.error = Some(err);
        }
    }

    fn check_forward_label(&mut self, label: Label) {
        let current_pc = self.instrs.len();
        match self.labels.get(label.0) {
            None => self.record_error(BuildError::UnknownLabel(label)),
            Some(slot) => {
                if let Some(target_pc) = slot.bound_pc
                    && target_pc <= current_pc
                {
                    self.record_error(BuildError::BackwardJump {
                        pc: current_pc,
                        target_pc,
                    });
                }
            }
        }
    }
}

/// Compile a declarative list of `EffectStmt`s and preconditions into a verified `CompiledProgram`.
pub fn compile_program(
    preconditions: Vec<Condition>,
    body: &[EffectStmt],
) -> Result<CompiledProgram, BuildError> {
    let mut builder = ProgramBuilder::new();
    builder.preconditions(preconditions);
    builder.stmts(body);
    builder.build()
}
