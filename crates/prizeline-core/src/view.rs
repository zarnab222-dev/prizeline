//! Strict `PlayerView` information boundary and canonical small-buffer `ActionList`.
//!
//! Hidden cards never expose physical `CardId`s or decklist ordering; opponent
//! legal actions and face-down setup placements are never exposed.

use crate::spec::{CardDefId, MatchSpec};
use crate::state::{
    FnvHasher, InPlay16, MatchState, NONE_U8, PUB_EVENT_MULLIGAN_REVEAL, PUB_EVENT_SEARCH_REVEAL, Phase,
    PromptKind, REVEAL_PUBLIC, Zone, deck_pile, discard_pile, hand_pile, lost_pile, prize_pile,
    reveal_bit_for, reveal_pile,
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

    pub(crate) fn extend_card_choices(&mut self, defs: impl IntoIterator<Item = CardDefId>) {
        for def_id in defs {
            self.push(Action::ChooseCardDef { def_id });
        }
    }

    pub(crate) fn extend_slot_choices(&mut self, slots: impl IntoIterator<Item = usize>) {
        for slot in slots {
            self.push(Action::ChooseSlot { slot: slot as u8 });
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
    pub evolved_this_turn: bool,
}

/// Position, span, and known members of an unordered group.
pub type KnownCardGroup<T> = (u8, u8, Vec<T>);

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
    /// Public Item or Supporter held outside discard while its effect runs.
    pub resolving_trainer: Option<(CardDefId, Seat)>,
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

// Append only when present. Empty piles must leave legacy determinization seeds intact.
fn hash_resolving(h: &mut FnvHasher, resolving: Option<(CardDefId, Seat)>) {
    if let Some((def, seat)) = resolving {
        h.write_u8(0xAC);
        h.write_u8(seat as u8);
        h.write_u16(def.0);
    }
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
                    if b.evolved_this_turn {
                        h.write_u8(0xB6);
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
        hash_resolving(&mut h, self.resolving_trainer);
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

        let board = self.project_board(viewer_bit, |card| spec.def_id_of(card), |slot, s, cards| {
            BoardSlotView {
                slot,
                incarnation: s.is_occupied().then_some(IncarnationId(s.incarnation)),
                root_def: cards.root,
                under_evolutions: cards.evolutions,
                attached_energy: cards.energy,
                attached_tools: cards.tools,
                damage: s.damage,
                special_conditions: s.special_conditions,
                turn_entered: s.turn_entered,
                ability_used_mask: s.ability_used_mask,
                pending_effect_ko: s.flags & crate::state::SLOT_EFFECT_KO != 0,
                moved_to_active_this_turn: s.flags & crate::state::SLOT_MOVED_TO_ACTIVE != 0,
                cant_evolve_this_turn: s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN != 0,
                evolved_this_turn: s.flags & crate::state::SLOT_EVOLVED_THIS_TURN != 0,
            }
        });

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
            resolving_trainer: self.resolving_trainer(spec),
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
            slot_locks_and_attack_history: self.effect_descriptors().filter(|e| is_view_effect(e.kind)).collect(),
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
        let mut out = Vec::new();
        self.fill_known_order_groups(pile, owner, viewer, include_singletons, card_ref, &mut out);
        out
    }

    /// `known_order_groups` into `out`, reusing its group and member allocations.
    fn fill_known_order_groups<T: Ord>(
        &self, pile: usize, owner: Seat, viewer: Seat, include_singletons: bool, card_ref: impl Fn(CardId) -> T,
        out: &mut Vec<KnownCardGroup<T>>,
    ) {
        let mut used = 0usize;
        self.for_each_known_order_group(pile, owner, viewer, include_singletons, |pos, span, cards| {
            if used == out.len() {
                out.push((pos, span, Vec::with_capacity(cards.len())));
            }
            let group = &mut out[used];
            group.0 = pos;
            group.1 = span;
            group.2.clear();
            group.2.extend(cards.iter().map(|&c| card_ref(c)));
            group.2.sort_unstable();
            used += 1;
        });
        out.truncate(used);
    }

    /// Viewer-known members of `pile` past its known prefix, one `(pos, span, members)` call
    /// per known singleton (when `include_singletons`) or hidden-order group with known members.
    fn for_each_known_order_group(
        &self, pile: usize, owner: Seat, viewer: Seat, include_singletons: bool,
        mut emit: impl FnMut(u8, u8, &[CardId]),
    ) {
        let known = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut cur = self.piles[pile].head;
        let mut pos = 0u8;
        // Skip the `known_deck_top` prefix.
        while cur != NONE_U8 && (self.cards[cur as usize].reveal_mask & known) != 0 {
            cur = self.cards[cur as usize].next;
            pos = pos.saturating_add(1);
        }
        let mut members = [CardId(0); crate::MAX_CARDS];
        while cur != NONE_U8 {
            let row = &self.cards[cur as usize];
            if (row.reveal_mask & known) != 0 {
                if include_singletons { emit(pos, 1, &[CardId(cur)]); }
                cur = row.next;
                pos = pos.saturating_add(1);
                continue;
            }
            let btag = row.flags;
            let gid = btag & crate::state::BOTTOM_GROUP_ID_MASK;
            if gid != 0 {
                let start_pos = pos;
                let mut span_len = 0u8;
                let mut n = 0usize;
                while cur != NONE_U8 {
                    let r = &self.cards[cur as usize];
                    if (r.reveal_mask & known) != 0
                        || (r.flags & crate::state::BOTTOM_GROUP_ID_MASK) != gid
                    {
                        break;
                    }
                    if crate::state::group_member_known(owner == viewer, r.reveal_mask, r.flags) {
                        members[n] = CardId(cur);
                        n += 1;
                    }
                    span_len = span_len.saturating_add(1);
                    cur = r.next;
                    pos = pos.saturating_add(1);
                }
                if n > 0 {
                    emit(start_pos, span_len, &members[..n]);
                }
            } else {
                cur = row.next;
                pos = pos.saturating_add(1);
            }
        }
    }

    /// Heap-free `known_order_groups` over `CardDefId` into `out`.
    fn fill_known_def_groups(
        &self, spec: &MatchSpec, pile: usize, owner: Seat, viewer: Seat, include_singletons: bool,
        out: &mut DefGroups,
    ) {
        out.clear();
        self.for_each_known_order_group(pile, owner, viewer, include_singletons, |pos, span, cards| {
            out.push(pos, span, cards.iter().map(|&c| spec.def_id_of(c)));
        });
    }

    /// Sorted defs of `pile` into `out`, restricted to cards whose reveal mask meets `mask`
    /// (`0` = all).
    fn fill_pile_defs(&self, spec: &MatchSpec, pile: usize, mask: u8, out: &mut DefList) {
        out.clear();
        for card in self.pile_cards(pile) {
            if mask == 0 || self.cards[card.0 as usize].reveal_mask & mask != 0 {
                out.push(spec.def_id_of(card));
            }
        }
        out.sort();
    }

    /// `player_view(spec, viewer).infoset_hash()` without building the view: same byte
    /// stream, no heap allocation, and no legal-action generation outside
    /// `ChooseEndEffect`/`ChooseTrigger` prompts.
    pub fn infoset_hash(&self, spec: &MatchSpec, viewer: Seat) -> u64 {
        let opp = viewer.opponent();
        let visible = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let mut h = FnvHasher::new();
        h.write_u8(viewer as u8);
        h.write_u8(self.active_seat() as u8);
        h.write_u8(self.chooser() as u8);
        h.write_u16(self.turn());
        h.write_u8(self.phase() as u8);
        h.write_u8(self.prompt_kind() as u8);
        if let Some(context) = self.vm_prompt_context(spec) {
            h.write_u8(1);
            h.write_bytes(&context);
        } else {
            h.write_u8(0);
        }
        if let Some(units) = self.prompt_remaining_energy_units(spec) {
            h.write_u8(0xDA);
            h.write_u8(units);
            h.write_u8(self.prompt_remaining_energy_cards(spec).unwrap_or(0));
        }
        h.write_u8(self.header.flags[viewer as usize]);
        let opponent_flags = self.header.flags[opp as usize];
        let ko_history = self.settled_main_history();
        if opponent_flags != 0 || self.ability_group_used != [0; 2]
            || ko_history != crate::SettledMainHistory::default()
        {
            h.write_u8(0xD6);
            h.write_u8(opponent_flags);
            for i in 0..2 {
                h.write_bytes(&self.ability_group_used[i].to_le_bytes());
                h.write_u8(u8::from(ko_history.ko_by_attack[i]));
                h.write_bytes(&ko_history.ko_traits[i].to_le_bytes());
                h.write_bytes(&ko_history.ko_attack_traits[i].to_le_bytes());
            }
        }
        if ko_history.played_supporter_traits != 0 {
            h.write_bytes(&ko_history.played_supporter_traits.to_le_bytes());
        }
        if let Some(ranks) = self.pending_attachment_hosts(spec) {
            h.write_u8(0xD8);
            h.write_bytes(&ranks);
        }
        if let Some((counts, remaining)) = self.pending_damage_allocation(spec) {
            h.write_u8(0xD7);
            h.write_bytes(&counts);
            h.write_u8(remaining);
        }
        if let Some((kind, source, target)) = self.pending_hit(spec) {
            h.write_bytes(&[0xC1, kind as u8, source, target]);
        }
        for e in self.effect_descriptors().filter(|e| is_view_effect(e.kind)) {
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
        if matches!(self.prompt_kind(), PromptKind::ChooseEndEffect | PromptKind::ChooseTrigger) {
            for &action in self.legal_actions(spec).as_slice() {
                match action {
                    Action::ResolveTrigger { slot, def_id, subject_slot } => {
                        h.write_bytes(&[0xC4, slot, subject_slot]);
                        h.write_u16(def_id.0);
                    }
                    Action::ResolveEndEffect { slot, def_id, discard } => {
                        h.write_bytes(&[0xC2, slot, u8::from(discard)]);
                        h.write_u16(def_id.0);
                    }
                    _ => {}
                }
            }
        }
        if self.scratch[crate::state::SECOND_ATTACK_STATE] == 1 {
            h.write_u8(0xB4);
        }
        h.write_u8(self.piles[deck_pile(viewer)].len);
        h.write_u8(self.piles[prize_pile(viewer)].len);
        h.write_u8(self.piles[hand_pile(opp)].len);
        h.write_u8(self.observed_opponent_deck_len(spec, opp));
        h.write_u8(self.piles[prize_pile(opp)].len);
        if self.header.stadium_card != NONE_U8 {
            h.write_u8(1);
            h.write_u16(spec.def_id_of(CardId(self.header.stadium_card)).0);
            h.write_u8(Seat::from_u8(self.header.stadium_owner) as u8);
            if let Some(partner) = self.stadium_partner(spec) {
                h.write_u8(1);
                h.write_u16(partner.0);
            }
        } else {
            h.write_u8(0);
        }
        let own_revealed = match self.active_deck_search_owner(spec, viewer) {
            Some(deck_owner) => deck_pile(deck_owner),
            None => reveal_pile(self.public_look_owner(spec).unwrap_or(viewer)),
        };
        let mut defs = DefList::new();
        for (pile, mask) in [
            (hand_pile(viewer), 0),
            (discard_pile(viewer), 0),
            (lost_pile(viewer), 0),
            (own_revealed, 0),
            (hand_pile(opp), visible),
            (discard_pile(opp), 0),
            (lost_pile(opp), 0),
        ] {
            self.fill_pile_defs(spec, pile, mask, &mut defs);
            h.write_u16(defs.len() as u16);
            for d in defs.as_slice() {
                h.write_u16(d.0);
            }
        }
        let (mut energy, mut tools) = (DefList::new(), DefList::new());
        for index in 0..MAX_BOARD_SLOTS {
            let Some(s) = self.projected_slot(index, visible) else {
                h.write_u8(0);
                continue;
            };
            h.write_u8(1);
            h.write_u8(index as u8);
            if s.is_occupied() {
                h.write_u8(1);
                h.write_u16(spec.def_id_of(CardId(s.root_card)).0);
                h.write_u16(s.incarnation);
            } else {
                h.write_u8(0);
            }
            h.write_u16(s.damage);
            h.write_u8(s.special_conditions);
            h.write_u16(s.turn_entered);
            h.write_u8(s.ability_used_mask);
            for (flag, tag) in [
                (crate::state::SLOT_EFFECT_KO, 0xD9),
                (crate::state::SLOT_MOVED_TO_ACTIVE, 0xBB),
                (crate::state::SLOT_CANT_EVOLVE_THIS_TURN, 0xB5),
                (crate::state::SLOT_EVOLVED_THIS_TURN, 0xB6),
            ] {
                if s.flags & flag != 0 {
                    h.write_u8(tag);
                }
            }
            // Evolution chain in stack order (unsorted).
            h.write_u8(self.linked_cards(s.evo_head).count() as u8);
            for card in self.linked_cards(s.evo_head) {
                h.write_u16(spec.def_id_of(card).0);
            }
            energy.clear();
            tools.clear();
            for card in self.linked_cards(s.attach_head) {
                let zone = self.cards[card.0 as usize].zone;
                if zone == Zone::AttachedEnergy as u8 {
                    energy.push(spec.def_id_of(card));
                } else if zone == Zone::AttachedTool as u8 {
                    tools.push(spec.def_id_of(card));
                }
            }
            energy.sort();
            tools.sort();
            energy.hash_u8_len(&mut h);
            tools.hash_u8_len(&mut h);
        }
        let public_events = || {
            self.events
                .iter()
                .take(self.header.event_len as usize)
                .filter(|ev| matches!(ev.kind, PUB_EVENT_SEARCH_REVEAL | PUB_EVENT_MULLIGAN_REVEAL))
        };
        h.write_u16(public_events().count() as u16);
        for ev in public_events() {
            h.write_u8(if ev.kind == PUB_EVENT_SEARCH_REVEAL { 1 } else { 2 });
            h.write_u8(Seat::from_u8(ev.seat) as u8);
            h.write_u16(ev.amount);
        }
        if let Some(card) = self.held_pair_card(spec, viewer) {
            h.write_u8(0xAD);
            h.write_u16(spec.def_id_of(card).0);
        }
        if let Some(species) = self.announced_species(spec) {
            h.write_u8(0xB6);
            h.write_u16(species);
        }
        let group_rounds_left = self.is_private_group_pick().then(|| { let f=self.top_frame().unwrap(); f.flags[6]-f.flags[5] });
        let mut group_selection = DefList::new();
        for card in self.group_cards(viewer) {
            group_selection.push(spec.def_id_of(card));
        }
        group_selection.sort();
        if group_rounds_left.is_some() || !group_selection.is_empty() {
            h.write_u8(0xBE);
            h.write_u8(group_rounds_left.unwrap_or(0));
            group_selection.hash_u8_len(&mut h);
        }
        if let Some(card) = self.pending_guess_card(spec).filter(|_| self.chooser() != viewer) {
            h.write_u8(0xB7);
            h.write_u16(spec.def_id_of(card).0);
        }
        for (owner, seat) in [Seat::P0, Seat::P1].into_iter().enumerate() {
            let n = self.known_prize_positions(viewer, seat).count();
            if n > 0 {
                h.write_u8(0xAE);
                h.write_u8(owner as u8);
                h.write_u8(n as u8);
                for (pos, card) in self.known_prize_positions(viewer, seat) {
                    h.write_u8(pos);
                    h.write_u16(spec.def_id_of(card).0);
                }
            }
        }
        let mut groups = DefGroups::new();
        for (owner, seat) in [Seat::P0, Seat::P1].into_iter().enumerate() {
            self.fill_known_def_groups(spec, prize_pile(seat), seat, viewer, false, &mut groups);
            if !groups.is_empty() {
                h.write_u8(0xAF);
                h.write_u8(owner as u8);
                groups.hash_into(&mut h);
            }
        }
        // Deck knowledge sections; each omitted when empty so prior hashes are unchanged.
        let mut own_top = DefList::new();
        for card in self.known_deck_top(spec, viewer, viewer) {
            own_top.push(spec.def_id_of(card));
        }
        let mut opp_top = DefList::new();
        for card in self.known_deck_top(spec, opp, viewer) {
            opp_top.push(spec.def_id_of(card));
        }
        let mut own_multiset = DefList::new();
        if self.deck_multiset_known(viewer) {
            self.fill_pile_defs(spec, deck_pile(viewer), 0, &mut own_multiset);
        }
        let mut own_pending_top = DefList::new();
        for card in self.pending_top(spec, viewer) {
            own_pending_top.push(spec.def_id_of(card));
        }
        for (tag, section) in [(0xA7, [&own_top, &opp_top]), (0xA8, [&own_multiset, &own_pending_top])] {
            if section.iter().all(|v| v.is_empty()) {
                continue;
            }
            h.write_u8(tag);
            for list in section {
                list.hash_u8_len(&mut h);
            }
        }
        let own_bottom = &mut groups;
        self.fill_known_def_groups(spec, deck_pile(viewer), viewer, viewer, true, own_bottom);
        let mut opp_bottom = DefGroups::new();
        if !self.is_private_deck_search_in_progress(spec, opp) {
            self.fill_known_def_groups(spec, deck_pile(opp), opp, viewer, true, &mut opp_bottom);
        }
        // Reuse the pile buffers as `own_pending_bottom` / `opp_pending_bottom`.
        let (own_pending_bottom, opp_pending_bottom) = (&mut energy, &mut tools);
        own_pending_bottom.clear();
        opp_pending_bottom.clear();
        if self.phase() == Phase::AwaitChance
            && self.header.chance_kind == crate::state::ChanceKind::ShuffleHandToBottom as u8
        {
            self.fill_pile_defs(spec, crate::state::shuffle_buf_pile(viewer), 0, own_pending_bottom);
            self.fill_pile_defs(spec, crate::state::shuffle_buf_pile(opp), visible, opp_pending_bottom);
        }
        if !own_bottom.is_empty()
            || !opp_bottom.is_empty()
            || !own_pending_bottom.is_empty()
            || !opp_pending_bottom.is_empty()
        {
            h.write_u8(0xA9);
            own_bottom.hash_into(&mut h);
            opp_bottom.hash_into(&mut h);
            if !own_pending_bottom.is_empty() {
                h.write_u8(0xAB);
                own_pending_bottom.hash_u8_len(&mut h);
            }
            if !opp_pending_bottom.is_empty() {
                h.write_u8(0xAA);
                opp_pending_bottom.hash_u8_len(&mut h);
            }
        }
        hash_resolving(&mut h, self.resolving_trainer(spec));
        h.finish()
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
#[derive(Debug, Clone, PartialEq, Eq, Default)]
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
    pub evolved_this_turn: bool,
}

/// Every card identity visible to one viewer plus anonymous hidden-zone counts.
/// Hidden-order zones are sorted by `(def_id, ext_id)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VisibleCardRefs {
    pub own_selected_search_card: Option<VisibleCardRef>,
    pub own_guess_card: Option<VisibleCardRef>,
    pub group_selection: Vec<VisibleCardRef>,
    pub group_rounds_left: Option<u8>,
    pub known_prizes: [Vec<(u8, VisibleCardRef)>; 2],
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
    /// The played card can differ from the source of a nested prompt.
    pub resolving_trainer: Option<(VisibleCardRef, Seat)>,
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

struct ProjectedBoardCards<T> {
    root: Option<T>,
    evolutions: Vec<T>,
    energy: Vec<T>,
    tools: Vec<T>,
}

/// Lasting-effect kinds exposed as `PlayerView::slot_locks_and_attack_history`.
fn is_view_effect(kind: crate::state::EffectKind) -> bool {
    use crate::state::EffectKind;
    matches!(
        kind,
        EffectKind::AttackHistory
            | EffectKind::AbilityHistory
            | EffectKind::NoWeakness
            | EffectKind::IncreaseDamageTaken
            | EffectKind::PreventDamageAndEffectsFromFilter
    )
}

/// Fixed-capacity `CardDefId` list (one pile's worth) for heap-free hashing.
struct DefList {
    defs: [CardDefId; crate::MAX_CARDS],
    len: usize,
}

impl DefList {
    fn new() -> Self {
        Self { defs: [CardDefId(0); crate::MAX_CARDS], len: 0 }
    }

    fn clear(&mut self) {
        self.len = 0;
    }

    fn push(&mut self, id: CardDefId) {
        self.defs[self.len] = id;
        self.len += 1;
    }

    fn sort(&mut self) {
        self.defs[..self.len].sort_unstable();
    }

    fn as_slice(&self) -> &[CardDefId] {
        &self.defs[..self.len]
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Hash as a `u8` length followed by each id.
    fn hash_u8_len(&self, h: &mut FnvHasher) {
        h.write_u8(self.len as u8);
        for d in self.as_slice() {
            h.write_u16(d.0);
        }
    }
}

/// Heap-free `Vec<KnownCardGroup<CardDefId>>`: `(pos, span, start, end)` into `defs`.
struct DefGroups {
    meta: [(u8, u8, u8, u8); crate::MAX_CARDS],
    len: usize,
    defs: DefList,
}

impl DefGroups {
    fn new() -> Self {
        Self { meta: [(0, 0, 0, 0); crate::MAX_CARDS], len: 0, defs: DefList::new() }
    }

    fn push(&mut self, pos: u8, span: u8, members: impl Iterator<Item = CardDefId>) {
        let start = self.defs.len;
        for id in members {
            self.defs.push(id);
        }
        self.defs.defs[start..self.defs.len].sort_unstable();
        self.meta[self.len] = (pos, span, start as u8, self.defs.len as u8);
        self.len += 1;
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn clear(&mut self) {
        self.len = 0;
        self.defs.clear();
    }

    /// Hash exactly as `PlayerView::infoset_hash` hashes a group list.
    fn hash_into(&self, h: &mut FnvHasher) {
        h.write_u8(self.len as u8);
        for &(pos, span, start, end) in &self.meta[..self.len] {
            h.write_u8(pos);
            h.write_u8(span);
            let defs = &self.defs.defs[usize::from(start)..usize::from(end)];
            h.write_u8(defs.len() as u8);
            for d in defs {
                h.write_u16(d.0);
            }
        }
    }
}

impl MatchState {
    /// Public header of occupied board slot `index` for a viewer with reveal mask
    /// `visible`; a face-down setup placement exposes only occupancy (default slot).
    fn projected_slot(&self, index: usize, visible: u8) -> Option<InPlay16> {
        let slot = self.board[index];
        if !slot.is_occupied() {
            return None;
        }
        Some(if self.cards[slot.root_card as usize].reveal_mask & visible == 0 {
            InPlay16::default()
        } else {
            slot
        })
    }

    fn project_board<T: Ord, Slot>(
        &self,
        viewer_bit: u8,
        card_ref: impl Fn(CardId) -> T,
        slot_view: impl Fn(u8, InPlay16, ProjectedBoardCards<T>) -> Slot,
    ) -> [Option<Slot>; MAX_BOARD_SLOTS] {
        core::array::from_fn(|index| {
            let slot = self.projected_slot(index, REVEAL_PUBLIC | viewer_bit)?;
            let mut cards = ProjectedBoardCards {
                root: slot.is_occupied().then(|| card_ref(CardId(slot.root_card))),
                evolutions: self.linked_cards(slot.evo_head).map(&card_ref).collect(),
                energy: Vec::new(),
                tools: Vec::new(),
            };
            for card in self.linked_cards(slot.attach_head) {
                let zone = self.cards[card.0 as usize].zone;
                if zone == Zone::AttachedEnergy as u8 {
                    cards.energy.push(card_ref(card));
                } else if zone == Zone::AttachedTool as u8 {
                    cards.tools.push(card_ref(card));
                }
            }
            cards.energy.sort_unstable();
            cards.tools.sort_unstable();
            Some(slot_view(index as u8, slot, cards))
        })
    }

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
        let mut out = VisibleCardRefs::default();
        self.fill_visible_card_refs(spec, viewer, deck_ext_ids, true, &mut out);
        out
    }

    /// `visible_card_refs` into a caller-owned `out`, reusing every `Vec` allocation it
    /// already holds. With `include_deck_multiset == false`, `own_deck_known_multiset` is
    /// left empty instead of walking and sorting the viewer's deck.
    pub fn fill_visible_card_refs(
        &self,
        spec: &MatchSpec,
        viewer: Seat,
        deck_ext_ids: &[i32; crate::MAX_CARDS],
        include_deck_multiset: bool,
        out: &mut VisibleCardRefs,
    ) {
        let opp = viewer.opponent();
        let visible = REVEAL_PUBLIC | reveal_bit_for(viewer);
        let card_ref = |cur: u8| VisibleCardRef {
            def_id: spec.def_id_of(CardId(cur)),
            ext_id: deck_ext_ids[cur as usize],
        };
        let fill_pile = |pile: usize, only_revealed: bool, dst: &mut Vec<VisibleCardRef>| {
            dst.clear();
            for card in self.pile_cards(pile) {
                if !only_revealed || self.cards[card.0 as usize].reveal_mask & visible != 0 {
                    dst.push(card_ref(card.0));
                }
            }
            dst.sort_unstable();
        };

        let revealed_deck_owner = self.active_deck_search_owner(spec, viewer);
        let revealed_pile = match revealed_deck_owner {
            Some(deck_owner) => deck_pile(deck_owner),
            None => reveal_pile(self.public_look_owner(spec).unwrap_or(viewer)),
        };
        fill_pile(revealed_pile, false, &mut out.own_revealed);
        out.resolving_trainer = self
            .resolving_card()
            .map(|(id, seat)| (card_ref(id.0), seat));
        out.prompt_effect_source = self
            .prompt_effect_source()
            .filter(|c| self.cards[c.0 as usize].reveal_mask & visible != 0)
            .map(|c| card_ref(c.0));

        for (index, dst) in out.board.iter_mut().enumerate() {
            let Some(s) = self.projected_slot(index, visible) else {
                *dst = None;
                continue;
            };
            let b = dst.get_or_insert_with(VisibleBoardSlotRefs::default);
            b.slot = index as u8;
            b.incarnation = s.is_occupied().then_some(IncarnationId(s.incarnation));
            b.root = s.is_occupied().then(|| card_ref(s.root_card));
            b.under_evolutions.clear();
            b.under_evolutions.extend(self.linked_cards(s.evo_head).map(|c| card_ref(c.0)));
            b.attached_energy.clear();
            b.attached_tools.clear();
            for card in self.linked_cards(s.attach_head) {
                let zone = self.cards[card.0 as usize].zone;
                if zone == Zone::AttachedEnergy as u8 {
                    b.attached_energy.push(card_ref(card.0));
                } else if zone == Zone::AttachedTool as u8 {
                    b.attached_tools.push(card_ref(card.0));
                }
            }
            b.attached_energy.sort_unstable();
            b.attached_tools.sort_unstable();
            b.damage = s.damage;
            b.special_conditions = s.special_conditions;
            b.turn_entered = s.turn_entered;
            b.ability_used_mask = s.ability_used_mask;
            b.pending_effect_ko = s.flags & crate::state::SLOT_EFFECT_KO != 0;
            b.moved_to_active_this_turn = s.flags & crate::state::SLOT_MOVED_TO_ACTIVE != 0;
            b.cant_evolve_this_turn = s.flags & crate::state::SLOT_CANT_EVOLVE_THIS_TURN != 0;
            b.evolved_this_turn = s.flags & crate::state::SLOT_EVOLVED_THIS_TURN != 0;
        }

        out.stadium = (self.header.stadium_card != NONE_U8).then(|| {
            (
                card_ref(self.header.stadium_card),
                Seat::from_u8(self.header.stadium_owner),
            )
        });
        out.stadium_partner = (self.header.stadium_card != NONE_U8)
            .then(|| self.cards[self.header.stadium_card as usize].next)
            .filter(|&next| next != NONE_U8)
            .map(card_ref);

        out.own_guess_card = self.pending_guess_card(spec).filter(|_| self.chooser() != viewer).map(|c| card_ref(c.0));
        out.own_selected_search_card = self.held_pair_card(spec, viewer).map(|c| card_ref(c.0));
        out.group_rounds_left = self.is_private_group_pick().then(|| { let f=self.top_frame().unwrap(); f.flags[6]-f.flags[5] });
        out.group_selection.clear();
        out.group_selection.extend(self.group_cards(viewer).map(|c| card_ref(c.0)));
        out.group_selection.sort_unstable();
        for (seat, groups) in [Seat::P0, Seat::P1].into_iter().zip(&mut out.known_prize_groups) {
            self.fill_known_order_groups(prize_pile(seat), seat, viewer, false, |c| card_ref(c.0), groups);
        }
        for (seat, prizes) in [Seat::P0, Seat::P1].into_iter().zip(&mut out.known_prizes) {
            prizes.clear();
            prizes.extend(self.known_prize_positions(viewer, seat).map(|(pos, card)| (pos, card_ref(card.0))));
        }
        fill_pile(hand_pile(viewer), false, &mut out.own_hand);
        fill_pile(discard_pile(viewer), false, &mut out.own_discard);
        fill_pile(discard_pile(opp), false, &mut out.opp_discard);
        fill_pile(lost_pile(viewer), false, &mut out.own_lost);
        fill_pile(lost_pile(opp), false, &mut out.opp_lost);
        fill_pile(hand_pile(opp), true, &mut out.opp_revealed_hand);
        out.revealed_deck_owner = revealed_deck_owner.or_else(|| self.public_look_owner(spec));
        out.own_deck_len = self.piles[deck_pile(viewer)].len;
        out.own_prizes_len = self.piles[prize_pile(viewer)].len;
        out.opp_hand_len = self.piles[hand_pile(opp)].len;
        out.opp_deck_len = self.observed_opponent_deck_len(spec, opp);
        out.opp_prizes_len = self.piles[prize_pile(opp)].len;
        out.own_deck_known_top.clear();
        out.own_deck_known_top.extend(self.known_deck_top(spec, viewer, viewer).map(|c| card_ref(c.0)));
        out.opp_deck_known_top.clear();
        out.opp_deck_known_top.extend(self.known_deck_top(spec, opp, viewer).map(|c| card_ref(c.0)));
        out.own_pending_top.clear();
        out.own_pending_top.extend(self.pending_top(spec, viewer).map(|c| card_ref(c.0)));
        if include_deck_multiset && self.deck_multiset_known(viewer) {
            fill_pile(deck_pile(viewer), false, &mut out.own_deck_known_multiset);
        } else {
            out.own_deck_known_multiset.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::spec::{AttackEffect, CardDef, CardFilter, Element, EnergyCost, FormatConfig, SimpleEffect, TrainerKind};
    use crate::test_support::{attack, trainer};
    use crate::*;

    #[test]
    fn streamed_infoset_hash_and_reused_visible_refs_match_view() {
        let (mon, fuel, finder) = (CardDefId(0), CardDefId(1), CardDefId(2));
        let defs = vec![
            CardDef {
                attacks: [Some(attack(EnergyCost::FREE, 20, AttackEffect::CoinFlipBonusDamage { bonus_damage: 20 })), None],
                ..CardDef::basic_creature(mon, 0, Element::Colorless, 60)
            },
            CardDef::basic_energy(fuel, 1, Element::Fire),
            CardDef {
                trainer_effect: Some(SimpleEffect::SearchDeckToHand {
                    filter: CardFilter::BasicEnergy, min_count: 0, max_count: 1, reveal_public: true,
                }),
                ..trainer(finder, 2, TrainerKind::Item)
            },
        ];
        let deck: Vec<_> = [(mon, 8), (fuel, 8), (finder, 4)].into_iter().flat_map(|(d, n)| std::iter::repeat_n(d, n)).collect();
        let format = FormatConfig { deck_size_per_seat: 20, opening_hand_size: 5, prizes_per_seat: 2, bench_limit: 3, turn_limit: 16, ..FormatConfig::STANDARD_2026_02 };
        let spec = MatchSpec::new(format, defs, &deck, &deck).unwrap();
        let ext: [i32; MAX_CARDS] = std::array::from_fn(|i| i as i32 * 3 + 1);
        let (mut legal, mut refs) = (ActionList::new(), VisibleCardRefs::default());
        for episode in 0..8 {
            let mut st = MatchState::new_initial(&spec, 5, episode, Seat::P0);
            let mut step = st.advance(&spec);
            for pick in 0u64.. {
                for viewer in [Seat::P0, Seat::P1] {
                    assert_eq!(st.infoset_hash(&spec, viewer), st.player_view(&spec, viewer).infoset_hash());
                    st.fill_visible_card_refs(&spec, viewer, &ext, true, &mut refs);
                    assert_eq!(refs, st.visible_card_refs(&spec, viewer, &ext));
                }
                step = match step {
                    StepOutcome::Terminal { .. } => break,
                    StepOutcome::Chance { .. } => st.sample_verified_chance(&spec).1,
                    StepOutcome::Decision { .. } => {
                        st.fill_legal_actions(&spec, &mut legal);
                        st.apply_verified_action(&spec, legal.as_slice()[pick as usize * 7 % legal.len()])
                    }
                };
            }
        }
    }
}
