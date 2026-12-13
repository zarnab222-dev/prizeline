//! Attack execution, damage calculation and shields, and knockout resolution.

use super::*;

impl MatchState {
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

    pub(super) fn begin_attack_execution(&mut self, spec: &MatchSpec, seat: Seat, attack_idx: usize) {
        let act = active_slot(seat);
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
                card.0,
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
                self.await_chance(ChanceKind::CoinFlipAttackBonus, 2);
            }
            AttackEffect::BenchSnipe { damage } => {
                let mut frame = Frame32 {
                    actor_seat: seat as u8,
                    resume_tag: ResumeTag::AttackBenchSnipe as u8,
                    ..Frame32::default()
                };
                frame.regs[0] = damage;
                self.push_frame(frame);
                self.await_prompt(seat, PromptKind::ChooseBenchSnipeTarget);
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

    pub(super) fn finish_legacy_hit(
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
                    self.await_prompt(seat, PromptKind::ChooseBenchCounterTarget);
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
                    self.await_prompt(seat, PromptKind::ChooseOwnBenchSwitch);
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

    pub(super) fn filtered_attack_shield(&self, spec: &MatchSpec, target: usize, source: usize) -> bool {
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
            let board_reduction = seat_slot_range(slot_owner(target))
                .flat_map(|s| {
                    self.root_effects(spec, s, |p| {
                        matches!(p, PassiveEffect::DamageReductionForOwnBoardFilter { .. })
                    })
                })
                .filter_map(|p| match p {
                    PassiveEffect::DamageReductionForOwnBoardFilter { filter, amount }
                        if self.slot_matches_board_filter(spec, target, filter) =>
                    {
                        Some(amount)
                    }
                    _ => None,
                })
                .max()
                .unwrap_or(0);
            damage = damage.saturating_sub(board_reduction);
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
        // A copied attack keeps its program source. Only the creature using
        // the attack determines the bonus Prize, including after a damage flip.
        let attacking_is_tera = match spec.simulation_version() {
            crate::SimulationVersion::V2 => attacker.is_tera,
            crate::SimulationVersion::Legacy => self
                .top_frame()
                .filter(|f| {
                    f.resume_tag == ResumeTag::VmExec as u8
                        && f.flags[7] != 0
                        && f.source_card < self.header.card_count
                })
                .map_or(attacker.is_tera, |f| spec.def_of(CardId(f.source_card)).is_tera),
        };
        self.resolve_calculated_hit(
            spec,
            source,
            target,
            damage,
            attacking_is_tera,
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
        self.await_chance(kind, 2);
    }

    pub(crate) fn pending_damage(&self) -> bool {
        self.top_frame()
            .is_some_and(|f| f.resume_tag == ResumeTag::AttackDamage as u8)
    }

    pub(super) fn lethal_prize_reduction(&self, spec: &MatchSpec, target: usize, source: usize) -> u8 {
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

    pub(super) fn commit_attack_hit(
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
        if damage > 0
            && slot_owner(source) != slot_owner(target)
            && self.board[source].is_occupied()
        {
            let target_inc = self.board[target].incarnation;
            let counters: u16 = self.effects[..usize::from(self.header.effect_len)]
                .iter()
                .filter(|e| {
                    e.kind == EffectKind::RetaliateCounters as u8
                        && e.subject_incarnation == target_inc
                })
                .map(|e| e.param)
                .sum();
            if counters > 0 {
                self.add_slot_damage(spec, source, 10 * counters);
            }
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

    pub(super) fn finish_attack_phase(&mut self, spec: &MatchSpec) {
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

        let prize_wins = [Seat::P0, Seat::P1].map(|seat| self.piles[prize_pile(seat)].len == 0);
        self.resolve_victory_or_promotions(spec, window, resume_tag, prize_wins)
    }

    pub(crate) fn resolve_victory_or_promotions(
        &mut self,
        spec: &MatchSpec,
        window: KoWindow,
        resume_tag: ResumeTag,
        prize_wins: [bool; 2],
    ) -> bool {
        let seats = [Seat::P0, Seat::P1];
        let no_board = seats.map(|seat| {
            !self.board[active_slot(seat)].is_occupied() && self.bench_count(seat) == 0
        });
        let [p0_wins, p1_wins] = seats.map(|seat| {
            u8::from(prize_wins[seat as usize]) + u8::from(no_board[seat.opponent() as usize])
        });
        if p0_wins > 0 || p1_wins > 0 {
            let outcome = match p0_wins.cmp(&p1_wins) {
                core::cmp::Ordering::Greater => MatchOutcome::Winner(Seat::P0),
                core::cmp::Ordering::Less => MatchOutcome::Winner(Seat::P1),
                core::cmp::Ordering::Equal if self.header.turn_limit == 0 => {
                    // Standard2026_02 equal win-condition tie -> 6-prize tiebreaker game.
                    MatchOutcome::SuddenDeathTiebreak
                }
                core::cmp::Ordering::Equal => MatchOutcome::Draw,
            };
            self.set_terminal(outcome);
            return true;
        }

        // Official Advanced Manual p.12: the next player promotes first after Attack/Checkup,
        // and the current player promotes first during Main.
        let mut mask = 0u8;
        for seat in [Seat::P0, Seat::P1] {
            if !self.board[active_slot(seat)].is_occupied() && self.bench_count(seat) > 0 {
                mask |= 1 << (seat as u8);
            }
        }
        if mask != 0 {
            let active = self.active_seat();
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
            self.await_prompt(seat, PromptKind::PromoteBenched);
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
}
