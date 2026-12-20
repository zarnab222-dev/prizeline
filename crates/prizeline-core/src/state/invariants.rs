//! Structural invariant checking (`MatchState::verify_invariants`).

use super::*;

impl MatchState {
    /// Verify 100% physical card conservation, doubly-linked list integrity,
    /// board topology, and live-length bounds.
    pub fn verify_invariants(&self) -> Result<(), InvariantError> {
        if self.played_supporter_traits() != 0
            && self.seat_flags(self.active_seat()) & SEAT_FLAG_SUPPORTER_PLAYED == 0
        {
            return Err(InvariantError::CapacityOutOfBounds(
                "supporter traits without a played supporter",
            ));
        }
        let count = self.header.card_count as usize;
        if count > MAX_CARDS {
            return Err(InvariantError::CapacityOutOfBounds("card_count"));
        }
        if self.header.frame_len as usize > MAX_FRAMES {
            return Err(InvariantError::CapacityOutOfBounds("frame_len"));
        }
        if self.header.effect_len as usize > MAX_EFFECTS {
            return Err(InvariantError::CapacityOutOfBounds("effect_len"));
        }
        if self.header.event_len as usize > MAX_EVENTS {
            return Err(InvariantError::CapacityOutOfBounds("event_len"));
        }
        if (self.scratch[0] as usize) > crate::vm::MAX_DEFERRED_TRIGGERS {
            return Err(InvariantError::CapacityOutOfBounds("deferred_triggers"));
        }

        for (index, row) in self.scratch
            [4..4 + usize::from(self.scratch[0]) * crate::vm::DEFERRED_ENTRY_BYTES]
            .as_chunks::<{ crate::vm::DEFERRED_ENTRY_BYTES }>()
            .0
            .iter()
            .enumerate()
        {
            if row[0] & 0x7e != 0
                || (index == 0 && row[0] & 0x80 != 0)
                || usize::from(row[2]) >= count
            {
                return Err(InvariantError::CapacityOutOfBounds(
                    "deferred trigger provenance",
                ));
            }
        }

        use crate::engine::ResumeTag;
        let frames = &self.frames[..usize::from(self.header.frame_len)];
        for (i, f) in frames.iter().enumerate() {
            match ResumeTag::from_u8(f.resume_tag) {
                ResumeTag::AttackDamage => {
                    if f.stage > 2
                        || f.flags[..2].iter().any(|&slot| {
                            !self
                                .board
                                .get(usize::from(slot))
                                .is_some_and(|b| b.is_occupied())
                        })
                        || f.regs[0] == 0
                    {
                        return Err(InvariantError::CapacityOutOfBounds("pending hit"));
                    }
                }
                ResumeTag::PrivateSelection
                | ResumeTag::AttackPayment
                | ResumeTag::EndTriggerSet
                | ResumeTag::EndDiscardSet => {
                    if (self.header.card_count..MAX_CARDS as u8).any(|id| f.is_pending(CardId(id)))
                    {
                        return Err(InvariantError::CapacityOutOfBounds("pending card set"));
                    }
                    let payment = f.resume_tag == ResumeTag::AttackPayment as u8;
                    if payment || f.resume_tag == ResumeTag::PrivateSelection as u8 {
                        let Some(vm) = frames.get(i + 1).filter(|vm| {
                            vm.resume_tag == ResumeTag::VmExec as u8
                                && vm.actor_seat == f.actor_seat
                        }) else {
                            return Err(InvariantError::CapacityOutOfBounds("unbound selection"));
                        };
                        let marked = (0..self.header.card_count)
                            .filter(|&id| f.is_pending(CardId(id)));
                        if payment {
                            let host = self.resolve_host_slot(vm);
                            let mut selected = 0;
                            for id in marked {
                                let row = self.cards[usize::from(id)];
                                if row.zone != Zone::AttachedEnergy as u8
                                    || Some(usize::from(row.host)) != host
                                {
                                    return Err(InvariantError::CapacityOutOfBounds(
                                        "attack payment host",
                                    ));
                                }
                                selected += 1;
                            }
                            if selected + usize::from(vm.flags[4]) != usize::from(vm.flags[5])
                                || vm.flags[6] > vm.flags[4]
                            {
                                return Err(InvariantError::CapacityOutOfBounds(
                                    "attack payment progress",
                                ));
                            }
                        } else if marked.count() != usize::from(vm.flags[4])
                            || vm.flags[4] > vm.flags[5]
                            || vm.flags[5] > vm.flags[6]
                        {
                            return Err(InvariantError::CapacityOutOfBounds(
                                "private selection progress",
                            ));
                        }
                    }
                    if f.resume_tag == ResumeTag::EndTriggerSet as u8
                        && !frames
                            .get(i + 1)
                            .is_some_and(|g| g.resume_tag == ResumeTag::EndDiscardSet as u8)
                    {
                        return Err(InvariantError::CapacityOutOfBounds("unpaired end effects"));
                    }
                }
                _ => {}
            }
        }
        for (slot, body) in self.board.iter().enumerate() {
            if !body.is_occupied() && body.flags & SLOT_MOVED_TO_ACTIVE != 0 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "movement on empty slot",
                });
            }
            if (body.lethal_attacker != 0
                || body.lethal_prize_reduction != 0
                || body.flags & SLOT_KO_TRIGGER_QUEUED != 0)
                && body.flags & SLOT_KO_BY_ATTACK_DAMAGE == 0
            {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot,
                    detail: "missing attack damage cause",
                });
            }
        }
        let mut seen = [false; MAX_CARDS];
        let mut mark = |id: u8| -> Result<(), InvariantError> {
            if (id as usize) >= count {
                return Err(InvariantError::CapacityOutOfBounds("card id out of range"));
            }
            if seen[id as usize] {
                return Err(InvariantError::CardVisitedMultipleTimes(id));
            }
            seen[id as usize] = true;
            Ok(())
        };

        for (p_idx, pile) in self.piles.iter().enumerate() {
            let mut cur = pile.head;
            let mut prev = NONE_U8;
            let mut n = 0u8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if row.prev != prev {
                    return Err(InvariantError::PileLinkMismatch {
                        pile: p_idx,
                        card: cur,
                    });
                }
                prev = cur;
                cur = row.next;
                n = n.saturating_add(1);
                if n > self.header.card_count {
                    return Err(InvariantError::PileLinkMismatch {
                        pile: p_idx,
                        card: prev,
                    });
                }
            }
            if prev != pile.tail {
                return Err(InvariantError::PileLinkMismatch {
                    pile: p_idx,
                    card: prev,
                });
            }
            if n != pile.len {
                return Err(InvariantError::PileLengthMismatch {
                    pile: p_idx,
                    expected: pile.len,
                    actual: n,
                });
            }
        }

        for seat in [Seat::P0, Seat::P1] {
            let pile = self.piles[resolving_pile(seat)];
            let foreign = self
                .pile_cards(resolving_pile(seat))
                .any(|c| self.cards[c.0 as usize].zone != Zone::Resolving as u8
                    || self.cards[c.0 as usize].owner != seat as u8);
            if pile.len > 1 || foreign {
                return Err(InvariantError::CapacityOutOfBounds("resolving trainer"));
            }
        }

        // Single-pile contiguous group invariant (B'): every nonzero group ID (`1..=31`) in
        // `Deck` or `Prizes` appears in at most one of those two piles and forms one contiguous run.
        for seat in [Seat::P0, Seat::P1] {
            let mut seen_gid = [0u8; 32]; // 0 = unseen, 1 = active run, 2 = closed run
            for p_idx in [deck_pile(seat), prize_pile(seat)] {
                let mut cur = self.piles[p_idx].head;
                let mut active_gid = 0u8;
                while cur != NONE_U8 {
                    let row = &self.cards[cur as usize];
                    let gid = row.flags & BOTTOM_GROUP_ID_MASK;
                    if gid != active_gid {
                        if active_gid != 0 {
                            seen_gid[active_gid as usize] = 2;
                        }
                        if gid != 0 {
                            if seen_gid[gid as usize] == 2 {
                                return Err(InvariantError::PileLinkMismatch {
                                    pile: p_idx,
                                    card: cur,
                                });
                            }
                            seen_gid[gid as usize] = 1;
                        }
                        active_gid = gid;
                    }
                    cur = row.next;
                }
                if active_gid != 0 {
                    seen_gid[active_gid as usize] = 2;
                }
            }
        }

        for (slot_idx, slot) in self.board.iter().enumerate() {
            if !slot.is_occupied() {
                if slot.root_card != NONE_U8
                    || slot.evo_head != NONE_U8
                    || slot.attach_head != NONE_U8
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "empty slot holds card links",
                    });
                }
                continue;
            }
            if slot.root_card == NONE_U8 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: slot_idx,
                    detail: "occupied slot missing root_card",
                });
            }
            mark(slot.root_card)?;
            let r = &self.cards[slot.root_card as usize];
            if r.zone != Zone::BoardRoot as u8 || r.board_zone != r.zone || r.host != slot_idx as u8 {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: slot_idx,
                    detail: "root card zone/host mismatch",
                });
            }

            let mut cur = slot.evo_head;
            let mut prev = NONE_U8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if row.zone != Zone::AttachedEvolution as u8
                    || row.board_zone != Zone::BoardRoot as u8
                    || row.host != slot_idx as u8
                    || row.prev != prev
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "evolution chain corrupt",
                    });
                }
                prev = cur;
                cur = row.next;
            }

            let mut cur = slot.attach_head;
            let mut prev = NONE_U8;
            while cur != NONE_U8 {
                mark(cur)?;
                let row = &self.cards[cur as usize];
                if (row.zone != Zone::AttachedEnergy as u8 && row.zone != Zone::AttachedTool as u8)
                    || row.zone != row.board_zone
                    || row.host != slot_idx as u8
                    || row.prev != prev
                {
                    return Err(InvariantError::BoardSlotCorrupt {
                        slot: slot_idx,
                        detail: "attachment chain corrupt",
                    });
                }
                prev = cur;
                cur = row.next;
            }
        }

        let mut cur = self.header.stadium_card;
        let mut prev = NONE_U8;
        while cur != NONE_U8 {
            mark(cur)?;
            let row = &self.cards[cur as usize];
            if row.zone != Zone::Stadium as u8 || row.prev != prev {
                return Err(InvariantError::BoardSlotCorrupt {
                    slot: 0,
                    detail: "stadium card zone mismatch",
                });
            }
            prev = cur;
            cur = row.next;
        }

        for (i, &was_seen) in seen.iter().enumerate().take(count) {
            if !was_seen {
                return Err(InvariantError::CardMissing(i as u8));
            }
        }
        Ok(())
    }
}
