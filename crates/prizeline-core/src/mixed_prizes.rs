//! Conditional sampling for the known members of a partially revealed shuffled group
//! whose positions straddle deck and prizes. All counts describe a single seat's piles.
use super::*;
use crate::spec::{CardFilter, Element};

#[derive(Default)]
struct Population {
    group_deck: u64,
    group_prizes: u64,
    members: u64,
    unstarred_members: u64,
    free_prizes: u64,
    starred: u64,
    unstarred: u64,
    held_eligible_starred: u64,
    held_eligible_unstarred: u64,
    has_hidden_hold: bool,
}

impl Population {
    fn free_nonprize(&self, k: u64) -> u64 {
        self.starred + self.unstarred - (self.free_prizes - k)
    }

    // An unstarred card can occupy any free position. A starred one must go outside
    // prizes. If a hidden selection is held, that non-prize position must additionally
    // receive an eligible card. Constants independent of k cancel.
    fn held_weight(&self, free_nonprize: u64) -> u64 {
        self.held_eligible_starred * self.unstarred
            + self.held_eligible_unstarred * (free_nonprize - self.starred)
    }

    /// Ratio of valid completion counts w(k+1)/w(k), for k public members in prizes.
    /// This uses adjacent binomial ratios, so even 120-card worlds fit in u64.
    fn adjacent_ratio(&self, k: u64) -> (u64, u64) {
        let n = self.free_nonprize(k);
        let mut a = (self.group_prizes - k) * (self.unstarred_members - k);
        let mut b = (k + 1) * (self.group_deck + k + 1 - self.members);
        if self.has_hidden_hold && self.starred > 0 && self.unstarred > 0 {
            a *= n * self.held_weight(n + 1);
            b *= (n + 1 - self.starred) * self.held_weight(n);
        } else {
            a *= n + 1;
            b *= n + 1 - self.starred;
        }
        (a, b)
    }

    fn sample_prize_count(&self, seed: u64, ctr: &mut u64) -> u64 {
        let mut lo = self
            .members
            .saturating_sub(self.group_deck)
            .max(self.free_prizes.saturating_sub(self.unstarred));
        let hi = self.group_prizes.min(self.unstarred_members);
        if self.has_hidden_hold
            && self.unstarred > 0
            && self.held_weight(self.free_nonprize(lo)) == 0
        {
            lo += 1;
        }
        assert!(lo <= hi, "existing partial-group assignment is feasible");
        if lo == hi {
            return lo;
        }
        // The adjacent ratios decrease in k. Rejection from a uniform proposal using
        // the mode as an envelope takes at most hi-lo+1 proposals in expectation.
        let mut mode = lo;
        while mode < hi {
            let (a, b) = self.adjacent_ratio(mode);
            if a <= b {
                break;
            }
            mode += 1;
        }
        loop {
            let proposal =
                lo + keyed_bounded(seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, hi - lo + 1);
            let accept = (mode.min(proposal)..mode.max(proposal)).all(|k| {
                let (a, b) = self.adjacent_ratio(k);
                let (accepted, total) = if proposal < mode { (b, a) } else { (a, b) };
                debug_assert!(accepted <= total && total > 0);
                keyed_bounded(seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr, total) < accepted
            });
            if accept {
                return proposal;
            }
        }
    }
}

/// Full owner-known multiset metadata, with exceptions for blind prize groups.
/// Group identifiers repeat across seats: scan only the piles of this seat.
#[derive(Clone, Copy)]
pub(super) struct GroupKnowledge {
    pub(super) owns: bool,
    ignore_mixed: bool,
    owner_partial: u64,
}

impl GroupKnowledge {
    pub(super) fn for_piles(state: &MatchState, piles: &[(usize, Zone)], viewer: Seat) -> Self {
        let owns = piles
            .iter()
            .any(|&(p, _)| p == deck_pile(viewer) || p == prize_pile(viewer));
        let ignore_mixed = owns && state.deck_multiset_known(viewer);
        let mut owner_partial = 0;
        if owns {
            for p in [
                deck_pile(viewer),
                prize_pile(viewer),
                hand_pile(viewer),
                reveal_pile(viewer),
                shuffle_buf_pile(viewer),
            ] {
                let mut cur = state.piles[p].head;
                while cur != NONE_U8 {
                    let row = state.cards[cur as usize];
                    if row.reveal_mask & REVEAL_OWNER_GROUP_UNKNOWN != 0 {
                        owner_partial |= 1u64 << (row.flags & BOTTOM_GROUP_ID_MASK);
                    }
                    cur = row.next;
                }
            }
        }
        Self {
            owns,
            ignore_mixed,
            owner_partial,
        }
    }
    pub(super) fn full(self, flags: u8) -> bool {
        let gid = flags & BOTTOM_GROUP_ID_MASK;
        gid != 0
            && if self.owns {
                self.owner_partial & (1u64 << gid) == 0
            } else {
                flags & BOTTOM_GROUP_PUBLIC != 0
            }
    }
    pub(super) fn full_with_mask(self, _mask: u8, flags: u8) -> bool {
        self.full(flags)
    }
    pub(super) fn member(self, mask: u8, flags: u8) -> bool {
        if self.ignore_mixed && (mask & REVEAL_MIXED_GROUP) != 0 && !self.full(flags) {
            return false;
        }
        group_member_known(self.owns, mask, flags)
    }
}

impl MatchState {
    pub(super) fn arrange_partial_mixed_group(
        &self,
        spec: &MatchSpec,
        piles: &[(usize, Zone)],
        viewer: Seat,
        seed: u64,
        ctr: &mut u64,
        held: Option<(CardId, CardFilter, Option<Element>)>,
    ) -> Option<[CardId; MAX_CARDS]> {
        let knowledge = GroupKnowledge::for_piles(self, piles, viewer);
        let owner = if knowledge.owns {
            viewer
        } else {
            viewer.opponent()
        };
        if !piles.iter().any(|&(p, _)| p == prize_pile(owner))
            || !piles.iter().any(|&(p, _)| p == deck_pile(owner))
        {
            return None;
        }
        let mut cur = self.piles[prize_pile(owner)].head;
        while cur != NONE_U8 && self.cards[cur as usize].reveal_mask & REVEAL_MIXED_GROUP == 0 {
            cur = self.cards[cur as usize].next;
        }
        if cur == NONE_U8 || knowledge.full(self.cards[cur as usize].flags) {
            return None;
        }
        let group = self.cards[cur as usize].flags & BOTTOM_GROUP_ID_MASK;
        let visible = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut pop = Population::default();
        let mut named = Vec::new();
        let mut starred_named = Vec::new();
        let mut unnamed = Vec::new();
        let mut deck_sites = Vec::new();
        let mut prize_sites = Vec::new();
        // At most one group crosses these piles: the redeal has a single cut boundary.
        for &(pile, zone) in piles {
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let row = self.cards[cur as usize];
                let card = CardId(cur);
                cur = row.next;
                if row.reveal_mask & visible != 0 {
                    continue;
                }
                let grouped = (matches!(zone, Zone::Deck | Zone::Prizes)
                    || (matches!(zone, Zone::Hand | Zone::TempReveal)
                        && (row.reveal_mask & REVEAL_MIXED_GROUP) != 0))
                    && row.flags & BOTTOM_GROUP_ID_MASK != 0;
                if grouped && knowledge.full(row.flags) {
                    continue;
                }
                let mixed = grouped
                    && row.reveal_mask & REVEAL_MIXED_GROUP != 0
                    && !(knowledge.owns && row.reveal_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE != 0)
                    && (self.mixed_deck_shuffled(owner) || row.flags & BOTTOM_GROUP_ID_MASK == group);
                let marked = grouped && knowledge.member(row.reveal_mask, row.flags);
                if marked && !mixed {
                    continue;
                }
                let star = row.reveal_mask & REVEAL_KNOWN_NOT_PRIZE != 0
                    || (knowledge.owns && row.reveal_mask & REVEAL_OWNER_KNOWN_NOT_PRIZE != 0);
                if zone == Zone::Prizes {
                    pop.free_prizes += 1;
                }
                if mixed {
                    if zone == Zone::Prizes {
                        prize_sites.push(card);
                    } else {
                        deck_sites.push(card);
                    }
                    if marked {
                        if star {
                            starred_named.push(card);
                        } else {
                            named.push(card);
                        }
                        continue;
                    }
                    unnamed.push(card);
                }
                let eligible = held.is_some_and(|(_, f, elem)| {
                    let def = spec.def_of(card);
                    def.matches_in(spec, f, None)
                        && elem.is_none_or(|e| def.element == e)
                        && self.held_energy_has_destination(spec, def)
                });
                if star {
                    pop.starred += 1;
                    pop.held_eligible_starred += u64::from(eligible);
                } else {
                    pop.unstarred += 1;
                    pop.held_eligible_unstarred += u64::from(eligible);
                }
                pop.has_hidden_hold |= held.is_some_and(|(c, ..)| c == card);
            }
        }
        if named.is_empty() && starred_named.is_empty() {
            return None;
        }
        pop.members = (named.len() + starred_named.len()) as u64;
        pop.unstarred_members = named.len() as u64;
        pop.group_deck = deck_sites.len() as u64;
        pop.group_prizes = prize_sites.len() as u64;
        let k = pop.sample_prize_count(seed, ctr) as usize;
        for cards in [&mut named, &mut starred_named, &mut unnamed] {
            cards.sort_unstable_by_key(|&c| (spec.def_id_of(c), c.0));
        }
        // Choose which unstarred named members go to prizes, then randomize both
        // sets of reserved positions. The ordinary hidden sampler fills all others.
        deterministic_shuffle(&mut named, seed, 0xDEAD_BEEF, RngDomain::DeckShuffle, ctr);
        let mut deck_members = named.split_off(k);
        deck_members.extend(starred_named);
        deterministic_shuffle(
            &mut deck_members,
            seed,
            0xDEAD_BEEF,
            RngDomain::DeckShuffle,
            ctr,
        );
        deterministic_shuffle(
            &mut deck_sites,
            seed,
            0xDEAD_BEEF,
            RngDomain::DeckShuffle,
            ctr,
        );
        deterministic_shuffle(
            &mut prize_sites,
            seed,
            0xDEAD_BEEF,
            RngDomain::DeckShuffle,
            ctr,
        );
        let mut unnamed = unnamed.into_iter();
        // Virtual assignment only. Non-prize exclusions constrain the actual rebuild;
        // no physical card changes zone before the global sampler fills the free sites.
        let mut mapping = core::array::from_fn(|i| CardId(i as u8));
        for (sites, members) in [(deck_sites, deck_members), (prize_sites, named)] {
            let mut members = members.into_iter();
            for site in sites {
                mapping[site.0 as usize] = members
                    .next()
                    .or_else(|| unnamed.next())
                    .expect("group position");
            }
        }
        Some(mapping)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prize_count_ratios_match_exhaustive_physical_assignments() {
        // Eight distinct cards, three named group members (0,1,2), three prize
        // positions (0,1,2), and five sites in the shuffled group (0,1,3,4,5).
        fn enumerate(
            order: &mut [usize; 8],
            i: usize,
            named_star: bool,
            held: bool,
            ways: &mut [u64; 3],
        ) {
            if i != order.len() {
                for j in i..order.len() {
                    order.swap(i, j);
                    enumerate(order, i + 1, named_star, held, ways);
                    order.swap(i, j);
                }
                return;
            }
            if [2, 6, 7].iter().any(|&i| order[i] < 3) {
                return;
            }
            if order[..3]
                .iter()
                .any(|&c| c == 3 || c == 4 || (named_star && c == 2))
            {
                return;
            }
            if held && ![3, 5, 6].contains(&order[7]) {
                return;
            }
            let k = order[..3].iter().filter(|&&c| c < 3).count();
            ways[k] += 1;
        }
        for named_star in [false, true] {
            for held in [false, true] {
                let mut ways = [0; 3];
                enumerate(
                    &mut [0, 1, 2, 3, 4, 5, 6, 7],
                    0,
                    named_star,
                    held,
                    &mut ways,
                );
                let population = Population {
                    group_deck: 3,
                    group_prizes: 2,
                    members: 3,
                    unstarred_members: if named_star { 2 } else { 3 },
                    free_prizes: 3,
                    starred: 2,
                    unstarred: 3,
                    held_eligible_starred: 1,
                    held_eligible_unstarred: 2,
                    has_hidden_hold: held,
                };
                for k in 0..2 {
                    let (num, den) = population.adjacent_ratio(k as u64);
                    assert!(ways[k] > 0 && ways[k + 1] > 0);
                    assert_eq!(ways[k] * num, ways[k + 1] * den);
                }
            }
        }
    }
}
