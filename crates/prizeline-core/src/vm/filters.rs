//! Pure `Condition` and `BoardFilter` evaluation, including deck-evolution predicates.

use super::*;

impl MatchState {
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
        self.slot_matches_board_filter_host(spec, slot, filter, source_species, None)
    }

    pub(crate) fn slot_matches_board_filter_host(
        &self,
        spec: &MatchSpec,
        slot: usize,
        filter: BoardFilter,
        source_species: Option<u16>,
        host_slot: Option<usize>,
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
                    && (p.missing_condition_mask == 0 || (self.board[slot].special_conditions & p.missing_condition_mask) == 0)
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
            BoardFilter::HostOnly => host_slot == Some(slot),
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
        self.eval_attack_program_preconditions_inner(
            spec, seat, host_slot, source, pid, attack_idx, false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn eval_attack_program_preconditions_inner(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        host_slot: Option<usize>,
        source: Option<CardId>,
        pid: ProgramId,
        attack_idx: Option<u8>,
        ignore_repeat_attack_gate: bool,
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
            if ignore_repeat_attack_gate
                && matches!(cond, Condition::AttackUnusedLastOwnTurn { .. })
            {
                return true;
            }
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
        if prog.instrs.iter().any(|i| matches!(i, crate::Instr::MoveDamageCounters { .. }))
            && prog.instrs.iter().all(|i| matches!(i, crate::Instr::MoveDamageCounters { .. } | crate::Instr::Halt | crate::Instr::Noop))
            && self.counter_movement_blocked(spec)
        {
            return false;
        }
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
    pub(super) fn eval_condition_for_attack(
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
            Condition::StadiumMatches(filter) => {
                self.header.stadium_card != NONE_U8
                    && spec
                        .def_of(CardId(self.header.stadium_card))
                        .matches_in(spec, filter, None)
            }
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
                let src_sp = source.map(|c| spec.def_of(c).species_id);
                seat_slot_range(seat).any(|s| {
                    self.energy_move_source_with_host(spec, ins, s, src_sp, host_slot)
                        && seat_slot_range(seat).any(|d| {
                            self.energy_move_dest_with_host(spec, ins, s, d, src_sp, host_slot)
                        })
                })
            }
            Condition::HandAtMostBoardMatching { seat: target, filter } => {
                let mut hand_len = self.piles[hand_pile(seat)].len;
                if exclude_hand_card.is_some() {
                    hand_len = hand_len.saturating_sub(1);
                }
                let owner = resolve_seat(seat, target);
                let src_sp = source.map(|c| spec.def_of(c).species_id);
                let board_count = seat_slot_range(owner)
                    .filter(|&s| {
                        self.slot_matches_board_filter_host(spec, s, filter, src_sp, host_slot)
                    })
                    .count();
                usize::from(hand_len) <= board_count
            }
            Condition::CanSearchEvolution {
                target,
                card,
                ignore_timing,
            } => {
                let src_species = source.map(|c| spec.def_of(c).species_id);
                self.piles[deck_pile(seat)].len != 0
                    && seat_slot_range(seat).any(|slot| {
                        let body = self.board[slot];
                        if !body.is_occupied()
                            || body.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN != 0
                            || (!ignore_timing
                                && (self.turn() <= 2 || body.turn_entered >= self.turn()))
                            || !self.slot_matches_board_filter_from(spec, slot, target, src_species)
                        {
                            return false;
                        }
                        let root = spec.def_of(CardId(body.root_card));
                        let next_stage = match root.stage {
                            Some(Stage::Basic) => Stage::Stage1,
                            Some(Stage::Stage1) => Stage::Stage2,
                            _ => return false,
                        };
                        spec.card_defs.iter().any(|def| {
                            def.matches_in(spec, card, src_species)
                                && self.evolves_onto(spec, slot, def, next_stage)
                        })
                    })
            }
        }
    }

    pub(super) fn deck_evolution_base(&self, spec: &MatchSpec, slot: usize) -> bool {
        let board = self.board[slot];
        self.header.turn > 2 && board.is_occupied() && board.turn_entered < self.header.turn
            && board.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0
            && spec.def_of(CardId(board.root_card)).is_basic_creature()
    }

    pub(super) fn deck_evolution_target(&self, spec: &MatchSpec, ins: Instr, slot: usize) -> bool {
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
                && body.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0
                && (ignore_timing || (self.turn() > 2 && body.turn_entered < self.turn()))
        } else {
            self.deck_evolution_base(spec, slot)
        }
    }

    pub(super) fn deck_evolution_matches(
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

    pub(super) fn can_search_and_evolve(&self, spec: &MatchSpec, actor: Seat) -> bool {
        self.piles[deck_pile(actor)].len != 0
            && seat_slot_range(actor).any(|s| self.deck_evolution_base(spec, s))
    }

    pub(super) fn evolves_onto(&self, spec: &MatchSpec, slot: usize, card: &CardDef, stage: Stage) -> bool {
        self.board[slot].is_occupied() && !card.enter_only_via_effect && card.stage == Some(stage)
            && card.evolves_from_species == Some(spec.def_of(CardId(self.board[slot].root_card)).species_id)
    }

    pub(super) fn has_any_evolution_skip(&self, spec: &MatchSpec, seat: Seat) -> bool {
        if self.header.turn <= 2 {
            return false;
        }
        seat_slot_range(seat).any(|slot| self.slot_has_evolution_skip_target(spec, seat, slot))
    }

    pub(super) fn slot_has_evolution_skip_target(&self, spec: &MatchSpec, seat: Seat, slot: usize) -> bool {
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
}
