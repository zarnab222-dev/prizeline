//! VM entry points, the main bytecode loop, and its execution helpers.

use super::*;

impl MatchState {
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
                        let atk_ordinal = usize::from((frame_copy.flags[7] & 0x7F).saturating_sub(1));
                        let atk_slot_param = atk_ordinal as u16;
                        let (cant_use_param, cant_use_species_tag) = if kind == HostLockKind::CantUseAttackSlot
                            && let Some(src_card) = self.attack_sources(spec, slot).nth(atk_ordinal / 2)
                        {
                            (
                                (spec.def_of(src_card).species_id << 1) | ((atk_ordinal % 2) as u16),
                                1u8,
                            )
                        } else {
                            (atk_slot_param, 0u8)
                        };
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
                                cant_use_param,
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
                        let effect_flags = if matches!(kind, HostLockKind::PreventDamageAndEffectsFromFilter(_)) {
                            u8::from(VmContext::from_u8(frame_copy.flags[3]) == VmContext::Main)
                        } else if cant_use_species_tag != 0 {
                            2u8
                        } else {
                            0u8
                        };
                        self.push_effect(Effect16 {
                            reserved: [lo,hi,0,0,0],
                            flags: effect_flags,
                            kind: effect as u8,
                            subject_incarnation: self.board[slot].incarnation,
                            source_card: frame_copy.source_card,
                            subject_seat: slot_owner(slot) as u8,
                            expiry_turn: self.header.turn.saturating_add(u16::from(turns_ahead)),
                            expiry_phase: Phase::TurnStartDraw as u8,
                            param,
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
                            let mut cur = self.piles[deck_pile(actor)].head;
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
                        let (mask, cflags) = if split_mode == 1 {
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
                            (reveal_bit_for(actor) | cur_pub, f)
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
                            SlotAction::HealIfRuleBox(amount) => {
                                if spec.def_of(CardId(self.board[slot].root_card)).has_rule_box {
                                    self.reduce_slot_damage(spec, slot, amount);
                                }
                            }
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
                        let allow_copy = usize::from(self.header.frame_len) + 2 <= crate::MAX_FRAMES;
                        let mask=self.printed_attack_mask(spec,actor,host_slot,spec.def_of(CardId(last)),(frame_copy.flags[7] & 0x7F).checked_sub(1), allow_copy);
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
    pub(super) fn queue_vm_deck_shuffle(&mut self, actor: Seat) {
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
    pub(super) fn place_held_on_top_of_deck(&mut self, actor: Seat) {
        while let Some(card) = self.pop_pile_back(reveal_pile(actor)) {
            let mask = self.cards[card.0 as usize].reveal_mask;
            self.push_pile_front(deck_pile(actor), card, Zone::Deck, mask);
        }
    }

    pub(super) fn own_matching_bench<'a>(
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

    pub(super) fn eligible_own_energy(&self, spec: &MatchSpec, basic_only: bool, card: CardId) -> bool {
        self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8
            && (!basic_only || spec.def_of(card).energy_kind == Some(crate::EnergyKind::Basic))
    }

    /// Distinct Tool definitions attached to `slot`, sorted.
    pub(super) fn attached_tool_defs(&self, spec: &MatchSpec, slot: usize, out: &mut [CardDefId; MAX_CARDS]) -> usize {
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

    pub(super) fn find_attached_tool_by_def(&self, spec: &MatchSpec, slot: usize, def_id: CardDefId) -> Option<CardId> {
        self.attachments(slot).find(|&c| {
            self.cards[c.0 as usize].zone == Zone::AttachedTool as u8 && spec.def_id_of(c) == def_id
        })
    }

    /// Legal destination for a moved counter. Protection on the destination does not
    /// remove it as a choice; it only prevents the placement (see `opp_counter_placed`).
    pub(super) fn opp_counter_dst_ok(&self, actor: Seat, src: usize, dst: usize) -> bool {
        dst != src && slot_owner(dst) == actor.opponent() && self.board[dst].is_occupied()
    }

    /// Whether a counter moved onto `dst` is actually placed there.
    pub(super) fn opp_counter_placed(&self, spec: &MatchSpec, dst: usize) -> bool {
        !self.vm_effect_blocked(spec, dst)
            && (is_active_slot(dst) || !self.stadium_blocks_bench_counters(spec))
    }

    pub(super) fn counter_movement_blocked(&self, spec: &MatchSpec) -> bool {
        (0..self.board.len())
            .any(|s| self.root_effects(spec, s, |p| p == crate::PassiveEffect::BlockDamageCounterMovement).next().is_some())
    }

    /// Stage-1 slot choice eligibility for the repeated discard / counter-move loops.
    pub(super) fn vm_loop_slot_eligible(&self, spec: &MatchSpec, ins: Instr, actor: Seat, slot: usize) -> bool {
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
    pub(super) fn continue_vm_loop(&mut self, spec: &MatchSpec, ins: Instr, actor: Seat, max: u8) {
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
    pub(super) fn continue_vm_loop_done(&mut self, spec: &MatchSpec) {
        self.clear_stale_ko_markers(spec);
        let top = self.top_frame_mut().expect("vm frame");
        top.flags[2] = top.flags[4];
        self.advance_vm_pc();
        self.run_vm_loop(spec);
    }

    pub(super) fn discard_attached(&mut self, spec: &MatchSpec, slot: usize, card: CardId) {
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

    pub(super) fn prompt_vm(&mut self, actor: Seat, prompt: PromptKind, stage: u8) {
        self.top_frame_mut().expect("vm frame").stage = stage;
        self.header.chooser = actor as u8;
        self.header.prompt_kind = prompt as u8;
        self.header.phase = Phase::AwaitPrompt as u8;
    }

    pub(super) fn can_devolve(&self, spec: &MatchSpec, slot: usize, elem: Option<Element>) -> bool {
        self.board[slot].is_occupied()
            && self.board[slot].evo_head != NONE_U8
            && elem.is_none_or(|e| spec.def_of(CardId(self.board[slot].root_card)).element == e)
    }

    pub(super) fn energy_move_source(&self, spec: &MatchSpec, ins: Instr, slot: usize) -> bool {
        let host = self.top_frame().and_then(|f| self.resolve_host_slot(f));
        self.energy_move_source_with_host(spec, ins, slot, self.vm_source_species(spec), host)
    }

    pub(super) fn energy_move_source_with_host(
        &self,
        spec: &MatchSpec,
        ins: Instr,
        slot: usize,
        source_species: Option<u16>,
        host_slot: Option<usize>,
    ) -> bool {
        !matches!(ins, Instr::MoveEnergyBetween { src, .. } if !self.slot_matches_board_filter_host(spec, slot, src, source_species, host_slot))
            && (ins != Instr::MoveOppActiveEnergyToBench || is_active_slot(slot))
            && !self.vm_effect_blocked(spec, slot)
            && self
                .attachments(slot)
                .any(|c| self.energy_can_move_with_host(spec, ins, slot, c, source_species, host_slot))
    }

    pub(super) fn energy_move_dest(&self, spec: &MatchSpec, ins: Instr, src: usize, dst: usize) -> bool {
        let host = self.top_frame().and_then(|f| self.resolve_host_slot(f));
        self.energy_move_dest_with_host(spec, ins, src, dst, self.vm_source_species(spec), host)
    }

    pub(super) fn energy_move_dest_with_host(
        &self,
        spec: &MatchSpec,
        ins: Instr,
        src: usize,
        dst: usize,
        source_species: Option<u16>,
        host_slot: Option<usize>,
    ) -> bool {
        src != dst
            && self.board[dst].is_occupied()
            && !matches!(ins, Instr::MoveEnergyBetween { dst: filter, .. } if !self.slot_matches_board_filter_host(spec, dst, filter, source_species, host_slot))
            && (!matches!(
                ins,
                Instr::MoveHostEnergyToBench { .. } | Instr::MoveOppActiveEnergyToBench
            ) || !is_active_slot(dst))
            && (matches!(
                ins,
                Instr::MoveOppEnergyBetweenOppSlots | Instr::MoveOppActiveEnergyToBench
            ) || !self.vm_effect_blocked(spec, dst))
    }

    pub(super) fn energy_can_move(&self, spec: &MatchSpec, ins: Instr, slot: usize, card: CardId) -> bool {
        let host = self.top_frame().and_then(|f| self.resolve_host_slot(f));
        self.energy_can_move_with_host(spec, ins, slot, card, self.vm_source_species(spec), host)
    }

    pub(super) fn energy_can_move_with_host(
        &self,
        spec: &MatchSpec,
        ins: Instr,
        slot: usize,
        card: CardId,
        source_species: Option<u16>,
        host_slot: Option<usize>,
    ) -> bool {
        let rem_ok = match ins {
            Instr::MoveEnergyBetween { max, .. } => {
                let already = self
                    .top_frame()
                    .filter(|f| {
                        f.resume_tag == ResumeTag::VmExec as u8
                            && matches!(
                                spec.program(ProgramId(f.program_id)).instrs.get(f.pc as usize),
                                Some(Instr::MoveEnergyBetween { .. })
                            )
                    })
                    .map_or(0, |f| f.flags[6]);
                already == 0 || self.energy_units(spec, slot, card).1.max(1) <= max.saturating_sub(already)
            }
            _ => true,
        };
        rem_ok
            && self.cards[card.0 as usize].zone == Zone::AttachedEnergy as u8
            && match ins {
                Instr::MoveAttachedEnergy { basic_only: true } | Instr::MoveHostEnergyToBench { basic_only: true } =>
                    spec.def_of(card).energy_kind == Some(crate::EnergyKind::Basic),
                Instr::MoveEnergyBetween { energy, .. } => self.host_energy_matches_filter(spec,slot,card,energy),
                Instr::MoveAttachedEnergyFiltered { element } =>
                    self.energy_provides_element(spec, slot, card, element),
                _ => true,
            }
            && seat_slot_range(slot_owner(slot))
                .any(|dst| self.energy_move_dest_with_host(spec, ins, slot, dst, source_species, host_slot))
    }

    pub(super) fn vm_effect_blocked(&self, spec: &MatchSpec, slot: usize) -> bool {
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

    pub(super) fn damage_scale(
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

    pub(super) fn await_vm_damage(&mut self) -> bool {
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

    pub(super) fn place_vm_counters(&mut self, spec: &MatchSpec, slot: usize, count: u8) {
        if self.board[slot].is_occupied()
            && !self.vm_effect_blocked(spec, slot)
            && (is_active_slot(slot) || !self.stadium_blocks_bench_counters(spec))
        {
            self.add_slot_damage(spec, slot, u16::from(count) * 10);
        }
    }
}
