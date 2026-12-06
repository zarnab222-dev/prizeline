//! Information-set resampling: hidden-pile permutation consistent with each seat's knowledge.

use super::*;

impl MatchState {
    /// Permute all cards hidden from `viewer`, respecting exact viewer-known constraints
    /// (known bottom-of-deck cards, active deck-search multiset, and kept setup opening
    /// hands containing >=1 Basic).
    pub fn clone_with_permuted_hidden(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        perm_seed: u64,
    ) -> Self {
        let mut cloned = self.snapshot();
        let mut ctr = 0u64;
        let opp = viewer.opponent();

        // 1. Viewer's own hidden Deck + Prizes (cards known to viewer, such as
        //    bottom-of-deck peeks, keep `reveal_bit_for(viewer)` and are untouched).
        let search_owner = self.active_deck_search_owner(spec, viewer);
        let viewer_searching_own_deck =
            search_owner == Some(viewer)
                || self.is_vm_deck_split_attach_slot(spec, viewer)
                || self.deck_multiset_known(viewer);
        if viewer_searching_own_deck {
            cloned.permute_hidden_piles(
                spec,
                &[(deck_pile(viewer), Zone::Deck)],
                viewer,
                perm_seed,
                &mut ctr,
            );
            cloned.permute_hidden_piles(
                spec,
                &[(prize_pile(viewer), Zone::Prizes)],
                viewer,
                perm_seed.wrapping_add(3),
                &mut ctr,
            );
        } else {
            cloned.permute_hidden_piles(
                spec,
                &[
                    (deck_pile(viewer), Zone::Deck),
                    (prize_pile(viewer), Zone::Prizes),
                ],
                viewer,
                perm_seed,
                &mut ctr,
            );
        }

        // 2. Opponent's hidden Deck + Hand + Prizes. During setup before opponent
        //    has placed their Active, preserve the constraint that opponent's kept
        //    opening hand contains >=1 Basic creature.
        if search_owner == Some(opp) {
            cloned.permute_hidden_piles(
                spec,
                &[(deck_pile(opp), Zone::Deck)],
                viewer,
                perm_seed.wrapping_add(1),
                &mut ctr,
            );
            cloned.permute_hidden_piles(
                spec,
                &[
                    (hand_pile(opp), Zone::Hand),
                    (prize_pile(opp), Zone::Prizes),
                    (reveal_pile(opp), Zone::TempReveal),
                    (shuffle_buf_pile(opp), Zone::TempReveal),
                ],
                viewer,
                perm_seed.wrapping_add(2),
                &mut ctr,
            );
        } else {
            let guess_species = self.announced_species(spec).filter(|_| self.chooser() == viewer);
            cloned.permute_hidden_piles(
                spec,
                &[
                    (deck_pile(opp), Zone::Deck),
                    (hand_pile(opp), Zone::Hand),
                    (prize_pile(opp), Zone::Prizes),
                    (reveal_pile(opp), Zone::TempReveal),
                    (shuffle_buf_pile(opp), Zone::TempReveal),
                ],
                viewer,
                perm_seed.wrapping_add(1),
                &mut ctr,
            );
            if let Some(species) = guess_species {
                // `permute_hidden_piles` already sampled the conditional deal weighted by the
                // number of `species` creatures in hand. Choose the designated hand card uniformly
                // among those `species` creatures, ordering viewer-revealed cards canonically
                // before concealed cards so equal public hand multisets couple identically.
                let hand_p = hand_pile(opp);
                let visible = REVEAL_PUBLIC | reveal_bit_for(viewer);
                let mut rev_sp = [CardId(0); MAX_CARDS];
                let mut n_rev = 0usize;
                let mut hid_sp = [CardId(0); MAX_CARDS];
                let mut n_hid = 0usize;
                let mut cur = cloned.piles[hand_p].head;
                while cur != NONE_U8 {
                    let c = CardId(cur);
                    let def = spec.def_of(c);
                    if def.supertype == crate::Supertype::Creature && def.species_id == species {
                        if (cloned.cards[cur as usize].reveal_mask & visible) != 0 {
                            rev_sp[n_rev] = c;
                            n_rev += 1;
                        } else {
                            hid_sp[n_hid] = c;
                            n_hid += 1;
                        }
                    }
                    cur = cloned.cards[cur as usize].next;
                }
                rev_sp[..n_rev].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
                let total_sp = n_rev + n_hid;
                debug_assert!(total_sp > 0);
                if total_sp > 0 {
                    let pos = keyed_bounded(
                        perm_seed,
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        &mut ctr,
                        total_sp as u64,
                    ) as usize;
                    let chosen = if pos < n_rev { rev_sp[pos] } else { hid_sp[pos - n_rev] };
                    let def_id = spec.def_id_of(chosen);
                    let card = cloned
                        .find_first_in_pile_by_def(spec, hand_p, def_id)
                        .expect("sampled hand card");
                    cloned.top_frame_mut().expect("guess frame").flags[4] = card.0;
                }
            }
        }
        if cloned.pending_pair_search(spec, opp)
            && let Some(frame) = cloned.top_frame()
            && frame.stage == 2
            && let crate::Instr::SearchDeckPairToHand { first, .. } =
                spec.program(crate::ProgramId(frame.program_id)).instrs[frame.pc as usize]
        {
            let source_species = cloned.vm_source_species(spec);
            let mut defs = [CardDefId(0); MAX_CARDS];
            let mut nd = 0usize;
            let mut cur = cloned.piles[deck_pile(opp)].head;
            while cur != NONE_U8 {
                let c = CardId(cur);
                let def_id = spec.def_id_of(c);
                if spec.def(def_id).matches_in(spec, first, source_species)
                    && !defs[..nd].contains(&def_id)
                {
                    defs[nd] = def_id;
                    nd += 1;
                }
                cur = cloned.cards[cur as usize].next;
            }
            defs[..nd].sort_unstable();
            let choice = keyed_bounded(
                perm_seed.wrapping_add(37),
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                &mut ctr,
                (nd + 1) as u64,
            ) as usize;
            let sampled = if choice == 0 {
                NONE_U8
            } else {
                cloned.deck_search_copy(spec, opp, defs[choice - 1]).0
            };
            cloned.top_frame_mut().expect("vm frame").flags[1] = sampled;
        }
        cloned.sample_group_picks(spec, viewer, perm_seed);
        cloned
    }

    pub(super) fn active_opp_hand_constraint(
        &self,
        spec: &MatchSpec,
        opp: Seat,
    ) -> Option<(crate::CardFilter, u8, Option<u16>)> {
        let frame = self.top_frame()?;
        if self.phase() != Phase::AwaitPrompt {
            return None;
        }
        let is_confirm = frame.resume_tag == crate::engine::ResumeTag::VmConfirmTrigger as u8
            && self.chooser() == opp;
        let is_vm_pc0 = frame.resume_tag == crate::engine::ResumeTag::VmExec as u8
            && frame.pc == 0
            && Seat::from_u8(frame.actor_seat) == opp;
        if !is_confirm && !is_vm_pc0 {
            return None;
        }
        let prog = spec.program(crate::ProgramId(frame.program_id));
        let (filter, min) = prog.preconditions.iter().find_map(|&c| {
            let crate::Condition::HasZoneMatching {
                seat: crate::RelSeat::Actor,
                zone: crate::PickZone::Hand,
                filter,
                min,
            } = c
            else {
                return None;
            };
            (min > 0 && filter != crate::CardFilter::Any).then_some((filter, min))
        })?;
        if is_confirm {
            let src_sp = (frame.source_card != NONE_U8)
                .then(|| spec.def_of(CardId(frame.source_card)).species_id);
            return Some((filter, min, src_sp));
        }
        let ins = *prog.instrs.first()?;
        let needed = match ins {
            crate::Instr::GuessHiddenStat if frame.stage == 1 || frame.stage == 2 => min,
            crate::Instr::PickFromZone {
                zone_owner: crate::RelSeat::Actor,
                src: crate::PickZone::Hand,
                dest: crate::PickDest::RevealInHand,
                ..
            } => min,
            crate::Instr::PickFromZone {
                zone_owner: crate::RelSeat::Actor,
                src: crate::PickZone::Hand,
                filter: pf,
                dest,
                ..
            } if pf == filter => {
                let held = u8::from(
                    frame.stage == 2
                        && matches!(
                            dest,
                            crate::PickDest::SplitHandAndAttach
                                | crate::PickDest::AttachToChosenActorSlots
                                | crate::PickDest::AttachToMatchingActorSlots(_)
                        ),
                );
                min.saturating_sub(frame.flags[4].saturating_add(held))
            }
            _ => 0,
        };
        (needed > 0).then(|| (filter, needed, self.vm_source_species(spec)))
    }

    pub(super) fn permute_hidden_piles(
        &mut self,
        spec: &MatchSpec,
        piles: &[(usize, Zone)],
        viewer: Seat,
        perm_seed: u64,
        ctr: &mut u64,
    ) {
        let held_attachment = self.hidden_attachment_constraint(spec, viewer);
        let group_knowledge = GroupKnowledge::for_piles(self, piles, viewer);
        let known_mask = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut hidden = [CardId(0); MAX_CARDS];
        let mut is_prize_pos = [false; MAX_CARDS];
        let mut is_hand_pos = [false; MAX_CARDS];
        let mut is_filtered_pick_pos = [false; MAX_CARDS];
        let top_pick_filter = self
            .active_top_deck_pick_filter(spec, viewer.opponent())
            .filter(|&(f, _, _)| f != crate::CardFilter::Any);
        let opp_hand = hand_pile(viewer.opponent());
        let has_opp_hand = piles.iter().any(|&(p, _)| p == opp_hand);
        let guess_sp = has_opp_hand
            .then(|| self.announced_species(spec).filter(|_| self.chooser() == viewer))
            .flatten();
        let hand_con = has_opp_hand
            .then(|| self.active_opp_hand_constraint(spec, viewer.opponent()))
            .flatten();
        let mut known_hand_sp = 0usize;
        let mut known_hand_other_cr = 0usize;
        let mut known_hand_match = 0usize;
        let mut bottom_hidden = [CardId(0); MAX_CARDS];
        let mut bottom_tags = [0u8; MAX_CARDS];
        let mut bottom_pos = [0usize; MAX_CARDS];
        let mut n_bottom = 0usize;
        let mut split_hidden = [CardId(0); MAX_CARDS];
        let mut split_is_hand = [false; MAX_CARDS];
        let mut n_split = 0usize;
        let mut partial_pub = [CardId(0); MAX_CARDS];
        let mut partial_pub_flag = [0u8; MAX_CARDS];
        let mut n_partial_pub = 0usize;
        let mut partial_hid_idx = [0usize; MAX_CARDS];
        let mut partial_hid_flag = [0u8; MAX_CARDS];
        let mut n_partial_hid = 0usize;
        let mut partial_slot_is_hand = [false; MAX_CARDS];
        let mut n_partial_slots = 0usize;
        let mut positions = [(CardId(0), 0u8, 0u8); MAX_CARDS];
        let mut ends = [0; MAX_PILES];
        let mut n = 0;
        let mut n_hidden = 0;
        for (i, &(pile, zone)) in piles.iter().enumerate() {
            let pile_len = self.piles[pile].len as usize;
            let filt_start = if pile == opp_hand {
                top_pick_filter.map(|(_, _, picked)| pile_len.saturating_sub(picked))
            } else {
                None
            };
            let mut pos_in_pile = 0usize;
            while let Some(card) = self.pop_pile_front(pile) {
                let is_filt_slot = filt_start.is_some_and(|s| pos_in_pile >= s);
                pos_in_pile += 1;
                let mask = self.cards[card.0 as usize].reveal_mask;
                let btag = self.cards[card.0 as usize].flags;
                positions[n] = (card, mask, btag);
                n += 1;
                if mask & known_mask == 0 {
                    let is_known_bottom = matches!(zone, Zone::Deck | Zone::Prizes)
                        && (btag & BOTTOM_GROUP_ID_MASK) != 0
                        && group_knowledge.full(btag);
                    let is_public_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (btag & BOTTOM_GROUP_ID_MASK) != 0
                        && (btag & BOTTOM_GROUP_PUBLIC) != 0
                        && (btag & BOTTOM_GROUP_MEMBER_PUBLIC) == 0;
                    let is_partial_split_pub = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (btag == SPLIT_PARTIAL_PUBLIC || btag == SPLIT_PARTIAL_PUBLIC_GROUP);
                    let is_partial_split_hid = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && self.cards[card.0 as usize].owner != viewer as u8
                        && (btag == SPLIT_PARTIAL_HIDDEN || btag == SPLIT_PARTIAL_HIDDEN_GROUP);
                    if is_known_bottom {
                        bottom_hidden[n_bottom] = card;
                        bottom_tags[n_bottom] = btag & BOTTOM_GROUP_ID_MASK;
                        bottom_pos[n_bottom] = n - 1;
                        n_bottom += 1;
                    } else if is_public_split {
                        split_hidden[n_split] = card;
                        split_is_hand[n_split] = zone == Zone::Hand;
                        n_split += 1;
                    } else if is_partial_split_pub {
                        partial_pub[n_partial_pub] = card;
                        partial_pub_flag[n_partial_pub] = btag;
                        n_partial_pub += 1;
                        partial_slot_is_hand[n_partial_slots] = zone == Zone::Hand;
                        n_partial_slots += 1;
                    } else if is_partial_split_hid {
                        partial_slot_is_hand[n_partial_slots] = zone == Zone::Hand;
                        n_partial_slots += 1;
                        partial_hid_idx[n_partial_hid] = n_hidden;
                        partial_hid_flag[n_partial_hid] = btag;
                        n_partial_hid += 1;
                        hidden[n_hidden] = card;
                        is_prize_pos[n_hidden] = false;
                        n_hidden += 1;
                    } else if matches!(zone, Zone::Deck | Zone::Prizes)
                        && group_knowledge.member(mask, btag)
                    {
                        // Pinned to its contiguous `gid` run during opponent resampling;
                        // handled in the rebuild loop alongside unknown partners from `hidden`.
                    } else {
                        hidden[n_hidden] = card;
                        is_prize_pos[n_hidden] = zone == Zone::Prizes;
                        is_hand_pos[n_hidden] = pile == opp_hand;
                        is_filtered_pick_pos[n_hidden] = is_filt_slot;
                        n_hidden += 1;
                    }
                } else if pile == opp_hand {
                    let def = spec.def_of(card);
                    if let Some(sp) = guess_sp
                        && def.supertype == crate::Supertype::Creature
                    {
                        if def.species_id == sp {
                            known_hand_sp += 1;
                        } else {
                            known_hand_other_cr += 1;
                        }
                    }
                    if let Some((f, _, src_sp)) = hand_con
                        && def.matches_in(spec, f, src_sp)
                    {
                        known_hand_match += 1;
                    }
                }
            }
            ends[i] = n;
        }
        if n_split > 1 {
            split_hidden[..n_split].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
            let n_hand_slots = split_is_hand[..n_split].iter().filter(|&&h| h).count();
            if n_hand_slots > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let mut elig = [CardId(0); MAX_CARDS];
                let mut inelig = [CardId(0); MAX_CARDS];
                let (mut ne, mut ni) = (0usize, 0usize);
                for &c in &split_hidden[..n_split] {
                    if spec.def_of(c).matches_in(spec, filter, source_species) {
                        elig[ne] = c;
                        ne += 1;
                    } else {
                        inelig[ni] = c;
                        ni += 1;
                    }
                }
                debug_assert!(ne >= n_hand_slots);
                deterministic_shuffle(
                    &mut elig[..ne],
                    perm_seed.wrapping_add(11),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let mut rest = [CardId(0); MAX_CARDS];
                let mut nr = 0usize;
                for &c in &elig[n_hand_slots..ne] {
                    rest[nr] = c;
                    nr += 1;
                }
                for &c in &inelig[..ni] {
                    rest[nr] = c;
                    nr += 1;
                }
                deterministic_shuffle(
                    &mut rest[..nr],
                    perm_seed.wrapping_add(17),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let (mut hi, mut ri) = (0usize, 0usize);
                for k in 0..n_split {
                    if split_is_hand[k] {
                        split_hidden[k] = elig[hi];
                        hi += 1;
                    } else {
                        split_hidden[k] = rest[ri];
                        ri += 1;
                    }
                }
            } else {
                deterministic_shuffle(
                    &mut split_hidden[..n_split],
                    perm_seed.wrapping_add(11),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
            }
        }
        // Shuffle each physically contiguous bottom-group run strictly within its own boundaries.
        let mut run_start = 0usize;
        while run_start < n_bottom {
            let tag = bottom_tags[run_start];
            let mut run_end = run_start + 1;
            while run_end < n_bottom
                && bottom_tags[run_end] == tag
                && bottom_pos[run_end] == bottom_pos[run_end - 1] + 1
            {
                run_end += 1;
            }
            if run_end - run_start > 1 {
                bottom_hidden[run_start..run_end]
                    .sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
                deterministic_shuffle(
                    &mut bottom_hidden[run_start..run_end],
                    perm_seed.wrapping_add(7),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
            }
            run_start = run_end;
        }
        // Concealed pile position (traversal order) that must receive a card
        // matching the held-attachment constraint.
        let held_pos = held_attachment
            .and_then(|(held, ..)| hidden[..n_hidden].iter().position(|&c| c == held));
        // During setup the opponent's concealed roots are Basic draws from the
        // same pool as their concealed piles. Occupancy and incarnations stay put.
        let opp = viewer.opponent();
        let setup_hand = piles
            .iter()
            .position(|&(p, _)| p == hand_pile(opp))
            .filter(|_| {
                matches!(
                    self.phase(),
                    Phase::SetupChooseActive | Phase::SetupChooseBench | Phase::SetupDealPrizes
                ) || (self.phase()==Phase::AwaitChance && self.header.chance_kind==ChanceKind::SetupRedraw as u8 && self.chooser()!=opp) || self.header.prompt_kind == PromptKind::ChooseMulliganDrawCount as u8
            });
        let mut hidden_slots: Vec<_> = seat_slot_range(opp)
            .filter(|&slot| {
                let root = self.board[slot].root_card;
                setup_hand.is_some()
                    && root != NONE_U8
                    && self.cards[root as usize].reveal_mask & known_mask == 0
            })
            .collect();
        // Fill narrower bench positions first. Every eligible bench root is also
        // eligible to start Active, while some Active starters can never start Benched.
        if spec.card_defs.iter().any(|d| d.setup_place_active) {
            hidden_slots.sort_by_key(|&s| is_active_slot(s));
        }
        for &slot in &hidden_slots {
            hidden[n_hidden] = CardId(self.board[slot].root_card);
            n_hidden += 1;
        }
        // Canonical concealed population: equal-information roots sharing a nonce
        // must sample identical worlds regardless of prior concealed traversal order.
        hidden[..n_hidden].sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
        for slot in hidden_slots {
            let mut eligible = hidden[..n_hidden]
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    let def = spec.def_of(**c);
                    if is_active_slot(slot) { def.can_start_active() } else { def.is_basic_creature() && !def.enter_only_via_effect }
                });
            let count = eligible.clone().count();
            let choice = keyed_bounded(
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
                count as u64,
            );
            let (index, &card) = eligible
                .nth(choice as usize)
                .expect("concealed Basic");
            n_hidden -= 1;
            hidden.swap(index, n_hidden);
            self.board[slot].root_card = card.0;
            let row = &mut self.cards[card.0 as usize];
            row.zone = Zone::BoardRoot as u8;
            row.host = slot as u8;
            row.next = NONE_U8;
            row.prev = NONE_U8;
            row.reveal_mask = reveal_bit_for(opp);
        }
        let pool = &mut hidden[..n_hidden];
        let is_starred = |c: CardId| {
            let m = self.cards[c.0 as usize].reveal_mask;
            (m & REVEAL_KNOWN_NOT_PRIZE) != 0
                || (self.cards[c.0 as usize].owner == viewer as u8
                    && (m & REVEAL_OWNER_KNOWN_NOT_PRIZE) != 0)
        };
        let n_p = is_prize_pos[..n_hidden].iter().filter(|&&p| p).count();
        let n_h = is_hand_pos[..n_hidden].iter().filter(|&&h| h).count();
        let n_s_init = pool.iter().filter(|&&c| is_starred(c)).count();
        let n_filt = is_filtered_pick_pos[..n_hidden].iter().filter(|&&f| f).count();
        fn binom_u128(n: usize, k: usize) -> u128 {
            if k > n {
                return 0;
            }
            let k = k.min(n - k);
            let mut acc = 1u128;
            for i in 1..=k {
                acc = acc * (n - k + i) as u128 / i as u128;
            }
            acc
        }
        fn sample_u128_bounded(total_w: u128, perm_seed: u64, ctr: &mut u64) -> u128 {
            if total_w <= 1 {
                return 0;
            }
            if total_w <= u64::MAX as u128 {
                return keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, total_w as u64)
                    as u128;
            }
            let shift = 128 - total_w.leading_zeros();
            let hi_bits = shift - 64;
            let hi_bound = 1u64 << hi_bits;
            loop {
                let hi = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, hi_bound);
                let lo_hi = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, 1u64 << 32);
                let lo_lo = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, 1u64 << 32);
                let v = ((hi as u128) << 64) | ((lo_hi as u128) << 32) | (lo_lo as u128);
                if v < total_w {
                    return v;
                }
            }
        }
        let hand_need = hand_con.map_or(0, |(_, m, _)| (m as usize).saturating_sub(known_hand_match));
        if let Some(species) = guess_sp
            && n_filt == 0
            && held_pos.is_none()
            && n_h > 0
        {
            // Exact O(N) constructive sampling for GuessHiddenStat stage 2:
            // conditions jointly on `known_hand_sp + ks >= 1`, any active creature-minimum
            // hand precondition `ks + ko >= need_cr`, starred non-prize exclusion, and the
            // `(known_hand_sp + ks)` uniform hand-position weight factor.
            let min_cr = hand_con.map_or(0, |(_, m, _)| m as usize);
            let need_cr = min_cr.saturating_sub(known_hand_sp + known_hand_other_cr);
            let track_prizes = n_p > 0 && n_s_init > 0;
            let eff_p = if track_prizes { n_p } else { 0 };
            let mut u_sp = [CardId(0); MAX_CARDS];
            let mut u_oc = [CardId(0); MAX_CARDS];
            let mut u_nc = [CardId(0); MAX_CARDS];
            let mut s_sp = [CardId(0); MAX_CARDS];
            let mut s_oc = [CardId(0); MAX_CARDS];
            let mut s_nc = [CardId(0); MAX_CARDS];
            let (mut nu_s, mut nu_o, mut nu_r, mut ns_s, mut ns_o, mut ns_r) = (0, 0, 0, 0, 0, 0);
            for &c in pool.iter() {
                let def = spec.def_of(c);
                let star = track_prizes && is_starred(c);
                let kind = if def.supertype == crate::Supertype::Creature {
                    if def.species_id == species { 0 } else { 1 }
                } else {
                    2
                };
                match (star, kind) {
                    (false, 0) => { u_sp[nu_s] = c; nu_s += 1; }
                    (false, 1) => { u_oc[nu_o] = c; nu_o += 1; }
                    (false, _) => { u_nc[nu_r] = c; nu_r += 1; }
                    (true, 0) => { s_sp[ns_s] = c; ns_s += 1; }
                    (true, 1) => { s_oc[ns_o] = c; ns_o += 1; }
                    (true, _) => { s_nc[ns_r] = c; ns_r += 1; }
                }
            }
            let eval_weight = |xp: usize, xo: usize, ks: usize, ko: usize| -> u128 {
                let xr = eff_p - xp - xo;
                let ms = (nu_s - xp) + ns_s;
                let mo = (nu_o - xo) + ns_o;
                let mr = (nu_r - xr) + ns_r;
                let kr = n_h - ks - ko;
                let wp = binom_u128(nu_s, xp) * binom_u128(nu_o, xo) * binom_u128(nu_r, xr);
                let wh = binom_u128(ms, ks) * binom_u128(mo, ko) * binom_u128(mr, kr);
                wp * wh * ((known_hand_sp + ks) as u128)
            };
            let mut total_w = 0u128;
            for xp in 0..=eff_p.min(nu_s) {
                for xo in 0..=(eff_p - xp).min(nu_o) {
                    let xr = eff_p - xp - xo;
                    if xr > nu_r { continue; }
                    let ms = (nu_s - xp) + ns_s;
                    let mo = (nu_o - xo) + ns_o;
                    let mr = (nu_r - xr) + ns_r;
                    let ks_lo = usize::from(known_hand_sp == 0);
                    for ks in ks_lo..=n_h.min(ms) {
                        let ko_lo = need_cr.saturating_sub(ks).max(n_h.saturating_sub(ks + mr));
                        let ko_hi = (n_h - ks).min(mo);
                        for ko in ko_lo..=ko_hi {
                            total_w += eval_weight(xp, xo, ks, ko);
                        }
                    }
                }
            }
            if total_w > 0 {
                let target = sample_u128_bounded(total_w, perm_seed, ctr);
                let mut acc = 0u128;
                let mut picked = (0usize, 0usize, 0usize, 0usize);
                'select_guess: for xp in 0..=eff_p.min(nu_s) {
                    for xo in 0..=(eff_p - xp).min(nu_o) {
                        let xr = eff_p - xp - xo;
                        if xr > nu_r { continue; }
                        let ms = (nu_s - xp) + ns_s;
                        let mo = (nu_o - xo) + ns_o;
                        let mr = (nu_r - xr) + ns_r;
                        let ks_lo = usize::from(known_hand_sp == 0);
                        for ks in ks_lo..=n_h.min(ms) {
                            let ko_lo = need_cr.saturating_sub(ks).max(n_h.saturating_sub(ks + mr));
                            let ko_hi = (n_h - ks).min(mo);
                            for ko in ko_lo..=ko_hi {
                                acc += eval_weight(xp, xo, ks, ko);
                                if target < acc {
                                    picked = (xp, xo, ks, ko);
                                    break 'select_guess;
                                }
                            }
                        }
                    }
                }
                let (xp, xo, ks, ko) = picked;
                let xr = eff_p - xp - xo;
                let kr = n_h - ks - ko;
                deterministic_shuffle(&mut u_sp[..nu_s], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut u_oc[..nu_o], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut u_nc[..nu_r], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut prize_cards = [CardId(0); MAX_CARDS];
                let mut np_c = 0usize;
                for &c in &u_sp[..xp] { prize_cards[np_c] = c; np_c += 1; }
                for &c in &u_oc[..xo] { prize_cards[np_c] = c; np_c += 1; }
                for &c in &u_nc[..xr] { prize_cards[np_c] = c; np_c += 1; }
                deterministic_shuffle(&mut prize_cards[..np_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut rem_sp = [CardId(0); MAX_CARDS];
                let mut rem_oc = [CardId(0); MAX_CARDS];
                let mut rem_nc = [CardId(0); MAX_CARDS];
                let (mut nrs, mut nro, mut nrr) = (0, 0, 0);
                for &c in &u_sp[xp..nu_s] { rem_sp[nrs] = c; nrs += 1; }
                for &c in &s_sp[..ns_s] { rem_sp[nrs] = c; nrs += 1; }
                for &c in &u_oc[xo..nu_o] { rem_oc[nro] = c; nro += 1; }
                for &c in &s_oc[..ns_o] { rem_oc[nro] = c; nro += 1; }
                for &c in &u_nc[xr..nu_r] { rem_nc[nrr] = c; nrr += 1; }
                for &c in &s_nc[..ns_r] { rem_nc[nrr] = c; nrr += 1; }
                deterministic_shuffle(&mut rem_sp[..nrs], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut rem_oc[..nro], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut rem_nc[..nrr], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut hand_cards = [CardId(0); MAX_CARDS];
                let mut nh_c = 0usize;
                for &c in &rem_sp[..ks] { hand_cards[nh_c] = c; nh_c += 1; }
                for &c in &rem_oc[..ko] { hand_cards[nh_c] = c; nh_c += 1; }
                for &c in &rem_nc[..kr] { hand_cards[nh_c] = c; nh_c += 1; }
                deterministic_shuffle(&mut hand_cards[..nh_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut other_cards = [CardId(0); MAX_CARDS];
                let mut no_c = 0usize;
                for &c in &rem_sp[ks..nrs] { other_cards[no_c] = c; no_c += 1; }
                for &c in &rem_oc[ko..nro] { other_cards[no_c] = c; no_c += 1; }
                for &c in &rem_nc[kr..nrr] { other_cards[no_c] = c; no_c += 1; }
                deterministic_shuffle(&mut other_cards[..no_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let (mut pi, mut hi, mut oi) = (0usize, 0usize, 0usize);
                for h in 0..n_hidden {
                    if track_prizes && is_prize_pos[h] {
                        pool[h] = prize_cards[pi];
                        pi += 1;
                    } else if is_hand_pos[h] {
                        pool[h] = hand_cards[hi];
                        hi += 1;
                    } else {
                        pool[h] = other_cards[oi];
                        oi += 1;
                    }
                }
            } else {
                deterministic_shuffle(pool, perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            }
        } else if let Some((hfilter, _, hsrc)) = hand_con
            && hand_need > 0
            && n_filt == 0
            && n_h > 0
        {
            // Exact O(N) constructive hypergeometric sampling for pc==0 / VmConfirmTrigger
            // Actor Hand HasZoneMatching preconditions (zero rejection loop even for min=29/58),
            // including simultaneous exact placement of any privately held attachment (`held_pos`).
            let track_prizes = n_p > 0 && n_s_init > 0;
            let eff_p = if track_prizes { n_p } else { 0 };
            let mut u_elig = [CardId(0); MAX_CARDS];
            let mut u_inelig = [CardId(0); MAX_CARDS];
            let mut s_elig = [CardId(0); MAX_CARDS];
            let mut s_inelig = [CardId(0); MAX_CARDS];
            let (mut n_ue, mut n_ui, mut n_se, mut n_si) = (0, 0, 0, 0);
            for &c in pool.iter() {
                let star = track_prizes && is_starred(c);
                let matched = spec.def_of(c).matches_in(spec, hfilter, hsrc);
                match (star, matched) {
                    (false, true) => { u_elig[n_ue] = c; n_ue += 1; }
                    (false, false) => { u_inelig[n_ui] = c; n_ui += 1; }
                    (true, true) => { s_elig[n_se] = c; n_se += 1; }
                    (true, false) => { s_inelig[n_si] = c; n_si += 1; }
                }
            }
            let hypergeom_sum = |ue: usize, ui: usize, se: usize, si: usize| -> u128 {
                let x_lo = eff_p.saturating_sub(ui);
                let x_hi = eff_p.min(ue);
                let mut sum = 0u128;
                for x in x_lo..=x_hi {
                    let m_rem = (ue - x) + se;
                    let u_rem = (ui - (eff_p - x)) + si;
                    let k_lo = hand_need.max(n_h.saturating_sub(u_rem));
                    let k_hi = n_h.min(m_rem);
                    if k_lo > k_hi { continue; }
                    let wp = binom_u128(ue, x) * binom_u128(ui, eff_p - x);
                    for k in k_lo..=k_hi {
                        sum += wp * binom_u128(m_rem, k) * binom_u128(u_rem, n_h - k);
                    }
                }
                sum
            };
            let mut chosen_held: Option<(usize, CardId)> = None;
            if let Some((_, af, aelem)) = held_attachment
                && let Some(hpos) = held_pos
            {
                debug_assert!(!is_prize_pos[hpos] && !is_hand_pos[hpos]);
                let held_ok = |card: CardId| {
                    let def = spec.def_of(card);
                    def.matches_in(spec, af, None)
                        && aelem.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
                };
                let c_ue = u_elig[..n_ue].iter().copied().filter(|&c| held_ok(c)).count();
                let c_ui = u_inelig[..n_ui].iter().copied().filter(|&c| held_ok(c)).count();
                let c_se = s_elig[..n_se].iter().copied().filter(|&c| held_ok(c)).count();
                let c_si = s_inelig[..n_si].iter().copied().filter(|&c| held_ok(c)).count();
                let cls_w = [
                    if c_ue > 0 { c_ue as u128 * hypergeom_sum(n_ue - 1, n_ui, n_se, n_si) } else { 0 },
                    if c_ui > 0 { c_ui as u128 * hypergeom_sum(n_ue, n_ui - 1, n_se, n_si) } else { 0 },
                    if c_se > 0 { c_se as u128 * hypergeom_sum(n_ue, n_ui, n_se - 1, n_si) } else { 0 },
                    if c_si > 0 { c_si as u128 * hypergeom_sum(n_ue, n_ui, n_se, n_si - 1) } else { 0 },
                ];
                let held_total: u128 = cls_w.iter().sum();
                if held_total > 0 {
                    let rem_t = sample_u128_bounded(held_total, perm_seed, ctr);
                    let pick_from = |arr: &mut [CardId; MAX_CARDS], len: &mut usize, nth: usize| -> CardId {
                        let (pos, &card) = arr[..*len]
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| held_ok(**c))
                            .nth(nth)
                            .expect("held-eligible card");
                        arr.copy_within(pos + 1..*len, pos);
                        *len -= 1;
                        card
                    };
                    let card = if rem_t < cls_w[0] {
                        let nth = (rem_t / (cls_w[0] / c_ue as u128)) as usize;
                        pick_from(&mut u_elig, &mut n_ue, nth)
                    } else if rem_t < cls_w[0] + cls_w[1] {
                        let nth = ((rem_t - cls_w[0]) / (cls_w[1] / c_ui as u128)) as usize;
                        pick_from(&mut u_inelig, &mut n_ui, nth)
                    } else if rem_t < cls_w[0] + cls_w[1] + cls_w[2] {
                        let nth = ((rem_t - cls_w[0] - cls_w[1]) / (cls_w[2] / c_se as u128)) as usize;
                        pick_from(&mut s_elig, &mut n_se, nth)
                    } else {
                        let nth = ((rem_t - cls_w[0] - cls_w[1] - cls_w[2]) / (cls_w[3] / c_si as u128)) as usize;
                        pick_from(&mut s_inelig, &mut n_si, nth)
                    };
                    chosen_held = Some((hpos, card));
                }
            }
            let x_lo = eff_p.saturating_sub(n_ui);
            let x_hi = eff_p.min(n_ue);
            let total_w = hypergeom_sum(n_ue, n_ui, n_se, n_si);
            if total_w > 0 && (held_pos.is_none() || chosen_held.is_some()) {
                let target = sample_u128_bounded(total_w, perm_seed, ctr);
                let mut acc = 0u128;
                let mut chosen = (x_lo, hand_need);
                'select_hand: for x in x_lo..=x_hi {
                    let m_rem = (n_ue - x) + n_se;
                    let u_rem = (n_ui - (eff_p - x)) + n_si;
                    let k_lo = hand_need.max(n_h.saturating_sub(u_rem));
                    let k_hi = n_h.min(m_rem);
                    if k_lo > k_hi { continue; }
                    let wp = binom_u128(n_ue, x) * binom_u128(n_ui, eff_p - x);
                    for k in k_lo..=k_hi {
                        acc += wp * binom_u128(m_rem, k) * binom_u128(u_rem, n_h - k);
                        if target < acc {
                            chosen = (x, k);
                            break 'select_hand;
                        }
                    }
                }
                let (cx, ck) = chosen;
                deterministic_shuffle(&mut u_elig[..n_ue], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut u_inelig[..n_ui], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut prize_cards = [CardId(0); MAX_CARDS];
                let mut np_c = 0usize;
                for &c in &u_elig[..cx] { prize_cards[np_c] = c; np_c += 1; }
                for &c in &u_inelig[..eff_p - cx] { prize_cards[np_c] = c; np_c += 1; }
                deterministic_shuffle(&mut prize_cards[..np_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut np_elig = [CardId(0); MAX_CARDS];
                let mut np_inelig = [CardId(0); MAX_CARDS];
                let (mut npe, mut npi) = (0usize, 0usize);
                for &c in &u_elig[cx..n_ue] { np_elig[npe] = c; npe += 1; }
                for &c in &s_elig[..n_se] { np_elig[npe] = c; npe += 1; }
                for &c in &u_inelig[eff_p - cx..n_ui] { np_inelig[npi] = c; npi += 1; }
                for &c in &s_inelig[..n_si] { np_inelig[npi] = c; npi += 1; }
                deterministic_shuffle(&mut np_elig[..npe], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                deterministic_shuffle(&mut np_inelig[..npi], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut hand_cards = [CardId(0); MAX_CARDS];
                let mut nh_c = 0usize;
                for &c in &np_elig[..ck] { hand_cards[nh_c] = c; nh_c += 1; }
                for &c in &np_inelig[..n_h - ck] { hand_cards[nh_c] = c; nh_c += 1; }
                deterministic_shuffle(&mut hand_cards[..nh_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let mut other_cards = [CardId(0); MAX_CARDS];
                let mut no_c = 0usize;
                for &c in &np_elig[ck..npe] { other_cards[no_c] = c; no_c += 1; }
                for &c in &np_inelig[n_h - ck..npi] { other_cards[no_c] = c; no_c += 1; }
                deterministic_shuffle(&mut other_cards[..no_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
                let (mut pi, mut hi, mut oi) = (0usize, 0usize, 0usize);
                for h in 0..n_hidden {
                    if let Some((hp, hc)) = chosen_held && h == hp {
                        pool[h] = hc;
                    } else if track_prizes && is_prize_pos[h] {
                        pool[h] = prize_cards[pi];
                        pi += 1;
                    } else if is_hand_pos[h] {
                        pool[h] = hand_cards[hi];
                        hi += 1;
                    } else {
                        pool[h] = other_cards[oi];
                        oi += 1;
                    }
                }
            } else {
                deterministic_shuffle(pool, perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            }
        } else if n_p > 0 && n_s_init > 0 && n_filt > 0
            && let Some((filter, source_species, _)) = top_pick_filter
        {
            let matches_f = |c: CardId| spec.def_of(c).matches_filter_from(filter, source_species);
            let mut u_elig = [CardId(0); MAX_CARDS];
            let mut u_inelig = [CardId(0); MAX_CARDS];
            let mut s_elig = [CardId(0); MAX_CARDS];
            let mut s_inelig = [CardId(0); MAX_CARDS];
            let (mut n_ue, mut n_ui, mut n_se, mut n_si) = (0, 0, 0, 0);
            for &c in pool.iter() {
                match (is_starred(c), matches_f(c)) {
                    (false, true) => { u_elig[n_ue] = c; n_ue += 1; }
                    (false, false) => { u_inelig[n_ui] = c; n_ui += 1; }
                    (true, true) => { s_elig[n_se] = c; n_se += 1; }
                    (true, false) => { s_inelig[n_si] = c; n_si += 1; }
                }
            }
            let x_lo = n_p.saturating_sub(n_ui);
            let x_hi = n_p.min(n_ue).min((n_ue + n_se).saturating_sub(n_filt));
            let mut weights = [0u128; MAX_CARDS];
            let mut total_w = 0u128;
            for (x, slot) in weights.iter_mut().enumerate().take(x_hi + 1).skip(x_lo) {
                let w = binom_u128(n_ue, x)
                    * binom_u128(n_ui, n_p - x)
                    * binom_u128(n_ue - x + n_se, n_filt);
                *slot = w;
                total_w += w;
            }
            let chosen_x = if x_lo == x_hi {
                x_lo
            } else {
                let target = if total_w <= u64::MAX as u128 {
                    keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, total_w as u64)
                        as u128
                } else {
                    let shift = 128 - total_w.leading_zeros();
                    let hi_bits = shift - 64;
                    let hi_bound = 1u64 << hi_bits;
                    loop {
                        let hi = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, hi_bound);
                        let lo = keyed_bounded(perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, u64::MAX);
                        let v = ((hi as u128) << 64) | (lo as u128);
                        if v < total_w {
                            break v;
                        }
                    }
                };
                let mut acc = 0u128;
                let mut res = x_lo;
                for (x, &w) in weights.iter().enumerate().take(x_hi + 1).skip(x_lo) {
                    acc += w;
                    if target < acc {
                        res = x;
                        break;
                    }
                }
                res
            };
            deterministic_shuffle(&mut u_elig[..n_ue], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            deterministic_shuffle(&mut u_inelig[..n_ui], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut prize_cards = [CardId(0); MAX_CARDS];
            let mut np_c = 0usize;
            for &c in &u_elig[..chosen_x] { prize_cards[np_c] = c; np_c += 1; }
            for &c in &u_inelig[..n_p - chosen_x] { prize_cards[np_c] = c; np_c += 1; }
            deterministic_shuffle(&mut prize_cards[..np_c], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut np_elig = [CardId(0); MAX_CARDS];
            let mut n_npe = 0usize;
            for &c in &u_elig[chosen_x..n_ue] { np_elig[n_npe] = c; n_npe += 1; }
            for &c in &s_elig[..n_se] { np_elig[n_npe] = c; n_npe += 1; }
            deterministic_shuffle(&mut np_elig[..n_npe], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut rest_np = [CardId(0); MAX_CARDS];
            let mut n_rnp = 0usize;
            for &c in &np_elig[n_filt..n_npe] { rest_np[n_rnp] = c; n_rnp += 1; }
            for &c in &u_inelig[n_p - chosen_x..n_ui] { rest_np[n_rnp] = c; n_rnp += 1; }
            for &c in &s_inelig[..n_si] { rest_np[n_rnp] = c; n_rnp += 1; }
            deterministic_shuffle(&mut rest_np[..n_rnp], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let (mut pi, mut fi, mut ri) = (0usize, 0usize, 0usize);
            for h in 0..n_hidden {
                if is_prize_pos[h] {
                    pool[h] = prize_cards[pi];
                    pi += 1;
                } else if is_filtered_pick_pos[h] {
                    pool[h] = np_elig[fi];
                    fi += 1;
                } else {
                    pool[h] = rest_np[ri];
                    ri += 1;
                }
            }
        } else if n_p > 0 && n_s_init > 0 {
            // Exact uniform resampling over valid bijections where starred non-prize
            // cards never enter `Zone::Prizes` (and `held_attachment`, if active, is satisfied).
            let mut starred = [CardId(0); MAX_CARDS];
            let mut unstarred = [CardId(0); MAX_CARDS];
            let (mut n_s, mut n_u) = (0usize, 0usize);
            for &c in pool.iter() {
                if is_starred(c) {
                    starred[n_s] = c;
                    n_s += 1;
                } else {
                    unstarred[n_u] = c;
                    n_u += 1;
                }
            }
            debug_assert!(n_u >= n_p);
            let mut chosen_held: Option<(usize, CardId)> = None;
            if let Some((_, filter, element)) = held_attachment
                && let Some(hpos) = held_pos
            {
                debug_assert!(!is_prize_pos[hpos]);
                let eligible = |card: CardId| {
                    let def = spec.def_of(card);
                    def.matches_in(spec, filter, None) && element.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
                };
                let elig_s = starred[..n_s].iter().copied().filter(|&c| eligible(c)).count();
                let elig_u = unstarred[..n_u].iter().copied().filter(|&c| eligible(c)).count();
                let w_s = n_u as u64;
                let w_u = (n_u - n_p) as u64;
                let total_w = (elig_s as u64) * w_s + (elig_u as u64) * w_u;
                let pick = keyed_bounded(
                    perm_seed,
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                    total_w,
                );
                if pick < (elig_s as u64) * w_s {
                    let nth = (pick / w_s) as usize;
                    let (pos, &card) = starred[..n_s]
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| eligible(**c))
                        .nth(nth)
                        .expect("eligible starred card");
                    starred.copy_within(pos + 1..n_s, pos);
                    n_s -= 1;
                    chosen_held = Some((hpos, card));
                } else {
                    let nth = ((pick - (elig_s as u64) * w_s) / w_u) as usize;
                    let (pos, &card) = unstarred[..n_u]
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| eligible(**c))
                        .nth(nth)
                        .expect("eligible unstarred card");
                    unstarred.copy_within(pos + 1..n_u, pos);
                    n_u -= 1;
                    chosen_held = Some((hpos, card));
                }
            }
            deterministic_shuffle(
                &mut unstarred[..n_u],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            let mut non_prize = [CardId(0); MAX_CARDS];
            let mut n_np = 0usize;
            for &c in &unstarred[n_p..n_u] {
                non_prize[n_np] = c;
                n_np += 1;
            }
            for &c in &starred[..n_s] {
                non_prize[n_np] = c;
                n_np += 1;
            }
            deterministic_shuffle(
                &mut non_prize[..n_np],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            let (mut p_idx, mut np_idx) = (0usize, 0usize);
            for h in 0..n_hidden {
                if let Some((hpos, card)) = chosen_held
                    && h == hpos
                {
                    pool[h] = card;
                } else if is_prize_pos[h] {
                    pool[h] = unstarred[p_idx];
                    p_idx += 1;
                } else {
                    pool[h] = non_prize[np_idx];
                    np_idx += 1;
                }
            }
            debug_assert_eq!(p_idx, n_p);
            debug_assert_eq!(np_idx, n_np);
        } else if let Some((_, filter, element)) = held_attachment
            && let Some(index) = held_pos
        {
            // Sample the constrained position first; uniformly permute everything else.
            let eligible = |card: &CardId| {
                let def = spec.def_of(*card);
                def.matches_in(spec, filter, None) && element.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
            };
            let count = pool.iter().copied().filter(eligible).count();
            let choice = keyed_bounded(
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
                count as u64,
            );
            let (sample, _) = pool
                .iter()
                .enumerate()
                .filter(|(_, card)| eligible(card))
                .nth(choice as usize)
                .expect("held card is eligible");
            pool.swap(sample, n_hidden - 1);
            deterministic_shuffle(
                &mut pool[..n_hidden - 1],
                perm_seed,
                0xDEAD_BEEF,
                RngDomain::DeckShuffle,
                ctr,
            );
            pool.swap(index, n_hidden - 1);
        } else if n_filt > 0
            && let Some((filter, source_species, _)) = top_pick_filter
        {
            let mut elig = [CardId(0); MAX_CARDS];
            let mut inelig = [CardId(0); MAX_CARDS];
            let (mut ne, mut ni) = (0usize, 0usize);
            for &c in pool.iter() {
                if spec.def_of(c).matches_filter_from(filter, source_species) {
                    elig[ne] = c;
                    ne += 1;
                } else {
                    inelig[ni] = c;
                    ni += 1;
                }
            }
            debug_assert!(ne >= n_filt);
            deterministic_shuffle(&mut elig[..ne], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let mut rest = [CardId(0); MAX_CARDS];
            let mut nr = 0usize;
            for &c in &elig[n_filt..ne] { rest[nr] = c; nr += 1; }
            for &c in &inelig[..ni] { rest[nr] = c; nr += 1; }
            deterministic_shuffle(&mut rest[..nr], perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
            let (mut fi, mut ri) = (0usize, 0usize);
            for h in 0..n_hidden {
                if is_filtered_pick_pos[h] {
                    pool[h] = elig[fi];
                    fi += 1;
                } else {
                    pool[h] = rest[ri];
                    ri += 1;
                }
            }
        } else {
            deterministic_shuffle(pool, perm_seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
        }

        if let Some(i) = setup_hand.filter(|_| !self.board[active_slot(opp)].is_occupied()) {
            let start = if i == 0 { 0 } else { ends[i - 1] };
            let hand = &positions[start..ends[i]];
            let known_basic = hand.iter().any(|&(card, mask, _)| {
                mask & known_mask != 0 && spec.def_of(card).can_start_active()
            });
            if !known_basic {
                let concealed = |p: &&(CardId, u8, u8)| p.1 & known_mask == 0;
                let offset = positions[..start].iter().filter(concealed).count();
                let length = hand.iter().filter(concealed).count();
                // Condition the uniform permutation on the publicly known keep.
                while !pool[offset..offset + length]
                    .iter()
                    .any(|&c| spec.def_of(c).can_start_active())
                {
                    deterministic_shuffle(
                        pool,
                        perm_seed,
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                    );
                }
            }
        }
        // Assemble partial-public split slots (pinned public members + fresh hidden partners)
        // using the exact hidden indices of the partial-split slots so `is_prize_pos` stays
        // aligned, and ensure enough filter-matching hidden partners are drawn for `Zone::Hand`.
        let mut partial_out = [(CardId(0), 0u8, 0u8); MAX_CARDS];
        if n_partial_slots > 0 {
            let n_hand = partial_slot_is_hand[..n_partial_slots]
                .iter()
                .filter(|&&h| h)
                .count();
            if n_hand > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let matches_f = |c: CardId| spec.def_of(c).matches_filter_from(filter, source_species);
                let pub_elig = partial_pub[..n_partial_pub]
                    .iter()
                    .filter(|&&c| matches_f(c))
                    .count();
                let need_hid_elig = n_hand.saturating_sub(pub_elig);
                let mut cur_hid_elig = partial_hid_idx[..n_partial_hid]
                    .iter()
                    .filter(|&&idx| matches_f(hidden[idx]))
                    .count();
                while cur_hid_elig < need_hid_elig {
                    let Some(j) = (0..n_partial_hid)
                        .find(|&j| !matches_f(hidden[partial_hid_idx[j]]))
                    else {
                        break;
                    };
                    let p_idx = partial_hid_idx[j];
                    let mut p_starred = is_starred(hidden[p_idx]);
                    let mut swap_cands = [0usize; MAX_CARDS];
                    let mut n_sc = 0usize;
                    for q in 0..n_hidden {
                        if partial_hid_idx[..n_partial_hid].contains(&q) || Some(q) == held_pos {
                            continue;
                        }
                        if matches_f(hidden[q]) && (!is_prize_pos[q] || !p_starred) {
                            swap_cands[n_sc] = q;
                            n_sc += 1;
                        }
                    }
                    if n_sc == 0 && p_starred {
                        // All remaining eligible cards sit in prizes while `p_idx` holds a starred
                        // card. Swap `p_idx` with an unstarred non-prize card first so prizes stay unstarred.
                        if let Some(r) = (0..n_hidden).find(|&r| {
                            !is_prize_pos[r]
                                && !is_starred(hidden[r])
                                && !partial_hid_idx[..n_partial_hid].contains(&r)
                                && Some(r) != held_pos
                        }) {
                            hidden.swap(p_idx, r);
                            p_starred = false;
                            for q in 0..n_hidden {
                                if partial_hid_idx[..n_partial_hid].contains(&q)
                                    || Some(q) == held_pos
                                {
                                    continue;
                                }
                                if matches_f(hidden[q]) && (!is_prize_pos[q] || !p_starred) {
                                    swap_cands[n_sc] = q;
                                    n_sc += 1;
                                }
                            }
                        }
                    }
                    debug_assert!(n_sc > 0, "must have eligible hidden partner for partial split");
                    let pick = keyed_bounded(
                        perm_seed.wrapping_add(29),
                        0xDEAD_BEEF,
                        RngDomain::DeckShuffle,
                        ctr,
                        n_sc as u64,
                    ) as usize;
                    hidden.swap(p_idx, swap_cands[pick]);
                    cur_hid_elig += 1;
                }
            }
            let mut members = [(CardId(0), 0u8, 0u8); MAX_CARDS];
            let mut nm = 0usize;
            for j in 0..n_partial_pub {
                let c = partial_pub[j];
                let m = self.cards[c.0 as usize].reveal_mask;
                members[nm] = (c, m, partial_pub_flag[j]);
                nm += 1;
            }
            let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
            let opp_mask = reveal_bit_for(viewer.opponent());
            for j in 0..n_partial_hid {
                let c = hidden[partial_hid_idx[j]];
                let keep_np = self.cards[c.0 as usize].reveal_mask & strip_bits;
                members[nm] = (c, opp_mask | keep_np, partial_hid_flag[j]);
                nm += 1;
            }
            members[..nm].sort_unstable_by_key(|&(c, _, _)| (spec.def_id_of(c), c.0));
            if n_hand > 0
                && let Some((filter, source_species, _)) = top_pick_filter
            {
                let mut elig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let mut inelig = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let (mut ne, mut ni) = (0usize, 0usize);
                for &entry in &members[..nm] {
                    if spec
                        .def_of(entry.0)
                        .matches_in(spec, filter, source_species)
                    {
                        elig[ne] = entry;
                        ne += 1;
                    } else {
                        inelig[ni] = entry;
                        ni += 1;
                    }
                }
                debug_assert!(ne >= n_hand);
                deterministic_shuffle(
                    &mut elig[..ne],
                    perm_seed.wrapping_add(19),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let mut rest = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                let mut nr = 0usize;
                for &e in &elig[n_hand..ne] {
                    rest[nr] = e;
                    nr += 1;
                }
                for &e in &inelig[..ni] {
                    rest[nr] = e;
                    nr += 1;
                }
                deterministic_shuffle(
                    &mut rest[..nr],
                    perm_seed.wrapping_add(23),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                let (mut hi, mut ri) = (0usize, 0usize);
                for k in 0..n_partial_slots {
                    if partial_slot_is_hand[k] {
                        partial_out[k] = elig[hi];
                        hi += 1;
                    } else {
                        partial_out[k] = rest[ri];
                        ri += 1;
                    }
                }
            } else {
                deterministic_shuffle(
                    &mut members[..nm],
                    perm_seed.wrapping_add(19),
                    0xDEAD_BEEF,
                    RngDomain::DeckShuffle,
                    ctr,
                );
                partial_out[..nm].copy_from_slice(&members[..nm]);
            }
        }
        let mut replacements = hidden[..n_hidden].iter();
        let mut bottom_replacements = bottom_hidden[..n_bottom].iter();
        let mut split_replacements = split_hidden[..n_split].iter();
        let mut partial_replacements = partial_out[..n_partial_slots].iter();
        let mut start = 0;
        for (i, &(pile, zone)) in piles.iter().enumerate() {
            let mut idx = start;
            let end = ends[i];
            while idx < end {
                let (original, mask, bgroup) = positions[idx];
                let gid = bgroup & BOTTOM_GROUP_ID_MASK;
                if matches!(zone, Zone::Deck | Zone::Prizes)
                    && mask & known_mask == 0
                    && gid != 0
                    && !group_knowledge.full(bgroup)
                {
                    let mut run_end = idx + 1;
                    let mut has_member_pub = group_knowledge.member(mask, bgroup);
                    while run_end < end {
                        let (_, m2, bg2) = positions[run_end];
                        if (m2 & known_mask) != 0
                            || (bg2 & BOTTOM_GROUP_ID_MASK) != gid
                            || group_knowledge.full(bg2)
                        {
                            break;
                        }
                        if group_knowledge.member(m2, bg2) {
                            has_member_pub = true;
                        }
                        run_end += 1;
                    }
                    if has_member_pub {
                        let run_len = run_end - idx;
                        let mut run_cards = [(CardId(0), 0u8, 0u8); MAX_CARDS];
                        let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
                        for (k, &(orig_c, orig_m, orig_bg)) in
                            positions[idx..run_end].iter().enumerate()
                        {
                            if group_knowledge.member(orig_m, orig_bg) {
                                let c_mask = self.cards[orig_c.0 as usize].reveal_mask;
                                run_cards[k] = (orig_c, c_mask, orig_bg);
                            } else {
                                let c = *replacements
                                    .next()
                                    .expect("one replacement per hidden position");
                                let keep_not_prize = self.cards[c.0 as usize].reveal_mask
                                    & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                                run_cards[k] = (c, (orig_m & !strip_bits) | keep_not_prize, gid);
                            }
                        }
                        if run_len > 1 {
                            run_cards[..run_len]
                                .sort_unstable_by_key(|&(c, _, _)| (spec.def_id_of(c), c.0));
                            deterministic_shuffle(
                                &mut run_cards[..run_len],
                                perm_seed.wrapping_add(13),
                                0xDEAD_BEEF,
                                RngDomain::DeckShuffle,
                                ctr,
                            );
                        }
                        for &(card, out_mask, out_group) in &run_cards[..run_len] {
                            self.cards[card.0 as usize].flags = out_group;
                            self.push_pile_back(pile, card, zone, out_mask);
                            if zone == Zone::Prizes { self.cards[card.0 as usize].flags = out_group; }
                        }
                        idx = run_end;
                        continue;
                    }
                }
                let (card, out_mask, out_group) = if mask & known_mask == 0 {
                    let is_known_bottom = matches!(zone, Zone::Deck | Zone::Prizes)
                        && gid != 0
                        && group_knowledge.full(bgroup);
                    let is_public_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && self.cards[original.0 as usize].owner != viewer as u8
                        && gid != 0
                        && (bgroup & BOTTOM_GROUP_PUBLIC) != 0
                        && (bgroup & BOTTOM_GROUP_MEMBER_PUBLIC) == 0;
                    let is_partial_split = matches!(zone, Zone::Hand | Zone::TempReveal)
                        && self.cards[original.0 as usize].owner != viewer as u8
                        && (bgroup == SPLIT_PARTIAL_PUBLIC
                            || bgroup == SPLIT_PARTIAL_PUBLIC_GROUP
                            || bgroup == SPLIT_PARTIAL_HIDDEN
                            || bgroup == SPLIT_PARTIAL_HIDDEN_GROUP);
                    if is_known_bottom {
                        let c = *bottom_replacements
                            .next()
                            .expect("one replacement per known-bottom position");
                        let c_mask = self.cards[c.0 as usize].reveal_mask;
                        let c_flags = self.cards[c.0 as usize].flags;
                        (c, c_mask, c_flags)
                    } else if is_public_split {
                        let c = *split_replacements
                            .next()
                            .expect("one replacement per public-split position");
                        let c_mask = self.cards[c.0 as usize].reveal_mask;
                        let c_flags = self.cards[c.0 as usize].flags;
                        (c, c_mask, c_flags)
                    } else if is_partial_split {
                        if bgroup == SPLIT_PARTIAL_HIDDEN
                            || bgroup == SPLIT_PARTIAL_HIDDEN_GROUP
                        {
                            let _ = replacements.next();
                        }
                        *partial_replacements
                            .next()
                            .expect("one replacement per partial-split position")
                    } else {
                        let c = *replacements
                            .next()
                            .expect("one replacement per hidden position");
                        let strip_bits = REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE;
                        let keep_not_prize = self.cards[c.0 as usize].reveal_mask
                            & (REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                        (c, (mask & !strip_bits) | keep_not_prize, 0)
                    }
                } else {
                    (original, mask, bgroup)
                };
                let mask = if out_group == 0 {
                    out_mask & !REVEAL_OWNER_GROUP_UNKNOWN
                } else {
                    out_mask
                };
                self.cards[card.0 as usize].flags = 0;
                self.cards[card.0 as usize].reveal_mask &= !REVEAL_OWNER_GROUP_UNKNOWN;
                self.push_pile_back(pile, card, zone, mask);
                self.cards[card.0 as usize].flags =
                    if matches!(zone, Zone::Deck | Zone::Prizes | Zone::Hand | Zone::TempReveal) {
                        out_group
                    } else {
                        0
                    };
                idx += 1;
            }
            start = end;
        }
    }
}
