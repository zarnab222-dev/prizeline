//! Settled-position fixtures (`Position` → `Game`) and card lookups for the Standard
//! behavior suites. Use `printed("SET NUM")` when a card name has several printings.

use crate::{compile_standard_card_pool, worlds_2026::card_def_id};
use prizeline_core::{
    CardDef, FormatConfig, MAX_BOARD_SLOTS, MatchSpec, MatchState, PlayerView, SettledMainSnapshot,
    SimulationVersion,
};

pub const OPP: usize = active_slot(Seat::P1);
pub const OWN_BENCH: usize = active_slot(Seat::P0) + 1;
pub const OPP_BENCH: usize = OPP + 1;
pub const ATTACK_0: Action = Action::Attack { attack_idx: 0 };
pub const ATTACK_1: Action = Action::Attack { attack_idx: 1 };
pub const STADIUM_ACTION: Action = Action::UseAbility { slot: u8::MAX };
pub const HEADS: u16 = 1;
pub const TAILS: u16 = 0;
pub type Card = (CardDefId, i32);
pub type Board<'a> = [SettledBoardSlot<'a>; MAX_BOARD_SLOTS];

pub use crate::{PrintingId, lookup_card, parse_and_validate_standard_deck, resolve_printing};
pub use prizeline_core::{
    Action, BoardSlotView, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISONED,
    CardDefId, EffectKind, Element, Phase, PromptKind, Seat, SettledBoardSlot, SettledEffect,
    SettledMainHistory, StepOutcome, active_slot,
};

pub fn id(name: &str) -> CardDefId {
    card(name).0
}

pub fn card(name: &str) -> Card {
    (
        card_def_id(name).unwrap_or_else(|| panic!("missing fixture card {name}")),
        0,
    )
}

pub fn cards(names: &[&str]) -> Vec<Card> {
    names.iter().map(|n| card(n)).collect()
}

pub fn pid(set: &str, number: &str) -> CardDefId {
    by_printing(set, number).0
}

pub fn by_printing(set: &str, number: &str) -> Card {
    let idx = resolve_printing(&PrintingId::new(set, number))
        .unwrap_or_else(|| panic!("missing fixture printing {set}-{number}"));
    (CardDefId(idx as u16), 0)
}

/// Sorted defs of `names` (multiset compare against sorted zone contents).
pub fn ids(names: &[&str]) -> Vec<CardDefId> {
    sorted(names.iter().map(|n| id(n)).collect())
}

/// `names` as a `'static` card list; test fixtures only, so the leak is harmless.
pub fn leak(names: &[&str]) -> &'static [Card] {
    Box::leak(cards(names).into_boxed_slice())
}

/// `name` in play since turn 1 with Energy `energy` (by name) attached.
pub fn mon(name: &str, energy: &[&str]) -> SettledBoardSlot<'static> {
    slot_card(card(name), leak(energy))
}

/// Card for printing `"SET NUM"` (for names with several distinct printings).
pub fn printed(printing: &str) -> Card {
    let (set, number) = printing.split_once(' ').expect("\"SET NUM\"");
    by_printing(set, number)
}

/// `mon` for printing `"SET NUM"`.
pub fn pmon(printing: &str, energy: &[&str]) -> SettledBoardSlot<'static> {
    slot_card(printed(printing), leak(energy))
}

/// Compiled def of `name`.
pub fn def_of(name: &str) -> CardDef {
    compile_standard_card_pool().unwrap().card_defs[id(name).0 as usize]
}

pub fn def_of_printing(set: &str, number: &str) -> CardDef {
    compile_standard_card_pool().unwrap().card_defs[pid(set, number).0 as usize]
}

/// Lasting effect `kind` on `seat` (bound to `slot` when set) through turn 10.
pub fn effect(kind: EffectKind, seat: Seat, slot: Option<usize>, param: u16) -> SettledEffect {
    SettledEffect {
        kind,
        subject_seat: seat,
        subject_slot: slot.map(|s| s as u8),
        expiry_turn: 10,
        expiry_phase: Phase::TurnStartDraw,
        param,
        extra: 0,
        flags: 0,
        source_slot: None,
    }
}

/// Fixture edits for a board slot.
pub trait SlotExt: Sized {
    fn tools(self, names: &[&str]) -> Self;
    fn under(self, names: &[&str]) -> Self;
    fn under_card(self, card: Card) -> Self;
    /// Evolution stack by printing, most recent first.
    fn under_printings<const N: usize>(self, printings: [&str; N]) -> Self;
    fn dmg(self, damage: u16) -> Self;
    fn entered(self, turn: u16) -> Self;
    fn cond(self, conditions: u8) -> Self;
}

impl SlotExt for SettledBoardSlot<'static> {
    fn tools(mut self, names: &[&str]) -> Self {
        self.attached_tools = leak(names);
        self
    }
    fn under(mut self, names: &[&str]) -> Self {
        self.under_evolutions = leak(names);
        self
    }
    fn under_card(mut self, card: Card) -> Self {
        self.under_evolutions = Box::leak(Box::new([card]));
        self
    }
    fn under_printings<const N: usize>(mut self, printings: [&str; N]) -> Self {
        self.under_evolutions = Box::leak(Box::new(printings.map(printed)));
        self
    }
    fn dmg(mut self, damage: u16) -> Self {
        self.damage = damage;
        self
    }
    fn entered(mut self, turn: u16) -> Self {
        self.turn_entered = turn;
        self
    }
    fn cond(mut self, conditions: u8) -> Self {
        self.special_conditions = conditions;
        self
    }
}

pub fn attach(name: &str, slot: usize) -> Action {
    Action::AttachEnergy {
        def_id: id(name),
        slot: slot as u8,
    }
}

pub fn tool(name: &str, slot: usize) -> Action {
    Action::AttachTool {
        def_id: id(name),
        slot: slot as u8,
    }
}

pub fn evolve(name: &str, slot: usize) -> Action {
    Action::Evolve {
        def_id: id(name),
        slot: slot as u8,
    }
}

pub fn evolve_def(def_id: CardDefId, slot: usize) -> Action {
    Action::Evolve {
        def_id,
        slot: slot as u8,
    }
}

pub fn bench(name: &str) -> Action {
    Action::PlayBasicToBench { def_id: id(name) }
}

pub fn ability(slot: usize) -> Action {
    Action::UseAbility { slot: slot as u8 }
}

pub fn retreat(slot: usize) -> Action {
    Action::Retreat {
        bench_slot: slot as u8,
    }
}

pub fn count(count: u8) -> Action {
    Action::ChooseCount { count }
}

pub fn sorted<T: Ord>(mut v: Vec<T>) -> Vec<T> {
    v.sort();
    v
}

pub fn slot_card<'a>(root: Card, energies: &'a [Card]) -> SettledBoardSlot<'a> {
    SettledBoardSlot {
        root: Some(root),
        attached_energy: energies,
        turn_entered: 1,
        ..Default::default()
    }
}

pub fn empty_board() -> Board<'static> {
    [SettledBoardSlot::default(); MAX_BOARD_SLOTS]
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

pub fn choose_def(def_id: CardDefId) -> Action {
    Action::ChooseCardDef { def_id }
}

pub fn target(slot: usize) -> Action {
    Action::ChooseSlot { slot: slot as u8 }
}

/// Zone that absorbs filler cards so each seat's list reaches the format deck size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pad {
    /// Appended below the listed deck cards.
    Deck,
    Discard,
    Lost,
}

/// Settled Main-phase fixture for P0. Every zone is listed top-first and `pad` receives
/// filler copies (`filler`, or `opp_filler` for P1 when set) until each seat holds exactly
/// the format deck size.
pub struct Position<'a> {
    pub board: Board<'a>,
    pub hand: [Vec<Card>; 2],
    pub deck: [Vec<Card>; 2],
    pub discard: [Vec<Card>; 2],
    pub lost: [Vec<Card>; 2],
    pub prizes: [Vec<Card>; 2],
    pub stadium: Option<(Card, Seat)>,
    pub turn: u16,
    pub first_seat: Seat,
    pub flags: [u8; 2],
    pub bench_limit: [u8; 2],
    pub effects: Vec<SettledEffect>,
    /// Non-default history builds through `from_settled_main_snapshot_with_history`.
    pub history: SettledMainHistory,
    pub run_seed: u64,
    pub filler: Card,
    pub opp_filler: Option<Card>,
    pub pad: Pad,
    /// Edits the compiled card defs before the spec is built (rules-probe fixtures).
    pub patch_defs: Option<fn(&mut [CardDef])>,
}

impl<'a> Position<'a> {
    /// Turn-3 board with six Psychic Energy prizes per seat and decks padded with Psychic Energy.
    pub fn on(board: Board<'a>) -> Self {
        let filler = card("Psychic Energy");
        Self {
            board,
            hand: [vec![], vec![]],
            deck: [vec![], vec![]],
            discard: [vec![], vec![]],
            lost: [vec![], vec![]],
            prizes: [vec![filler; 6], vec![filler; 6]],
            stadium: None,
            turn: 3,
            first_seat: Seat::P0,
            flags: [0; 2],
            bench_limit: [5; 2],
            effects: vec![],
            history: SettledMainHistory::default(),
            run_seed: 0,
            filler,
            opp_filler: None,
            pad: Pad::Deck,
            patch_defs: None,
        }
    }

    /// `on` an otherwise empty board with the two given Actives.
    pub fn vs(active: SettledBoardSlot<'a>, opponent: SettledBoardSlot<'a>) -> Self {
        let mut board = empty_board();
        board[0] = active;
        board[OPP] = opponent;
        Self::on(board)
    }

    /// `new` by card names.
    pub fn duel(active: &str, opponent: &str) -> Self {
        Self::new(card(active), card(opponent))
    }

    pub fn new(active: Card, opponent: Card) -> Self {
        let mut board = empty_board();
        board[0] = slot_card(active, &[]);
        board[OPP] = slot_card(opponent, &[]);
        let filler = card("Psychic Energy");
        Self {
            deck: [vec![filler; 5], vec![filler; 5]],
            prizes: [vec![filler; 2], vec![filler; 2]],
            run_seed: 19,
            pad: Pad::Discard,
            ..Self::on(board)
        }
    }

    pub fn game(&self) -> Game {
        self.game_with_version(SimulationVersion::Legacy)
    }

    pub fn game_with_version(&self, version: SimulationVersion) -> Game {
        let mut pool = compile_standard_card_pool().unwrap();
        if let Some(patch) = self.patch_defs {
            patch(&mut pool.card_defs);
        }
        let format = FormatConfig::STANDARD_2026_02;
        let mut deck = self.deck.clone();
        let mut discard = self.discard.clone();
        let mut lost = self.lost.clone();
        let decks: [Vec<CardDefId>; 2] = std::array::from_fn(|i| {
            let slots = &self.board[i * OPP..(i + 1) * OPP];
            let in_play: Vec<Card> = slots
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
            let stadium = self
                .stadium
                .filter(|&(_, owner)| owner as usize == i)
                .map(|(c, _)| c);
            let listed = in_play.len()
                + self.hand[i].len()
                + deck[i].len()
                + self.prizes[i].len()
                + usize::from(stadium.is_some())
                + discard[i].len()
                + lost[i].len();
            let pad = match self.pad {
                Pad::Deck => &mut deck[i],
                Pad::Discard => &mut discard[i],
                Pad::Lost => &mut lost[i],
            };
            let filler = match (i, self.opp_filler) {
                (1, Some(opp)) => opp,
                _ => self.filler,
            };
            pad.resize(
                pad.len() + format.deck_size_per_seat as usize - listed,
                filler,
            );
            in_play
                .iter()
                .chain(&self.hand[i])
                .chain(&deck[i])
                .chain(&self.prizes[i])
                .chain(&stadium)
                .chain(&discard[i])
                .chain(&lost[i])
                .map(|c| c.0)
                .collect()
        });
        let spec = MatchSpec::with_predicates(
            format,
            pool.card_defs,
            pool.programs,
            pool.predicates,
            &decks[0],
            &decks[1],
        )
        .unwrap();
        let spec = version.configure(spec);
        let snapshot = SettledMainSnapshot {
            run_seed: self.run_seed,
            episode_id: 0,
            turn: self.turn,
            first_seat: self.first_seat,
            active_seat: Seat::P0,
            flags: self.flags,
            bench_limit: self.bench_limit,
            ability_group_used: [0; 2],
            effects: &self.effects,
            stadium: self.stadium.map(|(c, owner)| (c.0, c.1, owner)),
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &self.board,
            hand: [&self.hand[0], &self.hand[1]],
            discard: [&discard[0], &discard[1]],
            lost: [&lost[0], &lost[1]],
            deck: [&deck[0], &deck[1]],
            prizes: [&self.prizes[0], &self.prizes[1]],
        };
        let (state, _) = if self.history == SettledMainHistory::default() {
            MatchState::from_settled_main_snapshot(&spec, &snapshot)
        } else {
            MatchState::from_settled_main_snapshot_with_history(&spec, &snapshot, self.history)
        }
        .unwrap();
        state.verify_invariants().unwrap();
        Game { state, spec }
    }
}

pub struct Game {
    pub state: MatchState,
    pub spec: MatchSpec,
}

impl Game {
    pub fn act(&mut self, action: Action) -> StepOutcome {
        let legal = self.legal_actions();
        let outcome = self
            .state
            .apply_action(&self.spec, action)
            .unwrap_or_else(|err| panic!("{action:?}: {err:?}; legal: {legal:?}"));
        self.state.verify_invariants().unwrap();
        outcome
    }

    /// `act` after asserting P1 is the deciding seat.
    pub fn act_p1(&mut self, action: Action) -> StepOutcome {
        assert_eq!(self.state.chooser(), Seat::P1);
        self.act(action)
    }

    pub fn chance(&mut self, outcome: u16) {
        assert_eq!(self.state.phase(), Phase::AwaitChance);
        self.state.apply_chance(&self.spec, outcome).unwrap();
        self.state.verify_invariants().unwrap();
    }

    pub fn shuffle(&mut self) {
        self.chance(0);
    }

    pub fn flip(&mut self, heads: bool) {
        self.chance(u16::from(heads));
    }

    /// Resolve every pending chance node with outcome 0 (deck shuffles); returns how many.
    pub fn settle(&mut self) -> usize {
        let mut n = 0;
        while self.state.phase() == Phase::AwaitChance {
            self.chance(0);
            n += 1;
        }
        n
    }

    /// Resolve every pending chance node: single-outcome nodes (shuffles) take outcome 0,
    /// two-outcome coin flips consume `coins` in order. Returns how many shuffles ran.
    pub fn resolve(&mut self, coins: &[u16]) -> usize {
        let mut coins = coins.iter().copied();
        let mut shuffles = 0;
        while self.state.phase() == Phase::AwaitChance {
            let is_coin = self.state.snapshot().apply_chance(&self.spec, 1).is_ok();
            let outcome = if is_coin {
                coins.next().expect("unexpected coin flip")
            } else {
                shuffles += 1;
                0
            };
            self.chance(outcome);
        }
        assert_eq!(coins.next(), None, "unused coin outcomes");
        shuffles
    }

    pub fn fork(&self) -> Self {
        Self {
            spec: self.spec.clone(),
            state: self.state.snapshot(),
        }
    }

    pub fn view(&self) -> PlayerView {
        self.state.player_view(&self.spec, Seat::P0)
    }

    pub fn opp_view(&self) -> PlayerView {
        self.state.player_view(&self.spec, Seat::P1)
    }

    /// Legal actions of whichever seat currently decides.
    pub fn legal_actions(&self) -> Vec<Action> {
        self.state.legal_actions(&self.spec).as_slice().to_vec()
    }

    pub fn legal(&self, action: Action) -> bool {
        self.state.legal_actions(&self.spec).contains(&action)
    }

    pub fn slot(&self, slot: usize) -> BoardSlotView {
        self.view().board[slot].clone().expect("occupied slot")
    }

    /// Root card of `slot`, or `None` when it is empty.
    pub fn slot_def(&self, slot: usize) -> Option<CardDefId> {
        self.view().board[slot].as_ref().and_then(|s| s.root_def)
    }

    pub fn damage(&self, slot: usize) -> u16 {
        self.slot(slot).damage
    }

    /// Sorted defs of the Energy attached to an occupied `slot`.
    pub fn energy(&self, slot: usize) -> Vec<CardDefId> {
        sorted(self.slot(slot).attached_energy)
    }

    pub fn hand(&self) -> Vec<CardDefId> {
        self.view().own_hand
    }

    pub fn discard(&self) -> Vec<CardDefId> {
        self.view().own_discard
    }

    pub fn deck_len(&self) -> u8 {
        self.view().own_deck_len
    }

    /// Sorted defs offered by the open `ChooseCardDef` prompt.
    pub fn choices(&self) -> Vec<CardDefId> {
        sorted(
            self.legal_actions()
                .into_iter()
                .filter_map(|a| match a {
                    Action::ChooseCardDef { def_id } => Some(def_id),
                    _ => None,
                })
                .collect(),
        )
    }

    /// Sorted slots offered by the open `ChooseSlot` prompt.
    pub fn slot_choices(&self) -> Vec<usize> {
        sorted(
            self.legal_actions()
                .into_iter()
                .filter_map(|a| match a {
                    Action::ChooseSlot { slot } => Some(usize::from(slot)),
                    _ => None,
                })
                .collect(),
        )
    }

    /// Defs P0 publicly revealed by searches, in event order.
    pub fn revealed(&self) -> Vec<CardDefId> {
        self.view()
            .public_events
            .iter()
            .filter_map(|e| match *e {
                prizeline_core::PublicEvent::SearchReveal {
                    seat: Seat::P0,
                    def_id,
                } => Some(def_id),
                _ => None,
            })
            .collect()
    }

    pub fn conditions(&self, slot: usize) -> u8 {
        self.slot(slot).special_conditions
    }

    pub fn tools(&self, slot: usize) -> Vec<CardDefId> {
        self.slot(slot).attached_tools
    }
}

/// Totals over a `random_play` run.
#[derive(Debug, Default)]
pub struct PlayStats {
    pub attacks: usize,
    pub trainers: usize,
    pub abilities: usize,
    pub checks: usize,
}

/// Canary: decklists `p0`/`p1` validate, admit into a Standard `MatchSpec`, and every one
/// of `episodes` uniformly random legal games (`seeds` = match seed, choice key) from
/// `new_initial` (alternating first seat) terminates within 100k steps with invariants after every step and per-viewer noninterference (hidden
/// permutation leaves the view unchanged) every `check_every` steps.
pub fn random_play(
    p0: &str,
    p1: &str,
    seeds: [u64; 2],
    episodes: u64,
    check_every: usize,
) -> PlayStats {
    use prizeline_core::{RngDomain, keyed_bounded};
    let [seed, choice_key] = seeds;
    let ids = |text: &str| {
        let deck = parse_and_validate_standard_deck(text).expect("decklist validates");
        crate::worlds_2026::resolved_deck_def_ids(&deck)
    };
    let pool = compile_standard_card_pool().unwrap();
    let spec = MatchSpec::with_predicates(
        FormatConfig::STANDARD_2026_02,
        pool.card_defs,
        pool.programs,
        pool.predicates,
        &ids(p0),
        &ids(p1),
    )
    .expect("decks admitted");
    let mut stats = PlayStats::default();
    for episode in 0..episodes {
        let first = if episode % 2 == 0 { Seat::P0 } else { Seat::P1 };
        let mut st = MatchState::new_initial(&spec, seed, episode, first);
        let mut out = st.advance(&spec);
        let mut ctr = 0u64;
        for step in 0usize.. {
            assert!(step < 100_000, "episode {episode} step cap");
            st.verify_invariants()
                .unwrap_or_else(|e| panic!("ep {episode} step {step}: {e:?}"));
            if step % check_every == 0 {
                for viewer in [Seat::P0, Seat::P1] {
                    let perm =
                        st.clone_with_permuted_hidden(&spec, viewer, episode * 131 + step as u64);
                    assert_eq!(
                        st.player_view(&spec, viewer),
                        perm.player_view(&spec, viewer),
                        "noninterference ep {episode} step {step}"
                    );
                    stats.checks += 1;
                }
            }
            match out {
                StepOutcome::Terminal { .. } => break,
                StepOutcome::Chance { .. } => out = st.sample_chance(&spec).expect("chance").1,
                StepOutcome::Decision { .. } => {
                    let legal = st.legal_actions(&spec);
                    let n = legal.len() as u64;
                    let i = keyed_bounded(choice_key, episode, RngDomain::DrawChoice, &mut ctr, n);
                    let a = legal.as_slice()[i as usize];
                    match a {
                        Action::Attack { .. } => stats.attacks += 1,
                        Action::PlayTrainer { .. } => stats.trainers += 1,
                        Action::UseAbility { .. } => stats.abilities += 1,
                        _ => {}
                    }
                    out = st.apply_action(&spec, a).expect("legal action");
                }
            }
        }
    }
    stats
}
