//! Canonical state hashing (`MatchState::canonical_hash`) and its FNV hasher.

use super::*;
use crate::engine::ResumeTag;

impl MatchState {
    /// Canonical 64-bit full-state hash over live logical fields only (never struct
    /// padding or dead slots). For trusted simulation, replay, and open-info puzzles.
    /// (Imperfect-information search MUST key on `PlayerView::infoset_hash`, never this.)
    pub fn canonical_hash(&self, spec: &MatchSpec, include_rng: bool) -> u64 {
        let mut h = FnvHasher::new();
        if include_rng {
            h.write_u64(self.header.run_seed);
            h.write_u64(self.header.episode_id);
            h.write_u64(self.header.rng_counter);
        }
        h.write_u16(self.header.ruleset);
        h.write_u8(spec.format.allow_turn1_attack as u8);
        h.write_u8(spec.format.allow_turn1_supporter as u8);
        h.write_u8(self.header.first_seat);
        h.write_u8(spec.format.opening_hand_size);
        h.write_u8(self.header.prizes_per_seat);
        h.write_u16(self.header.turn);
        h.write_u16(self.header.next_incarnation);
        h.write_u16(self.header.chance_outcomes);
        h.write_u16(self.ability_group_used[0] as u16);
        h.write_u16(self.ability_group_used[1] as u16);
        if self.ability_group_used.iter().any(|&mask| mask > u16::MAX.into()) || self.ko_traits != [0; 2]
            || self.header.ko_by_attack != [false; 2] || self.header.end_turn_after_effect
        {
            h.write_bytes(b"turn-history");
            for i in 0..2 {
                h.write_bytes(&self.ability_group_used[i].to_le_bytes());
                h.write_bytes(&self.ko_traits[i].to_le_bytes());
                h.write_bytes(&self.ko_attack_traits[i].to_le_bytes());
                h.write_u8(self.header.ko_by_attack[i] as u8);
            }
            h.write_u8(self.header.end_turn_after_effect as u8);
        }
        h.write_u16(self.header.turn_limit);
        h.write_u8(self.header.active_seat);
        h.write_u8(self.header.phase);
        h.write_u8(self.header.chooser);
        h.write_u8(self.header.outcome);
        h.write_bytes(&self.header.flags);
        h.write_bytes(&self.header.bench_limit);
        h.write_bytes(&self.header.mulligan_count);
        h.write_u8(self.header.mulligan_draws_pending);
        h.write_u8(self.header.prompt_kind);
        h.write_u8(self.header.chance_kind);
        h.write_u8(self.header.setup_done_mask);
        h.write_u8(self.header.pending_promote_mask);
        h.write_u8(self.header.checkup_stage);
        h.write_u8(self.header.setup_mulligan_phase);
        if self.scratch[SECOND_ATTACK_STATE] != 0
            || self.scratch[SECOND_ATTACK_INC_LO] != 0
            || self.scratch[SECOND_ATTACK_INC_HI] != 0
        {
            h.write_u8(0xB4);
            h.write_u8(self.scratch[SECOND_ATTACK_STATE]);
            h.write_u8(self.scratch[SECOND_ATTACK_INC_LO]);
            h.write_u8(self.scratch[SECOND_ATTACK_INC_HI]);
        }

        if self.header.stadium_card != NONE_U8 {
            h.write_u8(1);
            h.write_u8(self.header.stadium_owner);
            let mut cur = self.header.stadium_card;
            while cur != NONE_U8 {
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
        } else {
            h.write_u8(0);
        }

        if self.played_supporter_traits() != 0 {
            h.write_u8(0xBA);
            h.write_bytes(&self.played_supporter_traits().to_le_bytes());
        }
        for p_idx in 0..MAX_PILES {
            h.write_u8(self.piles[p_idx].len);
            let mut cur = self.piles[p_idx].head;
            while cur != NONE_U8 {
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u8(self.cards[cur as usize].reveal_mask);
                if self.cards[cur as usize].flags != 0 {
                    h.write_u8(self.cards[cur as usize].flags);
                }
                cur = self.cards[cur as usize].next;
            }
        }

        for slot in &self.board {
            if !slot.is_occupied() {
                h.write_u8(0);
                continue;
            }
            h.write_u8(1);
            h.write_u16(slot.incarnation);
            h.write_u16(slot.damage);
            h.write_u16(slot.turn_entered);
            h.write_u8(slot.special_conditions);
            h.write_u8(slot.ability_used_mask);
            h.write_u8(self.cards[slot.root_card as usize].owner);
            let ko_bits = slot.flags
                & (SLOT_KO_BY_ATTACK_DAMAGE
                    | SLOT_KO_BY_TERA_ATTACK_DAMAGE
                    | SLOT_CANT_EVOLVE_THIS_TURN
                    | SLOT_EVOLVED_THIS_TURN
                    | SLOT_EFFECT_KO
                    | SLOT_MOVED_TO_ACTIVE
                    | SLOT_KO_TRIGGER_QUEUED);
            if slot.lethal_attacker != 0 { h.write_u16(slot.lethal_attacker); h.write_u8(slot.lethal_prize_reduction); }
            if ko_bits != 0 {
                h.write_u8(ko_bits);
            }
            h.write_u8(self.cards[slot.root_card as usize].reveal_mask);
            h.write_u16(spec.def_id_of(CardId(slot.root_card)).0);
            let mut cur = slot.evo_head;
            while cur != NONE_U8 {
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
            let mut cur = slot.attach_head;
            while cur != NONE_U8 {
                h.write_u8(self.cards[cur as usize].zone);
                h.write_u8(self.cards[cur as usize].owner);
                h.write_u16(spec.def_id_of(CardId(cur)).0);
                cur = self.cards[cur as usize].next;
            }
            h.write_u16(u16::MAX);
        }

        h.write_u8(self.header.frame_len);
        for f in self.frames.iter().take(self.header.frame_len as usize) {
            h.write_u16(f.program_id);
            h.write_u16(f.pc);
            h.write_u16(f.actor_incarnation);
            h.write_u16(f.fuel);
            let set = matches!(
                ResumeTag::from_u8(f.resume_tag),
                ResumeTag::EndTriggerSet
                    | ResumeTag::EndDiscardSet
                    | ResumeTag::PrivateSelection
                    | ResumeTag::AttackPayment
            );
            if set {
                let mut selected:Vec<_>=(0..self.header.card_count).map(CardId).filter(|&id|f.is_pending(id)).map(|c|{
                    let row=self.cards[usize::from(c.0)];
                    (spec.def_id_of(c),row.owner,row.zone,row.host,row.reveal_mask)
                }).collect();
                selected.sort_unstable();
                h.write_u8(selected.len() as u8);
                for (id,owner,zone,host,mask) in selected {h.write_u16(id.0);h.write_bytes(&[owner,zone,host,mask]);}
            } else {for r in f.regs {h.write_u16(r);}}
            if matches!(crate::engine::ResumeTag::from_u8(f.resume_tag),
                crate::engine::ResumeTag::VmExec | crate::engine::ResumeTag::VmConfirmTrigger |
                crate::engine::ResumeTag::DeckSearchHand | crate::engine::ResumeTag::DeckSearchBench) {
                h.write_u16(if f.source_card < self.header.card_count { spec.def_id_of(CardId(f.source_card)).0 } else { u16::MAX });
            }
            h.write_u8(f.actor_seat);
            h.write_u8(f.resume_tag);
            h.write_u8(f.stage);
            if set {h.write_bytes(&f.flags[3..]);}
            else if f.resume_tag==crate::engine::ResumeTag::VmExec as u8 && f.stage==2 && spec.program(crate::ProgramId(f.program_id)).instrs.get(usize::from(f.pc))==Some(&crate::Instr::GuessHiddenStat) {
                let card=CardId(f.flags[4]);
                h.write_bytes(&f.flags[..4]);h.write_u16(spec.def_id_of(card).0);h.write_u8(self.cards[usize::from(card.0)].reveal_mask);h.write_bytes(&f.flags[5..]);
            } else {h.write_bytes(&f.flags);}
        }

        h.write_u8(self.header.effect_len);
        for e in self.effects.iter().take(self.header.effect_len as usize) {
            h.write_u16(e.subject_incarnation);
            h.write_u16(e.expiry_turn);
            h.write_u16(e.param);
            h.write_u8(e.kind);
            h.write_u8(e.subject_seat);
            h.write_u8(e.expiry_phase);
            h.write_u8(e.flags);
            if matches!(
                EffectKind::from_u8(e.kind),
                EffectKind::TurnDamageBoost
                    | EffectKind::PreventDamageAndEffectsFromFilter
                    | EffectKind::AttackHistory
                    | EffectKind::AbilityHistory
            ) {
                h.write_bytes(&e.reserved[..2]);
            }
        }

        h.write_u8(self.header.event_len);
        for ev in self.events.iter().take(self.header.event_len as usize) {
            h.write_u16(ev.amount);
            h.write_u16(ev.flags);
            h.write_u8(ev.kind);
            h.write_u8(ev.seat);
            h.write_u8(ev.slot);
        }

        if self.scratch[BENCH_DISCARD_PRIORITY] != 0 {
            h.write_u8(self.scratch[BENCH_DISCARD_PRIORITY]);
        }
        if self.scratch[DECK_MULTISET_KNOWN] != 0 {
            h.write_u8(0xD5);
            h.write_u8(self.scratch[DECK_MULTISET_KNOWN]);
        }
        let deferred_len = self.scratch[0] as usize;
        if deferred_len > 0 {
            h.write_u8(deferred_len as u8);
            let end = (4 + deferred_len * crate::vm::DEFERRED_ENTRY_BYTES).min(SCRATCH_BYTES);
            h.write_bytes(&self.scratch[4..end]);
        }

        h.finish()
    }
}

impl FnvHasher {
    pub(crate) const fn new() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }
    #[inline]
    pub(crate) fn write_u8(&mut self, b: u8) {
        self.0 ^= b as u64;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
    }
    #[inline]
    pub(crate) fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub(crate) fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }
    #[inline]
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u8(b);
        }
    }
    #[inline]
    pub(crate) const fn finish(self) -> u64 {
        self.0
    }
}

impl std::hash::Hasher for FnvHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.write_bytes(bytes);
    }
    fn finish(&self) -> u64 {
        self.0
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
    fn write_isize(&mut self, value: isize) {
        self.write_u64(value as i64 as u64);
    }
    fn write_u16(&mut self, value: u16) {
        self.write_bytes(&value.to_le_bytes());
    }
    fn write_u32(&mut self, value: u32) {
        self.write_bytes(&value.to_le_bytes());
    }
    fn write_u64(&mut self, value: u64) {
        self.write_bytes(&value.to_le_bytes());
    }
}
