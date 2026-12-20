//! Public Energy choices for a fixed hit. A declared card stays attached while
//! calculating damage and resolving prevention or survival (Compendium 2002).

use super::*;

impl MatchState {
    /// Eligible physical cards and their current unit values. Two copies with
    /// the same definition can be picked separately, but never the same copy.
    fn payment_options<'a>(
        &'a self,
        spec: &'a MatchSpec,
        element: Option<Element>,
    ) -> impl Iterator<Item = (CardId, u8)> + 'a {
        let vm = self.top_frame().expect("attack frame");
        let selected = self.group_selection().expect("attack payment");
        self.resolve_host_slot(vm)
            .into_iter()
            .flat_map(move |host| {
                self.attachments(host).filter_map(move |card| {
                    if selected.is_pending(card) || spec.def_of(card).supertype != Supertype::Energy
                    {
                        return None;
                    }
                    let (lane, units) = self.energy_units(spec, host, card);
                    let matches = element
                        .is_none_or(|e| crate::spec::energy_lane_mask(lane) & (1 << e as u8) != 0);
                    (units > 0 && matches).then_some((card, units))
                })
            })
    }

    pub(super) fn payment_actions(
        &self,
        spec: &MatchSpec,
        element: Option<Element>,
        list: &mut ActionList,
    ) {
        if self.top_frame().unwrap().flags[6] == 0 {
            list.push(Action::Done);
        }
        for (card, _) in self.payment_options(spec, element) {
            let action = Action::ChooseCardDef {
                def_id: spec.def_id_of(card),
            };
            if !list.as_slice().contains(&action) {
                list.push(action);
            }
        }
    }

    /// Return true when the VM must wait for another choice or a damage flip.
    pub(super) fn advance_energy_hit(
        &mut self,
        spec: &MatchSpec,
        ins: Instr,
        action: Option<Action>,
    ) -> bool {
        let Instr::HitWithEnergyDiscard {
            damage,
            units,
            element,
            choose_target,
        } = ins
        else {
            unreachable!()
        };
        let actor = Seat::from_u8(self.top_frame().unwrap().actor_seat);
        if action.is_none() {
            self.push_selection(actor, ResumeTag::AttackPayment);
            let vm = self.top_frame_mut().unwrap();
            vm.flags[2] = 0;
            vm.regs[0] = active_slot(actor.opponent()) as u16;
            // Remaining card budget, initial unit cost, units still required.
            vm.flags[4..7].fill(units);
            if choose_target
                && seat_slot_range(actor.opponent()).any(|s| self.board[s].is_occupied())
            {
                self.prompt_vm(actor, PromptKind::VmChooseSlot, 1);
                return true;
            }
        }
        if let Some(Action::ChooseSlot { slot }) = action {
            self.top_frame_mut().unwrap().regs[0] = u16::from(slot);
        }
        if let Some(Action::ChooseCardDef { def_id }) = action {
            let (card, value) = self
                .payment_options(spec, element)
                .find(|&(c, _)| spec.def_id_of(c) == def_id)
                .expect("legal Energy selection");
            self.frames[usize::from(self.header.frame_len) - 2].set_pending(card, true);
            let vm = self.top_frame_mut().unwrap();
            // A multi-unit card can contribute only part of its value. Each
            // declared card must contribute at least one unit (Compendium 2127).
            vm.flags[2] = vm.flags[2].saturating_add(value);
            vm.flags[4] -= 1;
            vm.flags[6] = vm.flags[6].saturating_sub(value);
        }
        if action != Some(Action::Done)
            && self.top_frame().unwrap().flags[4] > 0
            && self.payment_options(spec, element).next().is_some()
        {
            self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
            return true;
        }
        let target = usize::from(self.top_frame().unwrap().regs[0]);
        self.deal_attack_damage(spec, actor, target, damage, false);
        if self.await_vm_damage() {
            return true;
        }
        self.finish_vm_hit(spec);
        false
    }

    /// A single VM hit takes the same path here after either kind of damage flip.
    /// Ordinary hits have no payment frame and only advance the program.
    pub(crate) fn finish_vm_hit(&mut self, spec: &MatchSpec) {
        if self
            .group_selection()
            .is_some_and(|f| f.resume_tag == ResumeTag::AttackPayment as u8)
        {
            let selected = self.take_group_selection();
            if let Some(host) = self.resolve_host_slot(self.top_frame().unwrap()) {
                // Iterate the attachment order, independent of physical card IDs.
                loop {
                    let next = self
                        .attachments(host)
                        .find(|&card| selected.is_pending(card));
                    let Some(card) = next else { break };
                    self.discard_attached(spec, host, card);
                }
            }
        }
        self.advance_vm_pc();
    }
}
