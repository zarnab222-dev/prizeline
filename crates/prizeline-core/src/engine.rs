//! Resumable rules kernel FSM (`advance`, `legal_actions`, `fill_legal_actions`,
//! `apply_action`, `apply_verified_action`, `apply_chance`, `sample_chance`).
//!
//! Unified contract for both simulation and exact search: every random branch
//! surfaces as `StepOutcome::Chance { spec, outcomes }`.

use crate::bytecode::{PickZone, TriggerKind};
use crate::rng::{RngDomain, keyed_u64};
use crate::spec::{
    AttackDef, AttackEffect, CardDefId, CardFilter, MatchSpec, PassiveEffect, SimpleEffect, Stage,
    Supertype, TrainerKind,
};
use crate::state::{
    COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED, ChanceKind, Effect16,
    EffectKind, Frame32, MatchState, NONE_U8, PUB_EVENT_MULLIGAN_REVEAL, PUB_EVENT_SEARCH_REVEAL,
    Phase, PromptKind, REVEAL_P0, REVEAL_P1, REVEAL_PUBLIC, SEAT_FLAG_ENERGY_ATTACHED,
    SEAT_FLAG_KO_BY_OPP_THIS_TURN, SEAT_FLAG_KO_DURING_OPP_LAST_TURN, SEAT_FLAG_RETREATED,
    SEAT_FLAG_STADIUM_PLAYED, SEAT_FLAG_SUPPORTER_PLAYED, Zone, active_slot, bench_slot, deck_pile,
    discard_pile, hand_pile, is_active_slot, prize_pile, reveal_bit_for, reveal_pile,
    seat_slot_range, shuffle_buf_pile, slot_owner,
};
use crate::state::{PRIZE_REDUCTION_USED, STADIUM_ABILITY_USED};
use crate::view::{Action, ActionList};
use crate::vm::VmContext;
use crate::{CardId, ChanceSpec, MAX_CARDS, MAX_FRAMES, MatchOutcome, Seat, StepOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepError {
    NotAtDecision,
    NotAtChance,
    IllegalAction(Action),
    InvalidChanceOutcome { got: u16, max: u16 },
    MatchAlreadyTerminal,
    /// A bytecode program exhausted a bounded kernel resource.
    ResolutionLimit(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KoWindow {
    Main,
    Attack,
    Checkup,
}

/// Frame resume tags for multi-step prompts & chance continuations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum ResumeTag {
    None = 0,
    AfterAttack = 1,
    AttackConfusedFlip = 2,
    AttackBonusFlip = 3,
    AttackBenchSnipe = 4,
    AttackBenchCounters = 5,
    AttackSwitchSelf = 6,
    TrainerSwitchOpp = 7,
    TrainerHammerFlip = 8,
    TrainerHammerDiscardSlot = 9,
    TrainerHammerDiscardCard = 10,
    DeckSearchHand = 11,
    DeckSearchBench = 12,
    TopDeckSplit = 13,
    AfterCheckupPromote = 14,
    AfterMainPromote = 15,
    RetreatPayEnergy = 16,
    ShuffleThenDraw = 17,
    ShuffleThenMain = 18,
    VmExec = 19,
    VmConfirmTrigger = 20,
    AttackDamage = 21,
    EndTriggerSet = 22,
    EndDiscardSet = 23,
    AfterEndEffect = 24,
    PrivateSelection = 25,
    TriggerOrder = 26,
}

impl ResumeTag {
    pub(crate) const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::AfterAttack,
            2 => Self::AttackConfusedFlip,
            3 => Self::AttackBonusFlip,
            4 => Self::AttackBenchSnipe,
            5 => Self::AttackBenchCounters,
            6 => Self::AttackSwitchSelf,
            7 => Self::TrainerSwitchOpp,
            8 => Self::TrainerHammerFlip,
            9 => Self::TrainerHammerDiscardSlot,
            10 => Self::TrainerHammerDiscardCard,
            11 => Self::DeckSearchHand,
            12 => Self::DeckSearchBench,
            13 => Self::TopDeckSplit,
            14 => Self::AfterCheckupPromote,
            15 => Self::AfterMainPromote,
            16 => Self::RetreatPayEnergy,
            17 => Self::ShuffleThenDraw,
            18 => Self::ShuffleThenMain,
            19 => Self::VmExec,
            20 => Self::VmConfirmTrigger,
            21 => Self::AttackDamage,
            22 => Self::EndTriggerSet,
            23 => Self::EndDiscardSet,
            24 => Self::AfterEndEffect,
            25 => Self::PrivateSelection,
            26 => Self::TriggerOrder,
            _ => Self::None,
        }
    }
}

impl Action {
    /// Invoke the shared activated ability using the non-creature slot sentinel.
    pub const USE_STADIUM_ABILITY: Self = Self::UseAbility { slot: NONE_U8 };
}

impl MatchState {
    /// Advance deterministic kernel transitions until the next `Decision`,
    /// `Chance`, or `Terminal` boundary.
    pub fn advance(&mut self, spec: &MatchSpec) -> StepOutcome {
        loop {
            if matches!(
                self.phase(),
                Phase::Main | Phase::Checkup | Phase::TurnStartDraw
            ) || (self.phase() == Phase::AwaitPrompt
                && self.header.prompt_kind == PromptKind::PromoteBenched as u8)
            {
                self.update_bench_limits(spec);
                let priority = self.scratch[crate::state::BENCH_DISCARD_PRIORITY];
                let first = priority
                    .checked_sub(1)
                    .map_or(self.active_seat(), Seat::from_u8);
                for seat in [first, first.opponent()] {
                    if self.bench_count(seat) > self.current_bench_limit(spec, seat) as usize {
                        let mut resume = Frame32::default();
                        resume.flags[..3].copy_from_slice(&[
                            self.header.phase,
                            self.header.prompt_kind,
                            self.header.chooser,
                        ]);
                        self.push_frame(resume);
                        self.header.phase = Phase::AwaitPrompt as u8;
                        self.header.prompt_kind = PromptKind::DiscardExcessBench as u8;
                        self.header.chooser = seat as u8;
                        return StepOutcome::Decision { chooser: seat };
                    }
                }
                self.scratch[crate::state::BENCH_DISCARD_PRIORITY] = 0;
            }
            match self.phase() {
                Phase::Terminal => {
                    return StepOutcome::Terminal {
                        outcome: self.outcome().expect("terminal state must have outcome"),
                    };
                }
                Phase::SetupOpening => {
                    self.header.phase = Phase::AwaitChance as u8;
                    self.header.prompt_kind = PromptKind::None as u8;
                    self.header.chance_kind = ChanceKind::SetupShuffleAndDeal as u8;
                    self.header.chance_outcomes = 1;
                    return StepOutcome::Chance {
                        spec: ChanceSpec::OpeningDeal,
                        outcomes: 1,
                    };
                }
                Phase::SetupChooseActive => {
                    self.header.prompt_kind = PromptKind::SetupActive as u8;
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::SetupChooseBench => {
                    self.header.prompt_kind = PromptKind::SetupBench as u8;
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::SetupDealPrizes => {
                    if self.deal_prizes_and_maybe_prompt_mulligan(spec) {
                        return StepOutcome::Decision {
                            chooser: self.chooser(),
                        };
                    }
                    self.finish_setup_into_turn_one();
                }
                Phase::TurnStartDraw => {
                    self.start_turn_and_draw(spec);
                }
                Phase::Main => {
                    self.header.prompt_kind = PromptKind::MainAction as u8;
                    self.header.chooser = self.header.active_seat;
                    return StepOutcome::Decision {
                        chooser: self.active_seat(),
                    };
                }
                Phase::AwaitPrompt => {
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::AwaitChance => {
                    self.header.prompt_kind = PromptKind::None as u8;
                    return StepOutcome::Chance {
                        spec: self.current_chance_spec(),
                        outcomes: self.header.chance_outcomes,
                    };
                }
                Phase::Checkup => {
                    self.run_checkup(spec);
                }
            }
        }
    }

    fn current_chance_spec(&self) -> ChanceSpec {
        match ChanceKind::from_u8(self.header.chance_kind) {
            ChanceKind::SetupShuffleAndDeal | ChanceKind::SetupRedraw => ChanceSpec::OpeningDeal,
            ChanceKind::ShuffleDeck => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle {
                    seat,
                    pile_len: self.piles[deck_pile(seat)].len,
                }
            }
            ChanceKind::ShuffleHandToBottom => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle {
                    seat,
                    pile_len: self.piles[shuffle_buf_pile(seat)].len,
                }
            }
            ChanceKind::ShufflePrizesToBottom => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle { seat, pile_len: self.piles[prize_pile(seat)].len }
            }
            ChanceKind::VmRandomHandDiscard => ChanceSpec::UniformChoice,
            _ => ChanceSpec::FairCoin,
        }
    }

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
        let mut n = 0usize;
        let mut cur = self.piles[pile_idx].head;
        while cur != NONE_U8 {
            let d = spec.def_id_of(CardId(cur));
            if !out[..n].contains(&d) {
                out[n] = d;
                n += 1;
            }
            cur = self.cards[cur as usize].next;
        }
        n
    }

    fn collect_main_legal_actions(&self, spec: &MatchSpec, seat: Seat, list: &mut ActionList) {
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
        let has_open_bench = self.first_empty_bench_slot(seat).is_some();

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
                    if matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
                        && let Some(req_species) = def.evolves_from_species
                    {
                        for slot_idx in seat_slot_range(seat) {
                            let s = &self.board[slot_idx];
                            if s.is_occupied()
                                && s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN == 0
                                && ((turn > 2 && s.turn_entered < turn)
                                    || (is_active_slot(slot_idx) && self.root_effects(spec, slot_idx, |p| p == PassiveEffect::EvolveIgnoringTimingWhileActive).next().is_some())
                                    || self.stadium_effects(spec,slot_idx,|p|matches!(p,PassiveEffect::AllowSameTurnEvolution{..})).any(|p|matches!(p,PassiveEffect::AllowSameTurnEvolution { element } if turn > 2 && def.element == element && spec.def_of(CardId(s.root_card)).element == element)))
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
        for slot_idx in seat_slot_range(seat) {
            let s = &self.board[slot_idx];
            if !s.is_occupied() {
                continue;
            }
            let def = spec.def_of(CardId(s.root_card));
            if let Some(ab) = def.ability
                && !self.abilities_locked(spec, slot_idx)
                && !(ab.is_self_ko
                    && (0..self.board.len())
                        .any(|s| self.root_effects(spec, s, |p| p == PassiveEffect::LockSelfKoAbilities).next().is_some()))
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
        if !self.has_lasting_effect(EffectKind::CantRetreat, seat, act_slot.incarnation)
            && (flags & SEAT_FLAG_RETREATED) == 0
            && act_slot.is_occupied()
            && (act_slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
        {
            let cost = self.effective_retreat_cost(spec, act);
            let pool = self.attached_energy_pool(spec, act);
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
        self.collect_legal_attacks(spec, seat, list);

        list.push(Action::EndTurn);
    }

    pub(crate) fn collect_legal_attacks(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        list: &mut ActionList,
    ) {
        let turn = self.header.turn;
        let act = active_slot(seat);
        let act_slot = &self.board[act];
        if act_slot.is_occupied()
            && (act_slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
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
            let pool = self.attached_energy_pool(spec, act);
            for (i, maybe_atk) in self.attack_sources(spec, act).flat_map(|card| spec.def_of(card).attacks).enumerate() {
                if let Some(atk) = maybe_atk
                    && (turn > 1 || spec.format.allow_turn1_attack || atk.usable_turn_one_going_first)
                    && !self.has_lasting_effect(EffectKind::CantAttack, seat, act_slot.incarnation)
                    && !self.effects[..self.header.effect_len as usize]
                        .iter()
                        .any(|e| {
                            e.kind == EffectKind::CantUseAttackSlot as u8
                                && e.subject_incarnation == act_slot.incarnation
                                && e.param == i as u16
                        })
                    && self.attack_cost_met(spec,act,i,atk.cost,&pool)
                    && atk.program.is_none_or(|pid| {
                        self.eval_attack_program_preconditions(spec, seat, Some(act), None, pid, Some(i as u8))
                    })
                {
                    list.push(Action::Attack {
                        attack_idx: i as u8,
                    });
                }
            }
        }
    }

    fn trainer_effect_playable(&self, seat: Seat, effect: Option<SimpleEffect>) -> bool {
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

    fn collect_prompt_legal_actions(&self, spec: &MatchSpec, chooser: Seat, list: &mut ActionList) {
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
            PromptKind::DiscardExcessBench | PromptKind::PromoteBenched => {
                let limit = self.header.bench_limit[chooser as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(chooser, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            PromptKind::ChooseOpponentBenchSwitch => {
                let opp = chooser.opponent();
                let limit = self.header.bench_limit[opp as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(opp, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            PromptKind::ChooseOwnBenchSwitch => {
                let limit = self.header.bench_limit[chooser as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(chooser, b);
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            PromptKind::ChooseBenchSnipeTarget => {
                let opp = chooser.opponent();
                for s in seat_slot_range(opp) {
                    if self.board[s].is_occupied() {
                        list.push(Action::ChooseSlot { slot: s as u8 });
                    }
                }
            }
            PromptKind::ChooseBenchCounterTarget => {
                let opp = chooser.opponent();
                let limit = self.header.bench_limit[opp as usize] as usize;
                for b in 0..limit {
                    let s = bench_slot(opp, b);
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
            PromptKind::ChooseOpponentEnergyCard => {
                let frame = self.top_frame().expect("opp energy card frame");
                let target_slot = frame.flags[0] as usize;
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, target_slot, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
            }
            PromptKind::ChooseRetreatEnergy => {
                let act = active_slot(chooser);
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.distinct_attached_energy_defs(spec, act, &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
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
                let mut defs = [CardDefId(0); MAX_CARDS];
                let n = self.collect_distinct_pile_defs(spec, reveal_pile(chooser), &mut defs);
                for &def_id in &defs[..n] {
                    list.push(Action::ChooseCardDef { def_id });
                }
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

    fn checked_transition(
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

    fn resolve_action(&mut self, spec: &MatchSpec, action: Action) {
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

    fn resolve_chance(&mut self, spec: &MatchSpec, outcome_idx: u16) {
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

    // --- Internal execution helpers ---

    fn deal_opening_hand(&mut self, spec: &MatchSpec, seat: Seat) {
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

    fn return_mulligan_hand(&mut self, spec: &MatchSpec, seat: Seat) {
        self.header.mulligan_count[seat as usize] =
            self.header.mulligan_count[seat as usize].saturating_add(1);
        while let Some(cid) = self.pop_pile_front(hand_pile(seat)) {
            self.record_public_event(PUB_EVENT_MULLIGAN_REVEAL, seat, spec.def_id_of(cid));
            self.push_pile_back(deck_pile(seat), cid, Zone::Deck, 0);
        }
    }

    /// Deal prizes and, if net mulligans > 0, prompt the opponent for optional
    /// bonus draws (returning `true` if suspended at a mulligan prompt).
    fn deal_prizes_and_maybe_prompt_mulligan(&mut self, spec: &MatchSpec) -> bool {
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

    fn finish_setup_into_turn_one(&mut self) {
        // Joint simultaneous reveal of all setup Active + Bench placements!
        self.reveal_all_board_slots();
        self.header.turn = 1;
        self.header.active_seat = self.header.first_seat;
        self.header.chooser = self.header.first_seat;
        self.header.phase = Phase::TurnStartDraw as u8;
    }

    fn start_turn_and_draw(&mut self, spec: &MatchSpec) {
        let seat = self.active_seat();
        let turn = self.header.turn;
        self.expire_effects(turn, Phase::TurnStartDraw);

        let keep_ko = self.header.flags[seat as usize]
            & (SEAT_FLAG_KO_DURING_OPP_LAST_TURN | PRIZE_REDUCTION_USED);
        self.header.flags[seat as usize] = keep_ko;
        self.ability_group_used[seat as usize] = 0;
        for slot_idx in seat_slot_range(seat) {
            self.board[slot_idx].ability_used_mask = 0;
            self.board[slot_idx].flags &= !crate::state::SLOT_CANT_EVOLVE_THIS_TURN;
        }

        if let Some(cid) = self.pop_pile_front(deck_pile(seat)) {
            let keep_pub = self.deterministic_deck_pop_public(seat, cid);
            self.on_private_deck_pop_with_spec(Some(spec), seat, cid);
            let keep_mixed_mask = self.cards[cid.0 as usize].reveal_mask
                & (crate::state::REVEAL_MIXED_GROUP | crate::state::REVEAL_OWNER_GROUP_UNKNOWN);
            let keep_mixed_flags = if keep_mixed_mask & crate::state::REVEAL_MIXED_GROUP != 0 {
                self.cards[cid.0 as usize].flags
            } else {
                0
            };
            self.push_pile_back(
                hand_pile(seat),
                cid,
                Zone::Hand,
                reveal_bit_for(seat) | keep_pub | keep_mixed_mask,
            );
            if keep_mixed_flags != 0 {
                self.cards[cid.0 as usize].flags = keep_mixed_flags;
            }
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
                let keep_mixed_mask = self.cards[cid.0 as usize].reveal_mask
                    & (crate::state::REVEAL_MIXED_GROUP
                        | crate::state::REVEAL_OWNER_GROUP_UNKNOWN);
                let keep_mixed_flags = if keep_mixed_mask & crate::state::REVEAL_MIXED_GROUP != 0 {
                    self.cards[cid.0 as usize].flags
                } else {
                    0
                };
                self.push_pile_back(
                    hand_pile(seat),
                    cid,
                    Zone::Hand,
                    reveal_bit_for(seat) | keep_pub | keep_mixed_mask,
                );
                if keep_mixed_flags != 0 {
                    self.cards[cid.0 as usize].flags = keep_mixed_flags;
                }
                drawn += 1;
            } else {
                break;
            }
        }
        drawn
    }

    fn apply_main_action(&mut self, spec: &MatchSpec, seat: Seat, action: Action) {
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

    fn begin_retreat_payment(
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

    fn execute_simple_effect(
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

    pub(crate) fn record_attack(&mut self, spec: &MatchSpec, seat: Seat, def: CardDefId, slot: u8) {
        if spec.tracked_attacks.binary_search(&(def, slot)).is_err() {
            return;
        }
        let expiry = self.turn().saturating_add(3);
        if self.effects[..usize::from(self.header.effect_len)]
            .iter()
            .any(|e| {
                e.kind == EffectKind::AttackHistory as u8
                    && e.expiry_turn == expiry
                    && e.subject_seat == seat as u8
                    && e.param == def.0
                    && e.reserved[0] == slot
            })
        {
            return;
        }
        self.push_effect(Effect16 {
            kind: EffectKind::AttackHistory as u8,
            subject_seat: seat as u8,
            expiry_turn: expiry,
            expiry_phase: Phase::TurnStartDraw as u8,
            param: def.0,
            reserved: [slot, 0, 0, 0, 0],
            source_card: NONE_U8,
            ..Effect16::default()
        });
    }

    fn begin_attack_execution(&mut self, spec: &MatchSpec, seat: Seat, attack_idx: usize) {
        let act = active_slot(seat);
        let root_card = self.board[act].root_card;
        let inc = self.board[act].incarnation;
        let card = self.attack_sources(spec, act).nth(attack_idx / 2).unwrap();
        let atk = spec.def_of(card).attacks[attack_idx % 2].expect("legal attack");
        self.record_attack(spec, seat, spec.def_id_of(card), (attack_idx % 2) as u8);

        if let Some(pid) = atk.program {
            self.push_vm_program(
                spec,
                pid,
                seat,
                act as u8,
                NONE_U8,
                inc,
                root_card,
                VmContext::Attack,
            );
            self.top_frame_mut().expect("attack frame").flags[7] = attack_idx as u8 + 1;
            self.run_vm_loop(spec);
            return;
        }

        self.execute_legacy_attack_effect(spec, seat, act, atk);
    }

    pub(crate) fn execute_legacy_attack_effect(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        act: usize,
        atk: AttackDef,
    ) {
        match atk.effect {
            AttackEffect::CoinFlipBonusDamage { bonus_damage } => {
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::AttackBonusFlip as u8,
                    ..Frame32::default()
                };
                frame.regs[0] = atk.base_damage;
                frame.regs[1] = bonus_damage;
                self.push_frame(frame);
                self.header.phase = Phase::AwaitChance as u8;
                self.header.prompt_kind = PromptKind::None as u8;
                self.header.chance_kind = ChanceKind::CoinFlipAttackBonus as u8;
                self.header.chance_outcomes = 2;
            }
            AttackEffect::BenchSnipe { damage } => {
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::AttackBenchSnipe as u8,
                    ..Frame32::default()
                };
                frame.regs[0] = damage;
                self.push_frame(frame);
                self.header.chooser = seat as u8;
                self.header.prompt_kind = PromptKind::ChooseBenchSnipeTarget as u8;
                self.header.phase = Phase::AwaitPrompt as u8;
            }
            effect => {
                let (operation, argument) = match effect {
                    AttackEffect::None => (0, 0),
                    AttackEffect::DistributeBenchCounters { counters } => (1, counters),
                    AttackEffect::LockOpponentItemsNextTurn => (2, 0),
                    AttackEffect::SwitchSelfWithBench => (3, 0),
                    AttackEffect::ConfuseOpponentActive => (4, 0),
                    AttackEffect::DrawAfterAttack { count } => (5, count),
                    _ => unreachable!(),
                };
                self.apply_active_attack_damage(spec, seat, atk.base_damage);
                if self.pending_damage() {
                    self.top_frame_mut().unwrap().flags[3..5].copy_from_slice(&[operation, argument]);
                } else {
                    self.finish_legacy_hit(spec, seat, act, operation, argument);
                }
            }
        }
    }

    fn finish_legacy_hit(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        act: usize,
        operation: u8,
        argument: u8,
    ) {
        match operation {
            0 => self.finish_attack_phase(spec),
            1 => {
                let opp = seat.opponent();
                let blocked_by_stadium = self.stadium_blocks_bench_counters(spec);
                if argument > 0 && !blocked_by_stadium && self.bench_count(opp) > 0 {
                    let mut frame = Frame32 {
                        actor_seat: seat as u8,
                        resume_tag: ResumeTag::AttackBenchCounters as u8,
                        ..Frame32::default()
                    };
                    frame.flags[0] = argument;
                    self.push_frame(frame);
                    self.header.chooser = seat as u8;
                    self.header.prompt_kind = PromptKind::ChooseBenchCounterTarget as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                } else {
                    self.finish_attack_phase(spec);
                }
            }
            2 => {
                self.push_effect(Effect16 {
                    subject_incarnation: 0,
                    expiry_turn: self.header.turn.saturating_add(2),
                    param: 0,
                    source_card: self.board[act].root_card,
                    kind: EffectKind::ItemLock as u8,
                    subject_seat: seat.opponent() as u8,
                    expiry_phase: Phase::TurnStartDraw as u8,
                    flags: 0,
                    reserved: [0; 5],
                });
                self.finish_attack_phase(spec);
            }
            3 => {
                if self.bench_count(seat) > 0 {
                    self.push_frame(Frame32 {
                        actor_seat: seat as u8,
                        resume_tag: ResumeTag::AttackSwitchSelf as u8,
                        ..Frame32::default()
                    });
                    self.header.chooser = seat as u8;
                    self.header.prompt_kind = PromptKind::ChooseOwnBenchSwitch as u8;
                    self.header.phase = Phase::AwaitPrompt as u8;
                } else {
                    self.finish_attack_phase(spec);
                }
            }
            4 => {
                let opp_act = active_slot(seat.opponent());
                if !self.attack_effect_shield(spec, opp_act) {
                    self.apply_special_condition(spec, opp_act, COND_CONFUSED);
                }
                self.finish_attack_phase(spec);
            }
            5 => {
                self.draw_cards_with_spec(Some(spec), seat, argument as usize);
                self.finish_attack_phase(spec);
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn apply_active_attack_damage(
        &mut self,
        spec: &MatchSpec,
        attacker_seat: Seat,
        base_damage: u16,
    ) {
        self.deal_attack_damage(
            spec,
            attacker_seat,
            active_slot(attacker_seat.opponent()),
            base_damage,
            false,
        );
    }

    fn filtered_attack_shield(&self, spec: &MatchSpec, target: usize, source: usize) -> bool {
        self.effects[..usize::from(self.header.effect_len)]
            .iter()
            .any(|e| {
                if e.kind != EffectKind::PreventDamageAndEffectsFromFilter as u8
                    || e.subject_incarnation != self.board[target].incarnation
                    || slot_owner(source) == slot_owner(target)
                {
                    return false;
                }
                let pc = u16::from_le_bytes([e.reserved[0], e.reserved[1]]);
                match spec.program(crate::ProgramId(e.param)).instrs[usize::from(pc)] {
                    crate::Instr::ApplySlotLock {
                        kind: crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(f),
                        ..
                    }
                    | crate::Instr::ApplyHostLock {
                        kind: crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(f),
                        ..
                    } => self.slot_matches_board_filter(spec, source, f),
                    _ => false,
                }
            })
    }

    pub(crate) fn attack_effect_shield(&self, spec: &MatchSpec, slot: usize) -> bool {
        if !self.board[slot].is_occupied() {
            return false;
        }
        let host_elem = spec.def_of(CardId(self.board[slot].root_card)).element;
        let source = self
            .top_frame()
            .filter(|f| f.resume_tag == ResumeTag::VmExec as u8 && f.flags[7] != 0)
            .and_then(|f| self.resolve_host_slot(f))
            .unwrap_or(active_slot(self.active_seat()));
        self.filtered_attack_shield(spec, slot, source) || self.has_lasting_effect(
            EffectKind::PreventDamageAndEffectsHost,
            slot_owner(slot),
            self.board[slot].incarnation,
        ) || self.host_passives(spec, slot).any(|p| match p {
            PassiveEffect::PreventOppAttackEffects
            | PassiveEffect::PreventOppAttackAndAbilityEffects => true,
            PassiveEffect::PreventBenchDamageAndEffectsToSelf => !is_active_slot(slot),
            PassiveEffect::PreventOppAttackEffectsIfElement { element } => host_elem == element,
            _ => false,
        }) || seat_slot_range(slot_owner(slot)).any(|source| !self.root_is_concealed(source) && self.root_effects(spec,source,|p|matches!(p,PassiveEffect::PreventBenchDamageAndEffectsAll|PassiveEffect::PreventOppAttackEffectsForBoardFilter{..})).any(|p|match p {
            PassiveEffect::PreventBenchDamageAndEffectsAll => !is_active_slot(slot),
            PassiveEffect::PreventOppAttackEffectsForBoardFilter { filter } => self.slot_matches_board_filter(spec, slot, filter),
            _ => false,
        }))
    }

    pub(crate) fn ability_effect_shield(&self, spec: &MatchSpec, slot: usize) -> bool {
        self.board[slot].is_occupied()
            && self
                .host_passives(spec, slot)
                .any(|p| p == PassiveEffect::PreventOppAttackAndAbilityEffects)
    }

    pub(crate) fn deal_attack_damage(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        target: usize,
        base: u16,
        ignore_defender_effects: bool,
    ) {
        self.deal_attack_damage_opts(
            spec,
            actor,
            target,
            base,
            ignore_defender_effects,
            (true, true),
        );
    }

    pub(crate) fn deal_attack_damage_opts(
        &mut self,
        spec: &MatchSpec,
        actor: Seat,
        target: usize,
        base: u16,
        ignore_defender_effects: bool,
        (apply_weakness, apply_resistance): (bool, bool),
    ) {
        let source = match self.top_frame() {
            Some(f) if f.resume_tag == ResumeTag::VmExec as u8 && f.flags[7] != 0 => {
                let Some(slot) = self.resolve_host_slot(f) else {
                    return;
                };
                slot
            }
            _ => active_slot(actor),
        };
        if base == 0 || !self.board[source].is_occupied() || !self.board[target].is_occupied() {
            return;
        }
        let attacker = spec.def_of(CardId(self.board[source].root_card));
        let defender = spec.def_of(CardId(self.board[target].root_card));
        if !ignore_defender_effects
            && (self.has_lasting_effect(
                EffectKind::PreventDamageAndEffectsHost,
                slot_owner(target),
                self.board[target].incarnation,
            ) || self.has_lasting_effect(
                if attacker.is_basic_creature() { EffectKind::PreventDamageFromBasic } else { EffectKind::PreventDamageFromEvolution },
                slot_owner(target), self.board[target].incarnation,
            ) || self.filtered_attack_shield(spec,target,source) || self.is_bench_attack_damage_prevented(spec, target)
                || self.host_passives(spec, target).any(|p| match p {
                    PassiveEffect::PreventBenchDamageToSelf => !is_active_slot(target),
                    PassiveEffect::PreventDamageFromOppRuleBox => attacker.has_rule_box,
                    PassiveEffect::PreventDamageFromOppBoardFilter(filter) => slot_owner(target) != actor
                        && self.slot_matches_board_filter_from(spec, source, filter, Some(defender.species_id)),
                    PassiveEffect::PreventDamageFromOppWithAbility => {
                        self.has_ability(spec, source)
                    }
                    _ => false,
                }))
        {
            return;
        }
        let mut damage = base;
        for effect in &self.effects[..self.header.effect_len as usize] {
            if effect.kind == EffectKind::TurnDamageBoost as u8
                && effect.subject_seat == actor as u8
            {
                let pc = u16::from_le_bytes([effect.reserved[0], effect.reserved[1]]);
                if let crate::Instr::AddTurnDamageBoost {
                    attacker_filter,
                    defender_filter,
                    amount,
                } = spec.program(crate::ProgramId(effect.param)).instrs[pc as usize]
                    && self.slot_matches_board_filter(spec, source, attacker_filter)
                    && self.slot_matches_board_filter(spec, target, defender_filter)
                {
                    damage = damage.saturating_add(amount);
                }
            }
        }
        if is_active_slot(target) {
            for s in seat_slot_range(actor) {
                if self.root_is_concealed(s) {
                    continue;
                }
                for effect in self.root_effects(spec,s,|p|matches!(p,PassiveEffect::DamageBoostForTrait{..}|PassiveEffect::DamageBoostForTraitExcludingSelf{..})) { match effect {
                    PassiveEffect::DamageBoostForTrait { trait_mask, amount }
                        if attacker.trait_mask & trait_mask != 0 =>
                    {
                        damage = damage.saturating_add(amount);
                    }
                    PassiveEffect::DamageBoostForTraitExcludingSelf { trait_mask, amount }
                        if attacker.trait_mask & trait_mask != 0
                            && spec.def_of(CardId(self.board[s].root_card)).species_id
                                != attacker.species_id =>
                    {
                        damage = damage.saturating_add(amount);
                    }
                    _ => {}
                }}
            }
            let boost=|p|matches!(p,PassiveEffect::DamageBoostForBoardFilter{..});
            let bodies = (0..self.board.len())
                .filter(|&s| self.board[s].is_occupied() && !self.root_is_concealed(s))
                .flat_map(|s| { let card=self.board[s].root_card; self.root_effects(spec,s,boost).map(move |p|(p,slot_owner(s),card)) });
            let stadium=self.stadium_effects(spec,source,boost).map(|p|(p,Seat::from_u8(self.header.stadium_owner),self.header.stadium_card));
            let mut applied = [(0, PassiveEffect::None); 2*(crate::MAX_BOARD_SLOTS + 1)];
            let mut n = 0;
            for (passive, owner, card) in bodies.chain(stadium) {
                let provider = (spec.def_of(CardId(card)).species_id, passive);
                if let PassiveEffect::DamageBoostForBoardFilter { filter, amount, non_stacking, both_players } = passive
                    && (owner == actor || both_players)
                    && self.slot_matches_board_filter(spec, source, filter)
                    && !(non_stacking && applied[..n].contains(&provider))
                {
                    damage = damage.saturating_add(amount);
                    if non_stacking {
                        applied[n] = provider;
                        n += 1;
                    }
                }
            }
            for card in self.attachments(source) {
                if let crate::spec::EnergyProvision::ElementActiveDamageBonus { element, amount } = spec.def_of(card).energy_provision
                    && attacker.element == element
                { damage = damage.saturating_add(amount); }
            }
            for p in self.host_passives(spec, source) {
                match p {
                    PassiveEffect::HostAttackModifiersForTrait { trait_mask, damage: bonus, .. }
                        if attacker.trait_mask & trait_mask != 0 => damage = damage.saturating_add(bonus),
                    PassiveEffect::HostDamageBoostVsFilter { defender, require_non_rule_box, amount }
                        if (!require_non_rule_box || !attacker.has_rule_box) && self.slot_matches_board_filter(spec, target, defender) =>
                            damage = damage.saturating_add(amount),
                    _ => {}
                }
                if let PassiveEffect::ActiveDamageBoostWhileCondition { cond, amount } = p
                    && self.eval_condition(spec, actor, Some(source), 0, cond)
                {
                    damage = damage.saturating_add(amount);
                }
            }
        }
        for effect in &self.effects[..self.header.effect_len as usize] {
            if effect.kind == EffectKind::OutgoingDamagePenalty as u8
                && effect.subject_incarnation == self.board[source].incarnation
            {
                damage = damage.saturating_sub(effect.param);
            }
        }
        if is_active_slot(target) {
            if apply_weakness && (ignore_defender_effects || !self.has_lasting_effect(EffectKind::NoWeakness,slot_owner(target),self.board[target].incarnation)) {
                let weakness = (0..self.board.len())
                    .find_map(|s|self.root_effects(spec,s,|p|matches!(p,PassiveEffect::WeaknessOverrideTo{..}|PassiveEffect::OppWeaknessOverrideTo{..})).find_map(|p|match p {
                        PassiveEffect::WeaknessOverrideTo {
                            target_element,
                            new_weakness,
                        } if target_element == defender.element => Some(new_weakness),
                        PassiveEffect::OppWeaknessOverrideTo {
                            target_element,
                            new_weakness,
                        } if target_element == defender.element
                            && slot_owner(s) != slot_owner(target) =>
                        {
                            Some(new_weakness)
                        }
                        _ => None,
                    }))
                    .or(defender.weakness);
                if weakness == Some(attacker.element) {
                    damage = damage.saturating_mul(2);
                }
            }
            if apply_resistance && defender.resistance == Some(attacker.element) {
                damage = damage.saturating_sub(30);
            }
        }
        if !ignore_defender_effects {
            for effect in &self.effects[..usize::from(self.header.effect_len)] {
                if effect.kind == EffectKind::IncreaseDamageTaken as u8 && effect.subject_incarnation == self.board[target].incarnation && slot_owner(source) != slot_owner(target) { damage = damage.saturating_add(effect.param); }
            }
            damage = self.apply_host_attack_reduction(spec, target, damage);
        }
        if !ignore_defender_effects && slot_owner(target) != actor {
            for p in self.host_passives(spec, target) {
                if let PassiveEffect::DamageReductionFromTraitIfHostWithoutTrait {
                    attacker_trait,
                    excluded_host_trait,
                    amount,
                } = p
                    && attacker.trait_mask & attacker_trait != 0
                    && defender.trait_mask & excluded_host_trait == 0
                {
                    damage = damage.saturating_sub(amount);
                }
            }
            for p in self.stadium_effects(spec,target,|p|matches!(p,PassiveEffect::DamageReductionForElementStadium{..})) {
                if let PassiveEffect::DamageReductionForElementStadium{element,amount}=p && defender.element==element {damage=damage.saturating_sub(amount);}
            }
            let target_owner = slot_owner(target) as u8;
            let target_inc = self.board[target].incarnation;
            for effect in &self.effects[..self.header.effect_len as usize] {
                if effect.kind == EffectKind::ReduceDamageTakenHost as u8
                    && effect.subject_seat == target_owner
                    && effect.subject_incarnation == target_inc
                {
                    damage = damage.saturating_sub(effect.param);
                }
            }
        }
        let attacking_card = self
            .top_frame()
            .filter(|f| {
                f.resume_tag == ResumeTag::VmExec as u8
                    && f.flags[7] != 0
                    && f.source_card < self.header.card_count
            })
            .map_or(CardId(self.board[source].root_card), |f| {
                CardId(f.source_card)
            });
        self.resolve_calculated_hit(
            spec,
            source,
            target,
            damage,
            spec.def_of(attacking_card).is_tera,
            ignore_defender_effects,
        );
    }

    pub(crate) fn resolve_calculated_hit(
        &mut self,
        spec: &MatchSpec,
        source: usize,
        target: usize,
        damage: u16,
        attacking_is_tera: bool,
        ignore_defender_effects: bool,
    ) {
        if damage == 0 {
            return;
        }
        if !ignore_defender_effects {
            let prevent = self
                .host_passives(spec, target)
                .any(|p| p == PassiveEffect::CoinFlipPreventAttackDamage);
            let hp = self.effective_hp(spec, target);
            let lethal = self.board[target].damage < hp
                && self.board[target].damage.saturating_add(damage) >= hp
                && self.board[target].flags & crate::state::SLOT_EFFECT_KO == 0;
            let survive = if lethal {
                self.host_passives(spec, target)
                    .find_map(|p| match p {
                        PassiveEffect::CoinFlipSurviveKo { hp_left } => Some(hp_left.min(hp)),
                        _ => None,
                    })
                    .unwrap_or(0)
            } else {
                0
            };
            if prevent || survive > 0 {
                let mut frame = Frame32 {
                    resume_tag: ResumeTag::AttackDamage as u8,
                    actor_seat: slot_owner(source) as u8,
                    ..Frame32::default()
                };
                frame.flags[..3].copy_from_slice(&[
                    source as u8,
                    target as u8,
                    u8::from(attacking_is_tera),
                ]);
                frame.regs[..2].copy_from_slice(&[damage, survive]);
                self.push_frame(frame);
                self.queue_damage_coin(if prevent {
                    ChanceKind::DamagePreventCoin
                } else {
                    ChanceKind::KoSurviveCoin
                });
                return;
            }
        }
        self.commit_attack_hit(spec, source, target, damage, attacking_is_tera);
    }

    pub(crate) fn queue_damage_coin(&mut self, kind: ChanceKind) {
        self.header.phase = Phase::AwaitChance as u8;
        self.header.prompt_kind = PromptKind::None as u8;
        self.header.chance_kind = kind as u8;
        self.header.chance_outcomes = 2;
    }

    pub(crate) fn pending_damage(&self) -> bool {
        self.top_frame()
            .is_some_and(|f| f.resume_tag == ResumeTag::AttackDamage as u8)
    }

    fn lethal_prize_reduction(&self, spec: &MatchSpec, target: usize, source: usize) -> u8 {
        let owner = slot_owner(target);
        if owner == slot_owner(source) {
            return 0;
        }
        let mut stacked = 0u8;
        let mut unique = false;
        for provider in seat_slot_range(owner) {
            if self.root_is_concealed(provider) {
                continue;
            }
            for effect in self.root_effects(spec, provider, |p| {
                matches!(p, PassiveEffect::ReducePrizeTakenForFilter { .. })
            }) {
                if let PassiveEffect::ReducePrizeTakenForFilter {
                    victim,
                    attacker,
                    non_stacking,
                } = effect
                    && self.slot_matches_board_filter(spec, target, victim)
                    && self.slot_matches_board_filter(spec, source, attacker)
                {
                    if non_stacking {
                        unique = true;
                    } else {
                        stacked += 1;
                    }
                }
            }
        }
        stacked + u8::from(unique)
    }

    fn commit_attack_hit(
        &mut self,
        spec: &MatchSpec,
        source: usize,
        target: usize,
        damage: u16,
        attacking_is_tera: bool,
    ) {
        let hp = self.effective_hp(spec, target);
        let prior = self.board[target].damage;
        self.board[target].damage = prior.saturating_add(damage);
        if prior < hp && self.board[target].flags & crate::state::SLOT_EFFECT_KO == 0 {
            // Record the cause of this lethal crossing, or clear a stale marker.
            if self.board[target].damage >= hp {
                self.board[target].lethal_prize_reduction =
                    self.lethal_prize_reduction(spec, target, source);
                self.board[target].lethal_attacker = self.board[source].incarnation;
                self.board[target].flags |= crate::state::SLOT_KO_BY_ATTACK_DAMAGE;
                if attacking_is_tera {
                    self.board[target].flags |= crate::state::SLOT_KO_BY_TERA_ATTACK_DAMAGE;
                } else {
                    self.board[target].flags &= !crate::state::SLOT_KO_BY_TERA_ATTACK_DAMAGE;
                }
            } else {
                self.board[target].lethal_prize_reduction = 0;
                self.board[target].lethal_attacker = 0;
                self.board[target].flags &= !(crate::state::SLOT_KO_TRIGGER_QUEUED
                    | crate::state::SLOT_KO_BY_ATTACK_DAMAGE
                    | crate::state::SLOT_KO_BY_TERA_ATTACK_DAMAGE);
            }
        }
        if damage > 0 && is_active_slot(target) && slot_owner(source) != slot_owner(target) {
            self.capture_active_damaged_tool_triggers(spec, target, self.board[source].incarnation);
        }
    }

    pub(crate) fn apply_host_attack_reduction(
        &self,
        spec: &MatchSpec,
        slot: usize,
        damage: u16,
    ) -> u16 {
        self.host_passives(spec, slot)
            .fold(damage, |remaining, p| match p {
                PassiveEffect::DamageReductionFromAttacks { amount } => {
                    remaining.saturating_sub(amount)
                }
                _ => remaining,
            })
    }

    pub(crate) fn has_ability(&self, spec: &MatchSpec, slot: usize) -> bool {
        let def = spec.def_of(CardId(self.board[slot].root_card));
        !self.abilities_locked(spec, slot) && def.has_printed_ability()
    }
    pub(crate) fn is_bench_attack_damage_prevented(
        &self,
        spec: &MatchSpec,
        target_slot: usize,
    ) -> bool {
        if is_active_slot(target_slot) || !self.board[target_slot].is_occupied() {
            return false;
        }
        let target_def = spec.def_of(CardId(self.board[target_slot].root_card));
        target_def.is_tera
            || self.attachments(target_slot).any(|c| {
                spec.def_of(c).energy_provision
                    == crate::spec::EnergyProvision::ElementBenchDamageShield(target_def.element)
            })
            || seat_slot_range(slot_owner(target_slot)).any(|s| {
                !self.root_is_concealed(s)
                    && self.root_effects(spec,s,|p|matches!(p,PassiveEffect::PreventBenchDamageAndEffectsToSelf|PassiveEffect::PreventBenchDamageAndEffectsAll|PassiveEffect::PreventBenchAttackDamageNonRuleBox)).any(|p|match p {
                        PassiveEffect::PreventBenchDamageAndEffectsToSelf => s == target_slot,
                        PassiveEffect::PreventBenchDamageAndEffectsAll => true,
                        PassiveEffect::PreventBenchAttackDamageNonRuleBox => {
                            !target_def.has_rule_box
                        }
                        _ => false,
                    })
            })
    }

    pub(crate) fn stadium_blocks_bench_counters(&self, spec: &MatchSpec) -> bool {
        if self.header.stadium_card == NONE_U8 {
            return false;
        }
        self.stadium_has(spec, PassiveEffect::PreventBenchCountersStadium)
    }

    fn apply_prompt_action(&mut self, spec: &MatchSpec, chooser: Seat, action: Action) {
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

    fn queue_deck_shuffle(&mut self, seat: Seat, resume: ResumeTag) {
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

    fn finish_attack_phase(&mut self, spec: &MatchSpec) {
        if self.pending_damage() {
            return;
        }
        self.finish_vm_or_triggers(spec, VmContext::Attack);
    }

    /// Simultaneous KO capture -> full cohort removal -> prize awards -> win-condition
    /// check -> promotion priority (next-turn player first on end-of-turn KOs).
    pub(crate) fn resolve_knockouts(
        &mut self,
        spec: &MatchSpec,
        window: KoWindow,
        resume_tag: ResumeTag,
    ) -> bool {
        let mut ko_slots = [NONE_U8; 18];
        let mut ko_owners = [Seat::P0; 18];
        let mut ko_prizes = [0u8; 18];
        let mut ko_len = 0usize;

        let mut reduction_used = [false; 2];
        let mut attack_ko = [false; 2];
        let mut attack_ko_traits = [0u32; 2];
        // 1. Capture entire KO cohort before mutating board.
        for (slot_idx, s) in self.board.iter().enumerate() {
            if !s.is_occupied() {
                continue;
            }
            let def = spec.def_of(CardId(s.root_card));
            if s.damage >= self.effective_hp(spec, slot_idx) || s.flags & crate::state::SLOT_EFFECT_KO != 0 {
                ko_slots[ko_len] = slot_idx as u8;
                ko_owners[ko_len] = slot_owner(slot_idx);
                let owner = slot_owner(slot_idx);
                if window != KoWindow::Checkup && owner == self.active_seat().opponent()
                    && s.flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE != 0
                {
                    attack_ko[owner as usize] = true;
                    attack_ko_traits[owner as usize] |= def.trait_mask;
                }
                let reduce = s.flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE != 0
                    && owner != self.active_seat()
                    && !reduction_used[owner as usize]
                    && self.header.flags[owner as usize] & PRIZE_REDUCTION_USED == 0
                    && self
                        .host_passives(spec, slot_idx)
                        .any(|p| p == PassiveEffect::ReducePrizeTakenByOneOncePerGame);
                let trait_reduce = s.flags & crate::state::SLOT_KO_BY_ATTACK_DAMAGE != 0
                    && owner != self.active_seat()
                    && self.host_passives(spec, slot_idx).any(|p| {
                        matches!(p, PassiveEffect::ReducePrizeTakenByOneForTrait { trait_mask }
                            if def.trait_mask & trait_mask != 0)
                    });
                let extra_tera_prize = s.flags & crate::state::SLOT_KO_BY_TERA_ATTACK_DAMAGE != 0
                    && owner != self.active_seat()
                    && is_active_slot(slot_idx)
                    && self.has_lasting_effect(
                        EffectKind::ExtraPrizeOnActiveKoIfTera,
                        self.active_seat(),
                        0,
                    );
                ko_prizes[ko_len] = def
                    .prize_value
                    .saturating_add(u8::from(extra_tera_prize))
                    .saturating_sub(u8::from(reduce))
                    .saturating_sub(u8::from(trait_reduce))
                    .saturating_sub(s.lethal_prize_reduction);
                reduction_used[owner as usize] |= reduce;
                ko_len += 1;
            }
        }

        for slot in &mut self.board {
            slot.lethal_prize_reduction = 0;
            slot.lethal_attacker = 0;
            slot.flags &= !(crate::state::SLOT_KO_TRIGGER_QUEUED | crate::state::SLOT_KO_BY_ATTACK_DAMAGE
                | crate::state::SLOT_KO_BY_TERA_ATTACK_DAMAGE);
        }
        for (seat, used) in reduction_used.into_iter().enumerate() {
            if used {
                self.header.flags[seat] |= PRIZE_REDUCTION_USED;
            }
        }
        if ko_len == 0 {
            return false;
        }

        // 2. Remove ALL KO'd creatures & attachments to Discard simultaneously.
        let active = self.active_seat();
        for i in 0..ko_len {
            let slot_idx = ko_slots[i] as usize;
            let owner = ko_owners[i];
            // Only attribute opponent-turn KOs (NEVER own-turn self-KO or Checkup KO).
            if window != KoWindow::Checkup && owner == active.opponent() {
                self.header.flags[owner as usize] |= SEAT_FLAG_KO_BY_OPP_THIS_TURN;
                self.header.ko_by_attack[owner as usize] |= attack_ko[owner as usize];
                self.ko_attack_traits[owner as usize] |= attack_ko_traits[owner as usize];
                self.ko_traits[owner as usize] |= spec.def_of(CardId(self.board[slot_idx].root_card)).trait_mask;
            }
            self.clear_slot_to_pile(
                slot_idx,
                discard_pile(owner),
                Zone::Discard,
                REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
            );
        }

        // 3. Award prizes after full cohort removal.
        for i in 0..ko_len {
            let opp = ko_owners[i].opponent();
            for _ in 0..ko_prizes[i].min(self.piles[prize_pile(opp)].len) {
                if let Some(p_cid) = self.pop_pile_front(prize_pile(opp)) {
                    self.on_private_group_pop_with_spec(Some(spec), prize_pile(opp), p_cid);
                    let visibility = self.cards[p_cid.0 as usize].reveal_mask | reveal_bit_for(opp);
                    self.push_pile_back(hand_pile(opp), p_cid, Zone::Hand, visibility);
                }
            }
        }

        // 4. Evaluate simultaneous win conditions.
        let mut p0_wins = 0u8;
        let mut p1_wins = 0u8;
        if self.piles[prize_pile(Seat::P0)].len == 0 {
            p0_wins += 1;
        }
        if self.piles[prize_pile(Seat::P1)].len == 0 {
            p1_wins += 1;
        }
        let p0_no_board =
            !self.board[active_slot(Seat::P0)].is_occupied() && self.bench_count(Seat::P0) == 0;
        let p1_no_board =
            !self.board[active_slot(Seat::P1)].is_occupied() && self.bench_count(Seat::P1) == 0;
        if p1_no_board {
            p0_wins += 1;
        }
        if p0_no_board {
            p1_wins += 1;
        }

        if p0_wins > 0 || p1_wins > 0 {
            let outcome = if p0_wins > p1_wins {
                MatchOutcome::Winner(Seat::P0)
            } else if p1_wins > p0_wins {
                MatchOutcome::Winner(Seat::P1)
            } else if self.header.turn_limit == 0 {
                // Standard2026_02 equal win-condition tie -> 6-prize tiebreaker game.
                MatchOutcome::SuddenDeathTiebreak
            } else {
                MatchOutcome::Draw
            };
            self.set_terminal(outcome);
            return true;
        }

        // 5. Queue replacement promotions.
        //    Official Advanced Manual p.12: on Attack/Checkup KOs, the player taking the
        //    NEXT turn promotes first; on Main-phase KOs, the current turn player promotes first.
        let mut mask = 0u8;
        for seat in [Seat::P0, Seat::P1] {
            if !self.board[active_slot(seat)].is_occupied() && self.bench_count(seat) > 0 {
                mask |= 1 << (seat as u8);
            }
        }
        if mask != 0 {
            let first_promoter = match window {
                KoWindow::Main => active,
                KoWindow::Attack | KoWindow::Checkup => active.opponent(),
            };
            self.header.pending_promote_mask = mask;
            let mut frame = Frame32 {
                actor_seat: first_promoter as u8,
                resume_tag: resume_tag as u8,
                ..Frame32::default()
            };
            frame.flags[0] = first_promoter as u8;
            self.push_frame(frame);
            self.continue_pending_promotions_or_resume(spec);
            return true;
        }
        false
    }

    pub(crate) fn continue_pending_promotions_or_resume(&mut self, spec: &MatchSpec) {
        let first_promoter = self
            .top_frame()
            .map_or(self.active_seat(), |f| Seat::from_u8(f.flags[0]));
        let second_promoter = first_promoter.opponent();
        let next_seat = if (self.header.pending_promote_mask & (1 << (first_promoter as u8))) != 0 {
            Some(first_promoter)
        } else if (self.header.pending_promote_mask & (1 << (second_promoter as u8))) != 0 {
            Some(second_promoter)
        } else {
            None
        };
        if let Some(seat) = next_seat {
            self.header.chooser = seat as u8;
            self.header.prompt_kind = PromptKind::PromoteBenched as u8;
            self.header.phase = Phase::AwaitPrompt as u8;
        } else {
            let frame = self.pop_frame().expect("promote resume frame");
            match ResumeTag::from_u8(frame.resume_tag) {
                ResumeTag::AfterAttack => {
                    self.finish_vm_or_triggers(spec, VmContext::Attack);
                }
                ResumeTag::AfterEndEffect => self.continue_end_effects(spec),
                ResumeTag::AfterCheckupPromote => {
                    self.advance_to_next_turn();
                }
                ResumeTag::AfterMainPromote => {
                    self.finish_vm_or_triggers(spec, VmContext::Main);
                }
                _ => {
                    self.header.checkup_stage = 0;
                    self.header.phase = Phase::Checkup as u8;
                }
            }
        }
    }

    /// Official between-turns Checkup sequence:
    /// 0: Poison (+10 to each Poisoned Active)
    /// 1: Burn (+20 + coin flip to cure, per Burned Active)
    /// 2: Asleep (coin flip to wake, per Asleep Active)
    /// 3: Paralyzed (auto-clears on ending active seat's Active)
    /// 4: Checkup KO resolution -> advance turn
    fn begin_end_effects(&mut self, spec: &MatchSpec) -> bool {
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

    fn collect_end_effects(&self, spec: &MatchSpec, actions: &mut ActionList) {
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

    fn resolve_end_effect(&mut self, spec: &MatchSpec, action: Action) {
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

    fn run_checkup(&mut self, spec: &MatchSpec) {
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

    fn queue_checkup_flip(&mut self, seat: Seat, slot: u8, kind: ChanceKind) {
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

    fn advance_to_next_turn(&mut self) {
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
            slot.flags &=
                !(crate::state::SLOT_CANT_EVOLVE_THIS_TURN | crate::state::SLOT_MOVED_TO_ACTIVE);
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

    pub(crate) fn push_frame(&mut self, frame: Frame32) {
        let idx = self.header.frame_len as usize;
        assert!(idx < MAX_FRAMES, "MatchState frame stack overflow");
        self.frames[idx] = frame;
        self.header.frame_len += 1;
    }

    pub(crate) fn pop_frame(&mut self) -> Option<Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        self.header.frame_len -= 1;
        let idx = self.header.frame_len as usize;
        let f = self.frames[idx];
        self.frames[idx] = Frame32::default();
        Some(f)
    }

    pub(crate) fn top_frame(&self) -> Option<&Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        Some(&self.frames[(self.header.frame_len - 1) as usize])
    }

    pub(crate) fn top_frame_mut(&mut self) -> Option<&mut Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        Some(&mut self.frames[(self.header.frame_len - 1) as usize])
    }

    pub fn total_card_count(&self) -> usize {
        self.header.card_count as usize
    }

    /// Gated oracle-support inspection helper (unavailable in production policy/env crates).
    #[cfg(any(test, feature = "oracle-support"))]
    pub fn debug_pile_card_defs(&self, spec: &MatchSpec, pile_idx: usize) -> Vec<CardDefId> {
        let mut buf = [CardId(0); MAX_CARDS];
        let n = self.collect_pile(pile_idx, &mut buf);
        buf[..n].iter().map(|&c| spec.def_id_of(c)).collect()
    }
}

pub(crate) fn encode_filter(filter: CardFilter) -> (u8, u32) {
    match filter {
        CardFilter::Pred(id) => (43, u32::from(id)),
        CardFilter::Any => (0, 0),
        CardFilter::AnyCreature => (1, 0),
        CardFilter::BasicCreature { max_hp } => (2, u32::from(max_hp.unwrap_or(0))),
        CardFilter::BasicCreatureOfElement { element } => (3, element as u32),
        CardFilter::StageCreature { stage } => (4, stage as u32),
        CardFilter::EvolutionCreature => (5, 0),
        CardFilter::NonRuleBoxCreature => (6, 0),
        CardFilter::NonRuleBoxOrBasicEnergy => (7, 0),
        CardFilter::CreatureOrBasicEnergy => (8, 0),
        CardFilter::AnyTrainer => (9, 0),
        CardFilter::Item => (10, 0),
        CardFilter::Supporter => (11, 0),
        CardFilter::BasicEnergy => (12, 0),
        CardFilter::AnyEnergy => (13, 0),
        CardFilter::BasicEnergyOfElement(elem) => (14, elem as u32),
        CardFilter::BasicCreatureOrBasicEnergyOfElement(elem) => (15, elem as u32),
        CardFilter::RuleBoxCreature => (16, 0),
        CardFilter::Tool => (17, 0),
        CardFilter::Stadium => (18, 0),
        CardFilter::HasTrait(mask) => (19, mask),
        CardFilter::SameSpeciesAsSource => (20, 0),
        CardFilter::CreatureWithTraitOrBasicEnergyOfElement(mask, elem) => {
            (21 + elem as u8, mask)
        }
        CardFilter::CreatureOfElement(elem) => (31, elem as u32),
        CardFilter::EvolutionOfElement(elem) => (32, elem as u32),
        CardFilter::CreatureOrStadiumOfElement(elem) => (33, elem as u32),
        CardFilter::CreatureOrBasicEnergyOfElement(elem) => (34, elem as u32),
        CardFilter::SpecialEnergy => (35, 0),
        CardFilter::EnergyProviding(elem) => (36, elem as u32),
        CardFilter::HasSpecies(id) => (37, u32::from(id)),
        CardFilter::BasicCreatureWithTrait(mask) => (38, mask),
        CardFilter::CreatureWithTrait(mask) => (39, mask),
        CardFilter::SupporterWithTrait(mask) => (40, mask),
        CardFilter::SupporterOrStadium => (41, 0),
        CardFilter::BasicCreatureMaxHpOfElement { element, max_hp } => (42, (u32::from(max_hp) << 8) | element as u32),
    }
}

pub(crate) fn decode_filter(tag: u8, param: u32) -> CardFilter {
    use crate::spec::Element;
    let element_of = |code: u32| match code {
        1 => Element::Grass,
        2 => Element::Fire,
        3 => Element::Water,
        4 => Element::Lightning,
        5 => Element::Psychic,
        6 => Element::Fighting,
        7 => Element::Darkness,
        8 => Element::Metal,
        9 => Element::Dragon,
        _ => Element::Colorless,
    };
    let element = element_of(param);
    match tag {
        43 => CardFilter::Pred(param as u16),
        1 => CardFilter::AnyCreature,
        2 => CardFilter::BasicCreature {
            max_hp: if param == 0 { None } else { Some(param as u16) },
        },
        3 => CardFilter::BasicCreatureOfElement {
            element,
        },
        4 => CardFilter::StageCreature {
            stage: match param {
                1 => Stage::Stage1,
                2 => Stage::Stage2,
                _ => Stage::Basic,
            },
        },
        5 => CardFilter::EvolutionCreature,
        6 => CardFilter::NonRuleBoxCreature,
        7 => CardFilter::NonRuleBoxOrBasicEnergy,
        8 => CardFilter::CreatureOrBasicEnergy,
        9 => CardFilter::AnyTrainer,
        10 => CardFilter::Item,
        11 => CardFilter::Supporter,
        12 => CardFilter::BasicEnergy,
        13 => CardFilter::AnyEnergy,
        14 => CardFilter::BasicEnergyOfElement(element),
        15 => CardFilter::BasicCreatureOrBasicEnergyOfElement(element),
        16 => CardFilter::RuleBoxCreature,
        17 => CardFilter::Tool,
        18 => CardFilter::Stadium,
        19 => CardFilter::HasTrait(param),
        20 => CardFilter::SameSpeciesAsSource,
        21..=30 => CardFilter::CreatureWithTraitOrBasicEnergyOfElement(
            param,
            element_of(u32::from(tag - 21)),
        ),
        31 => CardFilter::CreatureOfElement(element),
        32 => CardFilter::EvolutionOfElement(element),
        33 => CardFilter::CreatureOrStadiumOfElement(element),
        34 => CardFilter::CreatureOrBasicEnergyOfElement(element),
        35 => CardFilter::SpecialEnergy,
        36 => CardFilter::EnergyProviding(element),
        37 => CardFilter::HasSpecies(param as u16),
        38 => CardFilter::BasicCreatureWithTrait(param),
        39 => CardFilter::CreatureWithTrait(param),
        40 => CardFilter::SupporterWithTrait(param),
        41 => CardFilter::SupporterOrStadium,
        42 => CardFilter::BasicCreatureMaxHpOfElement { element: element_of(param & 0xff), max_hp: (param >> 8) as u16 },
        _ => CardFilter::Any,
    }
}

/// Episode-domain constant isolating CRN nonce streams from per-episode streams.
const CRN_NONCE_EPISODE: u64 = 0xC4A1_1CE5_0DD5_EED5;

impl MatchState {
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
