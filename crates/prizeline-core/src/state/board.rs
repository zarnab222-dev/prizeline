//! Board slots and incarnations: evolve/devolve, attachments, stadium and ability locks, lasting effects, and bench limits.

use super::*;

impl MatchState {
    // --- Board slot & incarnation primitives ---

    pub(crate) fn alloc_incarnation(&mut self) -> IncarnationId {
        let id = self.header.next_incarnation;
        self.header.next_incarnation = id.checked_add(1).expect("incarnation id overflow");
        IncarnationId(id)
    }

    /// Place a Basic creature (already detached from its previous pile) onto an empty board slot.
    /// During setup, `face_down = true` hides `root_def` from the opponent until joint reveal.
    pub(crate) fn place_basic_on_slot(&mut self, slot: usize, card: CardId, face_down: bool) {
        assert!(!self.board[slot].is_occupied());
        assert_eq!(
            self.cards[card.0 as usize].board_zone,
            Zone::BoardRoot as u8
        );
        let inc = self.alloc_incarnation();
        let owner = slot_owner(slot);
        self.board[slot] = InPlay16 {
            incarnation: inc.0,
            damage: 0,
            turn_entered: self.header.turn,
            root_card: card.0,
            evo_head: NONE_U8,
            attach_head: NONE_U8,
            special_conditions: 0,
            ability_used_mask: 0,
            flags: 0,
            owner: owner as u8,
            lethal_prize_reduction: 0,
            lethal_attacker: 0,
        };
        let row = &mut self.cards[card.0 as usize];
        row.zone = Zone::BoardRoot as u8;
        row.host = slot as u8;
        row.prev = NONE_U8;
        row.next = NONE_U8;
        row.flags = 0;
        row.reveal_mask = if face_down {
            reveal_bit_for(owner)
        } else {
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1
        };
    }

    /// Reveal all face-down setup board placements simultaneously before turn 1.
    pub(crate) fn reveal_all_board_slots(&mut self) {
        for slot in &self.board {
            if slot.is_occupied() {
                self.cards[slot.root_card as usize].reveal_mask =
                    REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
            }
        }
    }

    pub(super) fn ability_history_index(&self, slot: usize, def: CardDefId) -> Option<usize> {
        self.effects[..usize::from(self.header.effect_len)].iter().position(|e| {
            e.kind == EffectKind::AbilityHistory as u8
                && e.subject_incarnation == self.board[slot].incarnation
                && e.param == def.0
        })
    }

    /// A replacement inherits this incarnation's used Abilities. Reprints share
    /// a definition, and each definition has one activated and one trigger slot.
    /// Named once-per-turn groups remain on the seat, independent of the root.
    pub(crate) fn transfer_ability_usage(&mut self, spec: &MatchSpec, slot: usize, next: CardId) {
        let host = self.board[slot];
        let outgoing = spec.def_id_of(CardId(host.root_card));
        let incoming = spec.def_id_of(next);
        if outgoing == incoming {
            return;
        }

        // Keep only displaced uses in the effect list. Restore a returning
        // root before saving the outgoing one so repeated swaps reuse space.
        let len = usize::from(self.header.effect_len);
        let prior = self.ability_history_index(slot, incoming);
        self.board[slot].ability_used_mask = if let Some(i) = prior {
            let used = self.effects[i].reserved[0];
            self.effects.copy_within(i + 1..len, i);
            self.effects[len - 1] = Effect16::default();
            self.header.effect_len -= 1;
            used
        } else {
            0
        };
        if host.ability_used_mask != 0 {
            self.push_effect(Effect16 {
                kind: EffectKind::AbilityHistory as u8,
                subject_seat: host.owner,
                subject_incarnation: host.incarnation,
                expiry_turn: self.turn().saturating_add(1),
                expiry_phase: Phase::TurnStartDraw as u8,
                param: outgoing.0,
                reserved: [host.ability_used_mask, 0, 0, 0, 0],
                source_card: NONE_U8,
                ..Effect16::default()
            });
        }
    }

    /// Evolve an occupied board slot with `evo_card` (already detached from hand).
    /// Official rulebook (Standard2026_02): evolving clears Special Conditions and
    /// creature-bound lasting effects, sets `turn_entered` to current turn, and
    /// preserves damage and attachments.
    pub(crate) fn evolve_slot(&mut self, spec: &MatchSpec, slot: usize, evo_card: CardId) {
        debug_assert!(self.board[slot].is_occupied());
        let inc = self.board[slot].incarnation;
        self.prune_incarnation_effects(inc);

        assert_eq!(
            self.cards[evo_card.0 as usize].board_zone,
            Zone::BoardRoot as u8
        );
        let prev_root = self.board[slot].root_card;
        let old_evo_head = self.board[slot].evo_head;

        {
            let r = &mut self.cards[prev_root as usize];
            r.zone = Zone::AttachedEvolution as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = old_evo_head;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        if old_evo_head != NONE_U8 {
            self.cards[old_evo_head as usize].prev = prev_root;
        }
        self.board[slot].evo_head = prev_root;

        {
            let r = &mut self.cards[evo_card.0 as usize];
            r.zone = Zone::BoardRoot as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = NONE_U8;
            r.flags = 0;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        self.board[slot].root_card = evo_card.0;
        self.board[slot].turn_entered = self.header.turn;
        self.board[slot].special_conditions = 0;
        self.board[slot].ability_used_mask = 0;
        self.board[slot].flags |= SLOT_EVOLVED_THIS_TURN;
        self.discard_invalid_energy(spec, slot);
    }

    pub(crate) fn devolve(&mut self, slot: usize) {
        let top = CardId(self.board[slot].root_card);
        let next = self.board[slot].evo_head;
        let rest = self.cards[next as usize].next;
        self.prune_incarnation_effects(self.board[slot].incarnation);
        self.board[slot].root_card = next;
        self.board[slot].evo_head = rest;
        self.board[slot].special_conditions = 0;
        self.board[slot].turn_entered = self.header.turn;
        self.board[slot].ability_used_mask = 0;
        self.board[slot].flags =
            (self.board[slot].flags & !SLOT_EVOLVED_THIS_TURN) | SLOT_CANT_EVOLVE_THIS_TURN;
        if rest != NONE_U8 {
            self.cards[rest as usize].prev = NONE_U8;
        }
        self.cards[next as usize].next = NONE_U8;
        self.cards[next as usize].prev = NONE_U8;
        self.cards[next as usize].zone = Zone::BoardRoot as u8;
        let owner = Seat::from_u8(self.cards[top.0 as usize].owner);
        self.push_pile_back(
            hand_pile(owner),
            top,
            Zone::Hand,
            REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1,
        );
    }

    pub(crate) fn evo_depth(&self, slot: usize) -> u8 {
        let mut depth = 0u8;
        let mut cur = self.board[slot].evo_head;
        while cur != NONE_U8 {
            depth = depth.saturating_add(1);
            cur = self.cards[cur as usize].next;
        }
        depth
    }

    pub(crate) fn condition_shield(&self, spec: &MatchSpec, slot: usize) -> bool {
        if !self.board[slot].is_occupied() { return false; }
        let element = spec.def_of(CardId(self.board[slot].root_card)).element;
        if self.attachments(slot).any(|c| spec.def_of(c).energy_provision == EnergyProvision::ElementConditionShield(element)) {
            return true;
        }
        self.stadium_has(spec, PassiveEffect::ClearAndPreventConditionsWithEnergyStadium)
            && self.slot_has_attached_energy(spec, slot, false)
    }

    /// Apply a Special Condition enforcing official mutual exclusion among
    /// `{Asleep, Confused, Paralyzed}` while allowing `Poisoned`/`Burned` to stack.
    pub(crate) fn apply_special_condition(&mut self, spec: &MatchSpec, slot: usize, cond: u8) {
        if !self.board[slot].is_occupied() || self.condition_shield(spec, slot) {
            return;
        }
        if (cond & COND_ROTATION_MASK) != 0 {
            self.board[slot].special_conditions &= !COND_ROTATION_MASK;
        }
        // A new Poison replaces the old one, including any heavier Checkup amount.
        if (cond & COND_POISONED) != 0 {
            self.board[slot].special_conditions &= !COND_POISON_HEAVY;
        }
        self.board[slot].special_conditions |= cond;
    }

    /// Attach an Energy or Tool card (already detached from its previous pile) to an occupied slot.
    pub(crate) fn attach_card_to_slot(&mut self, slot: usize, card: CardId, zone: Zone) {
        assert!(self.board[slot].is_occupied());
        assert!(matches!(zone, Zone::AttachedEnergy | Zone::AttachedTool));
        assert_eq!(self.cards[card.0 as usize].board_zone, zone as u8);
        let old_head = self.board[slot].attach_head;
        {
            let r = &mut self.cards[card.0 as usize];
            r.zone = zone as u8;
            r.host = slot as u8;
            r.prev = NONE_U8;
            r.next = old_head;
            r.flags = 0;
            r.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        }
        if old_head != NONE_U8 {
            self.cards[old_head as usize].prev = card.0;
        }
        self.board[slot].attach_head = card.0;
    }

    /// Detach a specific attached card from `slot`'s `attach_head` list.
    pub(crate) fn detach_card_from_slot(&mut self, slot: usize, card: CardId) {
        let id = card.0;
        let prev = self.cards[id as usize].prev;
        let next = self.cards[id as usize].next;
        if prev != NONE_U8 {
            self.cards[prev as usize].next = next;
        } else {
            debug_assert_eq!(self.board[slot].attach_head, id);
            self.board[slot].attach_head = next;
        }
        if next != NONE_U8 {
            self.cards[next as usize].prev = prev;
        }
        self.cards[id as usize].prev = NONE_U8;
        self.cards[id as usize].next = NONE_U8;
        self.cards[id as usize].host = NONE_U8;
    }

    /// Move an entire occupied board slot (root + evolution chain + attachments)
    /// into a destination pile and prune creature-bound lasting effects.
    pub(crate) fn clear_slot_to_pile(
        &mut self,
        slot: usize,
        dest_pile: usize,
        dest_zone: Zone,
        reveal: u8,
    ) {
        debug_assert!(self.board[slot].is_occupied());
        let inc = self.board[slot].incarnation;
        self.prune_incarnation_effects(inc);

        let root = self.board[slot].root_card;
        let mut evo = self.board[slot].evo_head;
        let mut att = self.board[slot].attach_head;

        let owner = self.board[slot].owner;
        self.board[slot] = InPlay16 {
            owner,
            ..InPlay16::default()
        };

        let owner_pile = |card_owner: Seat| match dest_zone {
            Zone::Discard => discard_pile(card_owner),
            Zone::Hand => hand_pile(card_owner),
            Zone::Deck => deck_pile(card_owner),
            _ => dest_pile,
        };

        self.cards[root as usize].prev = NONE_U8;
        self.cards[root as usize].next = NONE_U8;
        self.cards[root as usize].host = NONE_U8;
        let root_dest = owner_pile(Seat::from_u8(self.cards[root as usize].owner));
        self.push_pile_back(root_dest, CardId(root), dest_zone, reveal);

        while evo != NONE_U8 {
            let next = self.cards[evo as usize].next;
            self.cards[evo as usize].prev = NONE_U8;
            self.cards[evo as usize].next = NONE_U8;
            self.cards[evo as usize].host = NONE_U8;
            let evo_dest = owner_pile(Seat::from_u8(self.cards[evo as usize].owner));
            self.push_pile_back(evo_dest, CardId(evo), dest_zone, reveal);
            evo = next;
        }

        while att != NONE_U8 {
            let next = self.cards[att as usize].next;
            self.cards[att as usize].prev = NONE_U8;
            self.cards[att as usize].next = NONE_U8;
            self.cards[att as usize].host = NONE_U8;
            let att_dest = owner_pile(Seat::from_u8(self.cards[att as usize].owner));
            self.push_pile_back(att_dest, CardId(att), dest_zone, reveal);
            att = next;
        }
    }

    /// Swap a seat's Active slot with one of its Bench slots. Moving out of Active
    /// clears Special Conditions and creature-bound lasting effects on the departing Active.
    pub(crate) fn swap_active_with_bench(&mut self, seat: Seat, bench_slot_idx: usize) {
        let act = active_slot(seat);
        debug_assert!(bench_slot_idx != act && slot_owner(bench_slot_idx) == seat);
        debug_assert!(self.board[bench_slot_idx].is_occupied());

        if self.board[act].is_occupied() {
            let inc = self.board[act].incarnation;
            self.prune_incarnation_effects_on_switch(inc);
            self.board[act].special_conditions = 0;
        }

        self.board.swap(act, bench_slot_idx);
        self.board[act].flags |= SLOT_MOVED_TO_ACTIVE;
        self.rebind_slot_card_hosts(act);
        self.rebind_slot_card_hosts(bench_slot_idx);
    }

    pub(super) fn rebind_slot_card_hosts(&mut self, slot: usize) {
        if !self.board[slot].is_occupied() {
            return;
        }
        let root = self.board[slot].root_card;
        self.cards[root as usize].host = slot as u8;
        let mut evo = self.board[slot].evo_head;
        while evo != NONE_U8 {
            self.cards[evo as usize].host = slot as u8;
            evo = self.cards[evo as usize].next;
        }
        let mut att = self.board[slot].attach_head;
        while att != NONE_U8 {
            self.cards[att as usize].host = slot as u8;
            att = self.cards[att as usize].next;
        }
    }

    pub(crate) fn stadium_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        (self.header.stadium_card != NONE_U8)
            .then_some(CardId(self.header.stadium_card))
            .into_iter()
            .flat_map(move |card| self.gated_effects(spec, card, slot, include))
    }

    pub(crate) fn stadium_has(&self, spec: &MatchSpec, effect: PassiveEffect) -> bool {
        self.stadium_effects(
            spec,
            active_slot(Seat::from_u8(self.header.stadium_owner)),
            |p| p == effect,
        )
        .next()
        .is_some()
    }

    pub(super) fn abilities_locked_by_stadium(&self, spec: &MatchSpec, slot: usize) -> bool {
        if self.header.stadium_card == NONE_U8 {
            return false;
        }
        self.stadium_effects(spec, slot, |p| {
            matches!(p, PassiveEffect::LockAbilitiesByFilter { .. })
        })
        .any(|p| {
            matches!(p, PassiveEffect::LockAbilitiesByFilter { filter }
            if !matches!(filter, crate::BoardFilter::DamagedActiveWithMinEnergy(_))
                && self.slot_matches_board_filter(spec, slot, filter))
        })
    }

    /// Raw `LockAbilitiesWhileActive` of `seat`'s Active if it is a live, public lock source
    /// (before resolving it against the opposing Active's lock).
    pub(super) fn raw_active_ability_lock(&self, spec: &MatchSpec, seat: Seat) -> Option<PassiveEffect> {
        let source = active_slot(seat);
        if !self.board[source].is_occupied()
            || self.root_is_concealed(source)
            || self.abilities_locked_by_stadium(spec, source)
        {
            return None;
        }
        self.gated_effects(spec, CardId(self.board[source].root_card), source, |p| {
            matches!(p, PassiveEffect::LockAbilitiesWhileActive { .. })
        })
        .next()
    }

    /// Whether `lock`, held by `seat`'s Active, targets `slot`.
    pub(super) fn lock_covers(&self, spec: &MatchSpec, seat: Seat, lock: PassiveEffect, slot: usize) -> bool {
        let PassiveEffect::LockAbilitiesWhileActive { filter, opp_active_only } = lock else {
            return false;
        };
        slot != active_slot(seat)
            && (!opp_active_only || slot == active_slot(seat.opponent()))
            && !matches!(filter, crate::BoardFilter::DamagedActiveWithMinEnergy(_))
            && self.slot_matches_board_filter(spec, slot, filter)
    }

    #[cfg(test)]
    pub(crate) fn resolved_active_ability_locks(&self, spec: &MatchSpec) -> [Option<PassiveEffect>; 2] {
        self.resolve_active_ability_locks(spec, self.raw_active_ability_locks(spec))
    }

    fn raw_active_ability_locks(&self, spec: &MatchSpec) -> [Option<PassiveEffect>; 2] {
        [
            self.raw_active_ability_lock(spec, Seat::P0),
            self.raw_active_ability_lock(spec, Seat::P1),
        ]
    }

    /// The two public Active lock sources resolved against each other: `[P0, P1]` holds each
    /// seat's lock if it is in effect. A lock is switched off when the opposing raw lock is a
    /// different ability that covers its source. When two different locks cover each other,
    /// the first player's lock takes precedence. Identical locks never affect each other
    /// (see `abilities_locked`).
    fn resolve_active_ability_locks(
        &self,
        spec: &MatchSpec,
        raw: [Option<PassiveEffect>; 2],
    ) -> [Option<PassiveEffect>; 2] {
        let suppressed_by_other = |seat: Seat| match (raw[seat as usize], raw[seat.opponent() as usize]) {
            (Some(own), Some(other)) => {
                own != other && self.lock_covers(spec, seat.opponent(), other, active_slot(seat))
            }
            _ => false,
        };
        let mut out = raw;
        let first = Seat::from_u8(self.header.first_seat);
        match (suppressed_by_other(first), suppressed_by_other(first.opponent())) {
            (true, true) | (false, true) => out[first.opponent() as usize] = None,
            (true, false) => out[first as usize] = None,
            (false, false) => {}
        }
        out
    }

    pub(crate) fn abilities_locked(&self, spec: &MatchSpec, slot: usize) -> bool {
        if self.abilities_locked_by_stadium(spec, slot) {
            return true;
        }
        let raw = self.raw_active_ability_locks(spec);
        if raw == [None, None] {
            return false;
        }
        let resolved = self.resolve_active_ability_locks(spec, raw);
        [Seat::P0, Seat::P1].into_iter().any(|seat| {
            let raw_own = raw[seat as usize];
            // A raw source switched off by the opposing lock has its abilities locked.
            (slot == active_slot(seat) && resolved[seat as usize].is_none() && raw_own.is_some())
                || resolved[seat as usize].is_some_and(|lock| {
                    let other = seat.opponent();
                    // An identical opposing lock source is exempt from this lock.
                    let exempt = slot == active_slot(other)
                        && raw[other as usize] == Some(lock);
                    !exempt && self.lock_covers(spec, seat, lock, slot)
                })
        })
    }

    #[cfg(test)]
    pub(crate) fn root_passive(&self, spec: &MatchSpec, slot: usize) -> PassiveEffect {
        if self.board[slot].is_occupied() && !self.abilities_locked(spec, slot) {
            spec.def_of(CardId(self.board[slot].root_card)).passive
        } else {
            PassiveEffect::None
        }
    }

    /// Occupied slot whose root is a face-down setup placement (not public yet).
    pub(crate) fn root_is_concealed(&self, slot: usize) -> bool {
        self.board[slot].is_occupied()
            && self.cards[self.board[slot].root_card as usize].reveal_mask & REVEAL_PUBLIC == 0
    }

    pub(crate) fn attachments(&self, slot: usize) -> impl Iterator<Item = CardId> + '_ {
        self.linked_cards(self.board[slot].attach_head)
    }

    pub(super) fn gated_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        card: CardId,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        spec.def_of(card).passives().filter_map(move |p| {
            (include(p.effect)
                && p.when.is_none_or(|cond| {
                    self.eval_condition(spec, slot_owner(slot), Some(slot), 0, cond)
                }))
            .then_some(p.effect)
        })
    }

    pub(crate) fn root_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        let body = self.board[slot];
        body.is_occupied()
            .then_some(CardId(body.root_card))
            .into_iter()
            .filter(move |&card| {
                spec.def_of(card).passives().any(|p| include(p.effect))
                    && !self.abilities_locked(spec, slot)
            })
            .flat_map(move |card| self.gated_effects(spec, card, slot, include))
    }

    pub(crate) fn host_effects<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
        include: impl Fn(PassiveEffect) -> bool + Copy + 'a,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        let disabled = self
            .stadium_effects(spec, slot, |p| p == PassiveEffect::DisableAllToolsStadium)
            .next()
            .is_some();
        self.root_effects(spec, slot, include).chain(
            self.attachments(slot)
                .filter(move |c| {
                    !disabled || self.cards[c.0 as usize].zone != Zone::AttachedTool as u8
                })
                .flat_map(move |c| self.gated_effects(spec, c, slot, include)),
        )
    }

    pub(crate) fn host_passives<'a>(
        &'a self,
        spec: &'a MatchSpec,
        slot: usize,
    ) -> impl Iterator<Item = PassiveEffect> + 'a {
        self.host_effects(spec, slot, |_| true)
    }

    /// Remove up to `amount` damage from `slot`. Once the host is back below lethal, the
    /// attack-damage KO marker is cleared so the next lethal crossing records its own cause.
    pub(crate) fn reduce_slot_damage(&mut self, spec: &MatchSpec, slot: usize, amount: u16) {
        self.board[slot].damage = self.board[slot].damage.saturating_sub(amount);
        if self.board[slot].is_occupied() && self.board[slot].damage < self.effective_hp(spec, slot) {
            self.board[slot].lethal_prize_reduction = 0;
            self.board[slot].lethal_attacker = 0;
            self.board[slot].flags &= !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
        }
    }

    /// Add `amount` non-attack damage (counters, Checkup, effects) to `slot`. If the host is
    /// below lethal before the increase, any earlier attack-damage KO marker is stale: this
    /// increase, not the attack, is the cause of the next lethal crossing.
    pub(crate) fn add_slot_damage(&mut self, spec: &MatchSpec, slot: usize, amount: u16) {
        if self.board[slot].is_occupied() && self.board[slot].damage < self.effective_hp(spec, slot) {
            self.board[slot].lethal_prize_reduction = 0;
            self.board[slot].lethal_attacker = 0;
            self.board[slot].flags &= !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
        }
        self.board[slot].damage = self.board[slot].damage.saturating_add(amount);
    }

    /// Clear attack-damage KO markers of hosts back below lethal because their effective HP
    /// rose (Stadium left, Tool attached, evolution) after the attack crossed lethal.
    pub(crate) fn clear_stale_ko_markers(&mut self, spec: &MatchSpec) {
        for slot in 0..self.board.len() {
            if self.board[slot].flags & SLOT_KO_BY_ATTACK_DAMAGE != 0
                && (!self.board[slot].is_occupied()
                    || self.board[slot].damage < self.effective_hp(spec, slot))
            {
                self.board[slot].lethal_prize_reduction = 0;
                self.board[slot].lethal_attacker = 0;
                self.board[slot].flags &=
                    !(SLOT_KO_BY_ATTACK_DAMAGE | SLOT_KO_BY_TERA_ATTACK_DAMAGE | SLOT_KO_TRIGGER_QUEUED);
            }
        }
    }

    /// Whether `seat` has searched its own deck in a VM pick, so it knows the deck's
    /// multiset exactly (and hence its Prizes' multiset). Nothing hidden from a seat ever
    /// enters that seat's deck and Prizes only leave to hand, so the knowledge persists;
    /// it is reset when Prizes are dealt.
    pub(crate) fn deck_multiset_known(&self, seat: Seat) -> bool {
        self.scratch[DECK_MULTISET_KNOWN] & (1 << seat as u8) != 0
    }

    pub(crate) fn mark_deck_multiset_known(&mut self, seat: Seat) {
        self.scratch[DECK_MULTISET_KNOWN] |= 1 << seat as u8;
    }

    pub(crate) fn slot_has_tool(&self, slot: usize) -> bool {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedTool as u8 {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }

    pub(crate) fn current_bench_limit(&self, spec: &MatchSpec, seat: Seat) -> u8 {
        self.stadium_effects(spec, active_slot(seat), |p| {
            matches!(p, PassiveEffect::ExpandedBenchIfTeraInPlay { .. })
        })
        .filter_map(|p| match p {
            PassiveEffect::ExpandedBenchIfTeraInPlay { limit }
                if seat_slot_range(seat)
                    .any(|s| self.slot_matches_board_filter(spec, s, crate::BoardFilter::Tera)) =>
            {
                Some(limit)
            }
            _ => None,
        })
        .fold(spec.format.bench_limit, u8::max)
    }

    pub(crate) fn update_bench_limits(&mut self, spec: &MatchSpec) {
        for seat in [Seat::P0, Seat::P1] {
            let limit = self.current_bench_limit(spec, seat);
            if self.header.bench_limit[seat as usize] <= limit {
                self.header.bench_limit[seat as usize] = limit;
                continue;
            }
            if self
                .top_frame()
                .is_some_and(|f| f.resume_tag == crate::engine::ResumeTag::VmExec as u8)
            {
                continue;
            }
            let start = active_slot(seat) + 1;
            let split = start + usize::from(limit);
            if self.bench_count(seat) > usize::from(limit) {
                continue;
            }
            for src in split..start + 8 {
                if !self.board[src].is_occupied() {
                    continue;
                }
                let dst = (start..split)
                    .find(|&s| !self.board[s].is_occupied())
                    .expect("available bench space");
                self.board.swap(src, dst);
                self.rebind_slot_card_hosts(dst);
            }
            self.header.bench_limit[seat as usize] = limit;
        }
    }

    pub(crate) fn first_empty_bench_slot(&self, seat: Seat) -> Option<usize> {
        let limit = self.header.bench_limit[seat as usize] as usize;
        for b in 0..limit {
            let s = bench_slot(seat, b);
            if !self.board[s].is_occupied() {
                return Some(s);
            }
        }
        None
    }

    pub(crate) fn bench_count(&self, seat: Seat) -> usize {
        let limit = self.header.bench_limit[seat as usize] as usize;
        (0..limit)
            .filter(|&b| self.board[bench_slot(seat, b)].is_occupied())
            .count()
    }

    #[inline]
    pub(crate) fn occupied_bench_slots(&self, seat: Seat) -> impl Iterator<Item = usize> + '_ {
        (0..usize::from(self.bench_limit(seat)))
            .map(move |i| bench_slot(seat, i))
            .filter(|&slot| self.board[slot].is_occupied())
    }

    /// Check seat-wide (`incarnation == 0`) or creature-bound (`incarnation == id`) lasting effect.
    pub(crate) fn has_lasting_effect(
        &self,
        kind: EffectKind,
        seat: Seat,
        incarnation: u16,
    ) -> bool {
        self.effects
            .iter()
            .take(self.header.effect_len as usize)
            .any(|e| {
                e.kind == kind as u8
                    && e.subject_seat == seat as u8
                    && (e.subject_incarnation == 0 || e.subject_incarnation == incarnation)
            })
    }

    pub(crate) fn push_effect(&mut self, effect: Effect16) {
        let idx = self.header.effect_len as usize;
        if idx == MAX_EFFECTS {
            self.scratch[1] = LIMIT_EFFECTS;
            return;
        }
        self.effects[idx] = effect;
        self.header.effect_len += 1;
    }

    pub(crate) fn prune_incarnation_effects(&mut self, incarnation: u16) {
        self.prune_incarnation_effects_inner(incarnation, false);
    }

    pub(crate) fn prune_incarnation_effects_on_switch(&mut self, incarnation: u16) {
        self.prune_incarnation_effects_inner(incarnation, true);
    }

    pub(super) fn prune_incarnation_effects_inner(&mut self, incarnation: u16, on_switch: bool) {
        if incarnation == 0 {
            return;
        }
        let len = self.header.effect_len as usize;
        let mut write = 0usize;
        for read in 0..len {
            let e = self.effects[read];
            let keep_on_switch = e.kind == EffectKind::AbilityHistory as u8
                || (e.kind == EffectKind::PreventDamageAndEffectsFromFilter as u8 && e.flags & 1 != 0);
            if e.subject_incarnation != incarnation || (on_switch && keep_on_switch) {
                self.effects[write] = e;
                write += 1;
            }
        }
        for e in self.effects.iter_mut().take(len).skip(write) {
            *e = Effect16::default();
        }
        self.header.effect_len = write as u8;
    }

    pub(crate) fn expire_effects(&mut self, turn: u16, phase: Phase) {
        let mut write = 0usize;
        let len = self.header.effect_len as usize;
        for read in 0..len {
            let e = self.effects[read];
            let expired =
                e.expiry_turn < turn || (e.expiry_turn == turn && e.expiry_phase == phase as u8);
            if !expired {
                self.effects[write] = e;
                write += 1;
            }
        }
        for e in self.effects.iter_mut().take(len).skip(write) {
            *e = Effect16::default();
        }
        self.header.effect_len = write as u8;
    }

    /// Set a new Stadium card (already removed from hand), discarding any prior Stadium.
    pub(crate) fn discard_stadium(&mut self, spec: &MatchSpec) {
        if self
            .stadium_effects(spec, active_slot(self.active_seat()), |p| {
                matches!(p, PassiveEffect::ExpandedBenchIfTeraInPlay { .. })
            })
            .next()
            .is_some()
        {
            self.scratch[BENCH_DISCARD_PRIORITY] = 1 + self.header.stadium_owner;
        }
        let mut cur = self.header.stadium_card;
        while cur != NONE_U8 {
            let next = self.cards[cur as usize].next;
            let old = CardId(cur);
            let old_owner = Seat::from_u8(self.cards[old.0 as usize].owner);
            self.push_discard(old_owner, old);
            cur = next;
        }
        self.header.stadium_card = NONE_U8;
        self.header.stadium_owner = NONE_U8;
        self.header.flags[0] &= !STADIUM_ABILITY_USED;
        self.header.flags[1] &= !STADIUM_ABILITY_USED;
    }

    pub(crate) fn play_stadium(&mut self, spec: &MatchSpec, owner: Seat, card: CardId) {
        self.discard_stadium(spec);
        self.header.stadium_card = card.0;
        self.header.stadium_owner = owner as u8;
        let row = &mut self.cards[card.0 as usize];
        row.zone = Zone::Stadium as u8;
        row.host = NONE_U8;
        row.prev = NONE_U8;
        row.next = NONE_U8;
        row.flags = 0;
        row.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
    }

    pub(crate) fn find_combined_stadium_partner(
        &self,
        spec: &MatchSpec,
        seat: Seat,
        played: &crate::spec::CardDef,
    ) -> Option<CardId> {
        let opp_bit = reveal_bit_for(seat.opponent());
        let mut best: Option<(CardDefId, bool, CardId)> = None;
        let mut cur = self.piles[hand_pile(seat)].head;
        while cur != NONE_U8 {
            let cid = CardId(cur);
            let other = spec.def_of(cid);
            if other.is_combined_stadium
                && other.species_id == played.species_id
                && other.id != played.id
            {
                let is_pub =
                    (self.cards[cur as usize].reveal_mask & (REVEAL_PUBLIC | opp_bit)) != 0;
                let better = match best {
                    None => true,
                    Some((best_def, best_pub, best_cid)) => {
                        other.id < best_def
                            || (other.id == best_def
                                && ((is_pub && !best_pub)
                                    || (is_pub == best_pub && cid.0 < best_cid.0)))
                    }
                };
                if better {
                    best = Some((other.id, is_pub, cid));
                }
            }
            cur = self.cards[cur as usize].next;
        }
        best.map(|(_, _, cid)| cid)
    }

    pub(crate) fn play_combined_stadium(
        &mut self,
        spec: &MatchSpec,
        owner: Seat,
        card_a: CardId,
        card_b: CardId,
    ) {
        let (first, second) = if spec.def_id_of(card_a) <= spec.def_id_of(card_b) {
            (card_a, card_b)
        } else {
            (card_b, card_a)
        };
        self.discard_stadium(spec);
        self.header.stadium_card = first.0;
        self.header.stadium_owner = owner as u8;
        let row1 = &mut self.cards[first.0 as usize];
        row1.zone = Zone::Stadium as u8;
        row1.host = NONE_U8;
        row1.prev = NONE_U8;
        row1.next = second.0;
        row1.flags = 0;
        row1.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
        let row2 = &mut self.cards[second.0 as usize];
        row2.zone = Zone::Stadium as u8;
        row2.host = NONE_U8;
        row2.prev = first.0;
        row2.next = NONE_U8;
        row2.flags = 0;
        row2.reveal_mask = REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1;
    }

    pub(crate) fn find_attached_energy_on_slot(&self, slot: usize) -> Option<CardId> {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8 {
                return Some(CardId(cur));
            }
            cur = self.cards[cur as usize].next;
        }
        None
    }

    pub(crate) fn slot_has_attached_energy(
        &self,
        spec: &MatchSpec,
        slot: usize,
        special_only: bool,
    ) -> bool {
        let mut cur = self.board[slot].attach_head;
        while cur != NONE_U8 {
            if self.cards[cur as usize].zone == Zone::AttachedEnergy as u8
                && (!special_only
                    || spec.def_of(CardId(cur)).energy_kind == Some(EnergyKind::Special))
            {
                return true;
            }
            cur = self.cards[cur as usize].next;
        }
        false
    }
}
