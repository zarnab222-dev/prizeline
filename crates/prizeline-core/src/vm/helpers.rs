//! Search, copy, energy-move, and group-selection helpers shared by the loop and prompt handlers.

use super::*;

impl MatchState {
    /// Return (total discarded, matching cards) after moving the cards publicly.
    pub(super) fn discard_deck_top(
        &mut self,
        spec: &MatchSpec,
        owner: Seat,
        count: u8,
        filter: Option<CardFilter>,
    ) -> (u8, u8) {
        let mut discarded = 0;
        let mut matched = 0;
        for _ in 0..count {
            let Some(card) = self.pop_pile_front(deck_pile(owner)) else {
                break;
            };
            self.on_public_deck_pop_positional(spec, owner, card);
            self.push_discard(owner, card);
            discarded += 1;
            if filter.is_none_or(|f| {
                spec.def_of(card).matches_in(spec, f, self.vm_source_species(spec))
            }) {
                matched += 1;
            }
        }
        (discarded, matched)
    }

    /// No other effect runs between the discard and this prompt. Its suffix
    /// includes only the cards just moved, even when the deck ran short.
    pub(super) fn recent_discards(&self, actor: Seat, count: u8) -> impl Iterator<Item = CardId> + '_ {
        let mut next = self.piles[discard_pile(actor)].tail;
        std::iter::from_fn(move || {
            if next == NONE_U8 {
                return None;
            }
            let card = CardId(next);
            next = self.cards[usize::from(next)].prev;
            Some(card)
        })
        .take(usize::from(count))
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

    pub(super) fn finish_top_deck_pick(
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
                    self.push_discard(actor, card);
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
            let cur_pub = self.cards[card.0 as usize].reveal_mask & REVEAL_PUBLIC;
            self.cards[card.0 as usize].flags = 0;
            self.push_pile_back(
                deck_pile(actor),
                card,
                Zone::Deck,
                reveal_bit_for(actor) | crate::state::REVEAL_OWNER_KNOWN_NOT_PRIZE | cur_pub,
            );
            self.run_next_vm_instruction(spec);
        } else if rest_dest == TopDeckRest::ShuffleToBottom && moved_to_buf > 1 {
            let top = self.top_frame_mut().expect("vm frame");
            top.flags[4] = actor as u8;
            top.stage = 1;
            self.await_chance(ChanceKind::ShuffleHandToBottom, 1);
        } else {
            self.run_next_vm_instruction(spec);
        }
    }

    pub(super) fn copyable_attack_mask(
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
            false,
        )
    }

    pub(super) fn printed_attack_mask(
        &self,
        spec: &MatchSpec,
        actor: Seat,
        host_slot: Option<usize>,
        def: &CardDef,
        attack_idx: Option<u8>,
        allow_copy_attacks: bool,
    ) -> u8 {
        let mut mask = 0u8;
        for (idx, atk) in def.attacks.into_iter().enumerate() {
            let Some(atk) = atk else { continue };
            let ok = match atk.program {
                Some(pid) => {
                    let locked = host_slot.is_some_and(|s| {
                        self.board[s].is_occupied()
                            && self.effects[..self.header.effect_len as usize].iter().any(|e| {
                                e.kind == crate::EffectKind::CantUseAttackSlot as u8
                                    && (e.flags & 2) != 0
                                    && e.subject_incarnation == self.board[s].incarnation
                                    && e.param == pid.0
                            })
                    });
                    !locked
                        && (allow_copy_attacks
                            || !spec.program(pid).instrs.iter().any(|i| {
                                matches!(
                                    i,
                                    Instr::CopyLastDiscardedAttack { .. }
                                        | Instr::CopyBenchAttack { .. }
                                        | Instr::CopyOppAttack { .. }
                                        | Instr::CopyOppActiveAttackIfTera
                                )
                            }))
                        && self.eval_attack_program_preconditions_inner(
                            spec, actor, host_slot, None, pid, attack_idx, true,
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

    pub(super) fn execute_copied_attack(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        src_slot: usize,
        idx: usize,
    ) {
        let src_card = self.board[src_slot].root_card;
        self.execute_copied_definition(
            spec,
            actor,
            spec.def_id_of(CardId(src_card)),
            src_card,
            idx,
        );
    }

    pub(super) fn execute_copied_definition(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        def: CardDefId,
        source_card: u8,
        idx: usize,
    ) {
        let atk = spec.def(def).attacks[idx].expect("copied attack");
        let caller = *self.top_frame().expect("caller vm frame");
        self.advance_vm_pc();
        if let Some(pid) = atk.program {
            let host = self.resolve_host_slot(&caller);
            let attack_idx = (caller.flags[7] & 0x7F).checked_sub(1);
            if !self.eval_attack_program_preconditions(spec, actor, host, None, pid, attack_idx) {
                self.run_vm_loop(spec);
                return;
            }
            let context = VmContext::from_u8(caller.flags[3]);
            self.push_vm_program(
                spec,
                pid,
                actor,
                caller.flags[0],
                caller.flags[1],
                caller.actor_incarnation,
                source_card,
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

    pub(super) fn can_supply_host(&self, spec: &MatchSpec, source: usize, dest: usize) -> bool {
        source != dest && self.slot_has_attached_energy(spec, source, false)
    }

    pub(super) fn continue_move_own_energy_to_host(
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
        self.run_next_vm_instruction(spec);
    }

    pub(super) fn host_energy_matches_filter(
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

    pub(super) fn count_host_matching_energy_cards(
        &self,
        spec: &MatchSpec,
        host: usize,
        filter: CardFilter,
    ) -> u8 {
        self.attachments(host)
            .filter(|&c| self.host_energy_matches_filter(spec, host, c, filter))
            .count() as u8
    }

    pub(super) fn distinct_host_matching_energy_defs(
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

    pub(super) fn loop_discard_defs(
        &self, spec: &MatchSpec, instr: Instr, slot: usize, out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        if matches!(instr, Instr::DiscardTools { .. }) {
            self.attached_tool_defs(spec, slot, out)
        } else {
            self.distinct_host_matching_energy_defs(spec, slot, board_energy_filter(instr), out)
        }
    }

    pub(super) fn find_host_matching_energy_by_def(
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

    pub(super) fn move_host_energy_card(&mut self, spec: &MatchSpec, host: usize, card: CardId, to_hand: bool, to_deck: bool) {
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

    pub(super) fn queue_next_moved_energy_shuffle(&mut self, owner_mask: u16) -> bool {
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

    pub(super) fn move_all_host_matching_energy(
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

    pub(super) fn pile_has_matching(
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

    pub(super) fn selection_copy(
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

    pub(super) fn take_public_search_result(&mut self, spec: &MatchSpec, actor: Seat, def_id: CardDefId) -> CardId {
        let card = self.deck_search_copy(spec, actor, def_id);
        self.on_public_deck_pop(spec, actor, card);
        self.remove_from_pile(deck_pile(actor), card);
        self.record_public_event(PUB_EVENT_SEARCH_REVEAL, actor, def_id);
        card
    }

    pub(super) fn begin_next_host_search(&mut self, actor: Seat) {
        let f = self.top_frame_mut().expect("selection frame");
        f.flags[6] += 1;
        f.flags[1] = seat_slot_range(actor).find(|&s| f.target_picks(s - active_slot(actor)) == f.flags[6])
            .expect("a committed host remains") as u8;
        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 2);
    }

    pub(super) fn finish_distinct_attach(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone) {
        let attached = self.top_frame().expect("vm frame").flags[4];
        self.top_frame_mut().expect("vm frame").flags[2] = attached;
        if src == PickZone::Deck && self.piles[deck_pile(actor)].len > 0 {
            self.queue_vm_deck_shuffle(actor);
            return;
        }
        self.run_next_vm_instruction(spec);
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

    pub(super) fn finish_revealed_bench(&mut self, owner: Seat) {
        while let Some(card) = self.pop_pile_front(reveal_pile(owner)) {
            self.push_pile_back(deck_pile(owner), card, Zone::Deck, REVEAL_PUBLIC);
        }
        let f = self.top_frame_mut().unwrap();
        f.flags[2] = f.flags[4];
        self.queue_vm_deck_shuffle(owner);
    }

    pub(super) fn begin_group_selection(&mut self, actor: Seat, rounds: u8) {
        self.push_selection(actor, ResumeTag::PrivateSelection);
        self.top_frame_mut().unwrap().flags[4..7].copy_from_slice(&[0, 0, rounds]);
        self.prompt_vm(actor, PromptKind::VmChooseCardDef, 1);
    }

    pub(super) fn push_selection(&mut self, actor: Seat, tag: ResumeTag) {
        let vm = self.pop_frame().unwrap();
        self.push_frame(Frame32 {
            resume_tag: tag as u8,
            actor_seat: actor as u8,
            ..Frame32::default()
        });
        self.push_frame(vm);
    }

    pub(super) fn group_selection(&self) -> Option<&Frame32> {
        // A prevention or survival flip temporarily sits above the VM.
        let depth = 2 + usize::from(self.pending_damage());
        let index = usize::from(self.header.frame_len).checked_sub(depth)?;
        let frame = &self.frames[index];
        matches!(
            ResumeTag::from_u8(frame.resume_tag),
            ResumeTag::PrivateSelection | ResumeTag::AttackPayment
        ).then_some(frame)
    }

    pub(crate) fn group_cards(&self, viewer: Seat) -> impl Iterator<Item = CardId> + '_ {
        let group = self.group_selection().filter(|g| {
            g.resume_tag == ResumeTag::AttackPayment as u8
                || g.actor_seat == viewer as u8
                || self.prompt_kind() == PromptKind::VmChooseSlot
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
            && self.group_selection().is_some_and(|g| g.resume_tag == ResumeTag::PrivateSelection as u8)
    }

    pub(super) fn group_has_host(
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
    pub(super) fn group_selection_actions(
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

    pub(super) fn commit_group_pick(&mut self, spec: &MatchSpec, actor: Seat, src: PickZone, action: Action) {
        if let Action::ChooseCardDef { def_id } = action {
            let card = self.selection_copy(spec, actor, src, def_id);
            self.frames[usize::from(self.header.frame_len) - 2].set_pending(card, true);
            self.top_frame_mut().unwrap().flags[4] += 1;
        }
        self.top_frame_mut().unwrap().flags[5] += 1;
    }

    pub(super) fn take_group_selection(&mut self) -> Frame32 {
        let vm = self.pop_frame().unwrap();
        let held = self.pop_frame().unwrap();
        debug_assert!(matches!(
            ResumeTag::from_u8(held.resume_tag),
            ResumeTag::PrivateSelection | ResumeTag::AttackPayment
        ));
        self.push_frame(vm);
        held
    }

    pub(super) fn finish_group_selection(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        src: PickZone,
        dest: PickDest,
    ) {
        let count = self.top_frame().unwrap().flags[4];
        let held = *self.group_selection().unwrap();
        let mut chosen: Vec<_> = (0..self.header.card_count)
            .map(CardId)
            .filter(|&c| held.is_pending(c))
            .collect();
        chosen.sort_by_key(|&c| spec.def_id_of(c));
        // Only the committed group contributes. Cards revealed by earlier effects stay out.
        self.top_frame_mut().unwrap().flags[2] = if dest == PickDest::RevealInHandCountElements {
            let mask = chosen.iter().fold(0u16, |elements, &card| {
                elements | (1 << spec.def_of(card).element as u8)
            });
            mask.count_ones() as u8
        } else {
            count
        };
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
                self.reveal_in_hand(spec, actor, card);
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
            self.run_next_vm_instruction(spec);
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
}
