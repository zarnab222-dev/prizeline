//! Ordered-zone linked-list primitives, deck/prize maintenance, and public pop bookkeeping.

use super::*;

impl MatchState {
    #[inline]
    pub(crate) fn push_discard(&mut self, seat: Seat, card: CardId) {
        self.push_pile_back(discard_pile(seat), card, Zone::Discard, REVEAL_ALL);
    }

    /// Put a just-played Item or Supporter where its effect resolves: discard at once
    /// for legacy specs, otherwise the public resolving pile until
    /// `commit_resolving_trainer` (Advanced Manual B-01, B-03).
    pub(crate) fn play_trainer_to_resolution(&mut self, spec: &MatchSpec, seat: Seat, card: CardId) {
        if spec.defers_trainer_discard() {
            debug_assert_eq!(self.header.frame_len, 0, "Trainer played with a pending effect");
            debug_assert_eq!(self.piles[resolving_pile(seat)].len, 0, "Trainer already resolving");
            self.push_pile_back(resolving_pile(seat), card, Zone::Resolving, REVEAL_ALL);
        } else {
            self.push_discard(seat, card);
        }
    }

    /// Discard a resolved Item or Supporter exactly once; no-op when none is resolving.
    #[inline]
    pub(crate) fn commit_resolving_trainer(&mut self) {
        for seat in [Seat::P0, Seat::P1] {
            if let Some(card) = self.pop_pile_front(resolving_pile(seat)) {
                self.push_discard(seat, card);
            }
        }
    }

    pub(crate) fn look_at_private_deck_top(&mut self, spec: &MatchSpec, seat: Seat, look: u8) -> u8 {
        let mut moved = 0;
        for _ in 0..look {
            let Some(card) = self.pop_pile_front(deck_pile(seat)) else {
                break;
            };
            let public = self.deterministic_deck_pop_public(seat, card);
            self.on_private_deck_pop_with_spec(Some(spec), seat, card);
            self.push_pile_back(reveal_pile(seat), card, Zone::TempReveal, reveal_bit_for(seat) | public);
            moved += 1;
        }
        moved
    }

    pub(crate) fn keep_only_peeked_card(&mut self, seat: Seat) {
        if let Some(card) = self.pop_pile_front(reveal_pile(seat)) {
            let public = self.cards[card.0 as usize].reveal_mask & REVEAL_PUBLIC;
            self.push_pile_back(hand_pile(seat), card, Zone::Hand, reveal_bit_for(seat) | public);
        }
    }

    pub(crate) fn put_peeked_cards_on_bottom(&mut self, seat: Seat) {
        while let Some(card) = self.pop_pile_front(reveal_pile(seat)) {
            self.push_pile_back(deck_pile(seat), card, Zone::Deck, reveal_bit_for(seat));
        }
    }

    // --- Ordered-zone doubly-linked list primitives ---

    /// Monotonic public non-prize exclusion: once Setup finishes (`turn > 0`), any card
    /// that was publicly revealed or already marked `REVEAL_KNOWN_NOT_PRIZE` keeps
    /// `REVEAL_KNOWN_NOT_PRIZE` whenever it enters a concealed non-prize pile (`Deck`,
    /// `Hand`, `TempReveal`), so no subsequent draw, peek, split, or shuffle can lose it.
    #[inline]
    pub(super) fn effective_pile_reveal_mask(turn: u16, old_mask: u8, zone: Zone, reveal_mask: u8) -> u8 {
        match zone {
            Zone::Deck | Zone::Hand | Zone::TempReveal => {
                let mut m = reveal_mask;
                if turn > 0 {
                    if old_mask & (REVEAL_PUBLIC | REVEAL_KNOWN_NOT_PRIZE) != 0 {
                        m |= REVEAL_KNOWN_NOT_PRIZE;
                    }
                    if old_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE != 0 {
                        m |= REVEAL_OWNER_KNOWN_NOT_PRIZE;
                    }
                }
                m
            }
            Zone::Prizes => {
                reveal_mask & !(REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE)
            }
            _ => reveal_mask,
        }
    }

    pub(crate) fn push_pile_back(
        &mut self,
        pile_idx: usize,
        card: CardId,
        zone: Zone,
        reveal_mask: u8,
    ) {
        let prev = self.piles[pile_idx].tail;
        self.insert_pile_card(pile_idx, card, zone, reveal_mask, [prev, NONE_U8]);
    }

    pub(crate) fn push_pile_front(
        &mut self,
        pile_idx: usize,
        card: CardId,
        zone: Zone,
        reveal_mask: u8,
    ) {
        let next = self.piles[pile_idx].head;
        self.insert_pile_card(pile_idx, card, zone, reveal_mask, [NONE_U8, next]);
    }

    #[inline]
    fn insert_pile_card(
        &mut self,
        pile_idx: usize,
        card: CardId,
        zone: Zone,
        reveal_mask: u8,
        [prev, next]: [u8; 2],
    ) {
        let id = card.0;
        let row = &mut self.cards[id as usize];
        row.reveal_mask =
            Self::effective_pile_reveal_mask(self.header.turn, row.reveal_mask, zone, reveal_mask);
        row.zone = zone as u8;
        row.host = NONE_U8;
        row.prev = prev;
        row.next = next;
        if zone != Zone::Deck {
            row.flags = 0;
        }
        let pile = &mut self.piles[pile_idx];
        if prev != NONE_U8 {
            self.cards[prev as usize].next = id;
        } else {
            pile.head = id;
        }
        if next != NONE_U8 {
            self.cards[next as usize].prev = id;
        } else {
            pile.tail = id;
        }
        pile.len = pile.len.checked_add(1).expect("pile len overflow");
    }

    pub(crate) fn pop_pile_back(&mut self, pile_idx: usize) -> Option<CardId> {
        let tail = self.piles[pile_idx].tail;
        if tail == NONE_U8 {
            return None;
        }
        self.remove_from_pile(pile_idx, CardId(tail));
        Some(CardId(tail))
    }

    pub(crate) fn pop_pile_front(&mut self, pile_idx: usize) -> Option<CardId> {
        let head = self.piles[pile_idx].head;
        if head == NONE_U8 {
            return None;
        }
        self.remove_from_pile(pile_idx, CardId(head));
        Some(CardId(head))
    }

    pub(crate) fn remove_from_pile(&mut self, pile_idx: usize, card: CardId) {
        if self.cards[card.0 as usize].zone == Zone::Discard as u8 {
            self.cards[card.0 as usize].flags = 0;
        }
        let id = card.0;
        let prev = self.cards[id as usize].prev;
        let next = self.cards[id as usize].next;
        if prev != NONE_U8 {
            self.cards[prev as usize].next = next;
        } else {
            debug_assert_eq!(self.piles[pile_idx].head, id);
            self.piles[pile_idx].head = next;
        }
        if next != NONE_U8 {
            self.cards[next as usize].prev = prev;
        } else {
            debug_assert_eq!(self.piles[pile_idx].tail, id);
            self.piles[pile_idx].tail = prev;
        }
        self.cards[id as usize].prev = NONE_U8;
        self.cards[id as usize].next = NONE_U8;
        self.piles[pile_idx].len = self.piles[pile_idx]
            .len
            .checked_sub(1)
            .expect("pile len underflow");
    }

    #[inline]
    pub(crate) fn pile_cards(&self, pile: usize) -> impl Iterator<Item = CardId> + '_ {
        self.linked_cards(self.piles[pile].head)
    }

    #[inline]
    pub(crate) fn linked_cards(&self, mut next: u8) -> impl Iterator<Item = CardId> + '_ {
        std::iter::from_fn(move || {
            if next == NONE_U8 {
                return None;
            }
            let card = CardId(next);
            next = self.cards[next as usize].next;
            Some(card)
        })
    }

    /// Collect all `CardId`s in a pile in exact head-to-tail order into a fixed stack buffer.
    pub(crate) fn collect_pile(&self, pile_idx: usize, out: &mut [CardId; MAX_CARDS]) -> usize {
        let mut n = 0;
        for card in self.pile_cards(pile_idx) {
            out[n] = card;
            n += 1;
        }
        debug_assert_eq!(n, self.piles[pile_idx].len as usize);
        n
    }

    /// Allocate a fresh nonzero bottom-group ID (`1..=63`) unused in `deck_pile(seat)`.
    /// Because a deck holds at most 60 cards, at most 30 multi-card groups can coexist.
    pub(crate) fn next_deck_bottom_group_id(&self, seat: Seat) -> u8 {
        let mut used = [false; 64];
        for pile in [deck_pile(seat), prize_pile(seat)] {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                used[(self.cards[cur as usize].flags & BOTTOM_GROUP_ID_MASK) as usize] = true;
                cur = self.cards[cur as usize].next;
            }
        }
        (1u8..=BOTTOM_GROUP_ID_MASK)
            .find(|&id| !used[id as usize])
            .expect("deck has at most 60 cards")
    }

    /// Shuffle only the old prizes and replace them with the same number of top cards.
    ///
    /// Cross-pile group knowledge is dissolved symmetrically from public run boundaries
    /// and pile lengths alone, maintaining the single-pile contiguous group invariant:
    /// every nonzero group ID lives wholly inside one pile (`Deck` or `Prizes`).
    pub(crate) fn replace_prizes_from_deck(&mut self, seat: Seat) {
        let deck = deck_pile(seat);
        let prizes = prize_pile(seat);
        let mut old_deck = [CardId(0); MAX_CARDS];
        let mut old_prizes = [CardId(0); MAX_CARDS];
        let deck_len = self.collect_pile(deck, &mut old_deck);
        let count = self.collect_pile(prizes, &mut old_prizes);
        if count == 0 {
            return;
        }
        let old_deck = &old_deck[..deck_len];
        let old_prizes = &old_prizes[..count];
        let cut = deck_len.min(count);

        // If the prize cut splits a contiguous deck group, dissolve that group symmetrically
        // across all of its members using only the public run boundary.
        if cut > 0 && cut < deck_len {
            let gid = self.cards[old_deck[cut - 1].0 as usize].flags & BOTTOM_GROUP_ID_MASK;
            if gid != 0
                && (self.cards[old_deck[cut].0 as usize].flags & BOTTOM_GROUP_ID_MASK) == gid
            {
                for &card in old_deck {
                    let row = &mut self.cards[card.0 as usize];
                    if (row.flags & BOTTOM_GROUP_ID_MASK) == gid {
                        row.flags = 0;
                        row.reveal_mask = 0;
                    }
                }
            }
        }

        let known = REVEAL_PUBLIC | reveal_bit_for(seat);
        let opp_known = REVEAL_PUBLIC | reveal_bit_for(seat.opponent());
        let known_multiset = self.deck_multiset_known(seat);
        let old_prizes_known = known_multiset
            || deck_len == 0
            || old_prizes.iter().all(|c| {
                let row = self.cards[c.0 as usize];
                row.reveal_mask & known != 0 || group_member_known(true, row.reveal_mask, row.flags)
            });
        let known_new_prizes = (deck_len == count && known_multiset)
            || (deck_len >= count
                && old_deck[..count].iter().all(|card| {
                    let row = self.cards[card.0 as usize];
                    row.reveal_mask & known != 0
                        || group_member_known(true, row.reveal_mask, row.flags)
                }));

        // Clear historical not-prize marks everywhere except wholly-retained deck groups
        // strictly below the cut (whose positions are publicly known not to enter Prizes).
        let mut retained_gbot = [false; MAX_CARDS];
        if deck_len >= count {
            for c in &old_deck[count..] {
                if (self.cards[c.0 as usize].flags & BOTTOM_GROUP_ID_MASK) != 0 {
                    retained_gbot[c.0 as usize] = true;
                }
            }
        }
        for (i, row) in self.cards[..self.header.card_count as usize]
            .iter_mut()
            .enumerate()
        {
            if row.owner == seat as u8
                && (row.zone == Zone::Hand as u8 || row.zone == Zone::Deck as u8)
                && !retained_gbot[i]
            {
                row.reveal_mask &= !(REVEAL_KNOWN_NOT_PRIZE | REVEAL_OWNER_KNOWN_NOT_PRIZE);
            }
        }

        // Returning old prizes form a single-pile group ONLY when they land wholly in Deck
        // (`deck_len >= count`) or return wholly to Prizes (`deck_len == 0`). When
        // `0 < deck_len < count`, the returned prizes would straddle Prizes and Deck, so
        // dissolve their group knowledge symmetrically.
        let all_retained = deck_len >= count;
        let returned_prizes_split = deck_len > 0 && deck_len < count;
        let mut visibility = [0u8; MAX_CARDS];
        let mut opponent_count = 0usize;
        if !returned_prizes_split {
            for &c in old_prizes {
                let row = self.cards[c.0 as usize];
                let mut exact = row.reveal_mask & (REVEAL_PUBLIC | REVEAL_P0 | REVEAL_P1);
                if old_prizes_known || group_member_known(true, row.reveal_mask, row.flags) {
                    exact |= reveal_bit_for(seat);
                }
                if group_member_known(false, row.reveal_mask, row.flags) {
                    exact |= reveal_bit_for(seat.opponent());
                }
                opponent_count += usize::from(exact & opp_known != 0);
                visibility[c.0 as usize] = exact;
            }
        }
        let group = if !returned_prizes_split
            && count > 1
            && old_prizes.iter().any(|c| visibility[c.0 as usize] != 0)
        {
            self.next_deck_bottom_group_id(seat)
        } else {
            0
        };
        self.shuffle_pile(prizes, Zone::Prizes, RngDomain::DeckShuffle);
        while let Some(card) = self.pop_pile_front(prizes) {
            if returned_prizes_split {
                self.push_pile_back(deck, card, Zone::Deck, 0);
                self.cards[card.0 as usize].flags = 0;
                continue;
            }
            let knowledge = visibility[card.0 as usize];
            let mut mask = if count == 1 {
                knowledge
            } else if all_retained {
                if knowledge & known != 0 && knowledge & opp_known != 0 {
                    REVEAL_KNOWN_NOT_PRIZE
                } else if knowledge & known != 0 {
                    REVEAL_OWNER_KNOWN_NOT_PRIZE
                } else {
                    0
                }
            } else {
                0
            };
            if group != 0 && knowledge & known == 0 {
                mask |= REVEAL_OWNER_GROUP_UNKNOWN;
            }
            self.push_pile_back(deck, card, Zone::Deck, mask);
            self.cards[card.0 as usize].flags = if group == 0 {
                0
            } else if opponent_count == count {
                group | BOTTOM_GROUP_PUBLIC
            } else if knowledge & opp_known != 0 {
                group | BOTTOM_GROUP_MEMBER_PUBLIC
            } else {
                group
            };
        }
        let formerly_known_deck_group = if known_multiset
            && deck_len <= count
            && !old_deck.is_empty()
            && old_deck.iter().all(|c| {
                let row = self.cards[c.0 as usize];
                row.reveal_mask & known == 0 && row.flags == 0
            }) {
            self.next_deck_bottom_group_id(seat)
        } else {
            0
        };
        for i in 0..count {
            let card = self.pop_pile_front(deck).expect("old prizes were appended");
            let row = self.cards[card.0 as usize];
            self.push_pile_back(prizes, card, Zone::Prizes, row.reveal_mask);
            self.cards[card.0 as usize].flags = if i < deck_len && row.flags == 0 {
                formerly_known_deck_group
            } else {
                row.flags
            };
        }
        self.scratch[DECK_MULTISET_KNOWN] &= !(1 << seat as u8);
        if known_new_prizes || deck_len == 0 {
            self.mark_deck_multiset_known(seat);
        }
    }

    /// Shuffle a pile in-place using the deterministic counter-based RNG.
    pub(crate) fn shuffle_pile(&mut self, pile_idx: usize, zone: Zone, domain: RngDomain) {
        let len = self.piles[pile_idx].len as usize;
        if len <= 1 {
            if let Some(cid) = self.pop_pile_front(pile_idx) {
                let keep_mask = if zone == Zone::Deck {
                    let row = &mut self.cards[cid.0 as usize];
                    let old_flags = row.flags;
                    let old_mask = row.reveal_mask;
                    let owner = Seat::from_u8(row.owner);
                    row.flags = 0;
                    // Shuffling a 1-card deck has a unique ordering; preserve exact visibility
                    // and promote surviving bottom-group knowledge to exact visibility.
                    let mut m = old_mask
                        & (REVEAL_PUBLIC
                            | REVEAL_P0
                            | REVEAL_P1
                            | REVEAL_KNOWN_NOT_PRIZE
                            | REVEAL_OWNER_KNOWN_NOT_PRIZE);
                    if group_member_known(true, old_mask, old_flags) {
                        m |= reveal_bit_for(owner);
                    }
                    if (old_flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 {
                        m |= if m & reveal_bit_for(owner) != 0 {
                            REVEAL_PUBLIC
                        } else {
                            reveal_bit_for(owner.opponent())
                        };
                    }
                    m
                } else {
                    0
                };
                self.push_pile_back(pile_idx, cid, zone, keep_mask);
                if zone == Zone::Deck {
                    self.cards[cid.0 as usize].flags = 0;
                }
            }
            return;
        }
        let mut buf = [CardId(0); MAX_CARDS];
        let mut n = 0usize;
        while let Some(cid) = self.pop_pile_front(pile_idx) {
            if zone == Zone::Deck {
                let row = &mut self.cards[cid.0 as usize];
                row.flags = 0;
                row.reveal_mask &= !REVEAL_OWNER_GROUP_UNKNOWN;
            }
            buf[n] = cid;
            n += 1;
        }
        deterministic_shuffle(
            &mut buf[..n],
            self.header.run_seed,
            self.header.episode_id,
            domain,
            &mut self.header.rng_counter,
        );
        for &cid in &buf[..n] {
            self.push_pile_back(pile_idx, cid, zone, 0);
        }
    }

    /// When `deck_owner` privately removes a card from their deck, opponent no longer
    /// knows the top positions of previously publicly stacked deck cards, but still
    /// knows those cards are not in `deck_owner`'s face-down Prizes.
    pub(crate) fn conceal_opp_deck_positions_preserving_non_prize(&mut self, deck_owner: Seat) {
        let opp_bit = reveal_bit_for(deck_owner.opponent());
        let mut cur = self.piles[deck_pile(deck_owner)].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            if row.reveal_mask & (REVEAL_PUBLIC | opp_bit) != 0 {
                let was_public = (row.reveal_mask & REVEAL_PUBLIC) != 0;
                row.reveal_mask &= !(REVEAL_PUBLIC | opp_bit);
                if was_public && self.header.turn > 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            if (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 {
                row.flags &= !(BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC);
                if self.header.turn > 0 && row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN == 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            cur = row.next;
        }
    }

    /// Consume one matching `REVEAL_KNOWN_NOT_PRIZE` mark from any concealed duplicate of
    /// `target_def` across `seat`'s hidden piles (`hand_pile` and `deck_pile`) when an
    /// unstarred concealed copy becomes public.
    pub(super) fn consume_starred_duplicate_across_hidden(&mut self, spec: &MatchSpec, seat: Seat, target_def: CardDefId) {
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        for pile in [hand_pile(seat), deck_pile(seat)] {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let row = &mut self.cards[cur as usize];
                if (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                    && (row.reveal_mask & pub_bits) == 0
                    && (row.reveal_mask & REVEAL_KNOWN_NOT_PRIZE) != 0
                    && spec.def_id_of(CardId(cur)) == target_def
                {
                    row.reveal_mask &= !REVEAL_KNOWN_NOT_PRIZE;
                    return;
                }
                cur = row.next;
            }
        }
    }

    /// Consume one matching `BOTTOM_GROUP_MEMBER_PUBLIC` or `REVEAL_KNOWN_NOT_PRIZE` mark
    /// when a non-marked duplicate leaves `deck_pile(seat)` into a public zone, so physical
    /// copy order never leaks into prize support.
    pub(crate) fn on_public_deck_pop(&mut self, spec: &MatchSpec, seat: Seat, cid: CardId) {
        self.on_public_deck_pop_inner(spec, seat, cid);
    }

    pub(crate) fn on_public_deck_pop_positional(
        &mut self,
        spec: &MatchSpec,
        seat: Seat,
        cid: CardId,
    ) {
        self.on_public_deck_pop_inner(spec, seat, cid);
    }

    pub(super) fn on_public_deck_pop_inner(&mut self, spec: &MatchSpec, seat: Seat, cid: CardId) {
        let flags = self.cards[cid.0 as usize].flags;
        let popped_mask = self.cards[cid.0 as usize].reveal_mask;
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        let popped_np = popped_mask & REVEAL_KNOWN_NOT_PRIZE;
        let target_def = spec.def_id_of(cid);
        let public_flags = BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC;
        let mut consumed_member = false;
        if gid != 0 {
            if (popped_mask & REVEAL_OWNER_GROUP_UNKNOWN) != 0 {
                let mut cur = self.piles[deck_pile(seat)].head;
                while cur != NONE_U8 {
                    let row = &mut self.cards[cur as usize];
                    if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                        && (row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN) == 0
                        && spec.def_id_of(CardId(cur)) == target_def
                    {
                        row.reveal_mask |= REVEAL_OWNER_GROUP_UNKNOWN;
                        break;
                    }
                    cur = row.next;
                }
            }
            if (flags & public_flags) == 0 {
                let mut cur = self.piles[deck_pile(seat)].head;
                while cur != NONE_U8 {
                    let row = &mut self.cards[cur as usize];
                    if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                        && (row.flags & BOTTOM_GROUP_MEMBER_PUBLIC) != 0
                        && spec.def_id_of(CardId(cur)) == target_def
                    {
                        row.flags &= !BOTTOM_GROUP_MEMBER_PUBLIC;
                        row.reveal_mask = (row.reveal_mask & !REVEAL_KNOWN_NOT_PRIZE) | popped_np;
                        consumed_member = true;
                        break;
                    }
                    cur = row.next;
                }
            }
            if consumed_member {
                return;
            }
        }
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        if (flags & public_flags) == 0 && (popped_mask & pub_bits) == 0 && popped_np == 0 {
            self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
        }
    }

    /// Consume one matching opponent-visible or `REVEAL_KNOWN_NOT_PRIZE` mark from another
    /// copy of the same `def_id` when an unrevealed duplicate leaves hand into a public zone,
    /// so physical hand order never leaks into `opp_revealed_hand` or prize support.
    pub(crate) fn on_public_hand_pop(&mut self, spec: &MatchSpec, seat: Seat, cid: CardId) {
        let popped_mask = self.cards[cid.0 as usize].reveal_mask;
        let opp_bit = reveal_bit_for(seat.opponent());
        let pub_bits = REVEAL_PUBLIC | opp_bit;
        let popped_np = popped_mask & REVEAL_KNOWN_NOT_PRIZE;
        let target_def = spec.def_id_of(cid);
        if (popped_mask & pub_bits) == 0 {
            let mut cur = self.piles[hand_pile(seat)].head;
            while cur != NONE_U8 {
                let row = &mut self.cards[cur as usize];
                if (row.reveal_mask & pub_bits) != 0
                    && spec.def_id_of(CardId(cur)) == target_def
                {
                    row.reveal_mask &= !pub_bits;
                    row.reveal_mask = (row.reveal_mask & !REVEAL_KNOWN_NOT_PRIZE) | popped_np;
                    return;
                }
                cur = row.next;
            }
            if popped_np == 0 {
                self.consume_starred_duplicate_across_hidden(spec, seat, target_def);
            }
        }
    }

    /// Reveal a copy without removing it. Unlike a departure, this cannot
    /// conceal another visible copy, including one in the same joint reveal.
    pub(crate) fn reveal_in_hand(&mut self, spec: &MatchSpec, seat: Seat, card: CardId) {
        let mask = self.cards[card.0 as usize].reveal_mask;
        if spec.simulation_version() == crate::SimulationVersion::V2
            && mask & (REVEAL_PUBLIC | REVEAL_KNOWN_NOT_PRIZE) == 0
        {
            self.consume_starred_duplicate_across_hidden(spec, seat, spec.def_id_of(card));
        }
        self.cards[card.0 as usize].reveal_mask |= REVEAL_PUBLIC;
    }

    /// Return `REVEAL_PUBLIC` iff `cid` (just popped from `deck_pile(seat)`) was
    /// deterministically known to the opponent at its exact deck position.
    pub(crate) fn deterministic_deck_pop_public(&self, seat: Seat, cid: CardId) -> u8 {
        let row = self.cards[cid.0 as usize];
        let gid = row.flags & BOTTOM_GROUP_ID_MASK;
        if gid == 0 {
            return row.reveal_mask & REVEAL_PUBLIC;
        }
        if (row.flags & BOTTOM_GROUP_PUBLIC) != 0 {
            let mut cur = self.piles[deck_pile(seat)].head;
            while cur != NONE_U8 {
                if (self.cards[cur as usize].flags & BOTTOM_GROUP_ID_MASK) == gid {
                    return 0;
                }
                cur = self.cards[cur as usize].next;
            }
            return REVEAL_PUBLIC;
        }
        0
    }

    /// Strip opponent-visible bottom-group tags for any group touched by a private deck pop,
    /// preserving `REVEAL_KNOWN_NOT_PRIZE` so private draws never reveal which member left deck.
    pub(crate) fn on_private_deck_pop_with_spec(
        &mut self,
        spec: Option<&MatchSpec>,
        seat: Seat,
        cid: CardId,
    ) {
        self.on_private_group_pop_with_spec(spec, deck_pile(seat), cid);
    }

    #[cfg(test)]
    pub(crate) fn on_private_group_pop(&mut self, pile: usize, cid: CardId) {
        self.on_private_group_pop_with_spec(None, pile, cid);
    }

    pub(crate) fn on_private_group_pop_with_spec(
        &mut self,
        _spec: Option<&MatchSpec>,
        pile: usize,
        cid: CardId,
    ) {
        let flags = self.cards[cid.0 as usize].flags;
        let owner_member = group_member_known(true, self.cards[cid.0 as usize].reveal_mask, flags);
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        if gid == 0 {
            return;
        }
        self.cards[cid.0 as usize].reveal_mask &= !REVEAL_OWNER_GROUP_UNKNOWN;
        if pile != prize_pile(Seat::P0) && pile != prize_pile(Seat::P1)
            && owner_member && (flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0 && self.header.turn > 0
        {
            self.cards[cid.0 as usize].reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
        }
        let mut cur = self.piles[pile].head;
        while cur != NONE_U8 {
            let row = &mut self.cards[cur as usize];
            if (row.flags & BOTTOM_GROUP_ID_MASK) == gid
                && (row.flags & (BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC)) != 0
            {
                row.flags &= !(BOTTOM_GROUP_PUBLIC | BOTTOM_GROUP_MEMBER_PUBLIC);
                if self.header.turn > 0 && row.zone != Zone::Prizes as u8
                    && row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN == 0 {
                    row.reveal_mask |= REVEAL_KNOWN_NOT_PRIZE;
                }
            }
            cur = row.next;
        }
    }

    /// Push a public event into the bounded public event ring (`events[32]`).
    pub(crate) fn record_public_event(&mut self, kind: u8, seat: Seat, def_id: CardDefId) {
        let ev = Event8 {
            amount: def_id.0,
            flags: 0,
            kind,
            seat: seat as u8,
            slot: 0,
            card: 0,
        };
        if (self.header.event_len as usize) < MAX_EVENTS {
            let idx = self.header.event_len as usize;
            self.events[idx] = ev;
            self.header.event_len += 1;
        } else {
            // Shift oldest out (bounded 32-event recent public event window).
            for i in 1..MAX_EVENTS {
                self.events[i - 1] = self.events[i];
            }
            self.events[MAX_EVENTS - 1] = ev;
        }
    }

    pub(crate) fn find_first_in_pile_by_def(
        &self,
        spec: &MatchSpec,
        pile_idx: usize,
        def_id: CardDefId,
    ) -> Option<CardId> {
        // Prefer publicly revealed copies first so playing/discarding a CardDefId from hand
        // never leaks whether a concealed duplicate sits earlier in the hand's linked list.
        let mut fallback = None;
        for cid in self.pile_cards(pile_idx) {
            if spec.def_id_of(cid) == def_id {
                if self.cards[cid.0 as usize].reveal_mask & REVEAL_PUBLIC != 0 {
                    return Some(cid);
                }
                if fallback.is_none() {
                    fallback = Some(cid);
                }
            }
        }
        fallback
    }
}
