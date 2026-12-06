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
use crate::{CardId, MAX_CARDS, MatchOutcome, Seat};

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

impl MatchState {
    // --- Deferred trigger FIFO queue in `scratch[128]` ---

    #[inline]
    pub(crate) fn deferred_trigger_len(&self) -> usize {
        self.scratch[0] as usize
    }

    pub(crate) fn queue_card_trigger(&mut self, actor: Seat, slot: u8, card: u8, incarnation: u16) {
        let len = self.deferred_trigger_len();
        if len == MAX_DEFERRED_TRIGGERS {
            self.scratch[1] = LIMIT_TRIGGERS;
            return;
        }
        let base = 4 + len * DEFERRED_ENTRY_BYTES;
        let [lo, hi] = incarnation.to_le_bytes();
        self.scratch[base..base + DEFERRED_ENTRY_BYTES].copy_from_slice(&[
            actor as u8,
            slot,
            card,
            lo,
            hi,
        ]);
        self.scratch[0] += 1;
    }

    // The high bit joins this public trigger to the previous trigger's timing window.
    fn mark_simultaneous_triggers(&mut self, first: usize) {
        for index in first + 1..self.deferred_trigger_len() {
            self.scratch[4 + index * DEFERRED_ENTRY_BYTES] |= 0x80;
        }
    }

    fn simultaneous_trigger_count(&self) -> usize {
        (1..self.deferred_trigger_len())
            .take_while(|&i| self.scratch[4 + i * DEFERRED_ENTRY_BYTES] & 0x80 != 0)
            .count()
            + 1
    }

    fn trigger_choice(&self, spec: &MatchSpec, index: usize) -> Action {
        let row = &self.scratch[4 + index * DEFERRED_ENTRY_BYTES..];
        let inc = u16::from_le_bytes([row[3], row[4]]);
        let slot = self.source_host(row[2]).map_or(row[1], |s| s as u8);
        let subject_slot = self
            .board
            .iter()
            .position(|s| s.is_occupied() && s.incarnation == inc)
            .map_or(NONE_U8, |s| s as u8);
        Action::ResolveTrigger {
            slot,
            def_id: spec.def_id_of(CardId(row[2])),
            subject_slot,
        }
    }

    pub(crate) fn collect_trigger_choices(&self, spec: &MatchSpec, list: &mut ActionList) {
        for i in 0..self.simultaneous_trigger_count() {
            list.push(self.trigger_choice(spec, i));
        }
    }

    pub(crate) fn resolve_trigger_choice(&mut self, spec: &MatchSpec, action: Action) {
        let pos = (0..self.simultaneous_trigger_count())
            .find(|&i| self.trigger_choice(spec, i) == action)
            .expect("legal trigger choice");
        self.scratch[4..4 + (pos + 1) * DEFERRED_ENTRY_BYTES].rotate_right(DEFERRED_ENTRY_BYTES);
        self.scratch[4] &= 1;
        self.scratch[4 + DEFERRED_ENTRY_BYTES] &= 1;
        let context = VmContext::from_u8(self.pop_frame().expect("trigger ordering").flags[3]);
        self.finish_vm_or_triggers(spec, context);
    }

    fn pop_deferred_trigger(&mut self) -> Option<DeferredTrigger> {
        let len = self.deferred_trigger_len();
        if len == 0 {
            return None;
        }
        let entry = DeferredTrigger {
            actor_seat: Seat::from_u8(self.scratch[4]),
            host_slot: self.scratch[5],
            source_card: self.scratch[6],
            host_incarnation: u16::from_le_bytes([self.scratch[7], self.scratch[8]]),
        };
        let end = 4 + len * DEFERRED_ENTRY_BYTES;
        self.scratch.copy_within(4 + DEFERRED_ENTRY_BYTES..end, 4);
        self.scratch[end - DEFERRED_ENTRY_BYTES..end].fill(0);
        self.scratch[0] -= 1;
        Some(entry)
    }

    pub(crate) fn queue_hand_trigger(
        &mut self,
        spec: &MatchSpec,
        slot: usize,
        card: CardId,
        kind: TriggerKind,
    ) {
        if spec
            .def_of(card)
            .trigger
            .is_some_and(|trig| trig.kind == kind)
        {
            self.queue_card_trigger(
                slot_owner(slot),
                slot as u8,
                card.0,
                self.board[slot].incarnation,
            );
        }
    }

    pub(crate) fn switch_in_play(&mut self, spec: &MatchSpec, seat: Seat, bench: usize) {
        self.swap_active_with_bench(seat, bench);
        let active = active_slot(seat);
        if self.active_seat() == seat
            && self.turn() != 0
            && self.board[bench].is_occupied()
            && !self.abilities_locked(spec, bench)
        {
            self.queue_hand_trigger(
                spec,
                bench,
                CardId(self.board[bench].root_card),
                TriggerKind::OnMoveActiveToBench,
            );
        }
        if self.active_seat() == seat && self.turn() != 0
            && !self.top_frame().is_some_and(|f| f.resume_tag == ResumeTag::AfterCheckupPromote as u8)
            && !self.abilities_locked(spec, active)
        {
            self.queue_hand_trigger(spec, active, CardId(self.board[active].root_card), TriggerKind::OnMoveBenchToActive);
        }
    }

    pub(crate) fn bench_from_zone(
        &mut self,
        spec: &MatchSpec,
        slot: usize,
        card: CardId,
        src: PickZone,
    ) {
        self.place_basic_on_slot(slot, card, false);
        self.update_bench_limits(spec);
        if src == PickZone::Hand {
            self.queue_hand_trigger(spec, slot, card, TriggerKind::OnBenchFromHand);
        }
        self.maybe_queue_stadium_bench_trigger(spec, slot_owner(slot), slot, card);
    }

    pub(crate) fn attach_energy_from_zone(
        &mut self,
        spec: &MatchSpec,
        slot: usize,
        card: CardId,
        src: PickZone,
    ) {
        self.attach_card_to_slot(slot, card, Zone::AttachedEnergy);
        if !self.energy_accepts_host(spec, slot, spec.def_of(card)) {
            self.discard_invalid_energy(spec, slot);
            return;
        }
        if self.condition_shield(spec, slot) {
            self.board[slot].special_conditions = 0;
        }
        if src == PickZone::Hand {
            let first=self.deferred_trigger_len();
            self.queue_hand_trigger(spec, slot, card, TriggerKind::OnAttachFromHand);
            for listener in seat_slot_range(slot_owner(slot)) {
                if self.board[listener].is_occupied() && !self.abilities_locked(spec, listener) {
                    let source = self.board[listener].root_card;
                    if spec.def_of(CardId(source)).trigger.is_some_and(|t| t.kind == TriggerKind::OnOwnerAttachEnergyFromHand) {
                        self.queue_card_trigger(slot_owner(slot), listener as u8, source, self.board[slot].incarnation);
                    }
                }
            }
            self.mark_simultaneous_triggers(first);
        }
    }

    /// Queue active Stadium's `OnBasicNonDarknessBenchedDuringTurn` trigger if a Basic
    /// non-Darkness creature was placed onto Bench during the benching player's turn.
    pub(crate) fn maybe_queue_stadium_bench_trigger(
        &mut self,
        spec: &MatchSpec,
        benched_seat: Seat,
        slot: usize,
        card: CardId,
    ) {
        if self.header.turn == 0 || benched_seat != self.active_seat() {
            return;
        }
        if self.header.stadium_card == NONE_U8 {
            return;
        }
        let stad_def = spec.def_of(CardId(self.header.stadium_card));
        let Some(trig) = stad_def.trigger else {
            return;
        };
        if trig.kind != TriggerKind::OnBasicNonDarknessBenchedDuringTurn {
            return;
        }
        let card_def = spec.def_of(card);
        if !card_def.is_basic_creature() || card_def.element == Element::Darkness {
            return;
        }
        let inc = self.board[slot].incarnation;
        self.queue_card_trigger(
            Seat::from_u8(self.header.stadium_owner),
            slot as u8,
            self.header.stadium_card,
            inc,
        );
    }

    /// Capture any `OnActiveDamagedByOppAttack` Tool trigger on `def_slot` before KO resolution.
    pub(crate) fn capture_active_damaged_tool_triggers(
        &mut self,
        spec: &MatchSpec,
        def_slot: usize,
        attacker_incarnation: u16,
    ) {
        if !self.board[def_slot].is_occupied() {
            return;
        }
        let owner = slot_owner(def_slot);
        let root = self.board[def_slot].root_card;
        if !self.abilities_locked(spec, def_slot)
            && spec
                .def_of(CardId(root))
                .trigger
                .is_some_and(|t| t.kind == TriggerKind::OnActiveDamagedByOppAttack)
        {
            self.queue_card_trigger(owner, def_slot as u8, root, attacker_incarnation);
        }
        let mut cur = self.board[def_slot].attach_head;
        while cur != NONE_U8 {
            if (self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                || (self.cards[cur as usize].zone == Zone::AttachedTool as u8
                    && !self.stadium_has(spec, crate::PassiveEffect::DisableAllToolsStadium)))
                && let Some(trig) = spec.def_of(CardId(cur)).trigger
                && trig.kind == TriggerKind::OnActiveDamagedByOppAttack
            {
                self.queue_card_trigger(owner, def_slot as u8, cur, attacker_incarnation);
            }
            cur = self.cards[cur as usize].next;
        }
    }

    fn queue_knockout_triggers(&mut self, spec: &MatchSpec) -> bool {
        let first = self.deferred_trigger_len();
        let owner = self.active_seat().opponent();
        for slot in seat_slot_range(owner) {
            let body = self.board[slot];
            if !body.is_occupied()
                || body.flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE == 0
                || body.flags & crate::state::SLOT_KO_TRIGGER_QUEUED != 0
                || body.damage < self.effective_hp(spec, slot)
            {
                continue;
            }
            self.board[slot].flags |= crate::state::SLOT_KO_TRIGGER_QUEUED;
            let mut card = body.root_card;
            while card != NONE_U8 {
                let enabled = if card == body.root_card {
                    !self.abilities_locked(spec, slot)
                } else {
                    self.cards[card as usize].zone != Zone::AttachedTool as u8
                        || !self.stadium_has(spec, crate::PassiveEffect::DisableAllToolsStadium)
                };
                if enabled
                    && spec
                        .def_of(CardId(card))
                        .trigger
                        .is_some_and(|t| t.kind == TriggerKind::OnHostKnockedOutByOppAttack)
                {
                    self.queue_card_trigger(owner, slot as u8, card, body.lethal_attacker);
                }
                card = if card == body.root_card {
                    body.attach_head
                } else {
                    self.cards[card as usize].next
                };
            }
        }
        self.mark_simultaneous_triggers(first);
        self.deferred_trigger_len() > 0
    }

    fn slot_target(&self, actor: Seat, frame: &Frame32, target: SlotTarget) -> Option<usize> {
        let slot = match target {
            SlotTarget::Host => self.resolve_host_slot(frame)?,
            SlotTarget::Selected => usize::from(frame.flags[1]),
            SlotTarget::OppActive => active_slot(actor.opponent()),
            SlotTarget::TriggerSubject if frame.flags[0] == TRIGGER_SOURCE_HOST => self
                .board
                .iter()
                .position(|s| s.is_occupied() && s.incarnation == frame.actor_incarnation)?,
            SlotTarget::TriggerSubject => return None,
        };
        self.board.get(slot)?.is_occupied().then_some(slot)
    }

    fn attachment_for_action(&self, spec: &MatchSpec, card: CardId, action: SlotAction) -> bool {
        let row = self.cards[usize::from(card.0)];
        match action {
            SlotAction::DiscardTool => row.zone == Zone::AttachedTool as u8,
            SlotAction::DiscardEnergy { special_only } => {
                row.zone == Zone::AttachedEnergy as u8
                    && (!special_only
                        || spec.def_of(card).energy_kind == Some(crate::EnergyKind::Special))
            }
            _ => false,
        }
    }

    fn source_host(&self, card: u8) -> Option<usize> {
        let row = self.cards.get(card as usize)?;
        (row.zone == Zone::BoardRoot as u8
            || row.zone == Zone::AttachedEnergy as u8
            || row.zone == Zone::AttachedTool as u8)
            .then_some(usize::from(row.host))
    }

    fn note_hidden_condition(&mut self, cond: Condition) {
        if matches!(
            cond,
            Condition::HasZoneMatching {
                zone: PickZone::Hand | PickZone::Deck,
                ..
            } | Condition::CanEvolutionSkip
        ) {
            self.scratch[crate::state::HIDDEN_CONDITION_READ] = 1;
        }
    }

    // --- Pure Condition & BoardFilter evaluation ---

    pub(crate) fn slot_matches_board_filter(
        &self,
        spec: &MatchSpec,
        slot: usize,
        filter: BoardFilter,
    ) -> bool {
        self.slot_matches_board_filter_from(spec, slot, filter, None)
    }

    pub(crate) fn slot_matches_board_filter_from(
        &self,
        spec: &MatchSpec,
        slot: usize,
        filter: BoardFilter,
        source_species: Option<u16>,
    ) -> bool {
        if !self.board[slot].is_occupied() {
            return false;
        }
        let def = spec.def_of(CardId(self.board[slot].root_card));
        match filter {
            BoardFilter::Pred(id) => spec.predicates.slot_pred(id).is_some_and(|p| {
                use crate::predicates::Position;
                (p.position == Position::Any || (p.position == Position::Active) == is_active_slot(slot))
                    && (p.stage_mask == 0 || def.stage.is_some_and(|s| p.stage_mask & (1 << s as u8) != 0))
                    && p.element.is_none_or(|e| e == def.element)
                    && (p.trait_any == 0 || p.trait_any & def.trait_mask != 0)
                    && p.rule_box.is_none_or(|b| b == def.has_rule_box)
                    && p.intrinsic_bench_damage_shield.is_none_or(|b| b == def.is_tera)
                    && p.damaged.is_none_or(|b| b == (self.board[slot].damage != 0))
                    && p.has_tool.is_none_or(|b| b == self.slot_has_tool(slot))
                    && p.has_special_energy.is_none_or(|b| b == self.slot_has_attached_energy(spec,slot,true))
                    && p.live_ability.is_none_or(|b| b == self.has_ability(spec,slot))
            }),
            BoardFilter::RuleBox => def.has_rule_box,
            BoardFilter::HasSpecies(id) => def.species_id == id,
            BoardFilter::HasTrait(mask) => def.trait_mask & mask != 0,
            BoardFilter::BenchOfElement(elem) => !is_active_slot(slot) && def.element == elem,
            BoardFilter::BenchAndNonRuleBox => !is_active_slot(slot) && !def.has_rule_box,
            BoardFilter::Tera => def.is_tera,
            BoardFilter::Any => true,
            BoardFilter::ActiveOnly => is_active_slot(slot),
            BoardFilter::BenchOnly => !is_active_slot(slot),
            BoardFilter::Basic => def.stage == Some(Stage::Basic),
            BoardFilter::Stage1 => def.stage == Some(Stage::Stage1),
            BoardFilter::Stage2 => def.stage == Some(Stage::Stage2),
            BoardFilter::Damaged => self.board[slot].damage > 0,
            BoardFilter::HasElement(elem) => def.element == elem,
            BoardFilter::HasAttachedEnergy { special_only } => {
                self.slot_has_attached_energy(spec, slot, special_only)
            }
            BoardFilter::Evolution => matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2)),
            BoardFilter::RuleBoxWithoutTrait(mask) => def.has_rule_box && def.trait_mask & mask == 0,
            BoardFilter::HasTraitAndElement(mask, elem) => {
                def.trait_mask & mask != 0 && def.element == elem
            }
            BoardFilter::HasTool => self.slot_has_tool(slot),
            BoardFilter::BenchWithTrait(mask) => !is_active_slot(slot) && def.trait_mask & mask != 0,
            BoardFilter::BenchOfElementExcludingSourceSpecies(elem) => {
                !is_active_slot(slot)
                    && def.element == elem
                    && source_species.is_none_or(|sp| def.species_id != sp)
            }
            BoardFilter::DamagedWithTrait(mask) => {
                self.board[slot].damage > 0 && def.trait_mask & mask != 0
            }
            BoardFilter::BenchHasSpecies(id) => !is_active_slot(slot) && def.species_id == id,
            BoardFilter::DamagedActiveWithMinEnergy(min_energy) => {
                is_active_slot(slot)
                    && self.board[slot].damage > 0
                    && self.attached_energy_units(spec, slot) >= min_energy
            }
            BoardFilter::EvolutionOfElement(elem) => {
                matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2)) && def.element == elem
            }
            BoardFilter::ActiveAndRuleBox => is_active_slot(slot) && def.has_rule_box,
            BoardFilter::ActiveWithTrait(mask) => is_active_slot(slot) && def.trait_mask & mask != 0,
            BoardFilter::BenchAndRuleBox => !is_active_slot(slot) && def.has_rule_box,
            BoardFilter::TwoSpecies(a, b) => def.species_id == a || def.species_id == b,
            BoardFilter::BasicWithTrait(mask) => def.is_basic_creature() && def.trait_mask & mask != 0,
            BoardFilter::EvolvedOfElement(elem) => {
                def.element == elem && self.board[slot].evo_head != NONE_U8
            }
        }
    }

    /// Evaluate a bytecode `Condition` at runtime (no hand card excluded).
    pub(crate) fn eval_condition(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        last_count: u8,
        cond: Condition,
    ) -> bool {
        let source = host_slot
            .filter(|&s| self.board[s].is_occupied())
            .map(|s| CardId(self.board[s].root_card));
        self.eval_condition_excluding(spec, seat, host_slot, last_count, (source, None), cond)
    }

    /// Evaluate all `CompiledProgram::preconditions`, optionally excluding a Trainer card
    /// currently in hand (at legality-check time before it is played).
    pub(crate) fn eval_program_preconditions(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        source: Option<CardId>,
        pid: ProgramId,
    ) -> bool {
        self.eval_attack_program_preconditions(spec, seat, host_slot, source, pid, None)
    }

    pub(crate) fn eval_attack_program_preconditions(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        source: Option<CardId>,
        pid: ProgramId,
        attack_idx: Option<u8>,
    ) -> bool {
        let source = source.or_else(|| {
            host_slot
                .filter(|&s| self.board[s].is_occupied())
                .map(|s| CardId(self.board[s].root_card))
        });
        let exclude_hand_card =
            source.filter(|c| self.cards[c.0 as usize].zone == Zone::Hand as u8);
        let prog = spec.program(pid);
        let matches = |&cond: &Condition| {
            self.eval_condition_for_attack(
                spec,
                seat,
                host_slot,
                0,
                (source, exclude_hand_card),
                attack_idx,
                cond,
            )
        };
        prog.preconditions.iter().all(matches)
            && (prog.any_preconditions.is_empty() || prog.any_preconditions.iter().any(matches))
    }

    pub(crate) fn eval_condition_excluding(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        last_count: u8,
        cards: (Option<CardId>, Option<CardId>),
        cond: Condition,
    ) -> bool {
        self.eval_condition_for_attack(spec, seat, host_slot, last_count, cards, None, cond)
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_condition_for_attack(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        last_count: u8,
        (source, exclude_hand_card): (Option<CardId>, Option<CardId>),
        attack_idx: Option<u8>,
        cond: Condition,
    ) -> bool {
        match cond {
            Condition::ActiveMatches { seat: owner, filter } => self.slot_matches_board_filter_from(
                spec, active_slot(resolve_seat(seat, owner)), filter, source.map(|c| spec.def_of(c).species_id)),
            Condition::HostMatches(filter) => host_slot.is_some_and(|s| self.slot_matches_board_filter_from(
                spec, s, filter, source.map(|c| spec.def_of(c).species_id))),
            Condition::HostRemainingHpAtMost(n) => host_slot.is_some_and(|s| self.board[s].is_occupied()
                && self.effective_hp(spec, s).saturating_sub(self.board[s].damage) <= n),
            Condition::SupporterPlayedThisTurn { trait_mask } => seat == self.active_seat()
                && self.seat_flags(seat) & crate::state::SEAT_FLAG_SUPPORTER_PLAYED != 0
                && (trait_mask == 0 || self.played_supporter_traits() & trait_mask != 0),
            Condition::AttackUsedLastOwnTurn {def,slot} | Condition::AttackUnusedLastOwnTurn {def,slot} => {
                let expiry = if seat == self.active_seat() {self.turn().saturating_add(1)} else {self.turn().saturating_add(2)};
                let used = self.effects[..usize::from(self.header.effect_len)].iter().any(|e|
                    e.kind == crate::EffectKind::AttackHistory as u8 && e.subject_seat == seat as u8 && e.expiry_turn == expiry && e.param == def.0 && e.reserved[0] == slot);
                used == matches!(cond, Condition::AttackUsedLastOwnTurn {..})
            }
            Condition::HostMovedToActiveThisTurn => host_slot.is_some_and(|s| self.board[s].is_occupied() && self.board[s].flags & crate::state::SLOT_MOVED_TO_ACTIVE != 0),
            Condition::HandSizesEqual => self.piles[hand_pile(seat)].len == self.piles[hand_pile(seat.opponent())].len,
            Condition::HandSize { seat: owner, cmp, n } => {
                let size = self.piles[hand_pile(resolve_seat(seat, owner))].len;
                match cmp {
                    crate::bytecode::Comparison::Lt => size < n,
                    crate::bytecode::Comparison::Eq => size == n,
                    crate::bytecode::Comparison::Gt => size > n,
                }
            }
            Condition::FirstTurnOnly => self.active_seat() == seat && (1..=2).contains(&self.header.turn),
            Condition::HostDamageCountersAtLeast(n) => host_slot.is_some_and(|s|
                self.board[s].is_occupied() && self.board[s].damage / 10 >= u16::from(n)),
            Condition::HandSizeExactExcludingSelf(n) => {
                let excluded = exclude_hand_card.is_some_and(|c| self.cards[c.0 as usize].zone == Zone::Hand as u8
                    && self.cards[c.0 as usize].owner == seat as u8);
                self.piles[hand_pile(seat)].len.saturating_sub(u8::from(excluded)) == n
            }
            Condition::AllOwnBoardMatch(filter) => seat_slot_range(seat).filter(|&s| self.board[s].is_occupied())
                .all(|s| self.slot_matches_board_filter_from(spec, s, filter, source.map(|c| spec.def_of(c).species_id))),
            Condition::OwnActiveMatches(filter) => self.slot_matches_board_filter_from(
                spec, active_slot(seat), filter, source.map(|c| spec.def_of(c).species_id)),
            Condition::OppAttackDamageKoLastTurn => self.header.flags[seat as usize] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0
                && self.header.ko_by_attack[seat as usize],
            Condition::OwnActiveHasAbilityWithTrait(mask) => {
                let slot = active_slot(seat);
                self.slot_matches_board_filter(spec, slot, BoardFilter::HasTrait(mask))
                    && self.has_ability(spec, slot)
            }
            Condition::OppAttackDamageKoLastTurnWithTrait(mask) => self.header.flags[seat as usize] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0
                && self.ko_attack_traits[seat as usize] & mask != 0,
            Condition::OppKoLastTurnWithTrait(mask) => self.header.flags[seat as usize] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0
                && self.ko_traits[seat as usize] & mask != 0,
            Condition::OppActiveHasRuleBox => self.slot_matches_board_filter(
                spec,
                active_slot(seat.opponent()),
                BoardFilter::RuleBox,
            ),
            Condition::StadiumInPlay => self.header.stadium_card != NONE_U8,
            Condition::HostHasSpecialCondition => host_slot.is_some_and(|s| {
                self.board[s].is_occupied() && self.board[s].special_conditions != 0
            }),
            Condition::LastCountAtLeast(n) => last_count >= n,
            Condition::BoardCountAtLeast {
                seat: rel,
                filter,
                min,
            } => {
                let source_species = source.map(|c| spec.def_of(c).species_id);
                seat_slot_range(resolve_seat(seat, rel))
                    .filter(|&s| {
                        self.slot_matches_board_filter_from(spec, s, filter, source_species)
                    })
                    .count()
                    >= usize::from(min)
            }
            Condition::OppActiveHasSpecialCondition => {
                let slot = &self.board[active_slot(seat.opponent())];
                slot.is_occupied() && slot.special_conditions != 0
            }
            Condition::OppActiveDamageCountersEqual(count) => {
                let slot = &self.board[active_slot(seat.opponent())];
                slot.is_occupied() && slot.damage / 10 == u16::from(count)
            }
            Condition::OppKoLastTurn => {
                (self.header.flags[seat as usize] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN) != 0
            }
            Condition::MorePrizesThanOpp => {
                self.piles[prize_pile(seat)].len > self.piles[prize_pile(seat.opponent())].len
            }
            Condition::OppPrizesAtMost(n) => self.piles[prize_pile(seat.opponent())].len <= n,
            Condition::OwnPrizesEqual(n) => self.piles[prize_pile(seat)].len == n,
            Condition::HostHasEnergy(elem) => {
                if let Some(slot) = host_slot
                    && self.board[slot].is_occupied()
                {
                    let pool = self.attached_energy_pool(spec, slot);
                    if elem == Element::Colorless {
                        pool.iter().copied().any(|c| c > 0)
                    } else {
                        self.energy_units_matching(spec, slot, &[elem]) > 0
                    }
                } else {
                    false
                }
            }
            Condition::HostHasElement(elem) => {
                if let Some(slot) = host_slot
                    && self.board[slot].is_occupied()
                {
                    spec.def_of(CardId(self.board[slot].root_card)).element == elem
                } else {
                    false
                }
            }
            Condition::HasHandDiscardable(min_count) => {
                let mut avail = self.piles[hand_pile(seat)].len;
                if let Some(ex) = exclude_hand_card
                    && self.cards[ex.0 as usize].zone == Zone::Hand as u8
                    && self.cards[ex.0 as usize].owner == seat as u8
                {
                    avail = avail.saturating_sub(1);
                }
                avail >= min_count
            }
            Condition::HandNonEmpty(rel) => {
                let target = resolve_seat(seat, rel);
                self.piles[hand_pile(target)].len
                    > u8::from(exclude_hand_card.is_some_and(|c| {
                        self.cards[c.0 as usize].zone == Zone::Hand as u8
                            && self.cards[c.0 as usize].owner == target as u8
                    }))
            }
            Condition::HasBenchSpace(rel) => self
                .first_empty_bench_slot(resolve_seat(seat, rel))
                .is_some(),
            Condition::HasBenchCreature(rel) => self.bench_count(resolve_seat(seat, rel)) > 0,
            Condition::HasZoneMatching {
                seat: rel,
                zone,
                filter,
                min,
            } => {
                let target = resolve_seat(seat, rel);
                let pile = pick_zone_pile(target, zone);
                let source_species = source.map(|c| spec.def_of(c).species_id);
                let mut matched = 0u8;
                let mut cur = self.piles[pile].head;
                while cur != NONE_U8 {
                    let cid = CardId(cur);
                    if exclude_hand_card != Some(cid)
                        && spec.def_of(cid).matches_in(spec, filter, source_species)
                    {
                        matched = matched.saturating_add(1);
                        if matched >= min {
                            return true;
                        }
                    }
                    cur = self.cards[cur as usize].next;
                }
                matched >= min
            }
            Condition::HasBoardMatching { seat: rel, filter } => {
                let target = resolve_seat(seat, rel);
                let source_species = source.map(|c| spec.def_of(c).species_id);
                seat_slot_range(target)
                    .any(|s| self.slot_matches_board_filter_from(spec, s, filter, source_species))
            }
            Condition::CanSearchAndEvolveFromDeck => self.can_search_and_evolve(spec, seat),
            Condition::CanEvolutionSkip => self.has_any_evolution_skip(spec, seat),
            Condition::DeckNonEmpty(rel) => self.piles[deck_pile(resolve_seat(seat, rel))].len > 0,
            Condition::LastCountPositive => last_count > 0,
            Condition::HostIsActive => {
                host_slot.is_some_and(|s| self.board[s].is_occupied() && is_active_slot(s))
            }
            Condition::HostHasCondition(mask) => host_slot.is_some_and(|s| {
                self.board[s].is_occupied() && self.board[s].special_conditions & mask != 0
            }),
            Condition::HostDamaged => {
                host_slot.is_some_and(|s| self.board[s].is_occupied() && self.board[s].damage > 0)
            }
            Condition::HandSizeBelow(limit) => {
                let mut len = self.piles[hand_pile(seat)].len;
                if let Some(ex) = exclude_hand_card
                    && self.cards[ex.0 as usize].zone == Zone::Hand as u8
                    && self.cards[ex.0 as usize].owner == seat as u8
                {
                    len = len.saturating_sub(1);
                }
                len < limit
            }
            Condition::OppPrizesEqual(n) => self.piles[prize_pile(seat.opponent())].len == n,
            Condition::HostExtraEnergyAtLeast(extra) => {
                let Some(slot) = host_slot.filter(|&s| self.board[s].is_occupied()) else {
                    return false;
                };
                let atk_idx = attack_idx.map(usize::from).or_else(|| {
                    self.top_frame()
                        .and_then(|f| (f.flags[7] & 0x7F).checked_sub(1))
                        .map(usize::from)
                });
                let Some(atk) = atk_idx.and_then(|i| {
                    self.attack_at(spec, slot, i)
                }) else {
                    return false;
                };
                let eff_total = self.attack_cost_total(spec,slot,atk_idx.unwrap(),atk.cost);
                self.attached_energy_units(spec, slot) >= eff_total.saturating_add(extra)
            }
            Condition::HostAttachedEnergyCardsAtLeast { filter, min } => {
                let Some(slot) = host_slot.filter(|&s| self.board[s].is_occupied()) else {
                    return false;
                };
                self.count_host_matching_energy_cards(spec, slot, filter) >= min
            }
            Condition::HostEnergyUnitsAtLeast { element, min } => {
                let Some(slot) = host_slot.filter(|&s| self.board[s].is_occupied()) else {
                    return false;
                };
                let units = match element {
                    Some(e) => self.energy_units_matching(spec, slot, &[e]),
                    None => self.energy_units_matching(spec, slot, &[]),
                };
                units >= u16::from(min)
            }
            Condition::CanMoveEnergy { src, dst, energy } => {
                let ins = Instr::MoveEnergyBetween { src, dst, energy, max: 1 };
                seat_slot_range(seat).any(|s| {
                    self.energy_move_source(spec, ins, s)
                        && seat_slot_range(seat).any(|d| self.energy_move_dest(spec, ins, s, d))
                })
            }
        }
    }

    fn deck_evolution_base(&self, spec: &MatchSpec, slot: usize) -> bool {
        let board = self.board[slot];
        self.header.turn > 2 && board.is_occupied() && board.turn_entered < self.header.turn
            && board.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0
            && spec.def_of(CardId(board.root_card)).is_basic_creature()
    }

    fn deck_evolution_target(&self, spec: &MatchSpec, ins: Instr, slot: usize) -> bool {
        if let Instr::SearchEvolution {
            target,
            ignore_timing,
            chain_stage2,
            ..
        } = ins
        {
            let body = self.board[slot];
            self.slot_matches_board_filter_from(spec, slot, target, self.vm_source_species(spec))
                && (!chain_stage2 || spec.def_of(CardId(body.root_card)).is_basic_creature())
                && (ignore_timing
                    || (self.turn() > 2
                        && body.turn_entered < self.turn()
                        && body.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0))
        } else {
            self.deck_evolution_base(spec, slot)
        }
    }

    fn deck_evolution_matches(
        &self,
        spec: &MatchSpec,
        ins: Instr,
        slot: usize,
        def: &CardDef,
    ) -> bool {
        if !self.deck_evolution_target(spec, ins, slot) {
            return false;
        }
        let target = spec.def_of(CardId(self.board[slot].root_card));
        let stage = match target.stage {
            Some(Stage::Basic) => Stage::Stage1,
            Some(Stage::Stage1) => Stage::Stage2,
            _ => return false,
        };
        self.evolves_onto(spec, slot, def, stage)
    }

    fn can_search_and_evolve(&self, spec: &MatchSpec, actor: Seat) -> bool {
        self.piles[deck_pile(actor)].len != 0
            && seat_slot_range(actor).any(|s| self.deck_evolution_base(spec, s))
    }

    fn evolves_onto(&self, spec: &MatchSpec, slot: usize, card: &CardDef, stage: Stage) -> bool {
        self.board[slot].is_occupied() && !card.enter_only_via_effect && card.stage == Some(stage)
            && card.evolves_from_species == Some(spec.def_of(CardId(self.board[slot].root_card)).species_id)
    }

    fn has_any_evolution_skip(&self, spec: &MatchSpec, seat: Seat) -> bool {
        if self.header.turn <= 2 {
            return false;
        }
        seat_slot_range(seat).any(|slot| self.slot_has_evolution_skip_target(spec, seat, slot))
    }

    fn slot_has_evolution_skip_target(&self, spec: &MatchSpec, seat: Seat, slot: usize) -> bool {
        let s = &self.board[slot];
        if !s.is_occupied() || s.turn_entered >= self.header.turn {
            return false;
        }
        let basic_def = spec.def_of(CardId(s.root_card));
        if !basic_def.is_basic_creature() {
            return false;
        }
        let mut cur = self.piles[hand_pile(seat)].head;
        while cur != NONE_U8 {
            if stage2_can_skip_onto_basic(spec, basic_def, spec.def_of(CardId(cur))) {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }

    // --- Visibility / noninterference helpers queried by `view.rs` and `state.rs` ---

    /// Returns `Some(deck_owner)` when `viewer` is currently viewing `deck_owner`'s deck
    /// inside either a legacy deck search prompt or a VM `PickFromZone { src: Deck }` prompt.
    pub(crate) fn active_deck_search_owner(&self, spec: &MatchSpec, viewer: Seat) -> Option<Seat> {
        if self.phase() != Phase::AwaitPrompt || self.chooser() != viewer {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseDeckSearchCard => Some(viewer),
            PromptKind::VmChooseCardDef => {
                let frame = self.top_frame()?;
                if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
                    return None;
                }
                let ins = *spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)?;
                match (frame.stage, ins) {
                    (1, Instr::SwapHostWithDeckCard { .. }) => Some(viewer),
                    (2, Instr::SearchAttachToChosenBoard { .. }) => Some(viewer),
                    (1, Instr::SearchAndEvolveHostFromDeck) | (1 | 3, Instr::SearchAndEvolveFromDeck | Instr::SearchEvolution { .. }) | (1 | 2, Instr::SearchDeckPairToHand { .. }) | (1..=3, Instr::SearchDeckTripleToHand { .. }) => Some(viewer),
                    (
                        1,
                        Instr::PickFromZone {
                            zone_owner,
                            src: PickZone::Deck,
                            ..
                        },
                    ) => Some(resolve_seat(Seat::from_u8(frame.actor_seat), zone_owner)),
                    (
                        2,
                        Instr::AttachToDistinctTargets {
                            src: PickZone::Deck,
                            ..
                        },
                    ) => Some(Seat::from_u8(frame.actor_seat)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Returns true when `viewer` just picked a card from their own deck under `SplitHandAndAttach`
    /// and is now choosing a board slot to attach it to (deck still unshuffled, separate from prizes).
    pub(crate) fn is_vm_deck_split_attach_slot(&self, spec: &MatchSpec, viewer: Seat) -> bool {
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() != viewer
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseSlot
        {
            return false;
        }
        let Some(frame) = self.top_frame() else {
            return false;
        };
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec || frame.stage != 2 {
            return false;
        }
        let Some(&ins) = spec
            .program(ProgramId(frame.program_id))
            .instrs
            .get(frame.pc as usize)
        else {
            return false;
        };
        matches!(
            ins,
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                dest: PickDest::SplitHandAndAttach | PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_),
                ..
            }
        )
    }

    /// Actor of a pending `PickFromZone { dest: ActorTopDeckOrdered }` whose held cards (in
    /// the actor's reveal pile, in pick order = final top order) still await placement.
    /// When `actor` is mid-prompt on a `TopDeckPick`/`BottomDeckPick` with `picked > 0`,
    /// return its `(filter, source_species)` so filtered split resampling only places
    /// eligible cards in the already-picked `Zone::Hand` slots.
    pub(crate) fn active_top_deck_pick_filter(
        &self,
        spec: &MatchSpec,
        actor: Seat,
    ) -> Option<(CardFilter, Option<u16>, usize)> {
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() != actor
            || PromptKind::from_u8(self.header.prompt_kind) != PromptKind::VmChooseCardDef
        {
            return None;
        }
        let frame = self.top_frame()?;
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec || frame.flags[4] == 0 {
            return None;
        }
        let picked = frame.flags[4] as usize;
        match *spec
            .program(ProgramId(frame.program_id))
            .instrs
            .get(frame.pc as usize)?
        {
            Instr::TopDeckPick {
                filter,
                reveal_public: false,
                dest: PickDest::ActorHand,
                ..
            }
            | Instr::BottomDeckPick {
                filter,
                reveal_public: false,
                ..
            } => Some((filter, self.vm_source_species(spec), picked)),
            _ => None,
        }
    }

    pub(crate) fn pending_ordered_top_actor(&self, spec: &MatchSpec) -> Option<Seat> {
        let frame = self.top_frame()?;
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec
            || !matches!(self.phase(), Phase::AwaitPrompt | Phase::AwaitChance)
        {
            return None;
        }
        matches!(
            spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
            Some(Instr::PickFromZone { dest: PickDest::ActorTopDeckOrdered, .. })
        )
        .then(|| Seat::from_u8(frame.actor_seat))
    }

    pub(crate) fn pending_guess_card(&self, spec: &MatchSpec) -> Option<CardId> {
        let frame = self.top_frame()?;
        (self.phase() == Phase::AwaitPrompt
            && self.header.prompt_kind == PromptKind::VmChooseCount as u8
            && frame.resume_tag == ResumeTag::VmExec as u8
            && frame.stage == 2
            && matches!(
                spec.program(ProgramId(frame.program_id))
                    .instrs
                    .get(frame.pc as usize),
                Some(Instr::GuessHiddenStat)
            ))
        .then_some(CardId(frame.flags[4]))
    }

    pub fn announced_species(&self, spec: &MatchSpec) -> Option<u16> {
        self.pending_guess_card(spec)
            .map(|card| spec.def_of(card).species_id)
    }

    /// A privately selected attachment must remain eligible after hidden resampling.
    pub(crate) fn hidden_attachment_constraint(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
    ) -> Option<(CardId, CardFilter, Option<Element>)> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || self.chooser() == viewer
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        if frame.stage != 2 {
            return None;
        }
        let Instr::PickFromZone {
            dest: PickDest::SplitHandAndAttach | PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_),
            filter,
            distinct_elements,
            ..
        } = spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize]
        else {
            return None;
        };
        let held = CardId(self.piles[reveal_pile(self.chooser())].head);
        let _ = distinct_elements;
        Some((held, filter, None))
    }

    /// Public slot choices already announced in this instruction, with absent slots set to NONE_U8.
    pub(crate) fn vm_prompt_context(&self, spec: &MatchSpec) -> Option<[u8; 3]> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || frame.resume_tag != ResumeTag::VmExec as u8
            || !matches!(
                PromptKind::from_u8(self.header.prompt_kind),
                PromptKind::VmChooseSlot | PromptKind::VmChooseCount | PromptKind::VmChooseCardDef
            )
        {
            return None;
        }
        match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::MoveDamageCounters { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
                if frame.stage >= 3 {
                    frame.flags[5]
                } else {
                    NONE_U8
                },
            ]),
            Instr::PickFromZone {
                dest:
                    PickDest::SplitHandAndAttach
                    | PickDest::AttachToChosenActorSlots
                    | PickDest::AttachToMatchingActorSlots(_)
                    | PickDest::AttachToSelectedSlot,
                ..
            } if frame.stage == 2 || frame.flags[1] != NONE_U8 => {
                Some([frame.stage, NONE_U8, frame.flags[1]])
            }
            Instr::SearchAttachToChosenBoard { .. } if frame.stage == 2 =>
                Some([frame.stage, NONE_U8, frame.flags[1]]),
            Instr::EvolutionSkipBasicToStage2 => Some([
                frame.stage,
                NONE_U8,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
            ]),
            Instr::DiscardTools { .. }
            | Instr::DiscardOwnBoardEnergy { .. }
            | Instr::DiscardOwnBoardEnergyFiltered { .. }
            | Instr::MoveOppDamageCounters { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[5]
                } else {
                    NONE_U8
                },
                NONE_U8,
            ]),
            Instr::SearchDeckPairToHand { .. } | Instr::SearchDeckTripleToHand { .. } => Some([frame.stage, NONE_U8, NONE_U8]),
            ins @ (Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let src = self.resolve_host_slot(frame).map_or(NONE_U8, |s| s as u8);
                let dst = if frame.stage == 2 && matches!(ins, Instr::MoveHostEnergyUnitsToChosenBench { .. }) {
                    frame.flags[5]
                } else {
                    NONE_U8
                };
                Some([frame.stage, src, dst])
            }
            Instr::MoveAttachedEnergy { .. }
            | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
            | Instr::MoveOppEnergyBetweenOppSlots
            | Instr::MoveOppActiveEnergyToBench
            | Instr::DiscardOppEnergy { .. } => Some([
                frame.stage,
                if frame.stage >= 2 {
                    frame.flags[4]
                } else {
                    NONE_U8
                },
                NONE_U8,
            ]),
            _ => None,
        }
    }

    /// Energy units still required by a pending host-energy payment or transfer.
    pub fn prompt_remaining_energy_units(&self, spec: &MatchSpec) -> Option<u8> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt || frame.resume_tag != ResumeTag::VmExec as u8 {
            return None;
        }
        match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize)? {
            Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. } => Some(frame.flags[6]),
            _ => None,
        }
    }

    /// Maximum additional cards selectable when paying the remaining energy units.
    pub fn prompt_remaining_energy_cards(&self, spec: &MatchSpec) -> Option<u8> {
        self.prompt_remaining_energy_units(spec)?;
        Some(self.top_frame()?.flags[4])
    }

    /// Selection order of allied attachment recipients, indexed from the acting Active.
    pub fn pending_attachment_hosts(&self, spec: &MatchSpec) -> Option<[u8; 9]> {
        let frame = self.top_frame()?;
        if !matches!(self.phase(), Phase::AwaitPrompt | Phase::AwaitChance)
            || frame.resume_tag != ResumeTag::VmExec as u8
            || !matches!(spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize),
                Some(Instr::SearchAttachToChosenBoard { .. }))
        {
            return None;
        }
        Some(std::array::from_fn(|k| frame.target_picks(k)))
    }

    pub fn pending_hit(&self, spec: &MatchSpec) -> Option<(ChanceKind, u8, u8)> {
        if self.phase() != Phase::AwaitChance {
            return None;
        }
        let f = self.top_frame()?;
        let kind = ChanceKind::from_u8(self.header.chance_kind);
        match kind {
            ChanceKind::DamagePreventCoin | ChanceKind::KoSurviveCoin => {
                Some((kind, f.flags[0], f.flags[1]))
            }
            ChanceKind::TargetHitCoin => {
                let Instr::TargetedHits(h) =
                    spec.program(ProgramId(f.program_id)).instrs[f.pc as usize]
                else {
                    return None;
                };
                let actor = Seat::from_u8(f.actor_seat);
                Some((
                    kind,
                    self.resolve_host_slot(f).unwrap_or(active_slot(actor)) as u8,
                    active_slot(resolve_seat(actor, h.seat)) as u8 + f.flags[6],
                ))
            }
            _ => None,
        }
    }

    pub fn allocation_owner(&self, spec: &MatchSpec) -> Option<Seat> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt
            || self.prompt_kind() != PromptKind::VmChooseSlot
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        let rel = match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::TargetedHits(h) => h.seat,
            Instr::BounceSlots { seat, .. } => seat,
            Instr::AllocateOppDamage { .. } | Instr::BenchSnipeFiltered { .. } => RelSeat::Opponent,
            _ => return None,
        };
        Some(resolve_seat(Seat::from_u8(frame.actor_seat), rel))
    }

    /// Public hit allocations to the opposing Active (index 0) and Bench (1..9),
    /// plus the number of required selections still available.
    pub fn pending_damage_allocation(&self, spec: &MatchSpec) -> Option<([u8; 9], u8)> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt || self.prompt_kind() != PromptKind::VmChooseSlot
            || frame.resume_tag != ResumeTag::VmExec as u8
        {
            return None;
        }
        let picks = match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::BenchSnipeFiltered { max_targets, filter, .. } => {
                let opp = Seat::from_u8(frame.actor_seat).opponent();
                let eligible = seat_slot_range(opp).filter(|&s| {
                    self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec))
                }).count() as u8;
                max_targets.min(eligible)
            }
            Instr::BounceSlots{seat,count,filter,..} => count.min(seat_slot_range(resolve_seat(Seat::from_u8(frame.actor_seat),seat)).filter(|&s|self.slot_matches_board_filter_from(spec,s,filter,self.vm_source_species(spec))).count() as u8),
            Instr::TargetedHits(h) if h.distinct => h.picks.min(seat_slot_range(resolve_seat(Seat::from_u8(frame.actor_seat), h.seat)).filter(|&s| self.slot_matches_board_filter_from(spec, s, h.filter, self.vm_source_species(spec))).count() as u8),
            Instr::TargetedHits(h) => h.picks,
            Instr::AllocateOppDamage { picks, .. } => picks,
            _ => return None,
        };
        Some((std::array::from_fn(|k| frame.target_picks(k)), picks.saturating_sub(frame.flags[4])))
    }

    /// Damage counters still to be placed by the pending allocation prompt
    /// (attack bench counters or VM `DistributeBenchCounters`), `None` otherwise.
    pub fn prompt_remaining_damage_counters(&self, spec: &MatchSpec) -> Option<u8> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let frame = self.top_frame()?;
        match (PromptKind::from_u8(self.header.prompt_kind), ResumeTag::from_u8(frame.resume_tag)) {
            (PromptKind::ChooseBenchCounterTarget, _) => Some(frame.flags[0]),
            (PromptKind::VmChooseSlot, ResumeTag::VmExec) => {
                match spec.program(ProgramId(frame.program_id)).instrs.get(frame.pc as usize) {
                    Some(Instr::DistributeBenchCounters { .. }) => Some(frame.flags[4]),
                    Some(Instr::MoveOppDamageCounters { max_counters }) => {
                        Some(max_counters.saturating_sub(frame.flags[4]))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Board slot whose attached card the pending prompt removes or moves, as
    /// already selected publicly by the chooser (`None` when not applicable).
    pub fn prompt_selected_host_slot(&self, spec: &MatchSpec) -> Option<u8> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseOpponentEnergyCard => {
                let frame = self.top_frame()?;
                (ResumeTag::from_u8(frame.resume_tag) == ResumeTag::TrainerHammerDiscardCard)
                    .then_some(frame.flags[0])
            }
            PromptKind::ChooseRetreatEnergy => Some(active_slot(self.chooser()) as u8),
            PromptKind::VmChooseCardDef => self
                .vm_prompt_context(spec)
                .map(|[_, src, _]| src)
                .filter(|&src| src != NONE_U8),
            _ => None,
        }
    }

    /// Physical source card of the effect that raised the pending prompt, when
    /// its frame records one (VM programs, optional triggers, deck searches).
    pub(crate) fn prompt_effect_source(&self) -> Option<CardId> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let frame = self.top_frame()?;
        matches!(
            ResumeTag::from_u8(frame.resume_tag),
            ResumeTag::VmExec
                | ResumeTag::VmConfirmTrigger
                | ResumeTag::DeckSearchHand
                | ResumeTag::DeckSearchBench
        )
        .then_some(CardId(frame.source_card))
        .filter(|c| c.0 < self.header.card_count)
    }

    /// Seat whose pile is targeted by a pending `ShuffleDeck` or `ShuffleHandToBottom` chance node.
    pub(crate) fn pending_shuffle_seat(&self) -> Seat {
        let Some(frame) = self.top_frame() else {
            return self.active_seat();
        };
        if ResumeTag::from_u8(frame.resume_tag) == ResumeTag::VmExec {
            Seat::from_u8(frame.flags[4])
        } else {
            Seat::from_u8(frame.actor_seat)
        }
    }

    // --- VM Entry & Main Execution Loop ---

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start_vm_program(
        &mut self,
        spec: &MatchSpec,
        pid: ProgramId,
        actor: Seat,
        host_slot: u8,
        selected_slot: u8,
        actor_incarnation: u16,
        source_card: u8,
        context: VmContext,
    ) {
        for &cond in &spec.program(pid).preconditions {
            self.note_hidden_condition(cond);
        }
        for &cond in &spec.program(pid).any_preconditions {
            self.note_hidden_condition(cond);
        }
        self.push_vm_program(
            spec,
            pid,
            actor,
            host_slot,
            selected_slot,
            actor_incarnation,
            source_card,
            context,
        );
        self.run_vm_loop(spec);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_vm_program(
        &mut self,
        spec: &MatchSpec,
        pid: ProgramId,
        actor: Seat,
        host_slot: u8,
        selected_slot: u8,
        actor_incarnation: u16,
        source_card: u8,
        context: VmContext,
    ) {
        let max_fuel = spec.program(pid).max_fuel;
        let mut frame = Frame32 {
            program_id: pid.0,
            pc: 0,
            actor_incarnation,
            fuel: max_fuel,
            regs: [0; 6],
            actor_seat: actor as u8,
            source_card,
            resume_tag: ResumeTag::VmExec as u8,
            stage: 0,
            flags: [0; 8],
        };
        frame.flags[0] = host_slot;
        frame.flags[1] = selected_slot;
        frame.flags[2] = 0; // last_count
        frame.flags[3] = context as u8;
        self.push_frame(frame);
    }

    /// Resolve the current board slot of the VM frame's original host creature by
    /// incarnation, tracking it across `SwitchActive` swaps and returning `None`
    /// once it has left play.
    pub(crate) fn resolve_host_slot(&self, frame: &Frame32) -> Option<usize> {
        if frame.flags[0] == TRIGGER_SOURCE_HOST {
            return self.source_host(frame.source_card);
        }
        if frame.flags[0] == NONE_U8 {
            return None;
        }
        let inc = frame.actor_incarnation;
        if inc == 0 {
            let s = frame.flags[0] as usize;
            return self.board[s].is_occupied().then_some(s);
        }
        (0..self.board.len())
            .find(|&s| self.board[s].is_occupied() && self.board[s].incarnation == inc)
    }

    /// Execute VM instructions until the top VM frame suspends on a `Decision`/`Chance`
    /// or completes (which drains deferred triggers and runs the KO checkpoint).
    pub(crate) fn run_vm_loop(&mut self, spec: &MatchSpec) {
        let mut steps_left = MAX_TOTAL_VM_STEPS;
        loop {
            let Some(&frame_copy) = self.top_frame() else {
                return;
            };
            if ResumeTag::from_u8(frame_copy.resume_tag) != ResumeTag::VmExec {
                return;
            }
            let pid = ProgramId(frame_copy.program_id);
            let prog = spec.program(pid);
            let pc = frame_copy.pc as usize;
            if self.resolution_limit().is_some() {
                return;
            }
            if steps_left == 0 {
                self.scratch[1] = LIMIT_VM_STEPS;
                return;
            }
            steps_left -= 1;
            // Effective HP may have risen since the last instruction (Stadium left, Tool
            // attached): an attack-damage KO marker below lethal is stale.
            self.clear_stale_ko_markers(spec);

            // Decrement fuel once per fresh instruction dispatch.
            if frame_copy.stage == 0 {
                let top = self.top_frame_mut().expect("vm frame exists");
                assert!(
                    top.fuel > 0,
                    "VM fuel exhausted in program {} at pc {}",
                    pid.0,
                    pc
                );
                top.fuel -= 1;
                // Clear per-instruction transient scratch slots.
                top.flags[4] = 0;
                top.flags[5] = 0;
                top.flags[6] = 0;
                top.regs = [0; 6];
            }

            let ins = prog.instrs[pc];
            self.top_frame_mut().unwrap().flags[3] &= !(VM_RECENT_DISCARD | VM_DISCARD_OPP);
            let actor = Seat::from_u8(frame_copy.actor_seat);
            let host_slot = self.resolve_host_slot(&frame_copy);
            let selected_slot = frame_copy.flags[1];
            let last_count = frame_copy.flags[2];
            let context = VmContext::from_u8(frame_copy.flags[3]);

            match ins {
                Instr::RevealTopToBench {seat,look,max,..} => {
                    let owner=resolve_seat(actor,seat);
                    for _ in 0..look {
                        let Some(card)=self.pop_pile_front(deck_pile(owner)) else {break};
                        self.on_public_deck_pop(spec,owner,card);
                        self.cards[card.0 as usize].flags=0;
                        self.push_pile_back(reveal_pile(owner),card,Zone::TempReveal,REVEAL_PUBLIC);
                        self.record_public_event(PUB_EVENT_SEARCH_REVEAL,owner,spec.def_id_of(card));
                    }
                    if max>0 && self.piles[reveal_pile(owner)].len>0 && self.first_empty_bench_slot(owner).is_some() {
                        self.prompt_vm(actor,PromptKind::VmChooseCardDef,1);
                    } else {
                        self.finish_revealed_bench(owner);
                    }
                    return;
                }
                Instr::Noop => {
                    self.advance_vm_pc();
                }
                Instr::Halt => {
                    self.finish_top_vm_frame(spec);
                    if !self.schedule_next_vm(spec, context) {
                        return;
                    }
                }
                Instr::Jump { target_pc } => {
                    self.set_vm_pc(target_pc);
                }
                Instr::JumpIf { cond, target_pc } => {
                    self.note_hidden_condition(cond);
                    if self.eval_condition_excluding(
                        spec,
                        actor,
                        host_slot,
                        last_count,
                        (
                            (frame_copy.source_card < self.header.card_count)
                                .then_some(CardId(frame_copy.source_card)),
                            None,
                        ),
                        cond,
                    ) {
                        self.set_vm_pc(target_pc);
                    } else {
                        self.advance_vm_pc();
                    }
                }
                Instr::FlipCoinJump { .. } | Instr::FlipCoinsUntilTails => {
                    if ins == Instr::FlipCoinsUntilTails {
                        self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.stage = 1;
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::VmCoinFlip as u8;
                    self.header.chance_outcomes = 2;
                    return;
                }
                Instr::Draw { seat, count } => {
                    let target = resolve_seat(actor, seat);
                    let drawn = self.draw_cards_with_spec(Some(spec), target, count as usize) as u8;
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[2] = drawn;
                    self.advance_vm_pc();
                }
                Instr::ShuffleHandIntoDeck { seat } => {
                    let target = resolve_seat(actor, seat);
                    let mut moved = 0u8;
                    while let Some(cid) = self.pop_pile_front(hand_pile(target)) {
                        self.push_pile_back(deck_pile(target), cid, Zone::Deck, 0);
                        moved = moved.saturating_add(1);
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[2] = moved;
                    top.flags[4] = target as u8;
                    top.stage = 1;
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::ShuffleDeck as u8;
                    self.header.chance_outcomes = 1;
                    return;
                }
                Instr::ShuffleHandToBottomDeck { seat } => {
                    let target = resolve_seat(actor, seat);
                    let hand = hand_pile(target);
                    let opp_known = REVEAL_PUBLIC | reveal_bit_for(target.opponent());
                    let mut moved = 0u8;
                    while let Some(cid) = self.pop_pile_front(hand) {
                        let pub_bit = if (self.cards[cid.0 as usize].reveal_mask & opp_known) != 0 {
                            REVEAL_PUBLIC
                        } else {
                            0
                        };
                        self.push_pile_back(
                            shuffle_buf_pile(target),
                            cid,
                            Zone::TempReveal,
                            crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE | pub_bit,
                        );
                        moved = moved.saturating_add(1);
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[2] = moved;
                    top.flags[4] = target as u8;
                    top.stage = 1;
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::ShuffleHandToBottom as u8;
                    self.header.chance_outcomes = 1;
                    return;
                }
                Instr::ShuffleDeck { seat } => {
                    let target = resolve_seat(actor, seat);
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = target as u8;
                    top.stage = 1;
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::ShuffleDeck as u8;
                    self.header.chance_outcomes = 1;
                    return;
                }
                Instr::TopDeckSplit { look } => {
                    let mut moved = 0u8;
                    for _ in 0..look {
                        if let Some(cid) = self.pop_pile_front(deck_pile(actor)) {
                            let keep_pub = self.deterministic_deck_pop_public(actor, cid);
                            self.on_private_deck_pop_with_spec(Some(spec), actor, cid);
                            self.push_pile_back(
                                reveal_pile(actor),
                                cid,
                                Zone::TempReveal,
                                reveal_bit_for(actor) | keep_pub,
                            );
                            moved = moved.saturating_add(1);
                        }
                    }
                    if moved == 0 {
                        self.advance_vm_pc();
                    } else if moved == 1 {
                        if let Some(cid) = self.pop_pile_front(reveal_pile(actor)) {
                            let keep_pub = self.cards[cid.0 as usize].reveal_mask & REVEAL_PUBLIC;
                            self.push_pile_back(
                                hand_pile(actor),
                                cid,
                                Zone::Hand,
                                reveal_bit_for(actor) | keep_pub,
                            );
                        }
                        self.advance_vm_pc();
                    } else {
                        self.conceal_public_in_pile(reveal_pile(actor));
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseCardDef as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::RevealOppHand { active } => {
                    self.set_opp_hand_public_reveal(actor, active);
                    let top = self.top_frame_mut().expect("vm frame");
                    if active {
                        top.flags[3] |= VM_FLAG_OPP_REVEAL;
                    } else {
                        top.flags[3] &= !VM_FLAG_OPP_REVEAL;
                    }
                    self.advance_vm_pc();
                }
                Instr::ChooseBoardSlot { seat, filter } => {
                    let target_seat = resolve_seat(actor, seat);
                    let source_species = self.vm_source_species(spec);
                    let has_match = seat_slot_range(target_seat).any(|s| {
                        self.slot_matches_board_filter_from(spec, s, filter, source_species)
                    });
                    if !has_match {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[1] = NONE_U8;
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::PickFromZone {
                    zone_owner,
                    src,
                    filter,
                    min,
                    max,
                    distinct_elements,
                    dest,
                    ..
                } => {
                    let src_seat = resolve_seat(actor, zone_owner);
                    let src_pile = pick_zone_pile(src_seat, src);
                    if matches!(dest, PickDest::RevealInHand | PickDest::AttachAllToOneChosenSlot(_)) {
                        let rounds = max.min(self.piles[src_pile].len);
                        if src == PickZone::Deck { self.mark_deck_multiset_known(actor); }
                        if rounds == 0 || self.pick_dest_capacity(spec, actor, selected_slot, dest) == 0 {
                            self.top_frame_mut().unwrap().flags[2] = 0;
                            if src == PickZone::Deck { self.queue_vm_deck_shuffle(actor); return; }
                            self.advance_vm_pc();
                            continue;
                        }
                        self.begin_group_selection(actor,rounds);
                        return;
                    }
                    if matches!(dest, PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_)) {
                        self.top_frame_mut().expect("vm frame").flags[1] = NONE_U8;
                    }
                    let dest_cap = self.pick_dest_capacity(spec, if dest == PickDest::ZoneOwnerBench { src_seat } else { actor }, selected_slot, dest);
                    let observing_hand = zone_owner == RelSeat::Opponent
                        && src == PickZone::Hand
                        && frame_copy.flags[3] & VM_FLAG_OPP_REVEAL != 0;
                    if self.piles[src_pile].len == 0 || (dest_cap == 0 && !observing_hand) {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[2] = 0;
                        self.advance_vm_pc();
                        continue;
                    }
                    if src == PickZone::Deck {
                        // Searching one's own deck: the searcher now knows its multiset.
                        // Public/opponent known-top positions stay intact on the cards (preserving
                        // deck-vs-prize constraints in resampling and surviving a declined search
                        // with no shuffle), while `known_deck_top` suppresses opponent projection
                        // during a private search and `ShuffleDeck` clears positions on shuffle.
                        self.mark_deck_multiset_known(src_seat);
                    }
                    let shuffles_after = dest == PickDest::ActorTopDeckOrdered && src == PickZone::Deck;
                    let (eff_min, eff_max) = if src == PickZone::Deck
                        || (src == PickZone::Hand && zone_owner == RelSeat::Actor && min == 0)
                    {
                        // Preserve opponent noninterference on hidden-deck or optional
                        // hidden-hand picks: always enter the private prompt while the source
                        // pile is non-empty and the destination has capacity.
                        let emax = max.min(dest_cap).min(self.piles[src_pile].len);
                        (min.min(emax), emax)
                    } else if src == PickZone::Hand && zone_owner == RelSeat::Actor {
                        let avail = self.count_pick_available(
                            spec,
                            src_pile,
                            filter,
                            dest,
                            distinct_elements,
                            0,
                        );
                        if avail == 0 {
                            (0, 0)
                        } else {
                            // Never clamp `eff_max` above `min` using hidden hand matches:
                            // once mandatory picks succeed, optional follow-up picks must
                            // remain uniformly open while cards remain in hand.
                            let emax = max.min(dest_cap).min(self.piles[src_pile].len);
                            let emin = min.min(avail).min(emax);
                            (emin, emax)
                        }
                    } else {
                        let avail = self.count_pick_available(
                            spec,
                            src_pile,
                            filter,
                            dest,
                            distinct_elements,
                            0,
                        );
                        let emax = max.min(dest_cap).min(avail);
                        let emin = min.min(emax);
                        (emin, emax)
                    };
                    if eff_max == 0 && !observing_hand {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[2] = 0;
                        if shuffles_after {
                            // The deck was searched: it is still shuffled before placement.
                            self.queue_vm_deck_shuffle(actor);
                            return;
                        }
                        self.advance_vm_pc();
                        continue;
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = 0; // picked_count
                    top.flags[5] = eff_min;
                    top.flags[6] = eff_max;
                    top.regs[0] = 0; // used_elements_mask
                    top.stage = 1;
                    self.header.chooser = actor as u8;
                    self.header.prompt_kind = PromptKind::VmChooseCardDef as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                    return;
                }
                Instr::DealScaledDamage { base, per_unit, scale, ignore_defender_effects }
                | Instr::DealScaledDamageOpts { base, per_unit, scale, ignore_defender_effects, .. } => {
                    let modifiers = match ins {
                        Instr::DealScaledDamageOpts { apply_weakness, apply_resistance, .. } => (apply_weakness, apply_resistance),
                        _ => (true, true),
                    };
                    let count = self.damage_scale(spec, actor, host_slot, last_count, scale);
                    self.deal_attack_damage_opts(
                        spec,
                        actor,
                        active_slot(actor.opponent()),
                        base.saturating_add(per_unit.saturating_mul(count)),
                        ignore_defender_effects,
                        modifiers,
                    );
                    if self.await_vm_damage() { return; }
                    self.advance_vm_pc();
                }
                Instr::DrawPerLastCount { per_card } => {
                    self.draw_cards_with_spec(Some(spec), actor, usize::from(per_card) * usize::from(last_count));
                    self.advance_vm_pc();
                }
                Instr::HealActivePerLastCount { per_card } => {
                    let amount = per_card.saturating_mul(u16::from(last_count));
                    self.reduce_slot_damage(spec, active_slot(actor), amount);
                    self.advance_vm_pc();
                }
                Instr::SelfKoHost => {
                    if let Some(slot) = host_slot
                        && self.board[slot].is_occupied()
                    {
                        let missing = self.effective_hp(spec, slot).saturating_sub(self.board[slot].damage);
                        self.add_slot_damage(spec, slot, missing);
                    }
                    self.advance_vm_pc();
                }
                Instr::PlaceCountersOnSeatActive { seat, counters } => {
                    let slot = active_slot(resolve_seat(actor, seat));
                    self.place_vm_counters(spec, slot, counters);
                    self.advance_vm_pc();
                }
                Instr::DiscardStadium => {
                    self.discard_stadium(spec);
                    self.update_bench_limits(spec);
                    self.advance_vm_pc();
                }
                Instr::ApplyHostLock { kind, turns_ahead } | Instr::ApplySlotLock { kind, turns_ahead, .. } => {
                    let target = if let Instr::ApplySlotLock {target, ..} = ins { self.slot_target(actor, &frame_copy, target) } else if matches!(kind, HostLockKind::CantRetreatOppActive | HostLockKind::OppOutgoingDamagePenalty(_)) {
                        Some(active_slot(actor.opponent()))
                    } else {
                        host_slot
                    };
                    if let Some(slot) = target
                        && self.board[slot].is_occupied()
                        && !self.vm_effect_blocked(spec, slot)
                    {
                        if kind == HostLockKind::CantUseAttackSlot
                            && (frame_copy.flags[7] & 0x80) != 0
                        {
                            self.advance_vm_pc();
                            continue;
                        }
                        let atk_slot_param = u16::from((frame_copy.flags[7] & 0x7F).saturating_sub(1));
                        let (effect, param) = match kind {
                            HostLockKind::PreventDamageAndEffects => (
                                crate::EffectKind::PreventDamageAndEffectsHost,
                                atk_slot_param,
                            ),
                            HostLockKind::CantAttack => (
                                crate::EffectKind::CantAttack,
                                atk_slot_param,
                            ),
                            HostLockKind::CantUseAttackSlot => (
                                crate::EffectKind::CantUseAttackSlot,
                                atk_slot_param,
                            ),
                            HostLockKind::CantRetreatOppActive => (
                                crate::EffectKind::CantRetreat,
                                atk_slot_param,
                            ),
                            HostLockKind::OppOutgoingDamagePenalty(amount) => (crate::EffectKind::OutgoingDamagePenalty, amount),
                            HostLockKind::PreventDamageFromBasic => (crate::EffectKind::PreventDamageFromBasic, 0),
                            HostLockKind::PreventDamageFromEvolution => (crate::EffectKind::PreventDamageFromEvolution, 0),
                            HostLockKind::NoWeakness => (crate::EffectKind::NoWeakness, 0),
                            HostLockKind::IncreaseDamageTaken(amount) => (crate::EffectKind::IncreaseDamageTaken, amount),
                            HostLockKind::PreventDamageAndEffectsFromFilter(_) => (crate::EffectKind::PreventDamageAndEffectsFromFilter, frame_copy.program_id),
                            HostLockKind::ReduceDamageTaken(amount) => {
                                (crate::EffectKind::ReduceDamageTakenHost, amount)
                            }
                        };
                        let [lo,hi] = if matches!(kind, HostLockKind::PreventDamageAndEffectsFromFilter(_)) {frame_copy.pc.to_le_bytes()} else {[0;2]};
                        self.push_effect(Effect16 {
                            reserved: [lo,hi,0,0,0],
                            kind: effect as u8,
                            subject_incarnation: self.board[slot].incarnation,
                            source_card: frame_copy.source_card,
                            subject_seat: slot_owner(slot) as u8,
                            expiry_turn: self.header.turn.saturating_add(u16::from(turns_ahead)),
                            expiry_phase: Phase::TurnStartDraw as u8,
                            param,
                            ..Effect16::default()
                        });
                    }
                    self.advance_vm_pc();
                }
                Instr::AddTurnDamageBoost { .. } => {
                    let [lo, hi] = frame_copy.pc.to_le_bytes();
                    self.push_effect(Effect16 {
                        kind: crate::EffectKind::TurnDamageBoost as u8,
                        subject_seat: actor as u8,
                        param: frame_copy.program_id,
                        source_card: frame_copy.source_card,
                        reserved: [lo, hi, 0, 0, 0],
                        expiry_turn: self.header.turn.saturating_add(1),
                        expiry_phase: Phase::TurnStartDraw as u8,
                        ..Effect16::default()
                    });
                    self.advance_vm_pc();
                }
                Instr::ChooseMode {
                    count,
                    jump_targets,
                    mode_conds,
                } => {
                    let source_card =
                        (frame_copy.source_card != NONE_U8).then_some(CardId(frame_copy.source_card));
                    let mut legal_modes = [0u8; 3];
                    let mut n_legal = 0usize;
                    for (m, cond_opt) in mode_conds
                        .iter()
                        .copied()
                        .enumerate()
                        .take(usize::from(count.min(3)))
                    {
                        if let Some(cond) = cond_opt {
                            self.note_hidden_condition(cond);
                        }
                        let ok = cond_opt.is_none_or(|cond| {
                            self.eval_condition_excluding(
                                spec,
                                actor,
                                host_slot,
                                last_count,
                                (source_card, None),
                                cond,
                            )
                        });
                        if ok {
                            legal_modes[n_legal] = m as u8;
                            n_legal += 1;
                        }
                    }
                    if n_legal == 0 {
                        self.advance_vm_pc();
                    } else if n_legal == 1 {
                        self.set_vm_pc(jump_targets[legal_modes[0] as usize]);
                    } else {
                        self.prompt_vm(actor, PromptKind::VmChooseCount, 1);
                        return;
                    }
                }
                Instr::DevolveOwnSlot { element } => {
                    if seat_slot_range(actor).any(|s| self.can_devolve(spec, s, element)) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::MoveOppActiveEnergyToBench
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveAttachedEnergy { .. } => {
                    let opp = matches!(ins, Instr::MoveOppActiveEnergyToBench | Instr::MoveOppEnergyBetweenOppSlots);
                    let seat = if opp { actor.opponent() } else { actor };
                    let has_pair = seat_slot_range(seat).any(|s| {
                        self.energy_move_source(spec, ins, s)
                            && seat_slot_range(seat).any(|d| self.energy_move_dest(spec, ins, s, d))
                    });
                    if has_pair {
                        if ins == Instr::MoveOppActiveEnergyToBench {
                            self.top_frame_mut().expect("vm frame").flags[4] =
                                active_slot(seat) as u8;
                            self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                        } else {
                            self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        }
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::TopDeckPick {
                    look,
                    reveal_public,
                    ..
                }
                | Instr::BottomDeckPick {
                    look,
                    reveal_public,
                    ..
                } => {
                    if matches!(ins, Instr::TopDeckPick { dest: PickDest::AttachToChosenActorSlots, .. }) {
                        self.top_frame_mut().expect("vm frame").flags[1] = NONE_U8;
                    }
                    let from_bottom = matches!(ins, Instr::BottomDeckPick { .. });
                    let is_private_hand_pick = !reveal_public
                        && (from_bottom
                            || matches!(
                                ins,
                                Instr::TopDeckPick {
                                    dest: PickDest::ActorHand,
                                    ..
                                }
                            ));
                    self.top_frame_mut().expect("vm frame").flags[4] = 0;
                    let mut popped_buf = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                    let mut n_popped = 0usize;
                    for _ in 0..look {
                        let popped = if from_bottom {
                            self.pop_pile_back(deck_pile(actor))
                        } else {
                            self.pop_pile_front(deck_pile(actor))
                        };
                        let Some(card) = popped else {
                            break;
                        };
                        let r = self.cards[card.0 as usize];
                        popped_buf[n_popped] = (card, r.reveal_mask, r.flags);
                        n_popped += 1;
                    }
                    let mut was_pub = [false; MAX_CARDS];
                    let mut in_full_group = [false; MAX_CARDS];
                    let mut n_pub = 0usize;
                    let mut from_unordered_group = false;
                    for (i, &(_card, old_mask, old_flags)) in
                        popped_buf[..n_popped].iter().enumerate()
                    {
                        let gid = old_flags & crate::state::BOTTOM_GROUP_ID_MASK;
                        let mut any_left = false;
                        if gid != 0 {
                            let mixed = (old_mask & crate::state::REVEAL_MIXED_GROUP) != 0;
                            for pile in [deck_pile(actor), prize_pile(actor)] {
                                if !mixed && pile == prize_pile(actor) {
                                    break;
                                }
                                let mut cur = self.piles[pile].head;
                                while cur != NONE_U8 {
                                    if (self.cards[cur as usize].flags
                                        & crate::state::BOTTOM_GROUP_ID_MASK)
                                        == gid
                                    {
                                        any_left = true;
                                        break;
                                    }
                                    cur = self.cards[cur as usize].next;
                                }
                                if any_left {
                                    break;
                                }
                            }
                            if !any_left && n_popped > 1 {
                                in_full_group[i] = true;
                                from_unordered_group = true;
                            }
                        }
                        let pub_in_set = if gid == 0 {
                            (old_mask & REVEAL_PUBLIC) != 0
                        } else if (old_flags
                            & (crate::state::BOTTOM_GROUP_PUBLIC
                                | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC))
                            != 0
                        {
                            !any_left
                        } else {
                            false
                        };
                        was_pub[i] = pub_in_set;
                        if pub_in_set {
                            n_pub += 1;
                        }
                    }
                    let all_looked_public = n_popped > 0 && n_pub == n_popped;
                    let split_mode = if is_private_hand_pick && n_popped > 1 {
                        if all_looked_public {
                            1u8
                        } else if n_pub > 0 {
                            2u8
                        } else {
                            0u8
                        }
                    } else {
                        0u8
                    };
                    for (i, &(card, _, _)) in popped_buf[..n_popped].iter().enumerate() {
                        self.on_private_deck_pop_with_spec(Some(spec), actor, card);
                        let shuf_bit = self.cards[card.0 as usize].flags
                            & crate::state::FLAG_SHUFFLED_MIXED_POOL;
                        let keep_mixed_mask = self.cards[card.0 as usize].reveal_mask
                            & (crate::state::REVEAL_MIXED_GROUP
                                | crate::state::REVEAL_OWNER_GROUP_UNKNOWN);
                        let keep_mixed_flags =
                            if keep_mixed_mask & crate::state::REVEAL_MIXED_GROUP != 0 {
                                self.cards[card.0 as usize].flags
                            } else {
                                0
                            };
                        let (mask, cflags) = if keep_mixed_flags != 0 {
                            (reveal_bit_for(actor) | keep_mixed_mask, keep_mixed_flags)
                        } else if split_mode == 1 {
                            (
                                reveal_bit_for(actor) | crate::state::REVEAL_KNOWN_NOT_PRIZE,
                                1u8 | crate::state::BOTTOM_GROUP_PUBLIC,
                            )
                        } else if split_mode == 2 {
                            if was_pub[i] {
                                // Keep public membership encoded only in `flags` (without REVEAL_PUBLIC)
                                // so opponent resampling keeps it in the looked set without pinning its
                                // physical position in `reveal_pile` before the first choice.
                                (
                                    reveal_bit_for(actor) | crate::state::REVEAL_KNOWN_NOT_PRIZE,
                                    if in_full_group[i] {
                                        crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                                    } else {
                                        crate::state::SPLIT_PARTIAL_PUBLIC
                                    },
                                )
                            } else if in_full_group[i] {
                                (
                                    reveal_bit_for(actor),
                                    crate::state::SPLIT_PARTIAL_HIDDEN_GROUP,
                                )
                            } else {
                                (reveal_bit_for(actor), crate::state::SPLIT_PARTIAL_HIDDEN)
                            }
                        } else {
                            let cur_pub = if was_pub[i] { REVEAL_PUBLIC } else { 0 };
                            let f = if was_pub[i] && in_full_group[i] {
                                crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                            } else if in_full_group[i] {
                                crate::state::SPLIT_PARTIAL_HIDDEN_GROUP
                            } else {
                                0u8
                            };
                            (reveal_bit_for(actor) | cur_pub, f | shuf_bit)
                        };
                        if from_bottom {
                            self.push_pile_front(
                                reveal_pile(actor),
                                card,
                                Zone::TempReveal,
                                mask,
                            );
                        } else {
                            self.push_pile_back(
                                reveal_pile(actor),
                                card,
                                Zone::TempReveal,
                                mask,
                            );
                        }
                        self.cards[card.0 as usize].flags = cflags;
                    }
                    let looked = self.piles[reveal_pile(actor)].len;
                    if looked > 0 {
                        let group_bit = if from_unordered_group { 0x80u8 } else { 0u8 };
                        self.top_frame_mut().expect("vm frame").flags[5] = split_mode | group_bit;
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    self.advance_vm_pc();
                }
                Instr::SlotOp { target, action } => {
                    if let Some(slot) = self.slot_target(actor, &frame_copy, target)
                        && !self.vm_effect_blocked(spec, slot)
                    {
                        match action {
                            SlotAction::Heal(amount) => self.reduce_slot_damage(spec, slot, amount),
                            SlotAction::ClearConditions => self.board[slot].special_conditions = 0,
                            SlotAction::DiscardTool | SlotAction::DiscardEnergy { .. } => {
                                let options = {
                                    let mut matching = self.attachments(slot).filter(|&c| self.attachment_for_action(spec, c, action));
                                    matching.next().map(|first| (first, matching.any(|c| spec.def_id_of(c) != spec.def_id_of(first))))
                                };
                                if let Some((first, choice)) = options {
                                    if choice {
                                        self.top_frame_mut().unwrap().flags[5] = slot as u8;
                                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                                        return;
                                    }
                                    self.discard_attached(spec, slot, first);
                                }
                            }
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::BounceSlots { seat, filter, count, all_except_chosen, .. } => {
                    let owner = resolve_seat(actor, seat);
                    let slots = seat_slot_range(owner).filter(|&s|
                        self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec))).count();
                    if slots > 0 && (!all_except_chosen || slots > usize::from(count)) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::ActOnAttacker { action } => {
                    use crate::bytecode::AttackerAction;
                    if frame_copy.flags[0] == TRIGGER_SOURCE_HOST
                        && let Some(target) = self.board.iter().position(|slot| slot.is_occupied() && slot.incarnation == frame_copy.actor_incarnation)
                        && !self.vm_effect_blocked(spec, target)
                    {
                        match action {
                            AttackerAction::KnockOut => self.board[target].flags |= crate::state::SLOT_EFFECT_KO,
                            AttackerAction::PlaceCounters(n) => self.add_slot_damage(spec, target, u16::from(n) * 10),
                            AttackerAction::ApplyCondition(condition) if is_active_slot(target) => self.apply_special_condition(spec, target, condition),
                            AttackerAction::ApplyCondition(_) => {}
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::KoOppActive => {
                    let target = active_slot(actor.opponent());
                    if self.board[target].is_occupied()
                        && !self.vm_effect_blocked(spec, target)
                        && self.board[target].damage < self.effective_hp(spec, target)
                    {
                        self.board[target].flags |= crate::state::SLOT_EFFECT_KO;
                    }
                    self.advance_vm_pc();
                }
                Instr::DealActiveDamageOpts { base, apply_weakness, apply_resistance, ignore_defender_effects } => {
                    self.deal_attack_damage_opts(spec, actor, active_slot(actor.opponent()), base,
                        ignore_defender_effects, (apply_weakness, apply_resistance));
                    if self.await_vm_damage() { return; }
                    self.advance_vm_pc();
                }
                Instr::DealActiveDamage { base } => {
                    self.apply_active_attack_damage(spec, actor, base);
                    self.advance_vm_pc();
                    if self.await_vm_damage() { return; }
                }
                Instr::BenchSnipeDamage { .. } | Instr::PlaceCountersOnChosenOppSlot { .. } => {
                    let opp = actor.opponent();
                    let has_target = seat_slot_range(opp).any(|s| self.board[s].is_occupied());
                    if !has_target {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::PlaceActiveCountersPerHand { counters_per_card } => {
                    let opp_act = active_slot(actor.opponent());
                    if self.board[opp_act].is_occupied() && !self.vm_effect_blocked(spec, opp_act) {
                        let hand_len = self.piles[hand_pile(actor)].len as u16;
                        let dmg = hand_len
                            .saturating_mul(counters_per_card as u16)
                            .saturating_mul(10);
                        self.add_slot_damage(spec, opp_act, dmg);
                    }
                    self.advance_vm_pc();
                }
                Instr::DistributeBenchCounters { counters } => {
                    let opp = actor.opponent();
                    if counters == 0
                        || self.stadium_blocks_bench_counters(spec)
                        || self.bench_count(opp) == 0
                    {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = counters;
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::MoveDamageCounters { max_counters } => {
                    let has_src = seat_slot_range(actor)
                        .any(|s| self.board[s].is_occupied() && self.board[s].damage >= 10);
                    let has_dst =
                        seat_slot_range(actor.opponent()).any(|s| self.board[s].is_occupied());
                    if max_counters == 0
                        || !has_src
                        || !has_dst
                        || (0..self.board.len()).any(|s| {
                            self.root_effects(spec, s, |p| p == crate::PassiveEffect::BlockDamageCounterMovement).next().is_some()
                        })
                    {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::PlaceCountersOnSelectedSlot { counters } => {
                    if selected_slot != NONE_U8
                        && self.board[selected_slot as usize].is_occupied()
                        && !self.vm_effect_blocked(spec, selected_slot as usize)
                    {
                        let dmg = (counters as u16).saturating_mul(10);
                        self.add_slot_damage(spec, selected_slot as usize, dmg);
                    }
                    self.advance_vm_pc();
                }
                Instr::SwitchActiveFiltered { seat, chooser, filter } => {
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    let target = resolve_seat(actor, seat);
                    if !self.vm_effect_blocked(spec, active_slot(target))
                        && seat_slot_range(target).skip(1).any(|slot| {
                            self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec))
                        })
                    {
                        self.prompt_vm(resolve_seat(actor, chooser), PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::SwitchActive { seat } => {
                    let target_seat = resolve_seat(actor, seat);
                    if self.bench_count(target_seat) == 0
                        || self.vm_effect_blocked(spec, active_slot(target_seat))
                    {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::BounceOrShuffleHost { to_deck } => {
                    self.advance_vm_pc();
                    if let Some(slot) = host_slot
                        && self.board[slot].is_occupied()
                    {
                        let owner = slot_owner(slot);
                        if to_deck {
                            self.clear_slot_to_pile(slot, deck_pile(owner), Zone::Deck, 0);
                        } else {
                            self.clear_slot_to_pile(
                                slot,
                                hand_pile(owner),
                                Zone::Hand,
                                reveal_bit_for(owner),
                            );
                        }
                        // Later host instructions cannot act on the promoted replacement.
                        self.top_frame_mut().expect("vm frame").flags[0] = NONE_U8;
                        if context == VmContext::Attack
                            && owner == self.active_seat()
                            && is_active_slot(slot)
                            && self.bench_count(owner) > 0
                        {
                            self.header.chooser = owner as u8;
                            self.header.prompt_kind = PromptKind::PromoteBenched as u8;
                            self.header.phase = Phase::AwaitPrompt as u8;
                            return;
                        }
                    }
                }
                Instr::EvolutionSkipBasicToStage2 => {
                    if !self.has_any_evolution_skip(spec, actor) {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::DiscardOppEnergy { special_only } => {
                    let opp = actor.opponent();
                    let has_target = seat_slot_range(opp).any(|s| {
                        !self.vm_effect_blocked(spec, s)
                            && self.board[s].is_occupied()
                            && self.slot_has_attached_energy(spec, s, special_only)
                    });
                    if !has_target {
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.stage = 1;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                }
                Instr::ApplyCondition { seat, cond } => {
                    let target_seat = resolve_seat(actor, seat);
                    let act = active_slot(target_seat);
                    if !self.vm_effect_blocked(spec, act) {
                        self.apply_special_condition(spec, act, cond);
                    }
                    self.advance_vm_pc();
                }
                Instr::AddSeatLock { kind, turns_ahead } => {
                    let target_seat = if kind == crate::EffectKind::ExtraPrizeOnActiveKoIfTera {
                        actor
                    } else {
                        actor.opponent()
                    };
                    self.push_effect(Effect16 {
                        subject_incarnation: 0,
                        expiry_turn: self.header.turn.saturating_add(turns_ahead as u16),
                        param: 0,
                        source_card: frame_copy.source_card,
                        kind: kind as u8,
                        subject_seat: target_seat as u8,
                        expiry_phase: Phase::TurnStartDraw as u8,
                        flags: 0,
                        reserved: [0; 5],
                    });
                    self.advance_vm_pc();
                }
                Instr::SwapHostWithDeckCard { .. } => {
                    self.top_frame_mut().expect("swap frame").flags[2] = 0;
                    if host_slot.is_some() && self.piles[deck_pile(actor)].len > 0 {
                        self.conceal_opp_deck_positions_preserving_non_prize(actor);
                        self.mark_deck_multiset_known(actor);
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::GuessHiddenStat => {
                    self.scratch[crate::state::HIDDEN_CONDITION_READ] = 1;
                    self.top_frame_mut().expect("guess frame").flags[2] = 0;
                    if self.piles[hand_pile(actor)].len > 0 {
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::ClearHostConditions => {
                    if let Some(host) = host_slot && !self.vm_effect_blocked(spec, host) {
                        self.board[host].special_conditions = 0;
                    }
                    self.advance_vm_pc();
                }
                Instr::SearchAttachToChosenBoard { board_filter, .. } => {
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    if self.piles[deck_pile(actor)].len > 0 && seat_slot_range(actor).any(|s|
                        self.slot_matches_board_filter_from(spec, s, board_filter, self.vm_source_species(spec))) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::SearchDeckPairToHand { .. } | Instr::SearchDeckTripleToHand { .. } | Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck | Instr::SearchAndEvolveHostFromDeck => {
                    let can_search = if matches!(ins, Instr::SearchEvolution { .. }) {
                        self.piles[deck_pile(actor)].len > 0 && seat_slot_range(actor).any(|s| self.deck_evolution_target(spec, ins, s))
                    } else if ins == Instr::SearchAndEvolveFromDeck {
                        self.can_search_and_evolve(spec, actor)
                    } else {
                        self.piles[deck_pile(actor)].len > 0
                            && (ins != Instr::SearchAndEvolveHostFromDeck || host_slot.is_some_and(|s| slot_owner(s) == actor))
                    };
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[2] = 0;
                    top.flags[1] = NONE_U8;
                    if can_search {
                        if !matches!(
                            ins,
                            Instr::SearchDeckPairToHand { .. }
                                | Instr::SearchDeckTripleToHand { .. }
                        ) {
                            self.conceal_opp_deck_positions_preserving_non_prize(actor);
                        }
                        self.mark_deck_multiset_known(actor);
                        if matches!(ins,Instr::SearchDeckTripleToHand{..}) {self.begin_group_selection(actor,3);}
                        else {self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);}
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::HealBoardFiltered { filter, amount } => {
                    for slot in seat_slot_range(actor) {
                        if self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)) {
                            self.reduce_slot_damage(spec, slot, amount);
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::DiscardHandDownTo { seat, target_size: n } | Instr::DiscardHandExactly { seat, count: n } => {
                    let owner = resolve_seat(actor, seat);
                    let len = self.piles[hand_pile(owner)].len;
                    let target = if matches!(ins, Instr::DiscardHandExactly { .. }) { len.saturating_sub(n) } else { n };
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[2] = 0;
                    top.flags[4] = target;
                    if len > target {
                        self.prompt_vm(owner, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::DiscardHostEnergyByUnits { min_units: units, .. }
                | Instr::MoveHostEnergyUnitsToChosenBench { units } => {
                    let elem = match ins {
                        Instr::DiscardHostEnergyByUnits { element, .. } => element,
                        _ => None,
                    };
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    if let Some(host) = host_slot {
                        let avail = match elem {
                            Some(e) => self.energy_units_matching(spec, host, &[e]),
                            None => self.energy_units_matching(spec, host, &[]),
                        };
                        if avail > 0 {
                            let top = self.top_frame_mut().expect("vm frame");
                            top.flags[4] = units;
                            top.flags[6] = units;
                            top.regs[1] = 0;
                            if matches!(ins, Instr::DiscardHostEnergyByUnits { .. }) {
                                self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                                return;
                            }
                            if self
                                .own_matching_bench(spec, actor, BoardFilter::Any)
                                .any(|s| s != host)
                            {
                                self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                                return;
                            }
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::HealActive { amount } => {
                    let act = active_slot(actor);
                    if self.board[act].is_occupied() {
                        self.reduce_slot_damage(spec, act, amount);
                    }
                    self.advance_vm_pc();
                }
                Instr::DiscardTools { .. }
                | Instr::DiscardOwnBoardEnergy { .. }
                | Instr::DiscardOwnBoardEnergyFiltered { .. }
                | Instr::MoveOppDamageCounters { .. } => {
                    if (0..self.board.len()).any(|s| self.vm_loop_slot_eligible(spec, ins, actor, s)) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    self.advance_vm_pc();
                }
                Instr::SwitchOwnMatchingBenchToActive { filter, .. } => {
                    if self.own_matching_bench(spec, actor, filter).next().is_some() {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::HealSlotAndDiscardAttachedEnergy { seat, filter, .. } => {
                    let target = resolve_seat(actor, seat);
                    let source_species = self.vm_source_species(spec);
                    if seat_slot_range(target).any(|s| {
                        self.slot_matches_board_filter_from(spec, s, filter, source_species)
                            && !self.vm_effect_blocked(spec, s)
                    }) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    self.advance_vm_pc();
                }
                Instr::DrawUntilHandSize { .. } | Instr::DrawUntilScaledHandSize { .. } | Instr::DrawUntilBoardCount { .. } => {
                    let count = match ins {
                        Instr::DrawUntilHandSize { count } => count,
                        Instr::DrawUntilScaledHandSize {base,scale} => base.saturating_add(self.damage_scale(spec,actor,host_slot,last_count,scale).min(u16::from(u8::MAX)) as u8),
                        Instr::DrawUntilBoardCount { seat, filter } => seat_slot_range(resolve_seat(actor, seat))
                            .filter(|&s| self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec)))
                            .count() as u8,
                        _ => unreachable!(),
                    };
                    let cur = self.piles[hand_pile(actor)].len;
                    let need = usize::from(count.saturating_sub(cur));
                    let drawn = self.draw_cards_with_spec(Some(spec), actor, need) as u8;
                    self.top_frame_mut().expect("vm frame").flags[2] = drawn;
                    self.advance_vm_pc();
                }
                Instr::HealBoard { seat, amount } => {
                    let target = resolve_seat(actor, seat);
                    for s in seat_slot_range(target) {
                        if self.board[s].is_occupied() && !self.vm_effect_blocked(spec, s) {
                            self.reduce_slot_damage(spec, s, amount);
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::MoveHostEnergyToBench { .. } => {
                    if let Some(host) = host_slot
                        && self.energy_move_source(spec, ins, host)
                    {
                        self.top_frame_mut().expect("vm frame").flags[4] = host as u8;
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::PlaceCountersOnEachOppSlot { counters } => {
                    for s in seat_slot_range(actor.opponent()) {
                        self.place_vm_counters(spec, s, counters);
                    }
                    self.advance_vm_pc();
                }
                Instr::SelfAttackDamage { damage } => {
                    if let Some(target) = host_slot {
                        let mut adjusted = damage;
                        for effect in &self.effects[..self.header.effect_len as usize] {
                            if effect.kind == crate::EffectKind::OutgoingDamagePenalty as u8
                                && effect.subject_incarnation == self.board[target].incarnation
                            {
                                adjusted = adjusted.saturating_sub(effect.param);
                            }
                        }
                        let reduced = self.apply_host_attack_reduction(spec, target, adjusted);
                        let has_bench_shield = spec.def_of(CardId(self.board[target].root_card)).is_tera;
                        self.resolve_calculated_hit(spec, target, target, reduced, has_bench_shield, false);
                        if self.await_vm_damage() { return; }
                    }
                    self.advance_vm_pc();
                }
                Instr::DealRawActiveDamage {
                    base,
                    ignore_defender_effects,
                } => {
                    self.deal_attack_damage_opts(
                        spec,
                        actor,
                        active_slot(actor.opponent()),
                        base,
                        ignore_defender_effects,
                        (false, false),
                    );
                    if self.await_vm_damage() { return; }
                    self.advance_vm_pc();
                }
                Instr::CopyLastDiscardedAttack {filter} => {
                    let recent = frame_copy.flags[3] & VM_RECENT_DISCARD != 0;
                    let owner = if frame_copy.flags[3] & VM_DISCARD_OPP != 0 {actor.opponent()} else {actor};
                    let last=self.piles[discard_pile(owner)].tail;
                    if recent && last != NONE_U8 && spec.def_of(CardId(last)).matches_in(spec,filter,self.vm_source_species(spec)) {
                        let mask=self.printed_attack_mask(spec,actor,host_slot,spec.def_of(CardId(last)),(frame_copy.flags[7] & 0x7F).checked_sub(1));
                        if mask.count_ones() > 1 {
                            self.top_frame_mut().unwrap().regs[0]=spec.def_id_of(CardId(last)).0;
                            self.top_frame_mut().unwrap().flags[5]=mask;
                            self.prompt_vm(actor,PromptKind::VmChooseCount,2);
                            return;
                        } else if mask != 0 {
                            self.execute_copied_definition(spec,actor,spec.def_id_of(CardId(last)),mask.trailing_zeros() as usize);
                            return;
                        }
                    }
                    self.advance_vm_pc();
                }
                Instr::CopyOppAttack {..} | Instr::CopyOppActiveAttackIfTera => {
                    let slot = active_slot(actor.opponent());
                    let filter=if let Instr::CopyOppAttack {filter}=ins {filter} else {BoardFilter::Tera};
                    let mask = if self.slot_matches_board_filter(spec, slot, filter) {
                        self.copyable_attack_mask(spec, actor, host_slot, slot, (frame_copy.flags[7] & 0x7F).checked_sub(1))
                    } else { 0 };
                    if mask.count_ones() > 1 {
                        self.top_frame_mut().expect("vm frame").flags[4] = slot as u8;
                        self.prompt_vm(actor, PromptKind::VmChooseCount, 2);
                        return;
                    } else if mask != 0 {
                        self.execute_copied_attack(spec, actor, slot, mask.trailing_zeros() as usize);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::HealActivePerDiscardedCopy { base, per_copy } => {
                    let source = CardId(frame_copy.source_card);
                    let mut copies = 0;
                    let mut id = self.piles[discard_pile(actor)].head;
                    while id != NONE_U8 && source.0 != NONE_U8 {
                        if id != source.0 && spec.def_of(CardId(id)).species_id == spec.def_of(source).species_id {
                            copies += 1;
                        }
                        id = self.cards[id as usize].next;
                    }
                    self.reduce_slot_damage(spec, active_slot(actor), base.saturating_add(per_copy.saturating_mul(copies)));
                    self.advance_vm_pc();
                }
                Instr::EndTurnAfterEffect => {
                    self.header.end_turn_after_effect = true;
                    self.advance_vm_pc();
                }
                Instr::ReplacePrizesFromDeck => {
                    self.top_frame_mut().expect("vm frame").flags[4] = actor as u8;
                    self.header.chance_kind = ChanceKind::ShufflePrizesToBottom as u8;
                    self.header.chance_outcomes = 1;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.phase = Phase::AwaitChance as u8;
                    return;
                }
                Instr::CopyBenchAttack { filter } => {
                    let attack_idx = (frame_copy.flags[7] & 0x7F).checked_sub(1);
                    let has_source = seat_slot_range(actor).any(|s| {
                        !is_active_slot(s)
                            && self.slot_matches_board_filter_from(
                                spec,
                                s,
                                filter,
                                self.vm_source_species(spec),
                            )
                            && self.copyable_attack_mask(spec, actor, host_slot, s, attack_idx) != 0
                    });
                    if has_source {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::MoveOwnEnergyToHost {
                    switch_host_to_active,
                } => {
                    let Some(mut host) = host_slot.filter(|&h| slot_owner(h) == actor) else {
                        self.advance_vm_pc();
                        continue;
                    };
                    if switch_host_to_active && !is_active_slot(host) {
                        self.switch_in_play(spec, actor, host);
                        host = active_slot(actor);
                        self.top_frame_mut().expect("vm frame").flags[0] = host as u8;
                    }
                    let has_energy = seat_slot_range(actor).any(|s| self.can_supply_host(spec, s, host));
                    if has_energy {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::MoveHostEnergy {
                    min,
                    max,
                    filter,
                    to_hand,
                    to_deck,
                } => {
                    let Some(host) = host_slot else {
                        self.top_frame_mut().expect("vm frame").flags[2] = 0;
                        self.advance_vm_pc();
                        continue;
                    };
                    let total = self.count_host_matching_energy_cards(spec, host, filter);
                    if max == u8::MAX {
                        let (moved, owner_mask) =
                            self.move_all_host_matching_energy(spec, host, filter, to_hand, to_deck);
                        self.top_frame_mut().expect("vm frame").flags[2] = moved;
                        if to_deck && self.queue_next_moved_energy_shuffle(owner_mask) {
                            return;
                        }
                        self.advance_vm_pc();
                    } else if total < min || total == 0 {
                        self.top_frame_mut().expect("vm frame").flags[2] = 0;
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = 0;
                        top.regs[1] = 0;
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                }
                Instr::AttachToDistinctTargets {
                    src,
                    card_filter,
                    board_filter,
                    min_targets,
                    ..
                } => {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = 0;
                    top.regs[0] = 0;
                    let src_pile = pick_zone_pile(actor, src);
                    let src_ok = if src == PickZone::Deck
                        || (src == PickZone::Hand && min_targets == 0)
                    {
                        self.piles[src_pile].len > 0
                    } else {
                        self.pile_has_matching(spec, src_pile, card_filter, self.vm_source_species(spec))
                    };
                    let has_slot = src_ok
                        && seat_slot_range(actor).any(|s| {
                            self.slot_matches_board_filter_from(
                                spec,
                                s,
                                board_filter,
                                self.vm_source_species(spec),
                            )
                        });
                    if has_slot {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.top_frame_mut().expect("vm frame").flags[2] = 0;
                    if src == PickZone::Deck && self.piles[src_pile].len > 0 {
                        self.queue_vm_deck_shuffle(actor);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::DiscardTopDeck { seat, count } | Instr::DiscardTopDeckCountMatching { seat, count, .. } => {
                    let target = resolve_seat(actor, seat);
                    let mut discarded = 0u8;
                    for _ in 0..count {
                        let Some(cid) = self.pop_pile_front(deck_pile(target)) else {
                            break;
                        };
                        self.on_public_deck_pop_positional(spec, target, cid);
                        self.push_pile_back(
                            discard_pile(target),
                            cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                        self.top_frame_mut().unwrap().flags[3] |= VM_RECENT_DISCARD | if target != actor {VM_DISCARD_OPP} else {0};
                        let matched = match ins {
                            Instr::DiscardTopDeckCountMatching { filter, .. } =>
                                spec.def_of(cid).matches_in(spec, filter, self.vm_source_species(spec)),
                            _ => true,
                        };
                        discarded += u8::from(matched);
                    }
                    self.top_frame_mut().expect("vm frame").flags[2] = discarded;
                    self.advance_vm_pc();
                }
                Instr::DiscardRandomHand { seat, count } => {
                    let target = resolve_seat(actor, seat);
                    let hand_len = self.piles[hand_pile(target)].len;
                    if hand_len == 0 {
                        self.top_frame_mut().expect("vm frame").flags[2] = 0;
                        self.advance_vm_pc();
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = count;
                        top.flags[5] = 0;
                        top.stage = 1;
                        self.header.phase = Phase::AwaitChance as u8;
                        self.header.prompt_kind = PromptKind::None as u8;
                        self.header.chance_kind = ChanceKind::VmRandomHandDiscard as u8;
                        self.header.chance_outcomes = u16::from(hand_len);
                        return;
                    }
                }
                Instr::TargetedHits(hits) => {
                    let owner = resolve_seat(actor, hits.seat);
                    let mut slots = [false; 9];
                    for (i, slot) in seat_slot_range(owner).enumerate() {
                        slots[i] = self.slot_matches_board_filter_from(spec, slot, hits.filter, self.vm_source_species(spec));
                    }
                    if slots.contains(&true) {
                        let scale = self.damage_scale(spec, actor, host_slot, last_count, hits.scale);
                        let frame = self.top_frame_mut().unwrap();
                        frame.regs[5] = hits.base.saturating_add(hits.per_unit.saturating_mul(scale));
                        if hits.all_matching {
                            for (i, &eligible) in slots.iter().enumerate() {
                                if eligible { frame.add_target_pick(i); }
                            }
                            self.resume_allocated_hits(spec);
                        } else {
                            self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        }
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::BenchSnipeFiltered { .. } | Instr::AllocateOppDamage { .. } => {
                    let filter = match ins {
                        Instr::BenchSnipeFiltered { filter, .. } => filter,
                        _ => BoardFilter::Any,
                    };
                    if seat_slot_range(actor.opponent()).any(|s| {
                        self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec))
                    }) {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = 0;
                        top.regs.fill(0);
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::LockChosenOppAttackSlot => {
                    let slot = active_slot(actor.opponent());
                    if self.board[slot].is_occupied()
                        && !self.vm_effect_blocked(spec, slot)
                        && spec
                            .def_of(CardId(self.board[slot].root_card))
                            .attacks
                            .iter()
                            .any(Option::is_some)
                    {
                        self.prompt_vm(actor, PromptKind::VmChooseCount, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
                Instr::MultiplyOppCounters { .. } => {
                    let opp = actor.opponent();
                    if seat_slot_range(opp).any(|s| self.board[s].is_occupied()) {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = 0;
                        top.regs[0] = 0;
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                    self.advance_vm_pc();
                }
            }
        }
    }

    /// Suspend on the explicit `ChanceKind::ShuffleDeck` node for the actor's deck.
    fn queue_vm_deck_shuffle(&mut self, actor: Seat) {
        let top = self.top_frame_mut().expect("vm frame");
        top.flags[4] = actor as u8;
        top.stage = 1;
        self.header.phase = Phase::AwaitChance as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = ChanceKind::ShuffleDeck as u8;
        self.header.chance_outcomes = 1;
    }

    /// Move cards held in the actor's reveal pile onto the top of the actor's deck,
    /// first-held card on top, keeping each card's knowledge mask.
    fn place_held_on_top_of_deck(&mut self, actor: Seat) {
        while let Some(card) = self.pop_pile_back(reveal_pile(actor)) {
            let mask = self.cards[card.0 as usize].reveal_mask;
            self.push_pile_front(deck_pile(actor), card, Zone::Deck, mask);
        }
    }

    fn own_matching_bench<'a>(
        &'a self,
        spec: &'a MatchSpec,
        actor: Seat,
        filter: BoardFilter,
    ) -> impl Iterator<Item = usize> + 'a {
        let limit = self.header.bench_limit[actor as usize] as usize;
        let source_species = self.vm_source_species(spec);
        (0..limit)
            .map(move |b| bench_slot(actor, b))
            .filter(move |&s| self.slot_matches_board_filter_from(spec, s, filter, source_species))
    }

    fn eligible_own_energy(&self, spec: &MatchSpec, basic_only: bool, card: CardId) -> bool {
        self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8
            && (!basic_only || spec.def_of(card).energy_kind == Some(crate::EnergyKind::Basic))
    }

    /// Distinct Tool definitions attached to `slot`, sorted.
    fn attached_tool_defs(&self, spec: &MatchSpec, slot: usize, out: &mut [CardDefId; MAX_CARDS]) -> usize {
        let mut n = 0;
        for card in self.attachments(slot) {
            let def_id = spec.def_id_of(card);
            if self.cards[card.0 as usize].zone == Zone::AttachedTool as u8 && !out[..n].contains(&def_id) {
                out[n] = def_id;
                n += 1;
            }
        }
        out[..n].sort_unstable();
        n
    }

    fn find_attached_tool_by_def(&self, spec: &MatchSpec, slot: usize, def_id: CardDefId) -> Option<CardId> {
        self.attachments(slot).find(|&c| {
            self.cards[c.0 as usize].zone == Zone::AttachedTool as u8 && spec.def_id_of(c) == def_id
        })
    }

    /// Legal destination for a moved counter. Protection on the destination does not
    /// remove it as a choice; it only prevents the placement (see `opp_counter_placed`).
    fn opp_counter_dst_ok(&self, actor: Seat, src: usize, dst: usize) -> bool {
        dst != src && slot_owner(dst) == actor.opponent() && self.board[dst].is_occupied()
    }

    /// Whether a counter moved onto `dst` is actually placed there.
    fn opp_counter_placed(&self, spec: &MatchSpec, dst: usize) -> bool {
        !self.vm_effect_blocked(spec, dst)
            && (is_active_slot(dst) || !self.stadium_blocks_bench_counters(spec))
    }

    fn counter_movement_blocked(&self, spec: &MatchSpec) -> bool {
        (0..self.board.len())
            .any(|s| self.root_effects(spec, s, |p| p == crate::PassiveEffect::BlockDamageCounterMovement).next().is_some())
    }

    /// Stage-1 slot choice eligibility for the repeated discard / counter-move loops.
    fn vm_loop_slot_eligible(&self, spec: &MatchSpec, ins: Instr, actor: Seat, slot: usize) -> bool {
        if !self.board[slot].is_occupied() || self.vm_effect_blocked(spec, slot) {
            return false;
        }
        match ins {
            Instr::DiscardTools {
                seat, both_players, ..
            } => (both_players || slot_owner(slot) == resolve_seat(actor, seat)) && self.slot_has_tool(slot),
            Instr::DiscardOwnBoardEnergyFiltered { filter, board_filter, .. } => {
                slot_owner(slot) == actor
                    && self.slot_matches_board_filter_from(spec, slot, board_filter, self.vm_source_species(spec))
                    && self.count_host_matching_energy_cards(spec, slot, filter) > 0
            }
            Instr::DiscardOwnBoardEnergy { basic_only, .. } => {
                slot_owner(slot) == actor
                    && self
                        .attachments(slot)
                        .any(|c| self.eligible_own_energy(spec, basic_only, c))
            }
            Instr::MoveOppDamageCounters { .. } => {
                slot_owner(slot) == actor.opponent()
                    && self.board[slot].damage >= 10
                    && !self.counter_movement_blocked(spec)
                    && seat_slot_range(actor.opponent())
                        .any(|d| self.opp_counter_dst_ok(actor, slot, d))
            }
            _ => false,
        }
    }

    /// True while `deck_owner` has an active private search (or pending private ordered
    /// top-of-deck placement) on their own deck, during which opponent must not observe
    /// whether a previously stacked public top card has been picked.
    pub(crate) fn is_private_deck_search_in_progress(
        &self,
        spec: &MatchSpec,
        deck_owner: Seat,
    ) -> bool {
        if self.pending_pair_search(spec, deck_owner) || self.pending_ordered_top_actor(spec) == Some(deck_owner) {
            return true;
        }
        if self.phase() != Phase::AwaitPrompt || self.chooser() != deck_owner {
            return false;
        }
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseDeckSearchCard => self
                .top_frame()
                .is_some_and(|f| f.flags[3] == 0),
            PromptKind::VmChooseCardDef => {
                let Some(frame) = self.top_frame() else {
                    return false;
                };
                if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec || frame.stage != 1 {
                    return false;
                }
                matches!(
                    spec.program(ProgramId(frame.program_id))
                        .instrs
                        .get(frame.pc as usize),
                    Some(Instr::PickFromZone {
                        zone_owner,
                        src: PickZone::Deck,
                        reveal_public: false,
                        ..
                    }) if resolve_seat(Seat::from_u8(frame.actor_seat), *zone_owner) == deck_owner
                )
            }
            _ => false,
        }
    }

    pub(crate) fn pending_pair_search(&self, spec: &MatchSpec, owner: Seat) -> bool {
        self.phase() == Phase::AwaitPrompt && self.chooser() == owner && self.top_frame().is_some_and(|f| {
            f.resume_tag == ResumeTag::VmExec as u8 && matches!(
                spec.program(ProgramId(f.program_id)).instrs.get(f.pc as usize),
                Some(Instr::SearchDeckPairToHand { .. })
            )
        })
    }

    /// One iteration of a repeated loop finished: continue at stage 1 or complete the op.
    fn continue_vm_loop(&mut self, spec: &MatchSpec, ins: Instr, actor: Seat, max: u8) {
        self.clear_stale_ko_markers(spec);
        let done = {
            let top = self.top_frame_mut().expect("vm frame");
            top.flags[4] = top.flags[4].saturating_add(1);
            top.flags[4]
        };
        if done < max && (0..self.board.len()).any(|s| self.vm_loop_slot_eligible(spec, ins, actor, s)) {
            self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
        } else {
            self.top_frame_mut().expect("vm frame").flags[2] = done;
            self.advance_vm_pc();
            self.run_vm_loop(spec);
        }
    }

    /// `Done` ends a repeated loop early, recording the completed iterations.
    fn continue_vm_loop_done(&mut self, spec: &MatchSpec) {
        self.clear_stale_ko_markers(spec);
        let top = self.top_frame_mut().expect("vm frame");
        top.flags[2] = top.flags[4];
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    fn discard_attached(&mut self, spec: &MatchSpec, slot: usize, card: CardId) {
        let returns = spec.def_of(card).energy_provision == crate::spec::EnergyProvision::ReturnAfterHostAttackDiscard
            && self.top_frame().is_some_and(|f| f.flags[7] != 0 && self.resolve_host_slot(f) == Some(slot));
        self.detach_card_from_slot(slot, card);
        let owner = Seat::from_u8(self.cards[card.0 as usize].owner);
        self.push_pile_back(
            discard_pile(owner),
            card,
            Zone::Discard,
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
        );
        if returns {
            self.cards[card.0 as usize].flags = crate::state::DISCARD_RETURN_TO_ATTACKER;
        }
    }

    fn prompt_vm(&mut self, actor: Seat, prompt: PromptKind, stage: u8) {
        self.top_frame_mut().expect("vm frame").stage = stage;
        self.header.chooser = actor as u8;
        self.header.prompt_kind = prompt as u8;
        self.header.phase = Phase::AwaitPrompt as u8;
    }

    fn can_devolve(&self, spec: &MatchSpec, slot: usize, elem: Option<Element>) -> bool {
        self.board[slot].is_occupied()
            && self.board[slot].evo_head != NONE_U8
            && elem.is_none_or(|e| spec.def_of(CardId(self.board[slot].root_card)).element == e)
    }

    fn energy_move_source(&self, spec: &MatchSpec, ins: Instr, slot: usize) -> bool {
        !matches!(ins, Instr::MoveEnergyBetween {src,..} if !self.slot_matches_board_filter_from(spec,slot,src,self.vm_source_species(spec)))
            && (ins != Instr::MoveOppActiveEnergyToBench || is_active_slot(slot))
            && !self.vm_effect_blocked(spec, slot)
            && self.attachments(slot).any(|c| self.energy_can_move(spec, ins, slot, c))
    }

    fn energy_move_dest(&self, spec: &MatchSpec, ins: Instr, src: usize, dst: usize) -> bool {
        src != dst
            && self.board[dst].is_occupied()
            && !matches!(ins, Instr::MoveEnergyBetween { dst: filter, .. } if !self.slot_matches_board_filter_from(spec, dst, filter, self.vm_source_species(spec)))
            && (!matches!(
                ins,
                Instr::MoveHostEnergyToBench { .. } | Instr::MoveOppActiveEnergyToBench
            ) || !is_active_slot(dst))
            && (matches!(
                ins,
                Instr::MoveOppEnergyBetweenOppSlots | Instr::MoveOppActiveEnergyToBench
            ) || !self.vm_effect_blocked(spec, dst))
    }

    fn energy_can_move(&self, spec: &MatchSpec, ins: Instr, slot: usize, card: CardId) -> bool {
        self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8
            && match ins {
                Instr::MoveAttachedEnergy { basic_only: true } | Instr::MoveHostEnergyToBench { basic_only: true } =>
                    spec.def_of(card).energy_kind == Some(crate::EnergyKind::Basic),
                Instr::MoveEnergyBetween { energy, .. } => self.host_energy_matches_filter(spec,slot,card,energy),
                Instr::MoveAttachedEnergyFiltered { element } =>
                    self.energy_provides_element(spec, slot, card, element),
                _ => true,
            }
            && seat_slot_range(slot_owner(slot)).any(|dst| self.energy_move_dest(spec, ins, slot, dst))
    }

    fn vm_effect_blocked(&self, spec: &MatchSpec, slot: usize) -> bool {
        self.top_frame().is_some_and(|f| {
            if slot_owner(slot) == Seat::from_u8(f.actor_seat) {
                return false;
            }
            if f.flags[7] != 0 {
                return self.attack_effect_shield(spec, slot);
            }
            f.source_card != NONE_U8
                && spec.def_of(CardId(f.source_card)).supertype == Supertype::Creature
                && self.ability_effect_shield(spec, slot)
        })
    }

    fn damage_scale(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        host_slot: Option<usize>,
        last_count: u8,
        scale: DamageScale,
    ) -> u16 {
        match scale {
            DamageScale::BoardEnergy {
                seat,
                filter,
                element,
            } => seat_slot_range(resolve_seat(actor, seat))
                .filter(|&s| {
                    self.slot_matches_board_filter_from(
                        spec,
                        s,
                        filter,
                        self.vm_source_species(spec),
                    )
                })
                .map(|s| {
                    self.energy_units_matching(
                        spec,
                        s,
                        element.filter(|e| *e != Element::Colorless).as_slice(),
                    )
                })
                .sum(),
            DamageScale::OppActiveRetreatCost => self
                .effective_retreat_cost(spec, active_slot(actor.opponent()))
                .into(),
            DamageScale::HandSize(seat) => {
                self.piles[hand_pile(resolve_seat(actor, seat))].len.into()
            }
            DamageScale::HostEnergyOfElement(elem) => host_slot.map_or(0, |s| {
                self.energy_units_matching(
                    spec,
                    s,
                    elem.filter(|e| *e != Element::Colorless).as_slice(),
                )
            }),
            DamageScale::OppActiveDamageCounters => {
                self.board[active_slot(actor.opponent())].damage / 10
            }
            DamageScale::BoardDamageCounters(seat, filter) => {
                seat_slot_range(resolve_seat(actor, seat))
                    .filter(|&s| {
                        self.slot_matches_board_filter_from(
                            spec,
                            s,
                            filter,
                            self.vm_source_species(spec),
                        )
                    })
                    .map(|s| self.board[s].damage / 10)
                    .fold(0u16, u16::saturating_add)
            }
            DamageScale::None => 0,
            DamageScale::LastCount => u16::from(last_count),
            DamageScale::BoardCount(seat, filter) => {
                let source_species = self.vm_source_species(spec);
                seat_slot_range(resolve_seat(actor, seat))
                    .filter(|&s| {
                        self.slot_matches_board_filter_from(spec, s, filter, source_species)
                    })
                    .count() as u16
            }
            DamageScale::ZoneCount(seat, zone, filter) => {
                if matches!(zone, PickZone::Hand | PickZone::Deck) {
                    self.scratch[crate::state::HIDDEN_CONDITION_READ] = 1;
                }
                u16::from(self.count_pick_available(
                    spec,
                    pick_zone_pile(resolve_seat(actor, seat), zone),
                    filter,
                    PickDest::ActorHand,
                    false,
                    0,
                ))
            }
            DamageScale::BothBenchCount => {
                (self.bench_count(Seat::P0) + self.bench_count(Seat::P1)) as u16
            }
            DamageScale::BothActivesAttachedEnergy => self
                .energy_units_matching(spec, active_slot(Seat::P0), &[])
                .saturating_add(self.energy_units_matching(spec, active_slot(Seat::P1), &[])),
            DamageScale::HostDamageCounters => host_slot
                .filter(|&s| self.board[s].is_occupied())
                .map_or(0, |s| self.board[s].damage / 10),
            DamageScale::OppPrizesTaken => self.opp_prizes_taken(actor).into(),
            DamageScale::OwnBoardEnergyOfElement(elem) => seat_slot_range(actor)
                .map(|s| {
                    self.energy_units_matching(
                        spec,
                        s,
                        elem.filter(|e| *e != Element::Colorless).as_slice(),
                    )
                })
                .sum(),
            DamageScale::OppActiveAttachedEnergy => {
                self.energy_units_matching(spec, active_slot(actor.opponent()), &[])
            }
            DamageScale::OwnBoardEnergyOfTwoElements(e1, e2) => seat_slot_range(actor)
                .map(|s| self.energy_units_matching(spec, s, &[e1, e2]))
                .sum(),
        }
    }

    fn await_vm_damage(&mut self) -> bool {
        if !self.pending_damage() {
            return false;
        }
        self.top_frame_mut().unwrap().stage = 1;
        true
    }

    pub(crate) fn resume_allocated_hits(&mut self, spec: &MatchSpec) {
        let frame = *self.top_frame().unwrap();
        let actor = Seat::from_u8(frame.actor_seat);
        let ins = spec.program(ProgramId(frame.program_id)).instrs[usize::from(frame.pc)];
        let owner = if let Instr::TargetedHits(h) = ins {
            resolve_seat(actor, h.seat)
        } else {
            actor.opponent()
        };
        let (damage, wr, ignore_effects) = match ins {
            Instr::TargetedHits(h) => match h.kind {
                crate::bytecode::HitKind::Damage {
                    apply_wr,
                    ignore_effects,
                } => (frame.regs[5], apply_wr, ignore_effects),
                crate::bytecode::HitKind::Counters => (frame.regs[5], false, false),
            },
            Instr::BenchSnipeFiltered {
                damage,
                ignore_wr_and_effects,
                ..
            } => (damage, !ignore_wr_and_effects, ignore_wr_and_effects),
            Instr::AllocateOppDamage {
                damage_per_pick, ..
            } => (damage_per_pick, false, false),
            _ => unreachable!(),
        };
        for (idx, target) in seat_slot_range(owner)
            .enumerate()
            .skip(usize::from(frame.flags[6]))
        {
            let picks = frame.target_picks(idx);
            if picks == 0 {
                continue;
            }
            if matches!(ins, Instr::TargetedHits(h) if h.per_slot_coin)
                && self.top_frame().unwrap().flags[5] == 0
            {
                self.top_frame_mut().unwrap().flags[6] = idx as u8;
                self.queue_damage_coin(ChanceKind::TargetHitCoin);
                return;
            }
            let top = self.top_frame_mut().unwrap();
            top.flags[5] = 0;
            top.flags[6] = idx as u8 + 1;
            let amount = damage.saturating_mul(u16::from(picks));
            if matches!(ins, Instr::TargetedHits(h) if h.kind == crate::bytecode::HitKind::Counters)
            {
                if !self.vm_effect_blocked(spec, target)
                    && (is_active_slot(target) || !self.stadium_blocks_bench_counters(spec))
                {
                    self.add_slot_damage(spec, target, amount.saturating_mul(10));
                }
                continue;
            }
            self.deal_attack_damage_opts(spec, actor, target, amount, ignore_effects, (wr, wr));
            if self.pending_damage() {
                self.top_frame_mut().unwrap().stage = 2;
                return;
            }
        }
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    fn place_vm_counters(&mut self, spec: &MatchSpec, slot: usize, count: u8) {
        if self.board[slot].is_occupied()
            && !self.vm_effect_blocked(spec, slot)
            && (is_active_slot(slot) || !self.stadium_blocks_bench_counters(spec))
        {
            self.add_slot_damage(spec, slot, u16::from(count) * 10);
        }
    }

    // --- VM Legal Action Generation ---

    pub(crate) fn collect_vm_prompt_legal_actions(
        &self,
        spec: &MatchSpec,
        chooser: Seat,
        prompt: PromptKind,
        list: &mut ActionList,
    ) {
        if prompt == PromptKind::VmConfirmTrigger {
            list.push(Action::ChooseCount { count: 0 });
            list.push(Action::ChooseCount { count: 1 });
            return;
        }

        let Some(frame) = self.top_frame() else {
            return;
        };
        if ResumeTag::from_u8(frame.resume_tag) != ResumeTag::VmExec {
            return;
        }
        let ins = spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize];
        let actor = Seat::from_u8(frame.actor_seat);
        debug_assert_eq!(self.chooser(), chooser);

        match (prompt, ins) {
            (PromptKind::VmChooseCardDef, Instr::RevealTopToBench {seat,filter,..}) => {
                let owner=resolve_seat(actor,seat);
                let mut defs=[CardDefId(0); MAX_CARDS];
                let n=self.collect_distinct_pile_defs(spec,reveal_pile(owner),&mut defs);
                for &id in &defs[..n] {
                    let d=spec.def(id);
                    if d.is_basic_creature() && !d.enter_only_via_effect && d.matches_in(spec,filter,self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef {def_id:id});
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::PickFromZone { src, filter, min, distinct_elements, dest: dest @ (PickDest::RevealInHand | PickDest::AttachAllToOneChosenSlot(_)), .. }) => {
                self.group_selection_actions(spec, src, filter, min, distinct_elements, dest, list);
            }
            (PromptKind::VmChooseSlot, Instr::PickFromZone {dest: PickDest::AttachAllToOneChosenSlot(filter), ..}) => {
                for slot in seat_slot_range(actor) {
                    if self.group_has_host(spec, slot, filter, None) { list.push(Action::ChooseSlot {slot: slot as u8}); }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SlotOp { action, .. }) => {
                for card in self.attachments(usize::from(frame.flags[5])).filter(|&c| self.attachment_for_action(spec, c, action)) {
                    list.push(Action::ChooseCardDef { def_id: spec.def_id_of(card) });
                }
            }
            (PromptKind::VmChooseSlot, Instr::BounceSlots { seat, filter, .. }) => {
                for (idx, slot) in seat_slot_range(resolve_seat(actor, seat)).enumerate() {
                    if frame.target_picks(idx) == 0 && self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseCount,
                Instr::ChooseMode {
                    count,
                    mode_conds,
                    ..
                },
            ) => {
                let host_slot = self.resolve_host_slot(frame);
                let source_card =
                    (frame.source_card != NONE_U8).then_some(CardId(frame.source_card));
                for mode in 0..count.min(3) {
                    let ok = mode_conds[mode as usize].is_none_or(|cond| {
                        self.eval_condition_excluding(
                            spec,
                            actor,
                            host_slot,
                            frame.flags[2],
                            (source_card, None),
                            cond,
                        )
                    });
                    if ok {
                        list.push(Action::ChooseCount { count: mode });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::SearchAttachToChosenBoard { board_filter, .. }) => {
                for s in seat_slot_range(actor) {
                    if frame.target_picks(s - active_slot(actor)) == 0
                        && self.slot_matches_board_filter_from(spec, s, board_filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.flags[4] > 0 {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchAttachToChosenBoard { energy, .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_filter(CardFilter::BasicEnergyOfElement(energy)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::SwapHostWithDeckCard { filter }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if def.supertype == Supertype::Creature && def.matches_in(spec, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::GuessHiddenStat) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).supertype == Supertype::Creature {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if list.is_empty() {list.push(Action::Done);}
            }
            (PromptKind::VmChooseCount, Instr::GuessHiddenStat) => {
                // Zero cannot be printed HP on an admitted creature. It represents
                // all guesses outside the public catalog, including a deliberate miss.
                list.push(Action::GuessHp { hp: 0 });
                for def in &spec.card_defs {
                    if def.supertype == Supertype::Creature {
                        list.push(Action::GuessHp { hp: def.hp });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckTripleToHand { filters }) => {
                self.group_selection_actions(spec,PickZone::Deck,filters[usize::from(frame.flags[5])],0,false,PickDest::ActorHand,list);
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckPairToHand { first, second }) => {
                let filter = if frame.stage == 1 { first } else { second };
                let skip = if frame.stage == 2 { frame.flags[1] } else { NONE_U8 };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let mut n = 0usize;
                let mut cur = self.piles[deck_pile(actor)].head;
                while cur != NONE_U8 {
                    if cur != skip {
                        let def_id = spec.def_id_of(CardId(cur));
                        if !defs[..n].contains(&def_id) {
                            defs[n] = def_id;
                            n += 1;
                        }
                    }
                    cur = self.cards[cur as usize].next;
                }
                defs[..n].sort_unstable();
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_in(spec, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck | Instr::SearchAndEvolveHostFromDeck) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if let Instr::SearchEvolution {card, ..} = ins && !def.matches_in(spec, card, self.vm_source_species(spec)) { continue; }
                    let legal = if ins == Instr::SearchAndEvolveHostFromDeck {
                        self.resolve_host_slot(frame).is_some_and(|host| {
                            !def.enter_only_via_effect && matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
                                && def.evolves_from_species == Some(spec.def_of(CardId(self.board[host].root_card)).species_id)
                        })
                    } else if frame.stage == 1 {
                        seat_slot_range(actor).any(|s| self.deck_evolution_matches(spec, ins, s, def))
                    } else {
                        self.evolves_onto(spec, frame.flags[1] as usize, def, Stage::Stage2)
                    };
                    if legal {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseSlot, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck) => {
                let def = spec.def_of(CardId(self.piles[reveal_pile(actor)].head));
                for s in seat_slot_range(actor) {
                    if self.deck_evolution_matches(spec, ins, s, def) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHandDownTo { .. } | Instr::DiscardHandExactly { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(chooser), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let host = self.resolve_host_slot(frame).expect("energy host");
                for s in self.own_matching_bench(spec, actor, BoardFilter::Any) {
                    if s != host {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let elem = match ins {
                    Instr::DiscardHostEnergyByUnits { element, .. } => element,
                    _ => None,
                };
                if frame.flags[6] == 0 {
                    list.push(Action::Done);
                }
                let host = self.resolve_host_slot(frame).expect("energy host");
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, host, &mut defs);
                for &def_id in &defs[..n] {
                    if self.find_attached_energy_by_def(spec, host, def_id)
                        .is_some_and(|card| {
                            let (lane, units) = self.energy_units(spec, host, card);
                            units > 0
                                && elem.is_none_or(|e| {
                                    (crate::spec::energy_lane_mask(lane) & (1u16 << e as u8)) != 0
                                })
                        })
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DevolveOwnSlot { element }) => {
                for s in seat_slot_range(actor).filter(|&s| self.can_devolve(spec, s, element)) {
                    list.push(Action::ChooseSlot { slot: s as u8 });
                }
            }
            (PromptKind::VmChooseCount, Instr::DevolveOwnSlot { .. }) => {
                let depth = self.evo_depth(frame.flags[4] as usize);
                for count in 1..=depth {
                    list.push(Action::ChooseCount { count });
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                let seat = if matches!(ins, Instr::MoveOppActiveEnergyToBench | Instr::MoveOppEnergyBetweenOppSlots) {
                    actor.opponent()
                } else {
                    actor
                };
                if frame.stage == 1 && matches!(ins, Instr::MoveEnergyBetween {..}) && frame.flags[6] > 0 {
                    list.push(Action::Done);
                }
                for s in seat_slot_range(seat) {
                    let eligible = if frame.stage == 1 {
                        self.energy_move_source(spec, ins, s)
                            && seat_slot_range(seat).any(|d| self.energy_move_dest(spec, ins, s, d))
                    } else {
                        self.energy_move_dest(spec, ins, frame.flags[4] as usize, s)
                    };
                    if eligible {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let src = frame.flags[4] as usize;
                let n = self.distinct_attached_energy_defs(spec, src, &mut defs);
                for &def_id in &defs[..n] {
                    if self.find_attached_energy_by_def(spec, src, def_id)
                        .is_some_and(|c| self.energy_can_move(spec, ins, src, c)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::TopDeckPick {
                    filter, min, dest, ..
                },
            ) => {
                let dest_ok = match dest {
                    PickDest::AttachToHost => self.resolve_host_slot(frame).is_some(),
                    PickDest::AttachToChosenActorSlots => {
                        seat_slot_range(actor).any(|s| self.board[s].is_occupied())
                    }
                    _ => true,
                };
                if dest_ok {
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                    for &def_id in &defs[..n] {
                        if spec
                            .def(def_id)
                            .matches_in(spec, filter, self.vm_source_species(spec))
                            && self.pick_card_has_destination(spec, dest, spec.def(def_id))
                        {
                            list.push(Action::ChooseCardDef { def_id });
                        }
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::BottomDeckPick { filter, min, .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if spec
                        .def(def_id)
                        .matches_in(spec, filter, self.vm_source_species(spec))
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::TopDeckPick {
                    dest: PickDest::AttachToChosenActorSlots,
                    ..
                },
            ) => {
                let held = self.piles[shuffle_buf_pile(actor)].head;
                for s in seat_slot_range(actor) {
                    if held != NONE_U8 && self.energy_accepts_host(spec, s, spec.def_of(CardId(held))) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::DiscardTools { min, .. } | Instr::DiscardOwnBoardEnergyFiltered { min, .. },
            ) => {
                if frame.stage == 1 {
                    for s in 0..self.board.len() {
                        if self.vm_loop_slot_eligible(spec, ins, actor, s) {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                    if frame.flags[4] >= min || list.is_empty() {
                        list.push(Action::Done);
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::DiscardOwnBoardEnergy { .. } | Instr::MoveOppDamageCounters { .. },
            ) => {
                if frame.stage == 1 {
                    for s in 0..self.board.len() {
                        if self.vm_loop_slot_eligible(spec, ins, actor, s) {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                    list.push(Action::Done);
                } else {
                    let src = frame.flags[5] as usize;
                    for d in seat_slot_range(actor.opponent()) {
                        if self.opp_counter_dst_ok(actor, src, d) {
                            list.push(Action::ChooseSlot { slot: d as u8 });
                        }
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardTools { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.attached_tool_defs(spec, frame.flags[5] as usize, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOwnBoardEnergy { .. } | Instr::DiscardOwnBoardEnergyFiltered { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_host_matching_energy_defs(spec, frame.flags[5] as usize, board_energy_filter(ins), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchOwnMatchingBenchToActive { filter, .. }) => {
                for s in self.own_matching_bench(spec, actor, filter) {
                    list.push(Action::ChooseSlot { slot: s as u8 });
                }
            }
            (PromptKind::VmChooseSlot, Instr::HealSlotAndDiscardAttachedEnergy { seat, filter, .. }) => {
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(resolve_seat(actor, seat)) {
                    if self.slot_matches_board_filter_from(spec, s, filter, source_species)
                        && !self.vm_effect_blocked(spec, s)
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::ChooseBoardSlot { seat, filter }) => {
                let target_seat = resolve_seat(actor, seat);
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(target_seat) {
                    if self.slot_matches_board_filter_from(spec, s, filter, source_species) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::BenchSnipeDamage { .. } | Instr::PlaceCountersOnChosenOppSlot { .. },
            ) => {
                let opp = actor.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DistributeBenchCounters { .. }) => {
                let opp = actor.opponent();
                let limit = self.header.bench_limit[opp as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(opp, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveDamageCounters { .. }) => {
                if frame.stage == 1 {
                    for s in seat_slot_range(actor) {
                        if self.board[s].is_occupied() && self.board[s].damage >= 10 {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                } else if frame.stage == 2 {
                    let opp = actor.opponent();
                    for s in seat_slot_range(opp) {
                        if self.board[s].is_occupied() {
                            list.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
            }
            (PromptKind::VmChooseCount, Instr::MoveDamageCounters { max_counters }) => {
                let src = frame.flags[4] as usize;
                let src_counters = (self.board[src].damage / 10).min(u8::MAX as u16) as u8;
                let max_move = max_counters.min(src_counters);
                for count in 1..=max_move {
                    list.push(Action::ChooseCount { count });
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchActive { seat }) => {
                let target_seat = resolve_seat(actor, seat);
                let limit = self.header.bench_limit[target_seat as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(target_seat, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::EvolutionSkipBasicToStage2) => {
                for s in seat_slot_range(actor) {
                    if self.slot_has_evolution_skip_target(spec, actor, s) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::EvolutionSkipBasicToStage2) => {
                let basic_slot = frame.flags[4] as usize;
                let basic_def = spec.def_of(CardId(self.board[basic_slot].root_card));
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    if stage2_can_skip_onto_basic(spec, basic_def, spec.def(def_id)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::DiscardOppEnergy { special_only }) => {
                let opp = actor.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied()
                        && !self.vm_effect_blocked(spec, s)
                        && self.slot_has_attached_energy(spec, s, special_only)
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOppEnergy { special_only }) => {
                let target_slot = frame.flags[4] as usize;
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs_filtered(
                    spec,
                    target_slot,
                    special_only,
                    &mut defs,
                );
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (PromptKind::VmChooseCardDef, Instr::TopDeckSplit { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, reveal_pile(actor), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::PickFromZone {
                    zone_owner,
                    src,
                    filter,
                    distinct_elements,
                    dest,
                    ..
                },
            ) => {
                let src_seat = resolve_seat(actor, zone_owner);
                let src_pile = pick_zone_pile(src_seat, src);
                let picked = frame.flags[4];
                let eff_min = frame.flags[5];
                let used_mask = frame.regs[0];
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, src_pile, &mut defs);
                if picked == frame.flags[6] {
                    list.push(Action::Done);
                    return;
                }
                for &def_id in &defs[..n] {
                    let def = spec.def(def_id);
                    if def.matches_in(spec, filter, self.vm_source_species(spec))
                        && self.pick_card_has_destination(spec, dest, def)
                        && (dest != PickDest::ActorBench
                            || filter != CardFilter::SameSpeciesAsSource
                            || def.is_basic_creature())
                        && (!distinct_elements || (used_mask & (1u16 << (def.element as u8))) == 0)
                    {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if picked >= eff_min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::PickFromZone {
                    dest:
                        dest @ (PickDest::SplitHandAndAttach
                        | PickDest::AttachToChosenActorSlots
                        | PickDest::AttachToMatchingActorSlots(_)),
                    ..
                },
            ) => {
                let source_species = self.vm_source_species(spec);
                for s in seat_slot_range(actor) {
                    let filter = if let PickDest::AttachToMatchingActorSlots(filter) = dest {
                        filter
                    } else {
                        BoardFilter::Any
                    };
                    let held = self.piles[reveal_pile(actor)].head;
                    if held != NONE_U8 && self.energy_accepts_host(spec, s, spec.def_of(CardId(held)))
                        && self.slot_matches_board_filter_from(spec, s, filter, source_species) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::CopyBenchAttack { filter }) => {
                let source_species = self.vm_source_species(spec);
                let host_slot = self.resolve_host_slot(frame);
                let attack_idx = (frame.flags[7] & 0x7F).checked_sub(1);
                for s in seat_slot_range(actor) {
                    if !is_active_slot(s)
                        && self.slot_matches_board_filter_from(spec, s, filter, source_species)
                        && self.copyable_attack_mask(spec, actor, host_slot, s, attack_idx) != 0
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            (PromptKind::VmChooseCount, Instr::CopyLastDiscardedAttack {..}) => {
                for count in 0..2 { if frame.flags[5] & (1 << count) != 0 { list.push(Action::ChooseCount {count}); } }
            }
            (PromptKind::VmChooseCount, Instr::CopyBenchAttack { .. } | Instr::CopyOppAttack {..} | Instr::CopyOppActiveAttackIfTera) => {
                let host_slot = self.resolve_host_slot(frame);
                let attack_idx = (frame.flags[7] & 0x7F).checked_sub(1);
                let mask = self.copyable_attack_mask(
                    spec,
                    actor,
                    host_slot,
                    frame.flags[4] as usize,
                    attack_idx,
                );
                for idx in 0..2u8 {
                    if mask & (1 << idx) != 0 {
                        list.push(Action::ChooseCount { count: idx });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveOwnEnergyToHost { .. }) => {
                let host = self.resolve_host_slot(frame);
                for s in seat_slot_range(actor) {
                    if host.is_some_and(|dst| self.can_supply_host(spec, s, dst)) {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                list.push(Action::Done);
            }
            (PromptKind::VmChooseCardDef, Instr::MoveOwnEnergyToHost { .. }) => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let src = frame.flags[4] as usize;
                let n = self.distinct_attached_energy_defs(spec, src, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveHostEnergy { min, filter, .. },
            ) => {
                if let Some(host) = self.resolve_host_slot(frame) {
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.distinct_host_matching_energy_defs(spec, host, filter, &mut defs);
                    for &def_id in &defs[..n] {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if frame.flags[4] >= min || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseSlot,
                Instr::AttachToDistinctTargets {
                    board_filter,
                    min_targets,
                    ..
                },
            ) => {
                let source_species = self.vm_source_species(spec);
                let base = active_slot(actor);
                for s in seat_slot_range(actor) {
                    let bit = 1u16 << (s - base);
                    if (frame.regs[0] & bit) == 0
                        && self.slot_matches_board_filter_from(
                            spec,
                            s,
                            board_filter,
                            source_species,
                        )
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.regs[0].count_ones() >= u32::from(min_targets) || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::AttachToDistinctTargets {
                    src, card_filter, ..
                },
            ) => {
                let pile = pick_zone_pile(actor, src);
                let source_species = self.vm_source_species(spec);
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, pile, &mut defs);
                for &def_id in &defs[..n] {
                    if spec.def(def_id).matches_in(spec, card_filter, source_species)
                        && self.energy_accepts_host(spec, frame.flags[5] as usize, spec.def(def_id)) {
                        list.push(Action::ChooseCardDef { def_id });
                    }
                }
                if src == PickZone::Deck || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            (PromptKind::VmChooseCount, Instr::LockChosenOppAttackSlot) => {
                let target = active_slot(actor.opponent());
                let attacks = spec.def_of(CardId(self.board[target].root_card)).attacks;
                for (idx, atk) in attacks.into_iter().enumerate() {
                    if atk.is_some() {
                        list.push(Action::ChooseCount { count: idx as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::BenchSnipeFiltered { .. } | Instr::AllocateOppDamage { .. } | Instr::TargetedHits(_)) => {
                let owner = if let Instr::TargetedHits(h) = ins { resolve_seat(actor,h.seat) } else { actor.opponent() };
                for (idx, slot) in seat_slot_range(owner).enumerate() {
                    let eligible = match ins {
                        Instr::TargetedHits(h) => (!h.distinct || frame.target_picks(idx) == 0) && self.slot_matches_board_filter_from(spec,slot,h.filter,self.vm_source_species(spec)),
                        Instr::BenchSnipeFiltered { filter, .. } => frame.target_picks(idx) == 0
                            && self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)),
                        _ => self.board[slot].is_occupied(),
                    };
                    if eligible {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::SwitchActiveFiltered { seat, filter, .. }) => {
                for slot in seat_slot_range(resolve_seat(actor, seat)).skip(1) {
                    if self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec)) {
                        list.push(Action::ChooseSlot { slot: slot as u8 });
                    }
                }
            }
            (PromptKind::VmChooseSlot, Instr::MultiplyOppCounters { min_targets, .. }) => {
                let opp = actor.opponent();
                let base = active_slot(opp);
                for s in seat_slot_range(opp) {
                    let bit = 1u16 << (s - base);
                    if (frame.regs[0] & bit) == 0 && self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
                if frame.flags[4] >= min_targets || list.is_empty() {
                    list.push(Action::Done);
                }
            }
            _ => {}
        }
    }

    // --- VM Prompt & Chance Resumption ---

    pub(crate) fn apply_vm_prompt_action(
        &mut self,
        spec: &MatchSpec,
        chooser: Seat,
        prompt: PromptKind,
        action: Action,
    ) {
        if prompt == PromptKind::VmConfirmTrigger {
            let frame = self.pop_frame().expect("vm confirm trigger frame");
            let context = VmContext::from_u8(frame.flags[3]);
            if let Action::ChooseCount { count: 1 } = action {
                if spec.def_of(CardId(frame.source_card)).trigger.is_some_and(|t| matches!(t.kind, TriggerKind::OnMoveBenchToActive | TriggerKind::OnMoveActiveToBench)) {
                    self.board[frame.flags[0] as usize].ability_used_mask |= 2;
                }
                if frame.flags[2] != NONE_U8 {
                    let bit = frame.flags[2];
                    self.ability_group_used[chooser as usize] |= 1u32 << bit;
                }
                self.start_vm_program(
                    spec,
                    ProgramId(frame.program_id),
                    chooser,
                    frame.flags[0],
                    frame.flags[1],
                    frame.actor_incarnation,
                    frame.source_card,
                    context,
                );
            } else {
                self.finish_vm_or_triggers(spec, context);
            }
            return;
        }

        let frame_copy = *self.top_frame().expect("vm frame must exist");
        debug_assert_eq!(ResumeTag::from_u8(frame_copy.resume_tag), ResumeTag::VmExec);
        let pid = ProgramId(frame_copy.program_id);
        let ins = spec.program(pid).instrs[frame_copy.pc as usize];
        let actor = Seat::from_u8(frame_copy.actor_seat);
        debug_assert_eq!(self.chooser(), chooser);

        match (prompt, ins) {
            (PromptKind::VmChooseCardDef, Instr::RevealTopToBench {seat,max,..}) => {
                let owner=resolve_seat(actor,seat);
                if let Action::ChooseCardDef {def_id}=action {
                    let card=self.find_first_in_pile_by_def(spec,reveal_pile(owner),def_id).unwrap();
                    self.remove_from_pile(reveal_pile(owner),card);
                    let slot=self.first_empty_bench_slot(owner).unwrap();
                    self.bench_from_zone(spec,slot,card,PickZone::Deck);
                    self.top_frame_mut().unwrap().flags[4]+=1;
                    if frame_copy.flags[4]+1 < max && self.first_empty_bench_slot(owner).is_some() && self.piles[reveal_pile(owner)].len>0 {self.prompt_vm(actor,PromptKind::VmChooseCardDef,1); return;}
                }
                self.finish_revealed_bench(owner);
            }
            (PromptKind::VmChooseCardDef, Instr::PickFromZone { src, dest: dest @ (PickDest::RevealInHand | PickDest::AttachAllToOneChosenSlot(_)), .. }) => {
                self.commit_group_pick(spec, actor, src, action);
                if self.top_frame().unwrap().flags[5] == frame_copy.flags[6] {
                    self.finish_group_selection(spec, actor, src, dest);
                } else { self.prompt_vm(actor,PromptKind::VmChooseCardDef,1); }
            }
            (PromptKind::VmChooseSlot, Instr::PickFromZone { dest: PickDest::AttachAllToOneChosenSlot(_), .. }) => {
                let Action::ChooseSlot {slot} = action else {unreachable!()};
                let held = self.take_group_selection();
                for n in 0..self.header.card_count {
                    let card = CardId(n);
                    if held.is_pending(card) {
                        self.remove_from_pile(reveal_pile(actor),card);
                        self.attach_energy_from_zone(spec,usize::from(slot),card,PickZone::Deck);
                    }
                }
                self.queue_vm_deck_shuffle(actor);
            }
            (PromptKind::VmChooseCardDef, Instr::SlotOp { action: effect, .. }) => {
                let Action::ChooseCardDef { def_id } = action else { unreachable!() };
                let slot = usize::from(frame_copy.flags[5]);
                let card = self.attachments(slot).find(|&c| spec.def_id_of(c) == def_id && self.attachment_for_action(spec, c, effect)).unwrap();
                self.discard_attached(spec, slot, card);
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::BounceSlots { seat, filter, count, all_except_chosen, to_deck }) => {
                let Action::ChooseSlot { slot } = action else { unreachable!() };
                let owner = resolve_seat(actor, seat);
                let top = self.top_frame_mut().unwrap();
                top.add_target_pick(usize::from(slot) - active_slot(owner));
                let frame = *top;
                let mut eligible = [false; 9];
                for (idx, s) in seat_slot_range(owner).enumerate() {
                    eligible[idx] = self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec));
                }
                if frame.flags[4] < count && eligible.iter().enumerate().any(|(i,&ok)| ok && frame.target_picks(i) == 0) { self.prompt_vm(actor,PromptKind::VmChooseSlot,1); return; }

                let sizes = [Seat::P0, Seat::P1].map(|s| self.piles[deck_pile(s)].len);
                for (idx, s) in seat_slot_range(owner).enumerate() {
                    if eligible[idx] && (frame.target_picks(idx) > 0) != all_except_chosen && !self.vm_effect_blocked(spec, s) {
                        if to_deck { self.clear_slot_to_pile(s, deck_pile(owner), Zone::Deck, 0); }
                        else { self.clear_slot_to_pile(s, hand_pile(owner), Zone::Hand, REVEAL_P0 | REVEAL_P1 | REVEAL_PUBLIC); }
                    }
                }
                let mut shuffle = 0;
                for who in [Seat::P0, Seat::P1] {
                    if self.piles[deck_pile(who)].len > sizes[who as usize] { shuffle |= 1 << who as u8; }
                }
                if self.queue_next_moved_energy_shuffle(shuffle) { return; }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCount, Instr::ChooseMode { jump_targets, .. }) => {
                if let Action::ChooseCount { count } = action {
                    self.set_vm_pc(jump_targets[count as usize]);
                }
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::SearchAttachToChosenBoard { max_hosts, board_filter, .. }) => {
                if let Action::ChooseSlot { slot } = action {
                    let relative = slot as usize - active_slot(actor);
                    let f = self.top_frame_mut().expect("selection frame");
                    f.flags[4] += 1;
                    let mut ranks = f.regs[relative / 2].to_le_bytes();
                    ranks[relative % 2] = f.flags[4];
                    f.regs[relative / 2] = u16::from_le_bytes(ranks);
                    if f.flags[4] < max_hosts && seat_slot_range(actor).any(|s|
                        self.top_frame().expect("selection frame").target_picks(s - active_slot(actor)) == 0
                            && self.slot_matches_board_filter_from(spec, s, board_filter, self.vm_source_species(spec))) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                }
                if self.top_frame().expect("selection frame").flags[4] == 0 {
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                } else {
                    self.conceal_opp_deck_positions_preserving_non_prize(actor);
                    self.mark_deck_multiset_known(actor);
                    self.begin_next_host_search(actor);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchAttachToChosenBoard { .. }) => {
                let slot = frame_copy.flags[1] as usize;
                if let Action::ChooseCardDef { def_id } = action {
                    let card = self.take_public_search_result(spec, actor, def_id);
                    self.attach_energy_from_zone(spec, slot, card, PickZone::Deck);
                    let f = self.top_frame_mut().expect("selection frame");
                    f.flags[2] += 1;
                    if is_active_slot(slot) { f.regs[5] = 1; }
                }
                if frame_copy.flags[6] < frame_copy.flags[4] && self.piles[deck_pile(actor)].len != 0 {
                    self.begin_next_host_search(actor);
                } else {
                    self.queue_vm_deck_shuffle(actor);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SwapHostWithDeckCard { .. }) => {
                if let Action::ChooseCardDef { def_id } = action {
                    let slot = self.resolve_host_slot(&frame_copy).expect("swap host");
                    let old = CardId(self.board[slot].root_card);
                    let new = self.take_public_search_result(spec, actor, def_id);
                    let row = &mut self.cards[new.0 as usize];
                    row.zone = Zone::BoardRoot as u8;
                    row.host = slot as u8;
                    row.flags = 0;
                    row.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
                    self.board[slot].root_card = new.0;
                    self.push_pile_back(deck_pile(actor), old, Zone::Deck, REVEAL_PUBLIC);
                    self.discard_invalid_energy(spec, slot);
                    self.update_bench_limits(spec);
                    self.top_frame_mut().expect("swap frame").flags[2] = 1;
                }
                self.queue_vm_deck_shuffle(actor);
            }
            (PromptKind::VmChooseCardDef, Instr::GuessHiddenStat) => {
                let Action::ChooseCardDef { def_id } = action else {
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                    return;
                };
                let card = self.find_first_in_pile_by_def(spec, hand_pile(actor), def_id).expect("legal creature");
                self.top_frame_mut().expect("guess frame").flags[4] = card.0;
                self.scratch[crate::state::HIDDEN_CONDITION_READ] = 1;
                self.prompt_vm(actor.opponent(), PromptKind::VmChooseCount, 2);
            }
            (PromptKind::VmChooseCount, Instr::GuessHiddenStat) => {
                let Action::GuessHp { hp } = action else { unreachable!() };
                let card = CardId(frame_copy.flags[4]);
                let def = spec.def_of(card);
                self.cards[card.0 as usize].reveal_mask |= REVEAL_PUBLIC;
                self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def.id);
                let frame = self.top_frame_mut().expect("guess frame");
                frame.flags[2] = u8::from(hp == def.hp);
                frame.flags[4] = 0;
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckTripleToHand { .. }) => {
                self.commit_group_pick(spec,actor,PickZone::Deck,action);
                if frame_copy.flags[5]==2 {self.finish_group_selection(spec,actor,PickZone::Deck,PickDest::ActorHand);}
                else {self.prompt_vm(actor,PromptKind::VmChooseCardDef,frame_copy.stage+1);}
            }
            (PromptKind::VmChooseCardDef, Instr::SearchDeckPairToHand { .. }) => {
                // Both substages always prompt, including after declining the first pick.
                // Keep the first pick inside deck_pile (tracked in flags[1]) until stage 2
                // resolves so neither the card nor its existence leaks via pile lengths.
                if frame_copy.stage == 1 {
                    let chosen = match action {
                        Action::ChooseCardDef { def_id } => self.deck_search_copy(spec, actor, def_id).0,
                        _ => NONE_U8,
                    };
                    self.top_frame_mut().expect("vm frame").flags[1] = chosen;
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                } else {
                    let first_cid = frame_copy.flags[1];
                    let second_cid = match action {
                        Action::ChooseCardDef { def_id } => {
                            let mut cur = self.piles[deck_pile(actor)].head;
                            let mut sel = None;
                            while cur != NONE_U8 {
                                if cur != first_cid {
                                    let c = CardId(cur);
                                    if spec.def_id_of(c) == def_id {
                                        sel.get_or_insert(c);
                                        if self.cards[cur as usize].reveal_mask
                                            & crate::state::REVEAL_KNOWN_NOT_PRIZE
                                            != 0
                                        {
                                            sel = Some(c);
                                            break;
                                        }
                                    }
                                }
                                cur = self.cards[cur as usize].next;
                            }
                            sel.expect("legal second search result").0
                        }
                        _ => NONE_U8,
                    };
                    let mut picked = 0u8;
                    for raw in [first_cid, second_cid] {
                        if raw != NONE_U8 {
                            let card = CardId(raw);
                            self.remove_from_pile(deck_pile(actor), card);
                            self.on_public_deck_pop(spec, actor, card);
                            self.cards[raw as usize].flags = 0;
                            self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, spec.def_id_of(card));
                            self.push_pile_back(hand_pile(actor), card, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(actor));
                            picked += 1;
                        }
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[1] = NONE_U8;
                    top.flags[2] = picked;
                    self.queue_vm_deck_shuffle(actor);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck | Instr::SearchAndEvolveHostFromDeck) => {
                if let Action::ChooseCardDef { def_id } = action {
                    let card = self.take_public_search_result(spec, actor, def_id);
                    if ins == Instr::SearchAndEvolveHostFromDeck {
                        let host = self.resolve_host_slot(&frame_copy).expect("live evolution host");
                        self.evolve_slot(spec, host, card);
                        self.top_frame_mut().expect("vm frame").flags[2] = 1;
                        self.queue_vm_deck_shuffle(actor);
                        return;
                    }
                    if frame_copy.stage == 1 {
                        self.push_pile_back(reveal_pile(actor), card, Zone::TempReveal, REVEAL_PUBLIC | reveal_bit_for(actor));
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 2);
                        return;
                    }
                    self.evolve_slot(spec, frame_copy.flags[1] as usize, card);
                    self.top_frame_mut().expect("vm frame").flags[2] = 2;
                }
                self.queue_vm_deck_shuffle(actor);
            }
            (PromptKind::VmChooseSlot, Instr::SearchEvolution { .. } | Instr::SearchAndEvolveFromDeck) => {
                let Action::ChooseSlot { slot } = action else { unreachable!() };
                let card = self.pop_pile_front(reveal_pile(actor)).expect("revealed evolution");
                self.evolve_slot(spec, slot as usize, card);
                let top = self.top_frame_mut().expect("vm frame");
                top.flags[1] = slot;
                top.flags[2] = 1;
                if !matches!(ins, Instr::SearchEvolution {chain_stage2: false,..}) && self.piles[deck_pile(actor)].len > 0 {
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 3);
                } else {
                    self.queue_vm_deck_shuffle(actor);
                }
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHandDownTo { .. } | Instr::DiscardHandExactly { .. }) => {
                let Action::ChooseCardDef { def_id } = action else { unreachable!() };
                let hand = hand_pile(chooser);
                let card = self.find_first_in_pile_by_def(spec, hand, def_id).expect("chosen hand card");
                self.remove_from_pile(hand, card);
                self.on_public_hand_pop(spec, chooser, card);
                self.push_pile_back(discard_pile(chooser), card, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                self.top_frame_mut().expect("vm frame").flags[2] += 1;
                if self.piles[hand].len <= frame_copy.flags[4] {
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                } else {
                    self.prompt_vm(chooser, PromptKind::VmChooseCardDef, 1);
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let Action::ChooseSlot { slot } = action else { unreachable!() };
                self.top_frame_mut().expect("vm frame").flags[5] = slot;
                self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardHostEnergyByUnits { .. } | Instr::MoveHostEnergyUnitsToChosenBench { .. }) => {
                let (elem, to_deck) = match ins {
                    Instr::DiscardHostEnergyByUnits { element, to_deck, .. } => (element, to_deck),
                    _ => (None, false),
                };
                if action == Action::Done {
                    if to_deck && self.queue_next_moved_energy_shuffle(frame_copy.regs[1]) {
                        return;
                    }
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                    return;
                }
                let Action::ChooseCardDef { def_id } = action else { unreachable!() };
                let host = self.resolve_host_slot(&frame_copy).expect("energy host");
                let card = self.find_attached_energy_by_def(spec, host, def_id).expect("chosen energy");
                let units = self.energy_units(spec, host, card).1;
                let mut owner_mask = frame_copy.regs[1];
                if matches!(ins, Instr::DiscardHostEnergyByUnits { .. }) {
                    if to_deck {
                        let owner = Seat::from_u8(self.cards[card.0 as usize].owner);
                        self.detach_card_from_slot(host, card);
                        self.push_pile_back(deck_pile(owner), card, Zone::Deck, REVEAL_PUBLIC);
                        owner_mask |= 1u16 << (owner as u8);
                    } else {
                        self.discard_attached(spec, host, card);
                    }
                } else {
                    self.detach_card_from_slot(host, card);
                    self.attach_energy_from_zone(spec, frame_copy.flags[5] as usize, card, PickZone::Discard);
                }
                let remaining = frame_copy.flags[6].saturating_sub(units);
                let top = self.top_frame_mut().expect("vm frame");
                // A whole card moves even when only one of its units is selected.
                // The selected cards can pay any total between their count and their unit sum.
                top.flags[2] = top.flags[2].saturating_add(units);
                top.flags[4] -= 1;
                top.flags[6] = remaining;
                top.regs[1] = owner_mask;
                let card_limit = top.flags[4];
                let available = match elem {
                    Some(e) => self.energy_units_matching(spec, host, &[e]),
                    None => self.energy_units_matching(spec, host, &[]),
                };
                if card_limit == 0 || available == 0 {
                    if to_deck && self.queue_next_moved_energy_shuffle(owner_mask) {
                        return;
                    }
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                } else {
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                }
            }
            (PromptKind::VmChooseSlot, Instr::DevolveOwnSlot { .. }) => {
                if let Action::ChooseSlot { slot } = action {
                    let depth = self.evo_depth(slot as usize);
                    if depth > 1 {
                        self.top_frame_mut().expect("vm frame").flags[4] = slot;
                        self.prompt_vm(actor, PromptKind::VmChooseCount, 2);
                        return;
                    }
                    self.devolve(slot as usize);
                    self.discard_invalid_energy(spec, slot as usize);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCount, Instr::DevolveOwnSlot { .. }) => {
                if let Action::ChooseCount { count } = action {
                    let slot = frame_copy.flags[4] as usize;
                    for _ in 0..count {
                        if self.board[slot].evo_head != NONE_U8 {
                            self.devolve(slot);
                        }
                    }
                    self.discard_invalid_energy(spec, slot);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::PlaceCountersOnChosenOppSlot { counters }) => {
                if let Action::ChooseSlot { slot } = action {
                    self.place_vm_counters(spec, slot as usize, counters);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (
                PromptKind::VmChooseSlot,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                if action == Action::Done {
                    self.top_frame_mut().unwrap().flags[2] = frame_copy.flags[6];
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                    return;
                }
                let Action::ChooseSlot { slot } = action else {
                    unreachable!()
                };
                if frame_copy.stage == 1 {
                    self.top_frame_mut().expect("vm frame").flags[4] = slot;
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                } else {
                    let src = frame_copy.flags[4] as usize;
                    let opp_move = matches!(
                        ins,
                        Instr::MoveOppEnergyBetweenOppSlots | Instr::MoveOppActiveEnergyToBench
                    );
                    if opp_move || !self.vm_effect_blocked(spec, slot as usize) {
                        let card = self
                            .find_attached_energy_by_def(spec, src, CardDefId(frame_copy.regs[0]))
                            .expect("chosen energy");
                        self.detach_card_from_slot(src, card);
                        if opp_move && self.vm_effect_blocked(spec, slot as usize) {
                            let owner = Seat::from_u8(self.cards[card.0 as usize].owner);
                            self.push_pile_back(
                                discard_pile(owner),
                                card,
                                Zone::Discard,
                                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                            );
                        } else {
                            self.attach_energy_from_zone(
                                spec,
                                slot as usize,
                                card,
                                PickZone::Discard,
                            );
                        }
                    }
                    if let Instr::MoveEnergyBetween { max, .. } = ins {
                        let done = frame_copy.flags[6] + 1;
                        self.top_frame_mut().unwrap().flags[6] = done;
                        self.top_frame_mut().unwrap().flags[2] = done;
                        if done < max
                            && seat_slot_range(actor).any(|s| {
                                self.energy_move_source(spec, ins, s)
                                    && seat_slot_range(actor).any(|d| self.energy_move_dest(spec, ins, s, d))
                            })
                        {
                            self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                            return;
                        }
                    }
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                }
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveAttachedEnergy { .. }
                | Instr::MoveEnergyBetween { .. } | Instr::MoveAttachedEnergyFiltered { .. }
                | Instr::MoveOppEnergyBetweenOppSlots
                | Instr::MoveOppActiveEnergyToBench
                | Instr::MoveHostEnergyToBench { .. },
            ) => {
                let Action::ChooseCardDef { def_id } = action else {
                    unreachable!()
                };
                self.top_frame_mut().expect("vm frame").regs[0] = def_id.0;
                self.prompt_vm(actor, PromptKind::VmChooseSlot, 3);
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::TopDeckPick {
                    max,
                    rest_dest,
                    reveal_public,
                    dest,
                    ..
                },
            ) => {
                let mut picked = frame_copy.flags[4];
                if let Action::ChooseCardDef { def_id } = action {
                    let card = self
                        .find_first_in_pile_by_def(spec, reveal_pile(actor), def_id)
                        .expect("looked-at card");
                    self.remove_from_pile(reveal_pile(actor), card);
                    if reveal_public || dest != PickDest::ActorHand {
                        self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
                    }
                    match dest {
                        PickDest::ActorHand => {
                            let old_flags = self.cards[card.0 as usize].flags;
                            let old_mask = self.cards[card.0 as usize].reveal_mask;
                            let sole_card =
                                picked == 0 && self.piles[reveal_pile(actor)].len == 0;
                            let (mask, keep_flags) = if reveal_public {
                                (reveal_bit_for(actor) | REVEAL_PUBLIC, 0u8)
                            } else if (old_mask & crate::state::REVEAL_MIXED_GROUP) != 0 {
                                (reveal_bit_for(actor) | old_mask, old_flags)
                            } else if sole_card {
                                (
                                    reveal_bit_for(actor) | (old_mask & REVEAL_PUBLIC),
                                    old_flags & crate::state::FLAG_SHUFFLED_MIXED_POOL,
                                )
                            } else {
                                if (frame_copy.flags[5] & 0x7F) == 2 {
                                    self.conceal_public_in_pile(reveal_pile(actor));
                                }
                                let np = if (old_mask
                                    & (REVEAL_PUBLIC | crate::state::REVEAL_KNOWN_NOT_PRIZE))
                                    != 0
                                    && self.header.turn > 0
                                {
                                    crate::state::REVEAL_KNOWN_NOT_PRIZE
                                } else {
                                    0
                                };
                                (reveal_bit_for(actor) | np, old_flags)
                            };
                            self.push_pile_back(hand_pile(actor), card, Zone::Hand, mask);
                            self.cards[card.0 as usize].flags = keep_flags;
                        }
                        PickDest::AttachToHost => {
                            if let Some(host) = self.resolve_host_slot(&frame_copy) {
                                self.attach_energy_from_zone(spec, host, card, PickZone::Deck);
                            } else {
                                self.push_pile_back(
                                    discard_pile(actor),
                                    card,
                                    Zone::Discard,
                                    REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                                );
                            }
                        }
                        PickDest::AttachToChosenActorSlots => {
                            self.push_pile_back(
                                shuffle_buf_pile(actor),
                                card,
                                Zone::TempReveal,
                                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                            );
                            self.prompt_vm(actor, PromptKind::VmChooseSlot, 2);
                            return;
                        }
                        _ => unreachable!("validated top deck dest"),
                    }
                    picked += 1;
                    self.top_frame_mut().expect("vm frame").flags[4] = picked;
                    if picked < max && self.piles[reveal_pile(actor)].len > 0 {
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                }
                self.finish_top_deck_pick(
                    spec,
                    actor,
                    picked,
                    rest_dest,
                    reveal_public || dest != PickDest::ActorHand,
                );
            }
            (
                PromptKind::VmChooseSlot,
                Instr::TopDeckPick {
                    max,
                    rest_dest,
                    dest: PickDest::AttachToChosenActorSlots,
                    ..
                },
            ) => {
                if let Action::ChooseSlot { slot } = action {
                    let card = self
                        .pop_pile_front(shuffle_buf_pile(actor))
                        .expect("held top deck attachment");
                    self.attach_energy_from_zone(spec, slot as usize, card, PickZone::Deck);
                    self.top_frame_mut().expect("vm frame").flags[1] = slot;
                }
                let picked = frame_copy.flags[4].saturating_add(1);
                self.top_frame_mut().expect("vm frame").flags[4] = picked;
                if picked < max && self.piles[reveal_pile(actor)].len > 0 {
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                    return;
                }
                self.finish_top_deck_pick(spec, actor, picked, rest_dest, true);
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::BottomDeckPick {
                    max,
                    rest_dest,
                    reveal_public,
                    ..
                },
            ) => {
                let mut picked = frame_copy.flags[4];
                if let Action::ChooseCardDef { def_id } = action {
                    let card = self
                        .find_first_in_pile_by_def(spec, reveal_pile(actor), def_id)
                        .expect("looked-at card");
                    self.remove_from_pile(reveal_pile(actor), card);
                    if reveal_public {
                        self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
                    }
                    let old_flags = self.cards[card.0 as usize].flags;
                    let old_mask = self.cards[card.0 as usize].reveal_mask;
                    let sole_card = picked == 0 && self.piles[reveal_pile(actor)].len == 0;
                    let (mask, keep_flags) = if reveal_public {
                        (reveal_bit_for(actor) | REVEAL_PUBLIC, 0u8)
                    } else if (old_mask & crate::state::REVEAL_MIXED_GROUP) != 0 {
                        (reveal_bit_for(actor) | old_mask, old_flags)
                    } else if sole_card {
                        (
                            reveal_bit_for(actor) | (old_mask & REVEAL_PUBLIC),
                            old_flags & crate::state::FLAG_SHUFFLED_MIXED_POOL,
                        )
                    } else {
                        if (frame_copy.flags[5] & 0x7F) == 2 {
                            self.conceal_public_in_pile(reveal_pile(actor));
                        }
                        let np = if (old_mask
                            & (REVEAL_PUBLIC | crate::state::REVEAL_KNOWN_NOT_PRIZE))
                            != 0
                            && self.header.turn > 0
                        {
                            crate::state::REVEAL_KNOWN_NOT_PRIZE
                        } else {
                            0
                        };
                        (reveal_bit_for(actor) | np, old_flags)
                    };
                    self.push_pile_back(hand_pile(actor), card, Zone::Hand, mask);
                    self.cards[card.0 as usize].flags = keep_flags;
                    picked += 1;
                    self.top_frame_mut().expect("vm frame").flags[4] = picked;
                    if picked < max && self.piles[reveal_pile(actor)].len > 0 {
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                }
                self.finish_top_deck_pick(spec, actor, picked, rest_dest, reveal_public);
            }
            (PromptKind::VmChooseSlot, Instr::DiscardTools { max, .. }) => {
                let Action::ChooseSlot { slot } = action else {
                    self.continue_vm_loop_done(spec);
                    return;
                };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.attached_tool_defs(spec, slot as usize, &mut defs);
                if n > 1 {
                    self.top_frame_mut().expect("vm frame").flags[5] = slot;
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                    return;
                }
                let tool = self
                    .find_attached_tool_by_def(spec, slot as usize, defs[0])
                    .expect("chosen slot has a Tool");
                self.discard_attached(spec, slot as usize, tool);
                self.continue_vm_loop(spec, ins, actor, max);
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardTools { max, .. }) => {
                let Action::ChooseCardDef { def_id } = action else {
                    unreachable!()
                };
                let slot = frame_copy.flags[5] as usize;
                let tool = self
                    .find_attached_tool_by_def(spec, slot, def_id)
                    .expect("chosen Tool");
                self.discard_attached(spec, slot, tool);
                self.continue_vm_loop(spec, ins, actor, max);
            }
            (PromptKind::VmChooseSlot, Instr::DiscardOwnBoardEnergy { max, .. } | Instr::DiscardOwnBoardEnergyFiltered { max, .. }) => {
                let Action::ChooseSlot { slot } = action else {
                    self.continue_vm_loop_done(spec);
                    return;
                };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_host_matching_energy_defs(spec, slot as usize, board_energy_filter(ins), &mut defs);
                if n > 1 {
                    self.top_frame_mut().expect("vm frame").flags[5] = slot;
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                    return;
                }
                let card = self
                    .find_attached_energy_by_def(spec, slot as usize, defs[0])
                    .expect("eligible energy");
                self.discard_attached(spec, slot as usize, card);
                self.continue_vm_loop(spec, ins, actor, max);
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOwnBoardEnergy { max, .. } | Instr::DiscardOwnBoardEnergyFiltered { max, .. }) => {
                let Action::ChooseCardDef { def_id } = action else {
                    unreachable!()
                };
                let slot = frame_copy.flags[5] as usize;
                let card = self
                    .find_attached_energy_by_def(spec, slot, def_id)
                    .expect("chosen energy");
                self.discard_attached(spec, slot, card);
                self.continue_vm_loop(spec, ins, actor, max);
            }
            (PromptKind::VmChooseSlot, Instr::MoveOppDamageCounters { max_counters }) => {
                let Action::ChooseSlot { slot } = action else {
                    self.continue_vm_loop_done(spec);
                    return;
                };
                if frame_copy.stage == 1 {
                    self.top_frame_mut().expect("vm frame").flags[5] = slot;
                    self.prompt_vm(actor, PromptKind::VmChooseSlot, 2);
                    return;
                }
                let src = frame_copy.flags[5] as usize;
                let dst = slot as usize;
                self.reduce_slot_damage(spec, src, 10);
                if self.opp_counter_placed(spec, dst) {
                    self.add_slot_damage(spec, dst, 10);
                }
                self.continue_vm_loop(spec, ins, actor, max_counters);
            }
            (
                PromptKind::VmChooseSlot,
                Instr::SwitchOwnMatchingBenchToActive {
                    poison_new_active, ..
                },
            ) => {
                if let Action::ChooseSlot { slot } = action {
                    self.switch_in_play(spec, actor, slot as usize);
                    if poison_new_active {
                        self.apply_special_condition(spec, active_slot(actor), crate::state::COND_POISONED);
                    }
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (
                PromptKind::VmChooseSlot,
                Instr::HealSlotAndDiscardAttachedEnergy { return_to_hand, .. },
            ) => {
                let mut moved = 0u8;
                if let Action::ChooseSlot { slot } = action {
                    let slot = slot as usize;
                    self.reduce_slot_damage(spec, slot, u16::MAX);
                    loop {
                        let next = self
                            .attachments(slot)
                            .find(|c| self.cards[c.0 as usize].zone == Zone::AttachedEnergy as u8);
                        let Some(card) = next else { break };
                        if return_to_hand {
                            self.detach_card_from_slot(slot, card);
                            let owner = Seat::from_u8(self.cards[card.0 as usize].owner);
                            self.push_pile_back(
                                hand_pile(owner),
                                card,
                                Zone::Hand,
                                reveal_bit_for(owner) | REVEAL_PUBLIC,
                            );
                        } else {
                            self.discard_attached(spec, slot, card);
                        }
                        moved = moved.saturating_add(1);
                    }
                }
                self.top_frame_mut().expect("vm frame").flags[2] = moved;
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::ChooseBoardSlot { .. }) => {
                if let Action::ChooseSlot { slot } = action {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[1] = slot;
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCount, Instr::LockChosenOppAttackSlot) => {
                if let Action::ChooseCount { count } = action {
                    let opp = actor.opponent();
                    self.push_effect(Effect16 {
                        kind: crate::EffectKind::CantUseAttackSlot as u8,
                        subject_incarnation: self.board[active_slot(opp)].incarnation,
                        subject_seat: opp as u8,
                        source_card: frame_copy.source_card,
                        expiry_turn: self.header.turn.saturating_add(2),
                        expiry_phase: Phase::TurnStartDraw as u8,
                        param: u16::from(count),
                        ..Effect16::default()
                    });
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::BenchSnipeFiltered { .. } | Instr::AllocateOppDamage { .. } | Instr::TargetedHits(_)) => {
                if let Action::ChooseSlot { slot } = action {
                    let opp = if let Instr::TargetedHits(h) = ins { resolve_seat(actor,h.seat) } else { actor.opponent() };
                    let top = self.top_frame_mut().expect("vm frame");
                    top.add_target_pick(slot as usize - active_slot(opp));
                    let frame = *top;
                    let (total_picks, distinct_filter) = match ins {
                        Instr::TargetedHits(h) => (h.picks, h.distinct.then_some(h.filter)),
                        Instr::BenchSnipeFiltered { max_targets, filter, .. } => (max_targets, Some(filter)),
                        Instr::AllocateOppDamage { picks, .. } => (picks, None),
                        _ => unreachable!(),
                    };
                    if frame.flags[4] < total_picks && distinct_filter.is_none_or(|filter| {
                        seat_slot_range(opp).enumerate().any(|(idx, s)| frame.target_picks(idx) == 0
                            && self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec)))
                    }) {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                }
                self.resume_allocated_hits(spec);
            }
            (PromptKind::VmChooseSlot, Instr::BenchSnipeDamage { damage }) => {
                if let Action::ChooseSlot { slot } = action {
                    let target = slot as usize;
                    self.deal_attack_damage(spec, actor, target, damage, false);
                }
                self.advance_vm_pc();
                    if self.await_vm_damage() { return; }
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::DistributeBenchCounters { .. }) => {
                if let Action::ChooseSlot { slot } = action {
                    self.place_vm_counters(spec, slot as usize, 1);
                }
                let rem = {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = top.flags[4].saturating_sub(1);
                    top.flags[4]
                };
                if rem > 0 {
                    self.header.chooser = actor as u8;
                    self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                } else {
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                }
            }
            (PromptKind::VmChooseSlot, Instr::MoveDamageCounters { max_counters }) => {
                if frame_copy.stage == 1 {
                    if let Action::ChooseSlot { slot } = action {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = slot;
                        top.stage = 2;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                    }
                } else if frame_copy.stage == 2
                    && let Action::ChooseSlot { slot } = action
                {
                    let src = frame_copy.flags[4] as usize;
                    let src_counters = (self.board[src].damage / 10).min(u8::MAX as u16) as u8;
                    let max_move = max_counters.min(src_counters);
                    if max_move == 0 {
                        self.advance_vm_pc();
                        self.run_vm_loop(spec);
                    } else {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[5] = slot;
                        top.stage = 3;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseCount as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                    }
                }
            }
            (PromptKind::VmChooseCount, Instr::MoveDamageCounters { .. }) => {
                if let Action::ChooseCount { count } = action {
                    let src = frame_copy.flags[4] as usize;
                    let dst = frame_copy.flags[5] as usize;
                    let dmg = (count as u16).saturating_mul(10);
                    self.reduce_slot_damage(spec, src, dmg);
                    if !self.vm_effect_blocked(spec, dst)
                        && (is_active_slot(dst) || !self.stadium_blocks_bench_counters(spec))
                    {
                        self.add_slot_damage(spec, dst, dmg);
                    }
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::SwitchActive { seat } | Instr::SwitchActiveFiltered { seat, .. }) => {
                let replacement_is_self_chosen = matches!(
                    ins,
                    Instr::SwitchActiveFiltered { seat: s, chooser, .. } if chooser == s
                );
                if let Action::ChooseSlot { slot } = action
                    && (replacement_is_self_chosen || !self.vm_effect_blocked(spec, slot as usize))
                {
                    let target_seat = resolve_seat(actor, seat);
                    if matches!(ins, Instr::SwitchActiveFiltered { .. }) {
                        self.top_frame_mut().expect("vm frame").flags[2] = 1;
                    }
                    self.switch_in_play(spec, target_seat, slot as usize);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::EvolutionSkipBasicToStage2) => {
                if let Action::ChooseSlot { slot } = action {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = slot;
                    top.stage = 2;
                    self.header.chooser = actor as u8;
                    self.header.prompt_kind = PromptKind::VmChooseCardDef as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                }
            }
            (PromptKind::VmChooseCardDef, Instr::EvolutionSkipBasicToStage2) => {
                let target_slot = frame_copy.flags[4] as usize;
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(cid) =
                        self.find_first_in_pile_by_def(spec, hand_pile(actor), def_id)
                {
                    self.remove_from_pile(hand_pile(actor), cid);
                    self.evolve_slot(spec, target_slot, cid);
                    self.queue_hand_trigger(spec, target_slot, cid, TriggerKind::OnEvolveFromHand);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::DiscardOppEnergy { special_only }) => {
                if let Action::ChooseSlot { slot } = action {
                    let target = slot as usize;
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.distinct_attached_energy_defs_filtered(
                        spec,
                        target,
                        special_only,
                        &mut defs,
                    );
                    if n > 1 {
                        let top = self.top_frame_mut().expect("vm frame");
                        top.flags[4] = slot;
                        top.stage = 2;
                        self.header.chooser = actor as u8;
                        self.header.prompt_kind = PromptKind::VmChooseCardDef as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                    if n == 1
                        && let Some(e_cid) = self.find_attached_energy_by_def(spec, target, defs[0])
                    {
                        self.detach_card_from_slot(target, e_cid);
                        let owner = Seat::from_u8(self.cards[e_cid.0 as usize].owner);
                        self.push_pile_back(
                            discard_pile(owner),
                            e_cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                    }
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCardDef, Instr::DiscardOppEnergy { .. }) => {
                let target = frame_copy.flags[4] as usize;
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(e_cid) = self.find_attached_energy_by_def(spec, target, def_id)
                {
                    self.detach_card_from_slot(target, e_cid);
                    let owner = Seat::from_u8(self.cards[e_cid.0 as usize].owner);
                    self.push_pile_back(
                        discard_pile(owner),
                        e_cid,
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCardDef, Instr::TopDeckSplit { .. }) => {
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(cid) =
                        self.find_first_in_pile_by_def(spec, reveal_pile(actor), def_id)
                {
                    self.remove_from_pile(reveal_pile(actor), cid);
                    self.push_pile_back(hand_pile(actor), cid, Zone::Hand, reveal_bit_for(actor));
                }
                while let Some(rem) = self.pop_pile_front(reveal_pile(actor)) {
                    self.push_pile_back(deck_pile(actor), rem, Zone::Deck, reveal_bit_for(actor));
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::PickFromZone {
                    zone_owner,
                    src,
                    distinct_elements,
                    dest,
                    reveal_public,
                    ..
                },
            ) => {
                self.handle_pick_from_zone_card_choice(
                    spec,
                    actor,
                    zone_owner,
                    src,
                    distinct_elements,
                    dest,
                    reveal_public,
                    action,
                );
            }
            (
                PromptKind::VmChooseSlot,
                Instr::PickFromZone {
                    zone_owner,
                    src,
                    dest:
                        dest @ (PickDest::SplitHandAndAttach
                        | PickDest::AttachToChosenActorSlots
                        | PickDest::AttachToMatchingActorSlots(_)),
                    ..
                },
            ) => {
                if let Action::ChooseSlot { slot } = action {
                    let card = self
                        .pop_pile_front(reveal_pile(actor))
                        .expect("held attachment");
                    self.attach_energy_from_zone(spec, slot as usize, card, src);
                    self.top_frame_mut().expect("vm frame").regs[2] = u16::from(slot) + 1;
                }
                let (picked, eff_max) = {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = top.flags[4].saturating_add(1);
                    (top.flags[4], top.flags[6])
                };
                self.finish_or_continue_pick(spec, actor, zone_owner, src, dest, picked, eff_max);
            }
            (PromptKind::VmChooseSlot, Instr::CopyBenchAttack { .. }) => {
                if let Action::ChooseSlot { slot } = action {
                    let host_slot = self.resolve_host_slot(&frame_copy);
                    let attack_idx = (frame_copy.flags[7] & 0x7F).checked_sub(1);
                    let mask = self.copyable_attack_mask(
                        spec,
                        actor,
                        host_slot,
                        slot as usize,
                        attack_idx,
                    );
                    if mask.count_ones() > 1 {
                        self.top_frame_mut().expect("vm frame").flags[4] = slot;
                        self.prompt_vm(actor, PromptKind::VmChooseCount, 2);
                        return;
                    }
                    let idx = if mask & 1 != 0 { 0 } else { 1 };
                    self.execute_copied_attack(spec, actor, slot as usize, idx);
                    return;
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseCount, Instr::CopyLastDiscardedAttack {..}) => {
                let Action::ChooseCount {count} = action else {unreachable!()};
                self.execute_copied_definition(spec,actor,CardDefId(frame_copy.regs[0]),usize::from(count));
            }
            (PromptKind::VmChooseCount, Instr::CopyBenchAttack { .. } | Instr::CopyOppAttack {..} | Instr::CopyOppActiveAttackIfTera) => {
                if let Action::ChooseCount { count } = action {
                    self.execute_copied_attack(
                        spec,
                        actor,
                        frame_copy.flags[4] as usize,
                        count as usize,
                    );
                    return;
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (PromptKind::VmChooseSlot, Instr::MoveOwnEnergyToHost { .. }) => {
                let Action::ChooseSlot { slot } = action else {
                    self.advance_vm_pc();
                    self.run_vm_loop(spec);
                    return;
                };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, slot as usize, &mut defs);
                if n > 1 {
                    self.top_frame_mut().expect("vm frame").flags[4] = slot;
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                    return;
                }
                if n == 1
                    && let Some(host) = self.resolve_host_slot(&frame_copy)
                {
                    let card = self
                        .find_attached_energy_by_def(spec, slot as usize, defs[0])
                        .expect("energy on source");
                    self.detach_card_from_slot(slot as usize, card);
                    self.attach_energy_from_zone(spec, host, card, PickZone::Discard);
                }
                self.continue_move_own_energy_to_host(spec, actor, &frame_copy);
            }
            (PromptKind::VmChooseCardDef, Instr::MoveOwnEnergyToHost { .. }) => {
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(host) = self.resolve_host_slot(&frame_copy)
                {
                    let src = frame_copy.flags[4] as usize;
                    let card = self
                        .find_attached_energy_by_def(spec, src, def_id)
                        .expect("chosen energy on source");
                    self.detach_card_from_slot(src, card);
                    self.attach_energy_from_zone(spec, host, card, PickZone::Discard);
                }
                self.continue_move_own_energy_to_host(spec, actor, &frame_copy);
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::MoveHostEnergy {
                    max,
                    filter,
                    to_hand,
                    to_deck,
                    ..
                },
            ) => {
                let mut moved = frame_copy.flags[4];
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(host) = self.resolve_host_slot(&frame_copy)
                    && let Some(card) =
                        self.find_host_matching_energy_by_def(spec, host, filter, def_id)
                {
                    let card_owner = Seat::from_u8(self.cards[card.0 as usize].owner);
                    self.move_host_energy_card(spec, host, card, to_hand, to_deck);
                    moved = moved.saturating_add(1);
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = moved;
                    top.regs[1] |= 1u16 << (card_owner as u8);
                    if moved < max
                        && self.count_host_matching_energy_cards(spec, host, filter) > 0
                    {
                        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
                        return;
                    }
                }
                let owner_mask = self.top_frame().expect("vm frame").regs[1];
                self.top_frame_mut().expect("vm frame").flags[2] = moved;
                if to_deck && self.queue_next_moved_energy_shuffle(owner_mask) {
                    return;
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            (
                PromptKind::VmChooseSlot,
                Instr::AttachToDistinctTargets { src, .. },
            ) => {
                if let Action::ChooseSlot { slot } = action {
                    self.top_frame_mut().expect("vm frame").flags[5] = slot;
                    if src == PickZone::Deck {
                        self.mark_deck_multiset_known(actor);
                    }
                    self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
                    return;
                }
                self.finish_distinct_attach(spec, actor, src);
            }
            (
                PromptKind::VmChooseCardDef,
                Instr::AttachToDistinctTargets {
                    src,
                    card_filter,
                    board_filter,
                    min_targets,
                    max_targets,
                    counters_on_attached,
                    poison_if_active,
                    heal_amount,
                    ..
                },
            ) => {
                let target_slot = frame_copy.flags[5] as usize;
                let base = active_slot(actor);
                let bit = 1u16 << (target_slot - base);
                self.top_frame_mut().expect("vm frame").regs[0] |= bit;
                if let Action::ChooseCardDef { def_id } = action {
                    let pile = pick_zone_pile(actor, src);
                    let card = if src == PickZone::Deck {
                        self.deck_search_copy(spec, actor, def_id)
                    } else {
                        self.find_first_in_pile_by_def(spec, pile, def_id)
                            .expect("chosen attach energy")
                    };
                    self.remove_from_pile(pile, card);
                    if src == PickZone::Deck {
                        self.on_public_deck_pop(spec, actor, card);
                        self.conceal_opp_deck_positions_preserving_non_prize(actor);
                        self.cards[card.0 as usize].flags = 0;
                        self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
                    } else if src == PickZone::Hand {
                        self.on_public_hand_pop(spec, actor, card);
                    }
                    self.attach_energy_from_zone(spec, target_slot, card, src);
                    if counters_on_attached > 0 {
                        self.add_slot_damage(
                            spec,
                            target_slot,
                            u16::from(counters_on_attached) * 10,
                        );
                    }
                    if poison_if_active && is_active_slot(target_slot) {
                        self.apply_special_condition(spec, target_slot, crate::COND_POISONED);
                    }
                    if heal_amount > 0 {
                        self.reduce_slot_damage(spec, target_slot, heal_amount);
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = top.flags[4].saturating_add(1);
                }
                let used_mask = self.top_frame().expect("vm frame").regs[0];
                let attached = self.top_frame().expect("vm frame").flags[4];
                let pile = pick_zone_pile(actor, src);
                let src_ok = if src == PickZone::Deck
                    || (src == PickZone::Hand && (min_targets == 0 || attached >= min_targets))
                {
                    self.piles[pile].len > 0
                } else {
                    self.pile_has_matching(spec, pile, card_filter, self.vm_source_species(spec))
                };
                let has_next_slot = used_mask.count_ones() < u32::from(max_targets)
                    && src_ok
                    && seat_slot_range(actor).any(|s| {
                        (used_mask & (1u16 << (s - base))) == 0
                            && self.slot_matches_board_filter_from(
                                spec,
                                s,
                                board_filter,
                                self.vm_source_species(spec),
                            )
                    });
                if has_next_slot {
                    self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                    return;
                }
                self.finish_distinct_attach(spec, actor, src);
            }
            (
                PromptKind::VmChooseSlot,
                Instr::MultiplyOppCounters {
                    max_targets,
                    multiplier,
                    ..
                },
            ) => {
                if let Action::ChooseSlot { slot } = action {
                    let s = slot as usize;
                    let opp = actor.opponent();
                    let base = active_slot(opp);
                    let cur_counters = self.board[s].damage / 10;
                    let add_damage = cur_counters
                        .saturating_mul(u16::from(multiplier.saturating_sub(1)))
                        .saturating_mul(10);
                    if add_damage > 0
                        && self.board[s].is_occupied()
                        && !self.vm_effect_blocked(spec, s)
                        && (is_active_slot(s) || !self.stadium_blocks_bench_counters(spec))
                    {
                        self.add_slot_damage(spec, s, add_damage);
                    }
                    let top = self.top_frame_mut().expect("vm frame");
                    top.regs[0] |= 1u16 << (s - base);
                    top.flags[4] = top.flags[4].saturating_add(1);
                    let chosen = top.flags[4];
                    let used_mask = top.regs[0];
                    if chosen < max_targets
                        && seat_slot_range(opp).any(|o| {
                            (used_mask & (1u16 << (o - base))) == 0 && self.board[o].is_occupied()
                        })
                    {
                        self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                        return;
                    }
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            _ => unreachable!("unexpected VM prompt/instr combination"),
        }
    }

    pub(crate) fn apply_vm_chance(&mut self, spec: &MatchSpec, kind: ChanceKind, outcome_idx: u16) {
        let frame_copy = *self.top_frame().expect("vm chance frame must exist");
        debug_assert_eq!(ResumeTag::from_u8(frame_copy.resume_tag), ResumeTag::VmExec);
        let pid = ProgramId(frame_copy.program_id);
        let ins = spec.program(pid).instrs[frame_copy.pc as usize];

        match kind {
            ChanceKind::VmCoinFlip => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                match ins {
                    Instr::FlipCoinsUntilTails if outcome_idx != 0 => {
                        let frame = self.top_frame_mut().expect("vm frame");
                        frame.flags[2] = frame.flags[2].saturating_add(1);
                        self.header.chance_kind = ChanceKind::VmCoinFlip as u8;
                        self.header.chance_outcomes = 2;
                        return;
                    }
                    Instr::FlipCoinJump { on_tails_pc } if outcome_idx == 0 => self.set_vm_pc(on_tails_pc),
                    Instr::FlipCoinJump { .. } | Instr::FlipCoinsUntilTails => self.advance_vm_pc(),
                    _ => unreachable!("invalid coin operation"),
                }
                self.run_vm_loop(spec);
            }
            ChanceKind::ShuffleDeck => {
                let target = Seat::from_u8(frame_copy.flags[4]);
                self.shuffle_pile(deck_pile(target), Zone::Deck, RngDomain::DeckShuffle);
                if let Instr::SearchAttachToChosenBoard { active_condition, .. } = ins
                    && frame_copy.regs[5] != 0 && active_condition != 0 {
                    self.apply_special_condition(spec, active_slot(target), active_condition);
                }
                if matches!(
                    ins,
                    Instr::MoveHostEnergy { to_deck: true, .. }
                        | Instr::DiscardHostEnergyByUnits { to_deck: true, .. }
                        | Instr::BounceSlots { to_deck: true, .. }
                )
                    && self.queue_next_moved_energy_shuffle(frame_copy.regs[1])
                {
                    return;
                }
                if let Instr::PickFromZone {
                    dest: PickDest::ActorTopDeckOrdered,
                    ..
                } = ins
                {
                    self.place_held_on_top_of_deck(Seat::from_u8(frame_copy.actor_seat));
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            ChanceKind::ShufflePrizesToBottom => {
                self.replace_prizes_from_deck(Seat::from_u8(frame_copy.flags[4]));
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            ChanceKind::ShuffleHandToBottom => {
                let target = Seat::from_u8(frame_copy.flags[4]);
                let buf = shuffle_buf_pile(target);
                let buf_len = self.piles[buf].len;
                let opp_known = REVEAL_PUBLIC | reveal_bit_for(target.opponent());
                let mut opp_known_card = [false; MAX_CARDS];
                let mut opp_known_count = 0u8;
                let mut scan = self.piles[buf].head;
                while scan != NONE_U8 {
                    if (self.cards[scan as usize].reveal_mask & opp_known) != 0 {
                        opp_known_card[scan as usize] = true;
                        opp_known_count = opp_known_count.saturating_add(1);
                    }
                    scan = self.cards[scan as usize].next;
                }
                if buf_len > 1 {
                    self.shuffle_pile(buf, Zone::TempReveal, RngDomain::DeckShuffle);
                }
                let gid = if buf_len > 1 {
                    self.next_deck_bottom_group_id(target)
                } else {
                    0
                };
                let all_known_to_opp = buf_len > 0 && opp_known_count == buf_len;
                while let Some(cid) = self.pop_pile_front(buf) {
                    let cur_mask = self.cards[cid.0 as usize].reveal_mask;
                    let cur_flags = self.cards[cid.0 as usize].flags;
                    let is_mixed = (cur_mask & crate::state::REVEAL_MIXED_GROUP) != 0;
                    let shuf_bit = cur_flags & crate::state::FLAG_SHUFFLED_MIXED_POOL;
                    let is_opp_known = opp_known_card[cid.0 as usize];
                    let mut out_mask = crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE;
                    let out_flags = if is_mixed {
                        if buf_len == 1 {
                            out_mask |= reveal_bit_for(target);
                            if is_opp_known || (cur_mask & REVEAL_PUBLIC) != 0 {
                                out_mask |= REVEAL_PUBLIC;
                            }
                            cur_flags
                        } else {
                            gid | (cur_flags
                                & (crate::state::BOTTOM_GROUP_PUBLIC
                                    | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                                    | crate::state::FLAG_SHUFFLED_MIXED_POOL))
                        }
                    } else if buf_len == 1 {
                        out_mask |= reveal_bit_for(target);
                        if is_opp_known || (cur_mask & REVEAL_PUBLIC) != 0 {
                            out_mask |= REVEAL_PUBLIC;
                        }
                        shuf_bit
                    } else if all_known_to_opp {
                        gid | crate::state::BOTTOM_GROUP_PUBLIC | shuf_bit
                    } else if is_opp_known {
                        gid | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC | shuf_bit
                    } else {
                        gid | shuf_bit
                    };
                    self.cards[cid.0 as usize].flags = out_flags;
                    self.push_pile_back(deck_pile(target), cid, Zone::Deck, out_mask);
                }
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            ChanceKind::VmRandomHandDiscard => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let Instr::DiscardRandomHand { seat, .. } = ins else {
                    unreachable!("expected DiscardRandomHand")
                };
                let actor = Seat::from_u8(frame_copy.actor_seat);
                let target = resolve_seat(actor, seat);
                let pile = hand_pile(target);
                let mut cur = self.piles[pile].head;
                for _ in 0..outcome_idx {
                    if cur == NONE_U8 {
                        break;
                    }
                    cur = self.cards[cur as usize].next;
                }
                if cur != NONE_U8 {
                    let cid = CardId(cur);
                    self.remove_from_pile(pile, cid);
                    self.on_public_hand_pop(spec, target, cid);
                    self.push_pile_back(
                        discard_pile(target),
                        cid,
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[5] = top.flags[5].saturating_add(1);
                }
                let rem = frame_copy.flags[4].saturating_sub(1);
                let new_hand_len = self.piles[pile].len;
                let top = self.top_frame_mut().expect("vm frame");
                top.flags[4] = rem;
                if rem > 0 && new_hand_len > 0 {
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::VmRandomHandDiscard as u8;
                    self.header.chance_outcomes = u16::from(new_hand_len);
                    return;
                }
                let discarded = top.flags[5];
                top.flags[2] = discarded;
                self.advance_vm_pc();
                self.run_vm_loop(spec);
            }
            _ => unreachable!("unexpected VM chance kind"),
        }
    }

    pub(crate) fn conceal_public_in_pile(&mut self, pile_idx: usize) {
        let mut cur = self.piles[pile_idx].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            let opp_bit = reveal_bit_for(Seat::from_u8(row.owner).opponent());
            let pub_bits = REVEAL_PUBLIC | opp_bit;
            if (row.reveal_mask & pub_bits) != 0 {
                row.reveal_mask &= !pub_bits;
                if self.header.turn > 0 {
                    row.reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            cur = row.next;
        }
    }

    fn finish_top_deck_pick(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        picked: u8,
        rest_dest: TopDeckRest,
        reveal_public: bool,
    ) {
        let raw_flags5 = self.top_frame().expect("vm frame").flags[5];
        let from_group = (raw_flags5 & 0x80) != 0;
        let split_mode = raw_flags5 & 0x7F;
        self.top_frame_mut().expect("vm frame").flags[2] = picked;
        let remaining = self.piles[reveal_pile(actor)].len;
        let mut disc_defs = [CardDefId(0); MAX_CARDS];
        let mut n_disc = 0usize;
        let mut reveal_pub_defs = [CardDefId(0); MAX_CARDS];
        let mut n_reveal_pub = 0usize;
        if split_mode == 2 && rest_dest == TopDeckRest::Discard && remaining > 0 {
            let mut cur = self.piles[reveal_pile(actor)].head;
            while cur != NONE_U8 {
                let d = spec.def_id_of(CardId(cur));
                disc_defs[n_disc] = d;
                n_disc += 1;
                if self.cards[cur as usize].flags == crate::state::SPLIT_PARTIAL_PUBLIC
                    || self.cards[cur as usize].flags == crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                {
                    reveal_pub_defs[n_reveal_pub] = d;
                    n_reveal_pub += 1;
                }
                cur = self.cards[cur as usize].next;
            }
        }
        let promote_all = (split_mode == 1
            && (remaining == 0 || rest_dest == TopDeckRest::Discard))
            || (split_mode == 2 && remaining == 0);
        if split_mode != 0 {
            let mut hand_pub_defs = [CardDefId(0); MAX_CARDS];
            let mut n_hand_pub = 0usize;
            let mut promoted_defs = [CardDefId(0); MAX_CARDS];
            let mut n_promoted = 0usize;
            if split_mode == 2 && rest_dest == TopDeckRest::Discard && remaining > 0 {
                let mut cur = self.piles[hand_pile(actor)].head;
                while cur != NONE_U8 {
                    let f = self.cards[cur as usize].flags;
                    if f == crate::state::SPLIT_PARTIAL_PUBLIC
                        || f == crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                    {
                        hand_pub_defs[n_hand_pub] = spec.def_id_of(CardId(cur));
                        n_hand_pub += 1;
                    }
                    cur = self.cards[cur as usize].next;
                }
            }
            let mut cur = self.piles[hand_pile(actor)].head;
            while cur != NONE_U8 {
                let card_def = spec.def_id_of(CardId(cur));
                let row = &mut self.cards[cur as usize];
                let is_hand_pub = if split_mode == 1 {
                    row.flags == (1u8 | crate::state::BOTTOM_GROUP_PUBLIC)
                } else {
                    row.flags == crate::state::SPLIT_PARTIAL_PUBLIC
                        || row.flags == crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                };
                if is_hand_pub {
                    row.flags = 0;
                    let deduced_pigeonhole = if split_mode == 2
                        && rest_dest == TopDeckRest::Discard
                        && remaining > 0
                    {
                        let total_pub = hand_pub_defs[..n_hand_pub]
                            .iter()
                            .filter(|&&d| d == card_def)
                            .count()
                            + reveal_pub_defs[..n_reveal_pub]
                                .iter()
                                .filter(|&&d| d == card_def)
                                .count();
                        let total_disc =
                            disc_defs[..n_disc].iter().filter(|&&d| d == card_def).count();
                        let already = promoted_defs[..n_promoted]
                            .iter()
                            .filter(|&&d| d == card_def)
                            .count();
                        already < total_pub.saturating_sub(total_disc)
                    } else {
                        false
                    };
                    if promote_all || deduced_pigeonhole {
                        row.reveal_mask |= REVEAL_PUBLIC;
                        promoted_defs[n_promoted] = card_def;
                        n_promoted += 1;
                    } else if self.header.turn > 0 {
                        row.reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
                    }
                } else if split_mode == 2
                    && (row.flags == crate::state::SPLIT_PARTIAL_HIDDEN
                        || row.flags == crate::state::SPLIT_PARTIAL_HIDDEN_GROUP)
                {
                    row.flags = 0;
                }
                cur = row.next;
            }
        }
        let conceal_rest = !reveal_public && picked > 0 && remaining > 0;
        let mut n_group_rest = 0usize;
        let mut n_pub_group_rest = 0usize;
        if !conceal_rest && from_group && rest_dest == TopDeckRest::Bottom {
            let mut cur = self.piles[reveal_pile(actor)].head;
            while cur != NONE_U8 {
                let f = self.cards[cur as usize].flags;
                if f == (1u8 | crate::state::BOTTOM_GROUP_PUBLIC)
                    || f == crate::state::SPLIT_PARTIAL_PUBLIC_GROUP
                {
                    n_group_rest += 1;
                    n_pub_group_rest += 1;
                } else if f == crate::state::SPLIT_PARTIAL_HIDDEN_GROUP {
                    n_group_rest += 1;
                }
                cur = self.cards[cur as usize].next;
            }
        }
        let restore_unordered_group = !conceal_rest
            && (picked == 0 || reveal_public)
            && from_group
            && rest_dest == TopDeckRest::Bottom
            && n_group_rest > 1;
        let all_group_pub = n_group_rest > 0 && n_pub_group_rest == n_group_rest;
        let restored_gid = if restore_unordered_group {
            self.next_deck_bottom_group_id(actor)
        } else {
            0
        };
        let mut moved_to_buf = 0u8;
        while let Some(card) = self.pop_pile_front(reveal_pile(actor)) {
            let old_flags = self.cards[card.0 as usize].flags;
            let old_mask = self.cards[card.0 as usize].reveal_mask;
            let is_mixed_rest = (old_mask & crate::state::REVEAL_MIXED_GROUP) != 0;
            if is_mixed_rest {
                match rest_dest {
                    TopDeckRest::Discard => {
                        self.on_public_hand_pop(spec, actor, card);
                        self.push_pile_back(
                            discard_pile(actor),
                            card,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                    }
                    TopDeckRest::ShuffleToBottom => {
                        self.push_pile_back(
                            shuffle_buf_pile(actor),
                            card,
                            Zone::TempReveal,
                            old_mask,
                        );
                        self.cards[card.0 as usize].flags = old_flags;
                        moved_to_buf = moved_to_buf.saturating_add(1);
                    }
                    TopDeckRest::Bottom | TopDeckRest::ShuffleIntoDeck => {
                        self.push_pile_back(deck_pile(actor), card, Zone::Deck, old_mask);
                        self.cards[card.0 as usize].flags = old_flags;
                    }
                }
                continue;
            }
            self.cards[card.0 as usize].flags = 0;
            let is_pub_group_member = old_flags == (1u8 | crate::state::BOTTOM_GROUP_PUBLIC)
                || old_flags == crate::state::SPLIT_PARTIAL_PUBLIC_GROUP;
            let is_hid_group_member = old_flags == crate::state::SPLIT_PARTIAL_HIDDEN_GROUP;
            let is_group_member = is_pub_group_member || is_hid_group_member;
            let was_pub_rest = (old_mask & REVEAL_PUBLIC) != 0
                || old_flags == crate::state::SPLIT_PARTIAL_PUBLIC
                || is_pub_group_member;
            match rest_dest {
                TopDeckRest::Discard => {
                    self.push_pile_back(
                        discard_pile(actor),
                        card,
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                }
                TopDeckRest::ShuffleToBottom => {
                    let cur_pub = if !conceal_rest && was_pub_rest {
                        REVEAL_PUBLIC
                    } else {
                        0
                    };
                    self.push_pile_back(
                        shuffle_buf_pile(actor),
                        card,
                        Zone::TempReveal,
                        crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE | cur_pub,
                    );
                    moved_to_buf = moved_to_buf.saturating_add(1);
                }
                TopDeckRest::Bottom | TopDeckRest::ShuffleIntoDeck => {
                    if restore_unordered_group && is_group_member {
                        let group_flag = if is_pub_group_member {
                            if all_group_pub {
                                crate::state::BOTTOM_GROUP_PUBLIC
                            } else {
                                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                            }
                        } else {
                            0
                        };
                        self.cards[card.0 as usize].flags = restored_gid | group_flag;
                        self.push_pile_back(
                            deck_pile(actor),
                            card,
                            Zone::Deck,
                            reveal_bit_for(actor) | crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE,
                        );
                    } else {
                        let cur_pub = if !conceal_rest && was_pub_rest {
                            REVEAL_PUBLIC
                        } else {
                            0
                        };
                        self.push_pile_back(
                            deck_pile(actor),
                            card,
                            Zone::Deck,
                            reveal_bit_for(actor) | cur_pub,
                        );
                    }
                }
            }
        }
        if rest_dest == TopDeckRest::ShuffleIntoDeck && remaining > 0 {
            self.queue_vm_deck_shuffle(actor);
        } else if rest_dest == TopDeckRest::ShuffleToBottom && moved_to_buf == 1 {
            // Single card on bottom: no shuffle ambiguity; actor retains exact bottom-card knowledge.
            let card = self
                .pop_pile_front(shuffle_buf_pile(actor))
                .expect("single held card");
            let old_mask = self.cards[card.0 as usize].reveal_mask;
            let old_flags = self.cards[card.0 as usize].flags;
            if (old_mask & crate::state::REVEAL_MIXED_GROUP) != 0 {
                self.push_pile_back(deck_pile(actor), card, Zone::Deck, old_mask);
                self.cards[card.0 as usize].flags = old_flags;
            } else {
                let cur_pub = old_mask & REVEAL_PUBLIC;
                self.cards[card.0 as usize].flags =
                    old_flags & crate::state::FLAG_SHUFFLED_MIXED_POOL;
                self.push_pile_back(
                    deck_pile(actor),
                    card,
                    Zone::Deck,
                    reveal_bit_for(actor) | crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE | cur_pub,
                );
            }
            self.advance_vm_pc();
            self.run_vm_loop(spec);
        } else if rest_dest == TopDeckRest::ShuffleToBottom && moved_to_buf > 1 {
            let top = self.top_frame_mut().expect("vm frame");
            top.flags[4] = actor as u8;
            top.stage = 1;
            self.header.phase = Phase::AwaitChance as u8;
            self.header.prompt_kind = PromptKind::None as u8;
            self.header.chance_kind = ChanceKind::ShuffleHandToBottom as u8;
            self.header.chance_outcomes = 1;
        } else {
            self.advance_vm_pc();
            self.run_vm_loop(spec);
        }
    }

    fn copyable_attack_mask(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        host_slot: Option<usize>,
        slot: usize,
        attack_idx: Option<u8>,
    ) -> u8 {
        if !self.board[slot].is_occupied() {
            return 0;
        }
        self.printed_attack_mask(
            spec,
            actor,
            host_slot,
            spec.def_of(CardId(self.board[slot].root_card)),
            attack_idx,
        )
    }

    fn printed_attack_mask(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        host_slot: Option<usize>,
        def: &CardDef,
        attack_idx: Option<u8>,
    ) -> u8 {
        let mut mask = 0u8;
        for (idx, atk) in def.attacks.into_iter().enumerate() {
            let Some(atk) = atk else { continue };
            let ok = match atk.program {
                Some(pid) => {
                    !spec.program(pid).instrs.iter().any(|i| {
                        matches!(
                            i,
                            Instr::CopyLastDiscardedAttack { .. }
                                | Instr::CopyBenchAttack { .. }
                                | Instr::CopyOppAttack { .. }
                                | Instr::CopyOppActiveAttackIfTera
                        )
                    }) && self.eval_attack_program_preconditions(
                        spec, actor, host_slot, None, pid, attack_idx,
                    )
                }
                None => true,
            };
            if ok {
                mask |= 1 << idx;
            }
        }
        mask
    }

    fn execute_copied_attack(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        src_slot: usize,
        idx: usize,
    ) {
        self.execute_copied_definition(
            spec,
            actor,
            spec.def_id_of(CardId(self.board[src_slot].root_card)),
            idx,
        );
    }

    fn execute_copied_definition(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        def: CardDefId,
        idx: usize,
    ) {
        self.record_attack(spec, actor, def, idx as u8);
        let atk = spec.def(def).attacks[idx].expect("copied attack");
        let caller = *self.top_frame().expect("caller vm frame");
        self.advance_vm_pc();
        if let Some(pid) = atk.program {
            let context = VmContext::from_u8(caller.flags[3]);
            self.push_vm_program(
                spec,
                pid,
                actor,
                caller.flags[0],
                caller.flags[1],
                caller.actor_incarnation,
                caller.source_card,
                context,
            );
            self.top_frame_mut().expect("copied attack frame").flags[7] = caller.flags[7] | 0x80;
            self.run_vm_loop(spec);
        } else {
            let host = self
                .resolve_host_slot(&caller)
                .unwrap_or_else(|| active_slot(actor));
            self.execute_legacy_attack_effect(spec, actor, host, atk);
        }
    }

    fn can_supply_host(&self, spec: &MatchSpec, source: usize, dest: usize) -> bool {
        source != dest && self.slot_has_attached_energy(spec, source, false)
    }

    fn continue_move_own_energy_to_host(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        frame_copy: &Frame32,
    ) {
        let host = self.resolve_host_slot(frame_copy);
        let has_more = host.is_some_and(|dst| seat_slot_range(actor).any(|s| self.can_supply_host(spec, s, dst)));
        if has_more {
            self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
            return;
        }
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    fn host_energy_matches_filter(
        &self,
        spec: &MatchSpec,
        host: usize,
        card: CardId,
        filter: CardFilter,
    ) -> bool {
        if self.cards[card.0 as usize].zone != Zone::AttachedEnergy as u8 {
            return false;
        }
        if let CardFilter::EnergyProviding(elem) = filter {
            self.energy_provides_element(spec, host, card, elem)
        } else {
            spec.def_of(card)
                .matches_in(spec, filter, self.vm_source_species(spec))
        }
    }

    fn count_host_matching_energy_cards(
        &self,
        spec: &MatchSpec,
        host: usize,
        filter: CardFilter,
    ) -> u8 {
        self.attachments(host)
            .filter(|&c| self.host_energy_matches_filter(spec, host, c, filter))
            .count() as u8
    }

    fn distinct_host_matching_energy_defs(
        &self,
        spec: &MatchSpec,
        host: usize,
        filter: CardFilter,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        let mut n = 0usize;
        for card in self.attachments(host) {
            if !self.host_energy_matches_filter(spec, host, card, filter) {
                continue;
            }
            let def_id = spec.def_id_of(card);
            if !out[..n].contains(&def_id) {
                out[n] = def_id;
                n += 1;
            }
        }
        out[..n].sort_unstable();
        n
    }

    fn find_host_matching_energy_by_def(
        &self,
        spec: &MatchSpec,
        host: usize,
        filter: CardFilter,
        def_id: CardDefId,
    ) -> Option<CardId> {
        self.attachments(host).find(|&c| {
            spec.def_id_of(c) == def_id && self.host_energy_matches_filter(spec, host, c, filter)
        })
    }

    fn move_host_energy_card(&mut self, spec: &MatchSpec, host: usize, card: CardId, to_hand: bool, to_deck: bool) {
        if !to_hand && !to_deck {
            self.discard_attached(spec, host, card);
            return;
        }
        self.detach_card_from_slot(host, card);
        let owner = Seat::from_u8(self.cards[card.0 as usize].owner);
        if to_hand {
            self.push_pile_back(
                hand_pile(owner),
                card,
                Zone::Hand,
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
            );
        } else {
            self.push_pile_back(deck_pile(owner), card, Zone::Deck, 0);
        }
    }

    fn queue_next_moved_energy_shuffle(&mut self, owner_mask: u16) -> bool {
        if (owner_mask & 1) != 0 {
            self.top_frame_mut().expect("vm frame").regs[1] = owner_mask & !1;
            self.queue_vm_deck_shuffle(Seat::P0);
            true
        } else if (owner_mask & 2) != 0 {
            self.top_frame_mut().expect("vm frame").regs[1] = owner_mask & !2;
            self.queue_vm_deck_shuffle(Seat::P1);
            true
        } else {
            false
        }
    }

    fn move_all_host_matching_energy(
        &mut self,
        spec: &MatchSpec,
        host: usize,
        filter: CardFilter,
        to_hand: bool,
        to_deck: bool,
    ) -> (u8, u16) {
        let mut list = [CardId(0); MAX_CARDS];
        let mut n = 0usize;
        for card in self.attachments(host) {
            if self.host_energy_matches_filter(spec, host, card, filter) {
                list[n] = card;
                n += 1;
            }
        }
        let mut owner_mask = 0u16;
        for &card in &list[..n] {
            owner_mask |= 1u16 << self.cards[card.0 as usize].owner;
            self.move_host_energy_card(spec, host, card, to_hand, to_deck);
        }
        (n as u8, owner_mask)
    }

    fn pile_has_matching(
        &self,
        spec: &MatchSpec,
        pile: usize,
        filter: CardFilter,
        source_species: Option<u16>,
    ) -> bool {
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            if spec
                .def_of(CardId(cur))
                .matches_in(spec, filter, source_species)
            {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }

    /// A public search reveals the definition, never the copy's position within
    /// the deck. Consume a known copy first so a hidden duplicate in prizes
    /// cannot change the opponent's remaining non-prize constraints.
    pub(crate) fn deck_search_copy(&self, spec: &MatchSpec, actor: Seat, def_id: CardDefId) -> CardId {
        self.selection_copy(spec, actor, PickZone::Deck, def_id)
    }

    fn selection_copy(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        src: PickZone,
        def_id: CardDefId,
    ) -> CardId {
        let group = self.group_selection();
        let known = if src == PickZone::Deck {
            crate::state::REVEAL_KNOWN_NOT_PRIZE
        } else {
            REVEAL_PUBLIC | reveal_bit_for(actor.opponent())
        };
        let mut cur = self.piles[pick_zone_pile(actor, src)].head;
        let mut selected = None;
        while cur != NONE_U8 {
            let row = self.cards[cur as usize];
            let card = CardId(cur);
            if spec.def_id_of(card) == def_id && !group.is_some_and(|g| g.is_pending(card)) {
                selected.get_or_insert(card);
                if row.reveal_mask & known != 0 {
                    selected = Some(card);
                    break;
                }
            }
            cur = row.next;
        }
        selected.expect("legal search result")
    }

    fn take_public_search_result(&mut self, spec: &MatchSpec, actor: Seat, def_id: CardDefId) -> CardId {
        let card = self.deck_search_copy(spec, actor, def_id);
        self.on_public_deck_pop(spec, actor, card);
        self.remove_from_pile(deck_pile(actor), card);
        self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
        card
    }

    fn begin_next_host_search(&mut self, actor: Seat) {
        let f = self.top_frame_mut().expect("selection frame");
        f.flags[6] += 1;
        f.flags[1] = seat_slot_range(actor).find(|&s| f.target_picks(s - active_slot(actor)) == f.flags[6])
            .expect("a committed host remains") as u8;
        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
    }

    fn finish_distinct_attach(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone) {
        let attached = self.top_frame().expect("vm frame").flags[4];
        self.top_frame_mut().expect("vm frame").flags[2] = attached;
        if src == PickZone::Deck && self.piles[deck_pile(actor)].len > 0 {
            self.queue_vm_deck_shuffle(actor);
            return;
        }
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    pub(crate) fn public_look_owner(&self, spec: &MatchSpec) -> Option<Seat> {
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let f = self.top_frame()?;
        if f.resume_tag != ResumeTag::VmExec as u8 {
            return None;
        }
        match spec.program(ProgramId(f.program_id)).instrs[f.pc as usize] {
            Instr::RevealTopToBench { seat, .. } => {
                Some(resolve_seat(Seat::from_u8(f.actor_seat), seat))
            }
            _ => None,
        }
    }

    fn finish_revealed_bench(&mut self, owner: Seat) {
        while let Some(card) = self.pop_pile_front(reveal_pile(owner)) {
            self.push_pile_back(deck_pile(owner), card, Zone::Deck, REVEAL_PUBLIC);
        }
        let f = self.top_frame_mut().unwrap();
        f.flags[2] = f.flags[4];
        self.queue_vm_deck_shuffle(owner);
    }

    fn begin_group_selection(&mut self, actor: Seat, rounds: u8) {
        let mut vm = self.pop_frame().unwrap();
        vm.flags[4..7].copy_from_slice(&[0, 0, rounds]);
        self.push_frame(Frame32 {
            resume_tag: ResumeTag::PrivateSelection as u8,
            actor_seat: actor as u8,
            ..Frame32::default()
        });
        self.push_frame(vm);
        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
    }

    fn group_selection(&self) -> Option<&Frame32> {
        let index = usize::from(self.header.frame_len).checked_sub(2)?;
        let frame = &self.frames[index];
        (frame.resume_tag == ResumeTag::PrivateSelection as u8).then_some(frame)
    }

    pub(crate) fn group_cards(&self, viewer: Seat) -> impl Iterator<Item = CardId> + '_ {
        let group = self.group_selection().filter(|g| {
            g.actor_seat == viewer as u8 || self.prompt_kind() == PromptKind::VmChooseSlot
        });
        (0..if group.is_some() {
            self.header.card_count
        } else {
            0
        })
            .map(CardId)
            .filter(move |&card| group.is_some_and(|g| g.is_pending(card)))
    }

    pub(crate) fn is_private_group_pick(&self) -> bool {
        self.phase() == Phase::AwaitPrompt
            && self.prompt_kind() == PromptKind::VmChooseCardDef
            && self.group_selection().is_some()
    }

    fn group_has_host(
        &self,
        spec: &MatchSpec,
        slot: usize,
        filter: BoardFilter,
        extra: Option<CardId>,
    ) -> bool {
        self.slot_matches_board_filter_from(spec, slot, filter, self.vm_source_species(spec))
            && self
                .group_cards(self.chooser())
                .chain(extra)
                .all(|c| self.energy_accepts_host(spec, slot, spec.def_of(c)))
    }

    #[allow(clippy::too_many_arguments)]
    fn group_selection_actions(
        &self,
        spec: &MatchSpec,
        src: PickZone,
        filter: CardFilter,
        min: u8,
        distinct: bool,
        dest: PickDest,
        list: &mut ActionList,
    ) {
        let vm = self.top_frame().unwrap();
        let actor = Seat::from_u8(vm.actor_seat);
        let group = self.group_selection().unwrap();
        let mut cur = self.piles[pick_zone_pile(actor, src)].head;
        while cur != NONE_U8 {
            let card = CardId(cur);
            let d = spec.def_of(card);
            if !group.is_pending(card)
                && d.matches_in(spec, filter, self.vm_source_species(spec))
                && (!distinct
                    || self
                        .group_cards(actor)
                        .all(|c| spec.def_of(c).element != d.element))
                && match dest {
                    PickDest::AttachAllToOneChosenSlot(f) => {
                        seat_slot_range(actor).any(|s| self.group_has_host(spec, s, f, Some(card)))
                    }
                    _ => true,
                }
            {
                list.push(Action::ChooseCardDef { def_id: d.id });
            }
            cur = self.cards[usize::from(cur)].next;
        }
        if src == PickZone::Deck
            || list.is_empty()
            || vm.flags[4].saturating_add(vm.flags[6] - vm.flags[5]) > min
            || vm.flags[4] >= min
        {
            list.push(Action::Done);
        }
    }

    fn commit_group_pick(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone, action: Action) {
        if let Action::ChooseCardDef { def_id } = action {
            let card = self.selection_copy(spec, actor, src, def_id);
            self.frames[usize::from(self.header.frame_len) - 2].set_pending(card, true);
            self.top_frame_mut().unwrap().flags[4] += 1;
        }
        self.top_frame_mut().unwrap().flags[5] += 1;
    }

    fn take_group_selection(&mut self) -> Frame32 {
        let vm = self.pop_frame().unwrap();
        let held = self.pop_frame().unwrap();
        debug_assert_eq!(held.resume_tag, ResumeTag::PrivateSelection as u8);
        self.push_frame(vm);
        held
    }

    fn finish_group_selection(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        src: PickZone,
        dest: PickDest,
    ) {
        let count = self.top_frame().unwrap().flags[4];
        self.top_frame_mut().unwrap().flags[2] = count;
        let held = *self.group_selection().unwrap();
        let mut chosen: Vec<_> = (0..self.header.card_count)
            .map(CardId)
            .filter(|&c| held.is_pending(c))
            .collect();
        chosen.sort_by_key(|&c| spec.def_id_of(c));
        for card in chosen {
            if src == PickZone::Deck {
                self.remove_from_pile(deck_pile(actor), card);
                self.on_public_deck_pop(spec, actor, card);
                self.cards[card.0 as usize].flags = 0;
                if dest == PickDest::ActorHand {
                    self.push_pile_back(
                        hand_pile(actor),
                        card,
                        Zone::Hand,
                        REVEAL_PUBLIC | reveal_bit_for(actor),
                    );
                } else {
                    self.push_pile_back(reveal_pile(actor), card, Zone::TempReveal, REVEAL_PUBLIC);
                }
            } else {
                self.cards[card.0 as usize].reveal_mask |= REVEAL_PUBLIC;
            }
            self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, spec.def_id_of(card));
        }
        if dest == PickDest::ActorHand {
            self.take_group_selection();
            self.queue_vm_deck_shuffle(actor);
        } else if let PickDest::AttachAllToOneChosenSlot(_) = dest {
            if count > 0 {
                self.conceal_opp_deck_positions_preserving_non_prize(actor);
                self.prompt_vm(actor, PromptKind::VmChooseSlot, 2);
            } else {
                self.take_group_selection();
                self.queue_vm_deck_shuffle(actor);
            }
        } else {
            self.take_group_selection();
            self.advance_vm_pc();
            self.run_vm_loop(spec);
        }
    }

    /// The number of sealed rounds is public. Regenerate the private choices in
    /// the sampled hand/deck, without conditioning on the original private actions.
    pub(crate) fn sample_group_picks(&mut self, spec: &MatchSpec, viewer: Seat, seed: u64) {
        if self.chooser() == viewer || !self.is_private_group_pick() {
            return;
        }
        let vm = *self.top_frame().unwrap();
        let actor = self.chooser();
        let src = match spec.program(ProgramId(vm.program_id)).instrs[vm.pc as usize] {
            Instr::PickFromZone { src, .. } => src,
            Instr::SearchDeckTripleToHand { .. } => PickZone::Deck,
            _ => return,
        };
        let index = usize::from(self.header.frame_len) - 2;
        self.frames[index].regs = [0; 6];
        self.frames[index].flags = [0; 8];
        self.top_frame_mut().unwrap().flags[4..6].fill(0);
        let mut ctr = 0;
        for _ in 0..vm.flags[5] {
            let options = self.legal_actions(spec);
            let index = crate::rng::keyed_bounded(
                seed,
                0x67726f75,
                crate::rng::RngDomain::DeckShuffle,
                &mut ctr,
                options.len() as u64,
            );
            self.commit_group_pick(spec, actor, src, options.as_slice()[index as usize]);
        }
    }

    // --- PickFromZone helpers ---


    #[allow(clippy::too_many_arguments)]
    fn handle_pick_from_zone_card_choice(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        zone_owner: RelSeat,
        src: PickZone,
        distinct_elements: bool,
        dest: PickDest,
        reveal_public: bool,
        action: Action,
    ) {
        let frame_copy = *self.top_frame().expect("vm frame");
        let picked = frame_copy.flags[4];
        let eff_max = frame_copy.flags[6];
        let selected_slot = frame_copy.flags[1];
        let src_seat = resolve_seat(actor, zone_owner);
        let src_pile = pick_zone_pile(src_seat, src);

        match action {
            Action::Done => self.complete_pick(spec, actor, src, dest, picked),
            Action::ChooseCardDef { def_id } => {
                let Some(cid) = self.find_first_in_pile_by_def(spec, src_pile, def_id) else {
                    self.complete_pick(spec, actor, src, dest, picked);
                    return;
                };
                let cid_was_pub = (self.cards[cid.0 as usize].reveal_mask
                    & (REVEAL_PUBLIC | reveal_bit_for(src_seat.opponent())))
                    != 0;
                self.remove_from_pile(src_pile, cid);
                if src == PickZone::Deck {
                    let public_dest = reveal_public
                        || matches!(
                            dest,
                            PickDest::ActorBench | PickDest::ActorBenchAnyStage | PickDest::ZoneOwnerBench
                                | PickDest::ActorDiscard
                                | PickDest::ZoneOwnerDiscard
                                | PickDest::AttachToHost
                                | PickDest::AttachToSelectedSlot
                                | PickDest::AttachToChosenActorSlots
                                | PickDest::AttachToMatchingActorSlots(_)
                        );
                    if public_dest {
                        self.on_public_deck_pop(spec, src_seat, cid);
                    } else {
                        self.on_private_deck_pop_with_spec(Some(spec), src_seat, cid);
                    }
                    self.conceal_opp_deck_positions_preserving_non_prize(src_seat);
                    if (self.cards[cid.0 as usize].reveal_mask & crate::state::REVEAL_MIXED_GROUP)
                        == 0
                    {
                        self.cards[cid.0 as usize].flags &= crate::state::FLAG_SHUFFLED_MIXED_POOL;
                    }
                }
                let mut preserve_sole_pub = false;
                if src == PickZone::Hand {
                    let public_dest = reveal_public
                        || matches!(
                            dest,
                            PickDest::ActorBench | PickDest::ActorBenchAnyStage | PickDest::ZoneOwnerBench
                                | PickDest::ActorDiscard
                                | PickDest::ZoneOwnerDiscard
                                | PickDest::AttachToHost
                                | PickDest::AttachToSelectedSlot
                                | PickDest::AttachToChosenActorSlots
                                | PickDest::AttachToMatchingActorSlots(_)
                        );
                    if public_dest {
                        self.on_public_hand_pop(spec, src_seat, cid);
                    } else if picked == 0 && self.piles[src_pile].len == 0 {
                        preserve_sole_pub = cid_was_pub;
                    } else {
                        self.conceal_public_in_pile(src_pile);
                    }
                }
                if reveal_public {
                    self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
                }
                if distinct_elements {
                    let elem_bit = 1u16 << (spec.def(def_id).element as u8);
                    let top = self.top_frame_mut().expect("vm frame");
                    top.regs[0] |= elem_bit;
                }

                let pub_bit = if reveal_public || preserve_sole_pub {
                    REVEAL_PUBLIC
                } else {
                    0
                };
                let visible = reveal_bit_for(actor) | pub_bit;
                match dest {
                    PickDest::RevealInHand | PickDest::AttachAllToOneChosenSlot(_) => unreachable!("joint selection"),
                    PickDest::ActorHand => {
                        self.push_pile_back(hand_pile(actor), cid, Zone::Hand, visible);
                    }
                    PickDest::ActorBenchAnyStage | PickDest::ZoneOwnerBench => {
                        let owner = if dest == PickDest::ZoneOwnerBench { src_seat } else { actor };
                        let slot = self.first_empty_bench_slot(owner).expect("eligible bench slot");
                        self.place_basic_on_slot(slot, cid, false);
                        self.update_bench_limits(spec);
                        if src == PickZone::Hand && src_seat == actor && owner == actor {
                            self.queue_hand_trigger(spec, slot, cid, TriggerKind::OnBenchFromHand);
                        }
                        self.maybe_queue_stadium_bench_trigger(spec, owner, slot, cid);
                    }
                    PickDest::ActorBench => {
                        if let Some(slot) = self.first_empty_bench_slot(actor) {
                            self.bench_from_zone(spec, slot, cid, src);
                        } else {
                            self.push_pile_back(hand_pile(actor), cid, Zone::Hand, visible);
                        }
                    }
                    PickDest::ActorDeck => {
                        self.push_pile_back(
                            deck_pile(actor),
                            cid,
                            Zone::Deck,
                            reveal_bit_for(actor) | pub_bit,
                        );
                    }
                    PickDest::ActorTopDeckOrdered => {
                        self.push_pile_back(reveal_pile(actor), cid, Zone::TempReveal, visible);
                    }
                    PickDest::ActorDiscard => {
                        self.push_pile_back(
                            discard_pile(actor),
                            cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                    }
                    PickDest::ZoneOwnerDeckBottom => {
                        self.push_pile_back(deck_pile(src_seat), cid, Zone::Deck, visible | reveal_bit_for(src_seat));
                    }
                    PickDest::ZoneOwnerDiscard => {
                        let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                        self.push_pile_back(
                            discard_pile(owner),
                            cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                    }
                    PickDest::AttachToSelectedSlot => {
                        if selected_slot != NONE_U8
                            && self.board[selected_slot as usize].is_occupied()
                        {
                            self.attach_energy_from_zone(spec, selected_slot as usize, cid, src);
                        } else {
                            let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                            self.push_pile_back(
                                discard_pile(owner),
                                cid,
                                Zone::Discard,
                                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                            );
                        }
                    }
                    PickDest::AttachToHost => {
                        if let Some(host) = self.resolve_host_slot(&frame_copy) {
                            self.attach_energy_from_zone(spec, host, cid, src);
                        } else {
                            let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                            self.push_pile_back(
                                discard_pile(owner),
                                cid,
                                Zone::Discard,
                                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                            );
                        }
                    }
                    PickDest::SplitHandAndAttach
                    | PickDest::AttachToChosenActorSlots
                    | PickDest::AttachToMatchingActorSlots(_) => {
                        if dest == PickDest::SplitHandAndAttach && picked == 0 {
                            self.push_pile_back(hand_pile(actor), cid, Zone::Hand, visible);
                        } else if dest == PickDest::SplitHandAndAttach && selected_slot != NONE_U8
                            && self.board[selected_slot as usize].is_occupied()
                            && slot_owner(selected_slot as usize) == actor
                        {
                            self.attach_energy_from_zone(spec, selected_slot as usize, cid, src);
                        } else if seat_slot_range(actor).any(|s| self.board[s].is_occupied()) {
                            // Hold card safely in reveal_pile while chooser selects own board slot.
                            self.push_pile_back(reveal_pile(actor), cid, Zone::TempReveal, visible);
                            let top = self.top_frame_mut().expect("vm frame");
                            top.stage = 2;
                            self.header.chooser = actor as u8;
                            self.header.prompt_kind = PromptKind::VmChooseSlot as u8;
                            self.header.phase = Phase::AwaitPrompt as u8;
                            return;
                        } else {
                            self.push_pile_back(hand_pile(actor), cid, Zone::Hand, visible);
                        }
                    }
                }

                let new_picked = {
                    let top = self.top_frame_mut().expect("vm frame");
                    top.flags[4] = top.flags[4].saturating_add(1);
                    top.flags[4]
                };
                self.finish_or_continue_pick(
                    spec, actor, zone_owner, src, dest, new_picked, eff_max,
                );
            }
            _ => unreachable!("unexpected action in PickFromZone"),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_or_continue_pick(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        zone_owner: RelSeat,
        src: PickZone,
        dest: PickDest,
        picked: u8,
        eff_max: u8,
    ) {
        let src_seat = resolve_seat(actor, zone_owner);
        let src_pile = pick_zone_pile(src_seat, src);
        let selected_slot = self.top_frame().map_or(NONE_U8, |f| f.flags[1]);
        let has_dest_space = self.pick_dest_capacity(
            spec,
            if dest == PickDest::ZoneOwnerBench {
                src_seat
            } else {
                actor
            },
            selected_slot,
            dest,
        ) > 0;
        let can_continue = picked < eff_max && has_dest_space && self.piles[src_pile].len > 0;
        if can_continue {
            let top = self.top_frame_mut().expect("vm frame");
            top.stage = 1;
            self.header.chooser = actor as u8;
            self.header.prompt_kind = PromptKind::VmChooseCardDef as u8;
            self.header.phase = Phase::AwaitPrompt as u8;
        } else {
            self.complete_pick(spec, actor, src, dest, picked);
        }
    }

    /// Finish a `PickFromZone`: record `last_count`, then for `ActorTopDeckOrdered` shuffle a
    /// searched deck before placing the held cards on top (placement happens on resume).
    fn complete_pick(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone, dest: PickDest, picked: u8) {
        let top = self.top_frame_mut().expect("vm frame");
        top.flags[2] = picked;
        if matches!(dest, PickDest::AttachToChosenActorSlots | PickDest::AttachToMatchingActorSlots(_)) {
            top.flags[1] = top.regs[2].checked_sub(1).map_or(NONE_U8, |s| s as u8);
        }
        if dest == PickDest::ActorTopDeckOrdered {
            if src == PickZone::Deck {
                self.queue_vm_deck_shuffle(actor);
                return;
            }
            self.place_held_on_top_of_deck(actor);
        }
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    fn pick_dest_capacity(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        selected_slot: u8,
        dest: PickDest,
    ) -> u8 {
        match dest {
            PickDest::RevealInHand | PickDest::ActorHand
            | PickDest::ActorDeck
            | PickDest::ActorDiscard
            | PickDest::ZoneOwnerDiscard
            | PickDest::ZoneOwnerDeckBottom
            | PickDest::ActorTopDeckOrdered => u8::MAX,
            PickDest::ActorBench | PickDest::ZoneOwnerBench | PickDest::ActorBenchAnyStage => {
                let limit = self.current_bench_limit(spec, actor) as usize;
                let occupied = self.bench_count(actor);
                limit.saturating_sub(occupied) as u8
            }
            PickDest::AttachToSelectedSlot => {
                if selected_slot != NONE_U8 && self.board[selected_slot as usize].is_occupied() {
                    u8::MAX
                } else {
                    0
                }
            }
            PickDest::AttachToHost => {
                if self
                    .top_frame()
                    .and_then(|f| self.resolve_host_slot(f))
                    .is_some()
                {
                    u8::MAX
                } else {
                    0
                }
            }
            PickDest::AttachAllToOneChosenSlot(filter) | PickDest::AttachToMatchingActorSlots(filter) => {
                let source_species = self.vm_source_species(spec);
                if seat_slot_range(actor)
                    .any(|s| self.slot_matches_board_filter_from(spec, s, filter, source_species))
                {
                    u8::MAX
                } else {
                    0
                }
            }
            PickDest::AttachToChosenActorSlots => if seat_slot_range(actor).any(|s| self.board[s].is_occupied()) { u8::MAX } else { 0 },
            PickDest::SplitHandAndAttach => {
                if seat_slot_range(actor).any(|s| self.board[s].is_occupied()) {
                    u8::MAX
                } else {
                    1
                }
            }
        }
    }

    pub(crate) fn vm_source_species(&self, spec: &MatchSpec) -> Option<u16> {
        self.top_frame()
            .filter(|f| f.source_card < self.header.card_count)
            .map(|f| spec.def_of(CardId(f.source_card)).species_id)
    }

    fn pick_card_has_destination(&self, spec: &MatchSpec, dest: PickDest, def: &CardDef) -> bool {
        if matches!(dest, PickDest::ActorBench | PickDest::ZoneOwnerBench)
            && (!def.is_basic_creature() || def.enter_only_via_effect)
        {
            return false;
        }
        if dest == PickDest::ActorBenchAnyStage
            && (def.supertype != Supertype::Creature || def.enter_only_via_effect)
        {
            return false;
        }
        if !matches!(def.energy_provision, crate::spec::EnergyProvision::TraitRestrictedDual { .. }) {
            return true;
        }
        let frame = self.top_frame().expect("selection frame");
        let actor = Seat::from_u8(frame.actor_seat);
        let selected = frame.flags[1];
        match dest {
            PickDest::AttachToHost => self.resolve_host_slot(frame).is_some_and(|s| self.energy_accepts_host(spec, s, def)),
            PickDest::AttachToSelectedSlot => selected != NONE_U8 && self.energy_accepts_host(spec, usize::from(selected), def),
            PickDest::SplitHandAndAttach if frame.flags[4] == 0 => true,
            PickDest::SplitHandAndAttach if selected != NONE_U8 => self.energy_accepts_host(spec, usize::from(selected), def),
            PickDest::AttachToMatchingActorSlots(filter) => seat_slot_range(actor).any(|s|
                self.energy_accepts_host(spec, s, def) && self.slot_matches_board_filter_from(spec, s, filter, self.vm_source_species(spec))),
            PickDest::AttachToChosenActorSlots | PickDest::SplitHandAndAttach => seat_slot_range(actor).any(|s| self.energy_accepts_host(spec, s, def)),
            _ => true,
        }
    }

    pub(crate) fn held_energy_has_destination(&self, spec: &MatchSpec, def: &CardDef) -> bool {
        self.top_frame().is_none_or(|frame| match spec.program(ProgramId(frame.program_id)).instrs[frame.pc as usize] {
            Instr::PickFromZone { dest, .. } => self.pick_card_has_destination(spec, dest, def),
            _ => true,
        })
    }

    fn count_pick_available(
        &self,
        spec: &MatchSpec,
        pile_idx: usize,
        filter: CardFilter,
        dest: PickDest,
        distinct_elements: bool,
        used_elements_mask: u16,
    ) -> u8 {
        let mut elem_mask = used_elements_mask;
        let mut count = 0u8;
        let mut cur = self.piles[pile_idx].head;
        while cur != NONE_U8 {
            let def = spec.def_of(CardId(cur));
            if def.matches_in(spec, filter, self.vm_source_species(spec))
                && self.pick_card_has_destination(spec, dest, def)
                && (dest != PickDest::ActorBench
                    || filter != CardFilter::SameSpeciesAsSource
                    || def.is_basic_creature())
            {
                if distinct_elements {
                    let bit = 1u16 << (def.element as u8);
                    if (elem_mask & bit) == 0 {
                        elem_mask |= bit;
                        count = count.saturating_add(1);
                    }
                } else {
                    count = count.saturating_add(1);
                }
            }
            cur = self.cards[cur as usize].next;
        }
        count
    }

    fn set_opp_hand_public_reveal(&mut self, actor: Seat, active: bool) {
        let opp = actor.opponent();
        let actor_bit = reveal_bit_for(actor);
        let mut cur = self.piles[hand_pile(opp)].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            if active && row.reveal_mask & (actor_bit | REVEAL_PUBLIC) == 0 {
                row.reveal_mask |= actor_bit | REVEAL_TEMPORARY;
            } else if !active && row.reveal_mask & REVEAL_TEMPORARY != 0 {
                row.reveal_mask &= !(actor_bit | REVEAL_TEMPORARY);
            }
            cur = row.next;
        }
    }

    // --- Frame completion, deferred trigger draining, and KO checkpoint ---

    pub(crate) fn advance_vm_pc(&mut self) {
        let top = self.top_frame_mut().expect("vm frame");
        top.pc = top.pc.saturating_add(1);
        top.stage = 0;
    }

    fn set_vm_pc(&mut self, target_pc: u16) {
        let top = self.top_frame_mut().expect("vm frame");
        top.pc = target_pc;
        top.stage = 0;
    }

    fn finish_top_vm_frame(&mut self, spec: &MatchSpec) {
        let frame = self.pop_frame().expect("vm frame");
        if frame.flags[7] != 0 && !self.top_frame().is_some_and(|f| f.flags[7] != 0) {
            let host = self.resolve_host_slot(&frame);
            for owner in [Seat::P0, Seat::P1] {
                let pile = discard_pile(owner);
                let mut next = self.piles[pile].head;
                while next != NONE_U8 {
                    let card = CardId(next);
                    let row = self.cards[next as usize];
                    next = row.next;
                    if row.flags == crate::state::DISCARD_RETURN_TO_ATTACKER {
                        self.cards[card.0 as usize].flags = 0;
                        if let Some(slot) = host {
                            self.remove_from_pile(pile, card);
                            self.attach_energy_from_zone(spec, slot, card, PickZone::Discard);
                        }
                    }
                }
            }
        }
        let actor = Seat::from_u8(frame.actor_seat);
        if (frame.flags[3] & VM_FLAG_OPP_REVEAL) != 0 {
            self.set_opp_hand_public_reveal(actor, false);
        }
    }

    /// Drain queued deferred triggers and, once empty, execute the appropriate KO
    /// checkpoint and missing-active promotion check before returning to `Main` or `Checkup`.
    pub(crate) fn finish_vm_or_triggers(&mut self, spec: &MatchSpec, context: VmContext) {
        if self.schedule_next_vm(spec, context) {
            self.run_vm_loop(spec);
        }
    }

    /// Prepare one runnable frame, or stop at a prompt or the final checkpoint.
    fn schedule_next_vm(&mut self, spec: &MatchSpec, context: VmContext) -> bool {
        if self
            .top_frame()
            .is_some_and(|f| f.resume_tag == ResumeTag::VmExec as u8)
        {
            return true;
        }
        while self.deferred_trigger_len() > 0 {
            if self.simultaneous_trigger_count() > 1 {
                self.push_frame(Frame32 {
                    resume_tag: ResumeTag::TriggerOrder as u8,
                    flags: [0, 0, 0, context as u8, 0, 0, 0, 0],
                    ..Frame32::default()
                });
                self.header.chooser = self.active_seat() as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
                self.header.prompt_kind = PromptKind::ChooseTrigger as u8;
                return false;
            }
            let trig = self.pop_deferred_trigger().unwrap();
            let definition = spec
                .def_of(CardId(trig.source_card))
                .trigger
                .expect("queued trigger");
            // Honor once-per-turn named ability group bit.
            if let Some(bit) = definition.named_group_bit
                && (self.ability_group_used[trig.actor_seat as usize] & (1u32 << bit)) != 0
            {
                continue;
            }
            // Honor host liveness / incarnation match when required (following switches).
            // Damage triggers survive their host leaving play. Their queue incarnation
            // identifies the attacker, whose slot may change before the trigger fires.
            let damage_trigger = matches!(
                definition.kind,
                TriggerKind::OnActiveDamagedByOppAttack | TriggerKind::OnHostKnockedOutByOppAttack
            );
            let attachment_listener = definition.kind == TriggerKind::OnOwnerAttachEnergyFromHand;
            let independent_subject = damage_trigger || attachment_listener;
            let subject = self
                .board
                .iter()
                .position(|s| s.is_occupied() && s.incarnation == trig.host_incarnation);
            let host_opt = if independent_subject {
                self.source_host(trig.source_card)
            } else if trig.host_incarnation != 0 {
                subject
            } else {
                (trig.host_slot != NONE_U8).then_some(usize::from(trig.host_slot))
            };
            if !damage_trigger
                && host_opt.is_none()
                && (attachment_listener || trig.host_incarnation != 0)
            {
                continue;
            }
            let host_incarnation = trig.host_incarnation;
            let resolved_slot = if independent_subject {
                TRIGGER_SOURCE_HOST
            } else {
                host_opt.map_or(NONE_U8, |s| s as u8)
            };
            let selected_slot = if independent_subject {
                subject.map_or(NONE_U8, |s| s as u8)
            } else {
                resolved_slot
            };
            if matches!(definition.kind, TriggerKind::OnMoveBenchToActive | TriggerKind::OnMoveActiveToBench)
                && host_opt.is_some_and(|s| self.board[s].ability_used_mask & 2 != 0)
            {
                continue;
            }
            if spec.def_of(CardId(trig.source_card)).supertype == Supertype::Creature
                && host_opt.is_some_and(|s| self.abilities_locked(spec, s))
            {
                continue;
            }
            for &cond in &spec.program(definition.program).preconditions {
                self.note_hidden_condition(cond);
            }
            for &cond in &spec.program(definition.program).any_preconditions {
                self.note_hidden_condition(cond);
            }
            if !self.eval_program_preconditions(
                spec,
                trig.actor_seat,
                host_opt,
                Some(CardId(trig.source_card)),
                definition.program,
            ) {
                continue;
            }

            if definition.optional {
                let mut f = Frame32 {
                    program_id: definition.program.0,
                    actor_incarnation: host_incarnation,
                    actor_seat: trig.actor_seat as u8,
                    source_card: trig.source_card,
                    resume_tag: ResumeTag::VmConfirmTrigger as u8,
                    ..Frame32::default()
                };
                f.flags[0] = resolved_slot;
                f.flags[1] = selected_slot;
                f.flags[2] = definition.named_group_bit.unwrap_or(NONE_U8);
                f.flags[3] = context as u8;
                self.push_frame(f);
                self.header.chooser = trig.actor_seat as u8;
                self.header.prompt_kind = PromptKind::VmConfirmTrigger as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
                return false;
            }

            if matches!(
                definition.kind,
                TriggerKind::OnMoveBenchToActive | TriggerKind::OnMoveActiveToBench
            ) {
                self.board[resolved_slot as usize].ability_used_mask |= 2;
            }
            if let Some(bit) = definition.named_group_bit {
                self.ability_group_used[trig.actor_seat as usize] |= 1u32 << bit;
            }
            self.push_vm_program(
                spec,
                definition.program,
                trig.actor_seat,
                resolved_slot,
                selected_slot,
                host_incarnation,
                trig.source_card,
                context,
            );
            return true;
        }

        match context {
            VmContext::EndTurn => {
                if !self.resolve_knockouts(spec,KoWindow::Attack,ResumeTag::AfterEndEffect)
                    && !self.check_missing_active_promotion(spec,KoWindow::Attack,ResumeTag::AfterEndEffect) {
                    self.continue_end_effects(spec);
                }
            }
            VmContext::Main => {
                if self.resolve_knockouts(spec, KoWindow::Main, ResumeTag::AfterMainPromote) {
                    return false;
                }
                if self.check_missing_active_promotion(spec, KoWindow::Main, ResumeTag::AfterMainPromote)
                {
                    return false;
                }
                if self.header.end_turn_after_effect {
                    self.end_main_turn();
                    return false;
                }
                self.header.phase = Phase::Main as u8;
                self.header.chooser = self.header.active_seat;
                self.header.prompt_kind = PromptKind::MainAction as u8;
            }
            VmContext::Attack => {
                if self.queue_knockout_triggers(spec) { return self.schedule_next_vm(spec, context); }
                if self.resolve_knockouts(spec, KoWindow::Attack, ResumeTag::AfterAttack) {
                    return false;
                }
                if self.check_missing_active_promotion(spec, KoWindow::Attack, ResumeTag::AfterAttack) {
                    return false;
                }
                self.finish_attack_to_checkup_or_second_attack(spec);
            }
        }
        false
    }

    fn check_missing_active_promotion(
        &mut self,
        spec: &MatchSpec,
        window: KoWindow,
        resume_tag: ResumeTag,
    ) -> bool {
        let p0_no_board = !self.board[active_slot(Seat::P0)].is_occupied()
            && self.bench_count(Seat::P0) == 0;
        let p1_no_board = !self.board[active_slot(Seat::P1)].is_occupied()
            && self.bench_count(Seat::P1) == 0;
        if p0_no_board || p1_no_board {
            let outcome = if p1_no_board && !p0_no_board {
                MatchOutcome::Winner(Seat::P0)
            } else if p0_no_board && !p1_no_board {
                MatchOutcome::Winner(Seat::P1)
            } else if self.header.turn_limit == 0 {
                MatchOutcome::SuddenDeathTiebreak
            } else {
                MatchOutcome::Draw
            };
            self.set_terminal(outcome);
            return true;
        }
        let mut mask = 0u8;
        for seat in [Seat::P0, Seat::P1] {
            if !self.board[active_slot(seat)].is_occupied() && self.bench_count(seat) > 0 {
                mask |= 1 << (seat as u8);
            }
        }
        if mask != 0 {
            let active = self.active_seat();
            let first_promoter = match window {
                KoWindow::Main => active,
                KoWindow::Attack | KoWindow::Checkup => active.opponent(),
            };
            self.header.pending_promote_mask = mask;
            let mut frame = Frame32 {
                actor_seat: first_promoter as u8,
                resume_tag: resume_tag as u8,
                ..Frame32::default()
            };
            frame.flags[0] = first_promoter as u8;
            self.push_frame(frame);
            self.continue_pending_promotions_or_resume(spec);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    include!("passive_tests.rs");
    use super::*;
    use crate::bytecode::{CompiledProgram, TriggerDef};
    use crate::spec::{
        AbilityDef, AttackDef, AttackEffect, EnergyCost, EnergyKind, FormatConfig, PassiveEffect,
        SimpleEffect, TrainerKind,
    };
    use crate::state::{COND_CONFUSED, COND_POISONED, EffectKind, Header64, InPlay16, Pile4};
    use crate::{ChanceSpec, StepOutcome};
    use core::mem::{align_of, size_of};

    fn test_format() -> FormatConfig {
        FormatConfig {
            ruleset: crate::RulesetVersion::Standard2026_02,
            deck_size_per_seat: 14,
            opening_hand_size: 4,
            prizes_per_seat: 2,
            bench_limit: 5,
            turn_limit: 0,
            allow_turn1_supporter: true,
            allow_turn1_attack: true,
        }
    }

    fn base_creature(id: u16, species: u16, stage: Stage, elem: Element, hp: u16) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            stage: Some(stage),
            retreat_cost: 1,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::FREE,
                    base_damage: 20,
                    effect: AttackEffect::None,
                    program: None,
                }),
                None,
            ],
            ..CardDef::basic_creature(CardDefId(id), species, elem, hp)
        }
    }

    fn trainer_card(id: u16, species: u16, kind: TrainerKind, prog: Option<ProgramId>) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: CardDefId(id),
            species_id: species,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(kind),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: crate::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: None,
            trainer_program: prog,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        }
    }

    fn special_energy(id: u16, species: u16, elem: Element) -> CardDef {
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: CardDefId(id),
            species_id: species,
            supertype: Supertype::Energy,
            stage: None,
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: Some(EnergyKind::Special),
            element: elem,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: crate::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: elem,
            energy_amount: 1,
            attacks: [None, None],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        }
    }

    /// Build a clean, deterministic Main-phase state with exact hands, decks, discards,
    /// and board setups (preserving 100% card conservation across all 28 physical cards).
    fn ready_main_state(spec: &MatchSpec, turn: u16) -> MatchState {
        let mut st = MatchState::new_initial(spec, 777, 1, Seat::P0);
        // Move each seat's first Basic from deck to Active, 2 cards to Prizes,
        // and leave the rest in Deck. Callers can then place specific cards into Hand/Discard/Bench.
        for seat in [Seat::P0, Seat::P1] {
            let mut active_cid = None;
            let mut cur = st.piles[deck_pile(seat)].head;
            while cur != NONE_U8 {
                if spec.def_of(CardId(cur)).is_basic_creature() {
                    active_cid = Some(CardId(cur));
                    break;
                }
                cur = st.cards[cur as usize].next;
            }
            let act = active_cid.expect("deck has basic");
            st.remove_from_pile(deck_pile(seat), act);
            st.place_basic_on_slot(active_slot(seat), act, false);

            for _ in 0..spec.format.prizes_per_seat {
                if let Some(p) = st.pop_pile_front(deck_pile(seat)) {
                    st.push_pile_back(prize_pile(seat), p, Zone::Prizes, 0);
                }
            }
        }
        st.header.turn = turn;
        st.header.active_seat = Seat::P0 as u8;
        st.header.chooser = Seat::P0 as u8;
        st.header.phase = Phase::Main as u8;
        st.header.prompt_kind = PromptKind::MainAction as u8;
        st.header.chance_kind = ChanceKind::None as u8;
        st.verify_invariants().expect("initial main invariants");
        st
    }

    fn move_def_deck_to_hand(st: &mut MatchState, spec: &MatchSpec, seat: Seat, def_id: CardDefId) {
        let cid = st
            .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
            .expect("card in deck");
        st.remove_from_pile(deck_pile(seat), cid);
        st.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
    }

    fn move_def_deck_to_discard(
        st: &mut MatchState,
        spec: &MatchSpec,
        seat: Seat,
        def_id: CardDefId,
    ) {
        let cid = st
            .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
            .expect("card in deck");
        st.remove_from_pile(deck_pile(seat), cid);
        st.push_pile_back(
            discard_pile(seat),
            cid,
            Zone::Discard,
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
        );
    }

    fn move_def_deck_to_bench(
        st: &mut MatchState,
        spec: &MatchSpec,
        seat: Seat,
        def_id: CardDefId,
    ) -> usize {
        let cid = st
            .find_first_in_pile_by_def(spec, deck_pile(seat), def_id)
            .expect("card in deck");
        let slot = st.first_empty_bench_slot(seat).expect("open bench");
        st.remove_from_pile(deck_pile(seat), cid);
        st.place_basic_on_slot(slot, cid, false);
        slot
    }

    fn expansion_spec(instrs: Vec<Instr>) -> MatchSpec {
        try_expansion_spec(instrs).unwrap()
    }

    fn try_expansion_spec(mut instrs: Vec<Instr>) -> Result<MatchSpec, &'static str> {
        instrs.push(Instr::Halt);
        let mut body = base_creature(0, 11, Stage::Basic, Element::Fire, 200);
        body.trait_mask = 1 << 27;
        let mut evolved = base_creature(6, 22, Stage::Stage2, Element::Fire, 230);
        evolved.evolves_from_species = Some(body.species_id);
        let defs = vec![
            body,
            base_creature(1, 12, Stage::Basic, Element::Water, 180),
            CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
            trainer_card(3, 14, TrainerKind::Stadium, None),
            special_energy(4, 15, Element::Colorless),
            trainer_card(5, 16, TrainerKind::Tool, None),
            evolved,
        ];
        let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
        MatchSpec::with_programs(
            test_format(),
            defs,
            vec![CompiledProgram::from_instrs(vec![], instrs)],
            &deck,
            &deck,
        )
    }

    fn take_from_deck(st: &mut MatchState, spec: &MatchSpec, seat: Seat, id: u16) -> CardId {
        let pile = deck_pile(seat);
        let card = st
            .find_first_in_pile_by_def(spec, pile, CardDefId(id))
            .unwrap();
        st.remove_from_pile(pile, card);
        card
    }

    fn run_main_program(st: &mut MatchState, spec: &MatchSpec) {
        let slot = active_slot(Seat::P0);
        st.start_vm_program(
            spec,
            ProgramId(0),
            Seat::P0,
            slot as u8,
            slot as u8,
            st.board[slot].incarnation,
            st.board[slot].root_card,
            VmContext::Main,
        );
    }

    #[test]
    fn m7b_choose_all_hosts_before_looking_and_apply_condition_after_shuffle() {
        let actor = Seat::P0;
        for mask in [128, crate::COND_ASLEEP | crate::COND_PARALYZED] {
            assert!(try_expansion_spec(vec![Instr::SearchAttachToChosenBoard {
                board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
                active_condition: mask,
            }]).is_err());
        }
        let spec = expansion_spec(vec![Instr::SearchAttachToChosenBoard {
            board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
            active_condition: crate::COND_POISONED,
        }]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1)) as u8;
        run_main_program(&mut st, &spec);
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        selection_step(&mut st, &spec, Action::ChooseSlot {slot: bench});
        assert!(st.legal_actions(&spec).contains(&Action::Done));
        let mut one_host = st.snapshot();
        selection_step(&mut one_host, &spec, Action::Done);
        assert!(one_host.deck_multiset_known(actor));
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseSlot);
        assert!(st.player_view(&spec, actor).own_revealed.is_empty());
        assert!(!st.legal_actions(&spec).contains(&Action::ChooseSlot {slot: bench}));
        selection_step(&mut st, &spec, Action::ChooseSlot {slot: 0});
        assert!(st.deck_multiset_known(actor));
        for viewer in [actor, actor.opponent()] {
            let ranks = st.player_view(&spec, viewer).pending_attachment_hosts.unwrap();
            assert_eq!((ranks[bench as usize], ranks[0]), (1, 2));
            assert_opp_noninterference(&st, &spec, viewer);
        }
        assert_eq!(st.prompt_context(&spec), Some([2, NONE_U8, bench]));
        selection_step(&mut st, &spec, Action::Done);
        assert_eq!(st.prompt_context(&spec), Some([2, NONE_U8, 0]));
        selection_step(&mut st, &spec, Action::ChooseCardDef {def_id: CardDefId(2)});
        assert_eq!(st.board[0].special_conditions, 0);
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_eq!(st.attached_energy_units(&spec, 0), 1);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.board[0].special_conditions, crate::COND_POISONED);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_public_search_never_identifies_the_position_of_a_duplicate() {
        let owner = Seat::P0;
        let viewer = owner.opponent();
        for op in [
            Instr::SearchAndEvolveFromDeck,
            Instr::SearchAttachToChosenBoard {
                board_filter: BoardFilter::Basic, energy: Element::Fire, max_hosts: 2,
                active_condition: 0,
            },
        ] {
            let mut spec = expansion_spec(vec![op]);
            if op == Instr::SearchAndEvolveFromDeck {
                spec.card_defs[2] = base_creature(2, 13, Stage::Stage1, Element::Water, 100);
                spec.card_defs[2].evolves_from_species = Some(spec.card_defs[0].species_id);
            }
            let deck = deck_pile(owner);
            let prizes = prize_pile(owner);
            let mut left = ready_main_state(&spec, 3);
            let bench = move_def_deck_to_bench(&mut left, &spec, owner, CardDefId(1));
            let known = take_from_deck(&mut left, &spec, owner, 2);
            let other = take_from_deck(&mut left, &spec, owner, 5);
            let duplicate = take_from_deck(&mut left, &spec, owner, 2);
            left.push_pile_front(deck, duplicate, Zone::Deck, 0);
            for card in [known, other] {
                left.push_pile_back(deck, card, Zone::Deck, 0);
                left.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
            }
            let mut right = left.snapshot();
            right.remove_from_pile(deck, duplicate);
            let hidden_prize = right.pop_pile_front(prizes).unwrap();
            right.push_pile_front(deck, hidden_prize, Zone::Deck, 0);
            right.push_pile_front(prizes, duplicate, Zone::Prizes, 0);
            assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));

            for st in [&mut left, &mut right] {
                run_main_program(st, &spec);
                if op != Instr::SearchAndEvolveFromDeck {
                    selection_step(st, &spec, Action::ChooseSlot { slot: 0 });
                    selection_step(st, &spec, Action::ChooseSlot { slot: bench as u8 });
                }
                selection_step(st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
                assert_eq!(st.phase(), Phase::AwaitPrompt);
                assert_opp_noninterference(st, &spec, viewer);
            }
            assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
            for seed in 0..32 {
                let l = left.clone_with_permuted_hidden(&spec, viewer, seed);
                let r = right.clone_with_permuted_hidden(&spec, viewer, seed);
                assert_eq!(pile_defs(&l, &spec, prizes), pile_defs(&r, &spec, prizes));
            }
        }
    }

    #[test]
    fn m7b_scratch_resets_between_host_search_and_board_discard_loops() {
        let search = Instr::SearchAttachToChosenBoard {
            board_filter: BoardFilter::Any, energy: Element::Fire, max_hosts: 1, active_condition: 0,
        };
        let pick = Instr::PickFromZone {
            zone_owner: RelSeat::Actor, src: PickZone::Hand, filter: CardFilter::Any,
            min: 1, max: 1, distinct_elements: false, dest: PickDest::ActorDiscard, reveal_public: true,
        };
        let spec = expansion_spec(vec![search, search, pick, Instr::DiscardOwnBoardEnergyFiltered {
            filter: CardFilter::AnyEnergy, board_filter: BoardFilter::Any, min: 1, max: 2,
        }]);
        let mut state = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut state, &spec, Seat::P0, CardDefId(3));
        run_main_program(&mut state, &spec);
        for _ in 0..2 {
            selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
            selection_step(&mut state, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
            state.apply_chance(&spec, 0).unwrap();
        }
        selection_step(&mut state, &spec, Action::ChooseCardDef { def_id: CardDefId(3) });
        assert!(!state.legal_actions(&spec).contains(&Action::Done));
        selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
        // A unique definition on this host is discarded immediately.
        assert!(state.legal_actions(&spec).contains(&Action::Done));
        assert_eq!(state.attached_energy_units(&spec, 0), 1);
        selection_step(&mut state, &spec, Action::ChooseSlot { slot: 0 });
        assert_eq!(state.attached_energy_units(&spec, 0), 0);
        state.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_revealed_opposing_hand_card_goes_to_owners_known_bottom() {
        let pick = Instr::PickFromZone {
            zone_owner: RelSeat::Opponent, src: PickZone::Hand, filter: CardFilter::Any,
            min: 1, max: 1, distinct_elements: false, dest: PickDest::ZoneOwnerDeckBottom,
            reveal_public: false,
        };
        assert!(try_expansion_spec(vec![pick]).is_err());
        let spec = expansion_spec(vec![Instr::RevealOppHand { active: true }, pick,
            Instr::RevealOppHand { active: false }]);
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(4));
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseCardDef {def_id: CardDefId(4)});
        let tail = st.piles[deck_pile(Seat::P1)].tail;
        assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
        for seat in [Seat::P0, Seat::P1] {
            assert_ne!(st.cards[tail as usize].reveal_mask & reveal_bit_for(seat), 0);
            assert_opp_noninterference(&st, &spec, seat);
        }
    }

    #[test]
    fn m7b_public_damage_scales_and_conditions() {
        let actor = Seat::P0;
        for (scale, expected) in [
            (DamageScale::HostEnergyOfElement(Some(Element::Fire)), 10),
            (DamageScale::HostEnergyOfElement(Some(Element::Water)), 0),
            (DamageScale::OppActiveDamageCounters, 40),
            (DamageScale::BoardDamageCounters(RelSeat::Actor, BoardFilter::BenchOnly), 30),
            (DamageScale::HandSize(RelSeat::Opponent), 20),
        ] {
            let spec = expansion_spec(vec![Instr::DealScaledDamage { base: 0, per_unit: 10, scale, ignore_defender_effects: false }]);
            let mut st = ready_main_state(&spec, 2);
            let slot = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
            st.board[slot].damage = 30;
            st.board[9].damage = 40;
            attach_from_deck(&mut st, &spec, actor, 2, 0);
            for id in [1, 2] {
                move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(id));
            }
            for (condition, expected) in [
                (Condition::OwnActiveMatches(BoardFilter::Basic), true),
                (Condition::AllOwnBoardMatch(BoardFilter::Basic), true),
                (Condition::AllOwnBoardMatch(BoardFilter::RuleBox), false),
                (Condition::HostDamageCountersAtLeast(1), false),
                (Condition::FirstTurnOnly, true),
            ] { assert_eq!(st.eval_condition(&spec, actor, Some(0), 0, condition), expected); }
            assert!(!st.eval_condition(&spec, actor.opponent(), None, 0, Condition::FirstTurnOnly));
            assert_opp_noninterference(&st, &spec, actor);
            run_main_program(&mut st, &spec);
            assert_eq!(st.board[9].damage, 40 + expected);
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn m7b_active_trait_requires_a_functioning_ability() {
        let mut spec = expansion_spec(vec![Instr::Halt]);
        let actor = Seat::P0;
        let mut state = ready_main_state(&spec, 3);
        let condition = Condition::OwnActiveHasAbilityWithTrait(1 << 27);
        assert!(!state.eval_condition(&spec, actor, Some(0), 0, condition));
        spec.card_defs[0].ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
        assert!(state.eval_condition(&spec, actor, Some(0), 0, condition));
        assert!(!state.eval_condition(&spec, actor, Some(0), 0, Condition::OwnActiveHasAbilityWithTrait(1)));
        spec.card_defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::Basic, opp_active_only: true,
        };
        let bench = move_def_deck_to_bench(&mut state, &spec, actor.opponent(), CardDefId(1));
        state.switch_in_play(&spec, actor.opponent(), bench);
        assert!(!state.eval_condition(&spec, actor, Some(0), 0, condition));
        assert_opp_noninterference(&state, &spec, actor);
        state.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_first_supporter_and_repeatable_or_named_ability() {
        let actor = Seat::P0;
        let mut spec = expansion_spec(vec![Instr::Halt]);
        spec.format.allow_turn1_supporter = false;
        spec.card_defs[3].trainer_kind = Some(TrainerKind::Supporter);
        spec.card_defs[3].trainer_program = Some(ProgramId(0));
        spec.programs[0].preconditions.push(Condition::HandSizeExactExcludingSelf(0));
        let mut st = ready_main_state(&spec, 1);
        move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(3));
        let play = Action::PlayTrainer { def_id: CardDefId(3) };
        assert!(!st.legal_actions(&spec).as_slice().contains(&play));
        spec.card_defs[3].allow_turn_one_first_supporter = true;
        st.apply_action(&spec, play).unwrap();
        assert_ne!(st.header.flags[0] & crate::state::SEAT_FLAG_SUPPORTER_PLAYED, 0);
        let ability = Action::UseAbility { slot: 0 };
        let mut ab = AbilityDef::new(SimpleEffect::Draw {count: 1});
        ab.unlimited_per_turn = true;
        spec.card_defs[0].ability = Some(ab);
        for _ in 0..2 { st.apply_action(&spec, ability).unwrap(); }
        assert_eq!(st.board[0].ability_used_mask, 0);
        ab.unlimited_per_turn = false;
        ab.named_group_bit = Some(31);
        spec.card_defs[0].ability = Some(ab);
        st.apply_action(&spec, ability).unwrap();
        assert_eq!(st.ability_group_used(actor), 1 << 31);
        assert!(!st.legal_actions(&spec).as_slice().contains(&ability));
        assert_opp_noninterference(&st, &spec, actor);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_switch_trigger_consumed_only_on_acceptance_follows_copy() {
        let mut spec = expansion_spec(vec![Instr::Draw { seat: RelSeat::Actor, count: 1 }]);
        spec.card_defs[1].trigger = Some(TriggerDef {
            kind: TriggerKind::OnMoveBenchToActive, optional: true, named_group_bit: None, program: ProgramId(0)
        });
        let mut st = ready_main_state(&spec, 3);
        let seat = Seat::P0;
        let slot = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        for decision in [0, 1] {
            st.switch_in_play(&spec, seat, slot);
            st.finish_vm_or_triggers(&spec, VmContext::Main);
            assert_eq!(st.header.prompt_kind, PromptKind::VmConfirmTrigger as u8);
            assert_opp_noninterference(&st, &spec, seat.opponent());
            st.apply_action(&spec, Action::ChooseCount {count: decision}).unwrap();
            st.switch_in_play(&spec, seat, slot);
        }
        st.switch_in_play(&spec, seat, slot);
        st.finish_vm_or_triggers(&spec, VmContext::Main);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[hand_pile(seat)].len, 1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_previous_turn_ko_traits_and_attack_cause() {
        for from_damage in [false, true] {
            let spec = expansion_spec(vec![]);
            let mut st = ready_main_state(&spec, 3);
            move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            if from_damage {
                st.deal_attack_damage(&spec, Seat::P0, 9, 200, false);
            } else {
                st.add_slot_damage(&spec, 9, 200);
            }
            st.resolve_knockouts(&spec, KoWindow::Main, ResumeTag::AfterMainPromote);
            st.apply_action(&spec, Action::ChooseSlot {slot: 10}).unwrap();
            st.apply_action(&spec, Action::EndTurn).unwrap();
            let condition = |state: &MatchState, cond| state.eval_condition(&spec, Seat::P1, None, 0, cond);
            assert!(condition(&st, Condition::OppKoLastTurnWithTrait(1 << 27)));
            assert!(!condition(&st, Condition::OppKoLastTurnWithTrait(1 << 3)));
            assert_eq!(condition(&st, Condition::OppAttackDamageKoLastTurn), from_damage);
            assert_eq!(condition(&st, Condition::OppAttackDamageKoLastTurnWithTrait(1 << 27)), from_damage);
            st.apply_action(&spec, Action::EndTurn).unwrap();
            assert!(!condition(&st, Condition::OppKoLastTurnWithTrait(u32::MAX)));
            st.verify_invariants().unwrap();
            assert_opp_noninterference(&st, &spec, Seat::P1);
        }
    }

    #[test]
    fn m7b_simultaneous_knockouts_keep_traits_paired_with_their_cause() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[1].trait_mask = 1 << 12;
        let mut state = ready_main_state(&spec, 3);
        let target = move_def_deck_to_bench(&mut state, &spec, Seat::P1, CardDefId(1));
        state.deal_attack_damage(&spec, Seat::P0, target, 180, false);
        state.add_slot_damage(&spec, 9, 200);
        state.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterMainPromote);
        let history = state.settled_main_history();
        assert_eq!(history.ko_traits[1], (1 << 27) | (1 << 12));
        assert_eq!(history.ko_attack_traits[1], 1 << 12);
        assert!(history.ko_by_attack[1]);
        state.verify_invariants().unwrap();
        for viewer in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(&state, &spec, viewer);
        }
    }

    #[test]
    fn m7b_replace_prizes_shuffle_only_prizes_then_end_turn() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck, Instr::EndTurnAfterEffect]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let prizes = st.piles[prize_pile(seat)].len;
        let deck = st.piles[deck_pile(seat)].len;
        let first = st.piles[deck_pile(seat)].head;
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_opp_noninterference(&st, &spec, seat.opponent());
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.piles[prize_pile(seat)].head, first);
        assert_eq!(st.piles[prize_pile(seat)].len, prizes);
        assert_eq!(st.piles[deck_pile(seat)].len, deck);
        assert_eq!(st.active_seat(), seat.opponent());
        st.verify_invariants().unwrap();
        for viewer in [seat, seat.opponent()] { assert_opp_noninterference(&st, &spec, viewer); }
    }

    #[test]
    fn m7b_copy_opposing_trait_attack_and_heal_excluding_source_copy() {
        let mut spec = expansion_spec(vec![Instr::CopyOppActiveAttackIfTera]);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, 0);
        spec.card_defs[0].is_tera = true;
        spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 70;
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[9].damage, 70);
        let mut spec = expansion_spec(vec![Instr::HealActivePerDiscardedCopy { base: 30, per_copy: 30 }]);
        spec.card_defs[5].species_id = spec.card_defs[3].species_id;
        spec.card_defs[3].trainer_kind = Some(TrainerKind::Item);
        spec.card_defs[3].trainer_program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(5));
        st.board[0].damage = 90;
        st.apply_action(&spec, Action::PlayTrainer {def_id: CardDefId(3)}).unwrap();
        assert_eq!(st.board[0].damage, 30);
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P1);
    }

    #[test]
    fn compound_filters_and_disjunctive_legality() {
        let mut spec = expansion_spec(vec![]);
        let seat = Seat::P0;
        let slot = active_slot(seat);
        let mut st = ready_main_state(&spec, 3);
        spec.card_defs[0].has_rule_box = true;
        spec.card_defs[1].is_tera = true;
        let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        for (filter, yes, no) in [
            (CardFilter::BasicEnergyOfElement(Element::Fire), 2, 4),
            (
                CardFilter::BasicCreatureOrBasicEnergyOfElement(Element::Fire),
                0,
                1,
            ),
            (CardFilter::RuleBoxCreature, 0, 1),
            (CardFilter::Tool, 5, 3),
            (CardFilter::Stadium, 3, 5),
            (CardFilter::HasTrait(1 << 27), 0, 1),
            (CardFilter::SameSpeciesAsSource, 0, 1),
        ] {
            assert!(spec.card_defs[yes].matches_filter_from(filter, Some(11)));
            assert!(!spec.card_defs[no].matches_filter_from(filter, Some(11)));
            let (tag, data) = crate::engine::encode_filter(filter);
            assert_eq!(crate::engine::decode_filter(tag, data), filter);
        }
        assert!(
            spec.card_defs[2].matches_filter(CardFilter::BasicCreatureOrBasicEnergyOfElement(
                Element::Fire
            ))
        );
        for (filter, yes, no) in [
            (BoardFilter::RuleBox, slot, bench),
            (BoardFilter::HasSpecies(12), bench, slot),
            (BoardFilter::HasTrait(1 << 27), slot, bench),
            (BoardFilter::Tera, bench, slot),
            (BoardFilter::BenchAndNonRuleBox, bench, slot),
            (BoardFilter::BenchOfElement(Element::Water), bench, slot),
        ] {
            assert!(st.slot_matches_board_filter(&spec, yes, filter));
            assert!(!st.slot_matches_board_filter(&spec, no, filter));
        }
        spec.programs[0].any_preconditions =
            vec![Condition::HostHasSpecialCondition, Condition::StadiumInPlay];
        assert!(!st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
        st.board[slot].special_conditions = COND_POISONED;
        assert!(st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
        spec.programs[0]
            .preconditions
            .push(Condition::BoardCountAtLeast {
                seat: RelSeat::Actor,
                filter: BoardFilter::RuleBox,
                min: 2,
            });
        assert!(!st.eval_program_preconditions(&spec, seat, Some(slot), None, ProgramId(0)));
        assert!(st.eval_condition(&spec, seat, Some(slot), 2, Condition::LastCountAtLeast(2)));
        assert!(st.eval_condition(&spec, seat, None, 0, Condition::OppActiveHasRuleBox));
        let stadium = take_from_deck(&mut st, &spec, seat, 3);
        st.play_stadium(&spec, seat, stadium);
        assert!(st.eval_condition(&spec, seat, None, 0, Condition::StadiumInPlay));
    }

    #[test]
    fn counted_flips_resume_draw_heal_and_damage() {
        let spec = expansion_spec(vec![
            Instr::FlipCoinsUntilTails,
            Instr::DrawPerLastCount { per_card: 2 },
            Instr::HealActivePerLastCount { per_card: 10 },
            Instr::DealScaledDamage {
                base: 5,
                per_unit: 15,
                scale: DamageScale::LastCount,
                ignore_defender_effects: false,
            },
        ]);
        for heads in 0..=3 {
            let mut st = ready_main_state(&spec, 3);
            st.board[0].damage = 60;
            run_main_program(&mut st, &spec);
            for _ in 0..heads {
                st.apply_chance(&spec, 1).unwrap();
            }
            let mut copy = st.snapshot();
            st.apply_chance(&spec, 0).unwrap();
            copy.apply_chance(&spec, 0).unwrap();
            assert_eq!(
                st.canonical_hash(&spec, true),
                copy.canonical_hash(&spec, true)
            );
            assert_eq!(st.piles[hand_pile(Seat::P0)].len, 2 * heads);
            assert_eq!(st.board[0].damage, 60 - 10 * u16::from(heads));
            assert_eq!(
                st.board[active_slot(Seat::P1)].damage,
                5 + 15 * u16::from(heads)
            );
        }
    }

    #[test]
    fn mode_destinations_top_deck_privacy_and_rest_disposition() {
        for dest in [
            TopDeckRest::Bottom,
            TopDeckRest::Discard,
            TopDeckRest::ShuffleIntoDeck,
        ] {
            let spec = expansion_spec(vec![
                Instr::ChooseMode {
                    count: 2,
                    jump_targets: [1, 3, 0],
                    mode_conds: [None; 3],
                },
                Instr::SelfKoHost,
                Instr::Halt,
                Instr::TopDeckPick {
                    look: 3,
                    min: 1,
                    max: 2,
                    filter: CardFilter::Any,
                    rest_dest: dest,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                },
            ]);
            let actor = Seat::P0;
            let mut st = ready_main_state(&spec, 3);
            run_main_program(&mut st, &spec);
            assert_eq!(st.legal_actions(&spec).len(), 2);
            st.apply_action(&spec, Action::ChooseCount { count: 1 })
                .unwrap();
            let opponent = actor.opponent();
            let copy = st.clone_with_permuted_hidden(&spec, opponent, 90);
            assert_eq!(
                st.player_view(&spec, opponent),
                copy.player_view(&spec, opponent)
            );
            assert!(!st.legal_actions(&spec).contains(&Action::Done));
            st.apply_action(
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(2),
                },
            )
            .unwrap();
            st.apply_action(&spec, Action::Done).unwrap();
            if dest == TopDeckRest::ShuffleIntoDeck {
                st.apply_chance(&spec, 0).unwrap();
            }
            assert_eq!(st.piles[hand_pile(actor)].len, 1);
            assert_eq!(
                st.piles[discard_pile(actor)].len,
                if dest == TopDeckRest::Discard { 2 } else { 0 }
            );
            assert_eq!(st.piles[reveal_pile(actor)].len, 0);
            if dest == TopDeckRest::Bottom {
                let tail = CardId(st.piles[deck_pile(actor)].tail);
                assert_eq!(spec.def_id_of(tail), CardDefId(2));
                assert_eq!(st.cards[tail.0 as usize].reveal_mask, reveal_bit_for(actor));
            }
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn multi_attach_then_move_energy_chooses_source_card_and_recipient() {
        let spec = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::BasicEnergyOfElement(Element::Fire),
                min: 2,
                max: 2,
                distinct_elements: false,
                dest: PickDest::AttachToChosenActorSlots,
                reveal_public: true,
            },
            Instr::MoveAttachedEnergy { basic_only: true },
            Instr::MoveOppActiveEnergyToBench,
        ]);
        let own = Seat::P0;
        let opp = Seat::P1;
        let mut st = ready_main_state(&spec, 3);
        let a = move_def_deck_to_bench(&mut st, &spec, own, CardDefId(1));
        let b = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
        let energy = take_from_deck(&mut st, &spec, opp, 4);
        st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
        run_main_program(&mut st, &spec);
        for slot in [a, active_slot(own)] {
            st.apply_action(
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(2),
                },
            )
            .unwrap();
            st.apply_action(&spec, Action::ChooseSlot { slot: slot as u8 })
                .unwrap();
        }
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: a as u8 })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(4),
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 })
            .unwrap();
        assert_eq!(st.attachments(a).count(), 2);
        assert_eq!(st.attachments(b).collect::<Vec<_>>(), vec![energy]);
        assert_eq!(st.attachments(0).count(), 0);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn stadium_activation_preconditions_reset_and_self_ko_prizes() {
        let mut spec = expansion_spec(vec![Instr::SelfKoHost]);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let card = take_from_deck(&mut st, &spec, actor, 3);
        let mut ability = AbilityDef {
            is_self_ko: false,
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            effect: SimpleEffect::Draw { count: 1 },
            program: None,
        };
        spec.card_defs[3].stadium_ability = Some(ability);
        st.play_stadium(&spec, actor, card);
        let use_stadium = Action::USE_STADIUM_ABILITY;
        st.apply_action(&spec, use_stadium).unwrap();
        assert!(!st.legal_actions(&spec).contains(&use_stadium));
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert!(st.legal_actions(&spec).contains(&use_stadium));
        st.apply_action(&spec, Action::EndTurn).unwrap();
        assert!(st.legal_actions(&spec).contains(&use_stadium));
        ability.is_self_ko = true;
        ability.program = Some(ProgramId(0));
        spec.card_defs[0].ability = Some(ability);
        spec.card_defs[0].prize_value = 3;
        move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
        spec.card_defs[1].passive = PassiveEffect::LockSelfKoAbilities;
        let use_host = Action::UseAbility { slot: 0 };
        assert!(!st.legal_actions(&spec).contains(&use_host));
        spec.card_defs[1].passive = PassiveEffect::None;
        spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::HasSpecies(11),
        };
        assert!(!st.legal_actions(&spec).contains(&use_host));
        st.discard_stadium(&spec);
        st.apply_action(&spec, use_host).unwrap();
        assert_eq!(st.piles[prize_pile(Seat::P1)].len, 0);
        assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P1)));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn wildcard_units_pay_one_requirement_each_and_retreat_by_units() {
        use crate::spec::EnergyProvision;
        let mut spec = expansion_spec(vec![]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let energy = take_from_deck(&mut st, &spec, seat, 4);
        st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
        let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        let attack = Action::Attack { attack_idx: 0 };
        let retreat = Action::Retreat {
            bench_slot: bench as u8,
        };
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
            EnergyCost::dual(Element::Fire, 1, Element::Water, 1, 0);
        spec.card_defs[0].retreat_cost = 2;
        for (provision, stage, legal) in [
            (EnergyProvision::AnyElement(1), Stage::Basic, false),
            (EnergyProvision::AnyElement(2), Stage::Basic, true),
            (EnergyProvision::Stage2AnyDual, Stage::Basic, false),
            (EnergyProvision::Stage2AnyDual, Stage::Stage2, true),
        ] {
            spec.card_defs[4].energy_provision = provision;
            spec.card_defs[0].stage = Some(stage);
            assert_eq!(st.legal_actions(&spec).contains(&attack), legal);
            assert_eq!(st.legal_actions(&spec).contains(&retreat), legal);
            assert_eq!(
                st.eval_condition(
                    &spec,
                    seat,
                    Some(0),
                    0,
                    Condition::HostHasEnergy(Element::Water)
                ),
                legal || provision == EnergyProvision::AnyElement(1)
            );
        }
        st.apply_action(&spec, retreat).unwrap();
        assert_eq!(st.piles[discard_pile(seat)].len, 1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn shield_and_boost_damage_order_and_energy_reaction() {
        let mut spec = expansion_spec(vec![
            Instr::AddTurnDamageBoost {
                attacker_filter: BoardFilter::Basic,
                defender_filter: BoardFilter::HasElement(Element::Water),
                amount: 15,
            },
            Instr::DealScaledDamage {
                base: 10,
                per_unit: 5,
                scale: DamageScale::BoardCount(RelSeat::Actor, BoardFilter::Any),
                ignore_defender_effects: false,
            },
            Instr::DealScaledDamage {
                base: 10,
                per_unit: 5,
                scale: DamageScale::ZoneCount(
                    RelSeat::Actor,
                    PickZone::Discard,
                    CardFilter::BasicEnergy,
                ),
                ignore_defender_effects: true,
            },
        ]);
        let a = Seat::P0;
        let b = Seat::P1;
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, b, CardDefId(1));
        st.swap_active_with_bench(b, bench);
        let target = active_slot(b);
        let energy = take_from_deck(&mut st, &spec, b, 4);
        st.attach_card_to_slot(target, energy, Zone::AttachedEnergy);
        let tool = take_from_deck(&mut st, &spec, a, 5);
        st.attach_card_to_slot(0, tool, Zone::AttachedTool);
        move_def_deck_to_discard(&mut st, &spec, a, CardDefId(2));
        spec.card_defs[0].has_rule_box = true;
        spec.card_defs[0].passive = PassiveEffect::WeaknessOverrideTo {
            target_element: Element::Water,
            new_weakness: Element::Fire,
        };
        spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppRuleBox;
        spec.card_defs[5].passive = PassiveEffect::ActiveDamageBoostWhileCondition {
            cond: Condition::HostHasSpecialCondition,
            amount: 10,
        };
        st.board[0].special_conditions = COND_POISONED;
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PlaceCountersOnSeatActive {
                    seat: RelSeat::Opponent,
                    counters: 2,
                },
                Instr::Halt,
            ],
        ));
        spec.card_defs[4].trigger = Some(TriggerDef {
            kind: TriggerKind::OnActiveDamagedByOppAttack,
            optional: false,
            named_group_bit: None,
            program: ProgramId(1),
        });
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[target].damage, 80);
        assert_eq!(st.board[0].damage, 20);
        spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppWithAbility;
        st.apply_active_attack_damage(&spec, a, 10);
        assert_eq!(st.board[target].damage, 80);
        spec.card_defs[0].passive = PassiveEffect::None;
        st.apply_active_attack_damage(&spec, a, 10);
        assert_eq!(st.board[target].damage, 115);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn attached_hp_retreat_and_stadium_condition_continuous_effects() {
        let mut spec = expansion_spec(vec![]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let tool = take_from_deck(&mut st, &spec, seat, 5);
        let energy = take_from_deck(&mut st, &spec, seat, 4);
        let stadium = take_from_deck(&mut st, &spec, seat, 3);
        spec.card_defs[5].passive = PassiveEffect::MaxHpBonus { amount: 80 };
        spec.card_defs[4].passive = PassiveEffect::MaxHpBonusIfElement {
            element: Element::Fire,
            amount: 20,
        };
        st.attach_card_to_slot(0, tool, Zone::AttachedTool);
        st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
        assert_eq!(st.effective_hp(&spec, 0), 300);
        spec.card_defs[3].passive = PassiveEffect::DisableAllToolsStadium;
        st.play_stadium(&spec, seat, stadium);
        assert_eq!(st.effective_hp(&spec, 0), 220);
        spec.card_defs[0].stage = Some(Stage::Stage2);
        spec.card_defs[3].passive = PassiveEffect::Stage2HpModifierStadium { delta: -30 };
        assert_eq!(st.effective_hp(&spec, 0), 270);
        spec.card_defs[3].passive = PassiveEffect::ZeroRetreatForBoardFilter {
            filter: BoardFilter::Stage2,
            both_players: true,
        };
        assert_eq!(st.effective_retreat_cost(&spec, 0), 0);
        assert_eq!(st.effective_retreat_cost(&spec, active_slot(Seat::P1)), 0);
        spec.card_defs[3].passive = PassiveEffect::ZeroRetreatForBoardFilter {
            filter: BoardFilter::Stage2,
            both_players: false,
        };
        assert_eq!(st.effective_retreat_cost(&spec, active_slot(Seat::P1)), 1);
        st.discard_stadium(&spec);
        let cid = st.pop_pile_front(discard_pile(seat)).unwrap();
        st.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
        spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;
        st.board[0].special_conditions = COND_CONFUSED;
        st.apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(3),
            },
        )
        .unwrap();
        assert_eq!(st.board[0].special_conditions, 0);
        st.apply_special_condition(&spec, 0, COND_POISONED);
        st.apply_special_condition(&spec, active_slot(Seat::P1), COND_POISONED);
        assert_eq!(st.board[0].special_conditions, 0);
        assert_eq!(
            st.board[active_slot(Seat::P1)].special_conditions,
            COND_POISONED
        );
    }

    #[test]
    fn expanded_bench_contracts_by_owner_choice_and_preserves_attachments() {
        let mut spec = expansion_spec(vec![Instr::DiscardStadium]);
        spec.format.bench_limit = 1;
        spec.card_defs[0].is_tera = true;
        spec.card_defs[3].passive = PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 };
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let other = seat.opponent();
        let card = take_from_deck(&mut st, &spec, other, 3);
        st.play_stadium(&spec, other, card);
        st.advance(&spec);
        assert_eq!(st.header.bench_limit, [8, 8]);
        let first = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        let second = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        let rival_bench = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
        move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
        let energy = take_from_deck(&mut st, &spec, seat, 4);
        st.attach_card_to_slot(second, energy, Zone::AttachedEnergy);
        run_main_program(&mut st, &spec);
        st.advance(&spec);
        assert_eq!(st.header.prompt_kind, PromptKind::DiscardExcessBench as u8);
        assert_eq!(st.chooser(), other);
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: rival_bench as u8,
            },
        )
        .unwrap();
        assert_eq!(st.chooser(), seat);
        st.apply_action(&spec, Action::ChooseSlot { slot: first as u8 })
            .unwrap();
        assert_eq!(st.header.bench_limit, [1, 1]);
        assert_eq!(st.attachments(first).next(), Some(energy));
        assert_eq!(st.piles[discard_pile(seat)].len, 1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn same_turn_evolution_then_devolution_preserves_damage_and_energy() {
        let mut spec = expansion_spec(vec![Instr::DevolveOwnSlot {
            element: Some(Element::Fire),
        }]);
        let actor = Seat::P0;
        spec.card_defs[3].passive = PassiveEffect::AllowSameTurnEvolution {
            element: Element::Fire,
        };
        let mut st = ready_main_state(&spec, 3);
        let stadium = take_from_deck(&mut st, &spec, actor, 3);
        st.play_stadium(&spec, actor, stadium);
        move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(6));
        st.board[0].turn_entered = 3;
        let energy = take_from_deck(&mut st, &spec, actor, 4);
        st.attach_card_to_slot(0, energy, Zone::AttachedEnergy);
        st.board[0].damage = 30;
        let evolve = Action::Evolve {
            def_id: CardDefId(6),
            slot: 0,
        };
        spec.card_defs[6].element = Element::Water;
        assert!(!st.legal_actions(&spec).contains(&evolve));
        spec.card_defs[6].element = Element::Fire;
        st.apply_action(&spec, evolve).unwrap();
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 })
            .unwrap();
        assert_eq!(spec.def_id_of(CardId(st.board[0].root_card)), CardDefId(0));
        assert_eq!(st.board[0].damage, 30);
        assert_eq!(st.attachments(0).next(), Some(energy));
        assert_eq!(
            st.debug_pile_card_defs(&spec, hand_pile(actor)),
            vec![CardDefId(6)]
        );
        st.verify_invariants().unwrap();
    }

    #[test]
    fn attack_damage_knockout_consumes_prize_reduction_once() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[1].prize_value = 2;
        spec.card_defs[4].passive = PassiveEffect::ReducePrizeTakenByOneOncePerGame;
        let actor = Seat::P0;
        let opp = Seat::P1;
        let mut st = ready_main_state(&spec, 3);
        let benched = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
        st.swap_active_with_bench(opp, benched);
        let energy = take_from_deck(&mut st, &spec, opp, 4);
        st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
        let mut no_damage = st.snapshot();
        no_damage.board[active_slot(opp)].damage = 180;
        no_damage.resolve_knockouts(&spec, KoWindow::Main, ResumeTag::AfterMainPromote);
        assert_eq!(no_damage.piles[prize_pile(actor)].len, 0);
        let mut spent = st.snapshot();
        spent.header.flags[opp as usize] |= crate::state::PRIZE_REDUCTION_USED;
        spent.apply_active_attack_damage(&spec, actor, 200);
        spent.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterAttack);
        assert_eq!(spent.piles[prize_pile(actor)].len, 0);
        st.apply_active_attack_damage(&spec, actor, 200);
        st.resolve_knockouts(&spec, KoWindow::Attack, ResumeTag::AfterAttack);
        assert_eq!(st.piles[prize_pile(actor)].len, 1);
        assert_ne!(
            st.header.flags[opp as usize] & crate::state::PRIZE_REDUCTION_USED,
            0
        );
    }

    #[test]
    fn locks_follow_the_host_and_gate_the_specific_attack_or_retreat() {
        let actor = Seat::P0;
        let opp = actor.opponent();
        for kind in [
            HostLockKind::CantAttack,
            HostLockKind::CantUseAttackSlot,
            HostLockKind::CantRetreatOppActive,
            HostLockKind::PreventDamageAndEffects,
        ] {
            let mut spec = expansion_spec(vec![Instr::ApplyHostLock {
                kind,
                turns_ahead: 3,
            }]);
            let mut st = ready_main_state(&spec, 3);
            spec.card_defs[0].attacks[1] = spec.card_defs[0].attacks[0];
            spec.card_defs[0].attacks[1].as_mut().unwrap().program = Some(ProgramId(0));
            spec.card_defs[0].retreat_cost = 0;
            let bench = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
            st.apply_action(&spec, Action::Attack { attack_idx: 1 })
                .unwrap();
            assert_eq!(st.active_seat(), opp);
            if kind == HostLockKind::PreventDamageAndEffects {
                assert!(st.attack_effect_shield(&spec, 0));
                st.apply_active_attack_damage(&spec, opp, 20);
                assert_eq!(st.board[0].damage, 0);
            }
            if kind == HostLockKind::CantRetreatOppActive {
                assert!(!st.legal_actions(&spec).contains(&Action::Retreat {
                    bench_slot: bench as u8
                }));
                st.swap_active_with_bench(opp, bench);
                assert!(!st.has_lasting_effect(
                    EffectKind::CantRetreat,
                    opp,
                    st.board[active_slot(opp)].incarnation
                ));
            }
            st.apply_action(&spec, Action::EndTurn).unwrap();
            assert_eq!(
                st.legal_actions(&spec)
                    .contains(&Action::Attack { attack_idx: 1 }),
                !matches!(
                    kind,
                    HostLockKind::CantAttack | HostLockKind::CantUseAttackSlot
                )
            );
            assert_eq!(
                st.legal_actions(&spec)
                    .contains(&Action::Attack { attack_idx: 0 }),
                kind != HostLockKind::CantAttack
            );
            st.apply_action(&spec, Action::EndTurn).unwrap();
            assert_eq!(st.header.effect_len, 0);
        }
    }

    #[test]
    fn attack_counter_shields_do_not_block_damage_or_friendly_effects() {
        let actor = Seat::P0;
        let opp = actor.opponent();
        let mut spec = expansion_spec(vec![
            Instr::PlaceCountersOnChosenOppSlot { counters: 4 },
            Instr::PlaceCountersOnSeatActive {
                seat: RelSeat::Opponent,
                counters: 2,
            },
            Instr::DealActiveDamage { base: 10 },
        ]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
        spec.card_defs[3].passive = PassiveEffect::PreventBenchCountersStadium;
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, opp, CardDefId(1));
        let energy = take_from_deck(&mut st, &spec, opp, 4);
        st.attach_card_to_slot(active_slot(opp), energy, Zone::AttachedEnergy);
        let stadium = take_from_deck(&mut st, &spec, actor, 3);
        st.play_stadium(&spec, actor, stadium);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 })
            .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();
        assert_eq!(st.board[bench].damage, 0);
        assert_eq!(st.board[active_slot(opp)].damage, 10);
        st.discard_stadium(&spec);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
            .unwrap();
        assert_eq!(st.board[bench].damage, 40);
        assert_eq!(st.board[active_slot(opp)].damage, 40);
    }

    #[test]
    fn counter_movement_blocked_from_either_side() {
        let mut spec = expansion_spec(vec![Instr::MoveDamageCounters { max_counters: 3 }]);
        spec.card_defs[1].passive = PassiveEffect::BlockDamageCounterMovement;
        for seat in [Seat::P0, Seat::P1] {
            let mut st = ready_main_state(&spec, 3);
            let _ = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
            st.board[0].damage = 30;
            run_main_program(&mut st, &spec);
            assert_eq!(st.phase(), Phase::Main);
            assert_eq!(st.board[0].damage, 30);
            assert_eq!(st.board[active_slot(Seat::P1)].damage, 0);
        }
    }

    #[test]
    fn filtered_attachment_offers_only_matching_slots_and_keeps_held_energy_private() {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::AttachToMatchingActorSlots(BoardFilter::BenchOfElement(Element::Water)),
            reveal_public: false,
        }]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        run_main_program(&mut st, &spec);
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        )
        .unwrap();
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::ChooseSlot { slot: bench as u8 }]
        );
        let view = st.player_view(&spec, Seat::P1);
        for seed in 0..20 {
            let mut copy = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert_eq!(view, copy.player_view(&spec, Seat::P1));
            copy.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 })
                .unwrap();
            copy.verify_invariants().unwrap();
        }
    }

    #[test]
    fn raw_program_admission_validates_mode_paths_and_private_reads() {
        let baseline = expansion_spec(vec![]);
        let deck = [CardDefId(0); 14];
        let admit = |p| {
            MatchSpec::with_programs(
                baseline.format,
                baseline.card_defs.clone(),
                vec![p],
                &deck,
                &deck,
            )
        };
        for target in [0, 7] {
            assert!(
                admit(CompiledProgram::from_instrs(
                    vec![],
                    vec![
                        Instr::ChooseMode {
                            count: 3,
                            jump_targets: [1, 1, target],
                            mode_conds: [None; 3],
                        },
                        Instr::Halt
                    ]
                ))
                .is_err()
            );
        }
        assert!(
            admit(CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::ChooseMode {
                        count: 2,
                        jump_targets: [1, 3, 0],
                        mode_conds: [None; 3],
                    },
                    Instr::RevealOppHand { active: true },
                    Instr::Jump { target_pc: 4 },
                    Instr::Noop,
                    Instr::Halt,
                ]
            ))
            .is_err()
        );
        let mut p = CompiledProgram::from_instrs(vec![], vec![Instr::Halt]);
        p.any_preconditions = vec![Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: PickZone::Hand,
            filter: CardFilter::AnyEnergy,
            min: 1,
        }];
        assert!(admit(p).is_err());
        assert!(
            admit(CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::DealScaledDamage {
                        base: 0,
                        per_unit: 1,
                        scale: DamageScale::ZoneCount(
                            RelSeat::Opponent,
                            PickZone::Deck,
                            CardFilter::AnyEnergy
                        ),
                        ignore_defender_effects: false
                    },
                    Instr::Halt
                ]
            ))
            .is_err()
        );
        assert!(
            admit(CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::TopDeckPick {
                        look: 2,
                        min: 2,
                        max: 1,
                        filter: CardFilter::Any,
                        rest_dest: TopDeckRest::Bottom,
                        reveal_public: false,
                        dest: PickDest::ActorHand,
                    },
                    Instr::Halt
                ]
            ))
            .is_err()
        );
    }

    #[test]
    fn same_species_predicate_uses_the_program_source() {
        let cond = Condition::HasZoneMatching {
            seat: RelSeat::Actor,
            zone: PickZone::Deck,
            filter: CardFilter::SameSpeciesAsSource,
            min: 1,
        };
        let mut spec = expansion_spec(vec![
            Instr::JumpIf { cond, target_pc: 2 },
            Instr::Halt,
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
        ]);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        spec.programs[0].any_preconditions = vec![cond];
        spec.card_defs[3].stadium_ability = Some(AbilityDef {
            program: Some(ProgramId(0)),
            ..AbilityDef::new(SimpleEffect::Draw { count: 1 })
        });
        let stadium = take_from_deck(&mut st, &spec, actor, 3);
        st.play_stadium(&spec, actor, stadium);
        assert!(
            !st.legal_actions(&spec)
                .contains(&Action::USE_STADIUM_ABILITY)
        );
        spec.card_defs[5].species_id = spec.card_defs[3].species_id;
        assert!(
            st.legal_actions(&spec)
                .contains(&Action::USE_STADIUM_ABILITY)
        );
        st.apply_action(&spec, Action::USE_STADIUM_ABILITY).unwrap();
        assert_eq!(st.piles[hand_pile(actor)].len, 1);
    }

    #[test]
    fn match_state_layout_preserved_with_vm() {
        assert_eq!(size_of::<Header64>(), 64);
        assert_eq!(size_of::<Pile4>(), 4);
        assert_eq!(size_of::<InPlay16>(), 16);
        assert_eq!(size_of::<Frame32>(), 32);
        assert_eq!(align_of::<MatchState>(), 64);
        assert_eq!(size_of::<MatchState>(), 2_816);
    }

    #[test]
    fn pick_from_zone_distinct_elements_split_hand_and_attach_plus_resume_parity() {
        // Program 0: Pick up to 2 Basic Energy of distinct elements from Deck -> SplitHandAndAttach, ShuffleDeck.
        let prog0 = CompiledProgram::from_instrs(
            vec![Condition::DeckNonEmpty(RelSeat::Actor)],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::BasicEnergy,
                    min: 0,
                    max: 2,
                    distinct_elements: true,
                    dest: PickDest::SplitHandAndAttach,
                    reveal_public: true,
                },
                Instr::ShuffleDeck {
                    seat: RelSeat::Actor,
                },
                Instr::Halt,
            ],
        );

        let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let e_fire = CardDef::basic_energy(CardDefId(1), 10, Element::Fire);
        let e_water = CardDef::basic_energy(CardDefId(2), 11, Element::Water);
        let split_supp = trainer_card(3, 20, TrainerKind::Supporter, Some(ProgramId(0)));

        let defs = vec![basic, e_fire, e_water, split_supp];
        let deck = [
            CardDefId(0), // active
            CardDefId(0), // prize
            CardDefId(0), // prize
            CardDefId(3), // supporter
            CardDefId(1), // fire energy
            CardDefId(1), // duplicate fire energy
            CardDefId(2), // water energy
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(test_format(), defs, vec![prog0], &deck, &deck)
            .expect("valid spec");
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        let bench_s = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));

        // Play supporter -> suspends at VmChooseCardDef with own deck revealed to P0!
        let step = st
            .apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .expect("play supporter");
        assert_eq!(step, StepOutcome::Decision { chooser: Seat::P0 });
        st.verify_invariants().unwrap();

        let p0_view = st.player_view(&spec, Seat::P0);
        assert!(!p0_view.own_revealed.is_empty());
        assert!(p0_view.legal_actions.contains(&Action::ChooseCardDef { def_id: CardDefId(1) }));
        assert!(p0_view.legal_actions.contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
        assert!(p0_view.legal_actions.contains(&Action::Done));

        // Clone/resume parity at mid-program suspension point!
        let mut cloned = st.snapshot();

        // Pick #1: Fire energy -> goes to Hand.
        for s in [&mut st, &mut cloned] {
            let out = s
                .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(1) })
                .expect("pick fire");
            assert_eq!(out, StepOutcome::Decision { chooser: Seat::P0 });
            for seed in 0..16 {
                let world = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                assert_eq!(
                    world.player_view(&spec, Seat::P1).opp_revealed_hand,
                    [CardDefId(1)]
                );
            }
            // Distinct elements: Fire is now excluded even though another Fire copy is in deck!
            let legal = s.legal_actions(&spec);
            assert!(!legal.contains(&Action::ChooseCardDef { def_id: CardDefId(1) }));
            assert!(legal.contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
            assert!(legal.contains(&Action::Done));
            // Pick #2: Water energy -> prompts for board slot to attach to!
            let out2 = s
                .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .expect("pick water");
            assert_eq!(out2, StepOutcome::Decision { chooser: Seat::P0 });
            s.verify_invariants().unwrap();
            let slot_legal = s.legal_actions(&spec);
            assert!(slot_legal.contains(&Action::ChooseSlot {
                slot: active_slot(Seat::P0) as u8
            }));
            assert!(slot_legal.contains(&Action::ChooseSlot {
                slot: bench_s as u8
            }));
            // Attach to bench slot -> suspends at ShuffleDeck chance node!
            let out3 = s
                .apply_action(
                    &spec,
                    Action::ChooseSlot {
                        slot: bench_s as u8,
                    },
                )
                .expect("attach to bench");
            assert!(matches!(
                out3,
                StepOutcome::Chance {
                    spec: ChanceSpec::MacroShuffle { seat: Seat::P0, .. },
                    outcomes: 1
                }
            ));
            let (_, out4) = s.sample_chance(&spec).expect("shuffle");
            assert_eq!(out4, StepOutcome::Decision { chooser: Seat::P0 });
            assert_eq!(s.phase(), Phase::Main);
            s.verify_invariants().unwrap();
        }

        // Exact clone/resume parity!
        assert_eq!(st, cloned);
        assert_eq!(st.canonical_hash(&spec, true), cloned.canonical_hash(&spec, true));
        // Fire in hand, Water attached to bench_s, 2 SearchReveal public events!
        let v = st.player_view(&spec, Seat::P0);
        assert!(v.own_hand.contains(&CardDefId(1)));
        assert_eq!(
            v.board[bench_s].as_ref().unwrap().attached_energy,
            vec![CardDefId(2)]
        );
        assert_eq!(v.public_events.len(), 2);
    }

    #[test]
    fn pick_from_zone_discard_exact_min_clamping_and_attach_to_selected_slot() {
        // Program 0: Recover exact 5 creatures from Discard into Deck (clamped to available 3!), then ShuffleDeck.
        let prog_recover = CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Discard,
                filter: CardFilter::AnyCreature,
                min: 1,
            }],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Discard,
                    filter: CardFilter::AnyCreature,
                    min: 5,
                    max: 5,
                    distinct_elements: false,
                    dest: PickDest::ActorDeck,
                    reveal_public: false,
                },
                Instr::ShuffleDeck {
                    seat: RelSeat::Actor,
                },
                Instr::Halt,
            ],
        );
        // Program 1: Choose own board slot -> attach 1 BasicEnergy from Discard to selected_slot.
        let prog_attach = CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            }],
            vec![
                Instr::ChooseBoardSlot {
                    seat: RelSeat::Actor,
                    filter: BoardFilter::Any,
                },
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Discard,
                    filter: CardFilter::BasicEnergy,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::AttachToSelectedSlot,
                    reveal_public: false,
                },
                Instr::Halt,
            ],
        );

        let c_a = base_creature(0, 1, Stage::Basic, Element::Grass, 60);
        let c_b = base_creature(1, 2, Stage::Basic, Element::Fire, 60);
        let e_fire = CardDef::basic_energy(CardDefId(2), 10, Element::Fire);
        let item_rec = trainer_card(3, 20, TrainerKind::Item, Some(ProgramId(0)));
        let item_att = trainer_card(4, 21, TrainerKind::Item, Some(ProgramId(1)));

        let defs = vec![c_a, c_b, e_fire, item_rec, item_att];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(3),
            CardDefId(4),
            CardDefId(0),
            CardDefId(1),
            CardDefId(1),
            CardDefId(2),
            CardDefId(2),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_recover, prog_attach],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
        // Put exactly 3 creatures + 1 fire energy into P0 discard.
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(0));
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(2));

        let deck_before = st.piles[deck_pile(Seat::P0)].len;
        // Play recovery item: min=5 clamped to 3 available -> Done NOT allowed until all 3 picked!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        for pick_def in [CardDefId(0), CardDefId(1), CardDefId(1)] {
            let legal = st.legal_actions(&spec);
            assert!(!legal.contains(&Action::Done));
            st.apply_action(&spec, Action::ChooseCardDef { def_id: pick_def })
                .unwrap();
        }
        // Automatically transitions to ShuffleDeck after the 3rd pick!
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.sample_chance(&spec).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before + 3);
        st.verify_invariants().unwrap();

        // Play attach-from-discard item: choose active slot -> pick fire energy -> attached!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: active_slot(Seat::P0) as u8,
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(
            st.attached_energy_pool(&spec, active_slot(Seat::P0))[Element::Fire as usize],
            1
        );
        st.verify_invariants().unwrap();
    }

    #[test]
    fn shuffle_hand_to_bottom_deck_preserves_top_and_sets_last_count() {
        // Program 0: ShuffleHandToBottomDeck(Actor); if LastCountPositive -> Draw(Actor, 2), else Halt.
        let prog = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::ShuffleHandToBottomDeck {
                    seat: RelSeat::Actor,
                },
                Instr::JumpIf {
                    cond: Condition::LastCountPositive,
                    target_pc: 3,
                },
                Instr::Halt,
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 2,
                },
                Instr::Halt,
            ],
        );

        let basic = base_creature(0, 1, Stage::Basic, Element::Water, 70);
        let e_water = CardDef::basic_energy(CardDefId(1), 10, Element::Water);
        let e_fire = CardDef::basic_energy(CardDefId(2), 11, Element::Fire);
        let item = trainer_card(3, 20, TrainerKind::Item, Some(ProgramId(0)));
        let defs = vec![basic, e_water, e_fire, item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(3),
            CardDefId(1),
            CardDefId(1),
            CardDefId(2),
            CardDefId(2),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(test_format(), defs, vec![prog], &deck, &deck).unwrap();
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));

        // Record top 2 cards currently on top of P0's deck (should be CardDefId(1), CardDefId(1)).
        let top2_before: Vec<CardDefId> = st
            .debug_pile_card_defs(&spec, deck_pile(Seat::P0))
            .into_iter()
            .take(2)
            .collect();
        assert_eq!(top2_before, vec![CardDefId(1), CardDefId(1)]);

        let out = st
            .apply_action(
                &spec,
                Action::PlayTrainer {
                    def_id: CardDefId(3),
                },
            )
            .unwrap();
        assert_eq!(
            out,
            StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle {
                    seat: Seat::P0,
                    pile_len: 2,
                },
                outcomes: 1,
            }
        );
        st.verify_invariants().unwrap();
        let buffer = shuffle_buf_pile(Seat::P0);
        let original = [st.piles[buffer].head, st.piles[buffer].tail];
        let mut varied = false;
        for seed in 0..16 {
            let mut sample = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            varied |= !original.contains(&sample.piles[buffer].head);
            assert_eq!(
                sample.player_view(&spec, Seat::P1),
                st.player_view(&spec, Seat::P1)
            );
            sample.sample_chance(&spec).unwrap();
            sample.verify_invariants().unwrap();
        }
        assert!(varied);
        st.sample_chance(&spec).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();

        // Top 2 cards were drawn untouched, and the 2 Fire energies moved to the BOTTOM of deck!
        let hand_defs = st.player_view(&spec, Seat::P0).own_hand;
        assert_eq!(hand_defs, vec![CardDefId(1), CardDefId(1)]);
        let deck_after = st.debug_pile_card_defs(&spec, deck_pile(Seat::P0));
        assert_eq!(
            &deck_after[deck_after.len() - 2..],
            &[CardDefId(2), CardDefId(2)]
        );
    }

    #[test]
    fn reveal_opp_hand_cleanup_and_noninterference() {
        // Program 0: RevealOppHand(true) -> PickFromZone(Opp, Hand, Item, 1..=1, ZoneOwnerDiscard) -> RevealOppHand(false) -> Halt.
        let prog = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::PickFromZone {
                    zone_owner: RelSeat::Opponent,
                    src: PickZone::Hand,
                    filter: CardFilter::Item,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::ZoneOwnerDiscard,
                    reveal_public: false,
                },
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );

        let basic = base_creature(0, 1, Stage::Basic, Element::Psychic, 70);
        let peek_item = trainer_card(1, 20, TrainerKind::Item, Some(ProgramId(0)));
        let target_item = trainer_card(2, 21, TrainerKind::Item, None);
        let energy = CardDef::basic_energy(CardDefId(3), 10, Element::Psychic);
        let defs = vec![basic, peek_item, target_item, energy];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(2),
            CardDefId(3),
            CardDefId(3),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(test_format(), defs, vec![prog], &deck, &deck).unwrap();
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(3));

        let mut miss = st.snapshot();
        miss.apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(1),
            },
        )
        .unwrap();
        let view = miss.player_view(&spec, Seat::P0);
        assert_eq!(view.prompt_kind, PromptKind::VmChooseCardDef);
        assert_eq!(view.opp_revealed_hand, vec![CardDefId(3)]);
        assert_eq!(view.legal_actions, vec![Action::Done]);
        miss.apply_action(&spec, Action::Done).unwrap();
        assert!(
            miss.player_view(&spec, Seat::P0)
                .opp_revealed_hand
                .is_empty()
        );

        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(2));
        // Before playing: P0 cannot see P1's hand.
        assert!(st.player_view(&spec, Seat::P0).opp_revealed_hand.is_empty());

        st.apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(1),
            },
        )
        .unwrap();
        assert_eq!(st.phase(), Phase::AwaitPrompt);

        // During prompt: P1's hand is publicly revealed to P0!
        let v_mid = st.player_view(&spec, Seat::P0);
        assert_eq!(v_mid.opp_revealed_hand, vec![CardDefId(2), CardDefId(3)]);
        assert!(!v_mid.legal_actions.contains(&Action::Done));
        // Noninterference holds even while opponent hand is revealed: permuting hidden zones keeps P0's view identical!
        let perm_mid = st.clone_with_permuted_hidden(&spec, Seat::P0, 99);
        assert_eq!(perm_mid.player_view(&spec, Seat::P0), v_mid);

        // Discard P1's target_item -> RevealOppHand(false) runs!
        st.apply_action(
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        )
        .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();

        // After program finishes: P1's remaining hand is hidden again, P1 keeps own reveal bit, target_item in P1 discard!
        let v_after_p0 = st.player_view(&spec, Seat::P0);
        assert!(v_after_p0.opp_revealed_hand.is_empty());
        assert_eq!(v_after_p0.opp_discard, vec![CardDefId(2)]);
        assert_eq!(st.player_view(&spec, Seat::P1).own_hand, vec![CardDefId(3)]);
        // Noninterference after cleanup: permuting hidden zones preserves P0's view!
        let perm_after = st.clone_with_permuted_hidden(&spec, Seat::P0, 123);
        assert_eq!(perm_after.player_view(&spec, Seat::P0), v_after_p0);
    }

    #[test]
    fn move_damage_counters_respects_prevent_bench_counters_stadium() {
        let prog_move = CompiledProgram::from_instrs(
            vec![
                Condition::HostHasEnergy(Element::Darkness),
                Condition::HasBoardMatching {
                    seat: RelSeat::Actor,
                    filter: BoardFilter::Damaged,
                },
            ],
            vec![Instr::MoveDamageCounters { max_counters: 3 }, Instr::Halt],
        );

        let mut mover = base_creature(0, 1, Stage::Basic, Element::Psychic, 110);
        mover.ability = Some(AbilityDef {
            is_self_ko: false,
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            effect: SimpleEffect::Draw { count: 1 },
            program: Some(ProgramId(0)),
        });
        let e_dark = CardDef::basic_energy(CardDefId(1), 10, Element::Darkness);
        let mut shield_stad = trainer_card(2, 20, TrainerKind::Stadium, None);
        shield_stad.passive = PassiveEffect::PreventBenchCountersStadium;
        let defs = vec![mover, e_dark, shield_stad];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(2),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec =
            MatchSpec::with_programs(test_format(), defs, vec![prog_move], &deck, &deck).unwrap();
        let mut st = ready_main_state(&spec, 3);
        let p0_act = active_slot(Seat::P0);
        let p1_act = active_slot(Seat::P1);
        let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));

        // Without Darkness energy, UseAbility is NOT legal.
        st.board[p0_act].damage = 40;
        assert!(
            !st.legal_actions(&spec)
                .contains(&Action::UseAbility { slot: p0_act as u8 })
        );

        // Attach Darkness energy + put PreventBenchCountersStadium in play!
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        st.apply_action(
            &spec,
            Action::AttachEnergy {
                def_id: CardDefId(1),
                slot: p0_act as u8,
            },
        )
        .unwrap();
        st.apply_action(
            &spec,
            Action::PlayTrainer {
                def_id: CardDefId(2),
            },
        )
        .unwrap();

        // Now UseAbility IS legal!
        st.apply_action(&spec, Action::UseAbility { slot: p0_act as u8 })
            .unwrap();
        // Stage 1: pick own damaged slot.
        st.apply_action(&spec, Action::ChooseSlot { slot: p0_act as u8 })
            .unwrap();
        // Protection applies when counters are placed, after the destination is chosen.
        let dst_legal = st.legal_actions(&spec);
        assert!(dst_legal.contains(&Action::ChooseSlot { slot: p1_act as u8 }));
        assert!(dst_legal.contains(&Action::ChooseSlot {
            slot: p1_bench as u8
        }));
        let mut protected = st.snapshot();
        protected
            .apply_action(
                &spec,
                Action::ChooseSlot {
                    slot: p1_bench as u8,
                },
            )
            .unwrap();
        for viewer in [Seat::P0, Seat::P1] {
            assert_eq!(
                st.player_view(&spec, viewer).prompt_context,
                Some([2, p0_act as u8, NONE_U8])
            );
            let view = protected.player_view(&spec, viewer);
            assert_eq!(view.prompt_context, Some([3, p0_act as u8, p1_bench as u8]));
            let mut other = view.clone();
            other.prompt_context = Some([3, p0_act as u8, p1_act as u8]);
            assert_ne!(view.infoset_hash(), other.infoset_hash());
        }
        protected
            .apply_action(&spec, Action::ChooseCount { count: 3 })
            .unwrap();
        assert_eq!(protected.board[p0_act].damage, 10);
        assert_eq!(protected.board[p1_bench].damage, 0);
        assert_eq!(protected.player_view(&spec, Seat::P0).prompt_context, None);
        st.apply_action(&spec, Action::ChooseSlot { slot: p1_act as u8 })
            .unwrap();
        // Stage 3: choose count 1..=3 (min(max=3, src_counters=4)).
        let cnt_legal = st.legal_actions(&spec);
        assert_eq!(
            cnt_legal.as_slice(),
            &[
                Action::ChooseCount { count: 1 },
                Action::ChooseCount { count: 2 },
                Action::ChooseCount { count: 3 },
            ]
        );
        st.apply_action(&spec, Action::ChooseCount { count: 3 })
            .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[p0_act].damage, 10);
        assert_eq!(st.board[p1_act].damage, 30);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn evolution_skip_fires_optional_on_evolve_trigger_with_named_group_limit() {
        // Program 0: EvolutionSkipBasicToStage2
        let prog_skip = CompiledProgram::from_instrs(
            vec![Condition::CanEvolutionSkip],
            vec![Instr::EvolutionSkipBasicToStage2, Instr::Halt],
        );
        // Program 1: OnEvolveFromHand trigger draws 2 cards
        let prog_trig = CompiledProgram::from_instrs(
            vec![Condition::DeckNonEmpty(RelSeat::Actor)],
            vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 2,
                },
                Instr::Halt,
            ],
        );

        let basic = base_creature(0, 100, Stage::Basic, Element::Dragon, 70);
        let mut s1 = base_creature(1, 101, Stage::Stage1, Element::Dragon, 100);
        s1.evolves_from_species = Some(100);
        let mut s2 = base_creature(2, 102, Stage::Stage2, Element::Dragon, 320);
        s2.evolves_from_species = Some(101);
        s2.trigger = Some(TriggerDef {
            kind: TriggerKind::OnEvolveFromHand,
            optional: true,
            named_group_bit: Some(2),
            program: ProgramId(1),
        });
        let skip_item = trainer_card(3, 200, TrainerKind::Item, Some(ProgramId(0)));

        let defs = vec![basic, s1, s2, skip_item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(2),
            CardDefId(2),
            CardDefId(3),
            CardDefId(3),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_skip, prog_trig],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        let b_slot = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        // Set turn_entered to 1 so both active and bench are eligible to evolve on turn 3.
        st.board[active_slot(Seat::P0)].turn_entered = 1;
        st.board[b_slot].turn_entered = 1;

        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));

        let hand_before = st.piles[hand_pile(Seat::P0)].len;
        // Play skip item #1 -> choose Active -> choose Stage 2 -> prompts optional OnEvolveFromHand!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: active_slot(Seat::P0) as u8,
            },
        )
        .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::VmConfirmTrigger);
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[
                Action::ChooseCount { count: 0 },
                Action::ChooseCount { count: 1 }
            ]
        );
        // Accept trigger -> draws 2 cards!
        st.apply_action(&spec, Action::ChooseCount { count: 1 })
            .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(
            spec.def_id_of(CardId(st.board[active_slot(Seat::P0)].root_card)),
            CardDefId(2)
        );
        // Played 1 skip item (-1), evolved 1 Stage 2 (-1), drew 2 (+2) => net 0!
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, hand_before);

        // Play skip item #2 on bench -> named_group_bit 2 already used this turn -> NO trigger prompt!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b_slot as u8 })
            .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(
            spec.def_id_of(CardId(st.board[b_slot].root_card)),
            CardDefId(2)
        );
        st.verify_invariants().unwrap();
    }

    #[test]
    fn bounce_or_shuffle_host_resets_incarnation_and_promotes_if_active() {
        let prog_bounce = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::BounceOrShuffleHost { to_deck: false }, Instr::Halt],
        );

        let mut bouncer = base_creature(0, 1, Stage::Basic, Element::Colorless, 70);
        bouncer.ability = Some(AbilityDef {
            is_self_ko: false,
            named_group_bit: None,
            unlimited_per_turn: false,
            requires_opp_ko_last_turn: false,
            effect: SimpleEffect::Draw { count: 1 },
            program: Some(ProgramId(0)),
        });
        let e_c = CardDef::basic_energy(CardDefId(1), 10, Element::Colorless);
        let defs = vec![bouncer, e_c];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec =
            MatchSpec::with_programs(test_format(), defs, vec![prog_bounce], &deck, &deck).unwrap();
        let mut st = ready_main_state(&spec, 3);
        let p0_act = active_slot(Seat::P0);
        let b_slot = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
        st.apply_action(
            &spec,
            Action::AttachEnergy {
                def_id: CardDefId(1),
                slot: p0_act as u8,
            },
        )
        .unwrap();

        let old_inc = st.board[p0_act].incarnation;
        // Bounce Active to Hand -> prompts PromoteBenched for bench creature!
        st.apply_action(&spec, Action::UseAbility { slot: p0_act as u8 })
            .unwrap();
        assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::PromoteBenched);
        st.apply_action(&spec, Action::ChooseSlot { slot: b_slot as u8 })
            .unwrap();
        assert_eq!(st.phase(), Phase::Main);
        // Both bounced creature + its attached energy are now in P0's hand!
        let hand = st.player_view(&spec, Seat::P0).own_hand;
        assert!(hand.contains(&CardDefId(0)));
        assert!(hand.contains(&CardDefId(1)));
        // Re-playing bounced creature onto Bench allocates a strictly newer incarnation!
        st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(0) })
            .unwrap();
        assert!(st.board[b_slot].incarnation > old_inc);
        assert_eq!(st.board[b_slot].ability_used_mask, 0);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn continuous_ace_spec_lock_while_tool_attached() {
        let mut locker = base_creature(0, 1, Stage::Basic, Element::Metal, 100);
        locker.passive = PassiveEffect::LockOpponentAceSpecWhileToolAttached;
        let tool = trainer_card(1, 20, TrainerKind::Tool, None);
        let mut ace_item = trainer_card(2, 21, TrainerKind::Item, None);
        ace_item.is_ace_spec = true;
        let mut ace_energy = special_energy(3, 22, Element::Colorless);
        ace_energy.is_ace_spec = true;

        let defs = vec![locker, tool, ace_item, ace_energy];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(2),
            CardDefId(3),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::new(test_format(), defs, &deck, &deck).unwrap();
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));

        // P1 has locker Active WITHOUT Tool -> P0 is NOT ACE SPEC locked!
        assert!(!st.is_ace_spec_locked(&spec, Seat::P0));
        let legal_unlocked = st.legal_actions(&spec);
        assert!(legal_unlocked.contains(&Action::PlayTrainer { def_id: CardDefId(2) }));
        assert!(legal_unlocked.contains(&Action::AttachEnergy {
            def_id: CardDefId(3),
            slot: active_slot(Seat::P0) as u8,
        }));

        // Attach Tool to P1's locker -> P0 IS ACE SPEC locked (both Item AND Energy blocked)!
        let tool_cid = st
            .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), CardDefId(1))
            .unwrap();
        st.remove_from_pile(deck_pile(Seat::P1), tool_cid);
        st.attach_card_to_slot(active_slot(Seat::P1), tool_cid, Zone::AttachedTool);
        assert!(st.is_ace_spec_locked(&spec, Seat::P0));
        let legal_locked = st.legal_actions(&spec);
        assert!(!legal_locked.contains(&Action::PlayTrainer { def_id: CardDefId(2) }));
        assert!(!legal_locked.contains(&Action::AttachEnergy {
            def_id: CardDefId(3),
            slot: active_slot(Seat::P0) as u8,
        }));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn stadium_non_darkness_bench_trigger_deferred_during_multi_bench_search() {
        // Program 0: Stadium trigger places 2 damage counters on newly benched non-Darkness Basic.
        let prog_stad = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PlaceCountersOnSelectedSlot { counters: 2 },
                Instr::Halt,
            ],
        );
        // Program 1: Search Deck for up to 2 Basics onto Bench, then ShuffleDeck.
        let prog_bench_search = CompiledProgram::from_instrs(
            vec![
                Condition::DeckNonEmpty(RelSeat::Actor),
                Condition::HasBenchSpace(RelSeat::Actor),
            ],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::BasicCreature { max_hp: Some(70) },
                    min: 0,
                    max: 2,
                    distinct_elements: false,
                    dest: PickDest::ActorBench,
                    reveal_public: false,
                },
                Instr::ShuffleDeck {
                    seat: RelSeat::Actor,
                },
                Instr::Halt,
            ],
        );

        let fire_basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let dark_basic = base_creature(1, 2, Stage::Basic, Element::Darkness, 70);
        let fragile_water = base_creature(2, 3, Stage::Basic, Element::Water, 20);
        let mut stad = trainer_card(3, 20, TrainerKind::Stadium, None);
        stad.trigger = Some(TriggerDef {
            kind: TriggerKind::OnBasicNonDarknessBenchedDuringTurn,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let search_item = trainer_card(4, 21, TrainerKind::Item, Some(ProgramId(1)));

        let defs = vec![fire_basic, dark_basic, fragile_water, stad, search_item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(3),
            CardDefId(4),
            CardDefId(0),
            CardDefId(2),
            CardDefId(1),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_stad, prog_bench_search],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(3));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));

        // Play Stadium first.
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
            .unwrap();

        // Benching Darkness Basic from hand MUST NOT trigger Stadium!
        st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(1) })
            .unwrap();
        let dark_slot = bench_slot(Seat::P0, 0);
        assert_eq!(st.board[dark_slot].damage, 0);

        // Play multi-bench search Item: pick Fire (70 HP) + fragile Water (20 HP)!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
            .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
            .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();

        // While suspended at ShuffleDeck, Stadium triggers are DEFERRED (both newly benched slots still have 0 damage)!
        let fire_slot = bench_slot(Seat::P0, 1);
        let water_slot = bench_slot(Seat::P0, 2);
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_eq!(st.board[fire_slot].damage, 0);
        assert_eq!(st.board[water_slot].damage, 0);
        assert_eq!(st.deferred_trigger_len(), 2);

        // Resolve ShuffleDeck -> Item finishes -> BOTH Stadium triggers fire -> fragile Water (20 HP) is KO'd by KO checkpoint!
        let p1_prizes_before = st.piles[prize_pile(Seat::P1)].len;
        st.sample_chance(&spec).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[fire_slot].damage, 20);
        assert!(!st.board[water_slot].is_occupied());
        assert_eq!(st.piles[prize_pile(Seat::P1)].len, p1_prizes_before - 1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn on_active_damaged_by_opp_attack_fires_even_on_ko() {
        // Program 0: Tool trigger draws 2 cards for defending player.
        let prog_tool = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 2,
                },
                Instr::Halt,
            ],
        );
        // Program 1: VM attack dealing 60 active damage (lethal to 50 HP defender!).
        let prog_atk =
            CompiledProgram::from_instrs(vec![], vec![Instr::DealActiveDamage { base: 60 }, Instr::Halt]);

        let mut fighter = base_creature(0, 1, Stage::Basic, Element::Fighting, 50);
        fighter.attacks[0] = Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::FREE,
            base_damage: 60,
            effect: AttackEffect::None,
            program: Some(ProgramId(1)),
        });
        let mut draw_tool = trainer_card(1, 20, TrainerKind::Tool, None);
        draw_tool.trigger = Some(TriggerDef {
            kind: TriggerKind::OnActiveDamagedByOppAttack,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });

        let defs = vec![fighter, draw_tool];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_tool, prog_atk],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
        let tool_cid = st
            .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), CardDefId(1))
            .unwrap();
        st.remove_from_pile(deck_pile(Seat::P1), tool_cid);
        st.attach_card_to_slot(active_slot(Seat::P1), tool_cid, Zone::AttachedTool);

        let p1_hand_before = st.piles[hand_pile(Seat::P1)].len;
        let p0_prizes_before = st.piles[prize_pile(Seat::P0)].len;

        // P0 attacks for 60 -> KO's P1's 50 HP Active -> Tool MUST draw 2 for P1 BEFORE/AROUND KO!
        let out = st
            .apply_action(&spec, Action::Attack { attack_idx: 0 })
            .unwrap();
        assert_eq!(out, StepOutcome::Decision { chooser: Seat::P1 });
        assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::PromoteBenched);
        assert_eq!(st.piles[hand_pile(Seat::P1)].len, p1_hand_before + 2);
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, p0_prizes_before - 1);

        // P1 promotes bench -> Checkup -> P1's turn!
        st.apply_action(&spec, Action::ChooseSlot { slot: p1_bench as u8 })
            .unwrap();
        assert_eq!(st.active_seat(), Seat::P1);
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn on_attach_from_hand_and_on_bench_from_hand_and_misc_opcodes() {
        // Program 0: OnAttachFromHand -> if HostHasElement(Fire), place 2 counters on selected_slot!
        let prog_attach_trig = CompiledProgram::from_instrs(
            vec![Condition::HostHasElement(Element::Fire)],
            vec![
                Instr::PlaceCountersOnSelectedSlot { counters: 2 },
                Instr::Halt,
            ],
        );
        // Program 1: OnBenchFromHand optional -> FlipCoinJump -> heads: HealActive(10), tails: ApplyCondition(Opp, Poisoned) + AddSeatLock(ItemLock, 2)
        let prog_bench_trig = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 3 },
                Instr::HealActive { amount: 10 },
                Instr::Jump { target_pc: 5 },
                Instr::ApplyCondition {
                    seat: RelSeat::Opponent,
                    cond: COND_POISONED,
                },
                Instr::AddSeatLock {
                    kind: EffectKind::ItemLock,
                    turns_ahead: 2,
                },
                Instr::Halt,
            ],
        );
        // Program 2: DiscardOppEnergy(special_only: true) + PlaceActiveCountersPerHand(1) + TopDeckSplit(2)
        let prog_combo = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::DiscardOppEnergy { special_only: true },
                Instr::PlaceActiveCountersPerHand {
                    counters_per_card: 1,
                },
                Instr::TopDeckSplit { look: 2 },
                Instr::ApplyCondition {
                    seat: RelSeat::Opponent,
                    cond: COND_CONFUSED,
                },
                Instr::Halt,
            ],
        );

        let fire_basic = base_creature(0, 1, Stage::Basic, Element::Fire, 90);
        let mut bench_trig_basic = base_creature(1, 2, Stage::Basic, Element::Water, 70);
        bench_trig_basic.trigger = Some(TriggerDef {
            kind: TriggerKind::OnBenchFromHand,
            optional: true,
            named_group_bit: None,
            program: ProgramId(1),
        });
        let mut sp_e1 = special_energy(2, 10, Element::Fire);
        sp_e1.trigger = Some(TriggerDef {
            kind: TriggerKind::OnAttachFromHand,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let sp_e2 = special_energy(3, 11, Element::Psychic);
        let combo_item = trainer_card(4, 20, TrainerKind::Item, Some(ProgramId(2)));

        let defs = vec![fire_basic, bench_trig_basic, sp_e1, sp_e2, combo_item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(2),
            CardDefId(3),
            CardDefId(4),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_attach_trig, prog_bench_trig, prog_combo],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);

        // 1. Attach special energy to Fire Active -> OnAttachFromHand places 20 damage!
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        st.apply_action(
            &spec,
            Action::AttachEnergy {
                def_id: CardDefId(2),
                slot: active_slot(Seat::P0) as u8,
            },
        )
        .unwrap();
        assert_eq!(st.board[active_slot(Seat::P0)].damage, 20);

        // 2. Play Basic with optional OnBenchFromHand -> accept -> FlipCoinJump!
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
        st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(1) })
            .unwrap();
        assert_eq!(PromptKind::from_u8(st.header.prompt_kind), PromptKind::VmConfirmTrigger);
        let out = st
            .apply_action(&spec, Action::ChooseCount { count: 1 })
            .unwrap();
        assert_eq!(
            out,
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                outcomes: 2
            }
        );
        // Verify apply_chance(0) (tails) vs sample_chance RNG parity!
        let mut tails_branch = st.snapshot();
        let rng_before = tails_branch.header.rng_counter;
        tails_branch.apply_chance(&spec, 0).unwrap();
        assert_eq!(tails_branch.header.rng_counter, rng_before + 1);
        assert_ne!(
            tails_branch.board[active_slot(Seat::P1)].special_conditions & COND_POISONED,
            0
        );
        assert!(tails_branch.has_lasting_effect(EffectKind::ItemLock, Seat::P1, 0));

        // Heads branch (1) heals Active by 10!
        st.apply_chance(&spec, 1).unwrap();
        assert_eq!(st.board[active_slot(Seat::P0)].damage, 10);

        // 3. Attach 2 distinct Special Energies to P1 Active -> combo item prompts for slot AND distinct energy def!
        for def_id in [CardDefId(2), CardDefId(3)] {
            let cid = st
                .find_first_in_pile_by_def(&spec, deck_pile(Seat::P1), def_id)
                .unwrap();
            st.remove_from_pile(deck_pile(Seat::P1), cid);
            st.attach_card_to_slot(active_slot(Seat::P1), cid, Zone::AttachedEnergy);
        }
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
        // Hand now has 2 cards -> after playing combo_item, hand has 1 card -> PlaceActiveCountersPerHand(1) places 10!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: active_slot(Seat::P1) as u8,
            },
        )
        .unwrap();
        // >1 distinct Special Energy attached -> prompts VmChooseCardDef!
        let e_legal = st.legal_actions(&spec);
        assert_eq!(
            e_legal.as_slice(),
            &[
                Action::ChooseCardDef { def_id: CardDefId(2) },
                Action::ChooseCardDef { def_id: CardDefId(3) },
            ]
        );
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(3) })
            .unwrap();
        // Now at TopDeckSplit(2)!
        assert_eq!(st.phase(), Phase::AwaitPrompt);
        let peek_action = st.legal_actions(&spec).as_slice()[0];
        st.apply_action(&spec, peek_action).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[active_slot(Seat::P1)].damage, 10);
        assert_ne!(
            st.board[active_slot(Seat::P1)].special_conditions & COND_CONFUSED,
            0
        );
        // Bottomed card from TopDeckSplit retains P0's reveal bit!
        let bottom_id = st.piles[deck_pile(Seat::P0)].tail;
        assert_eq!(
            st.cards[bottom_id as usize].reveal_mask,
            reveal_bit_for(Seat::P0)
        );
        st.verify_invariants().unwrap();
    }

    #[test]
    fn attack_snipe_distribute_switch_hand_discard_and_conditions() {
        // Program 0: Discard 2 from hand (precondition HasHandDiscardable(2)), ChooseBoardSlot(Opp, Stage2 -> 0 matches -> NONE_U8), PlaceCountersOnSelectedSlot(1 -> noop), SwitchActive(Opp), ShuffleHandIntoDeck(Actor), Halt.
        let prog_trainer = CompiledProgram::from_instrs(
            vec![
                Condition::HasHandDiscardable(2),
                Condition::HasBenchCreature(RelSeat::Opponent),
                Condition::OwnPrizesEqual(2),
                Condition::OppPrizesAtMost(2),
            ],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: CardFilter::Any,
                    min: 2,
                    max: 2,
                    distinct_elements: false,
                    dest: PickDest::ActorDiscard,
                    reveal_public: false,
                },
                Instr::ChooseBoardSlot {
                    seat: RelSeat::Opponent,
                    filter: BoardFilter::Stage2,
                },
                Instr::PlaceCountersOnSelectedSlot { counters: 1 },
                Instr::SwitchActive {
                    seat: RelSeat::Opponent,
                },
                Instr::ShuffleHandIntoDeck {
                    seat: RelSeat::Actor,
                },
                Instr::Halt,
            ],
        );
        // Program 1: Attack with BenchSnipeDamage(30) + DistributeBenchCounters(2) + SwitchActive(Actor).
        let prog_atk = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::BenchSnipeDamage { damage: 30 },
                Instr::DistributeBenchCounters { counters: 2 },
                Instr::SwitchActive {
                    seat: RelSeat::Actor,
                },
                Instr::Halt,
            ],
        );

        let mut attacker = base_creature(0, 1, Stage::Basic, Element::Lightning, 90);
        attacker.attacks[0] = Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::FREE,
            base_damage: 0,
            effect: AttackEffect::None,
            program: Some(ProgramId(1)),
        });
        let mut tera_basic = base_creature(1, 2, Stage::Basic, Element::Dragon, 120);
        tera_basic.is_tera = true;
        let item = trainer_card(2, 20, TrainerKind::Item, Some(ProgramId(0)));

        let defs = vec![attacker, tera_basic, item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(2),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![prog_trainer, prog_atk],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        let p1_tera_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));

        // Only 1 other card in hand -> HasHandDiscardable(2) is FALSE!
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
        assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(2) }));

        // Add 2nd other card -> HasHandDiscardable(2) is TRUE!
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
        assert!(st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(2) }));

        // Play item -> discard 2 -> ChooseBoardSlot(Stage2) cleanly skips (0 matches) -> SwitchActive(Opp) -> ShuffleHandIntoDeck!
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(2) })
            .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
            .unwrap();
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) })
            .unwrap();
        // Now at SwitchActive(Opp): switch P1's Tera bench into Active!
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: p1_tera_bench as u8,
            },
        )
        .unwrap();
        // Now at ShuffleHandIntoDeck chance node!
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.sample_chance(&spec).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(
            spec.def_id_of(CardId(st.board[active_slot(Seat::P1)].root_card)),
            CardDefId(1)
        );

        // Now attack with VM attack: BenchSnipeDamage(30) on P1 bench (now non-tera!) -> DistributeBenchCounters(2) -> SwitchActive(Actor)!
        st.apply_action(&spec, Action::Attack { attack_idx: 0 })
            .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: p1_tera_bench as u8,
            },
        )
        .unwrap();
        // Distribute 2 counters on P1 bench.
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: p1_tera_bench as u8,
            },
        )
        .unwrap();
        st.apply_action(
            &spec,
            Action::ChooseSlot {
                slot: p1_tera_bench as u8,
            },
        )
        .unwrap();
        // Switch own Active with own Bench.
        st.apply_action(&spec, Action::ChooseSlot { slot: p0_bench as u8 })
            .unwrap();
        // Attack completes -> Checkup -> P1 turn!
        assert_eq!(st.active_seat(), Seat::P1);
        assert_eq!(st.board[p1_tera_bench].damage, 50); // 30 snipe + 20 counters
        st.verify_invariants().unwrap();
    }

    #[test]
    fn top_deck_split_preserves_hidden_positions_across_resampling() {
        let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let energy = CardDef::basic_energy(CardDefId(1), 10, Element::Fire);
        let mut deck = [CardDefId(0); 14];
        deck[4] = CardDefId(1);
        let split = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::TopDeckSplit { look: 2 }, Instr::Halt],
        );
        let spec = MatchSpec::with_programs(
            test_format(),
            vec![basic, energy],
            vec![split],
            &deck,
            &deck,
        )
        .unwrap();
        let mut state = ready_main_state(&spec, 3);
        state.start_vm_program(
            &spec,
            ProgramId(0),
            Seat::P0,
            NONE_U8,
            NONE_U8,
            0,
            NONE_U8,
            VmContext::Main,
        );
        let peek = reveal_pile(Seat::P0);
        let bottom = state.piles[peek].tail;
        let mut varied = false;
        for seed in 0..32 {
            let sample = state.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            varied |= ![state.piles[peek].head, bottom].contains(&sample.piles[peek].head);
            assert_eq!(
                sample.player_view(&spec, Seat::P1),
                state.player_view(&spec, Seat::P1)
            );
            sample.verify_invariants().unwrap();
        }
        assert!(varied);
        state
            .apply_action(
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(0),
                },
            )
            .unwrap();
        let pile = deck_pile(Seat::P0);
        assert_eq!(state.piles[pile].tail, bottom);
        for seed in 0..32 {
            let mut sample = state.clone_with_permuted_hidden(&spec, Seat::P0, seed);
            assert_eq!(sample.piles[pile].tail, bottom);
            assert_eq!(sample.draw_cards(Seat::P0, 1), 1);
            assert_ne!(sample.piles[hand_pile(Seat::P0)].tail, bottom);
            assert_eq!(sample.piles[pile].tail, bottom);
            sample.verify_invariants().unwrap();
        }
    }

    #[test]
    fn attacking_host_vacancy_precedes_knockouts_and_combines_win_conditions() {
        for to_deck in [true, false] {
            let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
            let deck = [CardDefId(0); 14];
            let attack = CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::DealActiveDamage { base: 70 },
                    Instr::BounceOrShuffleHost { to_deck },
                    Instr::Halt,
                ],
            );
            let spec =
                MatchSpec::with_programs(test_format(), vec![basic], vec![attack], &deck, &deck)
                    .unwrap();
            for (own_bench, opp_bench, expect) in [
                (false, false, Some(MatchOutcome::SuddenDeathTiebreak)),
                (false, true, Some(MatchOutcome::Winner(Seat::P1))),
                (true, true, None),
            ] {
                let mut state = ready_main_state(&spec, 3);
                for (seat, bench) in [(Seat::P0, own_bench), (Seat::P1, opp_bench)] {
                    if bench {
                        move_def_deck_to_bench(&mut state, &spec, seat, CardDefId(0));
                    }
                }
                state.start_vm_program(
                    &spec,
                    ProgramId(0),
                    Seat::P0,
                    0,
                    0,
                    1,
                    0,
                    VmContext::Attack,
                );
                if own_bench {
                    let defender = active_slot(Seat::P1);
                    assert_eq!(state.chooser(), Seat::P0);
                    assert_eq!(state.board[defender].damage, 70);
                    assert!(state.board[defender].is_occupied());
                    assert_eq!(state.piles[prize_pile(Seat::P0)].len, 2);
                    state
                        .apply_action(
                            &spec,
                            Action::ChooseSlot {
                                slot: bench_slot(Seat::P0, 0) as u8,
                            },
                        )
                        .unwrap();
                    assert!(!state.board[defender].is_occupied());
                    assert_eq!(state.piles[prize_pile(Seat::P0)].len, 1);
                    assert_eq!(state.chooser(), Seat::P1);
                    assert_eq!(state.header.prompt_kind, PromptKind::PromoteBenched as u8);
                }
                assert_eq!(state.outcome(), expect);
                state.verify_invariants().unwrap();
            }
        }
    }

    #[test]
    fn hand_picks_fire_placement_triggers_at_completion() {
        let marker = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PlaceCountersOnSelectedSlot { counters: 1 },
                Instr::Halt,
            ],
        );
        let trigger = |kind| {
            Some(TriggerDef {
                kind,
                optional: false,
                named_group_bit: None,
                program: ProgramId(0),
            })
        };
        let mut basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        basic.trigger = trigger(TriggerKind::OnBenchFromHand);
        let mut energy = special_energy(1, 10, Element::Fire);
        energy.trigger = trigger(TriggerKind::OnAttachFromHand);
        let mut deck = [CardDefId(0); 14];
        deck[4..7].fill(CardDefId(1));
        for (dest, choose_slot) in [
            (PickDest::AttachToSelectedSlot, false),
            (PickDest::SplitHandAndAttach, true),
            (PickDest::SplitHandAndAttach, false),
        ] {
            let pick = |dest, filter, count| Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter,
                min: count,
                max: count,
                distinct_elements: false,
                dest,
                reveal_public: false,
            };
            let split = dest == PickDest::SplitHandAndAttach;
            let mut instrs = vec![pick(
                PickDest::ActorBench,
                CardFilter::BasicCreature { max_hp: None },
                1,
            )];
            if !choose_slot {
                instrs.push(Instr::ChooseBoardSlot {
                    seat: RelSeat::Actor,
                    filter: BoardFilter::BenchOnly,
                });
            }
            instrs.extend([
                pick(dest, CardFilter::AnyEnergy, if split { 2 } else { 1 }),
                Instr::Halt,
            ]);
            let prog = CompiledProgram::from_instrs(vec![], instrs);
            let spec = MatchSpec::with_programs(
                test_format(),
                vec![basic, energy],
                vec![marker.clone(), prog],
                &deck,
                &deck,
            )
            .unwrap();
            let mut st = ready_main_state(&spec, 3);
            for def in [0, 1, 1] {
                move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(def));
            }
            st.start_vm_program(
                &spec,
                ProgramId(1),
                Seat::P0,
                NONE_U8,
                NONE_U8,
                0,
                NONE_U8,
                VmContext::Main,
            );
            st.apply_action(
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(0),
                },
            )
            .unwrap();
            let slot = bench_slot(Seat::P0, 0);
            assert_eq!(st.board[slot].damage, 0);
            let target = Action::ChooseSlot { slot: slot as u8 };
            if !choose_slot {
                st.apply_action(&spec, target).unwrap();
            }
            let select_energy = Action::ChooseCardDef {
                def_id: CardDefId(1),
            };
            st.apply_action(&spec, select_energy).unwrap();
            if split {
                st.apply_action(&spec, select_energy).unwrap();
            }
            if choose_slot {
                for seed in 0..8 {
                    let mut sample = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                    sample.apply_action(&spec, target).unwrap();
                    sample.verify_invariants().unwrap();
                    assert_eq!(sample.board[slot].damage, 20);
                }
                st.apply_action(&spec, target).unwrap();
            }
            assert_eq!(st.phase(), Phase::Main);
            assert_eq!(st.board[slot].damage, 20);
            assert_eq!(
                st.attached_energy_pool(&spec, slot)[Element::Fire as usize],
                1
            );
            st.verify_invariants().unwrap();
            let attached = st.board[slot].attach_head;
            st.cards[attached as usize].zone = Zone::AttachedTool as u8;
            assert!(st.verify_invariants().is_err());
        }
    }

    #[test]
    fn cyclic_mandatory_triggers_exhaust_one_budget_and_roll_back() {
        let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let mut tool = trainer_card(1, 20, TrainerKind::Tool, None);
        tool.trigger = Some(TriggerDef {
            kind: TriggerKind::OnActiveDamagedByOppAttack,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let item = trainer_card(2, 21, TrainerKind::Item, Some(ProgramId(0)));
        let damage = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::DealActiveDamage { base: 10 }, Instr::Halt],
        );
        let mut deck = [CardDefId(0); 14];
        deck[4] = CardDefId(1);
        deck[5] = CardDefId(2);
        let spec = MatchSpec::with_programs(
            test_format(),
            vec![basic, tool, item],
            vec![damage],
            &deck,
            &deck,
        )
        .unwrap();
        let mut st = ready_main_state(&spec, 3);
        for seat in [Seat::P0, Seat::P1] {
            let pile = deck_pile(seat);
            let id = st
                .find_first_in_pile_by_def(&spec, pile, CardDefId(1))
                .unwrap();
            st.remove_from_pile(pile, id);
            st.attach_card_to_slot(active_slot(seat), id, Zone::AttachedTool);
        }
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        let before = st.snapshot();
        assert_eq!(
            st.apply_action(
                &spec,
                Action::PlayTrainer {
                    def_id: CardDefId(2)
                }
            ),
            Err(crate::StepError::ResolutionLimit("total VM steps"))
        );
        assert_eq!(st, before);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn admission_checks_hidden_reads_reveal_paths_destinations_and_metadata() {
        let basic = base_creature(0, 1, Stage::Basic, Element::Fire, 70);
        let deck = [CardDefId(0); 14];
        let admits =
            |p| MatchSpec::with_programs(test_format(), vec![basic], vec![p], &deck, &deck).is_ok();
        let pick = |zone_owner, src, dest, min, max| Instr::PickFromZone {
            zone_owner,
            src,
            dest,
            filter: CardFilter::Any,
            min,
            max,
            distinct_elements: false,
            reveal_public: false,
        };
        let hand = pick(
            RelSeat::Opponent,
            PickZone::Hand,
            PickDest::ZoneOwnerDiscard,
            1,
            1,
        );
        let open = Instr::RevealOppHand { active: true };
        let close = Instr::RevealOppHand { active: false };
        let hidden = Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: PickZone::Deck,
            filter: CardFilter::Any,
            min: 1,
        };
        let prog = |instructions| CompiledProgram::from_instrs(vec![], instructions);
        for invalid in [
            vec![],
            vec![Instr::Noop],
            vec![open, Instr::Halt],
            vec![open, open, close, Instr::Halt],
            vec![close, Instr::Halt],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 2 },
                open,
                hand,
                close,
                Instr::Halt,
            ],
            vec![
                open,
                Instr::FlipCoinJump { on_tails_pc: 3 },
                close,
                Instr::Halt,
            ],
            vec![Instr::Jump { target_pc: 3 }, Instr::Halt],
            vec![
                Instr::JumpIf {
                    cond: hidden,
                    target_pc: 1,
                },
                Instr::Halt,
            ],
            vec![
                pick(RelSeat::Opponent, PickZone::Deck, PickDest::ActorHand, 0, 1),
                Instr::Halt,
            ],
            vec![
                pick(RelSeat::Actor, PickZone::Deck, PickDest::ActorHand, 2, 1),
                Instr::Halt,
            ],
            vec![
                pick(RelSeat::Actor, PickZone::Hand, PickDest::ActorBench, 1, 1),
                Instr::Halt,
            ],
            vec![
                pick(
                    RelSeat::Actor,
                    PickZone::Hand,
                    PickDest::AttachToSelectedSlot,
                    1,
                    1,
                ),
                Instr::Halt,
            ],
            vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 0,
                },
                Instr::Halt,
            ],
        ] {
            assert!(!admits(prog(invalid)));
        }
        assert!(!admits(CompiledProgram::from_instrs(
            vec![hidden],
            vec![Instr::Halt]
        )));
        assert!(admits(prog(vec![open, hand, close, Instr::Halt])));
        let mut short = prog(vec![Instr::Halt]);
        short.max_fuel = 0;
        assert!(!admits(short));
        let mut wrong_mask = prog(vec![Instr::Halt]);
        wrong_mask.op_mask |= 1;
        assert!(!admits(wrong_mask));
    }

    #[test]
    fn admission_rejects_backward_jumps() {
        let bad_prog = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::Noop, Instr::Jump { target_pc: 0 }, Instr::Halt],
        );
        let basic = base_creature(0, 1, Stage::Basic, Element::Colorless, 70);
        let loop_item = trainer_card(1, 20, TrainerKind::Item, Some(ProgramId(0)));
        let defs = vec![basic, loop_item];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
        ];
        assert_eq!(
            MatchSpec::with_programs(test_format(), defs, vec![bad_prog], &deck, &deck)
                .unwrap_err(),
            "jump must be strictly forward and in bounds"
        );
    }

    // --- M6a generic primitives ---------------------------------------------------------

    fn attach_from_deck(st: &mut MatchState, spec: &MatchSpec, seat: Seat, id: u16, slot: usize) {
        let card = take_from_deck(st, spec, seat, id);
        let zone = if spec.def_of(card).supertype == Supertype::Energy {
            Zone::AttachedEnergy
        } else {
            Zone::AttachedTool
        };
        st.attach_card_to_slot(slot, card, zone);
    }

    fn assert_opp_noninterference(st: &MatchState, spec: &MatchSpec, viewer: Seat) {
        for seed in [3, 41, 977] {
            let copy = st.clone_with_permuted_hidden(spec, viewer, seed);
            copy.verify_invariants().unwrap();
            assert_eq!(st.player_view(spec, viewer), copy.player_view(spec, viewer));
        }
    }


    fn selection_step(state: &mut MatchState, spec: &MatchSpec, action: Action) {
        assert_opp_noninterference(state, spec, Seat::P0);
        assert_opp_noninterference(state, spec, Seat::P1);
        state.apply_action(spec, action).unwrap();
        state.verify_invariants().unwrap();
    }

    #[test]
    fn m7c_sealed_hand_and_common_attachment_commit_before_reveal() {
        for hand in [true, false] {
            let actor = Seat::P0;
            let src = if hand { PickZone::Hand } else { PickZone::Deck };
            let dest = if hand {
                PickDest::RevealInHand
            } else {
                PickDest::AttachAllToOneChosenSlot(BoardFilter::BenchOnly)
            };
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src,
                filter: CardFilter::BasicEnergy,
                min: 0,
                max: 2,
                distinct_elements: false,
                dest,
                reveal_public: true,
            }]);
            let mut start = ready_main_state(&spec, 3);
            let bench = move_def_deck_to_bench(&mut start, &spec, actor, CardDefId(1));
            if hand {
                for _ in 0..2 {
                    move_def_deck_to_hand(&mut start, &spec, actor, CardDefId(2));
                }
            }
            run_main_program(&mut start, &spec);
            let mut picked = start.snapshot();
            let choose = Action::ChooseCardDef {
                def_id: CardDefId(2),
            };
            selection_step(&mut picked, &spec, choose);
            selection_step(&mut start, &spec, Action::Done);
            assert_eq!(
                picked.player_view(&spec, Seat::P1),
                start.player_view(&spec, Seat::P1)
            );
            assert_eq!(
                picked.player_view(&spec, actor).group_selection,
                [CardDefId(2)]
            );
            assert!(
                picked.legal_actions(&spec).contains(&choose),
                "hand {hand}: {:?}, {:?}",
                picked.prompt_kind(),
                picked.legal_actions(&spec).as_slice()
            );
            selection_step(&mut picked, &spec, choose);
            if hand {
                assert_eq!(
                    picked.player_view(&spec, Seat::P1).opp_revealed_hand,
                    [CardDefId(2); 2]
                );
                assert_eq!(picked.piles[hand_pile(actor)].len, 2);
            } else {
                assert_eq!(
                    picked.player_view(&spec, Seat::P1).group_selection,
                    [CardDefId(2); 2]
                );
                assert_eq!(
                    picked.legal_actions(&spec).as_slice(),
                    [Action::ChooseSlot { slot: bench as u8 }]
                );
                selection_step(&mut picked, &spec, Action::ChooseSlot { slot: bench as u8 });
                m7c_flip(&mut picked, &spec, ChanceKind::ShuffleDeck, 0);
                assert_eq!(picked.attachments(bench).count(), 2);
            }
            assert_eq!(picked.player_view(&spec, Seat::P1).public_events.len(), 2);
        }
    }

    #[test]
    fn m7c_public_top_slice_benches_for_owner_and_only_reveals_slice() {
        let spec = expansion_spec(vec![Instr::RevealTopToBench {
            seat: RelSeat::Opponent,
            look: 3,
            max: 2,
            filter: CardFilter::BasicCreature { max_hp: None },
        }]);
        let mut st = ready_main_state(&spec, 3);
        let owner = Seat::P1;
        for card in [1, 2, 1].map(|id| take_from_deck(&mut st, &spec, owner, id)) {
            st.push_pile_front(deck_pile(owner), card, Zone::Deck, 0);
        }
        let len = st.piles[deck_pile(owner)].len;
        run_main_program(&mut st, &spec);
        for who in [Seat::P0, Seat::P1] {
            assert_eq!(
                st.player_view(&spec, who).own_revealed,
                [CardDefId(1), CardDefId(1), CardDefId(2)]
            );
            assert!(!st.deck_multiset_known(who));
        }
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(1),
            },
        );
        selection_step(&mut st, &spec, Action::Done);
        m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
        assert_eq!(st.piles[deck_pile(owner)].len, len - 1);
        assert_eq!(st.bench_count(owner), 1);
        assert_eq!(st.bench_count(owner.opponent()), 0);
    }

    #[test]
    fn m7c_slot_operations_bounce_and_scaled_draw() {
        use crate::bytecode::{SlotAction::*, SlotTarget::OppActive};
        let spec = expansion_spec(vec![
            Instr::SlotOp {
                target: OppActive,
                action: Heal(30),
            },
            Instr::SlotOp {
                target: OppActive,
                action: ClearConditions,
            },
            Instr::SlotOp {
                target: OppActive,
                action: DiscardTool,
            },
            Instr::SlotOp {
                target: OppActive,
                action: DiscardEnergy { special_only: true },
            },
            Instr::DrawUntilScaledHandSize {
                base: 1,
                scale: DamageScale::BoardEnergy {
                    seat: RelSeat::Opponent,
                    filter: BoardFilter::ActiveOnly,
                    element: Some(Element::Fire),
                },
            },
            Instr::BounceSlots {
                seat: RelSeat::Opponent,
                filter: BoardFilter::BenchOnly,
                count: 2,
                all_except_chosen: false,
                to_deck: true,
            },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let owner = Seat::P1;
        let bench = move_def_deck_to_bench(&mut st, &spec, owner, CardDefId(1));
        for id in [2, 4, 5] {
            attach_from_deck(&mut st, &spec, owner, id, 9);
        }
        st.board[9].damage = 60;
        st.board[9].special_conditions = crate::COND_POISONED;
        run_main_program(&mut st, &spec);
        assert_eq!(
            (
                st.board[9].damage,
                st.board[9].special_conditions,
                st.attachments(9).count()
            ),
            (30, 0, 1)
        );
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, 2);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
        m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
        assert_eq!(st.bench_count(owner), 0);
    }

    #[test]
    fn m7c_returning_an_active_promotes_without_a_prize() {
        let actor = Seat::P0;
        let spec = expansion_spec(vec![Instr::BounceSlots {
            seat: RelSeat::Actor,
            filter: BoardFilter::ActiveOnly,
            count: 1,
            all_except_chosen: false,
            to_deck: false,
        }]);
        for replacement in [false, true] {
            let mut st = ready_main_state(&spec, 3);
            if replacement {
                move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
            }
            let prizes = st.piles[prize_pile(actor.opponent())].len;
            run_main_program(&mut st, &spec);
            selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
            assert_eq!(st.piles[prize_pile(actor.opponent())].len, prizes);
            if replacement {
                assert_eq!(st.prompt_kind(), PromptKind::PromoteBenched);
                let option = st.legal_actions(&spec).as_slice()[0];
                selection_step(&mut st, &spec, option);
                assert!(st.board[0].is_occupied());
            } else {
                assert_eq!(
                    st.player_view(&spec, actor).outcome,
                    Some(MatchOutcome::Winner(actor.opponent()))
                );
            }
        }
    }

    #[test]
    fn m7c_ordered_end_effect_can_read_newly_discarded_card() {
        let spec_prog = Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Discard,
            filter: CardFilter::AnyEnergy,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: true,
        };
        let mut spec = expansion_spec(vec![spec_prog]);
        spec.card_defs[4].energy_provision =
            crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
        spec.card_defs[5].trigger = Some(crate::TriggerDef {
            kind: TriggerKind::OnOwnerEndOfTurn,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let mut start = ready_main_state(&spec, 3);
        for id in [4, 5] {
            attach_from_deck(&mut start, &spec, Seat::P0, id, 0);
        }
        start.board[0].special_conditions = crate::COND_POISONED;
        selection_step(&mut start, &spec, Action::EndTurn);
        assert_eq!(start.prompt_kind(), PromptKind::ChooseEndEffect);
        for discard in [true, false] {
            let mut st = start.snapshot();
            selection_step(
                &mut st,
                &spec,
                Action::ResolveEndEffect {
                    slot: 0,
                    def_id: CardDefId(if discard { 4 } else { 5 }),
                    discard,
                },
            );
            if discard {
                assert_eq!(st.board[0].damage, 0);
                selection_step(
                    &mut st,
                    &spec,
                    Action::ChooseCardDef {
                        def_id: CardDefId(4),
                    },
                );
            }
            st.advance(&spec);
            assert_eq!(st.piles[hand_pile(Seat::P0)].len, u8::from(discard));
            assert_eq!(st.board[0].damage, 10);
        }
    }

    #[test]
    fn m7c_movement_and_hand_attachment_triggers_follow_their_subjects() {
        let mut spec = expansion_spec(vec![Instr::SlotOp {
            target: crate::bytecode::SlotTarget::TriggerSubject,
            action: crate::bytecode::SlotAction::Heal(20),
        }]);
        spec.card_defs[0].trigger = Some(crate::TriggerDef {
            kind: TriggerKind::OnOwnerAttachEnergyFromHand,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let mut st = ready_main_state(&spec, 3);
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        st.board[b].damage = 50;
        st.board[0].damage = 50;
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(2));
        selection_step(
            &mut st,
            &spec,
            Action::AttachEnergy {
                def_id: CardDefId(2),
                slot: b as u8,
            },
        );
        assert_eq!((st.board[b].damage, st.board[0].damage), (30, 50));
        spec.card_defs[0].trigger.as_mut().unwrap().kind = TriggerKind::OnMoveActiveToBench;
        spec.programs[0].instrs[0] = Instr::SlotOp {
            target: crate::bytecode::SlotTarget::Host,
            action: crate::bytecode::SlotAction::Heal(20),
        };
        st.switch_in_play(&spec, Seat::P0, b);
        st.finish_vm_or_triggers(&spec, VmContext::Main);
        assert_eq!((st.board[0].damage, st.board[b].damage), (30, 30));
        assert!(st.eval_condition(
            &spec,
            Seat::P0,
            Some(0),
            0,
            Condition::HostMovedToActiveThisTurn
        ));
        selection_step(&mut st, &spec, Action::EndTurn);
        assert!(!st.eval_condition(
            &spec,
            Seat::P0,
            Some(0),
            0,
            Condition::HostMovedToActiveThisTurn
        ));
    }

    #[test]
    fn m7c_attachment_triggers_choose_order_within_the_same_event() {
        let mut spec = expansion_spec(vec![Instr::SlotOp {
            target: crate::bytecode::SlotTarget::Host,
            action: crate::bytecode::SlotAction::Heal(20),
        }]);
        for (id, kind) in [
            (0, TriggerKind::OnOwnerAttachEnergyFromHand),
            (1, TriggerKind::OnOwnerAttachEnergyFromHand),
            (2, TriggerKind::OnAttachFromHand),
        ] {
            spec.card_defs[id].trigger = Some(crate::TriggerDef {
                kind,
                optional: true,
                named_group_bit: None,
                program: ProgramId(0),
            });
        }
        let mut start = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut start, &spec, Seat::P0, CardDefId(1));
        move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(2));
        selection_step(
            &mut start,
            &spec,
            Action::AttachEnergy {
                def_id: CardDefId(2),
                slot: 0,
            },
        );
        assert_eq!(start.prompt_kind(), PromptKind::ChooseTrigger);
        let first = start.legal_actions(&spec);
        assert_eq!(first.as_slice().len(), 3);
        for pick in first.as_slice() {
            let mut st = start.snapshot();
            selection_step(&mut st, &spec, *pick);
            let Action::ResolveTrigger { def_id, .. } = *pick else {
                unreachable!()
            };
            assert_eq!(
                spec.def_id_of(CardId(st.top_frame().unwrap().source_card)),
                def_id
            );
            selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
            assert_eq!(st.legal_actions(&spec).as_slice().len(), 2);
            assert!(!st.legal_actions(&spec).contains(pick));
            let second = st.legal_actions(&spec).as_slice()[0];
            selection_step(&mut st, &spec, second);
            selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
            selection_step(&mut st, &spec, Action::ChooseCount { count: 0 });
            assert_eq!(st.prompt_kind(), PromptKind::MainAction);
        }
    }

    #[test]
    fn m7c_program_attachment_heals_after_resolution_and_deck_can_bench_an_evolution() {
        let actor = Seat::P0;
        let mut spec = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::AnyEnergy,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::AttachToHost,
                reveal_public: true,
            },
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::AnyCreature,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorBenchAnyStage,
                reveal_public: true,
            },
            Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            },
        ]);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::SlotOp {
                    target: crate::bytecode::SlotTarget::TriggerSubject,
                    action: crate::bytecode::SlotAction::Heal(20),
                },
                Instr::Halt,
            ],
        ));
        spec.card_defs[0].trigger = Some(crate::TriggerDef {
            kind: TriggerKind::OnOwnerAttachEnergyFromHand,
            optional: false,
            named_group_bit: None,
            program: ProgramId(1),
        });
        let mut st = ready_main_state(&spec, 3);
        st.board[0].damage = 50;
        move_def_deck_to_hand(&mut st, &spec, actor, CardDefId(2));
        run_main_program(&mut st, &spec);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        );
        assert_eq!(st.board[0].damage, 50);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(6),
            },
        );
        m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
        assert_eq!(st.board[0].damage, 30);
        assert_eq!(spec.def_id_of(CardId(st.board[1].root_card)), CardDefId(6));
        assert_eq!(st.board[1].evo_head, NONE_U8);
    }

    #[test]
    fn m7c_dual_gates_cost_override_and_relative_attack_requirement() {
        use crate::spec::{CostScope, GatedPassive};
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
            EnergyCost::single(Element::Water, 1, 2);
        spec.card_defs[0].passive = PassiveEffect::AttackCostModifier {
            scope: CostScope::Host,
            colorless_delta: 0,
            any_type_reduction: 1,
            ignore_colorless: false,
        };
        spec.card_defs[0].passive_when = Some(Condition::HostHasEnergy(Element::Fire));
        spec.card_defs[0].second_passive = Some(GatedPassive {
            when: Some(Condition::HandSizesEqual),
            effect: PassiveEffect::AttackCostOverride {
                attack_slot: 0,
                cost: EnergyCost::single(Element::Water, 1, 1),
            },
        });
        let mut st = ready_main_state(&spec, 3);
        let attack = Action::Attack { attack_idx: 0 };
        assert!(!st.legal_actions(&spec).contains(&attack));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        assert!(st.legal_actions(&spec).contains(&attack));
        move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(1));
        assert!(!st.legal_actions(&spec).contains(&attack));
        let tool = PassiveEffect::AttackCostModifier {
            scope: CostScope::Host,
            colorless_delta: 0,
            any_type_reduction: 0,
            ignore_colorless: true,
        };
        spec.card_defs[5].passive = tool;
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        assert!(st.legal_actions(&spec).contains(&attack));
        spec.card_defs[0].second_passive = Some(GatedPassive {
            when: None,
            effect: PassiveEffect::RequireRelativeBoardCountToAttack {
                seat: RelSeat::Opponent,
                filter: BoardFilter::RuleBox,
                min: 1,
            },
        });
        assert!(!st.legal_actions(&spec).contains(&attack));
        spec.card_defs[1].has_rule_box = true;
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        assert!(st.legal_actions(&spec).contains(&attack));
        for who in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(&st, &spec, who);
        }
    }

    #[test]
    fn m7c_filtered_modifiers_use_target_and_source_and_snapshot_prize_reduction() {
        use crate::spec::GatedPassive;
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[3].second_passive = Some(GatedPassive {
            when: None,
            effect: PassiveEffect::MaxHpModifierStadium {
                filter: BoardFilter::HasElement(Element::Fire),
                delta: 30,
            },
        });
        spec.card_defs[1].passive =
            PassiveEffect::IncreaseOppActiveRetreatWhileInPlay { amount: 2 };
        spec.card_defs[1].second_passive = Some(GatedPassive {
            when: None,
            effect: PassiveEffect::PreventBenchDamageAndEffectsToSelf,
        });
        let mut st = ready_main_state(&spec, 3);
        let card = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, card);
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        assert_eq!(st.effective_hp(&spec, 0), 230);
        assert_eq!(st.effective_hp(&spec, b), 180);
        assert_eq!(
            st.effective_retreat_cost(&spec, 0),
            spec.card_defs[0].retreat_cost + 2
        );
        assert!(st.attack_effect_shield(&spec, b));
        st.deal_attack_damage_opts(&spec, Seat::P0, b, 30, false, (false, false));
        assert_eq!(st.board[b].damage, 0);
        spec.card_defs[1].second_passive = Some(GatedPassive {
            when: None,
            effect: PassiveEffect::ReducePrizeTakenForFilter {
                victim: BoardFilter::ActiveOnly,
                attacker: BoardFilter::HasElement(Element::Fire),
                non_stacking: true,
            },
        });
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 250;
        let prizes = st.piles[prize_pile(Seat::P0)].len;
        selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, prizes);
        assert!(!st.board[9].is_occupied());
    }

    #[test]
    fn m7c_slot_locks_apply_before_and_after_weakness_and_block_attack_effects() {
        use crate::bytecode::{HostLockKind, SlotTarget};
        for (lock, damage, shield) in [
            (HostLockKind::NoWeakness, 30, false),
            (HostLockKind::IncreaseDamageTaken(20), 80, false),
            (
                HostLockKind::PreventDamageAndEffectsFromFilter(BoardFilter::Basic),
                0,
                true,
            ),
        ] {
            let mut spec = expansion_spec(vec![Instr::ApplySlotLock {
                target: SlotTarget::OppActive,
                kind: lock,
                turns_ahead: 2,
            }]);
            spec.card_defs[0].weakness = Some(Element::Fire);
            let mut st = ready_main_state(&spec, 3);
            run_main_program(&mut st, &spec);
            assert_eq!(st.attack_effect_shield(&spec, 9), shield);
            st.deal_attack_damage_opts(&spec, Seat::P0, 9, 30, false, (true, true));
            assert_eq!(st.board[9].damage, damage);
            st.deal_attack_damage_opts(&spec, Seat::P0, 9, 30, true, (true, true));
            assert_eq!(st.board[9].damage, damage + 60);
            for who in [Seat::P0, Seat::P1] {
                assert_opp_noninterference(&st, &spec, who);
            }
        }
    }

    #[test]
    fn m7c_interned_predicates_and_timing_bypass_for_search_and_hand() {
        use crate::predicates::{CardPred, Position, SlotPred};
        let mut spec = expansion_spec(vec![]);
        let target = spec
            .predicates
            .slot(SlotPred {
                position: Position::Active,
                stage_mask: 1 << Stage::Basic as u8,
                element: Some(Element::Fire),
                live_ability: Some(true),
                ..Default::default()
            })
            .unwrap();
        let pred = CardPred {
            supertype_mask: 1 << Supertype::Creature as u8,
            has_ability: Some(false),
            species_any: [Some(22), None, None],
            ..Default::default()
        };
        let card = spec.predicates.card(pred.clone()).unwrap();
        assert_eq!(card, spec.predicates.card(pred).unwrap());
        spec.card_defs[0].evolution_alias = Some((77, CardFilter::HasTrait(1)));
        spec.card_defs[6].trait_mask = 1;
        spec.card_defs[0].passive = PassiveEffect::EvolveIgnoringTimingWhileActive;
        spec.card_defs[6].stage = Some(Stage::Stage1);
        spec.card_defs[6].has_rule_box = true;
        spec.card_defs[6].evolves_from_species = Some(77);
        for ignore_timing in [false, true] {
            spec.card_defs[6].evolves_from_species = Some(77);
            spec.programs[0] = CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::SearchEvolution {
                        target,
                        card,
                        ignore_timing,
                        chain_stage2: false,
                    },
                    Instr::Halt,
                ],
            );
            let mut st = ready_main_state(&spec, 1);
            st.board[0].turn_entered = 1;
            assert!(st.slot_matches_board_filter(&spec, 0, target));
            let mut hand = st.snapshot();
            move_def_deck_to_hand(&mut hand, &spec, Seat::P0, CardDefId(6));
            assert!(hand.legal_actions(&spec).contains(&Action::Evolve {
                def_id: CardDefId(6),
                slot: 0
            }));
            // An alternative evolution name applies only when played from hand.
            let mut alias_search = st.snapshot();
            run_main_program(&mut alias_search, &spec);
            assert!(
                !alias_search
                    .legal_actions(&spec)
                    .contains(&Action::ChooseCardDef {
                        def_id: CardDefId(6)
                    })
            );
            spec.card_defs[6].evolves_from_species = Some(11);
            run_main_program(&mut st, &spec);
            if ignore_timing {
                selection_step(
                    &mut st,
                    &spec,
                    Action::ChooseCardDef {
                        def_id: CardDefId(6),
                    },
                );
                selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
                m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
                assert_eq!(spec.def_id_of(CardId(st.board[0].root_card)), CardDefId(6));
            } else {
                assert_eq!(st.phase(), Phase::Main);
            }
        }
        assert!(
            spec.predicates
                .program(&CompiledProgram::from_instrs(
                    vec![],
                    vec![
                        Instr::ChooseBoardSlot {
                            seat: RelSeat::Actor,
                            filter: BoardFilter::Pred(42)
                        },
                        Instr::Halt
                    ]
                ))
                .is_err()
        );
    }

    #[test]
    fn m7c_swap_preserves_host_and_enter_only_rule() {
        let mut spec = expansion_spec(vec![Instr::SwapHostWithDeckCard {
            filter: CardFilter::HasSpecies(12),
        }]);
        spec.card_defs[1].enter_only_via_effect = true;
        let mut st = ready_main_state(&spec, 3);
        st.board[0].damage = 40;
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));
        assert!(
            !st.legal_actions(&spec).contains(&Action::PlayBasicToBench {
                def_id: CardDefId(1)
            })
        );
        let before = st.board[0];
        run_main_program(&mut st, &spec);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(1),
            },
        );
        m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
        let after = st.board[0];
        assert_eq!(
            (
                after.incarnation,
                after.damage,
                after.turn_entered,
                after.attach_head
            ),
            (
                before.incarnation,
                40,
                before.turn_entered,
                before.attach_head
            )
        );
        assert_eq!(spec.def_id_of(CardId(after.root_card)), CardDefId(1));
        assert_eq!(
            st.cards[usize::from(before.root_card)].zone,
            Zone::Deck as u8
        );
    }

    #[test]
    fn m7c_borrowed_attack_records_printed_source_and_turn_boundary() {
        let used = Condition::AttackUsedLastOwnTurn {
            def: CardDefId(1),
            slot: 0,
        };
        let mut spec = expansion_spec(vec![Instr::JumpIf {
            cond: used,
            target_pc: 1,
        }]);
        spec.card_defs[0].passive = PassiveEffect::CanUseOwnBenchAttacks;
        spec.card_defs[1].attacks[0]
            .as_mut()
            .unwrap()
            .usable_turn_one_going_first = true;
        spec.format.allow_turn1_attack = false;
        let mut st = ready_main_state(&spec, 1);
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        assert!(
            !st.legal_actions(&spec)
                .contains(&Action::Attack { attack_idx: 0 })
        );
        selection_step(&mut st, &spec, Action::Attack { attack_idx: 2 });
        selection_step(&mut st, &spec, Action::EndTurn);
        assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, used));
        for _ in 0..2 {
            selection_step(&mut st, &spec, Action::EndTurn);
        }
        assert!(!st.eval_condition(&spec, Seat::P0, Some(0), 0, used));
    }

    #[test]
    fn m7c_copy_from_active_and_just_discarded_card() {
        for discard in [false, true] {
            let ops = if discard {
                vec![
                    Instr::DiscardTopDeckCountMatching {
                        seat: RelSeat::Opponent,
                        count: 1,
                        filter: CardFilter::AnyCreature,
                    },
                    Instr::CopyLastDiscardedAttack {
                        filter: CardFilter::HasSpecies(12),
                    },
                ]
            } else {
                vec![Instr::CopyOppAttack {
                    filter: BoardFilter::Basic,
                }]
            };
            let mut spec = expansion_spec(ops);
            let id = usize::from(discard);
            spec.card_defs[id].attacks[0].as_mut().unwrap().base_damage = 70;
            let mut st = ready_main_state(&spec, 3);
            if discard {
                let top = take_from_deck(&mut st, &spec, Seat::P1, 1);
                st.push_pile_front(deck_pile(Seat::P1), top, Zone::Deck, 0);
            }
            for who in [Seat::P0, Seat::P1] {
                assert_opp_noninterference(&st, &spec, who);
            }
            run_main_program(&mut st, &spec);
            assert_eq!(st.board[9].damage, 70);
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn m7c_optional_setup_after_public_mulligan_keeps_other_seat_concealed() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[6].setup_place_active = true;
        let mut start = MatchState::new_initial(&spec, 4, 2, Seat::P0);
        for who in [Seat::P0, Seat::P1] {
            move_def_deck_to_hand(&mut start, &spec, who, CardDefId(6));
            move_def_deck_to_hand(&mut start, &spec, who, CardDefId(2));
        }
        start.header.phase = Phase::SetupChooseActive as u8;
        start.header.chance_kind = ChanceKind::None as u8;
        start.header.chance_outcomes = 0;
        start.header.chooser = Seat::P0 as u8;
        let place = Action::SetupPlaceActive {
            def_id: CardDefId(6),
        };
        assert!(start.legal_actions(&spec).contains(&Action::Mulligan));
        let mut placed = start.snapshot();
        selection_step(&mut placed, &spec, place);
        assert_eq!(
            placed.player_view(&spec, Seat::P1).board[0]
                .as_ref()
                .unwrap()
                .root_def,
            None
        );
        selection_step(&mut placed, &spec, Action::Done);
        selection_step(&mut placed, &spec, Action::Mulligan);
        m7c_flip(&mut placed, &spec, ChanceKind::SetupRedraw, 0);
        assert_eq!(placed.chooser(), Seat::P1);
        assert_eq!(placed.header.mulligan_count, [0, 1]);
        for who in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(&placed, &spec, who);
        }
        move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(1));
        assert!(!start.legal_actions(&spec).contains(&Action::Mulligan));
    }

    #[test]
    fn m7c_move_filtered_energy_and_choose_three_to_keep() {
        let actor = Seat::P0;
        let filter = CardFilter::EnergyProviding(Element::Fire);
        let spec = expansion_spec(vec![
            Instr::MoveEnergyBetween {
                src: BoardFilter::BenchOnly,
                dst: BoardFilter::ActiveOnly,
                energy: filter,
                max: 2,
            },
            Instr::BounceSlots {
                seat: RelSeat::Opponent,
                filter: BoardFilter::BenchOnly,
                count: 3,
                all_except_chosen: true,
                to_deck: true,
            },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, actor, CardDefId(1));
        for id in [2, 2, 4] {
            attach_from_deck(&mut st, &spec, actor, id, bench);
        }
        for _ in 0..4 {
            move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        }
        let move_cond = Condition::CanMoveEnergy {
            src: BoardFilter::BenchOnly,
            dst: BoardFilter::ActiveOnly,
            energy: filter,
        };
        assert!(!ready_main_state(&spec, 3).eval_condition(&spec, actor, Some(0), 0, move_cond));
        assert!(st.eval_condition(&spec, actor, Some(0), 0, move_cond));
        run_main_program(&mut st, &spec);
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        for i in 0..2 {
            if i == 1 {
                assert!(st.legal_actions(&spec).contains(&Action::Done));
            }
            selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
            selection_step(
                &mut st,
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(2),
                },
            );
            selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
        }
        assert_eq!(st.attachments(0).count(), 2);
        assert_eq!(st.attachments(bench).count(), 1);
        for slot in 10..13 {
            assert_eq!(st.bench_count(Seat::P1), 4);
            selection_step(&mut st, &spec, Action::ChooseSlot { slot });
        }
        m7c_flip(&mut st, &spec, ChanceKind::ShuffleDeck, 0);
        assert_eq!(st.bench_count(Seat::P1), 3);
        assert!(!st.board[13].is_occupied());
    }

    #[test]
    fn m7c_root_hit_trigger_suppression_and_attacker_actions() {
        for action in [
            crate::bytecode::AttackerAction::PlaceCounters(2),
            crate::bytecode::AttackerAction::ApplyCondition(crate::COND_CONFUSED),
        ] {
            for lock in [true, false] {
                let mut spec = expansion_spec(vec![Instr::ActOnAttacker { action }]);
                spec.card_defs[0].trigger = Some(crate::TriggerDef {
                    kind: TriggerKind::OnActiveDamagedByOppAttack,
                    optional: false,
                    named_group_bit: None,
                    program: ProgramId(0),
                });
                let mut st = ready_main_state(&spec, 3);
                if lock {
                    spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
                        filter: BoardFilter::Basic,
                    };
                    let c = take_from_deck(&mut st, &spec, Seat::P0, 3);
                    st.play_stadium(&spec, Seat::P0, c);
                }
                selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
                match action {
                    crate::bytecode::AttackerAction::PlaceCounters(_) => {
                        assert_eq!(st.board[0].damage, if lock { 0 } else { 20 })
                    }
                    _ => assert_eq!(
                        st.board[0].special_conditions,
                        if lock { 0 } else { crate::COND_CONFUSED }
                    ),
                }
            }
        }
    }

    #[test]
    fn m7c_joint_search_conceals_all_eight_pick_patterns_until_completion() {
        let spec = expansion_spec(vec![Instr::SearchDeckTripleToHand {
            filters: [
                CardFilter::AnyCreature,
                CardFilter::Stadium,
                CardFilter::BasicEnergy,
            ],
        }]);
        let mut start = ready_main_state(&spec, 3);
        run_main_program(&mut start, &spec);
        let opponent = Seat::P1;
        let ids = core::array::from_fn(|i| i as i32);
        let mut baseline = start.snapshot();
        let mut observations = Vec::new();
        for _ in 0..3 {
            observations.push((
                baseline.player_view(&spec, opponent),
                baseline.visible_card_refs(&spec, opponent, &ids),
            ));
            selection_step(&mut baseline, &spec, Action::Done);
        }
        for picks in 0u8..8 {
            let mut st = start.snapshot();
            for (stage, def) in [1, 3, 2].into_iter().enumerate() {
                assert_eq!(st.player_view(&spec, opponent), observations[stage].0);
                assert_eq!(
                    st.visible_card_refs(&spec, opponent, &ids),
                    observations[stage].1
                );
                if stage == 2 && picks & 3 == 3 {
                    let view = st.player_view(&spec, Seat::P0);
                    assert_eq!(view.group_selection, [CardDefId(1), CardDefId(3)]);
                    let mut skipped = start.snapshot();
                    for _ in 0..2 {
                        selection_step(&mut skipped, &spec, Action::Done);
                    }
                    for seed in 0..12 {
                        let world = st.clone_with_permuted_hidden(&spec, opponent, seed);
                        let alternative = skipped.clone_with_permuted_hidden(&spec, opponent, seed);
                        assert_eq!(
                            world.player_view(&spec, Seat::P0),
                            alternative.player_view(&spec, Seat::P0)
                        );
                    }
                }
                let action = if picks & (1 << stage) != 0 {
                    Action::ChooseCardDef {
                        def_id: CardDefId(def),
                    }
                } else {
                    Action::Done
                };
                selection_step(&mut st, &spec, action);
            }
            let after = st.player_view(&spec, opponent);
            assert_eq!(after.opp_revealed_hand.len(), picks.count_ones() as usize);
            assert_eq!(after.public_events.len(), picks.count_ones() as usize);
            assert_eq!(st.phase(), Phase::AwaitChance);
            st.apply_chance(&spec, 0).unwrap();
            assert_eq!(st.phase(), Phase::Main);
        }
    }

    #[test]
    fn m7c_hidden_stat_uses_public_catalog_and_names_only_the_species() {
        let mut spec = expansion_spec(vec![
            Instr::GuessHiddenStat,
            Instr::DrawPerLastCount { per_card: 1 },
        ]);
        spec.card_defs[1].species_id = spec.card_defs[0].species_id;
        // Admitted but absent from either physical deck.
        spec.card_defs.push(CardDef::basic_creature(
            CardDefId(7),
            99,
            Element::Metal,
            330,
        ));
        let mut start = ready_main_state(&spec, 3);
        for def in [0, 1] {
            move_def_deck_to_hand(&mut start, &spec, Seat::P0, CardDefId(def));
        }
        run_main_program(&mut start, &spec);
        let mut prior = None;
        for (id, hp) in [(0, 200), (1, 180)] {
            let mut chosen = start.snapshot();
            selection_step(
                &mut chosen,
                &spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(id),
                },
            );
            let view = chosen.player_view(&spec, Seat::P1);
            assert_eq!(view.announced_species, Some(11));
            assert_eq!(view.own_guess_card, None);
            assert_eq!(
                view.legal_actions,
                [0, 180, 200, 230, 330].map(|hp| Action::GuessHp { hp })
            );
            if let Some(previous) = prior {
                assert_eq!(view, previous);
            }
            prior = Some(view);
            for seed in 0..12 {
                let mut sampled = chosen.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let c = sampled.pending_guess_card(&spec).unwrap();
                assert_eq!(sampled.cards[c.0 as usize].zone, Zone::Hand as u8);
                assert_eq!(spec.def_of(c).species_id, 11);
                selection_step(&mut sampled, &spec, Action::GuessHp { hp: 0 });
            }
            for guess in [0, hp] {
                let mut finished = chosen.snapshot();
                selection_step(&mut finished, &spec, Action::GuessHp { hp: guess });
                let after = finished.player_view(&spec, Seat::P1);
                assert_eq!(after.opp_revealed_hand, [CardDefId(id)]);
                assert_eq!(after.opp_hand_len, 2 + u8::from(guess == hp));
                assert_eq!(after.announced_species, None);
            }
        }
    }

    fn m7c_flip(st: &mut MatchState, spec: &MatchSpec, kind: ChanceKind, outcome: u16) {
        assert_eq!(st.header.chance_kind, kind as u8);
        for viewer in [Seat::P0, Seat::P1] {
            assert_opp_noninterference(st, spec, viewer);
        }
        st.apply_chance(spec, outcome).unwrap();
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7c_damage_coins_suspend_before_the_next_legacy_or_vm_effect() {
        for legacy in [true, false] {
            let mut spec = expansion_spec(vec![
                Instr::DealActiveDamage { base: 220 },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
            ]);
            let atk = spec.card_defs[0].attacks[0].as_mut().unwrap();
            atk.base_damage = 220;
            atk.effect = AttackEffect::DrawAfterAttack { count: 1 };
            atk.program = (!legacy).then_some(ProgramId(0));
            spec.card_defs[0].passive = PassiveEffect::CoinFlipPreventAttackDamage;
            spec.card_defs[5].passive = PassiveEffect::CoinFlipSurviveKo { hp_left: 10 };
            let mut st = ready_main_state(&spec, 3);
            let card = take_from_deck(&mut st, &spec, Seat::P1, 5);
            st.attach_card_to_slot(9, card, Zone::AttachedTool);
            let before = st.piles[hand_pile(Seat::P0)].len;
            selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
            assert_eq!(st.board[9].damage, 0);
            assert_eq!(st.piles[hand_pile(Seat::P0)].len, before);
            let mut prevented = st.snapshot();
            m7c_flip(&mut prevented, &spec, ChanceKind::DamagePreventCoin, 1);
            assert_eq!(prevented.board[9].damage, 0);
            assert_eq!(prevented.piles[hand_pile(Seat::P0)].len, before + 1);
            m7c_flip(&mut st, &spec, ChanceKind::DamagePreventCoin, 0);
            assert_eq!(st.board[9].damage, 0);
            let mut knocked_out = st.snapshot();
            m7c_flip(&mut knocked_out, &spec, ChanceKind::KoSurviveCoin, 0);
            assert!(!knocked_out.board[9].is_occupied());
            m7c_flip(&mut st, &spec, ChanceKind::KoSurviveCoin, 1);
            assert_eq!(st.board[9].damage, 190);
            assert_eq!(st.piles[hand_pile(Seat::P0)].len, before + 1);
            assert_eq!(st.board[9].lethal_attacker, 0);
        }
    }

    #[test]
    fn m7c_targeted_hits_coins_allocate_before_applying_damage_or_counters() {
        use crate::bytecode::{HitKind, TargetedHits};
        let mut hits = TargetedHits {
            seat: RelSeat::Opponent,
            filter: BoardFilter::Any,
            picks: 2,
            distinct: false,
            all_matching: true,
            per_slot_coin: true,
            base: 20,
            per_unit: 10,
            scale: DamageScale::OppActiveRetreatCost,
            kind: HitKind::Damage {
                apply_wr: false,
                ignore_effects: false,
            },
        };
        let mut spec = expansion_spec(vec![Instr::TargetedHits(hits)]);
        spec.card_defs[1].passive = PassiveEffect::CoinFlipPreventAttackDamage;
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        run_main_program(&mut st, &spec);
        m7c_flip(&mut st, &spec, ChanceKind::TargetHitCoin, 0);
        assert_eq!(st.board[9].damage, 0);
        m7c_flip(&mut st, &spec, ChanceKind::TargetHitCoin, 1);
        m7c_flip(&mut st, &spec, ChanceKind::DamagePreventCoin, 0);
        assert_eq!(st.board[10].damage, 30);
        hits.all_matching = false;
        hits.per_slot_coin = false;
        hits.kind = HitKind::Counters;
        hits.base = 1;
        hits.per_unit = 0;
        let spec = expansion_spec(vec![Instr::TargetedHits(hits)]);
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
        assert_eq!(st.board[9].damage, 0);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
        assert_eq!(st.board[9].damage, 20);
    }

    #[test]
    fn m7c_ko_trigger_resolves_before_either_prize_or_promotion() {
        let mut spec = expansion_spec(vec![
            Instr::FlipCoinJump { on_tails_pc: 2 },
            Instr::ActOnAttacker {
                action: crate::bytecode::AttackerAction::KnockOut,
            },
        ]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 220;
        spec.card_defs[0].trigger = Some(crate::TriggerDef {
            kind: TriggerKind::OnHostKnockedOutByOppAttack,
            optional: false,
            named_group_bit: None,
            program: ProgramId(0),
        });
        let mut st = ready_main_state(&spec, 3);
        for who in [Seat::P0, Seat::P1] {
            move_def_deck_to_bench(&mut st, &spec, who, CardDefId(1));
        }
        selection_step(&mut st, &spec, Action::Attack { attack_idx: 0 });
        assert_eq!(st.phase(), Phase::AwaitChance);
        let before = [Seat::P0, Seat::P1].map(|s| st.piles[prize_pile(s)].len);
        assert_eq!(before, [spec.format.prizes_per_seat; 2]);
        let mut tails = st.snapshot();
        m7c_flip(&mut tails, &spec, ChanceKind::VmCoinFlip, 0);
        assert!(tails.board[0].is_occupied());
        assert_eq!(tails.piles[prize_pile(Seat::P1)].len, before[1]);
        m7c_flip(&mut st, &spec, ChanceKind::VmCoinFlip, 1);
        assert!(!st.board[0].is_occupied() && !st.board[9].is_occupied());
        for s in [Seat::P0, Seat::P1] {
            assert_eq!(st.piles[prize_pile(s)].len + 1, before[s as usize]);
        }
        assert_eq!(st.chooser(), Seat::P1);
    }

    #[test]
    fn hidden_stat_allows_an_intentional_miss_in_a_single_hp_catalog() {
        let mut spec = expansion_spec(vec![
            Instr::GuessHiddenStat,
            Instr::JumpIf {
                cond: Condition::LastCountPositive,
                target_pc: 4,
            },
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
            Instr::Halt,
            Instr::Draw {
                seat: RelSeat::Opponent,
                count: 1,
            },
        ]);
        for def in &mut spec.card_defs {
            if def.supertype == Supertype::Creature {
                def.hp = 100;
            }
        }
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(0));
        run_main_program(&mut st, &spec);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(0),
            },
        );
        for seed in 0..8 {
            let state = st.clone_with_permuted_hidden(&spec, Seat::P1, seed);
            assert_eq!(
                state.legal_actions(&spec).as_slice(),
                &[Action::GuessHp { hp: 0 }, Action::GuessHp { hp: 100 }]
            );
            for (hp, recipient) in [(0, Seat::P0), (100, Seat::P1)] {
                let mut resolved = state.snapshot();
                selection_step(&mut resolved, &spec, Action::GuessHp { hp });
                for seat in [Seat::P0, Seat::P1] {
                    assert_eq!(
                        resolved.piles[hand_pile(seat)].len,
                        state.piles[hand_pile(seat)].len + u8::from(seat == recipient)
                    );
                }
            }
        }
    }

    #[test]
    fn m7c_counted_moves_and_public_conditions() {
        let spec = expansion_spec(vec![
            Instr::DiscardHandExactly {
                seat: RelSeat::Opponent,
                count: 1,
            },
            Instr::DiscardTopDeckCountMatching {
                seat: RelSeat::Actor,
                count: 2,
                filter: CardFilter::BasicEnergy,
            },
            Instr::HealActivePerLastCount { per_card: 10 },
            Instr::DrawUntilBoardCount {
                seat: RelSeat::Opponent,
                filter: BoardFilter::Any,
            },
        ]);
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        for id in [1, 2, 3] {
            move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(id));
        }
        for id in [3, 2] {
            let card = take_from_deck(&mut st, &spec, Seat::P0, id);
            st.push_pile_front(deck_pile(Seat::P0), card, Zone::Deck, 0);
        }
        st.board[0].damage = 20;
        run_main_program(&mut st, &spec);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(3),
            },
        );
        assert_eq!(st.board[0].damage, 10);
        for condition in [
            Condition::HandSizesEqual,
            Condition::HandSize {
                seat: RelSeat::Opponent,
                cmp: crate::bytecode::Comparison::Eq,
                n: 2,
            },
            Condition::HostRemainingHpAtMost(190),
            Condition::HostMatches(BoardFilter::Basic),
            Condition::ActiveMatches {
                seat: RelSeat::Opponent,
                filter: BoardFilter::Basic,
            },
        ] {
            assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, condition));
        }
        assert_opp_noninterference(&st, &spec, Seat::P0);
        assert_opp_noninterference(&st, &spec, Seat::P1);
    }

    #[test]
    fn m7b_selection_pair_is_private_until_joint_reveal_and_single_shuffle() {
        let spec = expansion_spec(vec![Instr::SearchDeckPairToHand {
            first: CardFilter::Stadium,
            second: CardFilter::AnyEnergy,
        }]);
        let mut st = ready_main_state(&spec, 3);
        // Selecting a publicly known top card must not disclose that it was selected.
        let top = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.push_pile_front(deck_pile(Seat::P0), top, Zone::Deck, REVEAL_PUBLIC);
        run_main_program(&mut st, &spec);
        let before = st.player_view(&spec, Seat::P1);
        let mut skipped = st.snapshot();
        selection_step(&mut skipped, &spec, Action::Done);
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(3),
            },
        );
        let during = st.player_view(&spec, Seat::P1);
        let mut expected = before.clone();
        assert_eq!(before.prompt_context, Some([1, NONE_U8, NONE_U8]));
        expected.prompt_context = Some([2, NONE_U8, NONE_U8]);
        assert_eq!(expected, during);
        assert_ne!(before.infoset_hash(), during.infoset_hash());
        assert_eq!(
            st.player_view(&spec, Seat::P0).prompt_context,
            expected.prompt_context
        );
        assert_eq!(skipped.player_view(&spec, Seat::P1), during);
        let ids = core::array::from_fn(|i| i as i32);
        assert_eq!(
            skipped.visible_card_refs(&spec, Seat::P1, &ids),
            st.visible_card_refs(&spec, Seat::P1, &ids)
        );
        assert_ne!(
            skipped.player_view(&spec, Seat::P0),
            st.player_view(&spec, Seat::P0)
        );
        assert_eq!(
            st.player_view(&spec, Seat::P0).own_selected_search_card,
            Some(CardDefId(3))
        );
        selection_step(
            &mut st,
            &spec,
            Action::ChooseCardDef {
                def_id: CardDefId(2),
            },
        );
        let after = st.player_view(&spec, Seat::P1);
        assert_eq!(after.opp_revealed_hand, [CardDefId(2), CardDefId(3)]);
        assert_eq!(after.public_events.len(), before.public_events.len() + 2);
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();

        selection_step(&mut skipped, &spec, Action::Done);
        assert_eq!(skipped.phase(), Phase::AwaitChance);
        assert_eq!(skipped.player_view(&spec, Seat::P1).opp_hand_len, 0);
    }

    #[test]
    fn m7b_selection_hand_owner_chooses_and_filtered_healing_applies_only_to_matches() {
        let spec = expansion_spec(vec![
            Instr::DiscardHandDownTo { seat: RelSeat::Opponent, target_size: 1 },
            Instr::HealBoardFiltered { filter: BoardFilter::BenchOnly, amount: 30 },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        st.board[0].damage = 10;
        st.board[9].damage = 20;
        st.board[bench].damage = 40;
        for def_id in [1, 2, 3] {
            move_def_deck_to_hand(&mut st, &spec, Seat::P1, CardDefId(def_id));
        }
        run_main_program(&mut st, &spec);
        assert_eq!(st.chooser(), Seat::P1);
        assert!(st.player_view(&spec, Seat::P0).legal_actions.is_empty());
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        for def_id in [3, 1] {
            selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(def_id) });
        }
        assert_eq!(st.player_view(&spec, Seat::P1).own_hand, [CardDefId(2)]);
        assert_eq!([st.board[0].damage, st.board[bench].damage, st.board[9].damage], [10, 10, 20]);
        assert_eq!(st.chooser(), Seat::P0);
    }

    #[test]
    fn m7b_selection_board_discard_filters_and_scales_by_cards() {
        let mut spec = expansion_spec(vec![
            Instr::DiscardOwnBoardEnergyFiltered {
                filter: CardFilter::EnergyProviding(Element::Fire), board_filter: BoardFilter::BenchOnly, min: 1, max: 2,
            },
            Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
        ]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(3);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, bench);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, bench);
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
        assert_eq!(st.legal_actions(&spec).len(), 2);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
        selection_step(&mut st, &spec, Action::Done);
        assert_eq!(st.board[9].damage, 10);
        assert_eq!(st.attached_energy_units(&spec, bench), 1);
        assert!(st.slot_has_tool(bench));
    }

    #[test]
    fn m7b_selection_host_units_count_provision_at_source_and_fix_one_recipient() {
        for moving in [false, true] {
            let mut spec = expansion_spec(vec![if moving {
                Instr::MoveHostEnergyUnitsToChosenBench { units: 3 }
            } else {
                Instr::DiscardHostEnergyByUnits {
                    min_units: 3,
                    element: None,
                    to_deck: false,
                }
            }]);
            spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
            let mut st = ready_main_state(&spec, 3);
            let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
            st.evolve_slot(&spec, 0, evo);
            let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
            attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
            attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
            run_main_program(&mut st, &spec);
            if moving {
                selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
            }
            selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
            assert_eq!(st.prompt_remaining_energy_units(&spec), Some(0));
            selection_step(&mut st, &spec, Action::Done);
            assert_eq!(st.phase(), Phase::Main);
            assert_eq!(st.attached_energy_units(&spec, 0), 1);
            assert_eq!(st.attached_energy_units(&spec, bench), u8::from(moving));
            assert_eq!(st.piles[discard_pile(Seat::P0)].len, u8::from(!moving));
        }

        let spec = expansion_spec(vec![Instr::MoveHostEnergyUnitsToChosenBench { units: 3 }]);
        let mut st = ready_main_state(&spec, 3);
        let a = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        for id in [2, 4, 2] {
            attach_from_deck(&mut st, &spec, Seat::P0, id, 0);
        }
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: b as u8 });
        for (idx, id) in [2, 2, 4].into_iter().enumerate() {
            for viewer in [Seat::P0, Seat::P1] {
                let view = st.player_view(&spec, viewer);
                assert_eq!(view.remaining_energy_units, Some(3 - idx as u8));
                assert_eq!(view.prompt_context, Some([2, 0, b as u8]));
                let mut other = view.clone();
                other.remaining_energy_units = Some(4);
                assert_ne!(view.infoset_hash(), other.infoset_hash());
            }
            selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(id) });
        }
        assert_eq!(st.attached_energy_units(&spec, a), 0);
        assert_eq!(st.attached_energy_units(&spec, b), 3);
    }

    #[test]
    fn m7b_selection_energy_transfers_use_provided_element_and_distinct_opposing_slots() {
        let mut spec = expansion_spec(vec![
            Instr::MoveAttachedEnergyFiltered { element: Element::Water },
            Instr::MoveOppEnergyBetweenOppSlots,
        ]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(1);
        let mut st = ready_main_state(&spec, 3);
        let a = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        attach_from_deck(&mut st, &spec, Seat::P1, 2, b);
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(4) }]);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(4) });
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: a as u8 });
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: b as u8 });
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 9 }]);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 9 });
        assert_eq!(st.attached_energy_units(&spec, a), 1);
        assert_eq!(st.attached_energy_units(&spec, b), 0);
        assert_eq!(st.attached_energy_units(&spec, 9), 1);
    }

    #[test]
    fn m7b_selection_deck_evolution_gates_by_public_timing_and_follows_one_lineage() {
        let mut spec = expansion_spec(vec![Instr::SearchAndEvolveFromDeck]);
        spec.card_defs[1].stage = Some(Stage::Stage1);
        spec.card_defs[1].evolves_from_species = Some(spec.card_defs[0].species_id);
        spec.card_defs[6].evolves_from_species = Some(spec.card_defs[1].species_id);

        for (turn, turn_entered) in [(1, 0), (2, 0), (3, 3)] {
            let mut st = ready_main_state(&spec, turn);
            st.board[0].turn_entered = turn_entered;
            assert!(!st.can_search_and_evolve(&spec, Seat::P0));
            run_main_program(&mut st, &spec);
            assert_eq!(st.phase(), Phase::Main);
        }
        let mut st = ready_main_state(&spec, 3);
        let fresh = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        run_main_program(&mut st, &spec);
        let mut fail = st.snapshot();
        selection_step(&mut fail, &spec, Action::Done);
        assert_eq!(fail.phase(), Phase::AwaitChance);
        assert_eq!(fail.evo_depth(0), 0);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(1) });
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 0 }]);
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: 0 });
        let mut stop = st.snapshot();
        selection_step(&mut stop, &spec, Action::Done);
        assert_eq!(stop.evo_depth(0), 1);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(6) });
        assert_eq!(st.evo_depth(0), 2);
        assert_eq!(st.evo_depth(fresh), 0);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_selection_zero_rest_preserves_deck_order_and_random_stream() {
        let spec = expansion_spec(vec![Instr::TopDeckPick {
            look: 1, min: 1, max: 1, filter: CardFilter::Any, rest_dest: TopDeckRest::ShuffleIntoDeck,
            reveal_public: true, dest: PickDest::ActorHand,
        }]);
        let mut st = ready_main_state(&spec, 3);
        let deck = pile_defs(&st, &spec, deck_pile(Seat::P0));
        let rng = st.header.rng_counter;
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: deck[0] });
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.header.rng_counter, rng);
        assert_eq!(pile_defs(&st, &spec, deck_pile(Seat::P0)), deck[1..]);
    }

    #[test]
    fn m7b_prize_redeal_hides_partial_group_and_preserves_exact_positions() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let seat = Seat::P0;
        let deck = deck_pile(seat);
        let mut left = ready_main_state(&spec, 3);
        let first = take_from_deck(&mut left, &spec, seat, 5);
        let second = take_from_deck(&mut left, &spec, seat, 2);
        let exact = take_from_deck(&mut left, &spec, seat, 3);
        left.push_pile_front(deck, first, Zone::Deck, 0);
        left.push_pile_front(deck, second, Zone::Deck, 0);
        for c in [first, second] {
            left.cards[c.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
        }
        left.push_pile_front(deck, exact, Zone::Deck, REVEAL_PUBLIC);
        let mut right = left.snapshot();
        right.remove_from_pile(deck, second);
        right.remove_from_pile(deck, exact);
        right.remove_from_pile(deck, first);
        right.push_pile_front(deck, second, Zone::Deck, 0);
        right.push_pile_front(deck, first, Zone::Deck, 0);
        right.push_pile_front(deck, exact, Zone::Deck, REVEAL_PUBLIC);
        for st in [&mut left, &mut right] {
            run_main_program(st, &spec);
            assert_eq!(st.advance(&spec), crate::StepOutcome::Chance {
                spec: crate::ChanceSpec::MacroShuffle {seat, pile_len: 2}, outcomes: 1,
            });
            st.apply_chance(&spec, 0).unwrap();
            st.verify_invariants().unwrap();
            for viewer in [Seat::P0, Seat::P1] {
                let view = st.player_view(&spec, viewer);
                assert_eq!(view.known_prizes[0], [(0, CardDefId(3))]);
                assert!(view.known_prize_groups[0].is_empty());
                let group = &view.mixed_prize_groups[0][0];
                assert_eq!(group.deck, (0, 1));
                assert_eq!(group.prizes, (1, 1));
                assert_eq!(group.members, [CardDefId(2), CardDefId(5)]);
                let sampled: std::collections::BTreeSet<_> = (0..32).map(|seed| {
                    let copy = st.clone_with_permuted_hidden(&spec, viewer, seed);
                    spec.def_id_of(CardId(copy.piles[deck].head))
                }).collect();
                assert_eq!(sampled, [CardDefId(2), CardDefId(5)].into_iter().collect());
                assert_opp_noninterference(st, &spec, viewer);
            }
        }
        for viewer in [Seat::P0, Seat::P1] {
            assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
            let ext = core::array::from_fn(|i| i as i32);
            assert_eq!(left.visible_card_refs(&spec, viewer, &ext), right.visible_card_refs(&spec, viewer, &ext));
        }
    }

    #[test]
    fn m7b_prize_redeal_partial_observer_samples_union_and_variable_unknowns() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let owner = Seat::P0;
        let viewer = owner.opponent();
        let build = |ids: [u16; 3]| {
            let mut st = ready_main_state(&spec, 3);
            let deck = deck_pile(owner);
            let cards = ids.map(|id| take_from_deck(&mut st, &spec, owner, id));
            for &card in cards.iter().rev() {
                st.push_pile_front(deck, card, Zone::Deck, 0);
                st.cards[card.0 as usize].flags = 1 | if spec.def_id_of(card) == CardDefId(5) {
                    crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                } else { 0 };
            }
            run_main_program(&mut st, &spec);
            st.apply_chance(&spec, 0).unwrap();
            st.verify_invariants().unwrap();
            st
        };
        // The named member occupies opposite sides of the cut; the other member
        // identity differs. Neither fact belongs to the nonowner's information set.
        let mut left = build([2, 3, 5]);
        let mut right = build([5, 2, 4]);
        let obs = left.player_view(&spec, viewer);
        assert_eq!(obs, right.player_view(&spec, viewer));
        let group = &obs.mixed_prize_groups[0][0];
        assert_eq!((group.deck, group.prizes), ((0, 1), (0, 2)));
        assert_eq!(group.members, [CardDefId(5)]);
        let mut covered = [false; 2];
        let mut partners = std::collections::BTreeSet::new();
        let ids = core::array::from_fn(|i| i as i32);
        for seed in 0..64 {
            let sample = left.clone_with_permuted_hidden(&spec, viewer, seed);
            let other = right.clone_with_permuted_hidden(&spec, viewer, seed);
            sample.verify_invariants().unwrap();
            assert_eq!(sample.player_view(&spec, viewer), obs);
            assert_eq!(sample.visible_card_refs(&spec, viewer, &ids), other.visible_card_refs(&spec, viewer, &ids));
            for p in [deck_pile(owner), prize_pile(owner), hand_pile(owner)] {
                assert_eq!(pile_defs(&sample, &spec, p), pile_defs(&other, &spec, p));
            }
            let deck_head = spec.def_id_of(CardId(sample.piles[deck_pile(owner)].head));
            let mut group = pile_defs(&sample, &spec, prize_pile(owner));
            group.push(deck_head);
            assert!(group.contains(&CardDefId(5)));
            covered[usize::from(deck_head == CardDefId(5))] = true;
            partners.extend(group.into_iter().filter(|&id| id != CardDefId(5)));
        }
        assert_eq!(covered, [true, true]);
        assert!(partners.len() > 3);

        // A private draw from outside the group preserves it for both viewers.
        for state in [&mut left, &mut right] {
            let outside = take_from_deck(state, &spec, owner, 1);
            state.push_pile_front(deck_pile(owner), outside, Zone::Deck, REVEAL_PUBLIC);
            state.draw_cards(owner, 1);
            assert_eq!(state.player_view(&spec, viewer).mixed_prize_groups[0][0], *group);
        }
        // Drawing a group member privately must not announce whether the named one
        // left. The owner sees the draw and retains the remaining prize multiset.
        for state in [&mut left, &mut right] {
            state.draw_cards(owner, 1);
            state.verify_invariants().unwrap();
            let own = state.player_view(&spec, owner);
            assert_eq!(own.known_prize_groups[0][0].1, 2);
            assert_opp_noninterference(state, &spec, owner);
            assert_opp_noninterference(state, &spec, viewer);
        }
        assert_eq!(left.player_view(&spec, viewer), right.player_view(&spec, viewer));
    }

    #[test]
    fn m7b_prize_redeal_public_pop_preserves_other_partial_members() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let owner = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let deck = deck_pile(owner);
        let cards = [2, 3, 4, 5].map(|id| take_from_deck(&mut st, &spec, owner, id));
        for (i, &card) in cards.iter().enumerate().rev() {
            st.push_pile_front(deck, card, Zone::Deck, 0);
            st.cards[card.0 as usize].flags = 1 | if i == 0 || i == 2 {
                crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
            } else { 0 };
        }
        run_main_program(&mut st, &spec);
        st.apply_chance(&spec, 0).unwrap();
        let card = st.pop_pile_front(deck).unwrap();
        st.on_public_deck_pop_positional(&spec, owner, card);
        st.push_pile_back(discard_pile(owner), card, Zone::Discard, REVEAL_PUBLIC);
        let obs = st.player_view(&spec, owner.opponent());
        let group = &obs.mixed_prize_groups[0][0];
        assert_eq!((group.deck, group.prizes), ((0, 1), (0, 2)));
        assert_eq!(group.members, [CardDefId(2)]);
        assert_opp_noninterference(&st, &spec, owner.opponent());
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_prize_redeal_preserves_asymmetric_partial_and_singleton_knowledge() {
        use crate::state::{REVEAL_KNOWN_NOT_PRIZE, REVEAL_OWNER_GROUP_UNKNOWN};
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let seat = Seat::P0;
        let opp = seat.opponent();
        let deck = deck_pile(seat);
        let prizes = prize_pile(seat);
        let mut st = ready_main_state(&spec, 3);
        while let Some(c) = st.pop_pile_front(prizes) {
            st.push_pile_back(deck, c, Zone::Deck, 0);
        }
        let [a,b,c,top] = [2,3,4,5].map(|d| take_from_deck(&mut st, &spec, seat, d));
        for (card, vis) in [(a, reveal_bit_for(seat)), (b, reveal_bit_for(opp)), (c, 0)] {
            st.push_pile_back(prizes, card, Zone::Prizes, vis);
        }
        let mut singleton = st.snapshot();
        for card in [a,c] {
            singleton.remove_from_pile(prizes, card);
            singleton.push_pile_back(deck, card, Zone::Deck, 0);
        }
        singleton.push_pile_back(deck, top, Zone::Deck, 0);
        singleton.replace_prizes_from_deck(seat);
        let row = &singleton.cards[b.0 as usize];
        assert_eq!(row.reveal_mask & (REVEAL_PUBLIC | reveal_bit_for(seat) | reveal_bit_for(opp)), reveal_bit_for(opp));
        assert_eq!(singleton.piles[deck].tail, b.0);
        assert!(singleton.player_view(&spec, seat).own_deck_known_bottom_groups.is_empty());
        assert_eq!(singleton.player_view(&spec, opp).opp_deck_known_bottom_groups.last().unwrap().2, [CardDefId(3)]);

        while let Some(card) = st.pop_pile_front(deck) {
            st.push_pile_back(discard_pile(seat), card, Zone::Discard, REVEAL_PUBLIC);
        }
        st.push_pile_back(deck, top, Zone::Deck, 0);
        st.replace_prizes_from_deck(seat);
        st.verify_invariants().unwrap();
        for (viewer, known) in [(seat, a), (opp, b)] {
            let obs = st.player_view(&spec, viewer);
            let group = &obs.mixed_prize_groups[0][0];
            assert_eq!((group.deck, group.prizes), ((0, 1), (1, 2)));
            assert_eq!(group.members, [spec.def_id_of(known)]);
            let mut locs = std::collections::BTreeSet::new();
            for seed in 0..64 {
                let sample = st.clone_with_permuted_hidden(&spec, viewer, seed);
                sample.verify_invariants().unwrap();
                assert_eq!(sample.player_view(&spec, viewer), obs);
                locs.insert(sample.cards[known.0 as usize].zone);
            }
            assert_eq!(locs, [Zone::Deck as u8, Zone::Prizes as u8].into_iter().collect());
        }
        assert_eq!(st.cards[a.0 as usize].reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN, 0);
        assert_ne!(st.cards[b.0 as usize].reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN, 0);
        st.conceal_opp_deck_positions_preserving_non_prize(seat);
        assert!(st.player_view(&spec, opp).mixed_prize_groups[0].is_empty());
        assert_eq!(st.player_view(&spec, seat).mixed_prize_groups[0][0].members,[CardDefId(2)]);
        for member in [a,b,c] {
            assert_eq!(st.cards[member.0 as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE, 0);
        }
    }

    #[test]
    fn m7b_prize_redeal_private_prize_pop_does_not_exclude_the_taken_identity() {
        use crate::state::{BOTTOM_GROUP_MEMBER_PUBLIC, REVEAL_KNOWN_NOT_PRIZE};
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let owner = Seat::P0;
        let viewer = owner.opponent();
        let deck = deck_pile(owner);
        let prize = prize_pile(owner);
        let mut state = ready_main_state(&spec, 3);
        while let Some(c) = state.pop_pile_front(prize) { state.push_pile_back(deck,c, Zone::Deck,0); }
        let [known, other] = [3,5].map(|d| take_from_deck(&mut state,&spec,owner,d));
        let mut twin = state.snapshot();
        for (st, cards) in [(&mut state, [known, other]), (&mut twin, [other, known])] {
            for card in cards {
                st.push_pile_back(prize,card,Zone::Prizes,0);
                st.cards[card.0 as usize].flags = 1 | if card == known { BOTTOM_GROUP_MEMBER_PUBLIC } else { 0 };
            }
            let card = st.pop_pile_front(prize).unwrap();
            st.on_private_group_pop(prize, card);
            st.push_pile_back(hand_pile(owner),card,Zone::Hand,reveal_bit_for(owner));
            assert_eq!(st.cards[known.0 as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE, 0);
            assert_opp_noninterference(st,&spec,viewer);
        }
        assert_eq!(state.player_view(&spec,viewer),twin.player_view(&spec,viewer));
        let mut can_be_prize = false;
        for seed in 0..128 {
            let left = state.clone_with_permuted_hidden(&spec,viewer,seed);
            let right = twin.clone_with_permuted_hidden(&spec,viewer,seed);
            assert_eq!(pile_defs(&left,&spec,prize),pile_defs(&right,&spec,prize));
            can_be_prize |= left.cards[known.0 as usize].zone == Zone::Prizes as u8;
        }
        assert!(can_be_prize);
    }

    #[test]
    fn m7b_prize_redeal_partial_sampler_keeps_excluded_cards_out_of_prizes() {
        use crate::state::{BOTTOM_GROUP_MEMBER_PUBLIC, REVEAL_KNOWN_NOT_PRIZE};
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let owner = Seat::P0;
        let viewer = owner.opponent();
        let deck = deck_pile(owner);
        let mut st = ready_main_state(&spec,3);
        let [a,b,star,known] = [2,3,4,5].map(|d| take_from_deck(&mut st,&spec,owner,d));
        for card in [known,star,b,a] {
            st.push_pile_front(deck,card,Zone::Deck,0);
            st.cards[card.0 as usize].flags = 1 | if card == known { BOTTOM_GROUP_MEMBER_PUBLIC } else { 0 };
        }
        st.replace_prizes_from_deck(owner);
        st.cards[star.0 as usize].reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
        let other_star = take_from_deck(&mut st,&spec,owner,1);
        st.push_pile_back(hand_pile(owner),other_star,Zone::Hand,REVEAL_KNOWN_NOT_PRIZE | reveal_bit_for(owner));
        let mut sides = std::collections::BTreeSet::new();
        for seed in 0..96 {
            let sample = st.clone_with_permuted_hidden(&spec,viewer,seed);
            sample.verify_invariants().unwrap();
            for excluded in [star,other_star] {
                assert_ne!(sample.cards[excluded.0 as usize].zone, Zone::Prizes as u8);
                assert_ne!(sample.cards[excluded.0 as usize].reveal_mask & REVEAL_KNOWN_NOT_PRIZE, 0);
            }
            sides.insert(sample.cards[known.0 as usize].zone);
        }
        assert_eq!(sides,[Zone::Deck as u8, Zone::Prizes as u8].into_iter().collect());
    }

    #[test]
    fn m7b_prize_redeal_complete_group_keeps_unordered_members_and_replays() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        for id in [3, 5] {
            let card = take_from_deck(&mut st, &spec, seat, id);
            st.push_pile_front(deck_pile(seat), card, Zone::Deck, 0);
            st.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
        }
        run_main_program(&mut st, &spec);
        let mut replay = st.snapshot();
        st.apply_chance(&spec, 0).unwrap();
        replay.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.canonical_hash(&spec, true), replay.canonical_hash(&spec, true));
        for viewer in [Seat::P0, Seat::P1] {
            let v = st.player_view(&spec, viewer);
            assert!(v.known_prizes[0].is_empty());
            assert_eq!(v.known_prize_groups[0], [(0, 2, vec![CardDefId(3), CardDefId(5)])]);
            assert_opp_noninterference(&st, &spec, viewer);
            let heads: std::collections::BTreeSet<_> = (0..24).map(|seed| {
                let clone = st.clone_with_permuted_hidden(&spec, viewer, seed);
                spec.def_id_of(CardId(clone.piles[prize_pile(seat)].head))
            }).collect();
            assert_eq!(heads.len(), 2);
        }
        assert!(st.deck_multiset_known(seat));
    }

    #[test]
    fn m7b_prize_redeal_with_short_deck_hides_the_new_subset_even_after_a_search() {
        let spec = expansion_spec(vec![Instr::ReplacePrizesFromDeck]);
        let seat = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let prize = st.pop_pile_front(prize_pile(seat)).unwrap();
        let different = take_from_deck(&mut st, &spec, seat, 4);
        st.push_pile_back(prize_pile(seat), different, Zone::Prizes, 0);
        st.push_pile_back(deck_pile(seat), prize, Zone::Deck, 0);
        let deck_top = take_from_deck(&mut st, &spec, seat, 3);
        while let Some(c) = st.pop_pile_front(deck_pile(seat)) {
            st.push_pile_back(discard_pile(seat), c, Zone::Discard, REVEAL_PUBLIC);
        }
        st.push_pile_front(deck_pile(seat), deck_top, Zone::Deck, REVEAL_PUBLIC);
        st.mark_deck_multiset_known(seat);
        run_main_program(&mut st, &spec);
        st.apply_chance(&spec, 0).unwrap();
        assert!(!st.deck_multiset_known(seat));
        assert_eq!(st.piles[deck_pile(seat)].len, 1);
        assert_eq!(st.piles[prize_pile(seat)].len, 2);
        for viewer in [Seat::P0, Seat::P1] {
            let v = st.player_view(&spec, viewer);
            assert_eq!(v.known_prizes[0], [(0, CardDefId(3))]);
            if viewer == seat {
                let group = &v.mixed_prize_groups[0][0];
                assert_eq!(group.deck, (0, 1));
                assert_eq!(group.prizes, (1, 1));
                assert_eq!(group.members, [CardDefId(1), CardDefId(4)]);
            } else {
                assert!(v.mixed_prize_groups[0].is_empty());
            }
            assert!(v.own_deck_known_top.is_empty());
            assert!(v.own_deck_known_bottom_groups.is_empty());
            assert_opp_noninterference(&st, &spec, viewer);
            let possibilities: std::collections::BTreeSet<_> = (0..32).map(|seed| {
                let copy = st.clone_with_permuted_hidden(&spec, viewer, seed);
                spec.def_id_of(CardId(copy.piles[deck_pile(seat)].head))
            }).collect();
            assert_eq!(possibilities.len(), 2);
        }
    }

    #[test]
    fn m7b_selection_attachment_recipient_is_used_only_after_success() {
        let spec = expansion_spec(vec![
            Instr::PickFromZone { zone_owner: RelSeat::Actor, src: PickZone::Discard, filter: CardFilter::AnyEnergy,
                min: 0, max: 1, distinct_elements: false, dest: PickDest::AttachToChosenActorSlots, reveal_public: true },
            Instr::PlaceCountersOnSelectedSlot { counters: 2 },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        run_main_program(&mut st, &spec);
        assert_eq!(st.board[0].damage, 0);
        move_def_deck_to_discard(&mut st, &spec, Seat::P0, CardDefId(2));
        run_main_program(&mut st, &spec);
        selection_step(&mut st, &spec, Action::ChooseCardDef { def_id: CardDefId(2) });
        selection_step(&mut st, &spec, Action::ChooseSlot { slot: bench as u8 });
        assert_eq!(st.board[bench].damage, 20);
        assert_eq!(st.board[0].damage, 0);
        assert_eq!(st.attached_energy_units(&spec, bench), 1);
    }

    #[test]
    fn m7b_selection_raw_admission_rejects_incompatible_filters_and_bounds() {
        for instr in [
            Instr::DiscardOwnBoardEnergyFiltered { filter: CardFilter::AnyTrainer, board_filter: BoardFilter::Any, min: 0, max: 1 },
            Instr::DiscardOwnBoardEnergyFiltered { filter: CardFilter::AnyEnergy, board_filter: BoardFilter::Any, min: 2, max: 1 },
            Instr::HealBoardFiltered { filter: BoardFilter::Any, amount: 0 },
            Instr::MoveHostEnergyUnitsToChosenBench { units: 0 },
            Instr::DiscardHostEnergyByUnits {
                min_units: 0,
                element: None,
                to_deck: false,
            },
        ] {
            assert!(try_expansion_spec(vec![instr]).is_err());
        }
    }

    fn total_damage(st: &MatchState, seat: Seat) -> u16 {
        seat_slot_range(seat).map(|s| st.board[s].damage).sum()
    }

    #[test]
    fn m7b_filtered_card_and_board_predicates() {
        let mut spec = expansion_spec(vec![]);
        let mask = 1 << 31;
        spec.card_defs[0].trait_mask = mask;
        spec.card_defs[1].has_rule_box = true;
        spec.card_defs[5].trainer_kind = Some(TrainerKind::Supporter);
        spec.card_defs[5].trait_mask = mask;
        for (filter, yes, no) in [
            (CardFilter::HasSpecies(16), 5, 0),
            (CardFilter::BasicCreatureWithTrait(mask), 0, 5),
            (CardFilter::CreatureWithTrait(mask), 0, 5),
            (CardFilter::SupporterWithTrait(mask), 5, 0),
            (CardFilter::SupporterOrStadium, 3, 0),
            (CardFilter::BasicCreatureMaxHpOfElement { element: Element::Fire, max_hp: 200 }, 0, 1),
        ] {
            assert!(spec.card_defs[yes].matches_filter(filter));
            assert!(!spec.card_defs[no].matches_filter(filter));
            let (tag, param) = crate::engine::encode_filter(filter);
            assert_eq!(crate::engine::decode_filter(tag, param), filter);
        }
        assert!(spec.card_defs[5].matches_filter(CardFilter::SupporterOrStadium));
        assert!(!spec.card_defs[0].matches_filter(CardFilter::BasicCreatureMaxHpOfElement {
            element: Element::Fire, max_hp: 199,
        }));
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::ActiveAndRuleBox));
        assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveAndRuleBox));
        spec.card_defs[0].has_rule_box = true;
        assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveAndRuleBox));
        assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::ActiveWithTrait(mask)));
        assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::ActiveWithTrait(mask)));
        assert!(st.slot_matches_board_filter(&spec, bench, BoardFilter::BenchAndRuleBox));
        assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::BenchAndRuleBox));
        assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::BasicWithTrait(mask)));
        assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::BasicWithTrait(mask)));
        for slot in [0, bench] {
            assert!(st.slot_matches_board_filter(&spec, slot, BoardFilter::TwoSpecies(11, 12)));
            assert!(!st.slot_matches_board_filter(&spec, slot, BoardFilter::EvolutionOfElement(Element::Fire)));
        }
        let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.evolve_slot(&spec, 0, evo);
        assert!(st.slot_matches_board_filter(&spec, 0, BoardFilter::EvolutionOfElement(Element::Fire)));
        assert!(!st.slot_matches_board_filter(&spec, 0, BoardFilter::TwoSpecies(11, 12)));
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_distinct_and_repeat_damage_are_resolved_after_all_target_choices() {
        let mut spec = expansion_spec(vec![Instr::BenchSnipeFiltered {
            damage: 50, filter: BoardFilter::BenchAndRuleBox, ignore_wr_and_effects: true, max_targets: 3,
        }]);
        spec.card_defs[1].has_rule_box = true;
        spec.card_defs[1].is_tera = true;
        let mut st = ready_main_state(&spec, 3);
        let a = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let ignored = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).len(), 2);
        st.apply_action(&spec, Action::ChooseSlot { slot: a as u8 }).unwrap();
        assert_eq!(st.board[a].damage, 0);
        let (counts, remaining) = st.player_view(&spec, Seat::P1).pending_damage_allocation.unwrap();
        assert_eq!(counts[a - 9], 1);
        assert_eq!(remaining, 1);
        assert_eq!(st.legal_actions(&spec).len(), 1);
        assert_opp_noninterference(&st, &spec, Seat::P0);
        st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert_eq!((st.board[a].damage, st.board[b].damage, st.board[ignored].damage), (50, 50, 0));
        st.verify_invariants().unwrap();

        let mut spec = expansion_spec(vec![Instr::AllocateOppDamage { damage_per_pick: 20, picks: 6 }]);
        spec.card_defs[0].weakness = Some(Element::Fire);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.push_effect(Effect16 {
            kind: crate::EffectKind::ReduceDamageTakenHost as u8,
            subject_incarnation: st.board[9].incarnation,
            subject_seat: Seat::P1 as u8,
            expiry_turn: 5,
            param: 30,
            ..Default::default()
        });
        run_main_program(&mut st, &spec);
        for target in [9, bench, 9, 9, bench, 9] {
            assert_eq!(st.board[9].damage, 0);
            assert_opp_noninterference(&st, &spec, Seat::P0);
            st.apply_action(&spec, Action::ChooseSlot { slot: target as u8 }).unwrap();
        }
        assert_eq!((st.board[9].damage, st.board[bench].damage), (50, 40));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_scaled_damage_preserves_full_public_counts_and_rejects_private_reads() {
        let scaled = |scale| Instr::DealScaledDamageOpts {
            base: 0, per_unit: 1, scale, apply_weakness: false, apply_resistance: true, ignore_defender_effects: false,
        };
        let hidden = scaled(DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Hand, CardFilter::AnyEnergy));
        assert!(try_expansion_spec(vec![hidden]).is_err());
        assert_eq!(hidden.visibility(), crate::Visibility::Hidden);
        for scale in [
            DamageScale::HostEnergyOfElement(Some(Element::Fire)),
            DamageScale::BothActivesAttachedEnergy,
            DamageScale::OwnBoardEnergyOfElement(None),
            DamageScale::OwnBoardEnergyOfTwoElements(Element::Fire, Element::Metal),
        ] {
            let mut spec = expansion_spec(vec![scaled(scale)]);
            spec.card_defs[0].hp = 900;
            spec.card_defs[0].weakness = Some(Element::Fire);
            spec.card_defs[0].resistance = Some(Element::Fire);
            spec.card_defs[2].energy_amount = 200;
            let mut st = ready_main_state(&spec, 3);
            attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
            attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
            run_main_program(&mut st, &spec);
            assert_eq!(st.board[9].damage, 370, "{scale:?}");
            st.verify_invariants().unwrap();
            assert_opp_noninterference(&st, &spec, Seat::P0);
        }
    }

    #[test]
    fn m7b_damage_options_and_conditional_locks() {
        for (weakness, resistance, expected) in [
            (false, false, 50), (true, false, 100), (false, true, 20), (true, true, 70)
        ] {
            let mut spec = expansion_spec(vec![Instr::DealActiveDamageOpts {
                base: 50, apply_weakness: weakness, apply_resistance: resistance, ignore_defender_effects: false,
            }]);
            spec.card_defs[0].weakness = Some(Element::Fire);
            spec.card_defs[0].resistance = Some(Element::Fire);
            let mut st = ready_main_state(&spec, 3);
            run_main_program(&mut st, &spec);
            assert_eq!(st.board[9].damage, expected);
            st.verify_invariants().unwrap();
            assert_opp_noninterference(&st, &spec, Seat::P1);
        }
        for (kind, evolved, expected) in [
            (HostLockKind::PreventDamageFromBasic, false, 0),
            (HostLockKind::PreventDamageFromBasic, true, 60),
            (HostLockKind::PreventDamageFromEvolution, false, 60),
            (HostLockKind::PreventDamageFromEvolution, true, 0),
            (HostLockKind::OppOutgoingDamagePenalty(10), false, 40),
        ] {
            let mut spec = expansion_spec(vec![Instr::ApplyHostLock { kind, turns_ahead: 2 }]);
            spec.card_defs[0].weakness = Some(Element::Fire);
            let mut st = ready_main_state(&spec, 3);
            run_main_program(&mut st, &spec);
            if evolved {
                let evo = take_from_deck(&mut st, &spec, Seat::P1, 6);
                st.evolve_slot(&spec, 9, evo);
            }
            st.apply_active_attack_damage(&spec, Seat::P1, 30);
            assert_eq!(st.board[0].damage, expected, "{kind:?}, evolution={evolved}");
            st.verify_invariants().unwrap();
            assert_opp_noninterference(&st, &spec, Seat::P1);
        }
    }

    #[test]
    fn m7b_effect_knockout_neither_adds_counters_nor_counts_as_attack_damage() {
        let mut spec = expansion_spec(vec![
            Instr::KoOppActive,
            Instr::ChooseBoardSlot { seat: RelSeat::Actor, filter: BoardFilter::Any },
            Instr::DealActiveDamage { base: 200 },
        ]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut state = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut state, &spec, Seat::P1, CardDefId(1));
        state.board[9].damage = 20;
        state.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        for viewer in [Seat::P0, Seat::P1] {
            let view = state.player_view(&spec, viewer);
            let defender = view.board[9].as_ref().unwrap();
            assert!(defender.pending_effect_ko);
            assert_eq!(defender.damage, 20);
            assert_opp_noninterference(&state, &spec, viewer);
        }
        state.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        assert!(!state.board[9].is_occupied());
        assert!(!state.settled_main_history().ko_by_attack[1]);
        state.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_ko_predicates_protection_and_target_minimum() {
        let mut spec = expansion_spec(vec![Instr::KoOppActive]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 3);
        st.board[9].damage = 20;
        st.board[9].special_conditions = COND_POISONED;
        for (cond, expected) in [
            (Condition::OppActiveHasSpecialCondition, true), (Condition::OppActiveDamageCountersEqual(2), true),
            (Condition::OppActiveDamageCountersEqual(3), false),
        ] {
            assert_eq!(st.eval_condition(&spec, Seat::P0, Some(0), 0, cond), expected);
        }
        let mut shielded = st.clone();
        shielded.push_effect(Effect16 {
            kind: crate::EffectKind::PreventDamageAndEffectsHost as u8,
            subject_incarnation: shielded.board[9].incarnation,
            subject_seat: Seat::P1 as u8, expiry_turn: 5, ..Default::default()
        });
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        shielded.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert!(!st.board[9].is_occupied());
        assert!(shielded.board[9].is_occupied());
        st.verify_invariants().unwrap();
        shielded.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P0);

        let spec = expansion_spec(vec![Instr::MultiplyOppCounters { min_targets: 3, max_targets: 3, multiplier: 2 }]);
        let mut st = ready_main_state(&spec, 3);
        st.board[9].damage = 30;
        run_main_program(&mut st, &spec);
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[9].damage, 60);
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P0);
    }

    #[test]
    fn m7b_defender_choice_and_attack_lock_survive_prompt_boundaries() {
        let mut spec = expansion_spec(vec![
            Instr::SwitchActiveFiltered { seat: RelSeat::Opponent, chooser: RelSeat::Opponent, filter: BoardFilter::HasSpecies(12) },
            Instr::LockChosenOppAttackSlot,
        ]);
        spec.card_defs[1].attacks[1] = spec.card_defs[1].attacks[0];
        let mut st = ready_main_state(&spec, 3);
        let eligible = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
        let inc = st.board[eligible].incarnation;
        run_main_program(&mut st, &spec);
        assert_eq!(st.chooser(), Seat::P1);
        assert_eq!(st.legal_actions(&spec).len(), 1);
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.apply_action(&spec, Action::ChooseSlot { slot: eligible as u8 }).unwrap();
        assert_eq!(st.chooser(), Seat::P0);
        assert_eq!(st.legal_actions(&spec).len(), 2);
        st.apply_action(&spec, Action::ChooseCount { count: 1 }).unwrap();
        assert_eq!(st.board[9].incarnation, inc);
        st.header.active_seat = Seat::P1 as u8;
        st.header.chooser = Seat::P1 as u8;
        assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }));
        assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
        st.swap_active_with_bench(Seat::P1, eligible);
        assert!(!st.has_lasting_effect(crate::EffectKind::CantUseAttackSlot, Seat::P1, inc));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7b_attached_damage_trigger_follows_attacker_after_switch() {
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 30 },
            Instr::SwitchActive { seat: RelSeat::Actor },
        ]);
        spec.programs.push(CompiledProgram::from_instrs(vec![], vec![
            Instr::PlaceCountersOnSelectedSlot { counters: 4 }, Instr::Halt,
        ]));
        spec.card_defs[5].trigger = Some(TriggerDef {
            kind: TriggerKind::OnActiveDamagedByOppAttack, optional: false, named_group_bit: None, program: ProgramId(1),
        });
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_opp_noninterference(&st, &spec, Seat::P0);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!((st.board[0].damage, st.board[bench].damage), (0, 40));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_conditions_and_board_filters() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].has_rule_box = true;
        spec.card_defs[1].has_rule_box = true;
        spec.card_defs[1].trait_mask = 1 << 3;
        let seat = Seat::P0;
        let act = active_slot(seat);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, seat, CardDefId(1));
        assert!(st.eval_condition(&spec, seat, Some(act), 0, Condition::HostIsActive));
        assert!(!st.eval_condition(&spec, seat, Some(bench), 0, Condition::HostIsActive));
        assert!(!st.eval_condition(&spec, seat, None, 0, Condition::HostIsActive));
        let poisoned = Condition::HostHasCondition(COND_POISONED);
        assert!(!st.eval_condition(&spec, seat, Some(act), 0, poisoned));
        st.board[act].special_conditions = COND_POISONED;
        assert!(st.eval_condition(&spec, seat, Some(act), 0, poisoned));
        assert!(!st.eval_condition(&spec, seat, Some(act), 0, Condition::HostHasCondition(COND_CONFUSED)));
        assert!(!st.eval_condition(&spec, seat, Some(bench), 0, poisoned));

        let no_trait = BoardFilter::RuleBoxWithoutTrait(1 << 3);
        assert!(st.slot_matches_board_filter(&spec, act, no_trait));
        assert!(!st.slot_matches_board_filter(&spec, bench, no_trait));
        let fire_trait = BoardFilter::HasTraitAndElement(1 << 27, Element::Fire);
        assert!(st.slot_matches_board_filter(&spec, act, fire_trait));
        assert!(!st.slot_matches_board_filter(&spec, act, BoardFilter::HasTraitAndElement(1 << 27, Element::Water)));
        assert!(!st.slot_matches_board_filter(&spec, bench, fire_trait));
        assert!(!st.slot_matches_board_filter(&spec, act, BoardFilter::Evolution));
        let evo = take_from_deck(&mut st, &spec, seat, 6);
        st.evolve_slot(&spec, act, evo);
        assert!(st.slot_matches_board_filter(&spec, act, BoardFilter::Evolution));
        assert!(!st.slot_matches_board_filter(&spec, bench, BoardFilter::Evolution));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_damage_scales_count_public_board_state() {
        type Setup = fn(&mut MatchState, &MatchSpec);
        let cases: [(DamageScale, Setup, u16); 8] = [
            (DamageScale::BothBenchCount, |st, spec| {
                move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
                move_def_deck_to_bench(st, spec, Seat::P1, CardDefId(1));
                move_def_deck_to_bench(st, spec, Seat::P1, CardDefId(1));
            }, 30),
            (DamageScale::BothActivesAttachedEnergy, |st, spec| {
                attach_from_deck(st, spec, Seat::P0, 2, 0);
                attach_from_deck(st, spec, Seat::P1, 2, 9);
                attach_from_deck(st, spec, Seat::P1, 4, 9);
                // Bench energy is not counted.
                let b = move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
                attach_from_deck(st, spec, Seat::P0, 2, b);
            }, 30),
            (DamageScale::HostDamageCounters, |st, _| st.board[0].damage = 40, 40),
            (DamageScale::OppPrizesTaken, |st, _| {
                let p = st.pop_pile_front(prize_pile(Seat::P1)).unwrap();
                st.push_pile_back(hand_pile(Seat::P1), p, Zone::Hand, reveal_bit_for(Seat::P1));
                // Own prizes taken are irrelevant.
                let p = st.pop_pile_front(prize_pile(Seat::P0)).unwrap();
                st.push_pile_back(hand_pile(Seat::P0), p, Zone::Hand, reveal_bit_for(Seat::P0));
            }, 10),
            (DamageScale::OwnBoardEnergyOfElement(Some(Element::Fire)), own_board_energy, 20),
            (DamageScale::OwnBoardEnergyOfElement(None), own_board_energy, 30),
            (DamageScale::OwnBoardEnergyOfElement(Some(Element::Water)), own_board_energy, 0),
            (DamageScale::BothBenchCount, |_, _| {}, 0),
        ];
        fn own_board_energy(st: &mut MatchState, spec: &MatchSpec) {
            attach_from_deck(st, spec, Seat::P0, 2, 0);
            attach_from_deck(st, spec, Seat::P0, 4, 0);
            let b = move_def_deck_to_bench(st, spec, Seat::P0, CardDefId(1));
            attach_from_deck(st, spec, Seat::P0, 2, b);
            // Opponent energy is not counted.
            let (p1_slot, p1_energy) = (active_slot(Seat::P1), 2);
            let card = take_from_deck(st, spec, Seat::P1, p1_energy);
            st.attach_card_to_slot(p1_slot, card, Zone::AttachedEnergy);
        }
        for (scale, setup, expected) in cases {
            let spec = expansion_spec(vec![Instr::DealScaledDamage {
                base: 0,
                per_unit: 10,
                scale,
                ignore_defender_effects: true,
            }]);
            let mut st = ready_main_state(&spec, 3);
            setup(&mut st, &spec);
            run_main_program(&mut st, &spec);
            assert_eq!(st.phase(), Phase::Main, "{scale:?}");
            assert_eq!(st.board[active_slot(Seat::P1)].damage, expected, "{scale:?}");
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn m6a_bottom_deck_pick_takes_only_bottom_cards_and_keeps_privacy() {
        let spec = expansion_spec(vec![Instr::BottomDeckPick {
            look: 2,
            min: 0,
            max: 1,
            filter: CardFilter::BasicEnergy,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: true,
        }]);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        let energy = take_from_deck(&mut st, &spec, actor, 2);
        st.push_pile_back(deck_pile(actor), energy, Zone::Deck, 0);
        let top = st.piles[deck_pile(actor)].head;
        let deck_len = st.piles[deck_pile(actor)].len;
        run_main_program(&mut st, &spec);
        assert_eq!(st.piles[reveal_pile(actor)].len, 2);
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseCardDef { def_id: CardDefId(2) }]
        );
        assert_opp_noninterference(&st, &spec, actor.opponent());
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[hand_pile(actor)].tail, energy.0, "picked the bottom copy");
        assert_eq!(st.piles[deck_pile(actor)].head, top, "top of deck untouched");
        assert_eq!(st.piles[deck_pile(actor)].len, deck_len - 1);
        assert_eq!(st.piles[reveal_pile(actor)].len, 0);
        let tail = CardId(st.piles[deck_pile(actor)].tail);
        assert_eq!(st.cards[tail.0 as usize].reveal_mask, reveal_bit_for(actor));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_top_deck_ordered_search_shuffles_before_placing_in_pick_order() {
        // Private ordered picks are unconstrained; a filtered one must reveal publicly.
        let pick = |src| Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src,
            filter: if src == PickZone::Deck { CardFilter::Any } else { CardFilter::AnyEnergy },
            min: 0,
            max: 2,
            distinct_elements: false,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public: src != PickZone::Deck,
        };
        let spec = expansion_spec(vec![pick(PickZone::Deck)]);
        let actor = Seat::P0;
        let opp = actor.opponent();
        let start = ready_main_state(&spec, 3);
        let deck_len = start.piles[deck_pile(actor)].len;
        let actions = [
            Action::ChooseCardDef { def_id: CardDefId(4) },
            Action::ChooseCardDef { def_id: CardDefId(2) },
        ];
        let play = |mut st: MatchState, check: bool| {
            run_main_program(&mut st, &spec);
            if check {
                assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
                assert_opp_noninterference(&st, &spec, opp);
            }
            for a in actions {
                st.apply_action(&spec, a).unwrap();
            }
            if check {
                assert_eq!(st.phase(), Phase::AwaitChance);
                assert_eq!(st.piles[reveal_pile(actor)].len, 2);
                assert_eq!(st.piles[deck_pile(actor)].len, deck_len - 2);
                st.verify_invariants().unwrap();
                assert_opp_noninterference(&st, &spec, opp);
            }
            st.apply_chance(&spec, 0).unwrap();
            st
        };
        let st = play(start.snapshot(), true);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[deck_pile(actor)].len, deck_len);
        assert_eq!(st.piles[reveal_pile(actor)].len, 0);
        let first = CardId(st.piles[deck_pile(actor)].head);
        let second = CardId(st.cards[first.0 as usize].next);
        assert_eq!(spec.def_id_of(first), CardDefId(4), "first pick on top");
        assert_eq!(spec.def_id_of(second), CardDefId(2));
        for c in [first, second] {
            assert_eq!(st.cards[c.0 as usize].reveal_mask, reveal_bit_for(actor));
        }
        assert_eq!(st.top_frame(), None);
        st.verify_invariants().unwrap();
        assert_opp_noninterference(&st, &spec, opp);
        // Deterministic replay from an identical snapshot.
        let again = play(start.snapshot(), false);
        assert_eq!(again, st);
        assert_eq!(again.canonical_hash(&spec, true), st.canonical_hash(&spec, true));

        // Declining every card still shuffles the searched deck.
        let mut st = start.snapshot();
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.piles[deck_pile(actor)].len, deck_len);

        // Discard source: no shuffle, the held card lands on top.
        let spec = expansion_spec(vec![pick(PickZone::Discard)]);
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_discard(&mut st, &spec, actor, CardDefId(2));
        let below = st.piles[deck_pile(actor)].head;
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        let head = st.piles[deck_pile(actor)].head;
        assert_eq!(spec.def_id_of(CardId(head)), CardDefId(2));
        assert_eq!(st.cards[head as usize].next, below);
        st.verify_invariants().unwrap();

        // Cross-owner placement is rejected at admission.
        let mut cross = pick(PickZone::Discard);
        if let Instr::PickFromZone { zone_owner, .. } = &mut cross {
            *zone_owner = RelSeat::Opponent;
        }
        assert!(try_expansion_spec(vec![cross]).is_err());
    }

    #[test]
    fn m6a_discard_tools_from_either_board_feeds_last_count() {
        let spec = expansion_spec(vec![
            Instr::DiscardTools { seat: RelSeat::Opponent, both_players: true, min: 0, max: 2 },
            Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
        ]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        run_main_program(&mut st, &spec);
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseSlot { slot: 0 }, Action::ChooseSlot { slot: 9 }]
        );
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.piles[discard_pile(Seat::P1)].len, 1);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 0 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, 1);
        assert!(!st.slot_has_tool(0) && !st.slot_has_tool(9));
        assert_eq!(st.board[9].damage, 20);
        st.verify_invariants().unwrap();

        // One side only, stopped early.
        let spec = expansion_spec(vec![
            Instr::DiscardTools { seat: RelSeat::Opponent, both_players: false, min: 0, max: 2 },
            Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
        ]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
        st.apply_action(&spec, Action::Done).unwrap();
        assert!(st.slot_has_tool(0) && st.slot_has_tool(9));
        assert_eq!(st.board[9].damage, 0);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_discard_own_board_energy_chooses_cards_and_scales_damage() {
        let program = |basic_only| {
            vec![
                Instr::DiscardOwnBoardEnergy { max: u8::MAX, basic_only },
                Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
            ]
        };
        let spec = expansion_spec(program(false));
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
        attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
        run_main_program(&mut st, &spec);
        let b = bench as u8;
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseSlot { slot: 0 }, Action::ChooseSlot { slot: b }]
        );
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::ChooseCardDef { def_id: CardDefId(2) }, Action::ChooseCardDef { def_id: CardDefId(4) }]
        );
        assert_eq!(st.prompt_context(&spec), Some([2, 0, NONE_U8]));
        assert_eq!(st.prompt_selected_host_slot(&spec), Some(0));
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b }).unwrap();
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 0 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, 3);
        assert!(st.slot_has_attached_energy(&spec, 9, false), "opponent energy untouched");
        assert_eq!(st.board[9].damage, 30);
        st.verify_invariants().unwrap();

        // Basic-only: Special Energy is never eligible.
        let spec = expansion_spec(program(true));
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[9].damage, 0);
        assert!(st.slot_has_attached_energy(&spec, 0, true));
    }

    #[test]
    fn m6a_switch_matching_bench_to_active_and_poison() {
        let spec = expansion_spec(vec![Instr::SwitchOwnMatchingBenchToActive {
            filter: BoardFilter::HasElement(Element::Water),
            poison_new_active: true,
        }]);
        let mut st = ready_main_state(&spec, 3);
        let fire = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        let water = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        st.board[0].special_conditions = COND_CONFUSED;
        let water_inc = st.board[water].incarnation;
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: water as u8 }]);
        assert_ne!(fire, water);
        st.apply_action(&spec, Action::ChooseSlot { slot: water as u8 }).unwrap();
        assert_eq!(st.board[0].incarnation, water_inc);
        assert_eq!(st.board[0].special_conditions, COND_POISONED);
        assert_eq!(st.board[water].special_conditions, 0, "switched-out Active is cleared");
        st.verify_invariants().unwrap();

        // No matching Benched creature: the op is skipped.
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[0].special_conditions, 0);
    }

    #[test]
    fn m6a_move_opp_damage_counters_conserves_and_respects_shields() {
        let spec = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 2 }]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.board[9].damage = 30;
        st.board[0].damage = 50;
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
        assert_eq!(st.prompt_remaining_damage_counters(&spec), Some(2));
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.prompt_context(&spec), Some([2, 9, NONE_U8]));
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!(st.prompt_remaining_damage_counters(&spec), Some(1));
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseSlot { slot: 9 }, Action::ChooseSlot { slot: bench as u8 }]
        );
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!((st.board[9].damage, st.board[bench].damage), (10, 20));
        assert_eq!(total_damage(&st, Seat::P1), 30);
        assert_eq!(st.board[0].damage, 50, "actor damage untouched");
        st.verify_invariants().unwrap();

        // Counter movement blockers stop the op entirely.
        let mut blocked = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 2 }]);
        blocked.card_defs[1].passive = PassiveEffect::BlockDamageCounterMovement;
        let mut st = ready_main_state(&blocked, 3);
        move_def_deck_to_bench(&mut st, &blocked, Seat::P1, CardDefId(1));
        st.board[9].damage = 30;
        run_main_program(&mut st, &blocked);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[9].damage, 30);
    }

    #[test]
    fn m6a_heal_slot_and_discard_attached_energy() {
        let spec = expansion_spec(vec![
            Instr::HealSlotAndDiscardAttachedEnergy { seat: RelSeat::Actor, filter: BoardFilter::Damaged, return_to_hand: false },
            Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::LastCount, ignore_defender_effects: true },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, bench);
        st.board[0].damage = 50;
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: 0 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[0].damage, 0);
        assert!(!st.slot_has_attached_energy(&spec, 0, false));
        assert!(st.slot_has_tool(0), "Tools stay attached");
        assert!(st.slot_has_attached_energy(&spec, bench, false));
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, 2);
        assert_eq!(st.board[9].damage, 20);
        st.verify_invariants().unwrap();

        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::Main, "no damaged target: skipped");
    }

    #[test]
    fn m6a_attack_cost_reduction_per_opponent_prize_taken() {
        let mut spec = expansion_spec(vec![]);
        let attack = |cost| AttackDef {
            usable_turn_one_going_first: false,
            cost,
            base_damage: 10,
            effect: AttackEffect::None,
            program: None,
        };
        spec.card_defs[0].passive = PassiveEffect::AttackCostColorlessReductionPerOppPrizeTaken;
        spec.card_defs[0].attacks = [
            Some(attack(EnergyCost::colorless(3))),
            Some(attack(EnergyCost::single(Element::Fire, 1, 2))),
        ];
        let mut st = ready_main_state(&spec, 3);
        let has_attack = |st: &MatchState, i| st.legal_actions(&spec).contains(&Action::Attack { attack_idx: i });
        assert_eq!(st.effective_attack_cost(&spec, 0, EnergyCost::colorless(3)).total, 3);
        for _ in 0..2 {
            let p = st.pop_pile_front(prize_pile(Seat::P1)).unwrap();
            st.push_pile_back(hand_pile(Seat::P1), p, Zone::Hand, reveal_bit_for(Seat::P1));
        }
        assert_eq!(st.effective_attack_cost(&spec, 0, EnergyCost::colorless(3)).total, 1);
        let reduced = st.effective_attack_cost(&spec, 0, EnergyCost::single(Element::Fire, 1, 2));
        assert_eq!((reduced.total, reduced.specific[0]), (1, (Element::Fire, 1)));
        // The opponent's own creature is unaffected (P0 has taken no prizes).
        assert_eq!(st.effective_attack_cost(&spec, 9, EnergyCost::colorless(3)).total, 3);
        assert!(!has_attack(&st, 0));
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        assert!(has_attack(&st, 0));
        assert!(!has_attack(&st, 1), "specific requirements are never reduced");
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        assert!(has_attack(&st, 1));
    }

    #[test]
    fn m6a_lock_abilities_while_active_scopes_and_yields_to_stadium_lock() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].passive = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::Any,
            opp_active_only: true,
        };
        spec.card_defs[1].passive = PassiveEffect::MaxHpBonus { amount: 50 };
        let mut st = ready_main_state(&spec, 3);
        let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, p1_bench);
        let p1_other = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        assert!(st.abilities_locked(&spec, 9));
        assert_eq!(st.effective_hp(&spec, 9), 180, "locked passive is suppressed");
        assert!(!st.abilities_locked(&spec, p1_other));
        assert_eq!(st.effective_hp(&spec, p1_other), 230);
        assert!(!st.abilities_locked(&spec, 0) && !st.abilities_locked(&spec, p0_bench));
        // Leaving the Active slot ends the lock.
        st.swap_active_with_bench(Seat::P0, p0_bench);
        assert!(!st.abilities_locked(&spec, 9));

        // Board-wide variant: every other matching slot on both boards, never the host.
        let mut spec = spec.clone();
        spec.card_defs[0].passive = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::HasSpecies(12),
            opp_active_only: false,
        };
        let mut st = ready_main_state(&spec, 3);
        let p0_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        assert!(st.abilities_locked(&spec, p0_bench) && st.abilities_locked(&spec, p1_bench));
        assert!(!st.abilities_locked(&spec, 0) && !st.abilities_locked(&spec, 9));
        // A Stadium lock on the source switches the source off.
        spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter { filter: BoardFilter::HasSpecies(11) };
        let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stadium);
        assert!(!st.abilities_locked(&spec, p0_bench) && !st.abilities_locked(&spec, p1_bench));
        assert!(st.abilities_locked(&spec, 0), "the Stadium still locks its own targets");
    }

    #[test]
    fn m6a_retreat_cost_increase_while_host_active() {
        for (both, own, opp) in [(false, 1, 2), (true, 2, 2)] {
            let mut spec = expansion_spec(vec![]);
            spec.card_defs[5].passive = PassiveEffect::RetreatCostIncreaseWhileActive { amount: 1, both_actives: both };
            let mut st = ready_main_state(&spec, 3);
            let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
            let p1_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
            assert_eq!(st.effective_retreat_cost(&spec, 0), own);
            assert_eq!(st.effective_retreat_cost(&spec, 9), opp);
            assert_eq!(st.effective_retreat_cost(&spec, bench), 1, "Benched creatures unaffected");
            assert_eq!(st.effective_retreat_cost(&spec, p1_bench), 1);
            // Host on the Bench: no increase anywhere.
            st.swap_active_with_bench(Seat::P0, bench);
            assert_eq!(st.effective_retreat_cost(&spec, 9), 1);
            assert_eq!(st.effective_retreat_cost(&spec, 0), 1);
        }
    }

    #[test]
    fn m6a_trait_tool_reduces_prizes_on_every_attack_knockout() {
        for (mask, prizes_left) in [(1u32 << 27, 1u8), (1 << 5, 0)] {
            let mut spec = expansion_spec(vec![]);
            spec.card_defs[0].prize_value = 2;
            spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: mask };
            let mut st = ready_main_state(&spec, 3);
            move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
            st.board[9].damage = 190;
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.piles[prize_pile(Seat::P0)].len, prizes_left);
            assert_eq!(st.header.flags[Seat::P1 as usize] & crate::state::PRIZE_REDUCTION_USED, 0);
            if prizes_left == 0 {
                assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
            } else {
                assert_eq!(st.prompt_kind(), PromptKind::PromoteBenched);
            }
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn m6a_damage_boost_for_trait_stacks_per_source_on_own_board() {
        for (copies, p1_copies, mask, expected) in [(1, 0, 1u32 << 27, 50), (2, 1, 1 << 27, 80), (1, 1, 1 << 4, 20)] {
            let mut spec = expansion_spec(vec![]);
            spec.card_defs[1].passive = PassiveEffect::DamageBoostForTrait { trait_mask: mask, amount: 30 };
            let mut st = ready_main_state(&spec, 3);
            for _ in 0..copies {
                move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
            }
            for _ in 0..p1_copies {
                move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            }
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.board[9].damage, expected, "{copies} {p1_copies} {mask:#x}");
        }
        // An ability-locked source grants nothing.
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[1].passive = PassiveEffect::DamageBoostForTrait { trait_mask: 1 << 27, amount: 30 };
        spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter { filter: BoardFilter::HasSpecies(12) };
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stadium);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 20);
    }

    #[test]
    fn m6a_prevent_bench_damage_to_self_only_on_bench() {
        let mut spec = expansion_spec(vec![Instr::BenchSnipeDamage { damage: 30 }]);
        spec.card_defs[1].passive = PassiveEffect::PreventBenchDamageToSelf;
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!(st.board[bench].damage, 0);
        st.swap_active_with_bench(Seat::P1, bench);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.board[9].damage, 30, "no protection while Active");
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_evolution_energy_provides_three_and_is_discarded_at_turn_end() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(4));
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
        st.apply_action(&spec, Action::AttachEnergy { def_id: CardDefId(4), slot: 0 }).unwrap();
        let colorless = Element::Colorless as usize;
        assert_eq!(st.attached_energy_pool(&spec, 0)[colorless], 1);
        st.apply_action(&spec, Action::Evolve { def_id: CardDefId(6), slot: 0 }).unwrap();
        assert_eq!(st.attached_energy_pool(&spec, 0)[colorless], 3);
        assert_eq!(st.attached_energy_units(&spec, 0), 3);
        let discard = st.piles[discard_pile(Seat::P0)].len;
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.advance(&spec);
        assert_eq!(st.active_seat(), Seat::P1);
        assert!(!st.slot_has_attached_energy(&spec, 0, false));
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, discard + 1);
        let tail = st.piles[discard_pile(Seat::P0)].tail;
        assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6a_hand_bench_condition_benches_a_non_basic_creature() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[6].hand_bench_condition = Some(Condition::HasBoardMatching {
            seat: RelSeat::Actor,
            filter: BoardFilter::HasTrait(1 << 27),
        });
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
        let play = Action::PlayBasicToBench { def_id: CardDefId(6) };
        assert!(st.legal_actions(&spec).contains(&play));
        st.apply_action(&spec, play).unwrap();
        let slot = bench_slot(Seat::P0, 0);
        assert_eq!(spec.def_id_of(CardId(st.board[slot].root_card)), CardDefId(6));
        assert_eq!(st.board[slot].turn_entered, 3);
        assert_eq!(st.board[slot].evo_head, NONE_U8);
        assert_eq!(st.phase(), Phase::Main);
        st.verify_invariants().unwrap();

        // Condition false, or full Bench: not legal.
        let mut off = spec.clone();
        off.card_defs[0].trait_mask = 0;
        let mut st = ready_main_state(&off, 3);
        move_def_deck_to_hand(&mut st, &off, Seat::P0, CardDefId(6));
        assert!(!st.legal_actions(&off).contains(&play));
        let mut st = ready_main_state(&spec, 3);
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(6));
        for id in [1, 1, 1, 1, 0] {
            move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(id));
        }
        assert!(!st.legal_actions(&spec).contains(&play));

        // Admission: Basic hosts and hidden-information predicates are rejected.
        let mut defs = spec.card_defs.clone();
        defs[0].hand_bench_condition = Some(Condition::StadiumInPlay);
        let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
        assert!(MatchSpec::new(test_format(), defs, &deck, &deck).is_err());
        let mut defs = spec.card_defs.clone();
        defs[6].hand_bench_condition = Some(Condition::HasZoneMatching {
            seat: RelSeat::Opponent,
            zone: PickZone::Hand,
            filter: CardFilter::Any,
            min: 1,
        });
        assert!(MatchSpec::new(test_format(), defs, &deck, &deck).is_err());
    }

    #[test]
    fn m6a_admission_bounds_and_opcode_budget() {
        let rest = TopDeckRest::Bottom;
        let new_ops = [
            Instr::BottomDeckPick { look: 3, min: 0, max: 1, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
            Instr::DiscardTools { seat: RelSeat::Actor, both_players: false, min: 0, max: 1 },
            Instr::DiscardOwnBoardEnergy { max: 1, basic_only: false },
            Instr::SwitchOwnMatchingBenchToActive { filter: BoardFilter::Any, poison_new_active: false },
            Instr::MoveOppDamageCounters { max_counters: 1 },
            Instr::HealSlotAndDiscardAttachedEnergy { seat: RelSeat::Actor, filter: BoardFilter::Any, return_to_hand: false },
            Instr::DrawUntilHandSize { count: 5 },
            Instr::HealBoard { seat: RelSeat::Actor, amount: 50 },
            Instr::MoveHostEnergyToBench { basic_only: false },
            Instr::PlaceCountersOnEachOppSlot { counters: 1 },
            Instr::SelfAttackDamage { damage: 20 },
            Instr::DealRawActiveDamage { base: 70, ignore_defender_effects: false },
        ];
        let mut ids: Vec<u8> = new_ops.iter().map(Instr::opcode_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids, (41..53).collect::<Vec<u8>>());
        assert_eq!(Instr::OPCODE_COUNT, 100);
        assert!(try_expansion_spec(new_ops.to_vec()).is_ok());
        assert_eq!(new_ops[0].visibility(), crate::Visibility::Hidden);
        assert_eq!(new_ops[6].visibility(), crate::Visibility::Hidden);
        for bad in [
            Instr::BottomDeckPick { look: 2, min: 0, max: 3, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
            Instr::BottomDeckPick { look: 2, min: 2, max: 1, filter: CardFilter::Any, rest_dest: rest, reveal_public: false },
            Instr::DiscardTools { seat: RelSeat::Actor, both_players: true, min: 0, max: 0 },
            Instr::DiscardTools { seat: RelSeat::Actor, both_players: true, min: 2, max: 1 },
            Instr::DiscardOwnBoardEnergy { max: 0, basic_only: true },
            Instr::MoveOppDamageCounters { max_counters: 0 },
            Instr::DrawUntilHandSize { count: 0 },
            Instr::HealBoard { seat: RelSeat::Actor, amount: 0 },
            Instr::PlaceCountersOnEachOppSlot { counters: 0 },
            Instr::SelfAttackDamage { damage: 0 },
        ] {
            assert!(try_expansion_spec(vec![bad]).is_err(), "{bad:?}");
        }
    }

    // --- Audit remediation regressions (one per finding) ---

    fn pile_defs(st: &MatchState, spec: &MatchSpec, pile: usize) -> Vec<CardDefId> {
        let mut out = Vec::new();
        let mut cur = st.piles[pile].head;
        while cur != NONE_U8 {
            out.push(spec.def_id_of(CardId(cur)));
            cur = st.cards[cur as usize].next;
        }
        out
    }

    fn sorted_pile_defs(st: &MatchState, spec: &MatchSpec, pile: usize) -> Vec<CardDefId> {
        let mut out = pile_defs(st, spec, pile);
        out.sort_unstable();
        out
    }

    #[test]
    fn audit_f1_filtered_deck_search_phase_is_independent_of_hidden_matches() {
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter: CardFilter::BasicEnergy,
            min: 1,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorHand,
            reveal_public: true,
        }]);
        let actor = Seat::P0;
        let with_match = ready_main_state(&spec, 3);
        // Same public state, but both Basic Energy hidden in Prizes instead of the deck.
        let mut no_match = with_match.snapshot();
        let mut swapped = Vec::new();
        while let Some(p) = no_match.pop_pile_front(prize_pile(actor)) {
            swapped.push(p);
        }
        for _ in 0..2 {
            let energy = take_from_deck(&mut no_match, &spec, actor, 2);
            no_match.push_pile_back(prize_pile(actor), energy, Zone::Prizes, 0);
        }
        for p in swapped {
            no_match.push_pile_back(deck_pile(actor), p, Zone::Deck, 0);
        }
        no_match.verify_invariants().unwrap();

        let mut runs = [with_match, no_match];
        for st in &mut runs {
            run_main_program(st, &spec);
            assert_eq!(st.phase(), Phase::AwaitPrompt);
            assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
            assert_opp_noninterference(st, &spec, actor.opponent());
        }
        let [mut with_match, mut no_match] = runs;
        assert_eq!(
            with_match.player_view(&spec, actor.opponent()),
            no_match.player_view(&spec, actor.opponent())
        );
        assert_eq!(
            with_match.player_view(&spec, actor.opponent()).infoset_hash(),
            no_match.player_view(&spec, actor.opponent()).infoset_hash()
        );
        // The chooser must take an available match, and may stop only when none remain.
        assert_eq!(
            with_match.legal_actions(&spec).as_slice(),
            &[Action::ChooseCardDef { def_id: CardDefId(2) }]
        );
        assert_eq!(no_match.legal_actions(&spec).as_slice(), &[Action::Done]);
        with_match
            .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
            .unwrap();
        no_match.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(with_match.phase(), Phase::Main);
        assert_eq!(no_match.phase(), Phase::Main);
        assert_eq!(no_match.top_frame(), None);
    }

    fn ordered_pick_spec(filter: CardFilter, reveal_public: bool) -> MatchSpec {
        expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Deck,
            filter,
            min: 0,
            max: 2,
            distinct_elements: false,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public,
        }])
    }

    #[test]
    fn audit_f2_actor_resample_keeps_searched_deck_apart_from_prizes_through_shuffle() {
        let spec = ordered_pick_spec(CardFilter::Any, false);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        let deck = sorted_pile_defs(&st, &spec, deck_pile(actor));
        let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
        assert_ne!(deck, prizes);
        for seed in 0..64 {
            let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
            copy.verify_invariants().unwrap();
            assert_eq!(sorted_pile_defs(&copy, &spec, deck_pile(actor)), deck, "seed {seed}");
            assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes, "seed {seed}");
            assert_eq!(pile_defs(&copy, &spec, reveal_pile(actor)), [CardDefId(4)]);
            assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
        }
        assert_opp_noninterference(&st, &spec, actor.opponent());
    }

    #[test]
    fn audit_f2_opponent_resample_never_breaks_a_selection_filter() {
        // Private filtered ordered picks cannot be resampled consistently: rejected.
        for (filter, distinct) in [(CardFilter::AnyEnergy, false), (CardFilter::Any, true)] {
            let instr = Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter,
                min: 0,
                max: 2,
                distinct_elements: distinct,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: false,
            };
            assert_eq!(
                try_expansion_spec(vec![instr]).unwrap_err(),
                "private top-of-deck pick must be unconstrained"
            );
        }
        // A filtered ordered pick that reveals keeps every held and placed card fixed for
        // the opponent; a private unconstrained one is exchangeable with their hidden pool.
        for (filter, reveal) in [(CardFilter::AnyEnergy, true), (CardFilter::Any, false)] {
            let spec = ordered_pick_spec(filter, reveal);
            let (actor, opp) = (Seat::P0, Seat::P1);
            let mut st = ready_main_state(&spec, 3);
            run_main_program(&mut st, &spec);
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
            let held = |st: &MatchState| pile_defs(st, &spec, reveal_pile(actor));
            for seed in 0..32 {
                let copy = st.clone_with_permuted_hidden(&spec, opp, seed);
                if reveal {
                    assert_eq!(held(&copy), [CardDefId(4)], "held card stays filter-matching");
                }
                assert_eq!(st.player_view(&spec, opp), copy.player_view(&spec, opp));
            }
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
            st.apply_chance(&spec, 0).unwrap();
            assert_eq!(st.phase(), Phase::Main);
            for seed in 0..32 {
                let copy = st.clone_with_permuted_hidden(&spec, opp, seed);
                copy.verify_invariants().unwrap();
                if reveal {
                    let top = &pile_defs(&copy, &spec, deck_pile(actor))[..2];
                    assert_eq!(top, [CardDefId(4), CardDefId(2)]);
                    assert!(top.iter().all(|&d| spec.def(d).matches_filter(filter)));
                }
                assert_eq!(st.player_view(&spec, opp), copy.player_view(&spec, opp));
            }
        }
    }

    #[test]
    fn audit_f3_actor_infoset_distinguishes_chosen_top_order_and_opponent_does_not() {
        let spec = ordered_pick_spec(CardFilter::Any, false);
        let (actor, opp) = (Seat::P0, Seat::P1);
        let start = ready_main_state(&spec, 3);
        let run = |order: [u16; 2]| {
            let mut st = start.snapshot();
            run_main_program(&mut st, &spec);
            for d in order {
                st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
            }
            st.apply_chance(&spec, 0).unwrap();
            assert_eq!(st.phase(), Phase::Main);
            st
        };
        let ab = run([4, 2]);
        let ba = run([2, 4]);
        let (va, vb) = (ab.player_view(&spec, actor), ba.player_view(&spec, actor));
        assert_eq!(va.own_deck_known_top, [CardDefId(4), CardDefId(2)]);
        assert_eq!(vb.own_deck_known_top, [CardDefId(2), CardDefId(4)]);
        assert_ne!(va.infoset_hash(), vb.infoset_hash());
        let (oa, ob) = (ab.player_view(&spec, opp), ba.player_view(&spec, opp));
        assert!(oa.opp_deck_known_top.is_empty());
        assert_eq!(oa, ob);
        assert_eq!(oa.infoset_hash(), ob.infoset_hash());
        for st in [&ab, &ba] {
            assert_opp_noninterference(st, &spec, opp);
            for seed in [5, 19] {
                let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
                assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
            }
        }
    }

    #[test]
    fn audit_f4_bottom_deck_pick_returns_unpicked_cards_in_original_order() {
        let spec = expansion_spec(vec![Instr::BottomDeckPick {
            look: 3,
            min: 0,
            max: 1,
            filter: CardFilter::Any,
            rest_dest: TopDeckRest::Bottom,
            reveal_public: false,
        }]);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        for id in [2, 3, 5] {
            let card = take_from_deck(&mut st, &spec, actor, id);
            st.push_pile_back(deck_pile(actor), card, Zone::Deck, 0);
        }
        let before = pile_defs(&st, &spec, deck_pile(actor));
        assert_eq!(before[before.len() - 3..], [CardDefId(2), CardDefId(3), CardDefId(5)]);
        run_main_program(&mut st, &spec);
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(pile_defs(&st, &spec, deck_pile(actor)), before);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn audit_f5_suppressed_active_lock_does_not_lock_benches_for_either_seat() {
        let mut spec = expansion_spec(vec![]);
        let opp_only = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: true };
        let board_wide = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::HasSpecies(12),
            opp_active_only: false,
        };
        spec.card_defs[0].passive = opp_only;
        spec.card_defs[1].passive = board_wide;
        for locker in [Seat::P0, Seat::P1] {
            let other = locker.opponent();
            let mut st = ready_main_state(&spec, 3);
            // The locker's Active is def 0; the other seat's Active becomes def 1.
            let promoted = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
            st.swap_active_with_bench(other, promoted);
            let other_bench = move_def_deck_to_bench(&mut st, &spec, other, CardDefId(1));
            let locker_bench = move_def_deck_to_bench(&mut st, &spec, locker, CardDefId(1));
            let mut resolved = [None, None];
            resolved[locker as usize] = Some(opp_only);
            assert_eq!(st.resolved_active_ability_locks(&spec), resolved, "{locker:?}");
            assert!(st.abilities_locked(&spec, active_slot(other)), "{locker:?}");
            assert!(!st.abilities_locked(&spec, other_bench), "{locker:?}");
            assert!(!st.abilities_locked(&spec, locker_bench), "{locker:?}");
            assert!(!st.abilities_locked(&spec, active_slot(locker)), "{locker:?}");
            assert_eq!(st.root_passive(&spec, active_slot(other)), PassiveEffect::None);
            // Once the suppressing Active leaves, the board-wide lock is back in force; the
            // promoted identical board-wide lock source is exempt from it.
            st.swap_active_with_bench(locker, locker_bench);
            assert!(st.abilities_locked(&spec, other_bench), "{locker:?}");
            assert!(!st.abilities_locked(&spec, active_slot(locker)), "{locker:?}");
        }
    }

    #[test]
    fn audit_f6_end_of_turn_energy_leaves_with_its_owner_turn_only() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0);
        attach_from_deck(&mut st, &spec, Seat::P1, 4, 9);
        let discards = [st.piles[discard_pile(Seat::P0)].len, st.piles[discard_pile(Seat::P1)].len];
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.advance(&spec);
        assert_eq!(st.active_seat(), Seat::P1);
        assert!(!st.slot_has_attached_energy(&spec, 0, false), "P0's copy left at P0's turn end");
        assert!(st.slot_has_attached_energy(&spec, 9, false), "P1's copy stays");
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, discards[0] + 1);
        assert_eq!(st.piles[discard_pile(Seat::P1)].len, discards[1]);
        st.verify_invariants().unwrap();
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.advance(&spec);
        assert_eq!(st.active_seat(), Seat::P0);
        assert!(!st.slot_has_attached_energy(&spec, 9, false), "P1's copy left at P1's turn end");
        assert_eq!(st.piles[discard_pile(Seat::P1)].len, discards[1] + 1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn audit_f7_protected_bench_is_a_legal_destination_that_receives_nothing() {
        let mut spec = expansion_spec(vec![Instr::MoveOppDamageCounters { max_counters: 1 }]);
        spec.card_defs[3].passive = PassiveEffect::PreventBenchCountersStadium;
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.board[9].damage = 30;
        let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stadium);
        run_main_program(&mut st, &spec);
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::Done, Action::ChooseSlot { slot: 9 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: bench as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.board[9].damage, 20, "source loses the counter");
        assert_eq!(st.board[bench].damage, 0, "protected Bench gains nothing");
        st.verify_invariants().unwrap();
    }

    #[test]
    fn audit_f8_prize_reduction_uses_the_cause_of_the_last_lethal_crossing() {
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 20 },
            Instr::MoveOppDamageCounters { max_counters: 2 },
        ]);
        spec.card_defs[0].prize_value = 2;
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        st.board[9].damage = 180;
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 200, "attack damage crosses lethal");
        assert_ne!(st.board[9].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0);
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        assert_eq!(st.board[9].damage, 190);
        assert_eq!(st.board[9].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0, "marker cleared below lethal");
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        // Lethal again from a moved counter, not attack damage: no reduction, 2 Prizes.
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0);
        assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn audit_f9_hand_bench_condition_admission_requires_evolution_stage_and_public_predicate() {
        let base = expansion_spec(vec![]);
        let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
        let public = Condition::HasBoardMatching { seat: RelSeat::Actor, filter: BoardFilter::Any };
        let admit = |idx: usize, stage: Option<Stage>, cond: Condition| {
            let mut defs = base.card_defs.clone();
            defs[idx].stage = stage;
            defs[idx].hand_bench_condition = Some(cond);
            MatchSpec::new(test_format(), defs, &deck, &deck).map(|_| ())
        };
        let stage_err = Err("hand_bench_condition requires a Stage 1 or Stage 2 creature");
        assert_eq!(admit(6, None, public), stage_err);
        assert_eq!(admit(0, Some(Stage::Basic), public), stage_err);
        assert_eq!(admit(3, None, public), stage_err, "non-creature");
        assert_eq!(admit(6, Some(Stage::Stage2), public), Ok(()));
        assert_eq!(admit(6, Some(Stage::Stage1), public), Ok(()));
        let hidden_err = Err("hand_bench_condition must be a public predicate");
        for zone in [PickZone::Hand, PickZone::Deck] {
            let own = Condition::HasZoneMatching { seat: RelSeat::Actor, zone, filter: CardFilter::Any, min: 1 };
            assert_eq!(admit(6, Some(Stage::Stage2), own), hidden_err, "{zone:?}");
            // Opponent hidden zones are already rejected by the generic condition check.
            let opp = Condition::HasZoneMatching { seat: RelSeat::Opponent, zone, filter: CardFilter::Any, min: 1 };
            assert!(admit(6, Some(Stage::Stage2), opp).is_err(), "{zone:?}");
        }
        assert_eq!(admit(6, Some(Stage::Stage2), Condition::CanEvolutionSkip), hidden_err);
    }

    #[test]
    fn audit_f10_discard_tools_asks_which_tool_on_a_multi_tool_host() {
        let mut spec = expansion_spec(vec![Instr::DiscardTools {
            seat: RelSeat::Opponent,
            both_players: false,
            min: 0,
            max: 1,
        }]);
        spec.card_defs[3].trainer_kind = Some(TrainerKind::Tool);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P1, 3, 9);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
        assert_eq!(st.prompt_context(&spec), Some([2, 9, NONE_U8]));
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::ChooseCardDef { def_id: CardDefId(3) }, Action::ChooseCardDef { def_id: CardDefId(5) }]
        );
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        let tools: Vec<_> = st.attachments(9).map(|c| spec.def_id_of(c)).collect();
        assert_eq!(tools, [CardDefId(3)], "the unchosen Tool stays attached");
        let tail = st.piles[discard_pile(Seat::P1)].tail;
        assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(5));
        st.verify_invariants().unwrap();

        // A single distinct Tool definition is discarded without a prompt.
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.attachments(9).count(), 0);
    }

    // --- Re-audit residual regressions ---

    #[test]
    fn reaudit_r1_private_search_hides_which_publicly_stacked_card_was_picked() {
        let spec = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: true,
            },
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ActorHand,
                reveal_public: false,
            },
        ]);
        let (actor, opp) = (Seat::P0, Seat::P1);
        let mut stacked = ready_main_state(&spec, 3);
        run_main_program(&mut stacked, &spec);
        for d in [4, 5] {
            stacked.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
        }
        // Peek the public stack right after placement, before the private search opens.
        let mut peek = stacked.snapshot();
        peek.apply_chance(&spec, 0).unwrap();
        assert_eq!(peek.phase(), Phase::AwaitPrompt);
        stacked.apply_chance(&spec, 0).unwrap();
        // The private search has opened: public positions are void for the opponent.
        assert!(stacked.player_view(&spec, opp).opp_deck_known_top.is_empty());
        let pick = |d: u16| {
            let mut st = stacked.snapshot();
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
            assert_eq!(st.phase(), Phase::AwaitPrompt, "still in the multi-pick prompt");
            st
        };
        let (took_stacked, took_other) = (pick(4), pick(2));
        let (va, vb) = (took_stacked.player_view(&spec, opp), took_other.player_view(&spec, opp));
        assert_eq!(va, vb);
        assert_eq!(va.infoset_hash(), vb.infoset_hash());
        for st in [&took_stacked, &took_other] {
            assert_opp_noninterference(st, &spec, opp);
            assert!(st.player_view(&spec, actor).own_deck_known_multiset.len() > 1);
        }
    }

    #[test]
    fn reaudit_r2_actor_prize_multiset_survives_ordered_placement() {
        let spec = ordered_pick_spec(CardFilter::Any, false);
        let actor = Seat::P0;
        let mut st = ready_main_state(&spec, 3);
        run_main_program(&mut st, &spec);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap();
        st.apply_action(&spec, Action::Done).unwrap();
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.top_frame(), None, "placement completed");
        let deck = sorted_pile_defs(&st, &spec, deck_pile(actor));
        let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
        assert_eq!(st.player_view(&spec, actor).own_deck_known_multiset, deck);
        for seed in 0..64 {
            let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
            copy.verify_invariants().unwrap();
            assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes, "seed {seed}");
            assert_eq!(sorted_pile_defs(&copy, &spec, deck_pile(actor)), deck, "seed {seed}");
            assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
        }
        // Knowledge persists after later draws.
        st.draw_cards(actor, 1);
        let prizes = sorted_pile_defs(&st, &spec, prize_pile(actor));
        for seed in 0..16 {
            let copy = st.clone_with_permuted_hidden(&spec, actor, seed);
            assert_eq!(sorted_pile_defs(&copy, &spec, prize_pile(actor)), prizes);
        }
        assert_opp_noninterference(&st, &spec, actor.opponent());
    }

    #[test]
    fn reaudit_r3_mutual_locks_follow_first_player_and_identical_locks_exempt_each_other() {
        let opp_only = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: true };
        let board_wide = PassiveEffect::LockAbilitiesWhileActive { filter: BoardFilter::Any, opp_active_only: false };
        let mut mutual = expansion_spec(vec![]);
        mutual.card_defs[0].passive = opp_only;
        mutual.card_defs[1].passive = board_wide;
        for first in [Seat::P0, Seat::P1] {
            let mut st = ready_main_state(&mutual, 3);
            st.header.first_seat = first as u8;
            let promoted = move_def_deck_to_bench(&mut st, &mutual, Seat::P1, CardDefId(1));
            st.swap_active_with_bench(Seat::P1, promoted);
            let p0_bench = move_def_deck_to_bench(&mut st, &mutual, Seat::P0, CardDefId(1));
            // P0's Active holds the opp-Active lock, P1's the board-wide one; each covers the other.
            let resolved = st.resolved_active_ability_locks(&mutual);
            let mut expect = [None, None];
            expect[first as usize] = Some(if first == Seat::P0 { opp_only } else { board_wide });
            assert_eq!(resolved, expect, "first {first:?}");
            assert!(st.abilities_locked(&mutual, active_slot(first.opponent())));
            assert!(!st.abilities_locked(&mutual, active_slot(first)));
            assert_eq!(st.abilities_locked(&mutual, p0_bench), first == Seat::P1);
        }

        // Identical opp-Active locks: neither disables the other, so an ability-based shield
        // still sees the attacker as having an ability.
        let mut same = expansion_spec(vec![]);
        same.card_defs[0].passive = opp_only;
        same.card_defs[5].passive = PassiveEffect::PreventDamageFromOppWithAbility;
        let mut st = ready_main_state(&same, 3);
        attach_from_deck(&mut st, &same, Seat::P1, 5, 9);
        assert_eq!(st.resolved_active_ability_locks(&same), [Some(opp_only), Some(opp_only)]);
        assert!(!st.abilities_locked(&same, 0) && !st.abilities_locked(&same, 9));
        assert_eq!(st.root_passive(&same, 0), opp_only);
        st.apply_action(&same, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 0, "ability-based shield applies");
        st.verify_invariants().unwrap();
    }

    #[test]
    fn reaudit_r4_end_of_turn_energy_follows_the_host_board_not_the_card_owner() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard;
        let mut st = ready_main_state(&spec, 3);
        // P0's copy attached to P1's Active.
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 9);
        let p0_discard = st.piles[discard_pile(Seat::P0)].len;
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.advance(&spec);
        assert_eq!(st.active_seat(), Seat::P1);
        assert!(st.slot_has_attached_energy(&spec, 9, false), "survives P0's turn end");
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, p0_discard);
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.advance(&spec);
        assert!(!st.slot_has_attached_energy(&spec, 9, false), "discarded at P1's turn end");
        assert_eq!(st.piles[discard_pile(Seat::P0)].len, p0_discard + 1, "to its owner's discard");
        let tail = st.piles[discard_pile(Seat::P0)].tail;
        assert_eq!(spec.def_id_of(CardId(tail)), CardDefId(4));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn reaudit_r5_restored_hp_clears_the_attack_ko_marker() {
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 20 },
            Instr::DiscardStadium,
            Instr::PlaceCountersOnSeatActive { seat: RelSeat::Opponent, counters: 3 },
        ]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[3].passive = PassiveEffect::Stage2HpModifierStadium { delta: -30 };
        spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
        spec.card_defs[6].trait_mask = 1 << 27;
        spec.card_defs[6].prize_value = 2;
        let mut st = ready_main_state(&spec, 3);
        let stage2 = take_from_deck(&mut st, &spec, Seat::P1, 6);
        let bench = st.first_empty_bench_slot(Seat::P1).unwrap();
        st.place_basic_on_slot(bench, stage2, false);
        st.swap_active_with_bench(Seat::P1, bench);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        let stadium = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stadium);
        assert_eq!(st.effective_hp(&spec, 9), 200);
        st.board[9].damage = 180;
        // Attack: 200/200 (lethal by attack) -> Stadium leaves, 200/230 -> 3 counters KO.
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0, "full 2 Prizes");
        assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn reaudit_r6_actor_sees_pending_ordered_picks_in_order_opponent_does_not() {
        let mut spec = ordered_pick_spec(CardFilter::Any, false);
        if let Instr::PickFromZone { max, .. } = &mut spec.programs[0].instrs[0] {
            *max = 3;
        }
        let (actor, opp) = (Seat::P0, Seat::P1);
        let start = ready_main_state(&spec, 3);
        let run = |order: [u16; 2], done: bool| {
            let mut st = start.snapshot();
            run_main_program(&mut st, &spec);
            for d in order {
                st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(d) }).unwrap();
            }
            assert_eq!(st.phase(), Phase::AwaitPrompt);
            if done {
                st.apply_action(&spec, Action::Done).unwrap();
                assert_eq!(st.phase(), Phase::AwaitChance);
            }
            st
        };
        for done in [false, true] {
            let (ab, ba) = (run([4, 2], done), run([2, 4], done));
            let (va, vb) = (ab.player_view(&spec, actor), ba.player_view(&spec, actor));
            assert_eq!(va.own_pending_top, [CardDefId(4), CardDefId(2)], "done {done}");
            assert_eq!(vb.own_pending_top, [CardDefId(2), CardDefId(4)]);
            assert_ne!(va.infoset_hash(), vb.infoset_hash());
            let (oa, ob) = (ab.player_view(&spec, opp), ba.player_view(&spec, opp));
            assert!(oa.own_pending_top.is_empty() && oa.opp_deck_known_top.is_empty());
            assert_eq!(oa, ob);
            assert_eq!(oa.infoset_hash(), ob.infoset_hash());
            let refs = ab.visible_card_refs(&spec, actor, &[0; crate::MAX_CARDS]);
            let defs: Vec<_> = refs.own_pending_top.iter().map(|r| r.def_id).collect();
            assert_eq!(defs, va.own_pending_top);
            for st in [&ab, &ba] {
                assert_opp_noninterference(st, &spec, opp);
                let copy = st.clone_with_permuted_hidden(&spec, actor, 7);
                assert_eq!(st.player_view(&spec, actor), copy.player_view(&spec, actor));
            }
        }
    }

    #[test]
    fn final_r1_private_search_preserves_public_stack_on_opp_resample_and_decline() {
        let assert_never_in_prizes = |st: &MatchState, spec: &MatchSpec, cards: &[CardId]| {
            for seed in 0..64u64 {
                let perm = st.clone_with_permuted_hidden(spec, Seat::P1, seed);
                perm.verify_invariants().unwrap();
                assert_eq!(st.player_view(spec, Seat::P1), perm.player_view(spec, Seat::P1));
                let mut cur = perm.piles[prize_pile(Seat::P0)].head;
                while cur != NONE_U8 {
                    assert!(
                        !cards.contains(&CardId(cur)),
                        "seed {seed} moved known-non-prize card {cur} into prizes"
                    );
                    cur = perm.cards[cur as usize].next;
                }
            }
        };

        // 1. No-shuffle VM private deck search: before pick, decline, and private picks of A / B / C.
        let spec = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorHand,
                reveal_public: false,
            },
        ]);
        let mut st = ready_main_state(&spec, 3);
        let c5 = take_from_deck(&mut st, &spec, Seat::P0, 5);
        let c6 = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.push_pile_front(deck_pile(Seat::P0), c6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st.push_pile_front(deck_pile(Seat::P0), c5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        assert_eq!(
            st.player_view(&spec, Seat::P1).opp_deck_known_top,
            [CardDefId(5), CardDefId(6)]
        );
        run_main_program(&mut st, &spec);
        assert_eq!(st.phase(), Phase::AwaitPrompt);
        assert!(st.player_view(&spec, Seat::P1).opp_deck_known_top.is_empty());
        assert_never_in_prizes(&st, &spec, &[c5, c6]);

        // Decline with 0 picks (no shuffle): physical and opponent-known top [5, 6] preserved.
        let mut declined = st.snapshot();
        declined.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(
            declined.player_view(&spec, Seat::P1).opp_deck_known_top,
            [CardDefId(5), CardDefId(6)]
        );
        declined.verify_invariants().unwrap();

        // Private pick of A (5), B (6), or unrevealed C (1) closing with NO shuffle:
        // opponent view must be bit-identical across all three, and c5/c6 never enter prizes.
        let mut views = Vec::new();
        for pick_def in [5u16, 6, 1] {
            let mut picked = st.snapshot();
            picked
                .apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
                .unwrap();
            assert_eq!(picked.phase(), Phase::Main);
            let v = picked.player_view(&spec, Seat::P1);
            assert!(v.opp_deck_known_top.is_empty(), "pick {pick_def} leaked deck top");
            assert_never_in_prizes(&picked, &spec, &[c5, c6]);
            views.push(v);
        }
        assert_eq!(views[0], views[1]);
        assert_eq!(views[0], views[2]);

        // 2. Stage-2 attachment prompt (`AttachToChosenActorSlots`): private energy pick of A, B,
        // or unrevealed C into `VmChooseSlot` hides deck top and preserves non-prize exclusion.
        let mut spec_att = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::AnyEnergy,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::AttachToChosenActorSlots,
                reveal_public: false,
            },
        ]);
        // Turn def 5 into a third distinct Energy so we can pick unrevealed C (5) vs stacked A (2) / B (4).
        spec_att.card_defs[5] = CardDef::basic_energy(CardDefId(5), 16, Element::Water);
        let mut st_att = ready_main_state(&spec_att, 3);
        let e2 = take_from_deck(&mut st_att, &spec_att, Seat::P0, 2);
        let e4 = take_from_deck(&mut st_att, &spec_att, Seat::P0, 4);
        st_att.push_pile_front(deck_pile(Seat::P0), e4, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st_att.push_pile_front(deck_pile(Seat::P0), e2, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        run_main_program(&mut st_att, &spec_att);
        let mut att_views = Vec::new();
        for pick_def in [2u16, 4, 5] {
            let mut s = st_att.snapshot();
            s.apply_action(&spec_att, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
                .unwrap();
            assert_eq!(s.prompt_kind(), PromptKind::VmChooseSlot);
            let v = s.player_view(&spec_att, Seat::P1);
            assert!(v.opp_deck_known_top.is_empty());
            assert_never_in_prizes(&s, &spec_att, &[e2, e4]);
            att_views.push(v);
        }
        assert_eq!(att_views[0], att_views[1]);
        assert_eq!(att_views[0], att_views[2]);

        // 3. Legacy `SearchDeckToHand` awaiting shuffle (`Phase::AwaitChance`) and after shuffle.
        let mut spec_leg = expansion_spec(vec![]);
        spec_leg.card_defs[2] = trainer_card(2, 13, TrainerKind::Item, None);
        spec_leg.card_defs[2].trainer_effect = Some(crate::spec::SimpleEffect::SearchDeckToHand {
            filter: CardFilter::Any,
            min_count: 0,
            max_count: 1,
            reveal_public: false,
        });
        let mut st_leg = ready_main_state(&spec_leg, 3);
        let item = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 2);
        st_leg.push_pile_back(hand_pile(Seat::P0), item, Zone::Hand, REVEAL_P0);
        let l5 = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 5);
        let l6 = take_from_deck(&mut st_leg, &spec_leg, Seat::P0, 6);
        st_leg.push_pile_front(deck_pile(Seat::P0), l6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st_leg.push_pile_front(deck_pile(Seat::P0), l5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st_leg
            .apply_action(&spec_leg, Action::PlayTrainer { def_id: CardDefId(2) })
            .unwrap();
        let mut leg_pre_views = Vec::new();
        let mut leg_post_views = Vec::new();
        for pick_def in [5u16, 6, 1] {
            let mut s = st_leg.snapshot();
            s.apply_action(&spec_leg, Action::ChooseCardDef { def_id: CardDefId(pick_def) })
                .unwrap();
            assert_eq!(s.phase(), Phase::AwaitChance);
            let v_pre = s.player_view(&spec_leg, Seat::P1);
            assert!(v_pre.opp_deck_known_top.is_empty());
            assert_never_in_prizes(&s, &spec_leg, &[l5, l6]);
            leg_pre_views.push(v_pre);
            s.apply_chance(&spec_leg, 0).unwrap();
            assert_eq!(s.phase(), Phase::Main);
            let v_post = s.player_view(&spec_leg, Seat::P1);
            assert!(v_post.opp_deck_known_top.is_empty());
            assert_never_in_prizes(&s, &spec_leg, &[l5, l6]);
            leg_post_views.push(v_post);
        }
        assert_eq!(leg_pre_views[0], leg_pre_views[1]);
        assert_eq!(leg_pre_views[0], leg_pre_views[2]);
        assert_eq!(leg_post_views[0], leg_post_views[1]);
        assert_eq!(leg_post_views[0], leg_post_views[2]);

        // 4. Subsequent `TopDeckSplit` after a private non-shuffle pick must preserve non-prize
        // exclusion on A/B through TempReveal into Hand and bottom of Deck.
        let spec_split = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorHand,
                reveal_public: false,
            },
            Instr::TopDeckSplit { look: 2 },
        ]);
        let mut st_split = ready_main_state(&spec_split, 3);
        let s5 = take_from_deck(&mut st_split, &spec_split, Seat::P0, 5);
        let s6 = take_from_deck(&mut st_split, &spec_split, Seat::P0, 6);
        st_split.push_pile_front(deck_pile(Seat::P0), s6, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st_split.push_pile_front(deck_pile(Seat::P0), s5, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        run_main_program(&mut st_split, &spec_split);
        st_split.apply_action(&spec_split, Action::ChooseCardDef { def_id: CardDefId(1) }).unwrap();
        assert_eq!(st_split.prompt_kind(), PromptKind::VmChooseCardDef);
        assert_never_in_prizes(&st_split, &spec_split, &[s5, s6]);
        st_split.apply_action(&spec_split, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
        assert_eq!(st_split.phase(), Phase::Main);
        assert_never_in_prizes(&st_split, &spec_split, &[s5, s6]);

        // 5. Public deck search -> hand shuffle (`ShuffleHandIntoDeck` and legacy `ShuffleHandAndDraw`)
        // preserves non-prize exclusion for the publicly revealed card.
        let spec_shuf = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorHand,
                reveal_public: true,
            },
            Instr::ShuffleHandIntoDeck { seat: RelSeat::Actor },
        ]);
        let mut st_shuf = ready_main_state(&spec_shuf, 3);
        let pub5 = st_shuf.find_first_in_pile_by_def(&spec_shuf, deck_pile(Seat::P0), CardDefId(5)).unwrap();
        run_main_program(&mut st_shuf, &spec_shuf);
        st_shuf.apply_action(&spec_shuf, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
        assert_eq!(st_shuf.phase(), Phase::AwaitChance);
        assert_never_in_prizes(&st_shuf, &spec_shuf, &[pub5]);
        st_shuf.apply_chance(&spec_shuf, 0).unwrap();
        assert_eq!(st_shuf.phase(), Phase::Main);
        assert_never_in_prizes(&st_shuf, &spec_shuf, &[pub5]);
    }

    #[test]
    fn final_r2_legacy_deck_search_keeps_actor_prizes_fixed_on_resample() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[2] = trainer_card(2, 13, TrainerKind::Item, None);
        spec.card_defs[2].trainer_effect = Some(crate::spec::SimpleEffect::SearchDeckToHand {
            filter: CardFilter::Any,
            min_count: 0,
            max_count: 1,
            reveal_public: false,
        });
        let mut st = ready_main_state(&spec, 3);
        let item = take_from_deck(&mut st, &spec, Seat::P0, 2);
        st.push_pile_back(hand_pile(Seat::P0), item, Zone::Hand, REVEAL_P0);
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st.prompt_kind(), PromptKind::ChooseDeckSearchCard);
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        let base_prizes = sorted_pile_defs(&st, &spec, prize_pile(Seat::P0));
        for seed in 0..64u64 {
            let perm = st.clone_with_permuted_hidden(&spec, Seat::P0, seed);
            assert_eq!(
                sorted_pile_defs(&perm, &spec, prize_pile(Seat::P0)),
                base_prizes,
                "seed {seed} altered actor prizes after legacy deck search"
            );
        }
        st.verify_invariants().unwrap();
    }

    #[test]
    fn final_r4_foreign_energy_returns_to_owner_discard_on_retreat_and_ko() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].retreat_cost = 1;
        // Retreat path: P0's energy attached to P1's Active returns to P0's discard on P1 retreat.
        let mut st_retreat = ready_main_state(&spec, 3);
        let b = take_from_deck(&mut st_retreat, &spec, Seat::P1, 0);
        let bslot = st_retreat.first_empty_bench_slot(Seat::P1).unwrap();
        st_retreat.place_basic_on_slot(bslot, b, false);
        st_retreat.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(st_retreat.active_seat(), Seat::P1);
        assert_eq!(st_retreat.phase(), Phase::Main);
        attach_from_deck(&mut st_retreat, &spec, Seat::P0, 4, 9);
        let p0_disc = st_retreat.piles[discard_pile(Seat::P0)].len;
        let p1_disc = st_retreat.piles[discard_pile(Seat::P1)].len;
        st_retreat
            .apply_action(&spec, Action::Retreat { bench_slot: bslot as u8 })
            .unwrap();
        assert_eq!(st_retreat.piles[discard_pile(Seat::P0)].len, p0_disc + 1);
        assert_eq!(st_retreat.piles[discard_pile(Seat::P1)].len, p1_disc);
        st_retreat.verify_invariants().unwrap();

        // KO path: P0's energy attached to P1's Active returns to P0's discard on KO.
        let mut st_ko = ready_main_state(&spec, 3);
        attach_from_deck(&mut st_ko, &spec, Seat::P0, 4, 9);
        let p0_disc = st_ko.piles[discard_pile(Seat::P0)].len;
        let p1_disc = st_ko.piles[discard_pile(Seat::P1)].len;
        st_ko.board[9].damage = st_ko.effective_hp(&spec, 9) - 10;
        st_ko.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st_ko.piles[discard_pile(Seat::P0)].len, p0_disc + 1);
        assert_eq!(st_ko.piles[discard_pile(Seat::P1)].len, p1_disc + 1);
        st_ko.verify_invariants().unwrap();
    }

    #[test]
    fn final_r5_loop_choice_restoring_hp_clears_stale_attack_ko_marker() {
        let mut spec = expansion_spec(vec![
            Instr::BenchSnipeDamage { damage: 20 },
            Instr::MoveOppDamageCounters { max_counters: 2 },
        ]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[5].passive = PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask: 1 << 27 };
        spec.card_defs[6].hp = 200;
        spec.card_defs[6].prize_value = 2;
        spec.card_defs[6].trait_mask = 1 << 27;
        let mut st = ready_main_state(&spec, 3);
        let def6 = take_from_deck(&mut st, &spec, Seat::P1, 6);
        let b10 = st.first_empty_bench_slot(Seat::P1).unwrap();
        st.place_basic_on_slot(b10, def6, false);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, b10);
        st.board[b10].damage = 180;
        // Snipe b10 for 20 -> 200/200 with attack-KO marker, then MoveOppDamageCounters (max 2).
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
        assert_ne!(st.board[b10].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE, 0);
        // Iteration 1: move 1 counter OFF b10 -> slot 9 (b10 drops to 190 < 200).
        st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        // `continue_vm_loop` MUST clear the stale attack-KO marker on b10.
        assert_eq!(
            st.board[b10].flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE,
            0,
            "continue_vm_loop must clear stale attack-KO marker when b10 drops below lethal"
        );
        // Iteration 2: move 1 counter FROM slot 9 BACK ONTO b10 (b10 returns to 200 by effect).
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b10 as u8 }).unwrap();
        assert_eq!(st.piles[prize_pile(Seat::P0)].len, 0, "full 2 Prizes awarded");
        assert_eq!(st.outcome(), Some(MatchOutcome::Winner(Seat::P0)));
        st.verify_invariants().unwrap();
    }

    // --- M6c surgical micro-primitives --------------------------------------------------

    #[test]
    fn m6c_top_and_bottom_deck_pick_reveal_public_exposes_only_chosen_card() {
        for from_bottom in [false, true] {
            let instr = if from_bottom {
                Instr::BottomDeckPick {
                    look: 3,
                    min: 0,
                    max: 1,
                    filter: CardFilter::BasicEnergy,
                    rest_dest: TopDeckRest::ShuffleIntoDeck,
                    reveal_public: true,
                }
            } else {
                Instr::TopDeckPick {
                    look: 3,
                    min: 0,
                    max: 1,
                    filter: CardFilter::BasicEnergy,
                    rest_dest: TopDeckRest::ShuffleIntoDeck,
                    reveal_public: true,
                    dest: PickDest::ActorHand,
                }
            };
            let spec = expansion_spec(vec![instr]);
            let mut st = ready_main_state(&spec, 3);
            let e = take_from_deck(&mut st, &spec, Seat::P0, 2);
            if from_bottom {
                st.push_pile_back(deck_pile(Seat::P0), e, Zone::Deck, 0);
            } else {
                st.push_pile_front(deck_pile(Seat::P0), e, Zone::Deck, 0);
            }
            run_main_program(&mut st, &spec);
            assert_eq!(st.prompt_kind(), PromptKind::VmChooseCardDef);
            assert_opp_noninterference(&st, &spec, Seat::P1);
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
            assert_eq!(st.phase(), Phase::AwaitChance);
            assert_eq!(st.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
            st.apply_chance(&spec, 0).unwrap();
            assert_eq!(st.phase(), Phase::Main);
            assert_eq!(st.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
            assert_opp_noninterference(&st, &spec, Seat::P1);
            st.verify_invariants().unwrap();
        }
    }

    #[test]
    fn m6c_discard_tools_min_one_and_return_attached_energy_to_hand() {
        let spec = expansion_spec(vec![Instr::DiscardTools {
            seat: RelSeat::Opponent,
            both_players: true,
            min: 1,
            max: 2,
        }]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P0, 5, 0);
        attach_from_deck(&mut st, &spec, Seat::P1, 5, 9);
        run_main_program(&mut st, &spec);
        // min = 1 forbids Done before first discard.
        assert!(!st.legal_actions(&spec).contains(&Action::Done));
        st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
        assert!(st.legal_actions(&spec).contains(&Action::Done));
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert!(st.slot_has_tool(0) && !st.slot_has_tool(9));
        st.verify_invariants().unwrap();

        // HealSlotAndDiscardAttachedEnergy with return_to_hand: true returns Energy to owner hand.
        let spec_heal = expansion_spec(vec![Instr::HealSlotAndDiscardAttachedEnergy {
            seat: RelSeat::Actor,
            filter: BoardFilter::DamagedWithTrait(1 << 27),
            return_to_hand: true,
        }]);
        let mut st_h = ready_main_state(&spec_heal, 3);
        attach_from_deck(&mut st_h, &spec_heal, Seat::P0, 2, 0);
        st_h.board[0].damage = 60;
        let hand_before = st_h.piles[hand_pile(Seat::P0)].len;
        let disc_before = st_h.piles[discard_pile(Seat::P0)].len;
        run_main_program(&mut st_h, &spec_heal);
        st_h.apply_action(&spec_heal, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(st_h.board[0].damage, 0);
        assert_eq!(st_h.piles[hand_pile(Seat::P0)].len, hand_before + 1);
        assert_eq!(st_h.piles[discard_pile(Seat::P0)].len, disc_before);
        assert!(!st_h.slot_has_attached_energy(&spec_heal, 0, false));
        st_h.verify_invariants().unwrap();
    }

    #[test]
    fn m6c_same_species_bench_attach_to_host_and_move_host_energy() {
        // SameSpeciesAsSource -> ActorBench puts matching Basic from discard onto Bench.
        let spec = expansion_spec(vec![Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src: PickZone::Discard,
            filter: CardFilter::SameSpeciesAsSource,
            min: 0,
            max: 2,
            distinct_elements: false,
            dest: PickDest::ActorBench,
            reveal_public: false,
        }]);
        let mut st = ready_main_state(&spec, 3);
        let copy0 = take_from_deck(&mut st, &spec, Seat::P0, 0);
        let other = take_from_deck(&mut st, &spec, Seat::P0, 1);
        st.push_pile_back(discard_pile(Seat::P0), copy0, Zone::Discard, REVEAL_PUBLIC);
        st.push_pile_back(discard_pile(Seat::P0), other, Zone::Discard, REVEAL_PUBLIC);
        run_main_program(&mut st, &spec);
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Done, Action::ChooseCardDef { def_id: CardDefId(0) }]
        );
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(0) }).unwrap();
        assert_eq!(st.bench_count(Seat::P0), 1);
        st.verify_invariants().unwrap();

        // PickDest::AttachToHost + MoveHostEnergyToBench.
        let spec2 = expansion_spec(vec![
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 1,
                distinct_elements: false,
                dest: PickDest::AttachToHost,
                reveal_public: false,
            },
            Instr::MoveHostEnergyToBench { basic_only: true },
        ]);
        let mut st2 = ready_main_state(&spec2, 3);
        let e = take_from_deck(&mut st2, &spec2, Seat::P0, 2);
        st2.push_pile_back(hand_pile(Seat::P0), e, Zone::Hand, REVEAL_P0);
        let b = move_def_deck_to_bench(&mut st2, &spec2, Seat::P0, CardDefId(1));
        run_main_program(&mut st2, &spec2);
        st2.apply_action(&spec2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert!(st2.slot_has_attached_energy(&spec2, 0, false));
        st2.apply_action(&spec2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st2.legal_actions(&spec2).as_slice(), &[Action::ChooseSlot { slot: b as u8 }]);
        st2.apply_action(&spec2, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert!(!st2.slot_has_attached_energy(&spec2, 0, false));
        assert!(st2.slot_has_attached_energy(&spec2, b, false));
        st2.verify_invariants().unwrap();
    }

    #[test]
    fn m6c_draw_until_heal_board_self_damage_raw_damage_and_opp_scales() {
        let mut spec = expansion_spec(vec![
            Instr::DrawUntilHandSize { count: 4 },
            Instr::HealBoard { seat: RelSeat::Actor, amount: 30 },
            Instr::SelfAttackDamage { damage: 20 },
            Instr::DealRawActiveDamage { base: 70, ignore_defender_effects: false },
        ]);
        // Give defender Fire weakness (would double 70 -> 140 if W/R were applied).
        spec.card_defs[0].weakness = Some(Element::Fire);
        spec.card_defs[1].resistance = Some(Element::Fire);
        let mut st = ready_main_state(&spec, 3);
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        st.board[0].damage = 50;
        st.board[b].damage = 40;
        run_main_program(&mut st, &spec);
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, 4);
        assert_eq!(st.board[0].damage, 40, "50 - 30 heal + 20 recoil");
        assert_eq!(st.board[b].damage, 10, "40 - 30 heal");
        assert_eq!(st.board[9].damage, 70, "raw damage ignores Weakness");
        st.verify_invariants().unwrap();

        // OppActiveAttachedEnergy + OppWeaknessOverrideTo + DamageBoostForTraitExcludingSelf.
        let mut spec2 = expansion_spec(vec![Instr::DealScaledDamage {
            base: 10,
            per_unit: 30,
            scale: DamageScale::OppActiveAttachedEnergy,
            ignore_defender_effects: false,
        }]);
        spec2.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec2.card_defs[0].element = Element::Psychic;
        spec2.card_defs[1].element = Element::Dragon;
        spec2.card_defs[1].hp = 250;
        spec2.card_defs[1].trait_mask = 1 << 27;
        spec2.card_defs[0].passive = PassiveEffect::OppWeaknessOverrideTo {
            target_element: Element::Dragon,
            new_weakness: Element::Psychic,
        };
        spec2.card_defs[1].passive = PassiveEffect::DamageBoostForTraitExcludingSelf {
            trait_mask: 1 << 27,
            amount: 20,
        };
        let mut st2 = ready_main_state(&spec2, 3);
        let b0 = move_def_deck_to_bench(&mut st2, &spec2, Seat::P0, CardDefId(1));
        let b1 = move_def_deck_to_bench(&mut st2, &spec2, Seat::P1, CardDefId(1));
        st2.swap_active_with_bench(Seat::P1, b1);
        attach_from_deck(&mut st2, &spec2, Seat::P1, 2, 9);
        attach_from_deck(&mut st2, &spec2, Seat::P1, 4, 9);
        assert_ne!(b0, 0);
        // Active P0 (species 11, trait 1<<27, Psychic) gets +20 from bench species 12 (different species),
        // base 10 + 30*2 = 70, +20 = 90, x2 Psychic weakness from OppWeaknessOverrideTo = 180!
        st2.apply_action(&spec2, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st2.board[9].damage, 180);
        st2.verify_invariants().unwrap();
    }

    #[test]
    fn m6c_prevent_attack_and_ability_effects_and_each_opp_slot_counters() {
        let mut spec = expansion_spec(vec![Instr::PlaceCountersOnEachOppSlot { counters: 2 }]);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
        let mut st = ready_main_state(&spec, 3);
        let b_shield = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let b_plain = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(0));
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 20);
        assert_eq!(st.board[b_plain].damage, 20);
        assert_eq!(st.board[b_shield].damage, 0, "shielded bench takes 0 counters");
        st.verify_invariants().unwrap();

        // Ability targeting a PreventOppAttackAndAbilityEffects opponent is blocked,
        // while a Trainer (Supporter) is NOT blocked.
        let mut spec_ab = expansion_spec(vec![Instr::PlaceCountersOnChosenOppSlot { counters: 3 }]);
        spec_ab.card_defs[0].ability = Some(AbilityDef {
            program: Some(ProgramId(0)),
            ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
        });
        spec_ab.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
        let mut st_ab = ready_main_state(&spec_ab, 3);
        let b_sh = move_def_deck_to_bench(&mut st_ab, &spec_ab, Seat::P1, CardDefId(1));
        st_ab.apply_action(&spec_ab, Action::UseAbility { slot: 0 }).unwrap();
        st_ab.apply_action(&spec_ab, Action::ChooseSlot { slot: b_sh as u8 }).unwrap();
        assert_eq!(st_ab.board[b_sh].damage, 0, "ability counters blocked by Hide 'n' Sneak");
        st_ab.verify_invariants().unwrap();
    }

    #[test]
    fn m6c_new_filters_conditions_and_hand_bench_has_ability() {
        let mut spec = expansion_spec(vec![Instr::SwitchOwnMatchingBenchToActive {
            filter: BoardFilter::BenchOfElementExcludingSourceSpecies(Element::Fire),
            poison_new_active: false,
        }]);
        spec.card_defs[0].ability = Some(AbilityDef {
            program: Some(ProgramId(0)),
            ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
        });
        // Give def 0 hand_bench_condition and P1 Active PreventDamageFromOppWithAbility.
        spec.card_defs[6].hand_bench_condition = Some(Condition::StadiumInPlay);
        spec.card_defs[1].passive = PassiveEffect::PreventDamageFromOppWithAbility;
        let mut st = ready_main_state(&spec, 3);
        let b_same = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(0));
        let b_diff = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(6));
        assert!(st.slot_matches_board_filter(&spec, b_same, BoardFilter::BenchWithTrait(1 << 27)));
        assert!(st.slot_matches_board_filter(&spec, b_diff, BoardFilter::BenchHasSpecies(22)));
        assert!(!st.eval_condition(&spec, Seat::P0, Some(0), 0, Condition::HostDamaged));
        st.board[0].damage = 10;
        assert!(st.eval_condition(&spec, Seat::P0, Some(0), 0, Condition::HostDamaged));
        assert!(st.eval_condition(&spec, Seat::P0, None, 0, Condition::HandSizeBelow(5)));
        // SwitchOwnMatchingBenchToActive excludes species 11 (b_same), offers only species 22 (b_diff).
        st.apply_action(&spec, Action::UseAbility { slot: 0 }).unwrap();
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: b_diff as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: b_diff as u8 }).unwrap();
        // Now def 6 (hand_bench_condition = Some) is Active; P1 swaps def 1 (PreventDamageFromOppWithAbility) to Active.
        let p1_wall = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, p1_wall);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 0, "hand_bench_condition counts as an Ability for PreventDamageFromOppWithAbility");
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m6c_audit_host_incarnation_shielded_energy_move_and_public_return() {
        // 1a. SwitchActive(Actor) swaps Active with Bench: SelfAttackDamage must follow original
        // host onto Bench (NOT hit the incoming Active!).
        let spec_sw = expansion_spec(vec![
            Instr::SwitchActive { seat: RelSeat::Actor },
            Instr::SelfAttackDamage { damage: 40 },
        ]);
        let mut st_sw = ready_main_state(&spec_sw, 3);
        let b = move_def_deck_to_bench(&mut st_sw, &spec_sw, Seat::P0, CardDefId(1));
        run_main_program(&mut st_sw, &spec_sw);
        st_sw.apply_action(&spec_sw, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert_eq!(st_sw.board[0].damage, 0, "incoming Active must not take old host recoil");
        assert_eq!(st_sw.board[b].damage, 40, "original host on Bench takes its own recoil");
        st_sw.verify_invariants().unwrap();

        // 1b. BounceOrShuffleHost clears host and promotes replacement: SelfAttackDamage skips.
        let mut spec_b = expansion_spec(vec![
            Instr::BounceOrShuffleHost { to_deck: false },
            Instr::SelfAttackDamage { damage: 40 },
        ]);
        spec_b.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let mut st_b = ready_main_state(&spec_b, 3);
        let b1 = move_def_deck_to_bench(&mut st_b, &spec_b, Seat::P0, CardDefId(1));
        st_b.apply_action(&spec_b, Action::Attack { attack_idx: 0 }).unwrap();
        st_b.apply_action(&spec_b, Action::ChooseSlot { slot: b1 as u8 }).unwrap();
        assert_eq!(st_b.board[0].damage, 0, "promoted replacement must not take bounced host recoil");
        st_b.verify_invariants().unwrap();

        // 2. MoveOppActiveEnergyToBench skips shielded opponent Bench and never detaches Energy.
        let mut spec_mv = expansion_spec(vec![Instr::MoveOppActiveEnergyToBench]);
        spec_mv.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec_mv.card_defs[1].passive = PassiveEffect::PreventOppAttackAndAbilityEffects;
        let mut st_mv = ready_main_state(&spec_mv, 3);
        let sh_b = move_def_deck_to_bench(&mut st_mv, &spec_mv, Seat::P1, CardDefId(1));
        attach_from_deck(&mut st_mv, &spec_mv, Seat::P1, 2, 9);
        st_mv.apply_action(&spec_mv, Action::Attack { attack_idx: 0 }).unwrap();
        assert!(st_mv.slot_has_attached_energy(&spec_mv, 9, false), "Energy stays on Active");
        assert!(!st_mv.slot_has_attached_energy(&spec_mv, sh_b, false), "shielded Bench untouched");
        st_mv.verify_invariants().unwrap();

        // 3. HealSlotAndDiscardAttachedEnergy { return_to_hand: true } exposes returned Energy
        // publicly in opp_revealed_hand and keeps it fixed in hand across opponent resampling.
        let spec_ret = expansion_spec(vec![Instr::HealSlotAndDiscardAttachedEnergy {
            seat: RelSeat::Actor,
            filter: BoardFilter::Any,
            return_to_hand: true,
        }]);
        let mut st_ret = ready_main_state(&spec_ret, 3);
        attach_from_deck(&mut st_ret, &spec_ret, Seat::P0, 2, 0);
        st_ret.board[0].damage = 50;
        run_main_program(&mut st_ret, &spec_ret);
        st_ret.apply_action(&spec_ret, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(st_ret.player_view(&spec_ret, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
        assert_opp_noninterference(&st_ret, &spec_ret, Seat::P1);
        st_ret.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_admission_opcodes_53_to_59_and_validation() {
        assert_eq!(std::mem::size_of::<MatchState>(), 2816);
        assert_eq!(std::mem::align_of::<MatchState>(), 64);
        let new_ops = [
            Instr::CopyBenchAttack { filter: BoardFilter::Any },
            Instr::MoveOwnEnergyToHost { switch_host_to_active: true },
            Instr::MoveHostEnergy {
                min: 1,
                max: 2,
                filter: CardFilter::EnergyProviding(Element::Water),
                to_hand: false,
                to_deck: true,
            },
            Instr::AttachToDistinctTargets {
                src: PickZone::Deck,
                card_filter: CardFilter::BasicEnergyOfElement(Element::Darkness),
                board_filter: BoardFilter::HasElement(Element::Darkness),
                min_targets: 1,
                max_targets: 2,
                counters_on_attached: 0,
                poison_if_active: true,
                heal_amount: 0,
            },
            Instr::DiscardTopDeck { seat: RelSeat::Opponent, count: 1 },
            Instr::DiscardRandomHand { seat: RelSeat::Opponent, count: 2 },
            Instr::MultiplyOppCounters { min_targets: 0, max_targets: 2, multiplier: 2 },
        ];
        let mut ids: Vec<u8> = new_ops.iter().map(Instr::opcode_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids, (53..60).collect::<Vec<u8>>());
        assert_eq!(Instr::OPCODE_COUNT, 100);
        assert!(try_expansion_spec(new_ops.to_vec()).is_ok());

        for bad in [
            Instr::MoveHostEnergy {
                min: 2,
                max: 1,
                filter: CardFilter::BasicEnergy,
                to_hand: false,
                to_deck: false,
            },
            Instr::MoveHostEnergy {
                min: 0,
                max: 0,
                filter: CardFilter::BasicEnergy,
                to_hand: false,
                to_deck: false,
            },
            Instr::MoveHostEnergy {
                min: 1,
                max: 1,
                filter: CardFilter::BasicEnergy,
                to_hand: true,
                to_deck: true,
            },
            Instr::AttachToDistinctTargets {
                src: PickZone::Deck,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 0,
                max_targets: 0,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            },
            Instr::AttachToDistinctTargets {
                src: PickZone::Hand,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 2,
                max_targets: 1,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            },
            Instr::DiscardTopDeck { seat: RelSeat::Actor, count: 0 },
            Instr::DiscardRandomHand { seat: RelSeat::Opponent, count: 0 },
            Instr::MultiplyOppCounters { min_targets: 0, max_targets: 0, multiplier: 2 },
            Instr::MultiplyOppCounters { min_targets: 0, max_targets: 2, multiplier: 1 },
            Instr::TopDeckPick {
                look: 4,
                min: 0,
                max: 2,
                filter: CardFilter::Any,
                dest: PickDest::ActorDiscard,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: true,
            },
            Instr::ChooseMode {
                count: 2,
                jump_targets: [1, 1, 0],
                mode_conds: [None, None, Some(Condition::StadiumInPlay)],
            },
        ] {
            assert!(try_expansion_spec(vec![bad]).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn m7a_combined_two_card_stadium_play_replace_discard_and_canonical_order() {
        let mut left_def = trainer_card(4, 90, TrainerKind::Stadium, None);
        left_def.is_combined_stadium = true;
        left_def.passive = PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Evolution,
        };
        let mut right_def = trainer_card(5, 90, TrainerKind::Stadium, None);
        right_def.is_combined_stadium = true;
        right_def.passive = left_def.passive;
        let mut stage1 = base_creature(6, 22, Stage::Stage1, Element::Fire, 200);
        stage1.evolves_from_species = Some(11);
        stage1.ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
        let mut basic0 = base_creature(0, 11, Stage::Basic, Element::Fire, 180);
        basic0.ability = Some(AbilityDef::new(SimpleEffect::Draw { count: 1 }));
        let defs = vec![
            basic0,
            base_creature(1, 12, Stage::Basic, Element::Water, 180),
            CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
            trainer_card(3, 14, TrainerKind::Stadium, None),
            left_def,
            right_def,
            stage1,
        ];
        let deck = [0, 1, 2, 3, 4, 4, 5, 6, 0, 1, 1, 1, 2, 2].map(CardDefId);
        let spec = MatchSpec::with_programs(
            test_format(),
            defs,
            vec![CompiledProgram::from_instrs(
                vec![],
                vec![Instr::DiscardStadium, Instr::Halt],
            )],
            &deck,
            &deck,
        )
        .unwrap();

        let mut st = ready_main_state(&spec, 3);
        let left1 = take_from_deck(&mut st, &spec, Seat::P0, 4);
        let left2 = take_from_deck(&mut st, &spec, Seat::P0, 4);
        st.push_pile_back(hand_pile(Seat::P0), left1, Zone::Hand, reveal_bit_for(Seat::P0));
        st.push_pile_back(hand_pile(Seat::P0), left2, Zone::Hand, reveal_bit_for(Seat::P0));
        // Only two copies of Left half (no Right half) -> cannot play combined Stadium.
        assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(4) }));
        assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(5) }));

        let right = take_from_deck(&mut st, &spec, Seat::P0, 5);
        st.push_pile_back(hand_pile(Seat::P0), right, Zone::Hand, reveal_bit_for(Seat::P0));
        // Both halves in hand -> canonical lower def_id (4) is legal, higher (5) is not duplicated.
        assert!(st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(4) }));
        assert!(!st.legal_actions(&spec).contains(&Action::PlayTrainer { def_id: CardDefId(5) }));

        // Evolve P0 Active (def 0 -> def 6 Stage1) to observe Evolution ability lock.
        let evo = take_from_deck(&mut st, &spec, Seat::P0, 6);
        st.evolve_slot(&spec, 0, evo);
        assert!(st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));

        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
        assert_eq!(st.header.stadium_card, left1.0);
        assert_eq!(st.cards[left1.0 as usize].next, right.0);
        assert_eq!(st.cards[right.0 as usize].zone, Zone::Stadium as u8);
        assert!(!st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));
        st.verify_invariants().unwrap();

        // DiscardStadium removes BOTH halves to owner's Discard and restores Evolution ability.
        run_main_program(&mut st, &spec);
        assert_eq!(st.header.stadium_card, NONE_U8);
        assert_eq!(st.cards[left1.0 as usize].zone, Zone::Discard as u8);
        assert_eq!(st.cards[right.0 as usize].zone, Zone::Discard as u8);
        assert!(st.legal_actions(&spec).contains(&Action::UseAbility { slot: 0 }));
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_basic_energy_provides_double_and_post_wr_damage_reductions() {
        let mut spec = expansion_spec(vec![
            Instr::DealScaledDamage {
                base: 0,
                per_unit: 30,
                scale: DamageScale::OwnBoardEnergyOfTwoElements(Element::Grass, Element::Fire),
                ignore_defender_effects: false,
            },
            Instr::ApplyHostLock {
                kind: HostLockKind::ReduceDamageTaken(30),
                turns_ahead: 2,
            },
        ]);
        // Def 2 = Basic Grass Energy, Def 4 = Special Grass Energy (must NOT be doubled).
        spec.card_defs[2] = CardDef::basic_energy(CardDefId(2), 13, Element::Grass);
        spec.card_defs[4] = special_energy(4, 15, Element::Grass);
        // Def 1 = passive BasicEnergyProvidesDouble(Grass).
        spec.card_defs[1].passive = PassiveEffect::BasicEnergyProvidesDouble(Element::Grass);
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[0].hp = 300;
        let mut st = ready_main_state(&spec, 3);
        let b1 = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let b2 = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        assert_ne!(b1, b2);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0); // Basic Grass -> doubled to 2 (non-stacking!)
        attach_from_deck(&mut st, &spec, Seat::P0, 4, 0); // Special Grass -> stays 1
        assert_eq!(
            st.attached_energy_units(&spec, 0),
            3,
            "2 from Basic + 1 from Special, non-stacking"
        );
        // Verify ability lock suppresses BasicEnergyProvidesDouble back to 1+1 = 2.
        spec.card_defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::Any,
        };
        let lock_stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, lock_stad);
        assert_eq!(
            st.attached_energy_units(&spec, 0),
            2,
            "ability lock suppresses BasicEnergyProvidesDouble"
        );
        st.discard_stadium(&spec);
        assert_eq!(st.attached_energy_units(&spec, 0), 3);

        // Post-W/R damage reductions: Weakness x2 first, then trait Tool (-50) + element Stadium (-30) + ReduceDamageTakenHost (-30).
        let mega_bit = 1u32 << 31;
        spec.card_defs[0].element = Element::Fire;
        spec.card_defs[0].trait_mask = mega_bit;
        spec.card_defs[0].weakness = None;
        spec.card_defs[1].element = Element::Metal;
        spec.card_defs[1].weakness = Some(Element::Fire);
        spec.card_defs[1].hp = 300;
        spec.card_defs[1].trait_mask = 0;
        spec.card_defs[5].passive = PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
            attacker_trait: mega_bit,
            excluded_host_trait: mega_bit,
            amount: 50,
        };
        spec.card_defs[3].passive = PassiveEffect::DamageReductionForElementStadium {
            element: Element::Metal,
            amount: 30,
        };
        let p1_metal = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        st.swap_active_with_bench(Seat::P1, p1_metal);
        let vest = take_from_deck(&mut st, &spec, Seat::P1, 5);
        st.attach_card_to_slot(9, vest, Zone::AttachedTool);
        let lab = take_from_deck(&mut st, &spec, Seat::P1, 3);
        st.play_stadium(&spec, Seat::P1, lab);
        // Base damage = 30 * 3 = 90 -> x2 Fire weakness = 180 -> -50 Vest -30 Lab = 100.
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 100);
        // Now P0 Active has ReduceDamageTaken(30) for opponent's turn; P1 hits P0 for 50 -> 20.
        spec.card_defs[1].attacks[0].as_mut().unwrap().base_damage = 50;
        spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.active_seat(), Seat::P1);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(
            st.board[0].damage, 20,
            "ReduceDamageTakenHost reduces opponent attack by 30"
        );
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_extra_tera_active_ko_prize_choose_mode_and_multistage_devolve() {
        // 1. ExtraPrizeOnActiveKoIfTera + OppPrizesEqual(2) + hit-and-run.
        let mut spec = expansion_spec(vec![
            Instr::DealActiveDamage { base: 200 },
            Instr::SwitchActive {
                seat: RelSeat::Actor,
            },
        ]);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![Condition::OppPrizesEqual(2)],
            vec![
                Instr::AddSeatLock {
                    kind: EffectKind::ExtraPrizeOnActiveKoIfTera,
                    turns_ahead: 1,
                },
                Instr::Halt,
            ],
        ));
        spec.card_defs[0].is_tera = true;
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[5] = trainer_card(5, 16, TrainerKind::Supporter, Some(ProgramId(1)));

        let mut st = ready_main_state(&spec, 3);
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let _b_opp = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        // Ensure P1 has exactly 2 Prizes (test_format deals 2 Prizes by default).
        assert_eq!(st.piles[prize_pile(Seat::P1)].len, 2);
        let extra_prize_sup = take_from_deck(&mut st, &spec, Seat::P0, 5);
        st.push_pile_back(hand_pile(Seat::P0), extra_prize_sup, Zone::Hand, reveal_bit_for(Seat::P0));
        assert!(st.eval_condition(&spec, Seat::P0, None, 0, Condition::OppPrizesEqual(2)));
        st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(5) }).unwrap();
        // Tera P0 Active KOs P1 Active (1-prize Basic) AND switches to Bench before KO check!
        // With 2 Prizes total, taking 1+1 = 2 Prizes awards all remaining Prizes immediately -> Terminal!
        let mut st_non_tera = st.snapshot();
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert_eq!(
            st.piles[prize_pile(Seat::P0)].len,
            0,
            "ExtraPrizeOnActiveKoIfTera granted +1 Prize on Tera Active KO"
        );
        assert_eq!(st.phase(), Phase::Terminal);
        st.verify_invariants().unwrap();
        // Non-Tera control: without Tera flag, same KO awards only 1 Prize (game continues!).
        spec.card_defs[0].is_tera = false;
        st_non_tera.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        st_non_tera.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert_eq!(st_non_tera.phase(), Phase::AwaitPrompt, "non-Tera takes only 1 Prize");
        let act = st_non_tera.legal_actions(&spec).as_slice()[0];
        st_non_tera.apply_action(&spec, act).unwrap();
        if st_non_tera.phase() == Phase::AwaitPrompt {
            let act2 = st_non_tera.legal_actions(&spec).as_slice()[0];
            st_non_tera.apply_action(&spec, act2).unwrap();
        }
        assert_eq!(st_non_tera.piles[prize_pile(Seat::P0)].len, 1);
        st_non_tera.verify_invariants().unwrap();

        // 2. ChooseMode with mode_conds: auto-branches when only 1 mode is legal.
        let spec_cm = expansion_spec(vec![
            Instr::ChooseMode {
                count: 2,
                jump_targets: [1, 3, 0],
                mode_conds: [Some(Condition::StadiumInPlay), None, None],
            },
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 3,
            },
            Instr::Halt,
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
        ]);
        let mut st_cm = ready_main_state(&spec_cm, 3);
        let hand0 = st_cm.piles[hand_pile(Seat::P0)].len;
        run_main_program(&mut st_cm, &spec_cm);
        assert_eq!(st_cm.phase(), Phase::Main, "auto-branched to the single legal mode");
        assert_eq!(st_cm.piles[hand_pile(Seat::P0)].len, hand0 + 1);

        // 3. Multi-stage DevolveOwnSlot (Stage2 -> Stage1 or Basic), public hand reveal,
        // and SLOT_CANT_EVOLVE_THIS_TURN blocks AllowSameTurnEvolution stadium.
        let mut s1_def = base_creature(4, 15, Stage::Stage1, Element::Fire, 150);
        s1_def.evolves_from_species = Some(11);
        let mut s2_def = base_creature(6, 22, Stage::Stage2, Element::Fire, 230);
        s2_def.evolves_from_species = Some(15);
        let mut evo_stadium_def = trainer_card(3, 14, TrainerKind::Stadium, None);
        evo_stadium_def.passive = PassiveEffect::AllowSameTurnEvolution {
            element: Element::Fire,
        };
        let defs_dev = vec![
            base_creature(0, 11, Stage::Basic, Element::Fire, 100),
            base_creature(1, 12, Stage::Basic, Element::Water, 180),
            CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
            evo_stadium_def,
            s1_def,
            trainer_card(5, 16, TrainerKind::Tool, None),
            s2_def,
        ];
        let deck_dev = [0, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1, 2, 2, 4].map(CardDefId);
        let spec_dev = MatchSpec::with_programs(
            test_format(),
            defs_dev,
            vec![CompiledProgram::from_instrs(
                vec![],
                vec![Instr::DevolveOwnSlot { element: None }, Instr::Halt],
            )],
            &deck_dev,
            &deck_dev,
        )
        .unwrap();
        let mut st_dev = ready_main_state(&spec_dev, 3);
        let s1 = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 4);
        let s2 = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 6);
        st_dev.evolve_slot(&spec_dev, 0, s1);
        st_dev.evolve_slot(&spec_dev, 0, s2);
        let evo_stad = take_from_deck(&mut st_dev, &spec_dev, Seat::P0, 3);
        st_dev.play_stadium(&spec_dev, Seat::P0, evo_stad);
        run_main_program(&mut st_dev, &spec_dev);
        st_dev.apply_action(&spec_dev, Action::ChooseSlot { slot: 0 }).unwrap();
        assert_eq!(
            st_dev.legal_actions(&spec_dev).as_slice(),
            &[Action::ChooseCount { count: 1 }, Action::ChooseCount { count: 2 }]
        );
        // Devolve 2 stages (Stage2 + Stage1 both returned publicly to hand).
        st_dev.apply_action(&spec_dev, Action::ChooseCount { count: 2 }).unwrap();
        assert_eq!(spec_dev.def_id_of(CardId(st_dev.board[0].root_card)), CardDefId(0));
        assert_eq!(
            st_dev.player_view(&spec_dev, Seat::P1).opp_revealed_hand,
            [CardDefId(4), CardDefId(6)]
        );
        // Even with AllowSameTurnEvolution stadium in play, devolve blocks re-evolving this turn!
        assert!(
            !st_dev
                .legal_actions(&spec_dev)
                .contains(&Action::Evolve { def_id: CardDefId(4), slot: 0 })
        );
        assert_opp_noninterference(&st_dev, &spec_dev, Seat::P1);
        st_dev.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_top_deck_pick_attach_and_shuffle_to_bottom_noninterference() {
        let spec = expansion_spec(vec![Instr::TopDeckPick {
            look: 4,
            min: 0,
            max: 4,
            filter: CardFilter::BasicEnergy,
            dest: PickDest::AttachToChosenActorSlots,
            rest_dest: TopDeckRest::ShuffleToBottom,
            reveal_public: true,
        }]);
        let mut st = ready_main_state(&spec, 3);
        let bench = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        let e = take_from_deck(&mut st, &spec, Seat::P0, 2);
        st.push_pile_front(deck_pile(Seat::P0), e, Zone::Deck, 0);
        let deck_before = st.piles[deck_pile(Seat::P0)].len;
        run_main_program(&mut st, &spec);
        // Stage 1: choose Energy def 2.
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        // Stage 2: choose bench slot to attach Energy.
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.apply_action(&spec, Action::ChooseSlot { slot: bench as u8 }).unwrap();
        // Stage 1 again: stop with Done -> remaining 3 looked-at cards enter ShuffleHandToBottom.
        st.apply_action(&spec, Action::Done).unwrap();
        assert_eq!(st.phase(), Phase::AwaitChance);
        assert_eq!(st.header.chance_kind, ChanceKind::ShuffleHandToBottom as u8);
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.apply_chance(&spec, 0).unwrap();
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before - 1);
        assert!(st.slot_has_attached_energy(&spec, bench, false));
        assert_opp_noninterference(&st, &spec, Seat::P1);
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_copy_bench_attack_move_own_energy_and_move_host_energy() {
        // 1. CopyBenchAttack + anti-recursion + HostExtraEnergyAtLeast.
        let mut spec = expansion_spec(vec![Instr::CopyBenchAttack {
            filter: BoardFilter::BenchWithTrait(1 << 27),
        }]);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::DealActiveDamage { base: 40 },
                Instr::JumpIf {
                    cond: Condition::HostExtraEnergyAtLeast(1),
                    target_pc: 3,
                },
                Instr::Halt,
                Instr::DealActiveDamage { base: 50 },
                Instr::Halt,
            ],
        ));
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost =
            EnergyCost::single(Element::Fire, 1, 0);
        spec.card_defs[1].trait_mask = 1 << 27;
        spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(1));
        spec.card_defs[1].attacks[1] = Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::colorless(0),
            base_damage: 0,
            effect: AttackEffect::None,
            program: Some(ProgramId(0)), // recursive CopyBenchAttack -> must be filtered out!
        });
        let mut st = ready_main_state(&spec, 3);
        let b_copy = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        // Attach 2 Energy to host (1 cost + 1 extra) -> copies bench atk 0 and triggers +50 bonus!
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: b_copy as u8 }]);
        st.apply_action(&spec, Action::ChooseSlot { slot: b_copy as u8 }).unwrap();
        // Only attack 0 is copyable (attack 1 has CopyBenchAttack), so it auto-executes: 40 + 50 = 90!
        assert_eq!(st.board[9].damage, 90);
        st.verify_invariants().unwrap();

        // 2. MoveOwnEnergyToHost { switch_host_to_active: true }.
        let mut spec_m = expansion_spec(vec![Instr::MoveOwnEnergyToHost {
            switch_host_to_active: true,
        }]);
        spec_m.card_defs[1].ability = Some(AbilityDef {
            program: Some(ProgramId(0)),
            ..AbilityDef::new(SimpleEffect::Draw { count: 0 })
        });
        let mut st_m = ready_main_state(&spec_m, 3);
        let host_b = move_def_deck_to_bench(&mut st_m, &spec_m, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st_m, &spec_m, Seat::P0, 2, 0);
        st_m.apply_action(&spec_m, Action::UseAbility { slot: host_b as u8 }).unwrap();
        assert_eq!(spec_m.def_id_of(CardId(st_m.board[0].root_card)), CardDefId(1));
        st_m.apply_action(&spec_m, Action::ChooseSlot { slot: host_b as u8 }).unwrap();
        assert!(st_m.slot_has_attached_energy(&spec_m, 0, false));
        assert!(!st_m.slot_has_attached_energy(&spec_m, host_b, false));
        st_m.verify_invariants().unwrap();

        // 3. MoveHostEnergy to hand (public reveal) and to deck (shuffle).
        let spec_h = expansion_spec(vec![Instr::MoveHostEnergy {
            min: 1,
            max: 1,
            filter: CardFilter::EnergyProviding(Element::Fire),
            to_hand: true,
            to_deck: false,
        }]);
        let mut st_h = ready_main_state(&spec_h, 3);
        attach_from_deck(&mut st_h, &spec_h, Seat::P0, 2, 0);
        run_main_program(&mut st_h, &spec_h);
        st_h.apply_action(&spec_h, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st_h.player_view(&spec_h, Seat::P1).opp_revealed_hand, [CardDefId(2)]);
        assert_opp_noninterference(&st_h, &spec_h, Seat::P1);
        st_h.verify_invariants().unwrap();

        let spec_d = expansion_spec(vec![Instr::MoveHostEnergy {
            min: 1,
            max: u8::MAX,
            filter: CardFilter::BasicEnergy,
            to_hand: false,
            to_deck: true,
        }]);
        let mut st_d = ready_main_state(&spec_d, 3);
        attach_from_deck(&mut st_d, &spec_d, Seat::P0, 2, 0);
        attach_from_deck(&mut st_d, &spec_d, Seat::P0, 2, 0);
        run_main_program(&mut st_d, &spec_d);
        assert_eq!(st_d.phase(), Phase::AwaitChance);
        assert_eq!(st_d.header.chance_kind, ChanceKind::ShuffleDeck as u8);
        st_d.apply_chance(&spec_d, 0).unwrap();
        assert!(!st_d.slot_has_attached_energy(&spec_d, 0, false));
        st_d.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_attach_distinct_targets_discard_top_random_hand_and_multiply_counters() {
        // 1. AttachToDistinctTargets (Deck, distinct slots, counters, poison Active, fail-to-find, shuffle).
        let spec_a = expansion_spec(vec![Instr::AttachToDistinctTargets {
            src: PickZone::Deck,
            card_filter: CardFilter::BasicEnergy,
            board_filter: BoardFilter::Any,
            min_targets: 1,
            max_targets: 2,
            counters_on_attached: 2,
            poison_if_active: true,
            heal_amount: 0,
        }]);
        let mut st_a = ready_main_state(&spec_a, 3);
        let b = move_def_deck_to_bench(&mut st_a, &spec_a, Seat::P0, CardDefId(1));
        run_main_program(&mut st_a, &spec_a);
        assert!(!st_a.legal_actions(&spec_a).contains(&Action::Done));
        st_a.apply_action(&spec_a, Action::ChooseSlot { slot: 0 }).unwrap();
        assert!(st_a.deck_multiset_known(Seat::P0));
        assert_opp_noninterference(&st_a, &spec_a, Seat::P1);
        st_a.apply_action(&spec_a, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st_a.board[0].damage, 20, "2 counters placed on attached target");
        assert_ne!(st_a.board[0].special_conditions & crate::COND_POISONED, 0, "Active poisoned");
        // Second target prompt must exclude slot 0 (distinct targets!) and offer slot b + Done.
        assert!(!st_a.legal_actions(&spec_a).contains(&Action::ChooseSlot { slot: 0 }));
        assert!(st_a.legal_actions(&spec_a).contains(&Action::ChooseSlot { slot: b as u8 }));
        st_a.apply_action(&spec_a, Action::ChooseSlot { slot: b as u8 }).unwrap();
        // Fail-to-find on second target via Done -> triggers ShuffleDeck.
        st_a.apply_action(&spec_a, Action::Done).unwrap();
        assert_eq!(st_a.phase(), Phase::AwaitChance);
        assert_eq!(st_a.header.chance_kind, ChanceKind::ShuffleDeck as u8);
        st_a.apply_chance(&spec_a, 0).unwrap();
        assert_eq!(st_a.board[b].damage, 0);
        assert_eq!(st_a.board[b].special_conditions, 0);
        assert_opp_noninterference(&st_a, &spec_a, Seat::P1);
        st_a.verify_invariants().unwrap();

        // 2. DiscardTopDeck + DiscardRandomHand (UniformChoice chance + noninterference).
        let spec_m = expansion_spec(vec![
            Instr::DiscardTopDeck {
                seat: RelSeat::Opponent,
                count: 2,
            },
            Instr::DiscardRandomHand {
                seat: RelSeat::Opponent,
                count: 2,
            },
        ]);
        let mut st_m = ready_main_state(&spec_m, 3);
        for _ in 0..3 {
            let c = st_m.pop_pile_front(deck_pile(Seat::P1)).unwrap();
            st_m.push_pile_back(hand_pile(Seat::P1), c, Zone::Hand, reveal_bit_for(Seat::P1));
        }
        let opp_deck0 = st_m.piles[deck_pile(Seat::P1)].len;
        let opp_hand0 = st_m.piles[hand_pile(Seat::P1)].len;
        run_main_program(&mut st_m, &spec_m);
        assert_eq!(st_m.piles[deck_pile(Seat::P1)].len, opp_deck0 - 2);
        assert_eq!(st_m.phase(), Phase::AwaitChance);
        assert_eq!(st_m.header.chance_kind, ChanceKind::VmRandomHandDiscard as u8);
        assert_eq!(st_m.header.chance_outcomes, u16::from(opp_hand0));
        assert_opp_noninterference(&st_m, &spec_m, Seat::P0);
        let out1 = st_m.apply_chance(&spec_m, 0).unwrap();
        assert_eq!(
            out1,
            StepOutcome::Chance {
                spec: crate::ChanceSpec::UniformChoice,
                outcomes: u16::from(opp_hand0 - 1),
            }
        );
        st_m.apply_chance(&spec_m, 0).unwrap();
        assert_eq!(st_m.phase(), Phase::Main);
        assert_eq!(st_m.piles[hand_pile(Seat::P1)].len, opp_hand0 - 2);
        st_m.verify_invariants().unwrap();

        // 3. MultiplyOppCounters doubles counters on up to 2 distinct opponent slots & respects shield.
        let mut spec_x = expansion_spec(vec![Instr::MultiplyOppCounters {
            min_targets: 0,
            max_targets: 2,
            multiplier: 2,
        }]);
        spec_x.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec_x.card_defs[1].passive = PassiveEffect::PreventOppAttackEffects;
        let mut st_x = ready_main_state(&spec_x, 3);
        let sh_b = move_def_deck_to_bench(&mut st_x, &spec_x, Seat::P1, CardDefId(1));
        st_x.board[9].damage = 40;
        st_x.board[sh_b].damage = 30;
        st_x.apply_action(&spec_x, Action::Attack { attack_idx: 0 }).unwrap();
        st_x.apply_action(&spec_x, Action::ChooseSlot { slot: 9 }).unwrap();
        st_x.apply_action(&spec_x, Action::ChooseSlot { slot: sh_b as u8 }).unwrap();
        assert_eq!(st_x.board[9].damage, 80, "unshielded Active doubled from 40 -> 80");
        assert_eq!(st_x.board[sh_b].damage, 30, "shielded Bench stays 30");
        st_x.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_audit_p1_copy_bench_attack_fuel_continuation_and_legacy_effects() {
        // Short caller (CopyBenchAttack + Draw(1)) copies a longer bench program (5 instrs)
        // AND continues to Draw(1) after the copied program Halts.
        let mut spec = expansion_spec(vec![
            Instr::CopyBenchAttack {
                filter: BoardFilter::Any,
            },
            Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            },
        ]);
        spec.programs.push(CompiledProgram::from_instrs(
            vec![Condition::HostExtraEnergyAtLeast(1)],
            vec![
                Instr::Noop,
                Instr::Noop,
                Instr::Noop,
                Instr::DealActiveDamage { base: 60 },
                Instr::Halt,
            ],
        ));
        spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::single(Element::Fire, 1, 0);
        // Also test HostExtraEnergyAtLeast directly as an attack precondition on slot 0 attack 1!
        spec.card_defs[0].attacks[1] = Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::single(Element::Fire, 1, 0),
            base_damage: 0,
            effect: AttackEffect::None,
            program: Some(ProgramId(1)),
        });
        spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(1));
        spec.card_defs[1].attacks[1] = Some(AttackDef {
            usable_turn_one_going_first: false,
            cost: EnergyCost::colorless(0),
            base_damage: 30,
            effect: AttackEffect::CoinFlipBonusDamage { bonus_damage: 40 },
            program: None,
        });

        let mut st = ready_main_state(&spec, 3);
        let b = move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        // With 1 Energy (0 extra): direct attack 1 precondition fails; copy offers only legacy attack 1!
        assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
        let mut st_legacy = st.snapshot();
        st_legacy.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        st_legacy.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
        // Legacy CoinFlipBonusDamage auto-selected (program 1 precondition failed) -> Chance node!
        assert_eq!(st_legacy.phase(), Phase::AwaitChance);
        let hand_before = st_legacy.piles[hand_pile(Seat::P0)].len;
        st_legacy.apply_chance(&spec, 1).unwrap(); // heads -> 30 + 40 = 70, then caller Draw(1)!
        assert_eq!(st_legacy.board[9].damage, 70);
        assert_eq!(st_legacy.piles[hand_pile(Seat::P0)].len, hand_before + 1);
        st_legacy.verify_invariants().unwrap();

        // With 2 Energy (1 extra): direct attack 1 precondition passes AND copied longer program runs
        // on fresh child fuel, then resumes caller's trailing Draw(1)!
        attach_from_deck(&mut st, &spec, Seat::P0, 2, 0);
        assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 1 }));
        let hand0 = st.piles[hand_pile(Seat::P0)].len;
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        st.apply_action(&spec, Action::ChooseSlot { slot: b as u8 }).unwrap();
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::ChooseCount { count: 0 }, Action::ChooseCount { count: 1 }]
        );
        st.apply_action(&spec, Action::ChooseCount { count: 0 }).unwrap();
        assert_eq!(st.board[9].damage, 60);
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, hand0 + 1, "caller Draw(1) ran after child Halt");
        st.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_audit_p1_ability_lock_no_energy_recursion_and_mode_cond_privacy() {
        // 1. Admission rejects DamagedActiveWithMinEnergy inside LockAbilitiesByFilter / WhileActive.
        let mut defs = expansion_spec(vec![]).card_defs;
        defs[3].passive = PassiveEffect::LockAbilitiesByFilter {
            filter: BoardFilter::DamagedActiveWithMinEnergy(1),
        };
        let deck = [0, 1, 1, 2, 1, 2, 3, 4, 5, 6, 0, 1, 1, 1].map(CardDefId);
        assert!(MatchSpec::with_programs(test_format(), defs.clone(), vec![], &deck, &deck).is_err());
        defs[3].passive = PassiveEffect::None;
        defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::DamagedActiveWithMinEnergy(1),
            opp_active_only: false,
        };
        assert!(MatchSpec::with_programs(test_format(), defs, vec![], &deck, &deck).is_err());

        // 2. Admission rejects ChooseMode inspecting hidden Deck/Hand/CanEvolutionSkip,
        // attack preconditions inspecting hidden Deck/Hand, and CopyBenchAttack inside RevealOppHand.
        for bad_cond in [
            Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Deck,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
            Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
            Condition::CanEvolutionSkip,
        ] {
            assert!(
                try_expansion_spec(vec![
                    Instr::ChooseMode {
                        count: 2,
                        jump_targets: [1, 2, 0],
                        mode_conds: [Some(bad_cond), None, None],
                    },
                    Instr::Noop,
                    Instr::Noop,
                ])
                .is_err(),
                "{bad_cond:?} must be rejected in ChooseMode"
            );
        }
        // Attack precondition reading Deck or Hand must be rejected by MatchSpec admission.
        let mut atk_defs = expansion_spec(vec![]).card_defs;
        atk_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        let bad_atk_prog = CompiledProgram::from_instrs(
            vec![Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Deck,
                filter: CardFilter::BasicEnergy,
                min: 1,
            }],
            vec![Instr::DealActiveDamage { base: 30 }, Instr::Halt],
        );
        assert!(MatchSpec::with_programs(
            test_format(),
            atk_defs,
            vec![bad_atk_prog],
            &deck,
            &deck,
        )
        .is_err());
        // CopyBenchAttack inside open RevealOppHand must be rejected.
        assert!(try_expansion_spec(vec![
            Instr::RevealOppHand { active: true },
            Instr::CopyBenchAttack {
                filter: BoardFilter::Any,
            },
            Instr::RevealOppHand { active: false },
        ])
        .is_err());
    }

    #[test]
    fn m7a_audit_p1_cross_seat_host_and_p2_shuffle_to_bottom_knowledge() {
        // 1. Cross-seat host (actor = P0, host = P1 Active): MoveOwnEnergyToHost is a safe no-op,
        // and MoveHostEnergy routes P1's Energy to P1's Hand (not P0's).
        let spec = expansion_spec(vec![
            Instr::MoveOwnEnergyToHost {
                switch_host_to_active: true,
            },
            Instr::MoveHostEnergy {
                min: 1,
                max: u8::MAX,
                filter: CardFilter::BasicEnergy,
                to_hand: true,
                to_deck: false,
            },
        ]);
        let mut st = ready_main_state(&spec, 3);
        attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
        let p0_hand0 = st.piles[hand_pile(Seat::P0)].len;
        let p1_hand0 = st.piles[hand_pile(Seat::P1)].len;
        st.start_vm_program(
            &spec,
            ProgramId(0),
            Seat::P0,
            9,
            9,
            st.board[9].incarnation,
            st.board[9].root_card,
            VmContext::Main,
        );
        assert_eq!(st.piles[hand_pile(Seat::P0)].len, p0_hand0, "P0 hand unchanged");
        assert_eq!(st.piles[hand_pile(Seat::P1)].len, p1_hand0 + 1, "P1 Energy returned to P1 hand");
        st.verify_invariants().unwrap();

        // 2. ShuffleToBottom with 1 unpicked card keeps exact reveal_bit_for(actor);
        // with 2+ unpicked cards marks REVEAL_OWNER_KNOWN_NOT_PRIZE so actor resampling never
        // swaps them into Prizes.
        let spec_s = expansion_spec(vec![Instr::TopDeckPick {
            look: 2,
            min: 0,
            max: 1,
            filter: CardFilter::Any,
            dest: PickDest::ActorHand,
            rest_dest: TopDeckRest::ShuffleToBottom,
            reveal_public: false,
        }]);
        let mut st_s = ready_main_state(&spec_s, 3);
        // Put 1 Energy + 1 non-Energy on top: picking Energy leaves 1 card -> no shuffle, keeps exact mask!
        let c1 = take_from_deck(&mut st_s, &spec_s, Seat::P0, 1);
        let e1 = take_from_deck(&mut st_s, &spec_s, Seat::P0, 2);
        st_s.push_pile_front(deck_pile(Seat::P0), c1, Zone::Deck, 0);
        st_s.push_pile_front(deck_pile(Seat::P0), e1, Zone::Deck, 0);
        let mut st_two = st_s.snapshot();
        run_main_program(&mut st_s, &spec_s);
        st_s.apply_action(&spec_s, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(st_s.phase(), Phase::Main, "1 unpicked card skips trivial shuffle");
        assert_ne!(st_s.cards[c1.0 as usize].reveal_mask & reveal_bit_for(Seat::P0), 0);
        st_s.verify_invariants().unwrap();

        // Declining on st_two leaves 2 cards ({c1, e1}) in group 1; a second ShuffleToBottom
        // puts 2 more cards ({c2, c3}) in group 2 strictly AFTER group 1!
        run_main_program(&mut st_two, &spec_s);
        st_two.apply_action(&spec_s, Action::Done).unwrap();
        st_two.apply_chance(&spec_s, 0).unwrap();
        let mut deck_order = [CardId(0); MAX_CARDS];
        let dn = st_two.collect_pile(deck_pile(Seat::P0), &mut deck_order);
        let (c2, c3) = (deck_order[0], deck_order[1]);
        assert!(dn >= 6);
        run_main_program(&mut st_two, &spec_s);
        st_two.apply_action(&spec_s, Action::Done).unwrap();
        st_two.apply_chance(&spec_s, 0).unwrap();
        for seed in 1..=10u64 {
            let resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P0, seed);
            assert_eq!(resampled.cards[c1.0 as usize].zone, Zone::Deck as u8);
            assert_eq!(resampled.cards[e1.0 as usize].zone, Zone::Deck as u8);
            assert_eq!(resampled.cards[c2.0 as usize].zone, Zone::Deck as u8);
            assert_eq!(resampled.cards[c3.0 as usize].zone, Zone::Deck as u8);
            let mut order = [CardId(0); MAX_CARDS];
            let n = resampled.collect_pile(deck_pile(Seat::P0), &mut order);
            let group1 = &order[n - 4..n - 2];
            let group2 = &order[n - 2..n];
            assert!(group1.contains(&c1) && group1.contains(&e1), "group 1 stays strictly before group 2");
            assert!(group2.contains(&c2) && group2.contains(&c3), "group 2 stays strictly at the bottom");
        }
        // Opponent-perspective resampling clears private bottom-group IDs so it never manufactures
        // owner bottom knowledge on swapped cards!
        let opp_resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P1, 42);
        for cid_u8 in 0..spec_s.card_count {
            if opp_resampled.cards[cid_u8 as usize].owner == Seat::P0 as u8 {
                assert_eq!(
                    opp_resampled.cards[cid_u8 as usize].flags,
                    0,
                    "opponent resampling must clear owner bottom-group IDs"
                );
            }
        }
        // Verify Astra's 3 exact P2-2 regression probes:
        // (a) removing a singleton separator between two bottom groups never merges them;
        // (b) a publicly revealed 1-card hand bottomed via ShuffleHandToBottomDeck stays fixed for both seats;
        // (c) opponent resampling at pending ChanceKind::ShuffleHandToBottom still tags the bottomed group for owner.
        let single_card = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        st_two.push_pile_back(
            hand_pile(Seat::P0),
            single_card,
            Zone::Hand,
            REVEAL_PUBLIC | reveal_bit_for(Seat::P0),
        );
        let spec_sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
            seat: RelSeat::Actor,
        }]);
        run_main_program(&mut st_two, &spec_sh);
        st_two.apply_chance(&spec_sh, 0).unwrap();
        // (b) Both owner AND opponent resampling keep the publicly revealed singleton fixed at bottom!
        for seed in 0..=8u64 {
            for viewer in [Seat::P0, Seat::P1] {
                let res = st_two.clone_with_permuted_hidden(&spec_s, viewer, seed);
                let mut order = [CardId(0); MAX_CARDS];
                let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
                assert_eq!(order[n - 1], single_card, "public singleton stays fixed for {viewer:?}");
            }
        }
        // Bottom another 2-card group {h1, h2} AFTER single_card, then test (c) opponent resample at pending chance
        // AND (a) removing single_card so {c2,c3} and {h1,h2} physically touch!
        let h1 = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        let h2 = st_two.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        st_two.push_pile_back(hand_pile(Seat::P0), h1, Zone::Hand, reveal_bit_for(Seat::P0));
        st_two.push_pile_back(hand_pile(Seat::P0), h2, Zone::Hand, reveal_bit_for(Seat::P0));
        run_main_program(&mut st_two, &spec_sh);
        // (c) Opponent resamples while pending ShuffleHandToBottom, then chance resolves -> owner still keeps bottom pair!
        let mut opp_at_chance = st_two.clone_with_permuted_hidden(&spec_sh, Seat::P1, 0);
        let mut buf_cards = [CardId(0); MAX_CARDS];
        let bn = opp_at_chance.collect_pile(shuffle_buf_pile(Seat::P0), &mut buf_cards);
        assert_eq!(bn, 2);
        opp_at_chance.apply_chance(&spec_sh, 0).unwrap();
        for seed in 0..=8u64 {
            let own_res = opp_at_chance.clone_with_permuted_hidden(&spec_sh, Seat::P0, seed);
            let mut order = [CardId(0); MAX_CARDS];
            let n = own_res.collect_pile(deck_pile(Seat::P0), &mut order);
            let bot = &order[n - 2..n];
            assert!(
                bot.contains(&buf_cards[0]) && bot.contains(&buf_cards[1]),
                "opponent resample at pending ShuffleHandToBottom must not erase owner bottom group"
            );
        }
        // Resolve chance on st_two, then (a) remove single_card from deck without shuffling -> {c2,c3} touches {h1,h2}
        st_two.apply_chance(&spec_sh, 0).unwrap();
        st_two.remove_from_pile(deck_pile(Seat::P0), single_card);
        st_two.push_pile_back(
            hand_pile(Seat::P0),
            single_card,
            Zone::Hand,
            REVEAL_PUBLIC | reveal_bit_for(Seat::P0),
        );
        for seed in 0..=10u64 {
            let resampled = st_two.clone_with_permuted_hidden(&spec_s, Seat::P0, seed);
            let mut order = [CardId(0); MAX_CARDS];
            let n = resampled.collect_pile(deck_pile(Seat::P0), &mut order);
            let g2 = &order[n - 4..n - 2];
            let g_hand = &order[n - 2..n];
            assert!(g2.contains(&c2) && g2.contains(&c3), "removing separator must not merge bottom groups");
            assert!(g_hand.contains(&h1) && g_hand.contains(&h2), "later hand bottom group stays distinct");
        }
        // Verify Astra's 5 v5 synthetic probes:
        // (1) TopDeckPick(look=1) preserves REVEAL_PUBLIC on declined bottomed top card.
        let mut st_pub_top = st_two.snapshot();
        let top_c = st_pub_top.piles[deck_pile(Seat::P0)].head;
        st_pub_top.cards[top_c as usize].reveal_mask |= REVEAL_PUBLIC;
        let spec_look1 = expansion_spec(vec![Instr::TopDeckPick {
            look: 1,
            min: 0,
            max: 1,
            filter: CardFilter::Any,
            reveal_public: false,
            rest_dest: TopDeckRest::ShuffleToBottom,
            dest: PickDest::ActorHand,
        }]);
        run_main_program(&mut st_pub_top, &spec_look1);
        st_pub_top.apply_action(&spec_look1, Action::Done).unwrap();
        for seed in 0..=5u64 {
            let res = st_pub_top.clone_with_permuted_hidden(&spec_look1, Seat::P1, seed);
            assert_eq!(res.piles[deck_pile(Seat::P0)].tail, top_c, "publicly known top card stays fixed for opp after look=1 decline");
        }
        // (2) Singleton revealed via RevealOppHand (seat bit, not REVEAL_PUBLIC) stays fixed for opp after bottoming.
        let mut st_rev_hand = st_two.snapshot();
        while let Some(c) = st_rev_hand.pop_pile_front(hand_pile(Seat::P1)) {
            st_rev_hand.push_pile_back(discard_pile(Seat::P1), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let p1_sole = st_rev_hand.pop_pile_front(deck_pile(Seat::P1)).unwrap();
        st_rev_hand.push_pile_back(hand_pile(Seat::P1), p1_sole, Zone::Hand, reveal_bit_for(Seat::P1));
        let spec_rev_sh = expansion_spec(vec![
            Instr::RevealOppHand { active: true },
            Instr::ShuffleHandToBottomDeck { seat: RelSeat::Opponent },
            Instr::RevealOppHand { active: false },
        ]);
        run_main_program(&mut st_rev_hand, &spec_rev_sh);
        st_rev_hand.apply_chance(&spec_rev_sh, 0).unwrap();
        for seed in 0..=5u64 {
            let res = st_rev_hand.clone_with_permuted_hidden(&spec_rev_sh, Seat::P0, seed);
            assert_eq!(res.piles[deck_pile(Seat::P1)].tail, p1_sole.0, "RevealOppHand singleton stays fixed for opp");
        }
        // (3) Publicly revealed 2-card hand shuffled to bottom stays as a known bottom pair for opp too.
        let mut st_pub2 = st_two.snapshot();
        while let Some(c) = st_pub2.pop_pile_front(hand_pile(Seat::P0)) {
            st_pub2.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let pa = st_pub2.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        let pb = st_pub2.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        st_pub2.push_pile_back(hand_pile(Seat::P0), pa, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
        st_pub2.push_pile_back(hand_pile(Seat::P0), pb, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
        run_main_program(&mut st_pub2, &spec_sh);
        st_pub2.apply_chance(&spec_sh, 0).unwrap();
        for seed in 0..=8u64 {
            let res = st_pub2.clone_with_permuted_hidden(&spec_sh, Seat::P1, seed);
            let mut order = [CardId(0); MAX_CARDS];
            let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
            let bot = &order[n - 2..n];
            assert!(bot.contains(&pa) && bot.contains(&pb), "public 2-card hand stays as opp-known bottom pair");
        }
        // (4) Distinct owner-known bottom groups produce distinct owner infoset_hash, while internal order is hidden.
        let mut st_info_a = st_two.snapshot();
        let mut st_info_b = st_two.snapshot();
        let n_cur = st_info_a.piles[deck_pile(Seat::P0)].len;
        assert!(n_cur >= 4);
        // Flip the last two cards (same bottom group) on st_info_a -> identical owner infoset_hash!
        let last1 = st_info_a.pop_pile_back(deck_pile(Seat::P0)).unwrap();
        let last2 = st_info_a.pop_pile_back(deck_pile(Seat::P0)).unwrap();
        let gflag = st_info_a.cards[last1.0 as usize].flags;
        let m1 = st_info_a.cards[last1.0 as usize].reveal_mask;
        let m2 = st_info_a.cards[last2.0 as usize].reveal_mask;
        st_info_a.cards[last1.0 as usize].flags = gflag;
        st_info_a.cards[last2.0 as usize].flags = gflag;
        st_info_a.push_pile_back(deck_pile(Seat::P0), last1, Zone::Deck, m1);
        st_info_a.push_pile_back(deck_pile(Seat::P0), last2, Zone::Deck, m2);
        assert_eq!(
            st_info_a.player_view(&spec_s, Seat::P0).infoset_hash(),
            st_info_b.player_view(&spec_s, Seat::P0).infoset_hash(),
            "internal order within a bottom group must not leak into infoset_hash"
        );
        // Swap one card of the bottom group with an upper-deck card of different CardDefId -> distinct infoset_hash!
        let mut diff_upper = None;
        let mut cur = st_info_b.piles[deck_pile(Seat::P0)].head;
        let bot_def = spec_s.def_id_of(last1);
        while cur != NONE_U8 {
            if st_info_b.cards[cur as usize].flags == 0 && spec_s.def_id_of(CardId(cur)) != bot_def {
                diff_upper = Some(CardId(cur));
                break;
            }
            cur = st_info_b.cards[cur as usize].next;
        }
        if let Some(u_card) = diff_upper {
            let b_card = st_info_b.pop_pile_back(deck_pile(Seat::P0)).unwrap();
            let bf = st_info_b.cards[b_card.0 as usize].flags;
            let bm = st_info_b.cards[b_card.0 as usize].reveal_mask;
            st_info_b.remove_from_pile(deck_pile(Seat::P0), u_card);
            st_info_b.cards[b_card.0 as usize].flags = 0;
            st_info_b.push_pile_front(deck_pile(Seat::P0), b_card, Zone::Deck, 0);
            st_info_b.cards[u_card.0 as usize].flags = bf;
            st_info_b.push_pile_back(deck_pile(Seat::P0), u_card, Zone::Deck, bm);
            assert_ne!(
                st_info_a.player_view(&spec_s, Seat::P0).infoset_hash(),
                st_info_b.player_view(&spec_s, Seat::P0).infoset_hash(),
                "distinct owner-known bottom group multisets must have distinct owner infoset_hash"
            );
        }
        // (5) Full shuffle of a 1-card deck preserves exact public visibility.
        let mut st_one = st_two.snapshot();
        while st_one.piles[deck_pile(Seat::P0)].len > 1 {
            let c = st_one.pop_pile_front(deck_pile(Seat::P0)).unwrap();
            st_one.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let sole_deck_card = CardId(st_one.piles[deck_pile(Seat::P0)].head);
        st_one.cards[sole_deck_card.0 as usize].reveal_mask |= REVEAL_PUBLIC;
        st_one.shuffle_pile(deck_pile(Seat::P0), Zone::Deck, RngDomain::DeckShuffle);
        for seed in 0..=5u64 {
            let res = st_one.clone_with_permuted_hidden(&spec_s, Seat::P1, seed);
            assert_eq!(res.piles[deck_pile(Seat::P0)].head, sole_deck_card.0, "1-card deck shuffle preserves exact visibility");
        }
        // Verify Astra's 6 v6 synthetic probes:
        // (v6-1) Hidden draw from a public unordered bottom pair {pa, pb} never leaks which card was drawn.
        let mut st_draw_a = st_pub2.snapshot();
        while st_draw_a.piles[deck_pile(Seat::P0)].len > 2 {
            let c = st_draw_a.pop_pile_front(deck_pile(Seat::P0)).unwrap();
            st_draw_a.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let mut st_draw_b = st_draw_a.snapshot();
        // Flip the 2-card deck order [x, y] -> [y, x] while preserving the same public pair flags.
        let dx = st_draw_b.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        let dy = st_draw_b.pop_pile_front(deck_pile(Seat::P0)).unwrap();
        let fx = st_draw_b.cards[dx.0 as usize].flags;
        let fy = st_draw_b.cards[dy.0 as usize].flags;
        let mx = st_draw_b.cards[dx.0 as usize].reveal_mask;
        let my = st_draw_b.cards[dy.0 as usize].reveal_mask;
        st_draw_b.cards[dy.0 as usize].flags = fy;
        st_draw_b.push_pile_back(deck_pile(Seat::P0), dy, Zone::Deck, my);
        st_draw_b.cards[dx.0 as usize].flags = fx;
        st_draw_b.push_pile_back(deck_pile(Seat::P0), dx, Zone::Deck, mx);
        assert_eq!(
            st_draw_a.player_view(&spec_sh, Seat::P1),
            st_draw_b.player_view(&spec_sh, Seat::P1),
            "identical opp view before draw"
        );
        let spec_draw1 = expansion_spec(vec![Instr::Draw { seat: RelSeat::Actor, count: 1 }]);
        run_main_program(&mut st_draw_a, &spec_draw1);
        run_main_program(&mut st_draw_b, &spec_draw1);
        assert_eq!(
            st_draw_a.player_view(&spec_draw1, Seat::P1),
            st_draw_b.player_view(&spec_draw1, Seat::P1),
            "private draw from public bottom pair must not reveal drawn card to opp"
        );
        // (v6-4) Shuffling the resulting 1-card deck preserves owner knowledge of the remaining card.
        let rem_card = CardId(st_draw_a.piles[deck_pile(Seat::P0)].head);
        st_draw_a.shuffle_pile(deck_pile(Seat::P0), Zone::Deck, RngDomain::DeckShuffle);
        assert_eq!(
            st_draw_a.player_view(&spec_draw1, Seat::P0).own_deck_known_top,
            vec![spec_draw1.def_id_of(rem_card)],
            "1-card shuffle preserves owner bottom-group knowledge"
        );
        // (v6-2) Private TopDeckPick(look=2, reveal_public=false, rest=Bottom) on public top cards never leaks pick.
        let spec_pick2 = expansion_spec(vec![Instr::TopDeckPick {
            look: 2,
            min: 1,
            max: 1,
            filter: CardFilter::Any,
            reveal_public: false,
            rest_dest: TopDeckRest::Bottom,
            dest: PickDest::ActorHand,
        }]);
        let mut st_p2_a = ready_main_state(&spec_pick2, 17);
        let t_a = take_from_deck(&mut st_p2_a, &spec_pick2, Seat::P0, 0);
        let t_b = take_from_deck(&mut st_p2_a, &spec_pick2, Seat::P0, 2);
        st_p2_a.push_pile_front(deck_pile(Seat::P0), t_b, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        st_p2_a.push_pile_front(deck_pile(Seat::P0), t_a, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        let mut st_p2_b = st_p2_a.snapshot();
        run_main_program(&mut st_p2_a, &spec_pick2);
        run_main_program(&mut st_p2_b, &spec_pick2);
        st_p2_a.apply_action(&spec_pick2, Action::ChooseCardDef { def_id: CardDefId(0) }).unwrap();
        st_p2_b.apply_action(&spec_pick2, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert_eq!(
            st_p2_a.player_view(&spec_pick2, Seat::P1),
            st_p2_b.player_view(&spec_pick2, Seat::P1),
            "private TopDeckPick(look=2, rest=Bottom) must not reveal pick via opp_deck_known_bottom_groups"
        );
        // (v6-5) Taking the sole publicly known card with TopDeckPick(look=1, reveal_public=false) preserves opp_revealed_hand.
        let mut st_take1 = ready_main_state(&spec_look1, 19);
        let sole_top = take_from_deck(&mut st_take1, &spec_look1, Seat::P0, 2);
        st_take1.push_pile_front(deck_pile(Seat::P0), sole_top, Zone::Deck, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        run_main_program(&mut st_take1, &spec_look1);
        st_take1.apply_action(&spec_look1, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
        assert!(
            st_take1.player_view(&spec_look1, Seat::P1).opp_revealed_hand.contains(&CardDefId(2)),
            "taking sole publicly known card must preserve opp_revealed_hand"
        );
        // (v6-3 & v6-6) Partially revealed 2-card hand keeps public card inside bottom pair on opp resampling,
        // and distinct pending public pairs have distinct opp infoset_hash at AwaitChance.
        let mut st_part = ready_main_state(&spec_sh, 23);
        while let Some(c) = st_part.pop_pile_front(hand_pile(Seat::P0)) {
            st_part.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let pub_c = take_from_deck(&mut st_part, &spec_sh, Seat::P0, 2);
        let hid_c = take_from_deck(&mut st_part, &spec_sh, Seat::P0, 0);
        st_part.push_pile_back(hand_pile(Seat::P0), pub_c, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
        st_part.push_pile_back(hand_pile(Seat::P0), hid_c, Zone::Hand, reveal_bit_for(Seat::P0));
        let mut st_pend_a = st_part.snapshot();
        st_pend_a.cards[hid_c.0 as usize].reveal_mask |= REVEAL_PUBLIC;
        let mut st_pend_b = ready_main_state(&spec_sh, 23);
        while let Some(c) = st_pend_b.pop_pile_front(hand_pile(Seat::P0)) {
            st_pend_b.push_pile_back(discard_pile(Seat::P0), c, Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
        }
        let pub_c2 = take_from_deck(&mut st_pend_b, &spec_sh, Seat::P0, 2);
        let pub_c3 = take_from_deck(&mut st_pend_b, &spec_sh, Seat::P0, 2);
        st_pend_b.push_pile_back(hand_pile(Seat::P0), pub_c2, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
        st_pend_b.push_pile_back(hand_pile(Seat::P0), pub_c3, Zone::Hand, REVEAL_PUBLIC | reveal_bit_for(Seat::P0));
        run_main_program(&mut st_pend_a, &spec_sh);
        run_main_program(&mut st_pend_b, &spec_sh);
        assert_ne!(
            st_pend_a.player_view(&spec_sh, Seat::P1).infoset_hash(),
            st_pend_b.player_view(&spec_sh, Seat::P1).infoset_hash(),
            "distinct pending public hands in shuffle_buf must have distinct opp infoset_hash"
        );
        run_main_program(&mut st_part, &spec_sh);
        st_part.apply_chance(&spec_sh, 0).unwrap();
        for seed in 0..=10u64 {
            let res = st_part.clone_with_permuted_hidden(&spec_sh, Seat::P1, seed);
            let mut order = [CardId(0); MAX_CARDS];
            let n = res.collect_pile(deck_pile(Seat::P0), &mut order);
            let bot = &order[n - 2..n];
            assert!(bot.contains(&pub_c), "partial public hand card must stay inside bottom pair on opp resample (seed {seed})");
        }
        assert_opp_noninterference(&st_part, &spec_sh, Seat::P1);
        assert_opp_noninterference(&st_two, &spec_s, Seat::P1);
        st_two.verify_invariants().unwrap();

        // 3. Cross-owner attached Energy moved to deck shuffles the card owner's deck (P1), not P0's!
        let spec_cross = expansion_spec(vec![Instr::MoveHostEnergy {
            min: 1,
            max: u8::MAX,
            filter: CardFilter::BasicEnergy,
            to_hand: false,
            to_deck: true,
        }]);
        let mut st_cross = ready_main_state(&spec_cross, 3);
        let p1_e = take_from_deck(&mut st_cross, &spec_cross, Seat::P1, 2);
        st_cross.attach_card_to_slot(0, p1_e, Zone::AttachedEnergy);
        run_main_program(&mut st_cross, &spec_cross);
        assert_eq!(st_cross.phase(), Phase::AwaitChance);
        assert_eq!(st_cross.pending_shuffle_seat(), Seat::P1, "must shuffle P1's deck, not P0's");
        st_cross.apply_chance(&spec_cross, 0).unwrap();
        assert_eq!(st_cross.cards[p1_e.0 as usize].zone, Zone::Deck as u8);
        st_cross.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_audit_p2_multiply_done_u16_energy_filter_switch_tera_and_settled() {
        // 1. MultiplyOppCounters offers Done, uses u16 arithmetic, and operates on complete counters
        // (15 damage = 1 counter -> doubling adds 10 -> 25; 20 damage * 200 -> 4000).
        let mut spec_m = expansion_spec(vec![Instr::MultiplyOppCounters {
            min_targets: 0,
            max_targets: 2,
            multiplier: 2,
        }]);
        spec_m.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec_m.card_defs[0].hp = 5000;
        let mut st_m = ready_main_state(&spec_m, 3);
        let _b = move_def_deck_to_bench(&mut st_m, &spec_m, Seat::P1, CardDefId(1));
        st_m.board[9].damage = 15;
        st_m.apply_action(&spec_m, Action::Attack { attack_idx: 0 }).unwrap();
        assert!(st_m.legal_actions(&spec_m).contains(&Action::Done));
        st_m.apply_action(&spec_m, Action::ChooseSlot { slot: 9 }).unwrap();
        st_m.apply_action(&spec_m, Action::Done).unwrap();
        assert_eq!(st_m.board[9].damage, 25, "15 damage has 1 complete counter -> +10 = 25");
        st_m.verify_invariants().unwrap();

        let mut spec_m2 = expansion_spec(vec![Instr::MultiplyOppCounters {
            min_targets: 0,
            max_targets: 2,
            multiplier: 200,
        }]);
        spec_m2.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec_m2.card_defs[0].hp = 5000;
        let mut st_m2 = ready_main_state(&spec_m2, 3);
        st_m2.board[9].damage = 20;
        st_m2.apply_action(&spec_m2, Action::Attack { attack_idx: 0 }).unwrap();
        st_m2.apply_action(&spec_m2, Action::ChooseSlot { slot: 9 }).unwrap();
        assert_eq!(st_m2.board[9].damage, 4000, "u16 multiplication avoids u8 2550 cap");
        st_m2.verify_invariants().unwrap();

        // 2. EnergyProviding off-board excludes Stage2AnyDual for non-Colorless elements.
        let mut neo = special_energy(4, 15, Element::Colorless);
        neo.energy_provision = crate::spec::EnergyProvision::Stage2AnyDual;
        assert!(!neo.matches_filter(CardFilter::EnergyProviding(Element::Fire)));
        assert!(neo.matches_filter(CardFilter::EnergyProviding(Element::Colorless)));

        // 3. Switch-before-damage with Tera attacker still credits Tera for ExtraPrizeOnActiveKoIfTera.
        let mut spec_t = expansion_spec(vec![
            Instr::SwitchActive { seat: RelSeat::Actor },
            Instr::DealActiveDamage { base: 200 },
        ]);
        spec_t.programs.push(CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::AddSeatLock {
                    kind: EffectKind::ExtraPrizeOnActiveKoIfTera,
                    turns_ahead: 1,
                },
                Instr::Halt,
            ],
        ));
        spec_t.card_defs[0].is_tera = true;
        spec_t.card_defs[1].is_tera = false;
        spec_t.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
        spec_t.card_defs[5] = trainer_card(5, 16, TrainerKind::Supporter, Some(ProgramId(1)));
        let mut st_t = ready_main_state(&spec_t, 3);
        let b0 = move_def_deck_to_bench(&mut st_t, &spec_t, Seat::P0, CardDefId(1));
        let _b1 = move_def_deck_to_bench(&mut st_t, &spec_t, Seat::P1, CardDefId(1));
        let sup = take_from_deck(&mut st_t, &spec_t, Seat::P0, 5);
        st_t.push_pile_back(hand_pile(Seat::P0), sup, Zone::Hand, reveal_bit_for(Seat::P0));
        st_t.apply_action(&spec_t, Action::PlayTrainer { def_id: CardDefId(5) }).unwrap();
        // Verify active_effects_view exports ExtraPrizeOnActiveKoIfTera (not None!).
        assert_eq!(st_t.active_effects_view()[0].kind, EffectKind::ExtraPrizeOnActiveKoIfTera);
        // Tera P0 Active switches to non-Tera bench BEFORE dealing damage -> still takes 2 Prizes (Terminal)!
        st_t.apply_action(&spec_t, Action::Attack { attack_idx: 0 }).unwrap();
        st_t.apply_action(&spec_t, Action::ChooseSlot { slot: b0 as u8 }).unwrap();
        assert_eq!(st_t.piles[prize_pile(Seat::P0)].len, 0);
        assert_eq!(st_t.phase(), Phase::Terminal);
        st_t.verify_invariants().unwrap();

        // 4. Combined Stadium exposes stadium_partner in PlayerView/VisibleCardRefs and
        // round-trips through SettledMainSnapshot alongside cant_evolve_this_turn and effects!
        let mut left_def = trainer_card(4, 90, TrainerKind::Stadium, None);
        left_def.is_combined_stadium = true;
        let mut right_def = trainer_card(5, 90, TrainerKind::Stadium, None);
        right_def.is_combined_stadium = true;
        let defs_c = vec![
            base_creature(0, 11, Stage::Basic, Element::Fire, 180),
            base_creature(1, 12, Stage::Basic, Element::Water, 180),
            CardDef::basic_energy(CardDefId(2), 13, Element::Fire),
            trainer_card(3, 14, TrainerKind::Stadium, None),
            left_def,
            right_def,
        ];
        let deck_c = [0, 1, 2, 3, 4, 5, 0, 1, 1, 1, 2, 2, 0, 1].map(CardDefId);
        let boost_prog = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::Noop,
                Instr::AddTurnDamageBoost {
                    attacker_filter: BoardFilter::Any,
                    defender_filter: BoardFilter::Any,
                    amount: 30,
                },
                Instr::Halt,
            ],
        );
        let spec_c =
            MatchSpec::with_programs(test_format(), defs_c, vec![boost_prog], &deck_c, &deck_c)
                .unwrap();
        let mut st_c = ready_main_state(&spec_c, 3);
        let l = take_from_deck(&mut st_c, &spec_c, Seat::P0, 4);
        let r = take_from_deck(&mut st_c, &spec_c, Seat::P0, 5);
        st_c.play_combined_stadium(&spec_c, Seat::P0, r, l);
        assert_eq!(st_c.player_view(&spec_c, Seat::P0).stadium, Some((CardDefId(4), Seat::P0)));
        assert_eq!(st_c.player_view(&spec_c, Seat::P0).stadium_partner, Some(CardDefId(5)));
        let ext_map = [0i32; MAX_CARDS];
        assert_eq!(
            st_c.visible_card_refs(&spec_c, Seat::P0, &ext_map).stadium_partner.map(|x| x.def_id),
            Some(CardDefId(5))
        );
        // Round-trip via SettledMainSnapshot with stadium_partner + cant_evolve_this_turn + ReduceDamageTakenHost!
        let mut slots = [crate::SettledBoardSlot::default(); crate::MAX_BOARD_SLOTS];
        slots[0] = crate::SettledBoardSlot {
            root: Some((CardDefId(0), 10)),
            turn_entered: 1,
            cant_evolve_this_turn: true,
            ..crate::SettledBoardSlot::default()
        };
        slots[9] = crate::SettledBoardSlot {
            root: Some((CardDefId(0), 20)),
            turn_entered: 2,
            ..crate::SettledBoardSlot::default()
        };
        let d0: Vec<(CardDefId, i32)> = [1, 2, 3, 0, 1, 1, 1, 2, 2, 1].iter().map(|&d| (CardDefId(d), 0)).collect();
        let p0: Vec<(CardDefId, i32)> = [0].iter().map(|&d| (CardDefId(d), 0)).collect();
        let d1: Vec<(CardDefId, i32)> = [1, 2, 3, 4, 5, 0, 1, 1, 1, 2, 2, 1].iter().map(|&d| (CardDefId(d), 0)).collect();
        let p1: Vec<(CardDefId, i32)> = [0].iter().map(|&d| (CardDefId(d), 0)).collect();
        let effs = [
            crate::SettledEffect {
                kind: EffectKind::ReduceDamageTakenHost,
                subject_seat: Seat::P0,
                subject_slot: Some(0),
                expiry_turn: 5,
                expiry_phase: Phase::TurnStartDraw,
                param: 30,
                extra: 0,
                source_slot: Some(0),
            },
            crate::SettledEffect {
                kind: EffectKind::TurnDamageBoost,
                subject_seat: Seat::P0,
                subject_slot: None,
                expiry_turn: 4,
                expiry_phase: Phase::TurnStartDraw,
                param: 0,
                extra: 1,
                source_slot: None,
            },
        ];
        let snap = crate::SettledMainSnapshot {
            run_seed: 1,
            episode_id: 1,
            turn: 3,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: [0, 0],
            bench_limit: [5, 5],
            ability_group_used: [0, 0],
            effects: &effs,
            stadium: Some((CardDefId(4), 40, Seat::P0)),
            stadium_partner: Some((CardDefId(5), 50)),
            second_attack_only: true,
            board_slots: &slots,
            hand: [&[], &[]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&d0, &d1],
            prizes: [&p0, &p1],
        };
        let (rebuilt, _) = MatchState::from_settled_main_snapshot(&spec_c, &snap).unwrap();
        let history = crate::SettledMainHistory {
            played_supporter_traits: 0,
            ko_traits: [3, 8],
            ko_attack_traits: [1, 0],
            ko_by_attack: [true, false],
        };
        let mut observed = snap;
        observed.flags = [
            crate::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN | crate::state::STADIUM_ABILITY_USED,
            crate::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN,
        ];
        observed.ability_group_used = [1 << 31, 0];
        let (with_history, _) = MatchState::from_settled_main_snapshot_with_history(&spec_c, &observed, history).unwrap();
        for seat in [Seat::P0, Seat::P1] {
            let view = with_history.player_view(&spec_c, seat);
            assert_eq!(view.ko_history, history);
            assert_eq!(view.ability_group_used, [1 << 31, 0]);
            assert_ne!(view.infoset_hash(), rebuilt.player_view(&spec_c, seat).infoset_hash());
            assert_opp_noninterference(&with_history, &spec_c, seat);
        }
        with_history.verify_invariants().unwrap();
        assert_eq!(with_history.seat_flags(Seat::P0), observed.flags[0]);
        for invalid in [
            crate::SettledMainSnapshot { turn: 1, ..observed },
            crate::SettledMainSnapshot { flags: [0, 0], ..observed },
            crate::SettledMainSnapshot { flags: [crate::state::SEAT_FLAG_KO_BY_OPP_THIS_TURN, 0], ..observed },
            crate::SettledMainSnapshot { flags: [0, crate::state::SEAT_FLAG_KO_DURING_OPP_LAST_TURN], ..observed },
        ] {
            assert!(MatchState::from_settled_main_snapshot_with_history(&spec_c, &invalid, history).is_err());
        }
        let mut invalid_slots = slots;
        invalid_slots[0].ability_used_mask = 4;
        let invalid = crate::SettledMainSnapshot { board_slots: &invalid_slots, ..snap };
        assert!(MatchState::from_settled_main_snapshot(&spec_c, &invalid).is_err());
        assert_eq!(rebuilt.stadium_partner(&spec_c), Some(CardDefId(5)));
        assert_ne!(rebuilt.board[0].flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN, 0);
        assert!(rebuilt.player_view(&spec_c, Seat::P0).board[0].as_ref().unwrap().cant_evolve_this_turn);
        assert!(rebuilt.player_view(&spec_c, Seat::P0).second_attack_only);
        assert_eq!(rebuilt.active_effects_view()[0].kind, EffectKind::ReduceDamageTakenHost);
        assert_eq!(rebuilt.active_effects_view()[1].extra, 1, "TurnDamageBoost PC preserved");
        // Invalid TurnDamageBoost PC (0 is Noop, not AddTurnDamageBoost) or OOB program is rejected!
        let bad_pc = [crate::SettledEffect {
            kind: EffectKind::TurnDamageBoost,
            subject_seat: Seat::P0,
            subject_slot: None,
            expiry_turn: 4,
            expiry_phase: Phase::TurnStartDraw,
            param: 0,
            extra: 0,
            source_slot: None,
        }];
        let bad_snap = crate::SettledMainSnapshot { effects: &bad_pc, ..snap };
        assert!(MatchState::from_settled_main_snapshot(&spec_c, &bad_snap).is_err());
        // Verify infoset_hash distinguishes second_attack_only Main from ordinary Main!
        let snap_ordinary = crate::SettledMainSnapshot { second_attack_only: false, ..snap };
        let (rebuilt_ord, _) = MatchState::from_settled_main_snapshot(&spec_c, &snap_ordinary).unwrap();
        assert_ne!(
            rebuilt.player_view(&spec_c, Seat::P0).infoset_hash(),
            rebuilt_ord.player_view(&spec_c, Seat::P0).infoset_hash(),
            "infoset_hash must distinguish bonus-attack Main from ordinary Main"
        );
        // Verify equal-definition combined Stadium partner prefers publicly revealed copy regardless of hand order!
        let mut st_pub = ready_main_state(&spec_c, 3);
        let l_hand = take_from_deck(&mut st_pub, &spec_c, Seat::P0, 4);
        let r_priv = take_from_deck(&mut st_pub, &spec_c, Seat::P0, 5);
        // Put a second copy of def 5 (from P1's deck? No, build a deck with 2 copies of def 5!).
        let _ = (l_hand, r_priv);
        let deck_dup = [0, 1, 2, 3, 4, 5, 5, 1, 1, 1, 2, 2, 0, 1].map(CardDefId);
        let spec_dup = MatchSpec::with_programs(
            test_format(),
            spec_c.card_defs.clone(),
            vec![],
            &deck_dup,
            &deck_dup,
        )
        .unwrap();
        for rev_first in [false, true] {
            let mut st_d = ready_main_state(&spec_dup, 3);
            let lh = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 4);
            let r_a = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
            let r_b = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
            st_d.push_pile_back(hand_pile(Seat::P0), lh, Zone::Hand, reveal_bit_for(Seat::P0));
            if rev_first {
                st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, reveal_bit_for(Seat::P0));
            } else {
                st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, reveal_bit_for(Seat::P0));
                st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            }
            st_d.apply_action(&spec_dup, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
            assert!(
                st_d.player_view(&spec_dup, Seat::P1).opp_revealed_hand.is_empty(),
                "publicly revealed partner copy must always be consumed first (rev_first={rev_first})"
            );
            st_d.verify_invariants().unwrap();
        }
        // Two publicly revealed copies of the same partner CardDefId always consume the min CardId
        // regardless of hand order (zero printing/ext_id leak!).
        let mut chosen_partners = [NONE_U8; 2];
        for (idx, a_first) in [true, false].into_iter().enumerate() {
            let mut st_d = ready_main_state(&spec_dup, 3);
            let lh = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 4);
            let r_a = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
            let r_b = take_from_deck(&mut st_d, &spec_dup, Seat::P0, 5);
            st_d.push_pile_back(hand_pile(Seat::P0), lh, Zone::Hand, reveal_bit_for(Seat::P0));
            if a_first {
                st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            } else {
                st_d.push_pile_back(hand_pile(Seat::P0), r_b, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                st_d.push_pile_back(hand_pile(Seat::P0), r_a, Zone::Hand, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
            }
            st_d.apply_action(&spec_dup, Action::PlayTrainer { def_id: CardDefId(4) }).unwrap();
            chosen_partners[idx] = st_d.cards[st_d.header.stadium_card as usize].next;
            st_d.verify_invariants().unwrap();
        }
        assert_eq!(chosen_partners[0], chosen_partners[1], "equal-def public partner selection is order-independent");
        rebuilt.verify_invariants().unwrap();
    }

    #[test]
    fn m7a_second_attack_condition_shield_stadium_and_lock_suppression() {
        let mut spec = expansion_spec(vec![]);
        spec.card_defs[0].passive = PassiveEffect::AllowSecondAttackWhileConditionShieldStadium;
        spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 200;
        spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
        spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;
        let mut st = ready_main_state(&spec, 3);
        let b1 = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
        let stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
        st.play_stadium(&spec, Seat::P0, stad);
        // Move a Basic to P0 hand to verify hand plays are disallowed during the 2nd-attack window.
        move_def_deck_to_hand(&mut st, &spec, Seat::P0, CardDefId(1));

        // 1. Attack #1 KOs P1 Active -> P0 takes 1 Prize -> P1 promotes b1 -> P0 enters 2nd-attack window!
        let mut st_locked = st.snapshot();
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        // Drain prize/promote prompts.
        while st.phase() == Phase::AwaitPrompt {
            let act = st.legal_actions(&spec).as_slice()[0];
            st.apply_action(&spec, act).unwrap();
        }
        assert_eq!(st.phase(), Phase::Main);
        assert_eq!(st.active_seat(), Seat::P0);
        assert_eq!(
            st.legal_actions(&spec).as_slice(),
            &[Action::Attack { attack_idx: 0 }, Action::EndTurn],
            "second-attack window permits only Attack and EndTurn"
        );
        // Attack #2 KOs the newly promoted P1 Active -> P0 takes 2nd Prize and wins!
        let mut st_decline = st.snapshot();
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(st.phase(), Phase::Terminal);
        st.verify_invariants().unwrap();

        // Declining the 2nd attack via EndTurn advances cleanly to P1's turn.
        st_decline.apply_action(&spec, Action::EndTurn).unwrap();
        assert_eq!(st_decline.active_seat(), Seat::P1);
        assert_eq!(st_decline.phase(), Phase::Main);
        st_decline.verify_invariants().unwrap();

        // 2. If P1 promotes a creature locking all Abilities, 2nd-attack window is suppressed!
        spec.card_defs[1].passive = PassiveEffect::LockAbilitiesWhileActive {
            filter: BoardFilter::Any,
            opp_active_only: false,
        };
        let _ = b1;
        st_locked.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        while st_locked.phase() == Phase::AwaitPrompt {
            let act = st_locked.legal_actions(&spec).as_slice()[0];
            st_locked.apply_action(&spec, act).unwrap();
        }
        assert_eq!(st_locked.active_seat(), Seat::P1, "ability lock suppresses 2nd attack");
        st_locked.verify_invariants().unwrap();
    }

    #[test]
    fn v9_closes_all_v8_and_private_hand_top_deck_probes() {
        let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
            if bottom {
                Instr::BottomDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                }
            } else {
                Instr::TopDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                }
            }
        };
        let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
            let mut st = ready_main_state(spec, 23);
            for (id, public) in [b, a] {
                let c = take_from_deck(&mut st, spec, Seat::P0, id);
                let mask = if public {
                    REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
                } else {
                    0
                };
                if bottom {
                    st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
                } else {
                    st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
                }
            }
            st
        };
        let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
            let av = a.player_view(spec, v);
            let bv = b.player_view(spec, v);
            assert_eq!(av.infoset_hash(), bv.infoset_hash());
            assert_eq!(av, bv);
        };

        // 1. P1-1: forced private pick order never leaks mid-prompt, then settles both public.
        for bottom in [false, true] {
            let spec = expansion_spec(vec![pick_ins(bottom, 2, CardFilter::Any)]);
            let mut a = prep(&spec, bottom, (5, true), (6, true));
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
            assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
            for seed in 0..16 {
                let ca = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let cb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                eq_view(&ca, &cb, &spec, Seat::P1);
                eq_view(&ca, &cb, &spec, Seat::P0);
            }
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
            assert_eq!(
                a.player_view(&spec, Seat::P1).opp_revealed_hand,
                vec![CardDefId(5), CardDefId(6)]
            );
        }

        // 2. P1-2: private filtered top/bottom deck picks into hand are rejected at admission.
        for bottom in [false, true] {
            assert!(try_expansion_spec(vec![pick_ins(bottom, 2, CardFilter::AnyCreature)]).is_err());
        }

        // 3. P1-3: public discard of duplicate in partial bottom group preserves prize support.
        {
            let spec_shuf = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            }]);
            let mut a = ready_main_state(&spec_shuf, 23);
            for pub_flag in [true, false] {
                let c = take_from_deck(&mut a, &spec_shuf, Seat::P0, 2);
                a.push_pile_back(
                    hand_pile(Seat::P0),
                    c,
                    Zone::Hand,
                    REVEAL_P0 | if pub_flag { REVEAL_PUBLIC } else { 0 },
                );
            }
            run_main_program(&mut a, &spec_shuf);
            a.apply_chance(&spec_shuf, 0).unwrap();
            let spec_disc = expansion_spec(vec![Instr::DiscardTopDeck {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let d = deck_pile(Seat::P0);
            a.draw_cards(Seat::P0, usize::from(a.piles[d].len) - 2);
            let mut b = a.snapshot();
            let c = b.pop_pile_front(d).unwrap();
            let m = b.cards[c.0 as usize].reveal_mask;
            let f = b.cards[c.0 as usize].flags;
            b.push_pile_back(d, c, Zone::Deck, m);
            b.cards[c.0 as usize].flags = f;
            eq_view(&a, &b, &spec_disc, Seat::P1);
            run_main_program(&mut a, &spec_disc);
            run_main_program(&mut b, &spec_disc);
            eq_view(&a, &b, &spec_disc, Seat::P1);
            for seed in 0..64 {
                let x = a.clone_with_permuted_hidden(&spec_disc, Seat::P1, seed);
                let y = b.clone_with_permuted_hidden(&spec_disc, Seat::P1, seed);
                let px = x
                    .find_first_in_pile_by_def(&spec_disc, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                let py = y
                    .find_first_in_pile_by_def(&spec_disc, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                assert_eq!(px, py, "seed {seed}");
            }
        }

        // 4. P1-4: random hand discard of duplicate never leaks physical hand order.
        {
            let spec = expansion_spec(vec![Instr::DiscardRandomHand {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut a = ready_main_state(&spec, 23);
            for pubbit in [REVEAL_PUBLIC, 0] {
                let c = take_from_deck(&mut a, &spec, Seat::P0, 2);
                a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | pubbit);
            }
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            let h = hand_pile(Seat::P0);
            let c = b.pop_pile_front(h).unwrap();
            let m = b.cards[c.0 as usize].reveal_mask;
            b.push_pile_back(h, c, Zone::Hand, m);
            eq_view(&a, &b, &spec, Seat::P1);
            a.apply_chance(&spec, 0).unwrap();
            b.apply_chance(&spec, 0).unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
            assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
        }

        // 5. P2-1 & P2-2: optional private pick over public pair never discards outside {5,6}
        // and deduces the surviving hand card once the other is discarded.
        for bottom in [false, true] {
            let spec = expansion_spec(vec![pick_ins(bottom, 1, CardFilter::Any)]);
            let mut a = prep(&spec, bottom, (5, true), (6, true));
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
            for seed in 0..32 {
                let mut x = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let mut y = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                eq_view(&x, &y, &spec, Seat::P0);
                eq_view(&x, &y, &spec, Seat::P1);
                x.apply_action(&spec, Action::Done).unwrap();
                y.apply_action(&spec, Action::Done).unwrap();
                eq_view(&x, &y, &spec, Seat::P1);
                let disc = x.player_view(&spec, Seat::P1).opp_discard[0];
                assert!(
                    disc == CardDefId(5) || disc == CardDefId(6),
                    "impossible discard {disc:?}"
                );
            }
            a.apply_action(&spec, Action::Done).unwrap();
            let av = a.player_view(&spec, Seat::P1);
            assert_eq!(av.opp_discard, vec![CardDefId(6)]);
            assert_eq!(av.opp_revealed_hand, vec![CardDefId(5)]);
        }

        // 6. P2-2: deterministic draws & full public bottom group keep REVEAL_PUBLIC in hand.
        for ins in [Instr::Draw { seat: RelSeat::Actor, count: 1 }, Instr::TopDeckSplit { look: 1 }] {
            let spec = expansion_spec(vec![ins]);
            let mut st = prep(&spec, false, (5, true), (6, false));
            run_main_program(&mut st, &spec);
            assert_eq!(
                st.player_view(&spec, Seat::P1).opp_revealed_hand,
                vec![CardDefId(5)]
            );
        }
        {
            let spec = expansion_spec(vec![Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut draw = prep(&spec, false, (5, true), (6, false));
            draw.header.phase = Phase::TurnStartDraw as u8;
            draw.advance(&spec);
            assert_eq!(
                draw.player_view(&spec, Seat::P1).opp_revealed_hand,
                vec![CardDefId(5)]
            );
        }
        {
            let spec_shuf = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            }]);
            let mut grp = ready_main_state(&spec_shuf, 23);
            for def in [5, 6] {
                let c = take_from_deck(&mut grp, &spec_shuf, Seat::P0, def);
                grp.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
            }
            run_main_program(&mut grp, &spec_shuf);
            grp.apply_chance(&spec_shuf, 0).unwrap();
            let spec = expansion_spec(vec![pick_ins(true, 2, CardFilter::Any)]);
            run_main_program(&mut grp, &spec);
            grp.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            grp.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
                .unwrap();
            assert_eq!(
                grp.player_view(&spec, Seat::P1).opp_revealed_hand,
                vec![CardDefId(5), CardDefId(6)]
            );
        }

        // 7. P2-3: own_pending_bottom stays empty during AttachToChosenActorSlots.
        {
            let spec = expansion_spec(vec![Instr::TopDeckPick {
                look: 1,
                min: 1,
                max: 1,
                filter: CardFilter::BasicEnergy,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
                dest: PickDest::AttachToChosenActorSlots,
            }]);
            let mut st = prep(&spec, false, (2, false), (5, false));
            run_main_program(&mut st, &spec);
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .unwrap();
            assert!(st.player_view(&spec, Seat::P0).own_pending_bottom.is_empty());
        }

        // 8. Private hand-to-top-deck P1 & P2: moving 1 card privately from hand to top of
        // deck never leaks which card moved (len>1) and preserves opp_deck_known_top when forced (len==1).
        {
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: false,
                distinct_elements: false,
            }]);
            // P1: 2-card hand [5 (public), 2 (hidden)]
            let mut a = ready_main_state(&spec, 23);
            let c5 = take_from_deck(&mut a, &spec, Seat::P0, 5);
            let c2 = take_from_deck(&mut a, &spec, Seat::P0, 2);
            a.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
            a.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
            assert!(a.player_view(&spec, Seat::P1).opp_revealed_hand.is_empty());
            assert!(a.player_view(&spec, Seat::P1).opp_deck_known_top.is_empty());

            // P2: 1-card hand [5 (public)] -> forced onto known top of deck
            let mut sole = ready_main_state(&spec, 23);
            let c5s = take_from_deck(&mut sole, &spec, Seat::P0, 5);
            sole.push_pile_back(
                hand_pile(Seat::P0),
                c5s,
                Zone::Hand,
                REVEAL_P0 | REVEAL_PUBLIC,
            );
            run_main_program(&mut sole, &spec);
            sole.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            assert_eq!(
                sole.player_view(&spec, Seat::P1).opp_deck_known_top,
                vec![CardDefId(5)]
            );
        }
    }

    #[test]
    fn v10_closes_all_v9_p1_and_p2_probes() {
        let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
            let av = a.player_view(spec, v);
            let bv = b.player_view(spec, v);
            assert_eq!(av.infoset_hash(), bv.infoset_hash());
            assert_eq!(av, bv);
        };
        let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
            if bottom {
                Instr::BottomDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                }
            } else {
                Instr::TopDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                }
            }
        };
        let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
            let mut st = ready_main_state(spec, 23);
            for (id, public) in [b, a] {
                let c = take_from_deck(&mut st, spec, Seat::P0, id);
                let mask = if public {
                    REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
                } else {
                    0
                };
                if bottom {
                    st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
                } else {
                    st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
                }
            }
            st
        };

        // P1-1a & P1-1b: returned card loses opp visibility bit on private hand-to-top and random discard.
        {
            let ret = Instr::MoveHostEnergy {
                min: 0,
                max: u8::MAX,
                filter: CardFilter::BasicEnergy,
                to_hand: true,
                to_deck: false,
            };
            let spec = expansion_spec(vec![
                ret,
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: CardFilter::Any,
                    min: 1,
                    max: 1,
                    dest: PickDest::ActorTopDeckOrdered,
                    reveal_public: false,
                    distinct_elements: false,
                },
            ]);
            let mut a = ready_main_state(&spec, 23);
            attach_from_deck(&mut a, &spec, Seat::P0, 2, 0);
            let c5 = take_from_deck(&mut a, &spec, Seat::P0, 5);
            a.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);

            let spec_r = expansion_spec(vec![
                ret,
                Instr::DiscardRandomHand {
                    seat: RelSeat::Actor,
                    count: 1,
                },
            ]);
            let mut ra = ready_main_state(&spec_r, 23);
            attach_from_deck(&mut ra, &spec_r, Seat::P0, 2, 0);
            let c2 = take_from_deck(&mut ra, &spec_r, Seat::P0, 2);
            ra.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
            run_main_program(&mut ra, &spec_r);
            let mut rb = ra.snapshot();
            let h = hand_pile(Seat::P0);
            let c = rb.pop_pile_front(h).unwrap();
            let m = rb.cards[c.0 as usize].reveal_mask;
            rb.push_pile_back(h, c, Zone::Hand, m);
            eq_view(&ra, &rb, &spec_r, Seat::P1);
            ra.apply_chance(&spec_r, 0).unwrap();
            rb.apply_chance(&spec_r, 0).unwrap();
            eq_view(&ra, &rb, &spec_r, Seat::P1);
        }

        // P1-2: declining BottomDeckPick over public bottom group preserves unordered group.
        {
            let spec_sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            }]);
            let mut a = ready_main_state(&spec_sh, 23);
            for def in [5, 6] {
                let c = take_from_deck(&mut a, &spec_sh, Seat::P0, def);
                a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | REVEAL_PUBLIC);
            }
            run_main_program(&mut a, &spec_sh);
            a.apply_chance(&spec_sh, 0).unwrap();
            let spec = expansion_spec(vec![Instr::BottomDeckPick {
                look: 2,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
            }]);
            let mut b = a.snapshot();
            let d = deck_pile(Seat::P0);
            let tail = b.pop_pile_back(d).unwrap();
            let prev = b.pop_pile_back(d).unwrap();
            for c in [tail, prev] {
                let m = b.cards[c.0 as usize].reveal_mask;
                let f = b.cards[c.0 as usize].flags;
                b.push_pile_back(d, c, Zone::Deck, m);
                b.cards[c.0 as usize].flags = f;
            }
            eq_view(&a, &b, &spec, Seat::P1);
            run_main_program(&mut a, &spec);
            run_main_program(&mut b, &spec);
            a.apply_action(&spec, Action::Done).unwrap();
            b.apply_action(&spec, Action::Done).unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // P1-3: concealed starred duplicate public discard (hand and deck) preserves prize support.
        {
            let spec = expansion_spec(vec![Instr::DiscardRandomHand {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut a = ready_main_state(&spec, 23);
            for extra in [crate::state::REVEAL_KNOWN_NOT_PRIZE, 0] {
                let c = take_from_deck(&mut a, &spec, Seat::P0, 2);
                a.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | extra);
            }
            let mut b = a.snapshot();
            let h = hand_pile(Seat::P0);
            let c = b.pop_pile_front(h).unwrap();
            let m = b.cards[c.0 as usize].reveal_mask;
            b.push_pile_back(h, c, Zone::Hand, m);
            run_main_program(&mut a, &spec);
            run_main_program(&mut b, &spec);
            a.apply_chance(&spec, 0).unwrap();
            b.apply_chance(&spec, 0).unwrap();
            for seed in 0..64 {
                let x = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let y = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                assert_eq!(
                    x.find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                    y.find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                    "hand seed {seed}"
                );
            }

            let spec_d = expansion_spec(vec![Instr::DiscardTopDeck {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut da = ready_main_state(&spec_d, 23);
            let d = deck_pile(Seat::P0);
            let k = take_from_deck(&mut da, &spec_d, Seat::P0, 2);
            let u = take_from_deck(&mut da, &spec_d, Seat::P0, 2);
            let mut db = da.snapshot();
            for (s, ord) in [(&mut da, [k, u]), (&mut db, [u, k])] {
                for c in ord {
                    s.push_pile_front(
                        d,
                        c,
                        Zone::Deck,
                        if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                    );
                }
            }
            run_main_program(&mut da, &spec_d);
            run_main_program(&mut db, &spec_d);
            for seed in 0..64 {
                let x = da.clone_with_permuted_hidden(&spec_d, Seat::P1, seed);
                let y = db.clone_with_permuted_hidden(&spec_d, Seat::P1, seed);
                assert_eq!(
                    x.find_first_in_pile_by_def(&spec_d, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                    y.find_first_in_pile_by_def(&spec_d, prize_pile(Seat::P0), CardDefId(2)).is_some(),
                    "deck seed {seed}"
                );
            }
        }

        // P1-4: resampling never promotes an unrelated private bottom-group card to public.
        {
            let sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck {
                seat: RelSeat::Actor,
            }]);
            let spec = expansion_spec(vec![pick_ins(false, 2, CardFilter::Any)]);
            let build = |id| {
                let mut s = ready_main_state(&sh, 23);
                for def in [id, 1] {
                    let c = take_from_deck(&mut s, &sh, Seat::P0, def);
                    s.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0);
                }
                run_main_program(&mut s, &sh);
                s.apply_chance(&sh, 0).unwrap();
                for (def, m) in [(2, 0), (6, REVEAL_PUBLIC | REVEAL_P0)] {
                    let c = take_from_deck(&mut s, &spec, Seat::P0, def);
                    s.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, m);
                }
                run_main_program(&mut s, &spec);
                s
            };
            let a = build(5);
            let b = build(0);
            eq_view(&a, &b, &spec, Seat::P1);
            for seed in 0..64 {
                let mut sa = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let mut sb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                for s in [&mut sa, &mut sb] {
                    let defs = s.player_view(&spec, Seat::P0).own_revealed;
                    for d in defs {
                        s.apply_action(&spec, Action::ChooseCardDef { def_id: d }).unwrap();
                    }
                }
                eq_view(&sa, &sb, &spec, Seat::P1);
            }
        }

        // P1-5: public deck search conceals known deck top before shuffle.
        {
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 1,
                dest: PickDest::ActorHand,
                reveal_public: true,
                distinct_elements: false,
            }]);
            let mut a = ready_main_state(&spec, 23);
            let d = deck_pile(Seat::P0);
            let known = take_from_deck(&mut a, &spec, Seat::P0, 6);
            let hidden = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let tool = take_from_deck(&mut a, &spec, Seat::P0, 5);
            let mut b = a.snapshot();
            for (s, seq) in [(&mut a, [hidden, known, tool]), (&mut b, [tool, known, hidden])] {
                for c in seq.into_iter().rev() {
                    s.push_pile_front(
                        d,
                        c,
                        Zone::Deck,
                        if c == known { REVEAL_PUBLIC | REVEAL_P0 } else { 0 },
                    );
                }
            }
            run_main_program(&mut a, &spec);
            run_main_program(&mut b, &spec);
            a.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .unwrap();
            b.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) })
                .unwrap();
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // P1-6: optional hand effects enter AwaitPrompt uniformly without revealing matches.
        for ins in [
            Instr::AttachToDistinctTargets {
                src: PickZone::Hand,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 0,
                max_targets: 1,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            },
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::BasicEnergy,
                min: 0,
                max: 1,
                dest: PickDest::ActorDiscard,
                reveal_public: true,
                distinct_elements: false,
            },
        ] {
            let spec = expansion_spec(vec![ins]);
            let mut a = ready_main_state(&spec, 23);
            let mut b = a.snapshot();
            let c2 = take_from_deck(&mut a, &spec, Seat::P0, 2);
            a.push_pile_back(hand_pile(Seat::P0), c2, Zone::Hand, REVEAL_P0);
            let c5 = take_from_deck(&mut b, &spec, Seat::P0, 5);
            b.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
            run_main_program(&mut a, &spec);
            run_main_program(&mut b, &spec);
            eq_view(&a, &b, &spec, Seat::P1);
            assert_eq!(a.phase(), Phase::AwaitPrompt);
        }

        // P2-1: private filtered top/bottom deck picks into hand are rejected at admission.
        for bottom in [false, true] {
            assert!(try_expansion_spec(vec![pick_ins(bottom, 1, CardFilter::AnyCreature)]).is_err());
        }

        // P2-2 & P2-3: partial-public look pins public card pre-pick and deduces survivor post-discard.
        for bottom in [false, true] {
            let spec = expansion_spec(vec![pick_ins(bottom, 1, CardFilter::Any)]);
            let mut s = prep(&spec, bottom, (6, true), (5, false));
            run_main_program(&mut s, &spec);
            for seed in 0..32 {
                let w = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                assert!(w.player_view(&spec, Seat::P0).own_revealed.contains(&CardDefId(6)));
            }
            s.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(6) })
                .unwrap();
            s.apply_action(&spec, Action::Done).unwrap();
            let v = s.player_view(&spec, Seat::P1);
            assert_eq!(v.opp_discard, vec![CardDefId(5)]);
            assert_eq!(v.opp_revealed_hand, vec![CardDefId(6)]);
        }

        // P2-4: owner remembers deterministic private placement onto ActorDeck.
        {
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Hand,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorDeck,
                reveal_public: false,
                distinct_elements: false,
            }]);
            let mut s = ready_main_state(&spec, 23);
            let c5 = take_from_deck(&mut s, &spec, Seat::P0, 5);
            s.push_pile_back(hand_pile(Seat::P0), c5, Zone::Hand, REVEAL_P0);
            run_main_program(&mut s, &spec);
            s.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) })
                .unwrap();
            let d = deck_pile(Seat::P0);
            for seed in 0..32 {
                let w = s.clone_with_permuted_hidden(&spec, Seat::P0, seed);
                assert_eq!(spec.def_id_of(CardId(w.piles[d].tail)), CardDefId(5));
            }
        }
    }

    #[test]
    fn v11_closes_all_v10_probes() {
        let eq_view = |a: &MatchState, b: &MatchState, spec: &MatchSpec, v: Seat| {
            let av = a.player_view(spec, v);
            let bv = b.player_view(spec, v);
            assert_eq!(av.infoset_hash(), bv.infoset_hash());
            assert_eq!(av.legal_actions, bv.legal_actions);
            assert_eq!(av, bv);
        };
        let push_hand = |s: &mut MatchState, spec: &MatchSpec, def: u16, extra: u8| {
            let c = take_from_deck(s, spec, Seat::P0, def);
            s.push_pile_back(hand_pile(Seat::P0), c, Zone::Hand, REVEAL_P0 | extra);
        };
        let push_tail = |s: &mut MatchState, spec: &MatchSpec, defs: &[u16]| {
            for &id in defs {
                let c = take_from_deck(s, spec, Seat::P0, id);
                let m = s.cards[c.0 as usize].reveal_mask;
                s.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, m);
            }
        };
        let choose = |s: &mut MatchState, spec: &MatchSpec, id: u16| {
            s.apply_action(spec, Action::ChooseCardDef { def_id: CardDefId(id) })
                .unwrap();
            s.verify_invariants().unwrap();
        };
        let pick_ins = |bottom: bool, min: u8, filter: CardFilter| {
            if bottom {
                Instr::BottomDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                }
            } else {
                Instr::TopDeckPick {
                    look: 2,
                    min,
                    max: 2,
                    filter,
                    rest_dest: TopDeckRest::Discard,
                    reveal_public: false,
                    dest: PickDest::ActorHand,
                }
            }
        };
        let prep = |spec: &MatchSpec, bottom: bool, a: (u16, bool), b: (u16, bool)| {
            let mut st = ready_main_state(spec, 23);
            for (id, public) in [b, a] {
                let c = take_from_deck(&mut st, spec, Seat::P0, id);
                let mask = if public { REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1 } else { 0 };
                if bottom {
                    st.push_pile_back(deck_pile(Seat::P0), c, Zone::Deck, mask);
                } else {
                    st.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, mask);
                }
            }
            st.verify_invariants().unwrap();
            st
        };
        let bottom_pair = |a_def: u16, b_def: u16, both_public: bool| {
            let spec = expansion_spec(vec![Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor }]);
            let mut st = ready_main_state(&spec, 23);
            for (d, public) in [(a_def, true), (b_def, both_public)] {
                push_hand(&mut st, &spec, d, if public { REVEAL_PUBLIC } else { 0 });
            }
            run_main_program(&mut st, &spec);
            st.apply_chance(&spec, 0).unwrap();
            st.verify_invariants().unwrap();
            (spec, st)
        };
        let legacy_spec = |effect: SimpleEffect| {
            let mut spec = expansion_spec(vec![]);
            let mut item = trainer_card(3, 14, TrainerKind::Item, None);
            item.trainer_effect = Some(effect);
            spec.card_defs[3] = item;
            spec
        };

        // 1. witness10_mixed_decline: declining BottomDeckPick over mixed hidden + bottom-group cards
        //    must not promote the hidden card into the public bottom group.
        {
            let spec = expansion_spec(vec![
                Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor },
                Instr::BottomDeckPick {
                    look: 3,
                    min: 0,
                    max: 1,
                    filter: CardFilter::Any,
                    rest_dest: TopDeckRest::Bottom,
                    reveal_public: false,
                },
            ]);
            let build = |id: u16| {
                let mut s = ready_main_state(&spec, 23);
                push_tail(&mut s, &spec, &[id]);
                for d in [5, 6] {
                    push_hand(&mut s, &spec, d, REVEAL_PUBLIC);
                }
                s
            };
            let mut a = build(2);
            let mut b = build(0);
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                run_main_program(s, &spec);
                s.apply_chance(&spec, 0).unwrap();
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                s.apply_action(&spec, Action::Done).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups,
                b.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups
            );
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // 2. witness10_public_pick_group: public BottomDeckPick over unordered bottom group
        //    restores remaining group members as unordered, not ordered tail.
        {
            let sh = expansion_spec(vec![Instr::ShuffleHandToBottomDeck { seat: RelSeat::Actor }]);
            let spec = expansion_spec(vec![Instr::BottomDeckPick {
                look: 3,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: true,
            }]);
            let mut a = ready_main_state(&sh, 23);
            for d in [2, 5, 6] {
                push_hand(&mut a, &sh, d, REVEAL_PUBLIC);
            }
            run_main_program(&mut a, &sh);
            a.apply_chance(&sh, 0).unwrap();
            let mut b = a.snapshot();
            push_tail(&mut a, &spec, &[5, 6]);
            push_tail(&mut b, &spec, &[6, 5]);
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                run_main_program(s, &spec);
                choose(s, &spec, 2);
            }
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // 3. witness10_search_duplicate: public PickFromZone(Deck) consumes cross-pile starred duplicate.
        {
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::BasicEnergy,
                min: 1,
                max: 1,
                dest: PickDest::ActorHand,
                reveal_public: true,
                distinct_elements: false,
            }]);
            let mut a = ready_main_state(&spec, 23);
            let d = deck_pile(Seat::P0);
            let k = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let u = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let mut b = a.snapshot();
            for (s, ord) in [(&mut a, [k, u]), (&mut b, [u, k])] {
                for c in ord {
                    s.push_pile_front(
                        d,
                        c,
                        Zone::Deck,
                        if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                    );
                }
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                run_main_program(s, &spec);
                choose(s, &spec, 2);
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for seed in 0..128 {
                let ha = a
                    .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                    .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                let hb = b
                    .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                    .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                assert_eq!(ha, hb, "search duplicate seed {seed}");
            }
        }

        // 4 & 5. witness10_optional_second_pick & witness10_optional_second_attach.
        for attach in [false, true] {
            let op = if attach {
                Instr::AttachToDistinctTargets {
                    src: PickZone::Hand,
                    card_filter: CardFilter::BasicEnergy,
                    board_filter: BoardFilter::Any,
                    min_targets: 1,
                    max_targets: 2,
                    counters_on_attached: 0,
                    poison_if_active: false,
                    heal_amount: 0,
                }
            } else {
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: CardFilter::BasicEnergy,
                    min: 1,
                    max: 2,
                    dest: PickDest::ActorDiscard,
                    reveal_public: true,
                    distinct_elements: false,
                }
            };
            let spec = expansion_spec(vec![op]);
            let build = |id: u16| {
                let mut s = ready_main_state(&spec, 23);
                move_def_deck_to_bench(&mut s, &spec, Seat::P0, CardDefId(1));
                push_hand(&mut s, &spec, 2, REVEAL_PUBLIC);
                push_hand(&mut s, &spec, id, 0);
                s
            };
            let mut a = build(2);
            let mut b = build(5);
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                run_main_program(s, &spec);
                if attach {
                    s.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
                }
                choose(s, &spec, 2);
            }
            assert_eq!(a.phase(), b.phase());
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // 6. witness10_partial_filtered_hand: private filtered top-deck picks into hand are rejected at admission.
        assert!(try_expansion_spec(vec![pick_ins(false, 1, CardFilter::AnyCreature)]).is_err());

        // 7. witness10_legacy_search: legacy SearchDeckToHand conceals known deck top before shuffle.
        {
            let spec = legacy_spec(SimpleEffect::SearchDeckToHand {
                filter: CardFilter::BasicEnergy,
                min_count: 1,
                max_count: 1,
                reveal_public: true,
            });
            let mut a = ready_main_state(&spec, 23);
            push_hand(&mut a, &spec, 3, 0);
            let d = deck_pile(Seat::P0);
            let k = take_from_deck(&mut a, &spec, Seat::P0, 6);
            let h = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let t = take_from_deck(&mut a, &spec, Seat::P0, 5);
            let mut b = a.snapshot();
            for (s, order) in [(&mut a, [h, k, t]), (&mut b, [t, k, h])] {
                for c in order.into_iter().rev() {
                    s.push_pile_front(
                        d,
                        c,
                        Zone::Deck,
                        if c == k { REVEAL_PUBLIC | REVEAL_P0 } else { 0 },
                    );
                }
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                s.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
                    .unwrap();
                choose(s, &spec, 2);
            }
            assert_eq!(a.phase(), Phase::AwaitChance);
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // 8. witness10_legacy_draw: legacy TopDeckSplit { look: 1 } preserves public top-deck knowledge.
        {
            let spec = legacy_spec(SimpleEffect::TopDeckSplit { look: 1 });
            let mut s = prep(&spec, false, (6, true), (5, false));
            push_hand(&mut s, &spec, 3, 0);
            assert_eq!(s.player_view(&spec, Seat::P1).opp_deck_known_top, [CardDefId(6)]);
            s.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(3) })
                .unwrap();
            assert_eq!(s.player_view(&spec, Seat::P0).own_hand, [CardDefId(6)]);
            assert_eq!(s.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(6)]);
        }

        // 9. witness10_held_element: hidden distinct-element attachment never leaks held element via resample.
        {
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::AnyEnergy,
                min: 1,
                max: 2,
                dest: PickDest::AttachToChosenActorSlots,
                reveal_public: false,
                distinct_elements: true,
            }]);
            let mut a = ready_main_state(&spec, 23);
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            choose(&mut a, &spec, 2);
            choose(&mut b, &spec, 4);
            eq_view(&a, &b, &spec, Seat::P1);
            for seed in 0..32 {
                let mut wa = a.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let mut wb = b.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                for w in [&mut wa, &mut wb] {
                    w.apply_action(&spec, Action::ChooseSlot { slot: 0 }).unwrap();
                    w.verify_invariants().unwrap();
                }
                assert_eq!(
                    wa.player_view(&spec, Seat::P1).board[0].as_ref().unwrap().attached_energy,
                    wb.player_view(&spec, Seat::P1).board[0].as_ref().unwrap().attached_energy,
                    "held element seed {seed}"
                );
            }
        }

        // 10. witness10_cross_zone_public_pop: drawing + discarding unstarred copy consumes starred copy in deck.
        {
            let spec = expansion_spec(vec![
                Instr::Draw { seat: RelSeat::Actor, count: 1 },
                Instr::DiscardRandomHand { seat: RelSeat::Actor, count: 1 },
            ]);
            let mut a = ready_main_state(&spec, 23);
            let k = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let u = take_from_deck(&mut a, &spec, Seat::P0, 2);
            let mut b = a.snapshot();
            for (s, ord) in [(&mut a, [k, u]), (&mut b, [u, k])] {
                for c in ord {
                    s.push_pile_front(
                        deck_pile(Seat::P0),
                        c,
                        Zone::Deck,
                        if c == k { crate::state::REVEAL_KNOWN_NOT_PRIZE } else { 0 },
                    );
                }
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for s in [&mut a, &mut b] {
                run_main_program(s, &spec);
                s.apply_chance(&spec, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            eq_view(&a, &b, &spec, Seat::P1);
            for seed in 0..128 {
                let ha = a
                    .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                    .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                let hb = b
                    .clone_with_permuted_hidden(&spec, Seat::P1, seed)
                    .find_first_in_pile_by_def(&spec, prize_pile(Seat::P0), CardDefId(2))
                    .is_some();
                assert_eq!(ha, hb, "cross-zone pop seed {seed}");
            }
        }

        // 11. witness10_partial_support_after_pick: pinned public card stays inside the split slots after a pick.
        {
            let spec = expansion_spec(vec![pick_ins(false, 1, CardFilter::Any)]);
            let mut s = prep(&spec, false, (6, true), (5, false));
            run_main_program(&mut s, &spec);
            choose(&mut s, &spec, 5);
            for seed in 0..32 {
                let sample = s.clone_with_permuted_hidden(&spec, Seat::P1, seed);
                let v = sample.player_view(&spec, Seat::P0);
                assert!(
                    v.own_hand.contains(&CardDefId(6)) || v.own_revealed.contains(&CardDefId(6)),
                    "partial support seed {seed}"
                );
            }
        }

        // 12. witness10_private_deck_to_bottom_group: private Deck -> ActorDeck clears stale bottom-group flags.
        {
            let (_, mut a) = bottom_pair(5, 6, true);
            let spec = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorDeck,
                reveal_public: false,
                distinct_elements: false,
            }]);
            run_main_program(&mut a, &spec);
            let mut b = a.snapshot();
            eq_view(&a, &b, &spec, Seat::P1);
            choose(&mut a, &spec, 5);
            choose(&mut b, &spec, 2);
            eq_view(&a, &b, &spec, Seat::P1);
        }

        // 13. witness10_settled_duplicate_deduction: discarding 1 of 2 publicly known duplicates deduces 1 in hand.
        {
            let spec = expansion_spec(vec![Instr::TopDeckPick {
                look: 3,
                min: 0,
                max: 2,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }]);
            let mut s = ready_main_state(&spec, 23);
            let removed = [5, 2, 2].map(|id| take_from_deck(&mut s, &spec, Seat::P0, id));
            for (c, pubbit) in removed.into_iter().zip([0, REVEAL_PUBLIC, REVEAL_PUBLIC]) {
                s.push_pile_front(deck_pile(Seat::P0), c, Zone::Deck, pubbit);
            }
            assert_eq!(
                s.player_view(&spec, Seat::P1).opp_deck_known_top,
                [CardDefId(2), CardDefId(2)]
            );
            run_main_program(&mut s, &spec);
            choose(&mut s, &spec, 5);
            choose(&mut s, &spec, 2);
            let v = s.player_view(&spec, Seat::P1);
            assert_eq!(v.opp_discard, [CardDefId(2)]);
            assert_eq!(v.opp_revealed_hand, [CardDefId(2)]);
        }

        // 14. witness10_member_full_take: full-take BottomDeckPick over partial-public bottom group preserves public member.
        {
            let (_, mut s) = bottom_pair(5, 6, false);
            let spec = expansion_spec(vec![pick_ins(true, 2, CardFilter::Any)]);
            assert_eq!(
                s.player_view(&spec, Seat::P1).opp_deck_known_bottom_groups[0].2,
                [CardDefId(5)]
            );
            run_main_program(&mut s, &spec);
            choose(&mut s, &spec, 5);
            choose(&mut s, &spec, 6);
            assert_eq!(s.player_view(&spec, Seat::P1).opp_revealed_hand, [CardDefId(5)]);
        }
    }

    #[test]
    fn wave5_ruling_fixes_and_unit_energy_discard() {
        // 1. DiscardHostEnergyByUnits with element filter & HostEnergyUnitsAtLeast
        //    and with to_deck: true.
        {
            let mut spec = expansion_spec(vec![
                Instr::JumpIf {
                    cond: Condition::HostEnergyUnitsAtLeast { element: Some(Element::Metal), min: 3 },
                    target_pc: 2,
                },
                Instr::Halt,
                Instr::DiscardHostEnergyByUnits { min_units: 3, element: Some(Element::Metal), to_deck: false },
                Instr::DiscardHostEnergyByUnits { min_units: 3, element: None, to_deck: true },
                Instr::Halt,
            ]);
            // def 4: 2-unit wildcard energy (2 Metal units); def 2: Basic Metal (1 Metal unit);
            // def 5: 1-unit Water energy (ignored by Metal filter).
            spec.card_defs[4].energy_provision = crate::spec::EnergyProvision::AnyElement(2);
            spec.card_defs[2].energy_provides = Element::Metal;
            spec.card_defs[5].supertype = Supertype::Energy;
            spec.card_defs[5].energy_provides = Element::Water;
            spec.card_defs[5].energy_amount = 1;
            spec.card_defs[5].energy_provision = crate::spec::EnergyProvision::Standard;
            let mut st = ready_main_state(&spec, 3);
            attach_from_deck(&mut st, &spec, Seat::P0, 4, 0); // 2 Metal units
            attach_from_deck(&mut st, &spec, Seat::P0, 2, 0); // 1 Metal unit -> 3 Metal units total
            attach_from_deck(&mut st, &spec, Seat::P0, 5, 0); // 1 Water unit
            let deck_before = st.piles[deck_pile(Seat::P0)].len;
            run_main_program(&mut st, &spec);
            // Only def 4 and def 2 (Metal-providing) are legal; def 5 (Water) is excluded!
            assert!(!st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(5) }));
            assert!(st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(4) }));
            assert!(st.legal_actions(&spec).contains(&Action::ChooseCardDef { def_id: CardDefId(2) }));
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(4) }).unwrap(); // 2 units -> 1 remaining
            assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(2) }]);
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap(); // 3 units -> 0 remaining, no more Metal
            // Now inside DiscardHostEnergyByUnits { min_units: 3, element: None, to_deck: true } with 1 Water unit left (def 5).
            assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseCardDef { def_id: CardDefId(5) }]);
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(5) }).unwrap();
            assert_eq!(st.phase(), Phase::AwaitChance);
            st.apply_chance(&spec, 0).unwrap();
            assert_eq!(st.phase(), Phase::Main);
            assert_eq!(st.piles[deck_pile(Seat::P0)].len, deck_before + 1);
            assert_eq!(st.attached_energy_units(&spec, 0), 0);
            st.verify_invariants().unwrap();
        }

        // 2. MoveOppEnergyBetweenOppSlots & MoveOppActiveEnergyToBench: attack-effect-protected recipient
        //    is selectable during an attack, and the moved energy detaches to owner's discard pile.
        for instr in [Instr::MoveOppEnergyBetweenOppSlots, Instr::MoveOppActiveEnergyToBench] {
            let mut spec = expansion_spec(vec![instr]);
            spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
            spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
            let mut st = ready_main_state(&spec, 3);
            let opp_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            attach_from_deck(&mut st, &spec, Seat::P1, 4, opp_bench);
            attach_from_deck(&mut st, &spec, Seat::P1, 2, 9);
            let disc_before = st.piles[discard_pile(Seat::P1)].len;
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            if instr == Instr::MoveOppEnergyBetweenOppSlots {
                st.apply_action(&spec, Action::ChooseSlot { slot: 9 }).unwrap();
            }
            st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(2) }).unwrap();
            assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: opp_bench as u8 }]);
            st.apply_action(&spec, Action::ChooseSlot { slot: opp_bench as u8 }).unwrap();
            assert_eq!(st.active_seat(), Seat::P1);
            assert_eq!(st.attached_energy_units(&spec, 9), 0);
            assert_eq!(st.attached_energy_units(&spec, opp_bench), 1);
            assert_eq!(st.piles[discard_pile(Seat::P1)].len, disc_before + 1);
            st.verify_invariants().unwrap();
        }

        // 3. Copied attack skips HostLockKind::CantUseAttackSlot on the copier.
        {
            let mut spec = expansion_spec(vec![
                Instr::DealActiveDamage { base: 30 },
                Instr::ApplyHostLock { kind: HostLockKind::CantUseAttackSlot, turns_ahead: 3 },
            ]);
            let copy_pid = ProgramId(spec.programs.len() as u16);
            spec.programs.push(CompiledProgram::from_instrs(
                vec![],
                vec![Instr::CopyOppAttack { filter: BoardFilter::Any }, Instr::Halt],
            ));
            spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(copy_pid);
            spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
            let mut st = ready_main_state(&spec, 3);
            let p1_b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            st.swap_active_with_bench(Seat::P1, p1_b);
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            if st.phase() == Phase::AwaitPrompt {
                st.apply_action(&spec, Action::ChooseCount { count: 0 }).unwrap();
            }
            assert_eq!(st.board[9].damage, 30, "copied attack executed its damage");
            assert_eq!(st.active_seat(), Seat::P1);
            // Direct use by P1 locks P1's own attack 0 on P1's next turn, while P0's copied use did NOT lock P0!
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.active_seat(), Seat::P0);
            assert!(st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }));
            st.apply_action(&spec, Action::EndTurn).unwrap();
            assert_eq!(st.active_seat(), Seat::P1);
            assert!(!st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 0 }), "direct use locks slot");
            st.verify_invariants().unwrap();
        }

        // 4. SelfAttackDamage applies OutgoingDamagePenalty on host.
        {
            let mut spec = expansion_spec(vec![
                Instr::ApplyHostLock { kind: HostLockKind::OppOutgoingDamagePenalty(30), turns_ahead: 2 },
                Instr::Halt,
            ]);
            let self_dmg_pid = ProgramId(spec.programs.len() as u16);
            spec.programs.push(CompiledProgram::from_instrs(
                vec![],
                vec![Instr::SelfAttackDamage { damage: 20 }, Instr::Halt],
            ));
            spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
            spec.card_defs[1].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[1].attacks[0].as_mut().unwrap().program = Some(self_dmg_pid);
            let mut st = ready_main_state(&spec, 3);
            let p1_b = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            st.swap_active_with_bench(Seat::P1, p1_b);
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.active_seat(), Seat::P1);
            let dmg_before = st.board[9].damage;
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.board[9].damage, dmg_before);
            st.verify_invariants().unwrap();
        }

        // 5. SwitchActiveFiltered with opponent chooser (forced switch-out during an attack) allows effect-protected bench replacement.
        {
            let mut spec = expansion_spec(vec![Instr::SwitchActiveFiltered {
                seat: RelSeat::Opponent,
                chooser: RelSeat::Opponent,
                filter: BoardFilter::Any,
            }]);
            spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[0].attacks[0].as_mut().unwrap().program = Some(ProgramId(0));
            spec.card_defs[4].passive = PassiveEffect::PreventOppAttackEffects;
            let mut st = ready_main_state(&spec, 3);
            let opp_bench = move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));
            attach_from_deck(&mut st, &spec, Seat::P1, 4, opp_bench);
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(st.chooser(), Seat::P1);
            assert_eq!(st.legal_actions(&spec).as_slice(), &[Action::ChooseSlot { slot: opp_bench as u8 }]);
            st.apply_action(&spec, Action::ChooseSlot { slot: opp_bench as u8 }).unwrap();
            assert_eq!(st.active_seat(), Seat::P1);
            st.verify_invariants().unwrap();
        }

        // 6. LockChosenOppAttackSlot & second-attack stadium passive ignore inherited pre-evolution attacks (attack_idx >= 2).
        {
            let mut spec = expansion_spec(vec![Instr::LockChosenOppAttackSlot]);
            // def 6 (Stage 1 evolving from def 0) has second-attack passive + 1 printed attack; def 1 is a bench CanUsePreEvolutionAttacks creature.
            spec.card_defs[6].stage = Some(Stage::Stage1);
            spec.card_defs[6].evolves_from_species = Some(spec.card_defs[0].species_id);
            spec.card_defs[6].passive = PassiveEffect::AllowSecondAttackWhileConditionShieldStadium;
            spec.card_defs[6].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[6].attacks[0].as_mut().unwrap().base_damage = 10;
            spec.card_defs[6].attacks[1] = None;
            spec.card_defs[0].attacks[0].as_mut().unwrap().cost = EnergyCost::colorless(0);
            spec.card_defs[0].attacks[0].as_mut().unwrap().base_damage = 10;
            spec.card_defs[1].passive = PassiveEffect::CanUsePreEvolutionAttacks;
            spec.card_defs[3].passive = PassiveEffect::ClearAndPreventConditionsWithEnergyStadium;

            let mut st = ready_main_state(&spec, 3);
            let stad = take_from_deck(&mut st, &spec, Seat::P0, 3);
            st.play_stadium(&spec, Seat::P0, stad);
            // Evolve P0 Active (def 0 -> def 6) and bench def 1.
            let evo0 = take_from_deck(&mut st, &spec, Seat::P0, 6);
            st.evolve_slot(&spec, 0, evo0);
            move_def_deck_to_bench(&mut st, &spec, Seat::P0, CardDefId(1));
            // Also evolve P1 Active (def 0 -> def 6) and bench def 1 so LockChosenOppAttackSlot sees pre-evo attack.
            let evo1 = take_from_deck(&mut st, &spec, Seat::P1, 6);
            st.evolve_slot(&spec, 9, evo1);
            move_def_deck_to_bench(&mut st, &spec, Seat::P1, CardDefId(1));

            // LockChosenOppAttackSlot must offer ONLY printed attack 0 (NOT inherited pre-evo attack 2).
            let mut lock_st = st.snapshot();
            run_main_program(&mut lock_st, &spec);
            assert_eq!(lock_st.legal_actions(&spec).as_slice(), &[Action::ChooseCount { count: 0 }]);

            // Using printed attack 0 triggers 2nd-attack window offering ONLY printed attack 0 (not 2).
            let mut printed_st = st.snapshot();
            assert!(printed_st.legal_actions(&spec).contains(&Action::Attack { attack_idx: 2 }));
            printed_st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            assert_eq!(printed_st.active_seat(), Seat::P0);
            assert_eq!(
                printed_st.legal_actions(&spec).as_slice(),
                &[Action::Attack { attack_idx: 0 }, Action::EndTurn],
                "2nd attack window must exclude pre-evo attacks"
            );

            // Using inherited pre-evo attack 2 must NOT trigger 2nd-attack window!
            let mut pre_evo_st = st.snapshot();
            pre_evo_st.apply_action(&spec, Action::Attack { attack_idx: 2 }).unwrap();
            assert_eq!(pre_evo_st.active_seat(), Seat::P1, "pre-evo attack must not trigger 2nd attack");
            pre_evo_st.verify_invariants().unwrap();
        }
    }

    mod audit11 {
        use super::*;
        const A: Seat = Seat::P0;
        const V: Seat = Seat::P1;
        fn choose(s: &mut MatchState, spec: &MatchSpec, d: u16) {
            s.apply_action(
                spec,
                Action::ChooseCardDef {
                    def_id: CardDefId(d),
                },
            )
            .unwrap();
        }
        // The same public unordered group straddles prize 1 and deck 0 in both worlds.
        fn cross(spec: &MatchSpec, swap: bool, partial: bool) -> MatchState {
            let mut s = ready_main_state(spec, 3);
            let cards = [3, 2, 5].map(|d| take_from_deck(&mut s, spec, A, d));
            let order = if swap { [0, 2, 1] } else { [0, 1, 2] };
            for i in order.into_iter().rev() {
                s.push_pile_front(
                    deck_pile(A),
                    cards[i],
                    Zone::Deck,
                    if i == 0 { REVEAL_PUBLIC } else { 0 },
                );
                if i != 0 {
                    s.cards[cards[i].0 as usize].flags = 1 | if !partial {
                        crate::state::BOTTOM_GROUP_PUBLIC
                    } else if i == 1 {
                        crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                    } else {
                        0
                    };
                }
            }
            s.replace_prizes_from_deck(A);
            s.verify_invariants().unwrap();
            s
        }
        #[test]
        fn draw() {
            let sp = expansion_spec(vec![Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let [mut a, mut b] = [false, true].map(|x| cross(&sp, x, false));
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&sp, V).opp_revealed_hand,
                b.player_view(&sp, V).opp_revealed_hand
            );
        }
        #[test]
        fn pick() {
            let sp = expansion_spec(vec![Instr::TopDeckPick {
                look: 1,
                min: 1,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }]);
            let [mut a, mut b] = [false, true].map(|x| cross(&sp, x, true));
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                let id = sp.def_id_of(CardId(s.piles[reveal_pile(A)].head));
                choose(s, &sp, id.0);
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&sp, V).opp_revealed_hand,
                b.player_view(&sp, V).opp_revealed_hand
            );
        }
        #[test]
        fn partial_decline() {
            let sp = expansion_spec(vec![Instr::BottomDeckPick {
                look: 2,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
            }]);
            let build = |swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [5, 6].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_back(deck_pile(A), cs[i], Zone::Deck, 0);
                    s.cards[cs[i].0 as usize].flags = 1 | if i == 0 {
                        crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                    } else {
                        0
                    };
                }
                s
            };
            let [mut a, mut b] = [false, true].map(build);
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                s.apply_action(&sp, Action::Done).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&sp, V).opp_deck_known_bottom_groups,
                b.player_view(&sp, V).opp_deck_known_bottom_groups
            );
        }
        #[test]
        fn attach_star() {
            let sp = expansion_spec(vec![Instr::AttachToDistinctTargets {
                src: PickZone::Deck,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 1,
                max_targets: 1,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            }]);
            let make = |swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_front(
                        deck_pile(A),
                        cs[i],
                        Zone::Deck,
                        if i == 0 {
                            crate::state::REVEAL_KNOWN_NOT_PRIZE
                        } else {
                            0
                        },
                    );
                }
                s
            };
            let [mut a, mut b] = [false, true].map(make);
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                s.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
                choose(s, &sp, 2);
                s.apply_chance(&sp, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for seed in 0..128 {
                let hits = [&a, &b].map(|s| {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(2))
                        .is_some()
                });
                assert_eq!(hits[0], hits[1], "seed {seed}");
            }
        }
        #[test]
        fn owner_duplicate() {
            let sp = expansion_spec(vec![Instr::DiscardTopDeck {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let build = |swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_front(
                        deck_pile(A),
                        cs[i],
                        Zone::Deck,
                        if i == 0 {
                            0
                        } else {
                            crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                        },
                    );
                    s.cards[cs[i].0 as usize].flags = 1;
                }
                let top = take_from_deck(&mut s, &sp, A, 3);
                s.push_pile_front(deck_pile(A), top, Zone::Deck, REVEAL_PUBLIC);
                s.replace_prizes_from_deck(A);
                s
            };
            let [mut a, mut b] = [false, true].map(build);
            assert_eq!(a.player_view(&sp, A), b.player_view(&sp, A));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&sp, A).known_prize_groups,
                b.player_view(&sp, A).known_prize_groups
            );
        }

        fn partial_state(sp: &MatchSpec, d: u16, h: u16) -> MatchState {
            let mut s = ready_main_state(sp, 23);
            let hidden = take_from_deck(&mut s, sp, A, h);
            s.push_pile_front(deck_pile(A), hidden, Zone::Deck, 0);
            let known = take_from_deck(&mut s, sp, A, d);
            s.push_pile_front(deck_pile(A), known, Zone::Deck, REVEAL_PUBLIC);
            s
        }
        fn private_top(filter: CardFilter) -> Instr {
            Instr::TopDeckPick {
                look: 2,
                min: 1,
                max: 2,
                filter,
                rest_dest: TopDeckRest::Discard,
                reveal_public: false,
                dest: PickDest::ActorHand,
            }
        }
        #[test]
        fn partial_filter() {
            assert!(try_expansion_spec(vec![private_top(CardFilter::AnyCreature)]).is_err());
        }
        #[test]
        fn partial_star() {
            let sp = expansion_spec(vec![private_top(CardFilter::Any)]);
            let mut s = partial_state(&sp, 5, 6);
            let star = s
                .find_first_in_pile_by_def(&sp, deck_pile(A), CardDefId(4))
                .unwrap();
            s.cards[star.0 as usize].reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 5);
            s.verify_invariants().unwrap();
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                assert_ne!(
                    w.cards[star.0 as usize].zone,
                    Zone::Prizes as u8,
                    "seed {seed}"
                );
            }
        }
        #[test]
        fn deck_pick_bottom() {
            let sp = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorDeck,
                reveal_public: false,
                distinct_elements: false,
            }]);
            let mut s = ready_main_state(&sp, 23);
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 5);
            s.verify_invariants().unwrap();
            for seed in 0..32 {
                let w = s.clone_with_permuted_hidden(&sp, A, seed);
                let tail = sp.def_id_of(CardId(w.piles[deck_pile(A)].tail));
                assert_eq!(tail, CardDefId(5), "seed {seed}");
            }
        }
        #[test]
        fn shuffle_mixed() {
            let sp = expansion_spec(vec![Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            }]);
            let mut s = cross(&sp, false, false);
            let c = take_from_deck(&mut s, &sp, A, 6);
            s.push_pile_back(hand_pile(A), c, Zone::Hand, reveal_bit_for(A));
            run_main_program(&mut s, &sp);
            s.apply_chance(&sp, 0).unwrap();
            s.verify_invariants().unwrap();
            for seed in 0..64 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                let h = w.player_view(&sp, A).own_hand;
                assert!(!h.contains(&CardDefId(5)), "seed {seed}, hand {h:?}");
            }
        }

        #[test]
        fn hand_down() {
            let sp = expansion_spec(vec![Instr::DiscardHandDownTo {
                seat: RelSeat::Actor,
                target_size: 1,
            }]);
            let build = |swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_back(
                        hand_pile(A),
                        cs[i],
                        Zone::Hand,
                        REVEAL_P0 | if i == 0 { reveal_bit_for(V) } else { 0 },
                    );
                }
                s
            };
            let [mut a, mut b] = [false, true].map(build);
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                choose(s, &sp, 2);
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                a.player_view(&sp, V).opp_revealed_hand,
                b.player_view(&sp, V).opp_revealed_hand
            );
        }
        #[test]
        fn pair_hold_existence() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                first: CardFilter::Stadium,
                second: CardFilter::AnyEnergy,
            }]);
            let mut a = ready_main_state(&sp, 3);
            run_main_program(&mut a, &sp);
            let mut b = a.snapshot();
            a.apply_action(&sp, Action::Done).unwrap();
            choose(&mut b, &sp, 3);
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            let [wa, wb] = [a, b].map(|s| {
                let mut w = s.clone_with_permuted_hidden(&sp, V, 0);
                w.apply_action(&sp, Action::Done).unwrap();
                w.verify_invariants().unwrap();
                w
            });
            assert_eq!(
                wa.player_view(&sp, V).opp_revealed_hand,
                wb.player_view(&sp, V).opp_revealed_hand
            );
        }
        #[test]
        fn pair_star() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                first: CardFilter::BasicEnergy,
                second: CardFilter::AnyCreature,
            }]);
            let build = |swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                let [h, d] = if swap { [0, 1] } else { [1, 0] };
                s.push_pile_back(
                    hand_pile(A),
                    cs[h],
                    Zone::Hand,
                    REVEAL_P0
                        | if h == 0 {
                            crate::state::REVEAL_KNOWN_NOT_PRIZE
                        } else {
                            0
                        },
                );
                s.push_pile_back(
                    deck_pile(A),
                    cs[d],
                    Zone::Deck,
                    if d == 0 {
                        crate::state::REVEAL_KNOWN_NOT_PRIZE
                    } else {
                        0
                    },
                );
                s
            };
            let [mut a, mut b] = [false, true].map(build);
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for s in [&mut a, &mut b] {
                run_main_program(s, &sp);
                choose(s, &sp, 2);
                s.apply_action(&sp, Action::Done).unwrap();
                s.apply_chance(&sp, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for seed in 0..128 {
                let hits = [&a, &b].map(|s| {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(2))
                        .is_some()
                });
                assert_eq!(hits[0], hits[1], "seed {seed}");
            }
        }
        #[test]
        fn declined_search() {
            let sp = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                dest: PickDest::ActorHand,
                reveal_public: false,
                distinct_elements: false,
            }]);
            let mut s = cross(&sp, false, false);
            let before = s.player_view(&sp, V).mixed_prize_groups;
            run_main_program(&mut s, &sp);
            s.apply_action(&sp, Action::Done).unwrap();
            s.verify_invariants().unwrap();
            assert_eq!(s.player_view(&sp, V).mixed_prize_groups, before);
        }


        mod audit14 {
            use super::*;

            mod independent {
                include!("audit_independent.rs");
            }

            mod audit15 {
                use super::*;

                fn v15_bottom_hand(settle: bool) {
                    let sp = expansion_spec(vec![
                        Instr::Draw {
                            seat: RelSeat::Actor,
                            count: 1,
                        },
                        Instr::ShuffleHandToBottomDeck {
                            seat: RelSeat::Actor,
                        },
                    ]);
                    let mut worlds = audit14_pair(&sp, false, false);
                    for s in &mut worlds {
                        run_main_program(s, &sp);
                        assert_eq!(s.phase(), Phase::AwaitChance);
                        if settle {
                            s.apply_chance(&sp, 0).unwrap();
                        }
                        s.verify_invariants().unwrap();
                    }
                    let groups = worlds.map(|s| s.player_view(&sp, V).mixed_prize_groups);
                    assert_eq!(groups[0], groups[1]);
                }
                #[test]
                fn v15_hand_shuffle_pending() {
                    v15_bottom_hand(false);
                }
                #[test]
                fn v15_hand_shuffle_settled() {
                    v15_bottom_hand(true);
                }

                fn v15_filter(bottom: bool) {
                    let filter = CardFilter::AnyCreature;
                    let op = if bottom {
                        Instr::BottomDeckPick {
                            look: 4,
                            min: 0,
                            max: 2,
                            filter,
                            rest_dest: TopDeckRest::Bottom,
                            reveal_public: false,
                        }
                    } else {
                        Instr::TopDeckPick {
                            look: 4,
                            min: 0,
                            max: 2,
                            filter,
                            rest_dest: TopDeckRest::Bottom,
                            reveal_public: false,
                            dest: PickDest::ActorHand,
                        }
                    };
                    assert!(try_expansion_spec(vec![op]).is_err());
                }
                #[test]
                fn v15_filtered_top_pick() {
                    v15_filter(false);
                }
                #[test]
                fn v15_filtered_bottom_pick() {
                    v15_filter(true);
                }

                #[test]
                fn v15_owner_known_top() {
                    let sp = expansion_spec(vec![
                        Instr::Draw {
                            seat: RelSeat::Actor,
                            count: 1,
                        },
                        audit14_pick(PickZone::Hand, PickDest::ActorTopDeckOrdered),
                    ]);
                    let mut s = audit14_world(&sp, false, false, 4);
                    run_main_program(&mut s, &sp);
                    choose(&mut s, &sp, 4);
                    s.verify_invariants().unwrap();
                    assert_eq!(s.player_view(&sp, A).own_deck_known_top, [CardDefId(4)]);
                    let w = s.clone_with_permuted_hidden(&sp, A, 0);
                    w.verify_invariants().unwrap();
                    assert_eq!(w.player_view(&sp, A).own_deck_known_top, [CardDefId(4)]);
                }

                #[test]
                fn v15_pair_search_with_known_top() {
                    let sp = expansion_spec(vec![
                        Instr::Draw {
                            seat: RelSeat::Actor,
                            count: 1,
                        },
                        audit14_pick(PickZone::Hand, PickDest::ActorTopDeckOrdered),
                        Instr::SearchDeckPairToHand {
                            first: CardFilter::Any,
                            second: CardFilter::Any,
                        },
                    ]);
                    let mut s = audit14_world(&sp, false, false, 4);
                    run_main_program(&mut s, &sp);
                    choose(&mut s, &sp, 4);
                    choose(&mut s, &sp, 4);
                    assert!(s.deck_multiset_known(A));
                    let view = s.player_view(&sp, A);
                    assert_eq!(view.own_deck_known_top, [CardDefId(4)]);
                    assert_eq!(view.own_selected_search_card, Some(CardDefId(4)));
                    let sample = s.clone_with_permuted_hidden(&sp, A, 0);
                    assert_eq!(
                        view.own_deck_known_top,
                        sample.player_view(&sp, A).own_deck_known_top
                    );
                }

                fn v15_unique_pair_redeals(redeals: usize, shuffle_after: bool) {
                    let sp = expansion_spec(vec![]);
                    let mut s = ready_main_state(&sp, 3);
                    for d in [5, 6, 3] {
                        let card = take_from_deck(&mut s, &sp, A, d);
                        s.push_pile_front(
                            deck_pile(A),
                            card,
                            Zone::Deck,
                            if d == 3 { REVEAL_PUBLIC } else { 0 },
                        );
                        if d != 3 {
                            s.cards[card.0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC;
                        }
                    }
                    s.replace_prizes_from_deck(A);
                    // The cut splits the unique Tool (5) and evolution (6). Only one is in deck.
                    let public = s.player_view(&sp, V);
                    assert_eq!(
                        public.mixed_prize_groups[0][0].members,
                        [CardDefId(5), CardDefId(6)]
                    );
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    // The first replacement returns the old prize member to the bottom. A second
                    // consecutive replacement cannot reach it. A deck shuffle after the final
                    // replacement cannot alter the prizes already dealt.
                    assert!(s.piles[deck_pile(A)].len > 2 * s.piles[prize_pile(A)].len);
                    for _ in 0..redeals {
                        s.replace_prizes_from_deck(A);
                    }
                    if shuffle_after {
                        s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    }
                    s.verify_invariants().unwrap();
                    for viewer in [V, A] {
                        for seed in 0..512 {
                            let w = s.clone_with_permuted_hidden(&sp, viewer, seed);
                            w.verify_invariants().unwrap();
                            let p = w.piles[prize_pile(A)];
                            let pair = [p.head, p.tail].map(|c| sp.def_id_of(CardId(c)).0);
                            assert!(
                                !(pair.contains(&5) && pair.contains(&6)),
                                "seed {seed}, viewer {viewer:?}, impossible new prize pair {pair:?}"
                            );
                        }
                    }
                }
                #[test]
                fn v15_second_deal_shuffled_pair() {
                    v15_unique_pair_redeals(1, true);
                }
                #[test]
                fn v15_third_deal_pair() {
                    v15_unique_pair_redeals(2, false);
                }

                #[test]
                fn v15_one_card_shuffle_two_roots() {
                    let sp = expansion_spec(vec![Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 10,
                    }]);
                    let mut roots = audit14_pair(&sp, false, true);
                    for s in &mut roots {
                        run_main_program(s, &sp);
                        assert_eq!(s.piles[deck_pile(A)].len, 1);
                    }
                    audit14_equal(&sp, &roots);
                    let draw = |s: &MatchState, seed| {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        sp.def_id_of(CardId(w.piles[deck_pile(A)].head))
                    };
                    for nonce in 0..32 {
                        assert_eq!(
                            draw(&roots[0], nonce),
                            draw(&roots[1], nonce),
                            "pre-shuffle nonce {nonce}"
                        );
                    }
                    for s in &mut roots {
                        s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    }
                    audit14_equal(&sp, &roots);
                    for nonce in 0..32 {
                        assert_eq!(
                            draw(&roots[0], nonce),
                            draw(&roots[1], nonce),
                            "post-shuffle nonce {nonce}"
                        );
                    }
                }
            }

            fn audit14_world(sp: &MatchSpec, partial: bool, bottom: bool, d: u16) -> MatchState {
                (0..512)
                    .find_map(|counter| {
                        let mut s = cross(sp, false, partial);
                        s.header.rng_counter = counter;
                        s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                        let deck = s.piles[deck_pile(A)];
                        let id = CardId(if bottom { deck.tail } else { deck.head });
                        (sp.def_id_of(id).0 == d).then_some(s)
                    })
                    .unwrap()
            }

            fn audit14_pick(src: PickZone, dest: PickDest) -> Instr {
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src,
                    min: 1,
                    max: 1,
                    filter: CardFilter::Any,
                    dest,
                    reveal_public: false,
                    distinct_elements: false,
                }
            }

            fn audit14_look(bottom: bool, rest_dest: TopDeckRest) -> Instr {
                if bottom {
                    Instr::BottomDeckPick {
                        look: 1,
                        min: 0,
                        max: 1,
                        filter: CardFilter::Any,
                        rest_dest,
                        reveal_public: false,
                    }
                } else {
                    Instr::TopDeckPick {
                        look: 1,
                        min: 0,
                        max: 1,
                        filter: CardFilter::Any,
                        rest_dest,
                        reveal_public: false,
                        dest: PickDest::ActorHand,
                    }
                }
            }

            fn audit14_pair(sp: &MatchSpec, partial: bool, bottom: bool) -> [MatchState; 2] {
                let roots = [5, 4].map(|d| audit14_world(sp, partial, bottom, d));
                assert_eq!(roots[0].player_view(sp, V), roots[1].player_view(sp, V));
                roots
            }

            fn audit14_equal(sp: &MatchSpec, states: &[MatchState; 2]) {
                for s in states {
                    s.verify_invariants().unwrap();
                }
                let [a, b] = states.each_ref().map(|s| s.player_view(sp, V));
                assert_eq!(a, b);
            }

            fn audit14_support(partial: bool, bottom: bool, look: bool) {
                let op = if look {
                    audit14_look(bottom, TopDeckRest::Bottom)
                } else {
                    Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 1,
                    }
                };
                let sp = expansion_spec(vec![op]);
                let mut states = audit14_pair(&sp, partial, bottom);
                for s in &mut states {
                    run_main_program(s, &sp);
                }
                audit14_equal(&sp, &states);
                let pile = if look { reveal_pile(A) } else { hand_pile(A) };
                for (i, s) in states.iter().enumerate() {
                    let mut seen = std::collections::BTreeSet::new();
                    for seed in 0..256 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        w.verify_invariants().unwrap();
                        seen.insert(sp.def_id_of(CardId(w.piles[pile].head)).0);
                    }
                    assert!(
                        seen.contains(&4) && seen.contains(&5),
                        "world {i}: {seen:?}"
                    );
                }
            }
            #[test]
            fn audit14_draw_support() {
                audit14_support(false, false, false);
            }
            #[test]
            fn audit14_top_support() {
                audit14_support(false, false, true);
            }
            #[test]
            fn audit14_bottom_support() {
                audit14_support(false, true, true);
            }
            #[test]
            fn audit14_partial_draw_support() {
                audit14_support(true, false, false);
            }
            #[test]
            fn audit14_partial_look_support() {
                audit14_support(true, true, true);
            }

            #[test]
            fn audit14_split_view() {
                let sp = expansion_spec(vec![Instr::TopDeckSplit { look: 1 }]);
                let mut states = audit14_pair(&sp, false, false);
                for s in &mut states {
                    run_main_program(s, &sp);
                }
                audit14_equal(&sp, &states);
            }
            fn audit14_return(dest: PickDest, shuffle: bool) {
                let mut ops = vec![
                    Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 1,
                    },
                    audit14_pick(PickZone::Hand, dest),
                ];
                if shuffle {
                    ops.push(Instr::ShuffleDeck {
                        seat: RelSeat::Actor,
                    });
                }
                let sp = expansion_spec(ops);
                let mut states = audit14_pair(&sp, false, false);
                for (i, s) in states.iter_mut().enumerate() {
                    run_main_program(s, &sp);
                    choose(s, &sp, [5, 4][i]);
                    if shuffle {
                        s.apply_chance(&sp, 0).unwrap();
                    }
                }
                audit14_equal(&sp, &states);
            }
            #[test]
            fn audit14_return_top() {
                audit14_return(PickDest::ActorTopDeckOrdered, false);
            }
            #[test]
            fn audit14_return_bottom() {
                audit14_return(PickDest::ActorDeck, false);
            }
            #[test]
            fn audit14_return_shuffle() {
                audit14_return(PickDest::ActorDeck, true);
            }

            fn audit14_finish_look(bottom: bool, rest: TopDeckRest, accept: bool) {
                let sp = expansion_spec(vec![audit14_look(bottom, rest)]);
                let mut states = audit14_pair(&sp, false, bottom);
                for (i, s) in states.iter_mut().enumerate() {
                    run_main_program(s, &sp);
                    if accept {
                        choose(s, &sp, [5, 4][i]);
                    } else {
                        s.apply_action(&sp, Action::Done).unwrap();
                    }
                    if s.phase() == Phase::AwaitChance {
                        s.apply_chance(&sp, 0).unwrap();
                    }
                }
                audit14_equal(&sp, &states);
            }
            #[test]
            fn audit14_top_accept() {
                audit14_finish_look(false, TopDeckRest::Bottom, true);
            }
            #[test]
            fn audit14_bottom_decline() {
                audit14_finish_look(true, TopDeckRest::Bottom, false);
            }
            #[test]
            fn audit14_top_reshuffle() {
                audit14_finish_look(false, TopDeckRest::ShuffleIntoDeck, false);
            }
            #[test]
            fn audit14_bottom_shuffle_to_bottom() {
                audit14_finish_look(true, TopDeckRest::ShuffleToBottom, false);
            }

            #[test]
            fn audit14_sole_hand_public() {
                let sp = expansion_spec(vec![
                    Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 1,
                    },
                    audit14_pick(PickZone::Hand, PickDest::ActorDiscard),
                ]);
                let mut s = audit14_world(&sp, false, false, 5);
                run_main_program(&mut s, &sp);
                choose(&mut s, &sp, 5);
                assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)).0, 5);
                v13_prize_two(&s, &sp, V, &[2]);
            }
            #[test]
            fn audit14_sole_reveal_public() {
                let sp = expansion_spec(vec![audit14_look(false, TopDeckRest::Discard)]);
                let mut s = audit14_world(&sp, false, false, 5);
                run_main_program(&mut s, &sp);
                s.apply_action(&sp, Action::Done).unwrap();
                assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)).0, 5);
                v13_prize_two(&s, &sp, V, &[2]);
            }
            fn audit14_search(partial: bool) {
                let sp = expansion_spec(vec![audit14_pick(PickZone::Deck, PickDest::ActorHand)]);
                let base = audit14_world(&sp, partial, false, 5);
                let mut states = [base.snapshot(), base];
                for (i, s) in states.iter_mut().enumerate() {
                    run_main_program(s, &sp);
                    choose(s, &sp, [5, 4][i]);
                    if s.phase() == Phase::AwaitChance {
                        s.apply_chance(&sp, 0).unwrap();
                    }
                }
                audit14_equal(&sp, &states);
            }
            #[test]
            fn audit14_full_search() {
                audit14_search(false);
            }
            #[test]
            fn audit14_partial_search() {
                audit14_search(true);
            }
            fn audit14_redeal(partial: bool) {
                let sp = expansion_spec(vec![]);
                let states = audit14_landing(&sp, partial);
                audit14_equal(&sp, &states);
                let states = states.map(|mut s| {
                    s.replace_prizes_from_deck(A);
                    s
                });
                audit14_equal(&sp, &states);
                for (i, s) in states.iter().enumerate() {
                    for seed in 0..128 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        w.verify_invariants().unwrap();
                        assert_eq!(
                            s.player_view(&sp, V),
                            w.player_view(&sp, V),
                            "world {i}, seed {seed}"
                        );
                        let tail = w.piles[deck_pile(A)].tail;
                        let bot = [tail, w.cards[tail as usize].prev].map(|id| sp.def_id_of(CardId(id)).0);
                        assert!(bot.contains(&3), "world {i}, seed {seed}: {bot:?}");
                        if !partial {
                            assert!(
                                bot.contains(&2) || bot.contains(&5),
                                "world {i}, seed {seed}: {bot:?}"
                            );
                        }
                    }
                }
            }
            #[test]
            fn audit14_full_redeal() {
                audit14_redeal(false);
            }
            #[test]
            fn audit14_partial_redeal() {
                audit14_redeal(true);
            }

            fn audit14_deal_after_draw(partial: bool) {
                let sp = expansion_spec(vec![Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                }]);
                let mut states = audit14_pair(&sp, partial, false);
                for s in &mut states {
                    run_main_program(s, &sp);
                    s.replace_prizes_from_deck(A);
                }
                audit14_equal(&sp, &states);
                for s in &states {
                    for seed in 0..128 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        assert_eq!(w.player_view(&sp, V), s.player_view(&sp, V), "seed {seed}");
                    }
                }
            }
            #[test]
            fn audit14_partial_draw_redeal() {
                audit14_deal_after_draw(true);
            }
            #[test]
            fn audit14_full_draw_redeal() {
                audit14_deal_after_draw(false);
            }
            #[test]
            fn audit14_play_tool() {
                let sp = expansion_spec(vec![Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                }]);
                let mut s = audit14_world(&sp, false, false, 5);
                run_main_program(&mut s, &sp);
                s.apply_action(
                    &sp,
                    Action::AttachTool {
                        def_id: CardDefId(5),
                        slot: 0,
                    },
                )
                .unwrap();
                v13_prize_two(&s, &sp, V, &[2]);
            }
            #[test]
            fn audit14_temporary_hand() {
                let sp = expansion_spec(vec![Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                }]);
                for partial in [false, true] {
                    for d in [4, 5] {
                        let mut s = audit14_world(&sp, partial, false, d);
                        run_main_program(&mut s, &sp);
                        let original = s.player_view(&sp, V);
                        let hand = s.piles[hand_pile(A)].head as usize;
                        assert_eq!(s.cards[hand].reveal_mask & REVEAL_TEMPORARY, 0);
                        s.set_opp_hand_public_reveal(V, true);
                        assert_eq!(s.player_view(&sp, V).opp_revealed_hand, [CardDefId(d)]);
                        for seed in 0..8 {
                            let w = s.clone_with_permuted_hidden(&sp, V, seed);
                            assert_eq!(
                                w.player_view(&sp, V),
                                s.player_view(&sp, V),
                                "open {d}, seed {seed}"
                            );
                        }
                        s.set_opp_hand_public_reveal(V, false);
                        assert_eq!(s.player_view(&sp, V), original);
                    }
                }
            }

            fn audit14_after_second_shuffle(partial: bool) {
                let sp = expansion_spec(vec![]);
                let mut states = audit14_landing(&sp, partial);
                audit14_equal(&sp, &states);
                for s in &mut states {
                    s.replace_prizes_from_deck(A);
                }
                audit14_equal(&sp, &states);
                for s in &mut states {
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                }
                audit14_equal(&sp, &states);
                for s in &states {
                    for seed in 0..128 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        // The original public prize in slot 0 (unique 3) was put on the
                        // bottom in the second deal. Its subsequent deck shuffle cannot prize it.
                        assert!(
                            w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(3))
                                .is_none(),
                            "seed {seed} returned old prize 3 to the prizes"
                        );
                    }
                }
            }
            #[test]
            fn audit14_after_second_shuffle_full() {
                audit14_after_second_shuffle(false);
            }
            #[test]
            fn audit14_after_second_shuffle_partial() {
                audit14_after_second_shuffle(true);
            }

            fn audit14_invariance(partial: bool, bottom: bool, look: bool, d: u16) {
                let op = if look {
                    audit14_look(bottom, TopDeckRest::Bottom)
                } else {
                    Instr::Draw {
                        seat: RelSeat::Actor,
                        count: 1,
                    }
                };
                let sp = expansion_spec(vec![op]);
                let mut s = audit14_world(&sp, partial, bottom, d);
                run_main_program(&mut s, &sp);
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    assert_eq!(
                        s.player_view(&sp, V),
                        w.player_view(&sp, V),
                        "seed {seed}, private card {d}"
                    );
                }
            }
            #[test]
            fn audit14_partial_draw_invariance() {
                audit14_invariance(true, false, false, 4);
            }
            #[test]
            fn audit14_partial_top_invariance() {
                audit14_invariance(true, false, true, 4);
            }
            #[test]
            fn audit14_partial_bottom_invariance() {
                audit14_invariance(true, true, true, 4);
            }
            #[test]
            fn audit14_full_draw_invariance() {
                audit14_invariance(false, false, false, 5);
            }
            #[test]
            fn audit14_partial_search_invariance() {
                let sp = expansion_spec(vec![audit14_pick(PickZone::Deck, PickDest::ActorHand)]);
                let mut s = audit14_world(&sp, true, false, 5);
                run_main_program(&mut s, &sp);
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    assert_eq!(
                        s.player_view(&sp, V),
                        w.player_view(&sp, V),
                        "search prompt, seed {seed}"
                    );
                }
                choose(&mut s, &sp, 4);
                if s.phase() == Phase::AwaitChance {
                    s.apply_chance(&sp, 0).unwrap();
                }
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    assert_eq!(
                        s.player_view(&sp, V),
                        w.player_view(&sp, V),
                        "search settled, seed {seed}"
                    );
                }
            }

            #[test]
            fn audit14_redeal_owner() {
                let sp = expansion_spec(vec![]);
                for partial in [false, true] {
                    let mut states = [5, 4].map(|d| audit14_world(&sp, partial, false, d));
                    assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
                    for s in &mut states {
                        s.replace_prizes_from_deck(A);
                    }
                    assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
                    for s in &states {
                        for seed in 0..128 {
                            let w = s.clone_with_permuted_hidden(&sp, A, seed);
                            assert_eq!(
                                s.player_view(&sp, A),
                                w.player_view(&sp, A),
                                "partial {partial}, seed {seed}"
                            );
                        }
                    }
                }
            }
            #[test]
            fn audit14_partial_before_draw() {
                let sp = expansion_spec(vec![]);
                let s = audit14_world(&sp, true, false, 4);
                let w = s.clone_with_permuted_hidden(&sp, V, 0);
                assert_eq!(s.player_view(&sp, V), w.player_view(&sp, V));
            }

            #[test]
            fn audit14_prior_prize_unreachable() {
                let sp = expansion_spec(vec![]);
                for counter in 0..8 {
                    let mut s = cross(&sp, false, false);
                    s.header.rng_counter = counter;
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    s.replace_prizes_from_deck(A);
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    for seed in 0..128 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        assert!(
                            w.find_first_in_pile_by_def(&sp, prize_pile(A), CardDefId(3))
                                .is_none(),
                            "shuffle counter {counter}, seed {seed}: resampler moved the unique old prize 3 into prizes"
                        );
                    }
                }
            }
            fn audit14_landing(sp: &MatchSpec, partial: bool) -> [MatchState; 2] {
                [true, false].map(|into_prizes| {
                    (0..512)
                        .find_map(|counter| {
                            let mut s = cross(sp, false, partial);
                            s.header.rng_counter = counter;
                            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                            let first = s.piles[deck_pile(A)].head;
                            let second = s.cards[first as usize].next;
                            let hits = [first, second]
                                .iter()
                                .any(|&id| sp.def_id_of(CardId(id)).0 == 5);
                            (hits == into_prizes).then_some(s)
                        })
                        .unwrap()
                })
            }
        }

        fn v13_shuffled(sp: &MatchSpec, counter: u64, partial: bool) -> MatchState {
            let mut s = cross(sp, true, partial);
            s.header.rng_counter = counter;
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            assert!(s.mixed_deck_shuffled(A));
            s.verify_invariants().unwrap();
            s
        }

        fn v13_private_pop(op: Instr, bottom: bool, partial: bool) {
            let sp = expansion_spec(vec![op]);
            let root = |mixed: bool| (0..512).find_map(|counter| {
                let s = v13_shuffled(&sp, counter, partial);
                let deck = s.piles[deck_pile(A)];
                let raw = if bottom { deck.tail } else { deck.head };
                let row = s.cards[raw as usize];
                // Same drawn definition in both worlds, same physical prize and deck multiset.
                (sp.def_id_of(CardId(raw)) == CardDefId(2)
                    && (row.reveal_mask & crate::state::REVEAL_MIXED_GROUP != 0) == mixed)
                    .then_some((counter, s))
            }).unwrap();
            let [(a, mut plain), (b, mut mixed)] = [false, true].map(root);
            assert_eq!(plain.player_view(&sp, V), mixed.player_view(&sp, V));
            for s in [&mut plain, &mut mixed] {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
            }
            let views = [plain, mixed].map(|s| s.player_view(&sp, V).mixed_prize_groups);
            assert_eq!(views[0], views[1], "hidden shuffle counters {a} and {b}");
        }

        #[test]
        fn v13_shuffled_private_draw() {
            v13_private_pop(Instr::Draw { seat: RelSeat::Actor, count: 1 }, false, false);
        }

        #[test]
        fn v13_shuffled_partial_top_look() {
            v13_private_pop(Instr::TopDeckPick { look: 1, min: 0, max: 1,
                filter: CardFilter::Any, rest_dest: TopDeckRest::Bottom, reveal_public: false,
                dest: PickDest::ActorHand }, false, true);
        }

        #[test]
        fn v13_shuffled_partial_bottom_look() {
            v13_private_pop(Instr::BottomDeckPick { look: 1, min: 0, max: 1,
                filter: CardFilter::Any, rest_dest: TopDeckRest::Bottom, reveal_public: false },
                true, true);
        }

        fn v13_prize_two(s: &MatchState, sp: &MatchSpec, viewer: Seat, allowed: &[u16]) {
            for nonce in 0..128 {
                let w = s.clone_with_permuted_hidden(sp, viewer, nonce);
                w.verify_invariants().unwrap();
                let id = sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0;
                assert!(allowed.contains(&id), "viewer {viewer:?}, nonce {nonce}, prize 2 = {id}, allowed {allowed:?}");
            }
        }

        #[test]
        fn v13_positional_public_pop_duplicate() {
            let sp = expansion_spec(vec![Instr::DiscardTopDeck { seat: RelSeat::Actor, count: 1 }]);
            let mut s = cross(&sp, true, false);
            let g = s.player_view(&sp, V).mixed_prize_groups[0][0].clone();
            assert_eq!((g.deck, g.prizes, g.members), ((0, 1), (1, 1), vec![CardDefId(2), CardDefId(5)]));
            run_main_program(&mut s, &sp);
            s.verify_invariants().unwrap();
            assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)), CardDefId(2));
            // Observed top was 2, hence the other group slot is 5 even with an ordinary 2 elsewhere.
            v13_prize_two(&s, &sp, V, &[5]);
        }

        #[test]
        fn v13_owner_search_mixed_prize_slot() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand { first: CardFilter::Any,
                second: CardFilter::Any }]);
            let mut s = ready_main_state(&sp, 3);
            // Public pair at deck offsets 1,2. Offset 0 is unknown, so new prize 1 has no exact mark.
            let cs = [3, 5, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
            for i in (0..3).rev() {
                s.push_pile_front(deck_pile(A), cs[i], Zone::Deck, 0);
                if i != 0 { s.cards[cs[i].0 as usize].flags = 1 | crate::state::BOTTOM_GROUP_PUBLIC; }
            }
            s.replace_prizes_from_deck(A);
            v13_prize_two(&s, &sp, A, &[2, 5]);
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            run_main_program(&mut s, &sp);
            assert!(s.deck_multiset_known(A));
            s.verify_invariants().unwrap();
            // The deck search rules out the sole 5 being in the deck; it cannot be prize 1.
            v13_prize_two(&s, &sp, A, &[5]);
        }

        fn v13_search_support(op: Instr) {
            let mut sp = expansion_spec(vec![op]);
            if op == Instr::SearchAndEvolveFromDeck {
                sp.card_defs[2] = base_creature(2, 13, Stage::Stage1, Element::Water, 100);
                sp.card_defs[2].evolves_from_species = Some(sp.card_defs[0].species_id);
            }
            let mut s = v13_shuffled(&sp, 0, false);
            v13_prize_two(&s, &sp, V, &[2, 5]);
            run_main_program(&mut s, &sp);
            if op != Instr::SearchAndEvolveFromDeck {
                s.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
            }
            assert_eq!(s.prompt_kind(), PromptKind::VmChooseCardDef);
            s.verify_invariants().unwrap();
            // AttachToDistinctTargets retains the constraint at the private prompt.
            if matches!(op, Instr::AttachToDistinctTargets { .. }) {
                v13_prize_two(&s, &sp, V, &[2, 5]);
                choose(&mut s, &sp, 2);
                s.apply_chance(&sp, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            // The search has not touched the prizes.
            v13_prize_two(&s, &sp, V, &[2, 5]);
        }

        #[test]
        fn v13_search_attach_support() {
            v13_search_support(Instr::SearchAttachToChosenBoard { board_filter: BoardFilter::Basic,
                energy: Element::Fire, max_hosts: 1, active_condition: 0 });
        }

        #[test]
        fn v13_search_evolve_support() {
            v13_search_support(Instr::SearchAndEvolveFromDeck);
        }

        #[test]
        fn v13_distinct_attach_support() {
            v13_search_support(Instr::AttachToDistinctTargets { src: PickZone::Deck,
                card_filter: CardFilter::BasicEnergy, board_filter: BoardFilter::Any,
                min_targets: 1, max_targets: 1, counters_on_attached: 0,
                poison_if_active: false, heal_amount: 0 });
        }

        #[test]
        fn v13_redeal_shuffled_pair() {
            let sp = expansion_spec(vec![Instr::ShuffleDeck { seat: RelSeat::Actor }]);
            let mut s = v13_shuffled(&sp, 0, false);
            let before = s.player_view(&sp, V);
            assert_eq!(before.known_prizes[0], [(0, CardDefId(3))]);
            assert_eq!(before.mixed_prize_groups[0][0].members, [CardDefId(2), CardDefId(5)]);
            s.replace_prizes_from_deck(A);
            s.verify_invariants().unwrap();
            // Both old prizes are now the last two deck cards, in either order.
            for nonce in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, nonce);
                w.verify_invariants().unwrap();
                let tail = w.piles[deck_pile(A)].tail;
                let mut defs = [tail, w.cards[tail as usize].prev].map(|c| sp.def_id_of(CardId(c)).0);
                defs.sort();
                assert!(defs == [2, 3] || defs == [3, 5], "nonce {nonce}, bottom pair {defs:?}");
            }
        }

        #[test]
        fn v13_shuffled_public_pop_hidden_duplicate() {
            let sp = expansion_spec(vec![Instr::DiscardTopDeck { seat: RelSeat::Actor, count: 1 }]);
            let build = |hand_def: u16| {
                let mut start = cross(&sp, true, false);
                // Concealed hand holds the ordinary duplicate in one history, another
                // ordinary card in the other. The group and old prizes are identical.
                let mut cur = start.piles[deck_pile(A)].head;
                while cur != NONE_U8 {
                    let row = start.cards[cur as usize];
                    if row.flags == 0 && sp.def_id_of(CardId(cur)).0 == hand_def { break; }
                    cur = row.next;
                }
                assert_ne!(cur, NONE_U8);
                start.remove_from_pile(deck_pile(A), CardId(cur));
                start.push_pile_back(hand_pile(A), CardId(cur), Zone::Hand, REVEAL_P0);
                (0..512).find_map(|counter| {
                    let mut s = start.snapshot();
                    s.header.rng_counter = counter;
                    s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
                    let top = s.piles[deck_pile(A)].head;
                    (s.cards[top as usize].reveal_mask & crate::state::REVEAL_MIXED_GROUP != 0
                        && sp.def_id_of(CardId(top)) == CardDefId(2)).then_some((counter, s))
                }).unwrap()
            };
            let [(a, mut x), (b, mut y)] = [2, 4].map(build);
            assert_eq!(x.player_view(&sp, V), y.player_view(&sp, V));
            for s in [&mut x, &mut y] {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
                assert_eq!(sp.def_id_of(CardId(s.piles[discard_pile(A)].tail)), CardDefId(2));
            }
            assert_eq!(x.player_view(&sp, V).mixed_prize_groups, y.player_view(&sp, V).mixed_prize_groups,
                "same public discard, hidden shuffle counters {a} and {b}");
        }

        fn v13_after_placement(dest: PickDest, public: bool) {
            let sp = expansion_spec(vec![Instr::PickFromZone { zone_owner: RelSeat::Actor,
                src: PickZone::Hand, min: 1, max: 1, filter: CardFilter::Any, dest,
                reveal_public: public, distinct_elements: false }]);
            let mut s = cross(&sp, true, false);
            move_def_deck_to_hand(&mut s, &sp, A, CardDefId(4));
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 4);
            s.verify_invariants().unwrap();
            for nonce in 0..256 {
                let w = s.clone_with_permuted_hidden(&sp, V, nonce);
                w.verify_invariants().unwrap();
                let deck = w.piles[deck_pile(A)];
                let placed = if dest == PickDest::ActorTopDeckOrdered { deck.head } else { deck.tail };
                let id = sp.def_id_of(CardId(placed));
                // The sole 5 was in deck or prizes when the hand card was placed.
                assert_ne!(id, CardDefId(5), "nonce {nonce}, placed card {id:?}");
                if public { assert_eq!(id, CardDefId(4)); }
            }
        }

        #[test]
        fn v13_later_hidden_top() { v13_after_placement(PickDest::ActorTopDeckOrdered, false); }

        #[test]
        fn v13_later_hidden_bottom() { v13_after_placement(PickDest::ActorDeck, false); }

        #[test]
        fn v13_later_public_ends_control() {
            v13_after_placement(PickDest::ActorTopDeckOrdered, true);
            v13_after_placement(PickDest::ActorDeck, true);
        }

        #[test]
        fn v12_shuffle_prize_candidates() {
            let sp = expansion_spec(vec![Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            }]);
            let mut s = cross(&sp, false, false);
            let mut forbidden = Vec::new();
            for step in 0..=2 {
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    w.verify_invariants().unwrap();
                    let id = sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0;
                    if ![2, 5].contains(&id) {
                        forbidden.push((step, seed, id));
                        break;
                    }
                }
                if step < 2 {
                    run_main_program(&mut s, &sp);
                    s.apply_chance(&sp, 0).unwrap();
                }
            }
            assert!(
                forbidden.is_empty(),
                "impossible (shuffle,seed,prize def) {forbidden:?}"
            );
        }

        #[test]
        fn v12_singleton_shuffle() {
            let sp = expansion_spec(vec![Instr::ShuffleDeck {
                seat: RelSeat::Actor,
            }]);
            let mut states = [false, true].map(|swap| {
                let mut s = cross(&sp, swap, false);
                let mut cs = [CardId(0); MAX_CARDS];
                let n = s.collect_pile(deck_pile(A), &mut cs);
                for &c in &cs[..n] {
                    if s.cards[c.0 as usize].reveal_mask & crate::state::REVEAL_MIXED_GROUP == 0 {
                        s.remove_from_pile(deck_pile(A), c);
                        s.push_pile_back(discard_pile(A), c, Zone::Discard, REVEAL_PUBLIC);
                    }
                }
                s
            });
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            for s in &mut states {
                run_main_program(s, &sp);
                s.apply_chance(&sp, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            let observations = states.map(|s| {
                let mut defs = std::collections::BTreeSet::new();
                for seed in 0..128 {
                    let w = s.clone_with_permuted_hidden(&sp, V, seed);
                    w.verify_invariants().unwrap();
                    defs.insert(sp.def_id_of(CardId(w.piles[deck_pile(A)].head)).0);
                }
                defs
            });
            assert_eq!(observations[0], observations[1], "{observations:?}");
        }

        #[test]
        fn v12_public_pop_after_shuffle() {
            let sp = expansion_spec(vec![Instr::DiscardTopDeck {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut s = cross(&sp, true, false); // ordinary 2 + mixed 2 in deck, mixed prize 5
            let mut cs = [CardId(0); MAX_CARDS];
            let n = s.collect_pile(deck_pile(A), &mut cs);
            let dups = cs[..n]
                .iter()
                .copied()
                .filter(|&c| sp.def_id_of(c).0 == 2)
                .collect::<Vec<_>>();
            assert_eq!(dups.len(), 2);
            for &c in &dups {
                if s.cards[c.0 as usize].flags == 0 {
                    s.cards[c.0 as usize].reveal_mask |= REVEAL_PUBLIC;
                }
            }
            s.shuffle_pile(deck_pile(A), Zone::Deck, RngDomain::DeckShuffle);
            let [mut a, mut b] = [0, 1].map(|idx| {
                let mut w = s.snapshot();
                let c = dups[idx];
                let r = w.cards[c.0 as usize];
                w.remove_from_pile(deck_pile(A), c);
                w.push_pile_front(deck_pile(A), c, Zone::Deck, r.reveal_mask);
                w
            });
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            for w in [&mut a, &mut b] {
                run_main_program(w, &sp);
                w.verify_invariants().unwrap();
            }
            assert_eq!(a.player_view(&sp, V), b.player_view(&sp, V));
            let hits = [a, b].map(|s| {
                (0..128)
                    .filter(|&seed| {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0 == 2
                    })
                    .count()
            });
            assert_eq!(hits[0], hits[1], "{hits:?}");
        }

        #[test]
        fn v12_pair_stage_one() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                first: CardFilter::Any,
                second: CardFilter::Any,
            }]);
            let mut s = ready_main_state(&sp, 3);
            run_main_program(&mut s, &sp);
            assert!(s.player_view(&sp, A).own_selected_search_card.is_none());
            for seed in 0..16 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                assert!(
                    w.player_view(&sp, A).own_selected_search_card.is_none(),
                    "stage 1 seed {seed} selected {:?}",
                    w.player_view(&sp, A).own_selected_search_card
                );
            }
        }

        #[test]
        fn v12_pair_keeps_prize_support() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                first: CardFilter::Any,
                second: CardFilter::Any,
            }]);
            let mut s = cross(&sp, false, false);
            run_main_program(&mut s, &sp);
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                let id = sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0;
                assert!([2, 5].contains(&id), "stage 1 seed {seed} prize def {id}");
            }
        }

        #[test]
        fn v12_partial_filter_star() {
            assert!(try_expansion_spec(vec![private_top(CardFilter::Stadium)]).is_err());
        }

        #[test]
        fn v12_private_draw_owner_duplicate() {
            let sp = expansion_spec(vec![Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }]);
            let mut states = [false, true].map(|swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_front(
                        deck_pile(A),
                        cs[i],
                        Zone::Deck,
                        if i == 0 {
                            0
                        } else {
                            crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                        },
                    );
                    s.cards[cs[i].0 as usize].flags = 1;
                }
                let top = take_from_deck(&mut s, &sp, A, 3);
                s.push_pile_front(deck_pile(A), top, Zone::Deck, REVEAL_PUBLIC);
                s.replace_prizes_from_deck(A);
                s
            });
            assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
            for s in &mut states {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
            }
            let obs = states.map(|s| s.player_view(&sp, A));
            assert_eq!(obs[0].own_hand, obs[1].own_hand);
            assert_eq!(obs[0].known_prize_groups, obs[1].known_prize_groups);
        }

        #[test]
        fn v12_partial_prechoice_order() {
            let sp = expansion_spec(vec![Instr::BottomDeckPick {
                look: 2,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
            }]);
            let mut states = [false, true].map(|swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [5, 6].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_back(deck_pile(A), cs[i], Zone::Deck, 0);
                    s.cards[cs[i].0 as usize].flags = 1 | if i == 0 {
                        crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                    } else {
                        0
                    };
                }
                s
            });
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            for s in &mut states {
                run_main_program(s, &sp);
                s.verify_invariants().unwrap();
            }
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            let counts = states.map(|s| {
                (0..128)
                    .filter(|&seed| {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        sp.def_id_of(CardId(w.piles[reveal_pile(A)].head)).0 == 5
                    })
                    .count()
            });
            assert_eq!(counts[0], counts[1], "{counts:?}");
        }

        #[test]
        fn v12_merge_independent_groups_on_decline() {
            let sp = expansion_spec(vec![Instr::BottomDeckPick {
                look: 3,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
            }]);
            let mut s = ready_main_state(&sp, 3);
            for (id, f, m) in [
                (3, 0, REVEAL_PUBLIC),
                (5, 1 | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC, 0),
                (6, 1, 0),
            ] {
                let c = take_from_deck(&mut s, &sp, A, id);
                s.push_pile_back(deck_pile(A), c, Zone::Deck, m);
                s.cards[c.0 as usize].flags = f;
            }
            let before = s.player_view(&sp, V).opp_deck_known_bottom_groups;
            run_main_program(&mut s, &sp);
            s.apply_action(&sp, Action::Done).unwrap();
            let after = s.player_view(&sp, V).opp_deck_known_bottom_groups;
            assert_eq!(before, after);
        }

        #[test]
        fn v12_owner_search_partial_mixed() {
            let sp = expansion_spec(vec![Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                dest: PickDest::ActorHand,
                reveal_public: false,
                distinct_elements: false,
            }]);
            // Opposite assignments of named vs unnamed member of the same def; deck/prize defs unchanged.
            let mut states = [false, true].map(|swap| {
                let mut s = ready_main_state(&sp, 3);
                let cs = [2, 2].map(|d| take_from_deck(&mut s, &sp, A, d));
                for i in if swap { [0, 1] } else { [1, 0] } {
                    s.push_pile_front(
                        deck_pile(A),
                        cs[i],
                        Zone::Deck,
                        if i == 0 {
                            0
                        } else {
                            crate::state::REVEAL_OWNER_GROUP_UNKNOWN
                        },
                    );
                    s.cards[cs[i].0 as usize].flags = 1;
                }
                let other = take_from_deck(&mut s, &sp, A, 3);
                s.push_pile_front(deck_pile(A), other, Zone::Deck, 0);
                s.replace_prizes_from_deck(A);
                s
            });
            assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
            for s in &mut states {
                run_main_program(s, &sp);
                s.apply_action(&sp, Action::Done).unwrap();
                s.verify_invariants().unwrap();
                assert!(s.deck_multiset_known(A));
            }
            assert_eq!(states[0].player_view(&sp, A), states[1].player_view(&sp, A));
            let counts = states.map(|s| {
                (0..128)
                    .filter(|&seed| {
                        let w = s.clone_with_permuted_hidden(&sp, A, seed);
                        sp.def_id_of(CardId(w.piles[prize_pile(A)].tail)).0 == 2
                    })
                    .count()
            });
            assert_eq!(counts[0], counts[1], "{counts:?}");
        }

        #[test]
        fn v12_attach_mixed_duplicate() {
            let sp = expansion_spec(vec![Instr::AttachToDistinctTargets {
                src: PickZone::Deck,
                card_filter: CardFilter::BasicEnergy,
                board_filter: BoardFilter::Any,
                min_targets: 1,
                max_targets: 1,
                counters_on_attached: 0,
                poison_if_active: false,
                heal_amount: 0,
            }]);
            let mut states = [false, true].map(|swap| cross(&sp, swap, false));
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            for s in &mut states {
                run_main_program(s, &sp);
                s.apply_action(&sp, Action::ChooseSlot { slot: 0 }).unwrap();
            }
            assert_eq!(states[0].player_view(&sp, V), states[1].player_view(&sp, V));
            for s in &mut states {
                choose(s, &sp, 2);
                s.apply_chance(&sp, 0).unwrap();
                s.verify_invariants().unwrap();
            }
            assert_eq!(
                states[0].player_view(&sp, V).known_prize_groups,
                states[1].player_view(&sp, V).known_prize_groups
            );
        }

        #[test]
        fn v12_pair_stage_two_canonical_copy() {
            let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                first: CardFilter::BasicEnergy,
                second: CardFilter::BasicEnergy,
            }]);
            let mut s = ready_main_state(&sp, 3);
            let first = s
                .find_first_in_pile_by_def(&sp, deck_pile(A), CardDefId(2))
                .unwrap();
            s.cards[first.0 as usize].reveal_mask |= crate::state::REVEAL_KNOWN_NOT_PRIZE;
            run_main_program(&mut s, &sp);
            choose(&mut s, &sp, 2);
            for seed in 0..128 {
                let w = s.clone_with_permuted_hidden(&sp, V, seed);
                let hold = w.top_frame().unwrap().flags[1];
                if hold != NONE_U8 {
                    let expected = w.deck_search_copy(&sp, A, sp.def_id_of(CardId(hold)));
                    assert_eq!(
                        hold, expected.0,
                        "seed {seed} sampled noncanonical copy (starred target {first:?})"
                    );
                }
            }
        }

        #[test]
        fn v12_control_pair_empty_overlap() {
            for f in [
                CardFilter::Supporter,
                CardFilter::Stadium,
                CardFilter::BasicEnergy,
            ] {
                let sp = expansion_spec(vec![Instr::SearchDeckPairToHand {
                    first: f,
                    second: f,
                }]);
                let mut orig = ready_main_state(&sp, 3);
                run_main_program(&mut orig, &sp);
                let actions = orig.legal_actions(&sp);
                for &action in actions.as_slice() {
                    let mut s = orig.snapshot();
                    s.apply_action(&sp, action).unwrap();
                    for seed in 0..32 {
                        let w = s.clone_with_permuted_hidden(&sp, V, seed);
                        assert_eq!(w.player_view(&sp, V), s.player_view(&sp, V));
                        let hold = w.top_frame().unwrap().flags[1];
                        let acts = w.legal_actions(&sp);
                        for &a in acts.as_slice() {
                            let mut u = w.snapshot();
                            u.apply_action(&sp, a).unwrap();
                            u.apply_chance(&sp, 0).unwrap();
                            u.verify_invariants().unwrap();
                            let n = usize::from(hold != NONE_U8) + usize::from(a != Action::Done);
                            assert_eq!(u.player_view(&sp, V).opp_revealed_hand.len(), n);
                        }
                    }
                }
            }
        }
    }
}
