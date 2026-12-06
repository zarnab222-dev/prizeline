//! Action and chance application: main-phase actions, engine prompt answers, and simple trainer effects.

use super::*;

impl MatchState {
    /// Validate and apply a player `Action` at a `Decision` point.
    pub fn apply_action(&mut self, spec: &MatchSpec, action: Action) -> Result<StepOutcome, StepError> {
        if self.phase() == Phase::Terminal {
            return Err(StepError::MatchAlreadyTerminal);
        }
        if !matches!(
            self.phase(),
            Phase::SetupChooseActive | Phase::SetupChooseBench | Phase::Main | Phase::AwaitPrompt
        ) {
            return Err(StepError::NotAtDecision);
        }
        let legal = self.legal_actions(spec);
        if !legal.contains(&action) {
            return Err(StepError::IllegalAction(action));
        }
        self.checked_transition(spec, |st| st.resolve_action(spec, action))
    }

    pub(super) fn checked_transition(
        &mut self,
        spec: &MatchSpec,
        resolve: impl FnOnce(&mut Self),
    ) -> Result<StepOutcome, StepError> {
        // A failed resolution must leave even RNG, queues, and partially placed cards retryable.
        let before = (!spec.programs().is_empty()
            || self.header.effect_len as usize == crate::MAX_EFFECTS)
            .then(|| self.snapshot());
        self.scratch[crate::state::HIDDEN_CONDITION_READ] = 0;
        resolve(self);
        if let Some(limit) = self.resolution_limit() {
            *self = before.expect("bounded transition has a snapshot");
            return Err(StepError::ResolutionLimit(limit));
        }
        Ok(self.advance(spec))
    }

    /// Fast-path action application when the caller already selected `action`
    /// from `legal_actions` / `fill_legal_actions` (avoids redundant regeneration
    /// and sorting in hot RL/search loops).
    /// Panics on resource exhaustion. Use `apply_action` for a recoverable limit error.
    pub fn apply_verified_action(&mut self, spec: &MatchSpec, action: Action) -> StepOutcome {
        self.checked_transition(spec, |st| st.resolve_action(spec, action))
            .expect("verified action exhausted a kernel resource")
    }

    pub(super) fn resolve_action(&mut self, spec: &MatchSpec, action: Action) {
        let chooser = self.chooser();
        match self.phase() {
            Phase::SetupChooseActive => {
                if action == Action::Mulligan {
                    self.return_mulligan_hand(spec, chooser);
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.chance_kind = ChanceKind::SetupRedraw as u8;
                    self.header.chance_outcomes = 1;
                } else if let Action::SetupPlaceActive { def_id } = action {
                    let cid = self
                        .find_first_in_pile_by_def(spec, hand_pile(chooser), def_id)
                        .expect("legal active card must exist in hand");
                    self.remove_from_pile(hand_pile(chooser), cid);
                    // Face down during setup so second chooser cannot see first starter!
                    self.place_basic_on_slot(active_slot(chooser), cid, true);
                    self.header.phase = Phase::SetupChooseBench as u8;
                }
            }
            Phase::SetupChooseBench => match action {
                Action::SetupPlaceBench { def_id } => {
                    let cid = self
                        .find_first_in_pile_by_def(spec, hand_pile(chooser), def_id)
                        .expect("legal bench card must exist in hand");
                    let slot = self
                        .first_empty_bench_slot(chooser)
                        .expect("legal bench slot must exist");
                    self.remove_from_pile(hand_pile(chooser), cid);
                    self.place_basic_on_slot(slot, cid, true);
                }
                Action::Done => {
                    if self.header.setup_mulligan_phase == 1 {
                        self.header.setup_mulligan_phase = 0;
                        self.finish_setup_into_turn_one();
                    } else {
                        self.header.setup_done_mask |= 1 << (chooser as u8);
                        let opp = chooser.opponent();
                        if (self.header.setup_done_mask & (1 << (opp as u8))) == 0 {
                            self.header.chooser = opp as u8;
                            self.header.phase = Phase::SetupChooseActive as u8;
                        } else {
                            self.header.phase = Phase::SetupDealPrizes as u8;
                        }
                    }
                }
                _ => unreachable!(),
            },
            Phase::Main => {
                self.apply_main_action(spec, chooser, action);
            }
            Phase::AwaitPrompt => {
                self.apply_prompt_action(spec, chooser, action);
            }
            _ => unreachable!(),
        }
    }

    /// Resolve a `Chance` node with an explicit `outcome_idx` (`0..chance_outcomes`).
    /// For `FairCoin` outcomes, deterministically advances `rng_counter` by 1 so
    /// replayed and sampled states stay bit-identical through subsequent shuffles.
    pub fn apply_chance(
        &mut self,
        spec: &MatchSpec,
        outcome_idx: u16,
    ) -> Result<StepOutcome, StepError> {
        if self.phase() == Phase::Terminal {
            return Err(StepError::MatchAlreadyTerminal);
        }
        if self.phase() != Phase::AwaitChance {
            return Err(StepError::NotAtChance);
        }
        if outcome_idx >= self.header.chance_outcomes {
            return Err(StepError::InvalidChanceOutcome {
                got: outcome_idx,
                max: self.header.chance_outcomes,
            });
        }

        self.checked_transition(spec, |st| st.resolve_chance(spec, outcome_idx))
    }

    pub(super) fn resolve_chance(&mut self, spec: &MatchSpec, outcome_idx: u16) {
        let kind = ChanceKind::from_u8(self.header.chance_kind);
        self.header.chance_kind = ChanceKind::None as u8;
        self.header.chance_outcomes = 0;

        match kind {
            ChanceKind::TargetHitCoin => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.top_frame_mut().unwrap();
                if outcome_idx == 0 { frame.flags[6] += 1; }
                frame.flags[5] = outcome_idx as u8;
                self.resume_allocated_hits(spec);
            }
            ChanceKind::DamagePreventCoin | ChanceKind::KoSurviveCoin => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let hit = *self.top_frame().expect("pending attack damage");
                if kind == ChanceKind::DamagePreventCoin && outcome_idx == 0 && hit.regs[1] > 0 {
                    self.queue_damage_coin(ChanceKind::KoSurviveCoin);
                    return;
                }
                self.pop_frame();
                let seat = Seat::from_u8(hit.actor_seat);
                let source = usize::from(hit.flags[0]);
                let target = usize::from(hit.flags[1]);
                if kind == ChanceKind::KoSurviveCoin || outcome_idx == 0 {
                    self.commit_attack_hit(spec, source, target, hit.regs[0], hit.flags[2] != 0);
                    if kind == ChanceKind::KoSurviveCoin && outcome_idx == 1 {
                        let remaining = self.effective_hp(spec, target).saturating_sub(hit.regs[1]);
                        self.board[target].damage = remaining;
                        self.clear_stale_ko_markers(spec);
                    }
                }
                match hit.stage {
                    1 => { self.advance_vm_pc(); self.run_vm_loop(spec); }
                    2 => self.resume_allocated_hits(spec),
                    _ => self.finish_legacy_hit(spec, seat, source, hit.flags[3], hit.flags[4]),
                }
            }
            ChanceKind::SetupRedraw => {
                self.deal_opening_hand(spec, self.chooser());
                self.header.phase = Phase::SetupChooseActive as u8;
            }
            ChanceKind::SetupShuffleAndDeal => {
                for seat in [Seat::P0, Seat::P1] { self.deal_opening_hand(spec, seat); }
                self.header.chooser = self.header.first_seat;
                self.header.phase = Phase::SetupChooseActive as u8;
            }
            ChanceKind::CoinFlipConfusedAttack => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.pop_frame().expect("confused frame");
                let seat = Seat::from_u8(frame.actor_seat);
                let attack_idx = frame.flags[0] as usize;
                if outcome_idx == 1 {
                    self.begin_attack_execution(spec, seat, attack_idx);
                } else {
                    let act = active_slot(seat);
                    self.add_slot_damage(spec, act, 30);
                    self.finish_attack_phase(spec);
                }
            }
            ChanceKind::CoinFlipAttackBonus => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.pop_frame().expect("bonus flip frame");
                let seat = Seat::from_u8(frame.actor_seat);
                let base_damage = frame.regs[0];
                let bonus = frame.regs[1];
                let total = if outcome_idx == 1 {
                    base_damage.saturating_add(bonus)
                } else {
                    base_damage
                };
                self.apply_active_attack_damage(spec, seat, total);
                self.finish_attack_phase(spec);
            }
            ChanceKind::CoinFlipHammer => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.pop_frame().expect("hammer flip frame");
                let seat = Seat::from_u8(frame.actor_seat);
                if outcome_idx == 1 {
                    let opp = seat.opponent();
                    let has_target = seat_slot_range(opp).any(|s| {
                        self.board[s].is_occupied()
                            && self.find_attached_energy_on_slot(s).is_some()
                    });
                    if has_target {
                        self.push_frame(Frame32 {
                            actor_seat: seat as u8,
                            resume_tag: ResumeTag::TrainerHammerDiscardSlot as u8,
                            ..Frame32::default()
                        });
                        self.header.chooser = seat as u8;
                        self.header.prompt_kind = PromptKind::ChooseOpponentEnergyDiscard as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                    } else {
                        self.header.phase = Phase::Main as u8;
                    }
                } else {
                    self.header.phase = Phase::Main as u8;
                }
            }
            ChanceKind::ShuffleDeck => {
                if self
                    .top_frame()
                    .is_some_and(|f| ResumeTag::from_u8(f.resume_tag) == ResumeTag::VmExec)
                {
                    self.apply_vm_chance(spec, ChanceKind::ShuffleDeck, outcome_idx);
                } else {
                    let frame = self.pop_frame().expect("shuffle frame");
                    let seat = Seat::from_u8(frame.actor_seat);
                    self.shuffle_pile(deck_pile(seat), Zone::Deck, RngDomain::DeckShuffle);
                    if ResumeTag::from_u8(frame.resume_tag) == ResumeTag::ShuffleThenDraw {
                        let count = frame.flags[0] as usize;
                        self.draw_cards_with_spec(Some(spec), seat, count);
                    }
                    if self.deferred_trigger_len() > 0 {
                        self.finish_vm_or_triggers(spec, VmContext::Main);
                    } else {
                        self.header.phase = Phase::Main as u8;
                    }
                }
            }
            ChanceKind::VmCoinFlip => {
                self.apply_vm_chance(spec, ChanceKind::VmCoinFlip, outcome_idx);
            }
            ChanceKind::ShuffleHandToBottom => {
                self.apply_vm_chance(spec, ChanceKind::ShuffleHandToBottom, outcome_idx);
            }
            ChanceKind::ShufflePrizesToBottom => {
                self.apply_vm_chance(spec, ChanceKind::ShufflePrizesToBottom, outcome_idx);
            }
            ChanceKind::VmRandomHandDiscard => {
                self.apply_vm_chance(spec, ChanceKind::VmRandomHandDiscard, outcome_idx);
            }
            ChanceKind::CheckupBurnFlip => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.pop_frame().expect("burn flip frame");
                let slot = frame.flags[0] as usize;
                if outcome_idx == 1 && self.board[slot].is_occupied() {
                    self.board[slot].special_conditions &= !COND_BURNED;
                }
                self.header.phase = Phase::Checkup as u8;
            }
            ChanceKind::CheckupSleepFlip => {
                self.header.rng_counter = self.header.rng_counter.wrapping_add(1);
                let frame = self.pop_frame().expect("sleep flip frame");
                let slot = frame.flags[0] as usize;
                if outcome_idx == 1 && self.board[slot].is_occupied() {
                    self.board[slot].special_conditions &= !COND_ASLEEP;
                }
                self.header.phase = Phase::Checkup as u8;
            }
            ChanceKind::None => unreachable!(),
        }
    }

    /// Sample the current `Chance` node using the deterministic counter-based RNG
    /// and apply the sampled outcome. For fair coins, reads `rng_counter` purely so
    /// `apply_chance(sampled_outcome)` produces the exact same RNG state.
    pub fn sample_chance(&mut self, spec: &MatchSpec) -> Result<(u16, StepOutcome), StepError> {
        if self.phase() != Phase::AwaitChance {
            return Err(StepError::NotAtChance);
        }
        let n = self.header.chance_outcomes;
        let outcome_idx = if n <= 1 {
            0
        } else if n == 2 {
            (keyed_u64(
                self.header.run_seed,
                self.header.episode_id,
                RngDomain::CoinFlip,
                self.header.rng_counter,
            ) & 1) as u16
        } else {
            (keyed_u64(
                self.header.run_seed,
                self.header.episode_id,
                RngDomain::CoinFlip,
                self.header.rng_counter,
            ) % (n as u64)) as u16
        };
        let step = self.apply_chance(spec, outcome_idx)?;
        Ok((outcome_idx, step))
    }

    pub(super) fn apply_main_action(&mut self, spec: &MatchSpec, seat: Seat, action: Action) {
        match action {
            Action::PlayBasicToBench { def_id } => {
                let cid = self
                    .find_first_in_pile_by_def(spec, hand_pile(seat), def_id)
                    .expect("legal basic");
                let slot = self.first_empty_bench_slot(seat).expect("open bench");
                self.remove_from_pile(hand_pile(seat), cid);
                self.on_public_hand_pop(spec, seat, cid);
                self.bench_from_zone(spec, slot, cid, PickZone::Hand);
                if self.deferred_trigger_len() > 0 {
                    self.finish_vm_or_triggers(spec, VmContext::Main);
                }
            }
            Action::Evolve { def_id, slot } => {
                let cid = self
                    .find_first_in_pile_by_def(spec, hand_pile(seat), def_id)
                    .expect("legal evo");
                self.remove_from_pile(hand_pile(seat), cid);
                self.on_public_hand_pop(spec, seat, cid);
                self.evolve_slot(spec, slot as usize, cid);
                self.queue_hand_trigger(spec, slot as usize, cid, TriggerKind::OnEvolveFromHand);
                // Run any OnEvolveFromHand trigger followed by Main-phase KO checkpoint.
                self.finish_vm_or_triggers(spec, VmContext::Main);
            }
            Action::AttachEnergy { def_id, slot } => {
                let cid = self
                    .find_first_in_pile_by_def(spec, hand_pile(seat), def_id)
                    .expect("legal energy");
                self.remove_from_pile(hand_pile(seat), cid);
                self.on_public_hand_pop(spec, seat, cid);
                self.attach_energy_from_zone(spec, slot as usize, cid, PickZone::Hand);
                self.header.flags[seat as usize] |= SEAT_FLAG_ENERGY_ATTACHED;
                if self.deferred_trigger_len() > 0 {
                    self.finish_vm_or_triggers(spec, VmContext::Main);
                }
            }
            Action::AttachTool { def_id, slot } => {
                let cid = self
                    .find_first_in_pile_by_def(spec, hand_pile(seat), def_id)
                    .expect("legal tool");
                self.remove_from_pile(hand_pile(seat), cid);
                self.on_public_hand_pop(spec, seat, cid);
                self.attach_card_to_slot(slot as usize, cid, Zone::AttachedTool);
            }
            Action::PlayTrainer { def_id } => {
                let cid = self
                    .find_first_in_pile_by_def(spec, hand_pile(seat), def_id)
                    .expect("legal trainer");
                let def = *spec.def_of(cid);
                self.remove_from_pile(hand_pile(seat), cid);
                self.on_public_hand_pop(spec, seat, cid);
                match def.trainer_kind {
                    Some(TrainerKind::Stadium) => {
                        self.header.flags[seat as usize] |= SEAT_FLAG_STADIUM_PLAYED;
                        if def.is_combined_stadium {
                            let partner = self
                                .find_combined_stadium_partner(spec, seat, &def)
                                .expect("combined stadium partner in hand");
                            self.remove_from_pile(hand_pile(seat), partner);
                            self.on_public_hand_pop(spec, seat, partner);
                            self.play_combined_stadium(spec, seat, cid, partner);
                        } else {
                            self.play_stadium(spec, seat, cid);
                        }
                        if self.stadium_has(spec, PassiveEffect::ClearAndPreventConditionsWithEnergyStadium) {
                            for s in 0..self.board.len() {
                                if self.condition_shield(spec, s) { self.board[s].special_conditions = 0; }
                            }
                        }
                        self.finish_vm_or_triggers(spec, VmContext::Main);
                    }
                    Some(TrainerKind::Supporter) => {
                        self.header.flags[seat as usize] |= SEAT_FLAG_SUPPORTER_PLAYED;
                        self.set_played_supporter_traits(def.trait_mask);
                        self.push_pile_back(
                            discard_pile(seat),
                            cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                        if let Some(pid) = def.trainer_program {
                            self.start_vm_program(
                                spec,
                                pid,
                                seat,
                                NONE_U8,
                                NONE_U8,
                                0,
                                cid.0,
                                VmContext::Main,
                            );
                        } else if let Some(eff) = def.trainer_effect {
                            self.execute_simple_effect(spec, seat, cid, eff);
                        }
                    }
                    Some(TrainerKind::Item) => {
                        self.push_pile_back(
                            discard_pile(seat),
                            cid,
                            Zone::Discard,
                            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                        );
                        if let Some(pid) = def.trainer_program {
                            self.start_vm_program(
                                spec,
                                pid,
                                seat,
                                NONE_U8,
                                NONE_U8,
                                0,
                                cid.0,
                                VmContext::Main,
                            );
                        } else if let Some(eff) = def.trainer_effect {
                            self.execute_simple_effect(spec, seat, cid, eff);
                        }
                    }
                    _ => {}
                }
            }
            Action::UseAbility { slot } => {
                let (root_card, inc, ab) = if slot == NONE_U8 {
                    let card = self.header.stadium_card;
                    let ability = spec.def_of(CardId(card)).stadium_ability.expect("legal stadium ability");
                    if !ability.unlimited_per_turn { self.header.flags[seat as usize] |= STADIUM_ABILITY_USED; }
                    (card, 0, ability)
                } else {
                    let host = &mut self.board[slot as usize];
                    let ab = spec.def_of(CardId(host.root_card)).ability.expect("legal ability");
                    if !ab.unlimited_per_turn && ab.named_group_bit.is_none() { host.ability_used_mask |= 1; }
                    (host.root_card, host.incarnation, ab)
                };
                if let Some(bit) = ab.named_group_bit { self.ability_group_used[seat as usize] |= 1 << bit; }
                if let Some(pid) = ab.program {
                    self.start_vm_program(
                        spec,
                        pid,
                        seat,
                        slot,
                        NONE_U8,
                        inc,
                        root_card,
                        VmContext::Main,
                    );
                } else {
                    self.execute_simple_effect(spec, seat, CardId(root_card), ab.effect);
                }
            }
            Action::Retreat { bench_slot } => {
                let act = active_slot(seat);
                let cost = self.effective_retreat_cost(spec, act);
                self.begin_retreat_payment(spec, seat, bench_slot, cost);
            }
            Action::Attack { attack_idx } => {
                let act = active_slot(seat);
                if self.scratch[crate::state::SECOND_ATTACK_STATE] == 1 {
                    self.scratch[crate::state::SECOND_ATTACK_STATE] = 2;
                    self.scratch[crate::state::SECOND_ATTACK_INC_LO] = 0;
                    self.scratch[crate::state::SECOND_ATTACK_INC_HI] = 0;
                } else if attack_idx < 2
                    && self.stadium_has(spec, PassiveEffect::ClearAndPreventConditionsWithEnergyStadium)
                    && self.root_effects(spec, act, |p| p == PassiveEffect::AllowSecondAttackWhileConditionShieldStadium).next().is_some()
                {
                    let [lo, hi] = self.board[act].incarnation.to_le_bytes();
                    self.scratch[crate::state::SECOND_ATTACK_INC_LO] = lo;
                    self.scratch[crate::state::SECOND_ATTACK_INC_HI] = hi;
                }
                if (self.board[act].special_conditions & COND_CONFUSED) != 0 {
                    let mut frame = Frame32 {
                        actor_seat: seat as u8,
                        resume_tag: ResumeTag::AttackConfusedFlip as u8,
                        ..Frame32::default()
                    };
                    frame.flags[0] = attack_idx;
                    self.push_frame(frame);
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::CoinFlipConfusedAttack as u8;
                    self.header.chance_outcomes = 2;
                } else {
                    self.begin_attack_execution(spec, seat, attack_idx as usize);
                }
            }
            Action::EndTurn => self.end_main_turn(),
            _ => unreachable!(),
        }
    }

    /// Pay retreat energy cost safely by energy units (`energy_amount`).
    /// Prompts player whenever `remaining > 0` and >1 distinct Energy def is attached;
    /// otherwise pays deterministically in-place with zero extra branching.
    pub(crate) fn end_main_turn(&mut self) {
        self.header.end_turn_after_effect = false;
        self.scratch[crate::state::SECOND_ATTACK_STATE] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_LO] = 0;
        self.scratch[crate::state::SECOND_ATTACK_INC_HI] = 0;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.checkup_stage = 0;
        self.header.phase = Phase::Checkup as u8;
    }

    pub(super) fn begin_retreat_payment(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        bench_slot: u8,
        mut remaining: u8,
    ) {
        let act = active_slot(seat);
        while remaining > 0 {
            let mut defs = [CardDefId(0); MAX_CARDS];
            let n = self.distinct_attached_energy_defs(spec, act, &mut defs);
            if n == 0 {
                break;
            }
            if n > 1 {
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::RetreatPayEnergy as u8,
                    ..Frame32::default()
                };
                frame.flags[0] = bench_slot;
                frame.flags[1] = remaining;
                self.push_frame(frame);
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::ChooseRetreatEnergy as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
                return;
            }
            // Fast path: all attached energy cards are identical.
            let e_cid = self
                .find_attached_energy_by_def(spec, act, defs[0])
                .expect("attached energy must exist");
            let amt = self.energy_units(spec, act, e_cid).1;
            self.detach_card_from_slot(act, e_cid);
            let e_owner = Seat::from_u8(self.cards[e_cid.0 as usize].owner);
            self.push_pile_back(
                discard_pile(e_owner),
                e_cid,
                Zone::Discard,
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
            );
            remaining = remaining.saturating_sub(amt);
        }
        self.switch_in_play(spec, seat, bench_slot as usize);
        self.header.flags[seat as usize] |= SEAT_FLAG_RETREATED;
        self.finish_vm_or_triggers(spec, VmContext::Main);
    }

    pub(super) fn execute_simple_effect(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        source: CardId,
        effect: SimpleEffect,
    ) {
        match effect {
            SimpleEffect::Draw { count } => {
                self.draw_cards_with_spec(Some(spec), seat, count as usize);
            }
            SimpleEffect::ShuffleHandAndDraw { count } => {
                while let Some(cid) = self.pop_pile_front(hand_pile(seat)) {
                    self.push_pile_back(deck_pile(seat), cid, Zone::Deck, 0);
                }
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::ShuffleThenDraw as u8,
                    ..Frame32::default()
                };
                frame.flags[0] = count;
                self.push_frame(frame);
                self.header.phase = Phase::AwaitChance as u8;
                self.header.prompt_kind = PromptKind::None as u8;
                self.header.chance_kind = ChanceKind::ShuffleDeck as u8;
                self.header.chance_outcomes = 1;
            }
            SimpleEffect::SearchDeckToHand {
                filter,
                min_count,
                max_count,
                reveal_public,
            } => {
                let (tag, param) = encode_filter(filter);
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::DeckSearchHand as u8,
                    ..Frame32::default()
                };
                frame.flags[0] = tag;
                frame.flags[1] = max_count;
                frame.flags[2] = min_count;
                frame.flags[3] = u8::from(reveal_public);
                frame.regs[1] = param as u16;
                frame.regs[2] = (param >> 16) as u16;
                frame.source_card = source.0;
                self.push_frame(frame);
                self.mark_deck_multiset_known(seat);
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::ChooseDeckSearchCard as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
            }
            SimpleEffect::SearchDeckToBench {
                filter,
                min_count,
                max_count,
            } => {
                let (tag, param) = encode_filter(filter);
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::DeckSearchBench as u8,
                    ..Frame32::default()
                };
                frame.flags[0] = tag;
                frame.flags[1] = max_count;
                frame.flags[2] = min_count;
                frame.flags[3] = 0;
                frame.regs[1] = param as u16;
                frame.regs[2] = (param >> 16) as u16;
                frame.source_card = source.0;
                self.push_frame(frame);
                self.mark_deck_multiset_known(seat);
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::ChooseDeckSearchCard as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
            }
            SimpleEffect::TopDeckSplit { look } => {
                let mut moved = 0u8;
                for _ in 0..look {
                    if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
                        let keep_pub = self.deterministic_deck_pop_public(seat, cid);
                        self.on_private_deck_pop_with_spec(Some(spec), seat, cid);
                        self.push_pile_back(
                            reveal_pile(seat),
                            cid,
                            Zone::TempReveal,
                            reveal_bit_for(seat) | keep_pub,
                        );
                        moved += 1;
                    }
                }
                if moved == 1 {
                    if let Some(cid) = self.pop_pile_front(reveal_pile(seat)) {
                        let keep_pub = self.cards[cid.0 as usize].reveal_mask & REVEAL_PUBLIC;
                        self.push_pile_back(
                            hand_pile(seat),
                            cid,
                            Zone::Hand,
                            reveal_bit_for(seat) | keep_pub,
                        );
                    }
                } else if moved > 1 {
                    self.conceal_public_in_pile(reveal_pile(seat));
                    self.push_frame(Frame32 {
                        actor_seat: seat as u8,
                        resume_tag: ResumeTag::TopDeckSplit as u8,
                        ..Frame32::default()
                    });
                    self.header.chooser = seat as u8;
                    self.header.prompt_kind = PromptKind::ChooseTopDeckKeep as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                }
            }
            SimpleEffect::SwitchOpponentActive => {
                self.push_frame(Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::TrainerSwitchOpp as u8,
                    ..Frame32::default()
                });
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::ChooseOpponentBenchSwitch as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
            }
            SimpleEffect::CoinFlipDiscardOppEnergy => {
                self.push_frame(Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::TrainerHammerFlip as u8,
                    ..Frame32::default()
                });
                self.header.phase = Phase::AwaitChance as u8;
                self.header.prompt_kind = PromptKind::None as u8;
                self.header.chance_kind = ChanceKind::CoinFlipHammer as u8;
                self.header.chance_outcomes = 2;
            }
            SimpleEffect::HealActive { amount } => {
                let act = active_slot(seat);
                self.reduce_slot_damage(spec, act, amount);
            }
        }
    }

    pub(super) fn apply_prompt_action(&mut self, spec: &MatchSpec, chooser: Seat, action: Action) {
        let prompt = PromptKind::from_u8(self.header.prompt_kind);
        self.header.prompt_kind = PromptKind::None as u8;
        match prompt {
            PromptKind::ChooseMulliganDrawCount => {
                self.header.mulligan_draws_pending = 0;
                if let Action::ChooseCount { count } = action {
                    let drawn = self.draw_cards_with_spec(Some(spec), chooser, count as usize);
                    // Official mulligan rule: if beneficiary drew bonus cards and has
                    // open bench + Basic in hand, allow optional face-down benching.
                    let has_basic_in_hand = {
                        let mut found = false;
                        let mut cur = self.piles[hand_pile(chooser)].head;
                        while cur != NONE_U8 {
                            if spec.def_of(CardId(cur)).is_basic_creature() {
                                found = true;
                                break;
                            }
                            cur = self.cards[cur as usize].next;
                        }
                        found
                    };
                    if drawn > 0 && has_basic_in_hand && self.first_empty_bench_slot(chooser).is_some()
                    {
                        self.header.setup_mulligan_phase = 1;
                        self.header.chooser = chooser as u8;
                        self.header.phase = Phase::SetupChooseBench as u8;
                    } else {
                        self.finish_setup_into_turn_one();
                    }
                }
            }
            PromptKind::ChooseEndEffect => self.resolve_end_effect(spec, action),
            PromptKind::ChooseTrigger => self.resolve_trigger_choice(spec,action),
            PromptKind::DiscardExcessBench => {
                if let Action::ChooseSlot { slot } = action {
                    self.clear_slot_to_pile(slot as usize, discard_pile(chooser), Zone::Discard, REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                }
                let frame = self.pop_frame().expect("bench limit continuation");
                self.header.phase = frame.flags[0];
                self.header.prompt_kind = frame.flags[1];
                self.header.chooser = frame.flags[2];
            }
            PromptKind::PromoteBenched => {
                if let Action::ChooseSlot { slot } = action {
                    self.switch_in_play(spec, chooser, slot as usize);
                    if self.top_frame().is_some_and(|f| f.resume_tag == ResumeTag::VmExec as u8) {
                        self.run_vm_loop(spec);
                    } else {
                        self.header.pending_promote_mask &= !(1 << (chooser as u8));
                        self.continue_pending_promotions_or_resume(spec);
                    }
                }
            }
            PromptKind::ChooseOpponentBenchSwitch => {
                let _ = self.pop_frame();
                if let Action::ChooseSlot { slot } = action {
                    self.switch_in_play(spec, chooser.opponent(), slot as usize);
                }
                self.finish_vm_or_triggers(spec, VmContext::Main);
            }
            PromptKind::ChooseOwnBenchSwitch => {
                let _ = self.pop_frame();
                if let Action::ChooseSlot { slot } = action {
                    self.switch_in_play(spec, chooser, slot as usize);
                }
                self.finish_attack_phase(spec);
            }
            PromptKind::ChooseBenchSnipeTarget => {
                let frame = self.pop_frame().expect("snipe frame");
                let damage = frame.regs[0];
                if let Action::ChooseSlot { slot } = action {
                    let target = slot as usize;
                    self.deal_attack_damage(spec, chooser, target, damage, false);
                }
                self.finish_attack_phase(spec);
            }
            PromptKind::ChooseBenchCounterTarget => {
                let mut frame = self.pop_frame().expect("counter frame");
                if let Action::ChooseSlot { slot } = action && !self.attack_effect_shield(spec, slot as usize) {
                    self.add_slot_damage(spec, slot as usize, 10);
                }
                frame.flags[0] = frame.flags[0].saturating_sub(1);
                if frame.flags[0] > 0 {
                    self.push_frame(frame);
                    self.header.chooser = chooser as u8;
                    self.header.prompt_kind = PromptKind::ChooseBenchCounterTarget as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                } else {
                    self.finish_attack_phase(spec);
                }
            }
            PromptKind::ChooseOpponentEnergyDiscard => {
                let _ = self.pop_frame();
                if let Action::ChooseSlot { slot } = action {
                    let target = slot as usize;
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.distinct_attached_energy_defs(spec, target, &mut defs);
                    if n > 1 {
                        let mut frame = Frame32 {
                            actor_seat: chooser as u8,
                            resume_tag: ResumeTag::TrainerHammerDiscardCard as u8,
                            ..Frame32::default()
                        };
                        frame.flags[0] = slot;
                        self.push_frame(frame);
                        self.header.chooser = chooser as u8;
                        self.header.prompt_kind = PromptKind::ChooseOpponentEnergyCard as u8;
                        self.header.phase = Phase::AwaitPrompt as u8;
                        return;
                    }
                    if let Some(e_cid) = self.find_attached_energy_on_slot(target) {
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
                self.header.phase = Phase::Main as u8;
            }
            PromptKind::ChooseOpponentEnergyCard => {
                let frame = self.pop_frame().expect("opp energy card frame");
                let target = frame.flags[0] as usize;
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
                self.header.phase = Phase::Main as u8;
            }
            PromptKind::ChooseRetreatEnergy => {
                let frame = self.pop_frame().expect("retreat energy frame");
                let bench_slot = frame.flags[0];
                let mut remaining = frame.flags[1];
                let act = active_slot(chooser);
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(e_cid) = self.find_attached_energy_by_def(spec, act, def_id)
                {
                    let amt = self.energy_units(spec, act, e_cid).1;
                    self.detach_card_from_slot(act, e_cid);
                    let e_owner = Seat::from_u8(self.cards[e_cid.0 as usize].owner);
                    self.push_pile_back(
                        discard_pile(e_owner),
                        e_cid,
                        Zone::Discard,
                        REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
                    );
                    remaining = remaining.saturating_sub(amt);
                }
                self.begin_retreat_payment(spec, chooser, bench_slot, remaining);
            }
            PromptKind::ChooseDeckSearchCard => {
                let mut frame = self.pop_frame().expect("deck search frame");
                let is_bench = ResumeTag::from_u8(frame.resume_tag) == ResumeTag::DeckSearchBench;
                let reveal_public = frame.flags[3] != 0;
                match action {
                    Action::Done => {
                        self.queue_deck_shuffle(chooser, ResumeTag::ShuffleThenMain);
                    }
                    Action::ChooseCardDef { def_id } => {
                        if let Some(cid) =
                            self.find_first_in_pile_by_def(spec, deck_pile(chooser), def_id)
                        {
                            self.remove_from_pile(deck_pile(chooser), cid);
                            self.conceal_opp_deck_positions_preserving_non_prize(chooser);
                            if is_bench || reveal_public {
                                self.on_public_deck_pop(spec, chooser, cid);
                            }
                            if is_bench {
                                if let Some(slot) = self.first_empty_bench_slot(chooser) {
                                    self.place_basic_on_slot(slot, cid, false);
                                    self.maybe_queue_stadium_bench_trigger(
                                        spec,
                                        chooser,
                                        slot,
                                        cid,
                                    );
                                }
                            } else {
                                if reveal_public {
                                    self.record_public_event(
                                        PUB_EVENT_SEARCH_REVEAL,
                                        chooser,
                                        def_id,
                                    );
                                }
                                self.push_pile_back(
                                    hand_pile(chooser),
                                    cid,
                                    Zone::Hand,
                                    reveal_bit_for(chooser)
                                        | if reveal_public { REVEAL_PUBLIC } else { 0 },
                                );
                            }
                        }
                        frame.flags[1] = frame.flags[1].saturating_sub(1);
                        frame.flags[2] = frame.flags[2].saturating_sub(1);
                        let can_continue = frame.flags[1] > 0
                            && (!is_bench || self.first_empty_bench_slot(chooser).is_some());
                        if can_continue {
                            self.push_frame(frame);
                            self.header.chooser = chooser as u8;
                            self.header.prompt_kind = PromptKind::ChooseDeckSearchCard as u8;
                            self.header.phase = Phase::AwaitPrompt as u8;
                        } else {
                            self.queue_deck_shuffle(chooser, ResumeTag::ShuffleThenMain);
                        }
                    }
                    _ => unreachable!(),
                }
            }
            PromptKind::ChooseTopDeckKeep => {
                let _ = self.pop_frame();
                if let Action::ChooseCardDef { def_id } = action
                    && let Some(cid) =
                        self.find_first_in_pile_by_def(spec, reveal_pile(chooser), def_id)
                {
                    self.remove_from_pile(reveal_pile(chooser), cid);
                    self.push_pile_back(
                        hand_pile(chooser),
                        cid,
                        Zone::Hand,
                        reveal_bit_for(chooser),
                    );
                }
                // Put remaining peeked cards on bottom of deck retaining owner's knowledge
                // (hidden from opponent, known to chooser so hidden permutation respects it).
                while let Some(rem) = self.pop_pile_front(reveal_pile(chooser)) {
                    self.push_pile_back(deck_pile(chooser), rem, Zone::Deck, reveal_bit_for(chooser));
                }
                self.header.phase = Phase::Main as u8;
            }
            p @ (PromptKind::VmChooseSlot
            | PromptKind::VmChooseCardDef
            | PromptKind::VmChooseCount
            | PromptKind::VmConfirmTrigger) => {
                self.apply_vm_prompt_action(spec, chooser, p, action);
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn queue_deck_shuffle(&mut self, seat: Seat, resume: ResumeTag) {
        self.push_frame(Frame32 {
            actor_seat: seat as u8,
            resume_tag: resume as u8,
            ..Frame32::default()
        });
        self.header.phase = Phase::AwaitChance as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = ChanceKind::ShuffleDeck as u8;
        self.header.chance_outcomes = 1;
    }
    /// Common-random-numbers chance sampling for search rollouts: the sampled
    /// outcome (coin flip or macro shuffle stream) is a pure function of
    /// `(nonce, current state)`, independent of this state's `run_seed`,
    /// `episode_id`, and `rng_counter`, so sibling candidates sharing a nonce see
    /// identical draws. `rng_counter` still advances by exactly the number of
    /// draws consumed. Callers resolving several chance nodes in one rollout step
    /// must pass a distinct nonce per node.
    pub fn sample_chance_with_nonce(
        &mut self,
        spec: &MatchSpec,
        nonce: u64,
    ) -> Result<(u16, StepOutcome), StepError> {
        if self.phase() != Phase::AwaitChance {
            return Err(StepError::NotAtChance);
        }
        let (seed, episode, counter) = (
            self.header.run_seed,
            self.header.episode_id,
            self.header.rng_counter,
        );
        self.header.run_seed = nonce;
        self.header.episode_id = CRN_NONCE_EPISODE;
        self.header.rng_counter = 0;
        let result = self.sample_chance(spec);
        let consumed = self.header.rng_counter;
        self.header.run_seed = seed;
        self.header.episode_id = episode;
        self.header.rng_counter = if result.is_ok() {
            counter.wrapping_add(consumed)
        } else {
            counter
        };
        result
    }
}
