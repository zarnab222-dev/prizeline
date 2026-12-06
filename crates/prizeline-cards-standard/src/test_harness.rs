//! Shared test harness for Standard card behavior and provenance tests.
//!
//! Avoids duplicating `Position` / `Game` setup boilerplate across card shards.
//! Prefer `by_printing(set, num)` whenever a card name has multiple printings.

#![allow(dead_code)]

use crate::{
    CardVerificationStatus, PrintingAlias, PrintingId, StandardCardEntry,
    compile_standard_card_pool, resolve_printing, worlds_2026::card_def_id,
};
use prizeline_core::{
    Action, CardDefId, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, Phase, PlayerView,
    Seat, SettledBoardSlot, SettledMainSnapshot, active_slot,
};

pub const OPP: usize = active_slot(Seat::P1);
pub const STADIUM_ACTION: Action = Action::UseAbility { slot: u8::MAX };
pub type Card = (CardDefId, i32);

pub fn card(name: &str) -> Card {
    (
        card_def_id(name).unwrap_or_else(|| panic!("missing fixture card {name}")),
        0,
    )
}

pub fn by_printing(set: &str, number: &str) -> Card {
    let idx = resolve_printing(&PrintingId::new(set, number))
        .unwrap_or_else(|| panic!("missing fixture printing {set}-{number}"));
    (CardDefId(idx as u16), 0)
}

pub fn slot<'a>(name: &str, energies: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        root: Some(card(name)),
        attached_energy: energies,
        turn_entered: 1,
        ..Default::default()
    }
}

pub fn slot_card<'a>(root: Card, energies: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        root: Some(root),
        attached_energy: energies,
        turn_entered: 1,
        ..Default::default()
    }
}

pub fn play(name: &str) -> Action {
    Action::PlayTrainer {
        def_id: card(name).0,
    }
}

pub fn play_card(c: Card) -> Action {
    Action::PlayTrainer { def_id: c.0 }
}

pub fn choose(name: &str) -> Action {
    Action::ChooseCardDef {
        def_id: card(name).0,
    }
}

pub fn choose_card(c: Card) -> Action {
    Action::ChooseCardDef { def_id: c.0 }
}

/// Assert every entry in a shard is `Verified`, resolves by printing, cites its
/// Limitless printing URL, and every alias resolves to its canonical entry.
pub fn assert_shard_verified(entries: &[StandardCardEntry], aliases: &[PrintingAlias]) {
    let pool = compile_standard_card_pool().unwrap();
    for entry in entries {
        let idx = resolve_printing(&PrintingId::new(
            entry.canonical_set,
            entry.canonical_number,
        ))
        .unwrap_or_else(|| {
            panic!(
                "missing canonical printing {}-{}",
                entry.canonical_set, entry.canonical_number
            )
        });
        assert_eq!(pool.card_defs[idx].id, CardDefId(idx as u16));
        assert_eq!(entry.provenance.status, CardVerificationStatus::Verified);
        assert!(
            entry.provenance.ruling.source.contains(&format!(
                "{}/{}",
                entry.canonical_set, entry.canonical_number
            )),
            "citation {:?} must reference {}/{}",
            entry.provenance.ruling.source,
            entry.canonical_set,
            entry.canonical_number
        );
        assert!(!entry.provenance.ruling.note.trim().is_empty());
        assert!(!pool.card_text[idx].trim().is_empty());
    }
    for a in aliases {
        let from = resolve_printing(&PrintingId::new(a.set, a.number))
            .unwrap_or_else(|| panic!("alias {}-{} did not resolve", a.set, a.number));
        let to = resolve_printing(&PrintingId::new(a.canonical_set, a.canonical_number))
            .unwrap_or_else(|| {
                panic!(
                    "alias target {}-{} did not resolve",
                    a.canonical_set, a.canonical_number
                )
            });
        assert_eq!(from, to, "alias {}-{} target mismatch", a.set, a.number);
    }
}

pub struct Position<'a> {
    pub board: [SettledBoardSlot<'a>; MAX_BOARD_SLOTS],
    pub hand: [Vec<Card>; 2],
    pub deck: [Vec<Card>; 2],
    pub discard: [Vec<Card>; 2],
    pub prizes: [Vec<Card>; 2],
    pub stadium: Option<(Card, Seat)>,
    pub turn: u16,
    pub flags: [u8; 2],
    pub bench_limit: [u8; 2],
}

impl<'a> Position<'a> {
    pub fn new(active: Card, opponent: Card) -> Self {
        let mut board = [SettledBoardSlot::default(); MAX_BOARD_SLOTS];
        board[0] = slot_card(active, &[]);
        board[OPP] = slot_card(opponent, &[]);
        let filler = card("Psychic Energy");
        Self {
            board,
            hand: [vec![], vec![]],
            deck: [vec![filler; 5], vec![filler; 5]],
            discard: [vec![], vec![]],
            prizes: [vec![filler; 2], vec![filler; 2]],
            stadium: None,
            turn: 3,
            flags: [0; 2],
            bench_limit: [5; 2],
        }
    }

    pub fn game(&self) -> Game {
        let pool = compile_standard_card_pool().unwrap();
        let format = FormatConfig::STANDARD_2026_02;
        let filler = card("Psychic Energy");
        let mut discard = self.discard.clone();
        let decks: [Vec<CardDefId>; 2] = std::array::from_fn(|i| {
            let slots = &self.board[i * OPP..(i + 1) * OPP];
            let mut cards: Vec<Card> = slots
                .iter()
                .flat_map(|s| {
                    s.root
                        .iter()
                        .chain(s.under_evolutions)
                        .chain(s.attached_energy)
                        .chain(s.attached_tools)
                })
                .copied()
                .collect();
            cards.extend(&self.hand[i]);
            cards.extend(&self.deck[i]);
            cards.extend(&self.prizes[i]);
            if let Some((st, owner)) = self.stadium
                && owner as usize == i
            {
                cards.push(st);
            }
            discard[i].resize(format.deck_size_per_seat as usize - cards.len(), filler);
            cards.extend(&discard[i]);
            cards.into_iter().map(|c| c.0).collect()
        });
        let spec = MatchSpec::with_programs(
            format,
            pool.card_defs,
            pool.programs,
            &decks[0],
            &decks[1],
        )
        .unwrap();
        let snapshot = SettledMainSnapshot {
            run_seed: 19,
            episode_id: 0,
            turn: self.turn,
            first_seat: Seat::P0,
            active_seat: Seat::P0,
            flags: self.flags,
            bench_limit: self.bench_limit,
            ability_group_used: [0; 2],
            effects: &[],
            stadium: self.stadium.map(|(c, owner)| (c.0, c.1, owner)),
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &self.board,
            hand: [&self.hand[0], &self.hand[1]],
            discard: [&discard[0], &discard[1]],
            lost: [&[]; 2],
            deck: [&self.deck[0], &self.deck[1]],
            prizes: [&self.prizes[0], &self.prizes[1]],
        };
        let (state, _) = MatchState::from_settled_main_snapshot(&spec, &snapshot).unwrap();
        Game { state, spec }
    }
}

pub struct Game {
    pub state: MatchState,
    pub spec: MatchSpec,
}

impl Game {
    pub fn act(&mut self, action: Action) {
        self.state.apply_action(&self.spec, action).unwrap();
        self.state.verify_invariants().unwrap();
    }

    pub fn chance(&mut self, outcome: u16) {
        assert_eq!(self.state.phase(), Phase::AwaitChance);
        self.state.apply_chance(&self.spec, outcome).unwrap();
        self.state.verify_invariants().unwrap();
    }

    pub fn shuffle(&mut self) {
        self.chance(0);
    }

    pub fn view(&self) -> PlayerView {
        self.state.player_view(&self.spec, Seat::P0)
    }

    pub fn opp_view(&self) -> PlayerView {
        self.state.player_view(&self.spec, Seat::P1)
    }

    pub fn legal(&self, action: Action) -> bool {
        self.state.legal_actions(&self.spec).contains(&action)
    }

    pub fn damage(&self, slot: usize) -> u16 {
        self.view().board[slot].as_ref().unwrap().damage
    }
}
