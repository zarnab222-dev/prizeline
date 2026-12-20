//! `PickFromZone` card-choice handling and destination capacity.

use super::*;

impl MatchState {
    // --- PickFromZone helpers ---


    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_pick_from_zone_card_choice(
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
                let public_dest = reveal_public
                    || matches!(
                        dest,
                        PickDest::ActorBench
                            | PickDest::ActorBenchAnyStage
                            | PickDest::ZoneOwnerBench
                            | PickDest::ActorDiscard
                            | PickDest::ZoneOwnerDiscard
                            | PickDest::AttachToHost
                            | PickDest::AttachToSelectedSlot
                            | PickDest::AttachToChosenActorSlots
                            | PickDest::AttachToMatchingActorSlots(_)
                            | PickDest::SwapSelectedSlotRoot
                    );
                if src == PickZone::Deck {
                    if public_dest {
                        self.on_public_deck_pop(spec, src_seat, cid);
                    } else {
                        self.on_private_deck_pop_with_spec(Some(spec), src_seat, cid);
                    }
                    self.conceal_opp_deck_positions_preserving_non_prize(src_seat);
                    self.cards[cid.0 as usize].flags = 0;
                }
                let mut preserve_sole_pub = false;
                if src == PickZone::Hand {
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
                    PickDest::RevealInHand
                    | PickDest::RevealInHandCountElements
                    | PickDest::AttachAllToOneChosenSlot(_) => unreachable!("joint selection"),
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
                        self.push_discard(actor, cid);
                    }
                    PickDest::ZoneOwnerDeckBottom => {
                        self.push_pile_back(deck_pile(src_seat), cid, Zone::Deck, visible | reveal_bit_for(src_seat));
                    }
                    PickDest::ZoneOwnerDiscard => {
                        let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                        self.push_discard(owner, cid);
                    }
                    PickDest::AttachToSelectedSlot => {
                        if selected_slot != NONE_U8
                            && self.board[selected_slot as usize].is_occupied()
                        {
                            self.attach_energy_from_zone(spec, selected_slot as usize, cid, src);
                        } else {
                            let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                            self.push_discard(owner, cid);
                        }
                    }
                    PickDest::SwapSelectedSlotRoot => {
                        let slot = usize::from(selected_slot);
                        if selected_slot != NONE_U8
                            && self.board[slot].is_occupied()
                            && slot_owner(slot) == actor
                        {
                            let old = CardId(self.board[slot].root_card);
                            if spec.simulation_version() == crate::SimulationVersion::V2 {
                                self.transfer_ability_usage(spec, slot, cid);
                            }
                            let row = &mut self.cards[cid.0 as usize];
                            row.zone = Zone::BoardRoot as u8;
                            row.host = slot as u8;
                            row.prev = NONE_U8;
                            row.next = NONE_U8;
                            row.flags = 0;
                            row.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
                            self.board[slot].root_card = cid.0;
                            let old_owner = Seat::from_u8(self.cards[old.0 as usize].owner);
                            self.push_discard(old_owner, old);
                            self.discard_invalid_energy(spec, slot);
                            self.update_bench_limits(spec);
                        } else {
                            let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                            self.push_discard(owner, cid);
                        }
                    }
                    PickDest::AttachToHost => {
                        if let Some(host) = self.resolve_host_slot(&frame_copy) {
                            self.attach_energy_from_zone(spec, host, cid, src);
                        } else {
                            let owner = Seat::from_u8(self.cards[cid.0 as usize].owner);
                            self.push_discard(owner, cid);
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
                            self.await_prompt(actor, PromptKind::VmChooseSlot);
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
    pub(super) fn finish_or_continue_pick(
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
            self.await_prompt(actor, PromptKind::VmChooseCardDef);
        } else {
            self.complete_pick(spec, actor, src, dest, picked);
        }
    }

    /// Finish a `PickFromZone`: record `last_count`, then for `ActorTopDeckOrdered` shuffle a
    /// searched deck before placing the held cards on top (placement happens on resume).
    pub(super) fn complete_pick(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone, dest: PickDest, picked: u8) {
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
        self.run_next_vm_instruction(spec);
    }

    pub(super) fn pick_dest_capacity(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        selected_slot: u8,
        dest: PickDest,
    ) -> u8 {
        match dest {
            PickDest::RevealInHand | PickDest::RevealInHandCountElements | PickDest::ActorHand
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
            PickDest::SwapSelectedSlotRoot => u8::from(
                selected_slot != NONE_U8
                    && self.board[usize::from(selected_slot)].is_occupied()
                    && slot_owner(usize::from(selected_slot)) == actor,
            ),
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

    pub(super) fn pick_card_has_destination(&self, spec: &MatchSpec, dest: PickDest, def: &CardDef) -> bool {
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

    pub(super) fn count_pick_available(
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

    pub(super) fn set_opp_hand_public_reveal(&mut self, actor: Seat, active: bool) {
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
}
