//! Deferred trigger FIFO in `scratch`, trigger choice, and zone-move trigger hooks.

use super::*;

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
    pub(super) fn mark_simultaneous_triggers(&mut self, first: usize) {
        for index in first + 1..self.deferred_trigger_len() {
            self.scratch[4 + index * DEFERRED_ENTRY_BYTES] |= 0x80;
        }
    }

    pub(super) fn simultaneous_trigger_count(&self) -> usize {
        (1..self.deferred_trigger_len())
            .take_while(|&i| self.scratch[4 + i * DEFERRED_ENTRY_BYTES] & 0x80 != 0)
            .count()
            + 1
    }

    pub(super) fn trigger_choice(&self, spec: &MatchSpec, index: usize) -> Action {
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

    pub(super) fn pop_deferred_trigger(&mut self) -> Option<DeferredTrigger> {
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

    pub(super) fn queue_knockout_triggers(&mut self, spec: &MatchSpec) -> bool {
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

    pub(super) fn slot_target(&self, actor: Seat, frame: &Frame32, target: SlotTarget) -> Option<usize> {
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

    pub(super) fn attachment_for_action(&self, spec: &MatchSpec, card: CardId, action: SlotAction) -> bool {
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

    pub(super) fn source_host(&self, card: u8) -> Option<usize> {
        let row = self.cards.get(card as usize)?;
        (row.zone == Zone::BoardRoot as u8
            || row.zone == Zone::AttachedEnergy as u8
            || row.zone == Zone::AttachedTool as u8)
            .then_some(usize::from(row.host))
    }

    pub(super) fn note_hidden_condition(&mut self, cond: Condition) {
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
}
