//! Settled main-phase snapshots: export views and reconstruction from a snapshot.

use super::*;

impl SettledCardAllocator {
    pub(super) fn take(
        &mut self,
        spec: &MatchSpec,
        owner: Seat,
        card: (CardDefId, i32),
    ) -> Result<CardId, InvariantError> {
        let base = owner as usize * self.per_seat;
        for id in base..base + self.per_seat {
            if !self.used[id] && spec.card_to_def[id] == card.0 {
                self.used[id] = true;
                self.ext_ids[id] = card.1;
                return Ok(CardId(id as u8));
            }
        }
        Err(InvariantError::CapacityOutOfBounds(
            "settled card multiset does not match MatchSpec::card_to_def",
        ))
    }
}

impl MatchState {
    pub fn settled_main_history(&self) -> SettledMainHistory {
        SettledMainHistory {
            ko_by_attack: self.header.ko_by_attack,
            ko_traits: self.ko_traits,
            played_supporter_traits: self.played_supporter_traits(),
            ko_attack_traits: self.ko_attack_traits,
        }
    }

    #[cfg(feature = "ctde-privileged")]
    pub(super) fn write_pile_defs_sorted(&self, spec: &MatchSpec, pile: usize, out: &mut [CardDefId]) -> usize {
        let mut buf = [CardDefId(0); MAX_CARDS];
        let mut n = 0usize;
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            buf[n] = spec.def_id_of(CardId(cur));
            n += 1;
            cur = self.cards[cur as usize].next;
        }
        buf[..n].sort_unstable();
        let w = n.min(out.len());
        out[..w].copy_from_slice(&buf[..w]);
        w
    }

    /// Reconstruct a settled `Phase::Main` position from public descriptors plus a
    /// sampled hidden world. Physical `CardId`s are allocated by exact
    /// `spec.card_to_def` alignment per owner; the returned array maps every
    /// `CardId` to its caller-supplied `ext_id`. Any count, multiset, board, effect,
    /// or turn-parity violation returns `Err` (never panics), and the result is
    /// checked by `verify_invariants`.
    pub fn from_settled_main_snapshot(
        spec: &MatchSpec,
        snap: &SettledMainSnapshot<'_>,
    ) -> Result<(Self, [i32; MAX_CARDS]), InvariantError> {
        // Older clients supplied the previous-turn flag for either seat. Only the
        // acting seat's previous-turn window is live in a settled Main position.
        let mut legacy = *snap;
        legacy.flags[legacy.active_seat.opponent() as usize] &= !SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        Self::from_settled_main_snapshot_with_history(spec, &legacy, SettledMainHistory::default())
    }

    /// Reconstruct the snapshot including the kinds of opponent-turn KOs witnessed.
    pub fn from_settled_main_snapshot_with_history(
        spec: &MatchSpec,
        snap: &SettledMainSnapshot<'_>,
        history: SettledMainHistory,
    ) -> Result<(Self, [i32; MAX_CARDS]), InvariantError> {
        for owner in [Seat::P0, Seat::P1] {
            let seat = owner as usize;
            let active = owner == snap.active_seat;
            let previous = snap.flags[seat] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN != 0;
            let current = snap.flags[seat] & SEAT_FLAG_KO_BY_OPP_THIS_TURN != 0;
            if previous && (!active || snap.turn <= 1) || current && active {
                return Err(InvariantError::CapacityOutOfBounds("KO flags outside opponent-turn window"));
            }
            if snap.flags[seat] & STADIUM_ABILITY_USED != 0 && snap.stadium.is_none() {
                return Err(InvariantError::CapacityOutOfBounds("stadium usage without a stadium"));
            }
            if (history.ko_by_attack[seat] || history.ko_traits[seat] != 0) && !(previous || current) {
                return Err(InvariantError::CapacityOutOfBounds("KO evidence without a KO"));
            }
            if history.ko_attack_traits[seat] & !history.ko_traits[seat] != 0
                || history.ko_attack_traits[seat] != 0 && !history.ko_by_attack[seat]
            {
                return Err(InvariantError::CapacityOutOfBounds("contradictory KO history"));
            }
        }
        if snap.effects.len() > MAX_EFFECTS {
            return Err(InvariantError::CapacityOutOfBounds("effects"));
        }
        if snap.turn == 0 {
            return Err(InvariantError::CapacityOutOfBounds(
                "settled main snapshot requires turn >= 1",
            ));
        }
        let expected_active = if snap.turn % 2 == 1 {
            snap.first_seat
        } else {
            snap.first_seat.opponent()
        };
        if snap.active_seat != expected_active {
            return Err(InvariantError::CapacityOutOfBounds(
                "active_seat inconsistent with turn parity and first_seat",
            ));
        }
        if snap.bench_limit.iter().any(|&b| b as usize > MAX_BOARD_SLOTS / 2 - 1) {
            return Err(InvariantError::CapacityOutOfBounds("bench_limit"));
        }
        // Every definition id must index `spec.card_defs` before any `spec.def` lookup.
        let n_defs = spec.card_defs.len();
        let in_range = |cards: &[(CardDefId, i32)]| cards.iter().all(|c| (c.0.0 as usize) < n_defs);
        let slots_ok = snap.board_slots.iter().all(|bs| {
            bs.root.is_none_or(|r| (r.0.0 as usize) < n_defs)
                && in_range(bs.under_evolutions)
                && in_range(bs.attached_energy)
                && in_range(bs.attached_tools)
        });
        let piles_ok = [snap.hand, snap.discard, snap.lost, snap.deck, snap.prizes]
            .iter()
            .all(|seats| seats.iter().all(|p| in_range(p)));
        if !slots_ok
            || !piles_ok
            || snap.stadium.is_some_and(|(def, _, _)| def.0 as usize >= n_defs)
            || snap.stadium_partner.is_some_and(|(def, _)| def.0 as usize >= n_defs)
        {
            return Err(InvariantError::CapacityOutOfBounds(
                "settled CardDefId out of range of MatchSpec::card_defs",
            ));
        }

        let mut st = Self::new_initial(spec, snap.run_seed, snap.episode_id, snap.first_seat);
        for seat in [Seat::P0, Seat::P1] {
            while st.pop_pile_front(deck_pile(seat)).is_some() {}
        }
        st.header.turn = snap.turn;
        st.header.active_seat = snap.active_seat as u8;
        st.header.chooser = snap.active_seat as u8;
        st.header.phase = Phase::Main as u8;
        st.header.prompt_kind = PromptKind::MainAction as u8;
        st.header.chance_kind = ChanceKind::None as u8;
        st.header.chance_outcomes = 0;
        st.header.ko_by_attack = history.ko_by_attack;
        st.ko_traits = history.ko_traits;
        st.set_played_supporter_traits(history.played_supporter_traits);
        st.ko_attack_traits = history.ko_attack_traits;
        st.header.bench_limit = snap.bench_limit;
        st.ability_group_used = snap.ability_group_used;
        st.header.setup_done_mask = 0b11;
        if snap.second_attack_only {
            st.scratch[SECOND_ATTACK_STATE] = 1;
        }

        let mut alloc = SettledCardAllocator {
            used: [false; MAX_CARDS],
            ext_ids: [0; MAX_CARDS],
            per_seat: spec.format.deck_size_per_seat as usize,
        };

        for seat in [Seat::P0, Seat::P1] {
            if snap.board_slots[active_slot(seat)].root.is_none() {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: active_slot(seat),
                    detail: "settled main snapshot requires both Active creatures",
                });
            }
        }
        for (slot, bs) in snap.board_slots.iter().enumerate() {
            st.place_settled_slot(spec, &mut alloc, slot, bs)?;
        }
        if snap.second_attack_only {
            let [lo, hi] = st.board[active_slot(snap.active_seat)]
                .incarnation
                .to_le_bytes();
            st.scratch[SECOND_ATTACK_INC_LO] = lo;
            st.scratch[SECOND_ATTACK_INC_HI] = hi;
        }

        if let Some((def, ext, owner)) = snap.stadium {
            let sdef = spec.def(def);
            if sdef.trainer_kind != Some(TrainerKind::Stadium) {
                return Err(InvariantError::CapacityOutOfBounds("stadium card is not a Stadium"));
            }
            if sdef.is_combined_stadium {
                let Some((pdef, pext)) = snap.stadium_partner else {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "combined stadium requires stadium_partner",
                    ));
                };
                let partner_def = spec.def(pdef);
                if !partner_def.is_combined_stadium
                    || partner_def.species_id != sdef.species_id
                    || pdef == def
                {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "invalid combined stadium partner",
                    ));
                }
                let cid_a = alloc.take(spec, owner, (def, ext))?;
                let cid_b = alloc.take(spec, owner, (pdef, pext))?;
                st.play_combined_stadium(spec, owner, cid_a, cid_b);
            } else {
                if snap.stadium_partner.is_some() {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "non-combined stadium cannot have stadium_partner",
                    ));
                }
                let cid = alloc.take(spec, owner, (def, ext))?;
                st.play_stadium(spec, owner, cid);
            }
        } else if snap.stadium_partner.is_some() {
            return Err(InvariantError::CapacityOutOfBounds(
                "stadium_partner requires stadium",
            ));
        }
        // Installing the Stadium clears the old Stadium's usage. Restore the
        // snapshot's turn flags after installation so they describe this Stadium.
        st.header.flags = snap.flags;
        // Knock-out check against effective HP, after every Tool and the Stadium is installed.
        for slot in 0..MAX_BOARD_SLOTS {
            if st.board[slot].is_occupied() && st.board[slot].damage >= st.effective_hp(spec, slot) {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "settled creature is already knocked out",
                });
            }
        }

        for seat in [Seat::P0, Seat::P1] {
            let s = seat as usize;
            let piles: [(SettledPile<'_>, usize, Zone, u8); 5] = [
                (snap.hand[s], hand_pile(seat), Zone::Hand, reveal_bit_for(seat)),
                (snap.discard[s], discard_pile(seat), Zone::Discard, REVEAL_ALL),
                (snap.lost[s], lost_pile(seat), Zone::LostZone, REVEAL_ALL),
                (snap.deck[s], deck_pile(seat), Zone::Deck, 0),
                (snap.prizes[s], prize_pile(seat), Zone::Prizes, 0),
            ];
            for (cards, pile, zone, mask) in piles {
                for &card in cards {
                    let cid = alloc.take(spec, seat, card)?;
                    st.push_pile_back(pile, cid, zone, mask);
                }
            }
        }

        if let Some(id) = alloc.used[..spec.card_count as usize]
            .iter()
            .position(|&used| !used)
        {
            return Err(InvariantError::CardMissing(id as u8));
        }

        for e in snap.effects {
            if e.kind == EffectKind::None {
                return Err(InvariantError::CapacityOutOfBounds("effect kind None"));
            }
            if e.flags & !3 != 0 {
                return Err(InvariantError::CapacityOutOfBounds("unsupported effect flags"));
            }
            if e.kind == EffectKind::CantUseAttackSlot
                && (e.flags & 2) != 0
                && spec.programs.get(e.param as usize).is_none()
            {
                return Err(InvariantError::CapacityOutOfBounds(
                    "invalid CantUseAttackSlot program reference",
                ));
            }
            if matches!(e.kind, EffectKind::TurnDamageBoost | EffectKind::PreventDamageAndEffectsFromFilter) {
                let valid = spec
                    .programs
                    .get(e.param as usize)
                    .and_then(|p| p.instrs.get(e.extra as usize))
                    .is_some_and(|ins| match e.kind {
                        EffectKind::TurnDamageBoost => matches!(ins,crate::Instr::AddTurnDamageBoost { .. }),
                        _ => matches!(ins,crate::Instr::ApplySlotLock {kind:crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(_),..}
                            | crate::Instr::ApplyHostLock {kind:crate::bytecode::HostLockKind::PreventDamageAndEffectsFromFilter(_),..})
                    });
                if !valid {
                    return Err(InvariantError::CapacityOutOfBounds(
                        "invalid TurnDamageBoost program or instruction reference",
                    ));
                }
            }
            if e.kind == EffectKind::AttackHistory && (e.subject_slot.is_some() || usize::from(e.extra) >= 2 || spec.card_defs.get(usize::from(e.param)).and_then(|d| d.attacks[usize::from(e.extra)]).is_none()) {
                return Err(InvariantError::CapacityOutOfBounds("invalid attack history"));
            }
            let subject_incarnation = match e.subject_slot {
                None => 0,
                Some(s) => {
                    let s = s as usize;
                    if s >= MAX_BOARD_SLOTS
                        || !st.board[s].is_occupied()
                        || slot_owner(s) != e.subject_seat
                    {
                        return Err(InvariantError::BoardSlotCorrupt {
                            slot: s.min(MAX_BOARD_SLOTS - 1),
                            detail: "effect subject slot empty or owned by the other seat",
                        });
                    }
                    st.board[s].incarnation
                }
            };
            if e.kind == EffectKind::AbilityHistory {
                // Only a displaced root can appear here. The current root's
                // uses live in the slot itself, and a return consumes one record.
                let prior = CardDefId(e.param);
                let valid = spec.simulation_version() == crate::SimulationVersion::V2
                    && e.subject_seat == snap.active_seat
                    && e.subject_slot.is_some_and(|s| {
                        let slot = usize::from(s);
                        spec.def_id_of(CardId(st.board[slot].root_card)) != prior
                            && st.ability_history_index(slot, prior).is_none()
                    })
                    && spec.card_defs.get(usize::from(e.param)).is_some_and(|def| {
                        def.supertype == Supertype::Creature
                    })
                    && (1..=u16::from(ABILITY_USED_MASK)).contains(&e.extra)
                    && e.expiry_turn == snap.turn.saturating_add(1)
                    && e.expiry_phase == Phase::TurnStartDraw
                    && e.source_slot.is_none()
                    && e.flags == 0;
                if !valid {
                    return Err(InvariantError::CapacityOutOfBounds("invalid ability history"));
                }
            }
            let source_card = match e.source_slot {
                None => NONE_U8,
                Some(s) if (s as usize) < MAX_BOARD_SLOTS && st.board[s as usize].is_occupied() => {
                    st.board[s as usize].root_card
                }
                Some(s) => {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: (s as usize).min(MAX_BOARD_SLOTS - 1),
                        detail: "effect source slot empty",
                    });
                }
            };
            let idx = st.header.effect_len as usize;
            let [ex_lo, ex_hi] = e.extra.to_le_bytes();
            st.effects[idx] = Effect16 {
                subject_incarnation,
                expiry_turn: e.expiry_turn,
                param: e.param,
                source_card,
                kind: e.kind as u8,
                subject_seat: e.subject_seat as u8,
                expiry_phase: e.expiry_phase as u8,
                flags: e.flags,
                reserved: [ex_lo, ex_hi, 0, 0, 0],
            };
            st.header.effect_len += 1;
        }

        st.verify_invariants()?;
        Ok((st, alloc.ext_ids))
    }

    pub(super) fn place_settled_slot(
        &mut self,
        spec: &MatchSpec,
        alloc: &mut SettledCardAllocator,
        slot: usize,
        bs: &SettledBoardSlot<'_>,
    ) -> Result<(), InvariantError> {
        let corrupt = |detail| InvariantError::BoardSlotCorrupt { slot, detail };
        if bs.ability_used_mask & !ABILITY_USED_MASK != 0 {
            return Err(corrupt("unsupported per-copy usage bits"));
        }
        let owner = slot_owner(slot);
        let Some(root) = bs.root else {
            let carries = !bs.under_evolutions.is_empty()
                || !bs.attached_energy.is_empty()
                || !bs.attached_tools.is_empty()
                || bs.damage != 0
                || bs.special_conditions != 0 || bs.ability_used_mask != 0;
            return if carries {
                Err(corrupt("empty settled slot carries cards or state"))
            } else {
                Ok(())
            };
        };
        if !is_active_slot(slot) {
            let bench_idx = slot - active_slot(owner) - 1;
            if bench_idx >= self.header.bench_limit[owner as usize] as usize {
                return Err(corrupt("bench slot beyond bench_limit"));
            }
        }
        let root_def = spec.def(root.0);
        if root_def.supertype != Supertype::Creature {
            return Err(corrupt("root card is not a creature"));
        }
        let cid = alloc.take(spec, owner, root)?;
        self.place_basic_on_slot(slot, cid, false);

        let mut prev = NONE_U8;
        for &evo in bs.under_evolutions {
            if spec.def(evo.0).supertype != Supertype::Creature {
                return Err(corrupt("evolution card is not a creature"));
            }
            let e = alloc.take(spec, owner, evo)?.0;
            let row = &mut self.cards[e as usize];
            row.zone = Zone::AttachedEvolution as u8;
            row.host = slot as u8;
            row.prev = prev;
            row.next = NONE_U8;
            row.reveal_mask = REVEAL_ALL;
            if prev == NONE_U8 {
                self.board[slot].evo_head = e;
            } else {
                self.cards[prev as usize].next = e;
            }
            prev = e;
        }

        let mut attached = [(CardId(0), Zone::AttachedEnergy); MAX_CARDS];
        let mut n = 0usize;
        for &card in bs.attached_energy {
            if spec.def(card.0).supertype != Supertype::Energy {
                return Err(corrupt("attached energy card is not an Energy"));
            }
            if !self.energy_accepts_host(spec, slot, spec.def(card.0)) {
                return Err(corrupt("attached Energy rejects this host"));
            }
            attached[n] = (alloc.take(spec, owner, card)?, Zone::AttachedEnergy);
            n += 1;
        }
        for &card in bs.attached_tools {
            if spec.def(card.0).trainer_kind != Some(TrainerKind::Tool) {
                return Err(corrupt("attached tool card is not a Tool"));
            }
            attached[n] = (alloc.take(spec, owner, card)?, Zone::AttachedTool);
            n += 1;
        }
        // `attach_card_to_slot` pushes at the head; attach in reverse to keep input order.
        for &(card, zone) in attached[..n].iter().rev() {
            self.attach_card_to_slot(slot, card, zone);
        }

        let b = &mut self.board[slot];
        b.damage = bs.damage;
        b.special_conditions = bs.special_conditions;
        b.turn_entered = bs.turn_entered;
        b.ability_used_mask = bs.ability_used_mask;
        if bs.moved_to_active_this_turn {
            b.flags |= SLOT_MOVED_TO_ACTIVE;
        }
        if bs.cant_evolve_this_turn {
            b.flags |= SLOT_CANT_EVOLVE_THIS_TURN;
        }
        if bs.evolved_this_turn {
            b.flags |= SLOT_EVOLVED_THIS_TURN;
        }
        Ok(())
    }
}
