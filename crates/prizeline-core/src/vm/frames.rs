//! Frame completion, deferred-trigger draining, and the knockout checkpoint.

use super::*;

impl MatchState {
    // --- Frame completion, deferred trigger draining, and KO checkpoint ---

    pub(crate) fn advance_vm_pc(&mut self) {
        let top = self.top_frame_mut().expect("vm frame");
        top.pc = top.pc.saturating_add(1);
        top.stage = 0;
    }

    pub(super) fn run_next_vm_instruction(&mut self, spec: &MatchSpec) {
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    pub(super) fn set_vm_pc(&mut self, target_pc: u16) {
        let top = self.top_frame_mut().expect("vm frame");
        top.pc = target_pc;
        top.stage = 0;
    }

    pub(super) fn finish_top_vm_frame(&mut self, spec: &MatchSpec) {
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
    pub(super) fn schedule_next_vm(&mut self, spec: &MatchSpec, context: VmContext) -> bool {
        if self
            .top_frame()
            .is_some_and(|f| f.resume_tag == ResumeTag::VmExec as u8)
        {
            return true;
        }
        if spec.defers_trainer_discard() && self.header.frame_len == 0 {
            // The played Item/Supporter's effect has no frame left: discard it before
            // deferred triggers, knockouts, or the return to `Main`.
            self.commit_resolving_trainer();
        }
        while self.deferred_trigger_len() > 0 {
            if self.simultaneous_trigger_count() > 1 {
                self.push_frame(Frame32 {
                    resume_tag: ResumeTag::TriggerOrder as u8,
                    flags: [0, 0, 0, context as u8, 0, 0, 0, 0],
                    ..Frame32::default()
                });
                self.await_prompt(self.active_seat(), PromptKind::ChooseTrigger);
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
                self.await_prompt(trig.actor_seat, PromptKind::VmConfirmTrigger);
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

    pub(super) fn check_missing_active_promotion(
        &mut self,
        spec: &MatchSpec,
        window: KoWindow,
        resume_tag: ResumeTag,
    ) -> bool {
        self.resolve_victory_or_promotions(spec, window, resume_tag, [false; 2])
    }
}
