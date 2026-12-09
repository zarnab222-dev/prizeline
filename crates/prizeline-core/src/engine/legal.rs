//! Legal-action enumeration for the main phase, attacks, and engine prompts.

use super::*;
use crate::CardDef;

impl MatchState {
    /// Generate all canonical legal actions for the current `Decision` point.
    pub fn legal_actions(&self, spec: &MatchSpec) -> ActionList {
        let mut list = ActionList::new();
        self.fill_legal_actions(spec, &mut list);
        list
    }

    /// Populate a caller-owned `ActionList` with zero heap allocations in the common case.
    pub fn fill_legal_actions(&self, spec: &MatchSpec, list: &mut ActionList) {
        list.clear();
        let chooser = self.chooser();
        match self.phase() {
            Phase::SetupChooseActive => {
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, hand_pile(chooser), &mut defs);
                if !defs[..n].iter().any(|&id| spec.def(id).is_basic_creature() && !spec.def(id).enter_only_via_effect) {
                    list.push(Action::Mulligan);
                }
                for &def_id in &defs[..n] {
                    if spec.def(def_id).can_start_active() {
                        list.push(Action::SetupPlaceActive { def_id });
                    }
                }
            }
            Phase::SetupChooseBench => {
                list.push(Action::Done);
                if self.first_empty_bench_slot(chooser).is_some() {
                    let mut defs = [CardDefId(0); MAX_CARDS];
                    let n = self.collect_distinct_pile_defs(spec, hand_pile(chooser), &mut defs);
                    for &def_id in &defs[..n] {
                        if spec.def(def_id).is_basic_creature() && !spec.def(def_id).enter_only_via_effect {
                            list.push(Action::SetupPlaceBench { def_id });
                        }
                    }
                }
            }
            Phase::Main => {
                self.collect_main_legal_actions(spec, chooser, list);
            }
            Phase::AwaitPrompt => {
                self.collect_prompt_legal_actions(spec, chooser, list);
            }
            _ => {}
        }
        list.canonicalize();
    }

    pub(crate) fn collect_distinct_pile_defs(
        &self,
        spec: &MatchSpec,
        pile_idx: usize,
        out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        self.collect_pile_defs_except(spec, pile_idx, NONE_U8, out)
    }

    #[inline]
    pub(crate) fn collect_pile_defs_except(
        &self, spec: &MatchSpec, pile: usize, skip: u8, out: &mut [CardDefId; MAX_CARDS],
    ) -> usize {
        // First-occurrence order; ids below 1024 dedupe through a stack bitset.
        let mut seen = [0u64; 16];
        let mut len = 0;
        for card in self.pile_cards(pile).filter(|c| c.0 != skip) {
            let id = spec.def_id_of(card);
            let fresh = match seen.get_mut(usize::from(id.0 >> 6)) {
                Some(word) => {
                    let bit = 1u64 << (id.0 & 63);
                    let fresh = *word & bit == 0;
                    *word |= bit;
                    fresh
                }
                None => !out[..len].contains(&id),
            };
            if fresh {
                out[len] = id;
                len += 1;
            }
        }
        len
    }

    pub(crate) fn collect_pile_choices(
        &self, spec: &MatchSpec, pile: usize, list: &mut ActionList,
        mut eligible: impl FnMut(&CardDef) -> bool,
    ) {
        let mut defs = [CardDefId(0); MAX_CARDS];
        let len = self.collect_distinct_pile_defs(spec, pile, &mut defs);
        list.extend_card_choices(defs[..len].iter().copied().filter(|&id| eligible(spec.def(id))));
    }

    pub(super) fn collect_main_legal_actions(&self, spec: &MatchSpec, seat: Seat, list: &mut ActionList) {
        if self.scratch[crate::state::SECOND_ATTACK_STATE] == 1 {
            let mut attacks = ActionList::new();
            self.collect_legal_attacks(spec, seat, &mut attacks);
            for a in attacks.as_slice() {
                if matches!(a, Action::Attack { attack_idx } if *attack_idx < 2) {
                    list.push(*a);
                }
            }
            list.push(Action::EndTurn);
            return;
        }
        let flags = self.header.flags[seat as usize];
        let turn = self.header.turn;
        let can_attach_energy = (flags & SEAT_FLAG_ENERGY_ATTACHED) == 0;
        let can_play_supporter = (flags & SEAT_FLAG_SUPPORTER_PLAYED) == 0;
        let can_play_stadium = (flags & SEAT_FLAG_STADIUM_PLAYED) == 0;
        let item_tool_locked = self
            .root_effects(spec, active_slot(seat.opponent()), |p| {
                p == PassiveEffect::LockOppItemsAndToolsWhileActive
            })
            .next()
            .is_some();
        let item_locked =
            item_tool_locked || self.has_lasting_effect(EffectKind::ItemLock, seat, 0);
        let ace_locked = self.is_ace_spec_locked(spec, seat);
        let evolve_locked = self.has_lasting_effect(EffectKind::EvolveFromHandLock, seat, 0);
        let has_open_bench = self.first_empty_bench_slot(seat).is_some();
        let active_boosted = self
            .root_effects(spec, active_slot(seat), |p| {
                p == PassiveEffect::EvolveIgnoringTimingWhileActive
            })
            .next()
            .is_some();
        // `stadium_effects` can only yield `AllowSameTurnEvolution` if the Stadium prints one.
        let stadium_same_turn_evolution = self.header.stadium_card != NONE_U8
            && spec
                .def_of(CardId(self.header.stadium_card))
                .passives()
                .any(|p| matches!(p.effect, PassiveEffect::AllowSameTurnEvolution { .. }));

        // 1. Hand-card actions: deduplicate distinct hand CardDefIds UPFRONT so
        //    even 22 copies of one Basic Energy emit at most 1 * board_slots actions.
        let mut distinct_hand = [CardDefId(0); MAX_CARDS];
        let hand_n = self.collect_distinct_pile_defs(spec, hand_pile(seat), &mut distinct_hand);

        for &def_id in &distinct_hand[..hand_n] {
            let def = spec.def(def_id);
            match def.supertype {
                Supertype::Creature => {
                    if def.enter_only_via_effect { continue; }
                    if def.stage == Some(Stage::Basic) {
                        if has_open_bench {
                            list.push(Action::PlayBasicToBench { def_id });
                        }
                        continue;
                    }
                    if has_open_bench
                        && let Some(cond) = def.hand_bench_condition
                    {
                        let card = self.find_first_in_pile_by_def(spec, hand_pile(seat), def_id);
                        if self.eval_condition_excluding(spec, seat, None, 0, (card, card), cond) {
                            list.push(Action::PlayBasicToBench { def_id });
                        }
                    }
                    if !evolve_locked
                        && matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
                        && let Some(req_species) = def.evolves_from_species
                    {
                        for slot_idx in seat_slot_range(seat) {
                            let s = &self.board[slot_idx];
                            let active_boosted = is_active_slot(slot_idx) && active_boosted;
                            if s.is_occupied()
                                && (active_boosted
                                    || (s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0
                                        && ((turn > 2 && s.turn_entered < turn)
                                            || (stadium_same_turn_evolution && self.stadium_effects(spec,slot_idx,|p|matches!(p,PassiveEffect::AllowSameTurnEvolution{..})).any(|p|matches!(p,PassiveEffect::AllowSameTurnEvolution { element } if turn > 2 && def.element == element && spec.def_of(CardId(s.root_card)).element == element))))))
                            {
                                let target_def = spec.def_of(CardId(s.root_card));
                                if target_def.species_id == req_species || (target_def.evolution_alias.is_some_and(|(species, filter)| species == req_species && def.matches_in(spec,filter,Some(target_def.species_id)))
                                    && !self.abilities_locked(spec, slot_idx)) {
                                    list.push(Action::Evolve {
                                        def_id,
                                        slot: slot_idx as u8,
                                    });
                                }
                            }
                        }
                    }
                }
                Supertype::Energy => {
                    if can_attach_energy && !(def.is_ace_spec && ace_locked) {
                        for slot_idx in seat_slot_range(seat) {
                            if self.energy_accepts_host(spec, slot_idx, def) {
                                list.push(Action::AttachEnergy {
                                    def_id,
                                    slot: slot_idx as u8,
                                });
                            }
                        }
                    }
                }
                Supertype::Trainer => {
                    if def.is_ace_spec && ace_locked {
                        continue;
                    }
                    match def.trainer_kind {
                        Some(TrainerKind::Tool) if item_tool_locked => {}
                        Some(TrainerKind::Tool) => {
                            for slot_idx in seat_slot_range(seat) {
                                if self.board[slot_idx].is_occupied()
                                    && !self.slot_has_tool(slot_idx)
                                {
                                    list.push(Action::AttachTool {
                                        def_id,
                                        slot: slot_idx as u8,
                                    });
                                }
                            }
                        }
                        Some(TrainerKind::Item) => {
                            let playable = match def.trainer_program {
                                Some(pid) => {
                                    let card_cid = self.find_first_in_pile_by_def(
                                        spec,
                                        hand_pile(seat),
                                        def_id,
                                    );
                                    self.eval_program_preconditions(spec, seat, None, card_cid, pid)
                                }
                                None => self.trainer_effect_playable(seat, def.trainer_effect),
                            };
                            if !item_locked && playable {
                                list.push(Action::PlayTrainer { def_id });
                            }
                        }
                        Some(TrainerKind::Supporter) => {
                            let playable = match def.trainer_program {
                                Some(pid) => {
                                    let card_cid = self.find_first_in_pile_by_def(
                                        spec,
                                        hand_pile(seat),
                                        def_id,
                                    );
                                    self.eval_program_preconditions(spec, seat, None, card_cid, pid)
                                }
                                None => self.trainer_effect_playable(seat, def.trainer_effect),
                            };
                            if can_play_supporter && playable
                                && (turn > 1 || spec.format.allow_turn1_supporter || def.allow_turn_one_first_supporter) {
                                list.push(Action::PlayTrainer { def_id });
                            }
                        }
                        Some(TrainerKind::Stadium) => {
                            let same_stadium = self.header.stadium_card != NONE_U8
                                && spec.def_of(CardId(self.header.stadium_card)).species_id
                                    == def.species_id;
                            let has_partner = !def.is_combined_stadium
                                || self
                                    .find_combined_stadium_partner(spec, seat, def)
                                    .is_some_and(|partner| def.id < spec.def_id_of(partner));
                            if can_play_stadium && !same_stadium && has_partner {
                                list.push(Action::PlayTrainer { def_id });
                            }
                        }
                        None => {}
                    }
                }
            }
        }

        // 2. Board abilities.
        let mut self_ko_locked = None;
        for slot_idx in seat_slot_range(seat) {
            let s = &self.board[slot_idx];
            if !s.is_occupied() {
                continue;
            }
            let def = spec.def_of(CardId(s.root_card));
            if let Some(ab) = def.ability
                && !self.abilities_locked(spec, slot_idx)
                && !(ab.is_self_ko
                    && *self_ko_locked.get_or_insert_with(|| (0..self.board.len())
                        .any(|s| self.root_effects(spec, s, |p| p == PassiveEffect::LockSelfKoAbilities).next().is_some())))
            {
                let not_used = match ab.named_group_bit {
                    Some(bit) => {
                        (self.ability_group_used[seat as usize] & (1u32 << bit)) == 0
                    }
                    None => ab.unlimited_per_turn || (s.ability_used_mask & 1) == 0,
                };
                let ko_ok = !ab.requires_opp_ko_last_turn
                    || (flags & SEAT_FLAG_KO_DURING_OPP_LAST_TURN) != 0;
                let effect_ok = match ab.program {
                    Some(pid) => {
                        self.eval_program_preconditions(spec, seat, Some(slot_idx), None, pid)
                    }
                    None => self.trainer_effect_playable(seat, Some(ab.effect)),
                };
                if not_used && ko_ok && effect_ok {
                    list.push(Action::UseAbility {
                        slot: slot_idx as u8,
                    });
                }
            }
        }

        if self.header.stadium_card != NONE_U8
            && let Some(ab) = spec
                .def_of(CardId(self.header.stadium_card))
                .stadium_ability
            && (ab.unlimited_per_turn || flags & STADIUM_ABILITY_USED == 0)
            && (!ab.requires_opp_ko_last_turn || flags & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0)
            && ab
                .named_group_bit
                .is_none_or(|bit| self.ability_group_used[seat as usize] & (1 << bit) == 0)
            && ab.program.map_or_else(
                || self.trainer_effect_playable(seat, Some(ab.effect)),
                |pid| {
                    self.eval_program_preconditions(
                        spec,
                        seat,
                        None,
                        Some(CardId(self.header.stadium_card)),
                        pid,
                    )
                },
            )
        {
            list.push(Action::USE_STADIUM_ABILITY);
        }

        // 3. Retreat.
        let act = active_slot(seat);
        let act_slot = &self.board[act];
        let mut act_pool = None;
        let poison_locked = (act_slot.special_conditions & COND_POISONED) != 0
            && self.has_lasting_effect(EffectKind::PoisonedCantRetreat, seat, 0);
        if !self.has_lasting_effect(EffectKind::CantRetreat, seat, act_slot.incarnation)
            && !poison_locked
            && (flags & SEAT_FLAG_RETREATED) == 0
            && act_slot.is_occupied()
            && (act_slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
        {
            let cost = self.effective_retreat_cost(spec, act);
            let pool = *act_pool.insert(self.attached_energy_pool(spec, act));
            let total_e: u8 = pool.iter().copied().fold(0u8, u8::saturating_add);
            if total_e >= cost {
                let limit = self.header.bench_limit[seat as usize] as usize;
                for b in 0..limit {
                    let bs = bench_slot(seat, b);
                    if self.board[bs].is_occupied() {
                        list.push(Action::Retreat {
                            bench_slot: bs as u8,
                        });
                    }
                }
            }
        }

        // 4. Attack.
        self.collect_legal_attacks_with_pool(spec, seat, list, act_pool);

        list.push(Action::EndTurn);
    }

    pub(crate) fn collect_legal_attacks(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        list: &mut ActionList,
    ) {
        self.collect_legal_attacks_with_pool(spec, seat, list, None);
    }

    /// `collect_legal_attacks` reusing the Active's `attached_energy_pool` when known.
    fn collect_legal_attacks_with_pool(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        list: &mut ActionList,
        act_pool: Option<[u8; crate::spec::ENERGY_LANES]>,
    ) {
        let turn = self.header.turn;
        let act = active_slot(seat);
        let act_slot = &self.board[act];
        if act_slot.is_occupied()
            && (act_slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
            // Every attack requires the Active to be free of `CantAttack`.
            && !self.has_lasting_effect(EffectKind::CantAttack, seat, act_slot.incarnation)
        {
            let mut requirements = self
                .root_effects(spec, act, |p| {
                    matches!(
                        p,
                        PassiveEffect::RequireBoardCountToAttack { .. }
                            | PassiveEffect::RequireRelativeBoardCountToAttack { .. }
                    )
                })
                .filter_map(|p| match p {
                    PassiveEffect::RequireBoardCountToAttack { filter, min } => {
                        Some((seat, filter, min))
                    }
                    PassiveEffect::RequireRelativeBoardCountToAttack {
                        seat: rel,
                        filter,
                        min,
                    } => Some((crate::vm::resolve_seat(seat, rel), filter, min)),
                    _ => None,
                });
            if requirements.any(|(owner, filter, min)| {
                seat_slot_range(owner)
                    .filter(|&s| self.slot_matches_board_filter(spec, s, filter))
                    .count()
                    < usize::from(min)
            }) {
                return;
            }
            let pool = act_pool.unwrap_or_else(|| self.attached_energy_pool(spec, act));
            for (i, (src_card, maybe_atk)) in self
                .attack_sources(spec, act)
                .flat_map(|card| {
                    let attacks = spec.def_of(card).attacks;
                    [(card, attacks[0]), (card, attacks[1])]
                })
                .enumerate()
            {
                if let Some(atk) = maybe_atk
                    && (turn > 1 || spec.format.allow_turn1_attack || atk.usable_turn_one_going_first)
                    && !self.effects[..self.header.effect_len as usize]
                        .iter()
                        .any(|e| {
                            e.kind == EffectKind::CantUseAttackSlot as u8
                                && e.subject_incarnation == act_slot.incarnation
                                && if (e.flags & 2) != 0 {
                                    atk.program == Some(crate::ProgramId(e.param))
                                } else {
                                    e.param == i as u16
                                }
                        })
                    && self.attack_cost_met(spec,act,i,atk.cost,&pool)
                    && atk.program.is_none_or(|pid| {
                        self.eval_attack_program_preconditions(spec, seat, Some(act), Some(src_card), pid, Some(i as u8))
                    })
                {
                    list.push(Action::Attack {
                        attack_idx: i as u8,
                    });
                }
            }
        }
    }

    pub(super) fn trainer_effect_playable(&self, seat: Seat, effect: Option<SimpleEffect>) -> bool {
        let Some(eff) = effect else {
            return true;
        };
        match eff {
            SimpleEffect::Draw { .. }
            | SimpleEffect::TopDeckSplit { .. }
            | SimpleEffect::SearchDeckToHand { .. } => self.piles[deck_pile(seat)].len > 0,
            SimpleEffect::ShuffleHandAndDraw { .. } => {
                self.piles[hand_pile(seat)].len > 0 || self.piles[deck_pile(seat)].len > 0
            }
            SimpleEffect::SearchDeckToBench { .. } => {
                self.piles[deck_pile(seat)].len > 0 && self.first_empty_bench_slot(seat).is_some()
            }
            SimpleEffect::SwitchOpponentActive => self.bench_count(seat.opponent()) > 0,
            SimpleEffect::CoinFlipDiscardOppEnergy => seat_slot_range(seat.opponent()).any(|s| {
                self.board[s].is_occupied() && self.find_attached_energy_on_slot(s).is_some()
            }),
            SimpleEffect::HealActive { .. } => {
                let act = active_slot(seat);
                self.board[act].is_occupied() && self.board[act].damage > 0
            }
        }
    }

    pub(super) fn collect_prompt_legal_actions(&self, spec: &MatchSpec, chooser: Seat, list: &mut ActionList) {
        match PromptKind::from_u8(self.header.prompt_kind) {
            PromptKind::ChooseMulliganDrawCount => {
                let max_draw = self
                    .header
                    .mulligan_draws_pending
                    .min(self.piles[deck_pile(chooser)].len);
                for count in 0..=max_draw {
                    list.push(Action::ChooseCount { count });
                }
            }
            PromptKind::ChooseEndEffect => self.collect_end_effects(spec, list),
            PromptKind::ChooseTrigger => self.collect_trigger_choices(spec,list),
            PromptKind::DiscardExcessBench | PromptKind::PromoteBenched | PromptKind::ChooseOwnBenchSwitch => {
                list.extend_slot_choices(self.occupied_bench_slots(chooser));
            }
            PromptKind::ChooseOpponentBenchSwitch | PromptKind::ChooseBenchCounterTarget => {
                list.extend_slot_choices(self.occupied_bench_slots(chooser.opponent()));
            }
            PromptKind::ChooseBenchSnipeTarget => {
                let opp = chooser.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            PromptKind::ChooseOpponentEnergyDiscard => {
                let opp = chooser.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied() && self.find_attached_energy_on_slot(s).is_some()
                    {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            prompt @ (PromptKind::ChooseOpponentEnergyCard | PromptKind::ChooseRetreatEnergy) => {
                let target_slot = if prompt == PromptKind::ChooseOpponentEnergyCard {
                    self.top_frame().expect("opp energy card frame").flags[0] as usize
                } else {
                    active_slot(chooser)
                };
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, target_slot, &mut defs);
                list.extend_card_choices(defs[..n].iter().copied());
            }
            PromptKind::ChooseDeckSearchCard => {
                let frame = self.top_frame().expect("deck search frame must exist");
                let filter = decode_filter(frame.flags[0], u32::from(frame.regs[1]) | (u32::from(frame.regs[2]) << 16));
                let to_bench = frame.resume_tag == ResumeTag::DeckSearchBench as u8;
                let min_remaining = frame.flags[2];
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, deck_pile(chooser), &mut defs);
                let mut matching = 0usize;
                for &def_id in &defs[..n] {
                    let card = spec.def(def_id);
                    if card.matches_in(spec, filter, Some(spec.def_of(CardId(frame.source_card)).species_id)) && (!to_bench || card.is_basic_creature() && !card.enter_only_via_effect) {
                        list.push(Action::ChooseCardDef { def_id });
                        matching += 1;
                    }
                }
                // Fail-to-find is legal iff min_remaining == 0 OR no matching cards exist.
                if min_remaining == 0 || matching == 0 {
                    list.push(Action::Done);
                }
            }
            PromptKind::ChooseTopDeckKeep => {
                self.collect_pile_choices(spec, reveal_pile(chooser), list, |_| true);
            }
            p @ (PromptKind::VmChooseSlot
            | PromptKind::VmChooseCardDef
            | PromptKind::VmChooseCount
            | PromptKind::VmConfirmTrigger) => {
                self.collect_vm_prompt_legal_actions(spec, chooser, p, list);
            }
            _ => {}
        }
    }
}
