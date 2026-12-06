//! Strict `PlayerView` information boundary and canonical small-buffer `ActionList`.
//!
//! Hidden cards never expose physical `CardId`s or decklist ordering; opponent
//! legal actions and face-down setup placements are never exposed.

use crate::spec::{CardDefId, MatchSpec};
use crate::state::{
    FnvHasher, MatchState, NONE_U8, PUB_EVENT_MULLIGAN_REVEAL, PUB_EVENT_SEARCH_REVEAL, Phase,
    PromptKind, REVEAL_PUBLIC, Zone, deck_pile, discard_pile, hand_pile, lost_pile, prize_pile,
    reveal_bit_for, reveal_pile, seat_slot_range,
};
use crate::{CardId, IncarnationId, MAX_BOARD_SLOTS, MatchOutcome, Seat};

pub const MAX_INLINE_ACTIONS: usize = 256;

/// Canonical player action referencing only viewer-observable identities
/// (`CardDefId` for hand/search/energy choices, public `slot` `0..18` for board targets,
/// `index` for observable prize slots, `count` for optional draw counts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Action {
    /// Setup: choose a Basic creature from hand as starting Active (placed face down).
    SetupPlaceActive {
        def_id: CardDefId,
    },
    /// Setup: place an additional Basic creature from hand onto Bench (placed face down).
    SetupPlaceBench {
        def_id: CardDefId,
    },
    /// Setup / multi-pick: finish optional selection (or fail-to-find in filtered deck search).
    Done,
    /// Main: play a Basic creature from hand onto the first open Bench slot.
    PlayBasicToBench {
        def_id: CardDefId,
    },
    /// Main: evolve occupied board `slot` using evolution `def_id` from hand.
    Evolve {
        def_id: CardDefId,
        slot: u8,
    },
    /// Main: attach Energy `def_id` from hand to occupied board `slot`.
    AttachEnergy {
        def_id: CardDefId,
        slot: u8,
    },
    /// Main: attach Tool `def_id` from hand to occupied board `slot`.
    AttachTool {
        def_id: CardDefId,
        slot: u8,
    },
    /// Main: play Item, Supporter, or Stadium `def_id` from hand.
    PlayTrainer {
        def_id: CardDefId,
    },
    /// Main: activate Ability on occupied board `slot`.
    UseAbility {
        slot: u8,
    },
    /// Main: retreat own Active by promoting occupied own Bench `bench_slot`.
    Retreat {
        bench_slot: u8,
    },
    /// Main: declare attack `attack_idx` (`0` or `1`) of own Active creature.
    Attack {
        attack_idx: u8,
    },
    /// Main: pass turn without attacking.
    EndTurn,
    /// Prompt: choose a board slot (promote after KO, switch target, snipe/counter target, energy discard host).
    ChooseSlot {
        slot: u8,
    },
    /// Prompt: choose a `CardDefId` (deck search, top-deck peek, retreat energy payment, opponent energy discard).
    ChooseCardDef {
        def_id: CardDefId,
    },
    /// Prompt: choose an optional count (e.g., bonus mulligan draws `0..=max`).
    ChooseCount {
        count: u8,
    },
    /// Prompt: choose an observable prize pile position (`0..prizes_len`).
    ChoosePrizeIndex {
        index: u8,
    },
    GuessHp {
        hp: u16,
    },
    Mulligan,
    ResolveTrigger {
        slot: u8,
        def_id: CardDefId,
        subject_slot: u8,
    },
    ResolveEndEffect {
        slot: u8,
        def_id: CardDefId,
        discard: bool,
    },
}

/// Inline-buffered legal-action list: zero heap allocations up to 256 actions,
/// with transparent spill to heap for pathological decks (never panics).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionList {
    inline: [Action; MAX_INLINE_ACTIONS],
    len: usize,
    overflow: Option<Vec<Action>>,
}

impl Default for ActionList {
    fn default() -> Self {
        Self::new()
    }
}

impl ActionList {
    pub const fn new() -> Self {
        Self {
            inline: [Action::Done; MAX_INLINE_ACTIONS],
            len: 0,
            overflow: None,
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
        if let Some(v) = &mut self.overflow {
            v.clear();
        }
    }

    #[inline]
    pub fn push(&mut self, action: Action) {
        if let Some(v) = &mut self.overflow {
            v.push(action);
            return;
        }
        if self.len < MAX_INLINE_ACTIONS {
            self.inline[self.len] = action;
            self.len += 1;
        } else {
            let mut v = Vec::with_capacity(MAX_INLINE_ACTIONS * 2);
            v.extend_from_slice(&self.inline[..self.len]);
            v.push(action);
            self.overflow = Some(v);
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[Action] {
        match &self.overflow {
            Some(v) => v.as_slice(),
            None => &self.inline[..self.len],
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn contains(&self, action: &Action) -> bool {
        self.as_slice().contains(action)
    }

    /// Sort and deduplicate actions into canonical order.
    pub fn canonicalize(&mut self) {
        if let Some(v) = &mut self.overflow {
            v.sort_unstable();
            v.dedup();
            return;
        }
        let slice = &mut self.inline[..self.len];
        slice.sort_unstable();
        if self.len <= 1 {
            return;
        }
        let mut write = 1usize;
        for read in 1..self.len {
            if self.inline[read] != self.inline[write - 1] {
                self.inline[write] = self.inline[read];
                write += 1;
            }
        }
        self.len = write;
    }
}

/// Publicly observable event emitted by rules (e.g., revealed searched cards or mulligan reveals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PublicEvent {
    SearchReveal { seat: Seat, def_id: CardDefId },
    MulliganReveal { seat: Seat, def_id: CardDefId },
}

/// Publicly observable snapshot of one occupied board slot.
///
/// While a setup placement is still face down to the opponent, `root_def` and
/// `incarnation` are `None` so the second setup chooser cannot inspect the first
/// player's opening board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSlotView {
    pub slot: u8,
    pub incarnation: Option<IncarnationId>,
    pub root_def: Option<CardDefId>,
    pub under_evolutions: Vec<CardDefId>,
    pub attached_energy: Vec<CardDefId>,
    pub attached_tools: Vec<CardDefId>,
    pub damage: u16,
    pub special_conditions: u8,
    pub turn_entered: u16,
    pub ability_used_mask: u8,
    pub pending_effect_ko: bool,
    pub moved_to_active_this_turn: bool,
    pub cant_evolve_this_turn: bool,
}

/// Position, span, and known members of an unordered group.
pub type KnownCardGroup<T> = (u8, u8, Vec<T>);

/// A blind redeal split an unordered multiset between these two intervals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixedPrizeGroup<T> {
    pub deck: (u8, u8),
    pub prizes: (u8, u8),
    pub members: Vec<T>,
}

/// Strictly redacted player observation constructed solely from `MatchState` + `MatchSpec`.
///
/// Guarantees noninterference: permuting any zones hidden from `viewer` produces
/// a byte-identical `PlayerView`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerView {
    pub viewer: Seat,
    pub active_seat: Seat,
    pub chooser: Seat,
    pub turn: u16,
    pub phase: Phase,
    pub prompt_kind: PromptKind,
    /// Current substage and publicly announced source and destination slots.
    pub prompt_context: Option<[u8; 3]>,
    pub remaining_energy_units: Option<u8>,
    pub remaining_energy_cards: Option<u8>,
    pub outcome: Option<MatchOutcome>,
    pub viewer_flags: u8,
    pub opponent_flags: u8,
    pub ability_group_used: [u32; 2],
    pub ko_history: crate::SettledMainHistory,
    pub pending_attachment_hosts: Option<[u8; 9]>,
    pub pending_damage_allocation: Option<([u8; 9], u8)>,
    pub pending_hit: Option<(crate::state::ChanceKind,u8,u8)>,
    pub pending_end_effects: Vec<Action>,
    pub slot_locks_and_attack_history: Vec<crate::SettledEffect>,
    pub second_attack_only: bool,
    pub stadium: Option<(CardDefId, Seat)>,
    /// Second half of a combined 2-card Stadium in play, if any.
    pub stadium_partner: Option<CardDefId>,
    /// First private pick during a paired deck search.
    pub own_selected_search_card: Option<CardDefId>,
    pub group_selection: Vec<CardDefId>,
    pub group_rounds_left: Option<u8>,
    pub announced_species: Option<u16>,
    pub own_guess_card: Option<CardDefId>,
    /// Known face-down prize positions, indexed by absolute owner seat.
    pub known_prizes: [Vec<(u8, CardDefId)>; 2],
    pub mixed_prize_groups: [Vec<MixedPrizeGroup<CardDefId>>; 2],
    pub known_prize_groups: [Vec<KnownCardGroup<CardDefId>>; 2],
    pub own_hand: Vec<CardDefId>,
    pub own_deck_len: u8,
    /// Viewer-known cards at the top of the viewer's deck, top first (e.g. cards the viewer
    /// placed there in a chosen order). Stops at the first card unknown to the viewer.
    pub own_deck_known_top: Vec<CardDefId>,
    /// Viewer's whole deck, sorted, once the viewer has searched it (it then knows the
    /// deck's multiset, hence its Prizes'); empty otherwise.
    pub own_deck_known_multiset: Vec<CardDefId>,
    /// Cards the viewer has picked to put on top of its deck in order, top first, while
    /// that placement is still pending (multi-pick prompt or the shuffle before it).
    pub own_pending_top: Vec<CardDefId>,
    /// Known deck cards/groups below `own_deck_known_top`: `(pos_from_top, span_len, sorted_defs)`.
    pub own_deck_known_bottom_groups: Vec<(u8, u8, Vec<CardDefId>)>,
    /// Owner's own cards currently queued in `shuffle_buf_pile` awaiting bottom shuffle.
    pub own_pending_bottom: Vec<CardDefId>,
    pub own_prizes_len: u8,
    pub own_discard: Vec<CardDefId>,
    pub own_lost: Vec<CardDefId>,
    /// Cards currently revealed privately to `viewer` (e.g., top-deck peek or active deck search).
    pub own_revealed: Vec<CardDefId>,
    pub opp_hand_len: u8,
    /// Only populated when opponent hand cards are publicly revealed by a hand-reveal effect.
    pub opp_revealed_hand: Vec<CardDefId>,
    pub opp_deck_len: u8,
    /// Viewer-known cards at the top of the opponent's deck, top first.
    pub opp_deck_known_top: Vec<CardDefId>,
    /// Viewer-known deck cards/groups below `opp_deck_known_top`: `(pos_from_top, span_len, sorted_defs)`.
    pub opp_deck_known_bottom_groups: Vec<(u8, u8, Vec<CardDefId>)>,
    /// Opponent cards currently in `shuffle_buf_pile` whose identity is known to `viewer`.
    pub opp_pending_bottom_revealed: Vec<CardDefId>,
    pub opp_prizes_len: u8,
    pub opp_discard: Vec<CardDefId>,
    pub opp_lost: Vec<CardDefId>,
    pub board: [Option<BoardSlotView>; MAX_BOARD_SLOTS],
    pub public_events: Vec<PublicEvent>,
    /// Legal actions only when `chooser == viewer`; always empty otherwise.
    pub legal_actions: Vec<Action>,
}

impl PlayerView {
    /// Seat-observable hash suitable as an imperfect-information state/infoset key
    /// (depends strictly on `PlayerView` fields, never hidden deck/prize order).
    pub fn infoset_hash(&self) -> u64 {
        let mut h = FnvHasher::new();
        h.write_u8(self.viewer as u8);
        h.write_u8(self.active_seat as u8);
        h.write_u8(self.chooser as u8);
        h.write_u16(self.turn);
        h.write_u8(self.phase as u8);
        h.write_u8(self.prompt_kind as u8);
        if let Some(context) = self.prompt_context {
            h.write_u8(1);
            h.write_bytes(&context);
        } else {
            h.write_u8(0);
        }
        if let Some(units) = self.remaining_energy_units {
            h.write_u8(0xDA);
            h.write_u8(units);
            h.write_u8(self.remaining_energy_cards.unwrap_or(0));
        }
        h.write_u8(self.viewer_flags);
        if self.opponent_flags != 0 || self.ability_group_used != [0; 2]
            || self.ko_history != crate::SettledMainHistory::default()
        {
            h.write_u8(0xD6);
            h.write_u8(self.opponent_flags);
            for i in 0..2 {
                h.write_bytes(&self.ability_group_used[i].to_le_bytes());
                h.write_u8(u8::from(self.ko_history.ko_by_attack[i]));
                h.write_bytes(&self.ko_history.ko_traits[i].to_le_bytes());
                h.write_bytes(&self.ko_history.ko_attack_traits[i].to_le_bytes());
            }
        }
        if self.ko_history.played_supporter_traits != 0 {
            h.write_bytes(&self.ko_history.played_supporter_traits.to_le_bytes());
        }
        if let Some(ranks) = self.pending_attachment_hosts {
            h.write_u8(0xD8);
            h.write_bytes(&ranks);
        }
        if let Some((counts, remaining)) = self.pending_damage_allocation {
            h.write_u8(0xD7);
            h.write_bytes(&counts);
            h.write_u8(remaining);
        }
        if let Some((kind, source, target)) = self.pending_hit {
            h.write_bytes(&[0xC1, kind as u8, source, target]);
        }
        for e in &self.slot_locks_and_attack_history {
            h.write_bytes(&[
                0xC3,
                e.kind as u8,
                e.subject_seat as u8,
                e.subject_slot.unwrap_or(NONE_U8),
                e.expiry_phase as u8,
                e.source_slot.unwrap_or(NONE_U8),
            ]);
            h.write_u16(e.expiry_turn);
            h.write_u16(e.param);
            h.write_u16(e.extra);
        }
        for action in &self.pending_end_effects {
            if let Action::ResolveTrigger {
                slot,
                def_id,
                subject_slot,
            } = *action
            {
                h.write_bytes(&[0xC4, slot, subject_slot]);
                h.write_u16(def_id.0);
            }
            if let Action::ResolveEndEffect {
                slot,
                def_id,
                discard,
            } = *action
            {
                h.write_bytes(&[0xC2, slot, u8::from(discard)]);
                h.write_u16(def_id.0);
            }
        }
        if self.second_attack_only {
            h.write_u8(0xB4);
        }
        h.write_u8(self.own_deck_len);
        h.write_u8(self.own_prizes_len);
        h.write_u8(self.opp_hand_len);
        h.write_u8(self.opp_deck_len);
        h.write_u8(self.opp_prizes_len);
        if let Some((d, s)) = self.stadium {
            h.write_u8(1);
            h.write_u16(d.0);
            h.write_u8(s as u8);
            if let Some(partner) = self.stadium_partner {
                h.write_u8(1);
                h.write_u16(partner.0);
            }
        } else {
            h.write_u8(0);
        }
        for slice in [
            &self.own_hand,
            &self.own_discard,
            &self.own_lost,
            &self.own_revealed,
            &self.opp_revealed_hand,
            &self.opp_discard,
            &self.opp_lost,
        ] {
            h.write_u16(slice.len() as u16);
            for &d in slice {
                h.write_u16(d.0);
            }
        }
        for slot in &self.board {
            match slot {
                None => h.write_u8(0),
                Some(b) => {
                    h.write_u8(1);
                    h.write_u8(b.slot);
                    match b.root_def {
                        Some(d) => {
                            h.write_u8(1);
                            h.write_u16(d.0);
                            h.write_u16(b.incarnation.map_or(0, |i| i.0));
                        }
                        None => h.write_u8(0),
                    }
                    h.write_u16(b.damage);
                    h.write_u8(b.special_conditions);
                    h.write_u16(b.turn_entered);
                    h.write_u8(b.ability_used_mask);
                    if b.pending_effect_ko {
                        h.write_u8(0xD9);
                    }
                    if b.moved_to_active_this_turn { h.write_u8(0xBB); }
                    if b.cant_evolve_this_turn {
                        h.write_u8(0xB5);
                    }
                    h.write_u8(b.under_evolutions.len() as u8);
                    for &d in &b.under_evolutions {
                        h.write_u16(d.0);
                    }
                    h.write_u8(b.attached_energy.len() as u8);
                    for &d in &b.attached_energy {
                        h.write_u16(d.0);
                    }
                    h.write_u8(b.attached_tools.len() as u8);
                    for &d in &b.attached_tools {
                        h.write_u16(d.0);
                    }
                }
            }
        }
        h.write_u16(self.public_events.len() as u16);
        for ev in &self.public_events {
            match *ev {
                PublicEvent::SearchReveal { seat, def_id } => {
                    h.write_u8(1);
                    h.write_u8(seat as u8);
                    h.write_u16(def_id.0);
                }
                PublicEvent::MulliganReveal { seat, def_id } => {
                    h.write_u8(2);
                    h.write_u8(seat as u8);
                    h.write_u16(def_id.0);
                }
            }
        }
        if let Some(d) = self.own_selected_search_card {
            h.write_u8(0xAD);
            h.write_u16(d.0);
        }
        if let Some(species) = self.announced_species {
            h.write_u8(0xB6);
            h.write_u16(species);
        }
        if self.group_rounds_left.is_some() || !self.group_selection.is_empty() {
            h.write_u8(0xBE);
            h.write_u8(self.group_rounds_left.unwrap_or(0));
            h.write_u8(self.group_selection.len() as u8);
            for id in &self.group_selection {
                h.write_u16(id.0);
            }
        }
        if let Some(d) = self.own_guess_card {
            h.write_u8(0xB7);
            h.write_u16(d.0);
        }
        for (owner, prizes) in self.known_prizes.iter().enumerate().filter(|(_, p)| !p.is_empty()) {
            h.write_u8(0xAE);
            h.write_u8(owner as u8);
            h.write_u8(prizes.len() as u8);
            for &(pos, id) in prizes {
                h.write_u8(pos);
                h.write_u16(id.0);
            }
        }
        for (owner, groups) in self.mixed_prize_groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
            h.write_u8(0xB7);
            h.write_u8(owner as u8);
            h.write_u8(groups.len() as u8);
            for group in groups {
                h.write_bytes(&[group.deck.0, group.deck.1, group.prizes.0, group.prizes.1, group.members.len() as u8]);
                for id in &group.members { h.write_u16(id.0); }
            }
        }
        for (owner, groups) in self.known_prize_groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
            h.write_u8(0xAF);
            h.write_u8(owner as u8);
            h.write_u8(groups.len() as u8);
            for (pos, span, defs) in groups {
                h.write_u8(*pos);
                h.write_u8(*span);
                h.write_u8(defs.len() as u8);
                for id in defs { h.write_u16(id.0); }
            }
        }
        // Deck knowledge sections; each omitted when empty so prior hashes are unchanged.
        for (tag, section) in [
            (0xA7, [&self.own_deck_known_top, &self.opp_deck_known_top]),
            (0xA8, [&self.own_deck_known_multiset, &self.own_pending_top]),
        ] {
            if section.iter().all(|v| v.is_empty()) {
                continue;
            }
            h.write_u8(tag);
            for top in section {
                h.write_u8(top.len() as u8);
                for &d in top {
                    h.write_u16(d.0);
                }
            }
        }
        if !self.own_deck_known_bottom_groups.is_empty()
            || !self.opp_deck_known_bottom_groups.is_empty()
            || !self.own_pending_bottom.is_empty()
            || !self.opp_pending_bottom_revealed.is_empty()
        {
            h.write_u8(0xA9);
            for groups in [
                &self.own_deck_known_bottom_groups,
                &self.opp_deck_known_bottom_groups,
            ] {
                h.write_u8(groups.len() as u8);
                for (pos, span_len, defs) in groups {
                    h.write_u8(*pos);
                    h.write_u8(*span_len);
                    h.write_u8(defs.len() as u8);
                    for &d in defs {
                        h.write_u16(d.0);
                    }
                }
            }
            if !self.own_pending_bottom.is_empty() {
                h.write_u8(0xAB);
                h.write_u8(self.own_pending_bottom.len() as u8);
                for &d in &self.own_pending_bottom {
                    h.write_u16(d.0);
                }
            }
            if !self.opp_pending_bottom_revealed.is_empty() {
                h.write_u8(0xAA);
                h.write_u8(self.opp_pending_bottom_revealed.len() as u8);
                for &d in &self.opp_pending_bottom_revealed {
                    h.write_u16(d.0);
                }
            }
        }
        h.finish()
    }
}

impl MatchState {
    /// Construct the redacted `PlayerView` for `viewer`.
    pub fn player_view(&self, spec: &MatchSpec, viewer: Seat) -> PlayerView {
        let opp = viewer.opponent();
        let viewer_bit = reveal_bit_for(viewer);

        let own_hand = self.pile_defs_sorted(spec, hand_pile(viewer));
        let own_discard = self.pile_defs_sorted(spec, discard_pile(viewer));
        let own_lost = self.pile_defs_sorted(spec, lost_pile(viewer));
        let own_revealed = if let Some(deck_owner) = self.active_deck_search_owner(spec, viewer) {
            self.pile_defs_sorted(spec, deck_pile(deck_owner))
        } else {
            self.pile_defs_sorted(spec, reveal_pile(self.public_look_owner(spec).unwrap_or(viewer)))
        };

        // Opponent hand: only expose cards explicitly revealed to viewer/public.
        let mut opp_revealed_hand = Vec::new();
        {
            let mut cur = self.piles[hand_pile(opp)].head;
            while cur != NONE_U8 {
                let mask = self.cards[cur as usize].reveal_mask;
                if (mask & (REVEAL_PUBLIC | viewer_bit)) != 0 {
                    opp_revealed_hand.push(spec.def_id_of(CardId(cur)));
                }
                cur = self.cards[cur as usize].next;
            }
            opp_revealed_hand.sort_unstable();
        }

        let opp_discard = self.pile_defs_sorted(spec, discard_pile(opp));
        let opp_lost = self.pile_defs_sorted(spec, lost_pile(opp));

        let mut board: [Option<BoardSlotView>; MAX_BOARD_SLOTS] = core::array::from_fn(|_| None);
        for seat in [Seat::P0, Seat::P1] {
            for slot_idx in seat_slot_range(seat) {
                let s = &self.board[slot_idx];
                if !s.is_occupied() {
                    continue;
                }
                let root_mask = self.cards[s.root_card as usize].reveal_mask;
                let visible_to_viewer = (root_mask & (REVEAL_PUBLIC | viewer_bit)) != 0;
                if !visible_to_viewer {
                    // Face-down setup placement: opponent sees occupancy only, never identity.
                    board[slot_idx] = Some(BoardSlotView {
                        slot: slot_idx as u8,
                        incarnation: None,
                        root_def: None,
                        under_evolutions: Vec::new(),
                        attached_energy: Vec::new(),
                        attached_tools: Vec::new(),
                        damage: 0,
                        special_conditions: 0,
                        turn_entered: 0,
                        ability_used_mask: 0,
                        pending_effect_ko: false,
                        moved_to_active_this_turn: false,
                        cant_evolve_this_turn: false,
                    });
                    continue;
                }

                let mut under_evolutions = Vec::new();
                let mut cur = s.evo_head;
                while cur != NONE_U8 {
                    under_evolutions.push(spec.def_id_of(CardId(cur)));
                    cur = self.cards[cur as usize].next;
                }
                let mut attached_energy = Vec::new();
                let mut attached_tools = Vec::new();
                let mut cur = s.attach_head;
                while cur != NONE_U8 {
                    let row = &self.cards[cur as usize];
                    if row.zone == Zone::AttachedEnergy as u8 {
                        attached_energy.push(spec.def_id_of(CardId(cur)));
                    } else if row.zone == Zone::AttachedTool as u8 {
                        attached_tools.push(spec.def_id_of(CardId(cur)));
                    }
                    cur = row.next;
                }
                attached_energy.sort_unstable();
                attached_tools.sort_unstable();
                board[slot_idx] = Some(BoardSlotView {
                    slot: slot_idx as u8,
                    incarnation: Some(IncarnationId(s.incarnation)),
                    root_def: Some(spec.def_id_of(CardId(s.root_card))),
                    under_evolutions,
                    attached_energy,
                    attached_tools,
                    damage: s.damage,
                    special_conditions: s.special_conditions,
                    turn_entered: s.turn_entered,
                    ability_used_mask: s.ability_used_mask,
                    pending_effect_ko: s.flags & crate::state::SLOT_EFFECT_KO != 0,
                    moved_to_active_this_turn: s.flags & crate::state::SLOT_MOVED_TO_ACTIVE != 0,
                    cant_evolve_this_turn: (s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN) != 0,
                });
            }
        }

        let stadium = if self.header.stadium_card != NONE_U8 {
            Some((
                spec.def_id_of(CardId(self.header.stadium_card)),
                Seat::from_u8(self.header.stadium_owner),
            ))
        } else {
            None
        };
        let stadium_partner = self.stadium_partner(spec);

        let mut public_events = Vec::with_capacity(self.header.event_len as usize);
        for ev in self.events.iter().take(self.header.event_len as usize) {
            let seat = Seat::from_u8(ev.seat);
            let def_id = CardDefId(ev.amount);
            match ev.kind {
                PUB_EVENT_SEARCH_REVEAL => {
                    public_events.push(PublicEvent::SearchReveal { seat, def_id });
                }
                PUB_EVENT_MULLIGAN_REVEAL => {
                    public_events.push(PublicEvent::MulliganReveal { seat, def_id });
                }
                _ => {}
            }
        }

        let legal_actions = if self.chooser() == viewer
            && matches!(
                self.phase(),
                Phase::SetupChooseActive
                    | Phase::SetupChooseBench
                    | Phase::Main
                    | Phase::AwaitPrompt
            ) {
            self.legal_actions(spec).as_slice().to_vec()
        } else {
            Vec::new()
        };

        PlayerView {
            viewer,
            active_seat: self.active_seat(),
            chooser: self.chooser(),
            turn: self.turn(),
            phase: self.phase(),
            prompt_kind: PromptKind::from_u8(self.header.prompt_kind),
            prompt_context: self.vm_prompt_context(spec),
            remaining_energy_units: self.prompt_remaining_energy_units(spec),
            remaining_energy_cards: self.prompt_remaining_energy_cards(spec),
            outcome: self.outcome(),
            viewer_flags: self.header.flags[viewer as usize],
            opponent_flags: self.header.flags[opp as usize],
            ability_group_used: self.ability_group_used,
            ko_history: self.settled_main_history(),
            pending_attachment_hosts: self.pending_attachment_hosts(spec),
            pending_damage_allocation: self.pending_damage_allocation(spec),
            pending_hit:self.pending_hit(spec),
            slot_locks_and_attack_history: self.effect_descriptors().filter(|e| matches!(e.kind, crate::state::EffectKind::AttackHistory | crate::state::EffectKind::NoWeakness | crate::state::EffectKind::IncreaseDamageTaken | crate::state::EffectKind::PreventDamageAndEffectsFromFilter)).collect(),
            pending_end_effects: if matches!(self.prompt_kind(),PromptKind::ChooseEndEffect | PromptKind::ChooseTrigger) {self.legal_actions(spec).as_slice().to_vec()} else {vec![]},
            second_attack_only: self.scratch[crate::state::SECOND_ATTACK_STATE] == 1,
            stadium,
            stadium_partner,
            own_selected_search_card: self.held_pair_card(spec, viewer).map(|c| spec.def_id_of(c)),
            group_rounds_left: self.is_private_group_pick().then(|| { let f=self.top_frame().unwrap(); f.flags[6]-f.flags[5] }),
            group_selection: {
                let mut cards:Vec<_>=self.group_cards(viewer).map(|c| spec.def_id_of(c)).collect();
                cards.sort_unstable();
                cards
            },
            announced_species: self.announced_species(spec),
            own_guess_card: self.pending_guess_card(spec).filter(|_| self.chooser() != viewer).map(|c| spec.def_id_of(c)),
            mixed_prize_groups: [Seat::P0, Seat::P1].map(|seat|
                self.mixed_prize_groups(seat, viewer, |c| spec.def_id_of(c))),
            known_prize_groups: [Seat::P0, Seat::P1].map(|seat|
                self.known_order_groups(prize_pile(seat), seat, viewer, false, |c| spec.def_id_of(c))),
            known_prizes: [Seat::P0, Seat::P1].map(|seat| self.known_prize_positions(viewer, seat)
                .map(|(pos, card)| (pos, spec.def_id_of(card))).collect()),
            own_hand,
            own_deck_len: self.piles[deck_pile(viewer)].len,
            own_deck_known_top: self.known_deck_top(spec, viewer, viewer).map(|c| spec.def_id_of(c)).collect(),
            own_deck_known_multiset: if self.deck_multiset_known(viewer) {
                self.pile_defs_sorted(spec, deck_pile(viewer))
            } else {
                Vec::new()
            },
            own_pending_top: self.pending_top(spec, viewer).map(|c| spec.def_id_of(c)).collect(),
            own_deck_known_bottom_groups: self.known_deck_bottom_groups(spec, viewer, viewer),
            own_pending_bottom: if self.phase() == Phase::AwaitChance
                && self.header.chance_kind == crate::state::ChanceKind::ShuffleHandToBottom as u8
            {
                self.pile_defs_sorted(spec, crate::state::shuffle_buf_pile(viewer))
            } else {
                Vec::new()
            },
            own_prizes_len: self.piles[prize_pile(viewer)].len,
            own_discard,
            own_lost,
            own_revealed,
            opp_hand_len: self.piles[hand_pile(opp)].len,
            opp_revealed_hand,
            opp_deck_len: self.observed_opponent_deck_len(spec, opp),
            opp_deck_known_top: self.known_deck_top(spec, opp, viewer).map(|c| spec.def_id_of(c)).collect(),
            opp_deck_known_bottom_groups: self.known_deck_bottom_groups(spec, opp, viewer),
            opp_pending_bottom_revealed: if self.phase() == Phase::AwaitChance
                && self.header.chance_kind == crate::state::ChanceKind::ShuffleHandToBottom as u8
            {
                let mut v = Vec::new();
                let mut cur = self.piles[crate::state::shuffle_buf_pile(opp)].head;
                while cur != NONE_U8 {
                    let mask = self.cards[cur as usize].reveal_mask;
                    if (mask & (REVEAL_PUBLIC | viewer_bit)) != 0 {
                        v.push(spec.def_id_of(CardId(cur)));
                    }
                    cur = self.cards[cur as usize].next;
                }
                v.sort_unstable();
                v
            } else {
                Vec::new()
            },
            opp_prizes_len: self.piles[prize_pile(opp)].len,
            opp_discard,
            opp_lost,
            board,
            public_events,
            legal_actions,
        }
    }

    fn mixed_prize_groups<T: Ord>(&self, owner: Seat, viewer: Seat, card_ref: impl Fn(CardId) -> T) -> Vec<MixedPrizeGroup<T>> {
        if owner == viewer && self.deck_multiset_known(owner) {
            return Vec::new();
        }
        let shuffled_deck = self.mixed_deck_shuffled(owner);
        if shuffled_deck {
            let mut cur = self.piles[deck_pile(owner)].head;
            while cur != NONE_U8 {
                let r = self.cards[cur as usize];
                if (r.reveal_mask & crate::state::REVEAL_MIXED_GROUP) != 0
                    && (r.flags & crate::state::FLAG_SHUFFLED_MIXED_POOL) == 0
                    && (r.flags & (crate::state::BOTTOM_GROUP_PUBLIC | crate::state::BOTTOM_GROUP_MEMBER_PUBLIC)) == 0
                {
                    return Vec::new();
                }
                cur = r.next;
            }
        }
        let mut groups: Vec<(u8, MixedPrizeGroup<T>)> = Vec::new();
        let piles: &[(bool, usize)] = if shuffled_deck {
            &[
                (true, deck_pile(owner)),
                (true, hand_pile(owner)),
                (true, reveal_pile(owner)),
                (true, crate::state::shuffle_buf_pile(owner)),
                (false, prize_pile(owner)),
            ]
        } else {
            &[(true, deck_pile(owner)), (false, prize_pile(owner))]
        };
        for &(in_deck, pile) in piles {
            let mut cur = self.piles[pile].head;
            let mut position = 0;
            while cur != NONE_U8 {
                let row = self.cards[cur as usize];
                if row.reveal_mask & crate::state::REVEAL_MIXED_GROUP != 0 {
                    let gid = if shuffled_deck {
                        0
                    } else {
                        row.flags & crate::state::BOTTOM_GROUP_ID_MASK
                    };
                    let idx = groups.iter().position(|(id, _)| *id == gid).unwrap_or_else(|| {
                        groups.push((gid, MixedPrizeGroup { deck: (0,0), prizes: (0,0), members: Vec::new() }));
                        groups.len() - 1
                    });
                    let group = &mut groups[idx].1;
                    let interval = if in_deck { &mut group.deck } else { &mut group.prizes };
                    if interval.1 == 0 { interval.0 = position; }
                    interval.1 += 1;
                    if crate::state::group_member_known(owner == viewer, row.reveal_mask, row.flags) {
                        group.members.push(card_ref(CardId(cur)));
                    }
                }
                position += 1;
                cur = row.next;
            }
        }
        groups.into_iter().filter(|(_, group)| !group.members.is_empty() && group.prizes.1 > 0).map(|(_, mut group)| {
            if shuffled_deck && group.deck.1 > 0 {
                group.deck.0 = u8::MAX;
            }
            group.members.sort_unstable();
            group
        }).collect()
    }

    fn held_pair_card(&self, spec: &MatchSpec, viewer: Seat) -> Option<CardId> {
        if !self.pending_pair_search(spec, viewer) {
            return None;
        }
        let card = self.top_frame()?.flags[1];
        (card != NONE_U8).then_some(CardId(card))
    }

    fn known_prize_positions(&self, viewer: Seat, owner: Seat) -> impl Iterator<Item = (u8, CardId)> + '_ {
        let mut cur = self.piles[prize_pile(owner)].head;
        let visible = REVEAL_PUBLIC | reveal_bit_for(viewer);
        std::iter::from_fn(move || {
            if cur == NONE_U8 { return None; }
            let card = CardId(cur);
            cur = self.cards[cur as usize].next;
            Some(card)
        }).enumerate().filter_map(move |(pos, card)|
            (self.cards[card.0 as usize].reveal_mask & visible != 0).then_some((pos as u8, card)))
    }

    fn observed_opponent_deck_len(&self, _spec: &MatchSpec, opponent: Seat) -> u8 {
        self.piles[deck_pile(opponent)].len
    }

    /// Held cards of `viewer`'s pending ordered top-of-deck placement, top first.
    fn pending_top(&self, spec: &MatchSpec, viewer: Seat) -> impl Iterator<Item = CardId> + '_ {
        let mut cur = if self.pending_ordered_top_actor(spec) == Some(viewer) {
            self.piles[reveal_pile(viewer)].head
        } else {
            NONE_U8
        };
        std::iter::from_fn(move || {
            if cur == NONE_U8 {
                return None;
            }
            let card = CardId(cur);
            cur = self.cards[cur as usize].next;
            Some(card)
        })
    }

    /// Maximal prefix of `owner`'s deck known to `viewer`, top first, in deck order.
    /// Hidden from the opponent while `owner` has a private deck search in progress.
    fn known_deck_top(
        &self,
        spec: &MatchSpec,
        owner: Seat,
        viewer: Seat,
    ) -> impl Iterator<Item = CardId> + '_ {
        let suppress = owner != viewer && self.is_private_deck_search_in_progress(spec, owner);
        let known = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut cur = if suppress {
            NONE_U8
        } else {
            self.piles[deck_pile(owner)].head
        };
        std::iter::from_fn(move || {
            if cur == NONE_U8 || self.cards[cur as usize].reveal_mask & known == 0 {
                return None;
            }
            let card = CardId(cur);
            cur = self.cards[cur as usize].next;
            Some(card)
        })
    }

    /// Viewer-known deck singletons and bottom-shuffle groups strictly past `known_deck_top`,
    /// represented as `(pos_from_top, span_len, sorted_known_defs)` so internal shuffle order
    /// is never leaked.
    fn known_deck_bottom_groups(
        &self,
        spec: &MatchSpec,
        owner: Seat,
        viewer: Seat,
    ) -> Vec<(u8, u8, Vec<CardDefId>)> {
        if owner != viewer && self.is_private_deck_search_in_progress(spec, owner) {
            return Vec::new();
        }
        self.known_order_groups(deck_pile(owner), owner, viewer, true, |c| spec.def_id_of(c))
    }

    fn known_order_groups<T: Ord>(
        &self, pile: usize, owner: Seat, viewer: Seat, include_singletons: bool, card_ref: impl Fn(CardId) -> T,
    ) -> Vec<KnownCardGroup<T>> {
        let known = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut cur = self.piles[pile].head;
        let mut pos = 0u8;
        // Skip the `known_deck_top` prefix.
        while cur != NONE_U8 && (self.cards[cur as usize].reveal_mask & known) != 0 {
            cur = self.cards[cur as usize].next;
            pos = pos.saturating_add(1);
        }
        let mut out = Vec::new();
        while cur != NONE_U8 {
            let row = &self.cards[cur as usize];
            if (row.reveal_mask & known) != 0 {
                if include_singletons { out.push((pos, 1, vec![card_ref(CardId(cur))])); }
                cur = row.next;
                pos = pos.saturating_add(1);
                continue;
            }
            let btag = row.flags;
            let gid = btag & crate::state::BOTTOM_GROUP_ID_MASK;
            if gid != 0 {
                let start_pos = pos;
                let mut span_len = 0u8;
                let mut defs = Vec::new();
                while cur != NONE_U8 {
                    let r = &self.cards[cur as usize];
                    if (r.reveal_mask & known) != 0
                        || (r.flags & crate::state::BOTTOM_GROUP_ID_MASK) != gid
                    {
                        break;
                    }
                    if (r.reveal_mask & crate::state::REVEAL_MIXED_GROUP) == 0
                        && crate::state::group_member_known(owner == viewer, r.reveal_mask, r.flags)
                    {
                        defs.push(card_ref(CardId(cur)));
                    }
                    span_len = span_len.saturating_add(1);
                    cur = r.next;
                    pos = pos.saturating_add(1);
                }
                if !defs.is_empty() {
                    defs.sort_unstable();
                    out.push((start_pos, span_len, defs));
                }
            } else {
                cur = row.next;
                pos = pos.saturating_add(1);
            }
        }
        out
    }

    fn pile_defs_sorted(&self, spec: &MatchSpec, pile_idx: usize) -> Vec<CardDefId> {
        let mut out = Vec::with_capacity(self.piles[pile_idx].len as usize);
        let mut cur = self.piles[pile_idx].head;
        while cur != NONE_U8 {
            out.push(spec.def_id_of(CardId(cur)));
            cur = self.cards[cur as usize].next;
        }
        out.sort_unstable();
        out
    }
}

// ---------------------------------------------------------------------------
// M1: strictly redacted visible-card identity accessor (no physical `CardId`).
// ---------------------------------------------------------------------------

/// Viewer-visible card identity: rules definition plus caller-supplied external
/// printing id. Ordered by `(def_id, ext_id)`, never by physical id or pile order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VisibleCardRef {
    pub def_id: CardDefId,
    pub ext_id: i32,
}

/// Visible-identity analogue of `BoardSlotView`. Face-down setup placements keep
/// `root`/`incarnation` as `None` and every list empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleBoardSlotRefs {
    pub slot: u8,
    pub incarnation: Option<IncarnationId>,
    pub root: Option<VisibleCardRef>,
    /// Public evolution chain, most recent first.
    pub under_evolutions: Vec<VisibleCardRef>,
    pub attached_energy: Vec<VisibleCardRef>,
    pub attached_tools: Vec<VisibleCardRef>,
    pub damage: u16,
    pub special_conditions: u8,
    pub turn_entered: u16,
    pub ability_used_mask: u8,
    pub pending_effect_ko: bool,
    pub moved_to_active_this_turn: bool,
    pub cant_evolve_this_turn: bool,
}

/// Every card identity visible to one viewer plus anonymous hidden-zone counts.
/// Hidden-order zones are sorted by `(def_id, ext_id)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleCardRefs {
    pub own_selected_search_card: Option<VisibleCardRef>,
    pub own_guess_card: Option<VisibleCardRef>,
    pub group_selection: Vec<VisibleCardRef>,
    pub group_rounds_left: Option<u8>,
    pub known_prizes: [Vec<(u8, VisibleCardRef)>; 2],
    pub mixed_prize_groups: [Vec<MixedPrizeGroup<VisibleCardRef>>; 2],
    pub known_prize_groups: [Vec<KnownCardGroup<VisibleCardRef>>; 2],
    pub own_hand: Vec<VisibleCardRef>,
    pub own_discard: Vec<VisibleCardRef>,
    pub opp_discard: Vec<VisibleCardRef>,
    pub own_lost: Vec<VisibleCardRef>,
    pub opp_lost: Vec<VisibleCardRef>,
    pub own_revealed: Vec<VisibleCardRef>,
    pub opp_revealed_hand: Vec<VisibleCardRef>,
    pub board: [Option<VisibleBoardSlotRefs>; MAX_BOARD_SLOTS],
    pub stadium: Option<(VisibleCardRef, Seat)>,
    /// Second half of a combined 2-card Stadium in play, if any.
    pub stadium_partner: Option<VisibleCardRef>,
    /// Owner of the deck whose full contents `own_revealed` shows during an active
    /// deck search (`None` when `own_revealed` is the viewer's reveal pile).
    pub revealed_deck_owner: Option<Seat>,
    /// Source card of the effect that raised the pending prompt, when revealed to
    /// the viewer.
    pub prompt_effect_source: Option<VisibleCardRef>,
    /// Anonymous hidden-zone sizes (identical to the `PlayerView` counts).
    pub own_deck_len: u8,
    pub own_prizes_len: u8,
    pub opp_hand_len: u8,
    pub opp_deck_len: u8,
    pub opp_prizes_len: u8,
    /// Viewer-known deck tops in deck order, top first (as in `PlayerView`).
    pub own_deck_known_top: Vec<VisibleCardRef>,
    pub opp_deck_known_top: Vec<VisibleCardRef>,
    /// Pending ordered top-of-deck picks, top first (as in `PlayerView`).
    pub own_pending_top: Vec<VisibleCardRef>,
    /// Whole own deck once searched, sorted (as in `PlayerView`).
    pub own_deck_known_multiset: Vec<VisibleCardRef>,
}

impl MatchState {
    /// Viewer-visible card identities with external printing ids taken from
    /// `deck_ext_ids[CardId]`. Exposes exactly the zones `player_view` exposes:
    /// never hidden deck/prize contents, face-down setup slots, or unrevealed
    /// opponent hand cards.
    pub fn visible_card_refs(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        deck_ext_ids: &[i32; crate::MAX_CARDS],
    ) -> VisibleCardRefs {
        let opp = viewer.opponent();
        let viewer_bit = reveal_bit_for(viewer);
        let card_ref = |cur: u8| VisibleCardRef {
            def_id: spec.def_id_of(CardId(cur)),
            ext_id: deck_ext_ids[cur as usize],
        };
        let pile_refs = |pile: usize, only_revealed: bool| {
            let mut out = Vec::with_capacity(self.piles[pile].len as usize);
            let mut cur = self.piles[pile].head;
            while cur != NONE_U8 {
                let mask = self.cards[cur as usize].reveal_mask;
                if !only_revealed || (mask & (REVEAL_PUBLIC | viewer_bit)) != 0 {
                    out.push(card_ref(cur));
                }
                cur = self.cards[cur as usize].next;
            }
            out.sort_unstable();
            out
        };

        let revealed_deck_owner = self.active_deck_search_owner(spec, viewer);
        let own_revealed = match revealed_deck_owner {
            Some(deck_owner) => pile_refs(deck_pile(deck_owner), false),
            None => pile_refs(reveal_pile(self.public_look_owner(spec).unwrap_or(viewer)), false),
        };
        let prompt_effect_source = self
            .prompt_effect_source()
            .filter(|c| self.cards[c.0 as usize].reveal_mask & (REVEAL_PUBLIC | viewer_bit) != 0)
            .map(|c| card_ref(c.0));

        let mut board: [Option<VisibleBoardSlotRefs>; MAX_BOARD_SLOTS] =
            core::array::from_fn(|_| None);
        for (slot_idx, s) in self.board.iter().enumerate() {
            if !s.is_occupied() {
                continue;
            }
            let root_mask = self.cards[s.root_card as usize].reveal_mask;
            if (root_mask & (REVEAL_PUBLIC | viewer_bit)) == 0 {
                board[slot_idx] = Some(VisibleBoardSlotRefs {
                    slot: slot_idx as u8,
                    incarnation: None,
                    root: None,
                    under_evolutions: Vec::new(),
                    attached_energy: Vec::new(),
                    attached_tools: Vec::new(),
                    damage: 0,
                    special_conditions: 0,
                    turn_entered: 0,
                    ability_used_mask: 0,
                    pending_effect_ko: false,
                    moved_to_active_this_turn: false,
                        cant_evolve_this_turn: false,
                });
                continue;
            }
            let mut under_evolutions = Vec::new();
            let mut cur = s.evo_head;
            while cur != NONE_U8 {
                under_evolutions.push(card_ref(cur));
                cur = self.cards[cur as usize].next;
            }
            let mut attached_energy = Vec::new();
            let mut attached_tools = Vec::new();
            let mut cur = s.attach_head;
            while cur != NONE_U8 {
                let row = &self.cards[cur as usize];
                if row.zone == Zone::AttachedEnergy as u8 {
                    attached_energy.push(card_ref(cur));
                } else if row.zone == Zone::AttachedTool as u8 {
                    attached_tools.push(card_ref(cur));
                }
                cur = row.next;
            }
            attached_energy.sort_unstable();
            attached_tools.sort_unstable();
            board[slot_idx] = Some(VisibleBoardSlotRefs {
                slot: slot_idx as u8,
                incarnation: Some(IncarnationId(s.incarnation)),
                root: Some(card_ref(s.root_card)),
                under_evolutions,
                attached_energy,
                attached_tools,
                damage: s.damage,
                special_conditions: s.special_conditions,
                turn_entered: s.turn_entered,
                ability_used_mask: s.ability_used_mask,
                pending_effect_ko: s.flags & crate::state::SLOT_EFFECT_KO != 0,
                moved_to_active_this_turn: s.flags & crate::state::SLOT_MOVED_TO_ACTIVE != 0,
                    cant_evolve_this_turn: (s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN) != 0,
            });
        }

        let stadium = (self.header.stadium_card != NONE_U8).then(|| {
            (
                card_ref(self.header.stadium_card),
                Seat::from_u8(self.header.stadium_owner),
            )
        });
        let stadium_partner = (self.header.stadium_card != NONE_U8)
            .then(|| self.cards[self.header.stadium_card as usize].next)
            .filter(|&next| next != NONE_U8)
            .map(card_ref);

        VisibleCardRefs {
            own_guess_card:self.pending_guess_card(spec).filter(|_|self.chooser()!=viewer).map(|c|card_ref(c.0)),
            own_selected_search_card: self.held_pair_card(spec, viewer).map(|c| card_ref(c.0)),
            group_rounds_left: self.is_private_group_pick().then(|| { let f=self.top_frame().unwrap(); f.flags[6]-f.flags[5] }),
            group_selection: {
                let mut cards:Vec<_>=self.group_cards(viewer).map(|c| card_ref(c.0)).collect();
                cards.sort_unstable();
                cards
            },
            mixed_prize_groups: [Seat::P0, Seat::P1].map(|seat|
                self.mixed_prize_groups(seat, viewer, |c| card_ref(c.0))),
            known_prize_groups: [Seat::P0, Seat::P1].map(|seat|
                self.known_order_groups(prize_pile(seat), seat, viewer, false, |c| card_ref(c.0))),
            known_prizes: [Seat::P0, Seat::P1].map(|seat| self.known_prize_positions(viewer, seat)
                .map(|(pos, card)| (pos, card_ref(card.0))).collect()),
            own_hand: pile_refs(hand_pile(viewer), false),
            own_discard: pile_refs(discard_pile(viewer), false),
            opp_discard: pile_refs(discard_pile(opp), false),
            own_lost: pile_refs(lost_pile(viewer), false),
            opp_lost: pile_refs(lost_pile(opp), false),
            own_revealed,
            opp_revealed_hand: pile_refs(hand_pile(opp), true),
            board,
            stadium,
            stadium_partner,
            revealed_deck_owner: revealed_deck_owner.or_else(||self.public_look_owner(spec)),
            prompt_effect_source,
            own_deck_len: self.piles[deck_pile(viewer)].len,
            own_prizes_len: self.piles[prize_pile(viewer)].len,
            opp_hand_len: self.piles[hand_pile(opp)].len,
            opp_deck_len: self.observed_opponent_deck_len(spec, opp),
            opp_prizes_len: self.piles[prize_pile(opp)].len,
            own_deck_known_top: self.known_deck_top(spec, viewer, viewer).map(|c| card_ref(c.0)).collect(),
            opp_deck_known_top: self.known_deck_top(spec, opp, viewer).map(|c| card_ref(c.0)).collect(),
            own_pending_top: self.pending_top(spec, viewer).map(|c| card_ref(c.0)).collect(),
            own_deck_known_multiset: if self.deck_multiset_known(viewer) {
                pile_refs(deck_pile(viewer), false)
            } else {
                Vec::new()
            },
        }
    }
}
