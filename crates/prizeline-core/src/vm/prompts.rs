//! VM prompt answers and chance resumption.

use super::*;

impl MatchState {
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
                    let mut moved_units = 1u8;
                    let mut discarded_invalid = false;
                    if opp_move || !self.vm_effect_blocked(spec, slot as usize) {
                        let card = self
                            .find_attached_energy_by_def(spec, src, CardDefId(frame_copy.regs[0]))
                            .expect("chosen energy");
                        moved_units = self.energy_units(spec, src, card).1.max(1);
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
                            discarded_invalid = self.cards[card.0 as usize].zone == Zone::Discard as u8;
                        }
                    }
                    if let Instr::MoveEnergyBetween { max, .. } = ins {
                        let done = frame_copy.flags[6].saturating_add(moved_units);
                        self.top_frame_mut().unwrap().flags[6] = done;
                        self.top_frame_mut().unwrap().flags[2] = done;
                        if !discarded_invalid
                            && done < max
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
                            } else if sole_card {
                                (reveal_bit_for(actor) | (old_mask & REVEAL_PUBLIC), 0u8)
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
                    } else if sole_card {
                        (reveal_bit_for(actor) | (old_mask & REVEAL_PUBLIC), 0u8)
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
                    if matches!(ins, Instr::SwitchActive { seat: RelSeat::Actor }) {
                        self.top_frame_mut().expect("vm frame").flags[1] = slot;
                    }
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
                    let is_opp_known = opp_known_card[cid.0 as usize];
                    let mut out_mask = crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE;
                    let out_flags = if buf_len == 1 {
                        out_mask |= reveal_bit_for(target);
                        if is_opp_known || (cur_mask & REVEAL_PUBLIC) != 0 {
                            out_mask |= REVEAL_PUBLIC;
                        }
                        0u8
                    } else if all_known_to_opp {
                        gid | crate::state::BOTTOM_GROUP_PUBLIC
                    } else if is_opp_known {
                        gid | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC
                    } else {
                        gid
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
}
