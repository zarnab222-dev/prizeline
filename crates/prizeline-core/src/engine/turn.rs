//! Setup, turn start and draw, end-of-turn effects, checkup, and turn handoff.

use super::*;

impl MatchState {
    // --- Internal execution helpers ---

    pub(super) fn deal_opening_hand(&mut self, spec: &MatchSpec, seat: Seat) {
        let hand_size = spec.format.opening_hand_size as usize;
        loop {
            self.shuffle_pile(deck_pile(seat), Zone::Deck, RngDomain::SetupShuffle);
            let mut has_basic = false;
            for _ in 0..hand_size {
                if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
                    if spec.def_of(cid).can_start_active() {
                        has_basic = true;
                    }
                    self.push_pile_back(hand_pile(seat), cid, Zone::Hand, reveal_bit_for(seat));
                }
            }
            if has_basic {
                break;
            }
            self.return_mulligan_hand(spec, seat);
        }
    }

    pub(super) fn return_mulligan_hand(&mut self, spec: &MatchSpec, seat: Seat) {
        self.header.mulligan_count[seat as usize] =
            self.header.mulligan_count[seat as usize].saturating_add(1);
        while let Some(cid) = self.pop_pile_front(hand_pile(seat)) {
            self.record_public_event(PUB_EVENT_MULLIGAN_REVEAL, seat, spec.def_id_of(cid));
            self.push_pile_back(deck_pile(seat), cid, Zone::Deck, 0);
        }
    }

    /// Deal prizes and, if net mulligans > 0, prompt the opponent for optional
    /// bonus draws (returning `true` if suspended at a mulligan prompt).
    pub(super) fn deal_prizes_and_maybe_prompt_mulligan(&mut self, spec: &MatchSpec) -> bool {
        let prizes = spec.format.prizes_per_seat as usize;
        for seat in [Seat::P0, Seat::P1] {
            for _ in 0..prizes {
                if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
                    self.push_pile_back(prize_pile(seat), cid, Zone::Prizes, 0);
                }
            }
        }
        self.scratch[crate::state::DECK_MULTISET_KNOWN] = 0;
        let m0 = self.header.mulligan_count[0];
        let m1 = self.header.mulligan_count[1];
        if m0 != m1 {
            let (beneficiary, diff) = if m0 > m1 {
                (Seat::P1, m0 - m1)
            } else {
                (Seat::P0, m1 - m0)
            };
            let max_draw = diff.min(self.piles[deck_pile(beneficiary)].len);
            if max_draw > 0 {
                self.header.mulligan_draws_pending = max_draw;
                self.header.chooser = beneficiary as u8;
                self.header.prompt_kind = PromptKind::ChooseMulliganDrawCount as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
                return true;
            }
        }
        false
    }

    pub(super) fn finish_setup_into_turn_one(&mut self) {
        // Joint simultaneous reveal of all setup Active + Bench placements!
        self.reveal_all_board_slots();
        self.header.turn = 1;
        self.header.active_seat = self.header.first_seat;
        self.header.chooser = self.header.first_seat;
        self.header.phase = Phase::TurnStartDraw as u8;
    }

    pub(super) fn start_turn_and_draw(&mut self, spec: &MatchSpec) {
        let seat = self.active_seat();
        let turn = self.header.turn;
        self.expire_effects(turn, Phase::TurnStartDraw);

        let keep_ko = self.header.flags[seat as usize]
            & (SEAT_FLAG_KO_DURING_OPP_LAST_TURN | PRIZE_REDUCTION_USED);
        self.header.flags[seat as usize] = keep_ko;
        self.ability_group_used[seat as usize] = 0;
        for slot_idx in seat_slot_range(seat) {
            self.board[slot_idx].ability_used_mask = 0;
            self.board[slot_idx].flags &= !(crate::state::SLOT_CANT_EVOLVE_THIS_TURN
                | crate::state::SLOT_EVOLVED_THIS_TURN);
        }

        if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
            let keep_pub = self.deterministic_deck_pop_public(seat, cid);
            self.on_private_deck_pop_with_spec(Some(spec), seat, cid);
            self.push_pile_back(
                hand_pile(seat),
                cid,
                Zone::Hand,
                reveal_bit_for(seat) | keep_pub,
            );
            self.header.phase = Phase::Main as u8;
            self.header.chooser = seat as u8;
            self.header.prompt_kind = PromptKind::MainAction as u8;
        } else {
            self.set_terminal(MatchOutcome::Winner(seat.opponent()));
        }
    }

    #[cfg(test)]
    pub(crate) fn draw_cards(&mut self, seat: Seat, count: usize) -> usize {
        self.draw_cards_with_spec(None, seat, count)
    }

    pub(crate) fn draw_cards_with_spec(
        &mut self,
        spec: Option<&MatchSpec>,
        seat: Seat,
        count: usize,
    ) -> usize {
        let mut drawn = 0usize;
        for _ in 0..count {
            if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
                let keep_pub = self.deterministic_deck_pop_public(seat, cid);
                self.on_private_deck_pop_with_spec(spec, seat, cid);
                self.push_pile_back(
                    hand_pile(seat),
                    cid,
                    Zone::Hand,
                    reveal_bit_for(seat) | keep_pub,
                );
                drawn += 1;
            } else {
                break;
            }
        }
        drawn
    }

    /// Official between-turns Checkup sequence:
    /// 0: Poison (+10 to each Poisoned Active)
    /// 1: Burn (+20 + coin flip to cure, per Burned Active)
    /// 2: Asleep (coin flip to wake, per Asleep Active)
    /// 3: Paralyzed (auto-clears on ending active seat's Active)
    /// 4: Checkup KO resolution -> advance turn
    pub(super) fn begin_end_effects(&mut self, spec: &MatchSpec) -> bool {
        let owner = self.active_seat();
        let mut triggers = Frame32 {
            resume_tag: ResumeTag::EndTriggerSet as u8,
            ..Frame32::default()
        };
        let mut discards = Frame32 {
            resume_tag: ResumeTag::EndDiscardSet as u8,
            ..Frame32::default()
        };
        let mut any_trigger = false;
        for slot in seat_slot_range(owner) {
            if !self.board[slot].is_occupied() {
                continue;
            }
            for card in
                std::iter::once(CardId(self.board[slot].root_card)).chain(self.attachments(slot))
            {
                let row = self.cards[card.0 as usize];
                let def = spec.def_of(card);
                if row.zone == Zone::AttachedEnergy as u8
                    && def.energy_provision
                        == crate::spec::EnergyProvision::EvolutionTripleColorlessEndOfTurnDiscard
                {
                    discards.set_pending(card, true);
                }
                if let Some(trigger) = def.trigger
                    && trigger.kind == crate::TriggerKind::OnOwnerEndOfTurn
                    && (row.zone != Zone::BoardRoot as u8 || !self.abilities_locked(spec, slot))
                    && (row.zone != Zone::AttachedTool as u8
                        || !self.stadium_has(spec, PassiveEffect::DisableAllToolsStadium))
                {
                    triggers.set_pending(card, true);
                    any_trigger = true;
                }
            }
        }
        if !any_trigger {
            self.discard_end_of_turn_energy(spec, owner);
            return false;
        }
        self.push_frame(triggers);
        self.push_frame(discards);
        self.continue_end_effects(spec);
        true
    }

    pub(super) fn collect_end_effects(&self, spec: &MatchSpec, actions: &mut ActionList) {
        let depth = usize::from(self.header.frame_len);
        for slot in seat_slot_range(self.active_seat()) {
            if !self.board[slot].is_occupied() {
                continue;
            }
            for card in
                std::iter::once(CardId(self.board[slot].root_card)).chain(self.attachments(slot))
            {
                for (offset, discard) in [(2, false), (1, true)] {
                    if self.frames[depth - offset].is_pending(card) {
                        actions.push(Action::ResolveEndEffect {
                            slot: slot as u8,
                            def_id: spec.def_id_of(card),
                            discard,
                        });
                    }
                }
            }
        }
        actions.canonicalize();
    }

    pub(crate) fn continue_end_effects(&mut self, spec: &MatchSpec) {
        self.header.chooser = self.header.active_seat;
        let mut actions = ActionList::new();
        self.collect_end_effects(spec, &mut actions);
        match actions.as_slice() {
            [] => {
                self.pop_frame();
                self.pop_frame();
                self.header.checkup_stage = 7;
                self.header.phase = Phase::Checkup as u8;
                self.header.prompt_kind = PromptKind::None as u8;
            }
            [only] => self.resolve_end_effect(spec, *only),
            _ => {
                self.header.prompt_kind = PromptKind::ChooseEndEffect as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
            }
        }
    }

    pub(super) fn resolve_end_effect(&mut self, spec: &MatchSpec, action: Action) {
        let Action::ResolveEndEffect {
            slot,
            def_id,
            discard,
        } = action
        else {
            unreachable!()
        };
        let index = usize::from(self.header.frame_len) - if discard { 1 } else { 2 };
        let source = std::iter::once(CardId(self.board[slot as usize].root_card))
            .chain(self.attachments(slot as usize))
            .find(|&card| spec.def_id_of(card) == def_id && self.frames[index].is_pending(card))
            .unwrap();
        self.frames[index].set_pending(source, false);
        if discard {
            self.detach_card_from_slot(slot as usize, source);
            let owner = Seat::from_u8(self.cards[source.0 as usize].owner);
            self.push_pile_back(
                discard_pile(owner),
                source,
                Zone::Discard,
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
            );
        } else {
            self.queue_card_trigger(
                self.active_seat(),
                slot,
                source.0,
                self.board[slot as usize].incarnation,
            );
        }
        self.finish_vm_or_triggers(spec, VmContext::EndTurn);
    }

    pub(super) fn run_checkup(&mut self, spec: &MatchSpec) {
        let act_seat = self.active_seat();
        let order = [act_seat, act_seat.opponent()];

        loop {
            match self.header.checkup_stage {
                0 => {
                    if self.begin_end_effects(spec) { return; }
                    self.header.checkup_stage = 7;
                }
                7 => {
                    for seat in order {
                        let slot = active_slot(seat);
                        if self.board[slot].is_occupied()
                            && (self.board[slot].special_conditions & COND_POISONED) != 0
                        {
                            let extra:u16 = self.root_effects(spec,active_slot(seat.opponent()),|p|matches!(p,PassiveEffect::ExtraPoisonCheckupWhileActive{..})).map(|p|match p {
                                PassiveEffect::ExtraPoisonCheckupWhileActive { counters } => u16::from(counters),
                                _ => 0,
                            }).sum();
                            self.add_slot_damage(spec, slot, 10 * (1 + extra));
                        }
                    }
                    self.header.checkup_stage = 1;
                }
                1 => {
                    // Burn on ending active seat.
                    self.header.checkup_stage = 2;
                    let slot = active_slot(order[0]);
                    if self.board[slot].is_occupied()
                        && (self.board[slot].special_conditions & COND_BURNED) != 0
                    {
                        self.add_slot_damage(spec, slot, 20);
                        self.queue_checkup_flip(order[0], slot as u8, ChanceKind::CheckupBurnFlip);
                        return;
                    }
                }
                2 => {
                    // Burn on opponent active seat.
                    self.header.checkup_stage = 3;
                    let slot = active_slot(order[1]);
                    if self.board[slot].is_occupied()
                        && (self.board[slot].special_conditions & COND_BURNED) != 0
                    {
                        self.add_slot_damage(spec, slot, 20);
                        self.queue_checkup_flip(order[1], slot as u8, ChanceKind::CheckupBurnFlip);
                        return;
                    }
                }
                3 => {
                    // Asleep on ending active seat.
                    self.header.checkup_stage = 4;
                    let slot = active_slot(order[0]);
                    if self.board[slot].is_occupied()
                        && (self.board[slot].special_conditions & COND_ASLEEP) != 0
                    {
                        self.queue_checkup_flip(order[0], slot as u8, ChanceKind::CheckupSleepFlip);
                        return;
                    }
                }
                4 => {
                    // Asleep on opponent active seat.
                    self.header.checkup_stage = 5;
                    let slot = active_slot(order[1]);
                    if self.board[slot].is_occupied()
                        && (self.board[slot].special_conditions & COND_ASLEEP) != 0
                    {
                        self.queue_checkup_flip(order[1], slot as u8, ChanceKind::CheckupSleepFlip);
                        return;
                    }
                }
                5 => {
                    let act_slot = active_slot(act_seat);
                    if self.board[act_slot].is_occupied() {
                        self.board[act_slot].special_conditions &= !COND_PARALYZED;
                    }
                    for source in 0..self.board.len() {
                        let counters:u16=self.root_effects(spec,source,|p|matches!(p,PassiveEffect::CheckupPlaceCountersOnAbilities{..})).map(|p|match p { PassiveEffect::CheckupPlaceCountersOnAbilities{counters}=>u16::from(counters),_=>0 }).sum();
                        if counters==0 {continue;}
                        let species = spec.def_of(CardId(self.board[source].root_card)).species_id;
                        for target in 0..self.board.len() {
                            if self.board[target].is_occupied() && self.has_ability(spec, target)
                                && spec.def_of(CardId(self.board[target].root_card)).species_id != species
                                && (slot_owner(source) == slot_owner(target)
                                    || !(self.ability_effect_shield(spec, target)
                                        || !is_active_slot(target) && self.stadium_blocks_bench_counters(spec)))
                            {
                                self.add_slot_damage(spec, target, 10 * counters);
                            }
                        }
                    }
                    self.header.checkup_stage = 6;
                }
                _ => {
                    self.header.checkup_stage = 0;
                    if self.resolve_knockouts(spec, KoWindow::Checkup, ResumeTag::AfterCheckupPromote)
                    {
                        return;
                    }
                    self.advance_to_next_turn();
                    return;
                }
            }
        }
    }

    pub(super) fn queue_checkup_flip(&mut self, seat: Seat, slot: u8, kind: ChanceKind) {
        let mut frame = Frame32 {
            actor_seat: seat as u8,
            ..Frame32::default()
        };
        frame.flags[0] = slot;
        self.push_frame(frame);
        self.header.phase = Phase::AwaitChance as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = kind as u8;
        self.header.chance_outcomes = 2;
    }

    pub(crate) fn finish_attack_to_checkup_or_second_attack(&mut self, spec: &MatchSpec) {
        if self.header.end_turn_after_effect {
            self.end_main_turn();
            return;
        }
        let seat = self.active_seat();
        let act = active_slot(seat);
        let recorded_inc = u16::from_le_bytes([
            self.scratch[crate::state::SECOND_ATTACK_INC_LO],
            self.scratch[crate::state::SECOND_ATTACK_INC_HI],
        ]);
        if self.scratch[crate::state::SECOND_ATTACK_STATE] == 0
            && self.stadium_has(spec, PassiveEffect::ClearAndPreventConditionsWithEnergyStadium)
            && self.board[act].is_occupied()
            && self.board[act].incarnation == recorded_inc
            && self.root_effects(spec, act, |p| p == PassiveEffect::AllowSecondAttackWhileConditionShieldStadium).next().is_some()
        {
            let mut attacks = ActionList::new();
            self.collect_legal_attacks(spec, seat, &mut attacks);
            if attacks
                .as_slice()
                .iter()
                .any(|a| matches!(a, Action::Attack { attack_idx } if *attack_idx < 2))
            {
                self.scratch[crate::state::SECOND_ATTACK_STATE] = 1;
                self.header.phase = Phase::Main as u8;
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::MainAction as u8;
                return;
            }
        }
        self.scratch[crate::state::SECOND_ATTACK_STATE] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_LO] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_HI] = 0;
        self.header.checkup_stage = 0;
        self.header.phase = Phase::Checkup as u8;
    }

    pub(super) fn advance_to_next_turn(&mut self) {
        self.scratch[crate::state::SECOND_ATTACK_STATE] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_LO] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_HI] = 0;
        let ending_seat = self.active_seat();
        let next_seat = ending_seat.opponent();

        // Roll KO_BY_OPP_THIS_TURN on `next_seat` into `KO_DURING_OPP_LAST_TURN`.
        let opp_kod = (self.header.flags[next_seat as usize] & SEAT_FLAG_KO_BY_OPP_THIS_TURN) != 0;
        self.header.flags[next_seat as usize] &=
            !(SEAT_FLAG_KO_BY_OPP_THIS_TURN | SEAT_FLAG_KO_DURING_OPP_LAST_TURN);
        if opp_kod {
            self.header.flags[next_seat as usize] |= SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        }
        self.header.ko_by_attack[ending_seat as usize] = false;
        self.ko_traits[ending_seat as usize] = 0;
        self.ko_attack_traits[ending_seat as usize] = 0;
        // Always clear ending seat's flags so self-KOs can never leak across turns.
        self.header.flags[ending_seat as usize] &=
            !(SEAT_FLAG_KO_BY_OPP_THIS_TURN | SEAT_FLAG_KO_DURING_OPP_LAST_TURN);

        if self.header.turn_limit > 0 && self.header.turn >= self.header.turn_limit {
            self.set_terminal(MatchOutcome::Draw);
            return;
        }
        self.set_played_supporter_traits(0);
        for slot in &mut self.board {
            slot.flags &= !(crate::state::SLOT_CANT_EVOLVE_THIS_TURN
                | crate::state::SLOT_EVOLVED_THIS_TURN
                | crate::state::SLOT_MOVED_TO_ACTIVE);
        }
        self.header.turn = self.header.turn.saturating_add(1);
        self.header.active_seat = next_seat as u8;
        self.header.chooser = next_seat as u8;
        self.header.phase = Phase::TurnStartDraw as u8;
    }

    pub(crate) fn set_terminal(&mut self, outcome: MatchOutcome) {
        self.header.outcome = match outcome {
            MatchOutcome::Winner(Seat::P0) => 1,
            MatchOutcome::Winner(Seat::P1) => 2,
            MatchOutcome::Draw => 3,
            MatchOutcome::SuddenDeathTiebreak => 4,
        };
        self.header.phase = Phase::Terminal as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = ChanceKind::None as u8;
    }
}
