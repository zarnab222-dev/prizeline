//! Slow, completely independent reference simulator for differential parity testing.
//!
//! Uses plain owned Rust collections (`Vec`, `Option`), independent energy-cost and
//! filter predicates, and zero shared state-mutation logic with `prizeline_core`.

use prizeline_core::{
    Action, AttackEffect, BoardSlotView, COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED,
    COND_POISONED, CardDef, CardDefId, CardFilter, ChanceSpec, Element, EnergyCost, EnergyKind,
    IncarnationId, MAX_BOARD_SLOTS, MatchOutcome, MatchSpec, PassiveEffect, Phase, PlayerView,
    PromptKind, PublicEvent, Seat, SettledMainHistory, SimpleEffect, Stage, StepOutcome, Supertype, TrainerKind,
    active_slot, bench_slot,
};

const COND_ROTATION_MASK: u8 = COND_ASLEEP | COND_CONFUSED | COND_PARALYZED;

const SEAT_FLAG_ENERGY_ATTACHED: u8 = 1 << 0;
const SEAT_FLAG_SUPPORTER_PLAYED: u8 = 1 << 1;
const SEAT_FLAG_RETREATED: u8 = 1 << 2;
const SEAT_FLAG_STADIUM_PLAYED: u8 = 1 << 3;
const SEAT_FLAG_KO_DURING_OPP_LAST_TURN: u8 = 1 << 4;
const SEAT_FLAG_KO_BY_OPP_THIS_TURN: u8 = 1 << 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OracleKoWindow {
    Main,
    Attack,
    Checkup,
}

#[derive(Debug, Clone)]
struct OracleSlot {
    incarnation: u16,
    root_def: CardDefId,
    face_down_owner: Option<Seat>,
    under_evolutions: Vec<CardDefId>,
    attached_energy: Vec<CardDefId>,
    attached_tools: Vec<CardDefId>,
    damage: u16,
    lethal_attack_damage: bool,
    special_conditions: u8,
    turn_entered: u16,
    moved_to_active_this_turn: bool,
    ability_used: bool,
}

#[derive(Debug, Clone)]
enum OraclePending {
    None,
    MulliganDrawCount {
        seat: Seat,
        max_draw: u8,
    },
    AttackConfusedFlip {
        seat: Seat,
        attack_idx: usize,
    },
    AttackBonusFlip {
        seat: Seat,
        base: u16,
        bonus: u16,
    },
    AttackBenchSnipe {
        seat: Seat,
        damage: u16,
    },
    AttackBenchCounters {
        seat: Seat,
        remaining: u8,
    },
    AttackSwitchSelf,
    TrainerSwitchOpp,
    TrainerHammerFlip {
        seat: Seat,
    },
    TrainerHammerDiscardSlot,
    TrainerHammerDiscardCard {
        slot: usize,
    },
    RetreatPayEnergy {
        seat: Seat,
        bench_slot: u8,
        remaining: u8,
    },
    DeckSearch {
        seat: Seat,
        filter: CardFilter,
        source_species: u16,
        min_remaining: u8,
        max_remaining: u8,
        to_bench: bool,
        reveal_public: bool,
    },
    ShuffleDeck {
        seat: Seat,
        draw_after: u8,
    },
    TopDeckSplit {
        seat: Seat,
    },
    Promote {
        mask: u8,
        first: Seat,
        resume: OraclePromoteResume,
    },
    CheckupBurnFlip {
        slot: usize,
    },
    CheckupSleepFlip {
        slot: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OraclePromoteResume {
    Attack,
    Checkup,
    Main,
}

#[derive(Debug, Clone)]
struct OracleLock {
    seat: Seat,
    expiry_turn: u16,
}

#[derive(Debug, Clone)]
pub struct ReferenceOracle {
    pub active_seat: Seat,
    pub chooser: Seat,
    pub first_seat: Seat,
    pub turn: u16,
    pub phase: Phase,
    pub prompt_kind: PromptKind,
    pub outcome: Option<MatchOutcome>,
    pub next_incarnation: u16,
    pub flags: [u8; 2],
    pub ability_group_used: [u32; 2],
    ko_history: SettledMainHistory,
    pub mulligans: [u8; 2],
    pub setup_done: [bool; 2],
    pub setup_mulligan_benching: bool,
    pub checkup_stage: u8,
    pub stadium: Option<(CardDefId, Seat)>,
    pub deck: [Vec<CardDefId>; 2],
    /// Parallel to `deck`: whether the owner knows the card at that position (cards put
    /// back on the bottom after a top-deck peek). Cleared by every shuffle.
    pub deck_known: [Vec<bool>; 2],
    /// Whether `seat` has searched its own deck and therefore knows its exact multiset.
    pub deck_multiset_known: [bool; 2],
    pub hand: [Vec<CardDefId>; 2],
    pub hand_revealed: [Vec<CardDefId>; 2],
    pub discard: [Vec<CardDefId>; 2],
    pub prizes: [Vec<CardDefId>; 2],
    pub lost: [Vec<CardDefId>; 2],
    pub reveal: [Vec<CardDefId>; 2],
    pub public_events: Vec<PublicEvent>,
    board: [Option<OracleSlot>; MAX_BOARD_SLOTS],
    item_locks: Vec<OracleLock>,
    pending: OraclePending,
    chance_spec: Option<ChanceSpec>,
    chance_outcomes: u16,
}

impl ReferenceOracle {
    pub fn from_post_opening_deal(
        first_seat: Seat,
        p0_deck: Vec<CardDefId>,
        p1_deck: Vec<CardDefId>,
        p0_hand: Vec<CardDefId>,
        p1_hand: Vec<CardDefId>,
        mulligans: [u8; 2],
        initial_public_events: Vec<PublicEvent>,
    ) -> Self {
        Self {
            active_seat: first_seat,
            chooser: first_seat,
            first_seat,
            turn: 0,
            phase: Phase::SetupChooseActive,
            prompt_kind: PromptKind::SetupActive,
            outcome: None,
            next_incarnation: 1,
            flags: [0, 0],
            ability_group_used: [0, 0],
            ko_history: SettledMainHistory::default(),
            mulligans,
            setup_done: [false, false],
            setup_mulligan_benching: false,
            checkup_stage: 0,
            stadium: None,
            deck_known: [vec![false; p0_deck.len()], vec![false; p1_deck.len()]],
            deck_multiset_known: [false, false],
            deck: [p0_deck, p1_deck],
            hand: [p0_hand, p1_hand],
            hand_revealed: [Vec::new(), Vec::new()],
            discard: [Vec::new(), Vec::new()],
            prizes: [Vec::new(), Vec::new()],
            lost: [Vec::new(), Vec::new()],
            reveal: [Vec::new(), Vec::new()],
            public_events: initial_public_events,
            board: core::array::from_fn(|_| None),
            item_locks: Vec::new(),
            pending: OraclePending::None,
            chance_spec: None,
            chance_outcomes: 0,
        }
    }

    pub fn assert_multiset_and_sync_deck(&mut self, seat: Seat, new_order: Vec<CardDefId>) {
        let mut expected = self.deck[seat as usize].clone();
        let mut got = new_order.clone();
        expected.sort_unstable();
        got.sort_unstable();
        assert_eq!(
            expected, got,
            "oracle deck multiset mismatch after shuffle for {seat:?}"
        );
        if new_order.len() > 1 {
            self.deck_known[seat as usize] = vec![false; new_order.len()];
        }
        self.deck[seat as usize] = new_order;
    }

    fn deck_pop_front(&mut self, seat: Seat) -> CardDefId {
        self.deck_known[seat as usize].remove(0);
        self.deck[seat as usize].remove(0)
    }

    /// Owner-known cards at the top of `owner`'s deck, top first, as seen by `viewer`.
    fn deck_known_top(&self, owner: Seat, viewer: Seat) -> Vec<CardDefId> {
        if owner != viewer {
            return Vec::new();
        }
        self.deck[owner as usize]
            .iter()
            .zip(&self.deck_known[owner as usize])
            .take_while(|(_, known)| **known)
            .map(|(&d, _)| d)
            .collect()
    }

    fn deck_known_bottom_groups(&self, owner: Seat, viewer: Seat) -> Vec<(u8, u8, Vec<CardDefId>)> {
        if owner != viewer {
            return Vec::new();
        }
        let prefix = self.deck_known[owner as usize]
            .iter()
            .take_while(|&&known| known)
            .count();
        self.deck[owner as usize]
            .iter()
            .zip(&self.deck_known[owner as usize])
            .enumerate()
            .skip(prefix)
            .filter_map(|(pos, (&d, &known))| known.then_some((pos as u8, 1u8, vec![d])))
            .collect()
    }

    pub fn step_outcome(&self) -> StepOutcome {
        match self.phase {
            Phase::Terminal => StepOutcome::Terminal {
                outcome: self.outcome.expect("terminal outcome"),
            },
            Phase::AwaitChance => StepOutcome::Chance {
                spec: self.chance_spec.expect("chance spec"),
                outcomes: self.chance_outcomes,
            },
            _ => StepOutcome::Decision {
                chooser: self.chooser,
            },
        }
    }

    /// Independent energy cost checker (does not call `EnergyCost::is_satisfied_by`).
    fn oracle_cost_satisfied(cost: &EnergyCost, pool: &[u8; Element::COUNT]) -> bool {
        let total: usize = pool.iter().map(|&x| x as usize).sum();
        if total < cost.total as usize {
            return false;
        }
        let mut req = [0usize; Element::COUNT];
        for &(elem, amt) in &cost.specific {
            if elem != Element::Colorless {
                req[elem as usize] += amt as usize;
            }
        }
        for i in 1..Element::COUNT {
            if (pool[i] as usize) < req[i] {
                return false;
            }
        }
        true
    }

    /// Independent card filter predicate (does not call `CardDef::matches_filter`).
    fn oracle_matches_filter(def: &CardDef, filter: CardFilter, source_species: u16) -> bool {
        match filter {
            CardFilter::BasicEnergyOfElement(e) => def.energy_kind == Some(EnergyKind::Basic) && def.element == e,
            CardFilter::BasicCreatureOrBasicEnergyOfElement(e) => (def.stage == Some(Stage::Basic) || def.energy_kind == Some(EnergyKind::Basic)) && def.element == e,
            CardFilter::CreatureWithTraitOrBasicEnergyOfElement(mask, e) => {
                (def.supertype == Supertype::Creature && (def.trait_mask & mask != 0))
                    || (def.energy_kind == Some(EnergyKind::Basic) && def.element == e)
            }
            CardFilter::RuleBoxCreature => def.supertype == Supertype::Creature && def.has_rule_box,
            CardFilter::Tool => def.trainer_kind == Some(TrainerKind::Tool),
            CardFilter::Stadium => def.trainer_kind == Some(TrainerKind::Stadium),
            CardFilter::HasTrait(mask) => mask & def.trait_mask != 0,
            CardFilter::HasSpecies(id) => def.species_id == id,
            CardFilter::BasicCreatureWithTrait(mask) => (def.supertype == Supertype::Creature && def.stage == Some(Stage::Basic)) && def.trait_mask & mask != 0,
            CardFilter::CreatureWithTrait(mask) => def.supertype == Supertype::Creature && def.trait_mask & mask != 0,
            CardFilter::SupporterWithTrait(mask) => def.trainer_kind == Some(TrainerKind::Supporter) && def.trait_mask & mask != 0,
            CardFilter::SupporterOrStadium => matches!(def.trainer_kind, Some(TrainerKind::Supporter | TrainerKind::Stadium)),
            CardFilter::BasicCreatureMaxHpOfElement { element, max_hp } => (def.supertype == Supertype::Creature && def.stage == Some(Stage::Basic)) && def.element == element && def.hp <= max_hp,
            CardFilter::SameSpeciesAsSource => def.species_id == source_species,
            CardFilter::Any => true,
            CardFilter::AnyCreature => def.supertype == Supertype::Creature,
            CardFilter::BasicCreature { max_hp } => {
                def.supertype == Supertype::Creature
                    && def.stage == Some(Stage::Basic)
                    && max_hp.is_none_or(|cap| def.hp <= cap)
            }
            CardFilter::BasicCreatureOfElement { element } => {
                def.supertype == Supertype::Creature
                    && def.stage == Some(Stage::Basic)
                    && def.element == element
            }
            CardFilter::StageCreature { stage } => {
                def.supertype == Supertype::Creature && def.stage == Some(stage)
            }
            CardFilter::EvolutionCreature => {
                def.supertype == Supertype::Creature
                    && matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
            }
            CardFilter::NonRuleBoxCreature => {
                def.supertype == Supertype::Creature && !def.has_rule_box
            }
            CardFilter::NonRuleBoxOrBasicEnergy => {
                (def.supertype == Supertype::Creature && !def.has_rule_box)
                    || (def.supertype == Supertype::Energy
                        && def.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::CreatureOrBasicEnergy => {
                def.supertype == Supertype::Creature
                    || (def.supertype == Supertype::Energy
                        && def.energy_kind == Some(EnergyKind::Basic))
            }
            CardFilter::AnyTrainer => def.supertype == Supertype::Trainer,
            CardFilter::Item => {
                def.supertype == Supertype::Trainer && def.trainer_kind == Some(TrainerKind::Item)
            }
            CardFilter::Supporter => {
                def.supertype == Supertype::Trainer
                    && def.trainer_kind == Some(TrainerKind::Supporter)
            }
            CardFilter::BasicEnergy => {
                def.supertype == Supertype::Energy && def.energy_kind == Some(EnergyKind::Basic)
            }
            CardFilter::AnyEnergy => def.supertype == Supertype::Energy,
            other => def.matches_filter(other),
        }
    }

    pub fn legal_actions(&self, spec: &MatchSpec) -> Vec<Action> {
        let mut out = Vec::new();
        let c = self.chooser;
        match self.phase {
            Phase::SetupChooseActive => {
                for &d in &self.hand[c as usize] {
                    let def = spec.def(d);
                    if def.supertype == Supertype::Creature && def.stage == Some(Stage::Basic) {
                        out.push(Action::SetupPlaceActive { def_id: d });
                    }
                }
            }
            Phase::SetupChooseBench => {
                out.push(Action::Done);
                if self.first_open_bench(spec, c).is_some() {
                    for &d in &self.hand[c as usize] {
                        let def = spec.def(d);
                        if def.supertype == Supertype::Creature && def.stage == Some(Stage::Basic) {
                            out.push(Action::SetupPlaceBench { def_id: d });
                        }
                    }
                }
            }
            Phase::Main => {
                let flags = self.flags[c as usize];
                let can_e = (flags & SEAT_FLAG_ENERGY_ATTACHED) == 0;
                let can_sup = (flags & SEAT_FLAG_SUPPORTER_PLAYED) == 0;
                let can_stad = (flags & SEAT_FLAG_STADIUM_PLAYED) == 0;
                let item_locked = self.item_locks.iter().any(|l| l.seat == c);

                for &d in &self.hand[c as usize] {
                    let def = spec.def(d);
                    match def.supertype {
                        Supertype::Creature => {
                            if def.stage == Some(Stage::Basic)
                                && self.first_open_bench(spec, c).is_some()
                            {
                                out.push(Action::PlayBasicToBench { def_id: d });
                            } else if matches!(def.stage, Some(Stage::Stage1 | Stage::Stage2))
                                && self.turn > 2
                                && let Some(req) = def.evolves_from_species
                            {
                                for s in seat_slots(c) {
                                    if let Some(slot) = &self.board[s]
                                        && slot.turn_entered < self.turn
                                        && spec.def(slot.root_def).species_id == req
                                    {
                                        out.push(Action::Evolve {
                                            def_id: d,
                                            slot: s as u8,
                                        });
                                    }
                                }
                            }
                        }
                        Supertype::Energy => {
                            if can_e {
                                for s in seat_slots(c) {
                                    if self.board[s].is_some() {
                                        out.push(Action::AttachEnergy {
                                            def_id: d,
                                            slot: s as u8,
                                        });
                                    }
                                }
                            }
                        }
                        Supertype::Trainer => match def.trainer_kind {
                            Some(TrainerKind::Tool) => {
                                for s in seat_slots(c) {
                                    if let Some(slot) = &self.board[s]
                                        && slot.attached_tools.is_empty()
                                    {
                                        out.push(Action::AttachTool {
                                            def_id: d,
                                            slot: s as u8,
                                        });
                                    }
                                }
                            }
                            Some(TrainerKind::Item) => {
                                if !item_locked && self.effect_playable(spec, c, def.trainer_effect)
                                {
                                    out.push(Action::PlayTrainer { def_id: d });
                                }
                            }
                            Some(TrainerKind::Supporter) => {
                                if can_sup && (self.turn > 1 || spec.format.allow_turn1_supporter || def.allow_turn_one_first_supporter) && self.effect_playable(spec, c, def.trainer_effect) {
                                    out.push(Action::PlayTrainer { def_id: d });
                                }
                            }
                            Some(TrainerKind::Stadium) => {
                                let same = self
                                    .stadium
                                    .is_some_and(|(sd, _)| spec.def(sd).species_id == def.species_id);
                                if can_stad && !same {
                                    out.push(Action::PlayTrainer { def_id: d });
                                }
                            }
                            None => {}
                        },
                    }
                }

                for s in seat_slots(c) {
                    if let Some(slot) = &self.board[s]
                        && let Some(ab) = spec.def(slot.root_def).ability
                    {
                        let not_used = match ab.named_group_bit {
                            Some(b) => (self.ability_group_used[c as usize] & (1u32 << b)) == 0,
                            None => ab.unlimited_per_turn || !slot.ability_used,
                        };
                        let ko_ok = !ab.requires_opp_ko_last_turn
                            || (flags & SEAT_FLAG_KO_DURING_OPP_LAST_TURN) != 0;
                        if not_used && ko_ok && self.effect_playable(spec, c, Some(ab.effect)) {
                            out.push(Action::UseAbility { slot: s as u8 });
                        }
                    }
                }

                let act = active_slot(c);
                if (flags & SEAT_FLAG_RETREATED) == 0
                    && let Some(slot) = &self.board[act]
                    && (slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
                {
                    let cost = self.retreat_cost(spec, slot);
                    let total_e: u8 = self
                        .energy_pool(spec, slot)
                        .iter()
                        .copied()
                        .fold(0u8, u8::saturating_add);
                    if total_e >= cost {
                        for b in 0..(spec.format.bench_limit as usize) {
                            let bs = bench_slot(c, b);
                            if self.board[bs].is_some() {
                                out.push(Action::Retreat {
                                    bench_slot: bs as u8,
                                });
                            }
                        }
                    }
                }

                if (self.turn > 1 || spec.format.allow_turn1_attack)
                    && let Some(slot) = &self.board[act]
                    && (slot.special_conditions & (COND_ASLEEP | COND_PARALYZED)) == 0
                {
                    let pool = self.energy_pool(spec, slot);
                    for (i, atk) in spec.def(slot.root_def).attacks.iter().enumerate() {
                        if let Some(a) = atk
                            && Self::oracle_cost_satisfied(&a.cost, &pool)
                        {
                            out.push(Action::Attack {
                                attack_idx: i as u8,
                            });
                        }
                    }
                }
                out.push(Action::EndTurn);
            }
            Phase::AwaitPrompt => match &self.pending {
                OraclePending::MulliganDrawCount { max_draw, .. } => {
                    let cap = (*max_draw).min(self.deck[c as usize].len() as u8);
                    for count in 0..=cap {
                        out.push(Action::ChooseCount { count });
                    }
                }
                OraclePending::Promote { .. } => {
                    for b in 0..(spec.format.bench_limit as usize) {
                        let s = bench_slot(c, b);
                        if self.board[s].is_some() {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::TrainerSwitchOpp => {
                    let opp = c.opponent();
                    for b in 0..(spec.format.bench_limit as usize) {
                        let s = bench_slot(opp, b);
                        if self.board[s].is_some() {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::AttackSwitchSelf => {
                    for b in 0..(spec.format.bench_limit as usize) {
                        let s = bench_slot(c, b);
                        if self.board[s].is_some() {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::AttackBenchSnipe { .. } => {
                    for s in seat_slots(c.opponent()) {
                        if self.board[s].is_some() {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::AttackBenchCounters { .. } => {
                    let opp = c.opponent();
                    for b in 0..(spec.format.bench_limit as usize) {
                        let s = bench_slot(opp, b);
                        if self.board[s].is_some() {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::TrainerHammerDiscardSlot => {
                    for s in seat_slots(c.opponent()) {
                        if let Some(slot) = &self.board[s]
                            && !slot.attached_energy.is_empty()
                        {
                            out.push(Action::ChooseSlot { slot: s as u8 });
                        }
                    }
                }
                OraclePending::TrainerHammerDiscardCard { slot } => {
                    if let Some(s) = &self.board[*slot] {
                        for &d in &s.attached_energy {
                            out.push(Action::ChooseCardDef { def_id: d });
                        }
                    }
                }
                OraclePending::RetreatPayEnergy { .. } => {
                    if let Some(s) = &self.board[active_slot(c)] {
                        for &d in &s.attached_energy {
                            out.push(Action::ChooseCardDef { def_id: d });
                        }
                    }
                }
                OraclePending::DeckSearch {
                    filter,
                    source_species,
                    min_remaining,
                    ..
                } => {
                    let mut matching = 0usize;
                    for &d in &self.deck[c as usize] {
                        if Self::oracle_matches_filter(spec.def(d), *filter, *source_species) {
                            out.push(Action::ChooseCardDef { def_id: d });
                            matching += 1;
                        }
                    }
                    if *min_remaining == 0 || matching == 0 {
                        out.push(Action::Done);
                    }
                }
                OraclePending::TopDeckSplit { .. } => {
                    for &d in &self.reveal[c as usize] {
                        out.push(Action::ChooseCardDef { def_id: d });
                    }
                }
                _ => {}
            },
            _ => {}
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn player_view(&self, spec: &MatchSpec, viewer: Seat) -> PlayerView {
        let opp = viewer.opponent();
        let mut own_hand = self.hand[viewer as usize].clone();
        own_hand.sort_unstable();
        let mut own_revealed = if self.phase == Phase::AwaitPrompt
            && self.prompt_kind == PromptKind::ChooseDeckSearchCard
            && self.chooser == viewer
        {
            self.deck[viewer as usize].clone()
        } else {
            self.reveal[viewer as usize].clone()
        };
        own_revealed.sort_unstable();

        let mut board: [Option<BoardSlotView>; MAX_BOARD_SLOTS] = core::array::from_fn(|_| None);
        for (i, maybe_s) in self.board.iter().enumerate() {
            if let Some(s) = maybe_s {
                if let Some(owner) = s.face_down_owner
                    && owner != viewer
                {
                    board[i] = Some(BoardSlotView {
                        slot: i as u8,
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
                    evolved_this_turn: false,
                    });
                    continue;
                }
                let mut attached_energy = s.attached_energy.clone();
                let mut attached_tools = s.attached_tools.clone();
                attached_energy.sort_unstable();
                attached_tools.sort_unstable();
                board[i] = Some(BoardSlotView {
                    slot: i as u8,
                    incarnation: Some(IncarnationId(s.incarnation)),
                    root_def: Some(s.root_def),
                    under_evolutions: s.under_evolutions.clone(),
                    attached_energy,
                    attached_tools,
                    damage: s.damage,
                    special_conditions: s.special_conditions,
                    turn_entered: s.turn_entered,
                    ability_used_mask: u8::from(s.ability_used),
                    pending_effect_ko: false,
                    moved_to_active_this_turn: s.moved_to_active_this_turn,
                    cant_evolve_this_turn: false,
                    evolved_this_turn: !s.under_evolutions.is_empty() && s.turn_entered == self.turn,
                });
            }
        }

        let legal_actions = if self.chooser == viewer
            && matches!(
                self.phase,
                Phase::SetupChooseActive
                    | Phase::SetupChooseBench
                    | Phase::Main
                    | Phase::AwaitPrompt
            ) {
            self.legal_actions(spec)
        } else {
            Vec::new()
        };

        let mut own_discard = self.discard[viewer as usize].clone();
        let mut own_lost = self.lost[viewer as usize].clone();
        let mut opp_discard = self.discard[opp as usize].clone();
        let mut opp_lost = self.lost[opp as usize].clone();
        own_discard.sort_unstable();
        own_lost.sort_unstable();
        opp_discard.sort_unstable();
        opp_lost.sort_unstable();

        let mut opp_revealed_hand = self.hand_revealed[opp as usize].clone();
        opp_revealed_hand.sort_unstable();

        PlayerView {
            viewer,
            active_seat: self.active_seat,
            chooser: self.chooser,
            turn: self.turn,
            phase: self.phase,
            prompt_kind: self.prompt_kind,
            prompt_context: None,
            resolving_trainer: None,
            remaining_energy_units: None,
            remaining_energy_cards: None,
            outcome: self.outcome,
            viewer_flags: self.flags[viewer as usize],
            opponent_flags: self.flags[opp as usize],
            ability_group_used: self.ability_group_used,
            ko_history: self.ko_history,
            pending_attachment_hosts: None,
            pending_damage_allocation: None,
            second_attack_only: false,
            stadium: self.stadium,
            stadium_partner: None,
            own_hand,
            own_deck_len: self.deck[viewer as usize].len() as u8,
            own_deck_known_top: self.deck_known_top(viewer, viewer),
            own_deck_known_multiset: if self.deck_multiset_known[viewer as usize] {
                let mut m = self.deck[viewer as usize].clone();
                m.sort_unstable();
                m
            } else {
                Vec::new()
            },
            own_pending_top: Vec::new(),
            own_deck_known_bottom_groups: self.deck_known_bottom_groups(viewer, viewer),
            own_pending_bottom: Vec::new(),
            pending_hit:None, pending_end_effects:vec![],slot_locks_and_attack_history:vec![],
            own_selected_search_card: None,
            group_selection: vec![], group_rounds_left: None,
            announced_species: None,
            own_guess_card: None,
            known_prizes: Default::default(),
            known_prize_groups: Default::default(),
            own_prizes_len: self.prizes[viewer as usize].len() as u8,
            own_discard,
            own_lost,
            own_revealed,
            opp_hand_len: self.hand[opp as usize].len() as u8,
            opp_revealed_hand,
            opp_deck_len: self.deck[opp as usize].len() as u8,
            opp_deck_known_top: self.deck_known_top(opp, viewer),
            opp_deck_known_bottom_groups: self.deck_known_bottom_groups(opp, viewer),
            opp_pending_bottom_revealed: Vec::new(),
            opp_prizes_len: self.prizes[opp as usize].len() as u8,
            opp_discard,
            opp_lost,
            board,
            public_events: self.public_events.clone(),
            legal_actions,
        }
    }

    pub fn apply_action(&mut self, spec: &MatchSpec, action: Action) {
        let c = self.chooser;
        match self.phase {
            Phase::SetupChooseActive => {
                if let Action::SetupPlaceActive { def_id } = action {
                    self.remove_from_hand(c, def_id);
                    let inc = self.alloc_inc();
                    self.board[active_slot(c)] = Some(OracleSlot::new_basic(inc, def_id, 0, Some(c)));
                    self.phase = Phase::SetupChooseBench;
                    self.prompt_kind = PromptKind::SetupBench;
                }
            }
            Phase::SetupChooseBench => match action {
                Action::SetupPlaceBench { def_id } => {
                    self.remove_from_hand(c, def_id);
                    let slot = self.first_open_bench(spec, c).expect("open bench");
                    let inc = self.alloc_inc();
                    self.board[slot] = Some(OracleSlot::new_basic(inc, def_id, 0, Some(c)));
                }
                Action::Done => {
                    if self.setup_mulligan_benching {
                        self.setup_mulligan_benching = false;
                        self.finish_setup(spec);
                    } else {
                        self.setup_done[c as usize] = true;
                        let opp = c.opponent();
                        if !self.setup_done[opp as usize] {
                            self.chooser = opp;
                            self.phase = Phase::SetupChooseActive;
                            self.prompt_kind = PromptKind::SetupActive;
                        } else {
                            for seat in [Seat::P0, Seat::P1] {
                                for _ in 0..(spec.format.prizes_per_seat as usize) {
                                    if !self.deck[seat as usize].is_empty() {
                                        let card = self.deck_pop_front(seat);
                                        self.prizes[seat as usize].push(card);
                                    }
                                }
                            }
                            let (m0, m1) = (self.mulligans[0], self.mulligans[1]);
                            if m0 != m1 {
                                let (beneficiary, diff) = if m0 > m1 {
                                    (Seat::P1, m0 - m1)
                                } else {
                                    (Seat::P0, m1 - m0)
                                };
                                let max_draw = diff.min(self.deck[beneficiary as usize].len() as u8);
                                if max_draw > 0 {
                                    self.pending = OraclePending::MulliganDrawCount {
                                        seat: beneficiary,
                                        max_draw,
                                    };
                                    self.chooser = beneficiary;
                                    self.phase = Phase::AwaitPrompt;
                                    self.prompt_kind = PromptKind::ChooseMulliganDrawCount;
                                    return;
                                }
                            }
                            self.finish_setup(spec);
                        }
                    }
                }
                _ => panic!("unexpected setup action"),
            },
            Phase::Main => match action {
                Action::PlayBasicToBench { def_id } => {
                    self.remove_from_hand(c, def_id);
                    let slot = self.first_open_bench(spec, c).expect("bench");
                    let inc = self.alloc_inc();
                    self.board[slot] = Some(OracleSlot::new_basic(inc, def_id, self.turn, None));
                }
                Action::Evolve { def_id, slot } => {
                    self.remove_from_hand(c, def_id);
                    let s = self.board[slot as usize].as_mut().expect("occupied");
                    s.under_evolutions.insert(0, s.root_def);
                    s.root_def = def_id;
                    s.turn_entered = self.turn;
                    s.special_conditions = 0;
                    s.ability_used = false;
                    self.resolve_kos(spec, OracleKoWindow::Main, OraclePromoteResume::Main);
                }
                Action::AttachEnergy { def_id, slot } => {
                    self.remove_from_hand(c, def_id);
                    self.board[slot as usize]
                        .as_mut()
                        .unwrap()
                        .attached_energy
                        .push(def_id);
                    self.flags[c as usize] |= SEAT_FLAG_ENERGY_ATTACHED;
                }
                Action::AttachTool { def_id, slot } => {
                    self.remove_from_hand(c, def_id);
                    self.board[slot as usize]
                        .as_mut()
                        .unwrap()
                        .attached_tools
                        .push(def_id);
                }
                Action::PlayTrainer { def_id } => {
                    self.remove_from_hand(c, def_id);
                    let def = *spec.def(def_id);
                    match def.trainer_kind {
                        Some(TrainerKind::Stadium) => {
                            self.flags[c as usize] |= SEAT_FLAG_STADIUM_PLAYED;
                            if let Some((old_d, old_owner)) = self.stadium.take() {
                                self.discard[old_owner as usize].push(old_d);
                            }
                            self.stadium = Some((def_id, c));
                        }
                        Some(TrainerKind::Supporter) => {
                            self.flags[c as usize] |= SEAT_FLAG_SUPPORTER_PLAYED;
                            self.discard[c as usize].push(def_id);
                            if let Some(eff) = def.trainer_effect {
                                self.exec_effect(c, def.species_id, eff);
                            }
                        }
                        Some(TrainerKind::Item) => {
                            self.discard[c as usize].push(def_id);
                            if let Some(eff) = def.trainer_effect {
                                self.exec_effect(c, def.species_id, eff);
                            }
                        }
                        _ => {}
                    }
                }
                Action::UseAbility { slot } => {
                    let s = self.board[slot as usize].as_mut().unwrap();
                    let ab = spec.def(s.root_def).ability.unwrap();
                    match ab.named_group_bit {
                        Some(b) => self.ability_group_used[c as usize] |= 1u32 << b,
                        None => s.ability_used |= !ab.unlimited_per_turn,
                    }
                    let species = spec.def(s.root_def).species_id;
                    self.exec_effect(c, species, ab.effect);
                }
                Action::Retreat { bench_slot } => {
                    let act = active_slot(c);
                    let cost = self.retreat_cost(spec, self.board[act].as_ref().unwrap());
                    self.pay_retreat(spec, c, bench_slot, cost);
                }
                Action::Attack { attack_idx } => {
                    let act = active_slot(c);
                    if (self.board[act].as_ref().unwrap().special_conditions & COND_CONFUSED) != 0 {
                        self.pending = OraclePending::AttackConfusedFlip {
                            seat: c,
                            attack_idx: attack_idx as usize,
                        };
                        self.phase = Phase::AwaitChance;
                        self.prompt_kind = PromptKind::None;
                        self.chance_spec = Some(ChanceSpec::FairCoin);
                        self.chance_outcomes = 2;
                    } else {
                        self.begin_attack(spec, c, attack_idx as usize);
                    }
                }
                Action::EndTurn => {
                    self.checkup_stage = 0;
                    self.run_checkup(spec);
                }
                _ => panic!("unexpected main action"),
            },
            Phase::AwaitPrompt => {
                let pend = core::mem::replace(&mut self.pending, OraclePending::None);
                self.prompt_kind = PromptKind::None;
                match pend {
                    OraclePending::MulliganDrawCount { seat, .. } => {
                        if let Action::ChooseCount { count } = action {
                            let drawn = self.draw(seat, count as usize);
                            let has_basic = self.hand[seat as usize]
                                .iter()
                                .any(|&d| spec.def(d).is_basic_creature());
                            if drawn > 0
                                && has_basic
                                && self.first_open_bench(spec, seat).is_some()
                            {
                                self.setup_mulligan_benching = true;
                                self.chooser = seat;
                                self.phase = Phase::SetupChooseBench;
                                self.prompt_kind = PromptKind::SetupBench;
                            } else {
                                self.finish_setup(spec);
                            }
                        }
                    }
                    OraclePending::Promote {
                        mut mask,
                        first,
                        resume,
                    } => {
                        if let Action::ChooseSlot { slot } = action {
                            self.board.swap(active_slot(c), slot as usize);
                            self.board[active_slot(c)].as_mut().unwrap().moved_to_active_this_turn = true;
                            mask &= !(1 << (c as u8));
                            self.resume_promotions(spec, mask, first, resume);
                        }
                    }
                    OraclePending::TrainerSwitchOpp => {
                        if let Action::ChooseSlot { slot } = action {
                            let opp = c.opponent();
                            let opp_act = active_slot(opp);
                            if let Some(a) = self.board[opp_act].as_mut() {
                                a.special_conditions = 0;
                            }
                            self.board.swap(opp_act, slot as usize);
                            self.board[opp_act].as_mut().unwrap().moved_to_active_this_turn = true;
                        }
                        self.enter_main();
                    }
                    OraclePending::AttackSwitchSelf => {
                        if let Action::ChooseSlot { slot } = action {
                            let act = active_slot(c);
                            if let Some(a) = self.board[act].as_mut() {
                                a.special_conditions = 0;
                            }
                            self.board.swap(act, slot as usize);
                            self.board[act].as_mut().unwrap().moved_to_active_this_turn = true;
                        }
                        self.finish_attack(spec);
                    }
                    OraclePending::AttackBenchSnipe { seat, damage } => {
                        if let Action::ChooseSlot { slot } = action {
                            let target = slot as usize;
                            if target == active_slot(seat.opponent()) {
                                self.apply_active_damage(spec, seat, damage);
                            } else if !self.is_bench_damage_prevented(spec, target) {
                                let body = self.board[target].as_mut().unwrap();
                                body.take_attack_damage(damage, spec.def(body.root_def).hp);
                            }
                        }
                        self.finish_attack(spec);
                    }
                    OraclePending::AttackBenchCounters { seat, remaining } => {
                        if let Action::ChooseSlot { slot } = action {
                            self.board[slot as usize].as_mut().unwrap().damage += 10;
                        }
                        let rem = remaining - 1;
                        if rem > 0 {
                            self.pending = OraclePending::AttackBenchCounters {
                                seat,
                                remaining: rem,
                            };
                            self.chooser = seat;
                            self.phase = Phase::AwaitPrompt;
                            self.prompt_kind = PromptKind::ChooseBenchCounterTarget;
                        } else {
                            self.finish_attack(spec);
                        }
                    }
                    OraclePending::TrainerHammerDiscardSlot => {
                        if let Action::ChooseSlot { slot } = action {
                            let target = slot as usize;
                            let mut distinct =
                                self.board[target].as_ref().unwrap().attached_energy.clone();
                            distinct.sort_unstable();
                            distinct.dedup();
                            if distinct.len() > 1 {
                                self.pending =
                                    OraclePending::TrainerHammerDiscardCard { slot: target };
                                self.chooser = c;
                                self.phase = Phase::AwaitPrompt;
                                self.prompt_kind = PromptKind::ChooseOpponentEnergyCard;
                                return;
                            }
                            let owner = if target < 9 { Seat::P0 } else { Seat::P1 };
                            let e = self.board[target]
                                .as_mut()
                                .unwrap()
                                .attached_energy
                                .pop()
                                .unwrap();
                            self.discard[owner as usize].push(e);
                        }
                        self.enter_main();
                    }
                    OraclePending::TrainerHammerDiscardCard { slot } => {
                        if let Action::ChooseCardDef { def_id } = action {
                            let owner = if slot < 9 { Seat::P0 } else { Seat::P1 };
                            remove_one(
                                &mut self.board[slot].as_mut().unwrap().attached_energy,
                                def_id,
                            );
                            self.discard[owner as usize].push(def_id);
                        }
                        self.enter_main();
                    }
                    OraclePending::RetreatPayEnergy {
                        seat,
                        bench_slot,
                        mut remaining,
                    } => {
                        if let Action::ChooseCardDef { def_id } = action {
                            let act = active_slot(seat);
                            remove_one(
                                &mut self.board[act].as_mut().unwrap().attached_energy,
                                def_id,
                            );
                            self.discard[seat as usize].push(def_id);
                            remaining = remaining.saturating_sub(spec.def(def_id).energy_amount);
                        }
                        self.pay_retreat(spec, seat, bench_slot, remaining);
                    }
                    OraclePending::DeckSearch {
                        seat,
                        filter,
                        source_species,
                        min_remaining,
                        max_remaining,
                        to_bench,
                        reveal_public,
                    } => match action {
                        Action::Done => {
                            self.queue_shuffle(seat, 0);
                        }
                        Action::ChooseCardDef { def_id } => {
                            let pos = self.deck[seat as usize]
                                .iter()
                                .position(|&d| d == def_id)
                                .expect("oracle card must exist");
                            self.deck[seat as usize].remove(pos);
                            self.deck_known[seat as usize].remove(pos);
                            if to_bench {
                                let slot = self.first_open_bench(spec, seat).unwrap();
                                let inc = self.alloc_inc();
                                self.board[slot] =
                                    Some(OracleSlot::new_basic(inc, def_id, self.turn, None));
                            } else {
                                if reveal_public {
                                    self.push_public_event(PublicEvent::SearchReveal {
                                        seat,
                                        def_id,
                                    });
                                    self.hand_revealed[seat as usize].push(def_id);
                                }
                                self.hand[seat as usize].push(def_id);
                            }
                            let max_rem = max_remaining.saturating_sub(1);
                            let min_rem = min_remaining.saturating_sub(1);
                            if max_rem > 0
                                && (!to_bench || self.first_open_bench(spec, seat).is_some())
                            {
                                self.pending = OraclePending::DeckSearch {
                                    seat,
                                    filter,
                                    source_species,
                                    min_remaining: min_rem,
                                    max_remaining: max_rem,
                                    to_bench,
                                    reveal_public,
                                };
                                self.chooser = seat;
                                self.phase = Phase::AwaitPrompt;
                                self.prompt_kind = PromptKind::ChooseDeckSearchCard;
                            } else {
                                self.queue_shuffle(seat, 0);
                            }
                        }
                        _ => panic!("unexpected deck search action"),
                    },
                    OraclePending::TopDeckSplit { seat } => {
                        if let Action::ChooseCardDef { def_id } = action {
                            remove_one(&mut self.reveal[seat as usize], def_id);
                            self.hand[seat as usize].push(def_id);
                        }
                        while !self.reveal[seat as usize].is_empty() {
                            let rem = self.reveal[seat as usize].remove(0);
                            self.deck[seat as usize].push(rem);
                            self.deck_known[seat as usize].push(true);
                        }
                        self.enter_main();
                    }
                    _ => panic!("unexpected pending prompt"),
                }
            }
            _ => panic!("apply_action outside decision"),
        }
    }

    /// Resolve a `Chance` node; if it was a `ShuffleDeck` chance, caller supplies the
    /// synchronized post-shuffle deck order (verified against the oracle's exact multiset).
    pub fn apply_chance(
        &mut self,
        spec: &MatchSpec,
        outcome_idx: u16,
        shuffled_deck: Option<Vec<CardDefId>>,
    ) {
        let pend = core::mem::replace(&mut self.pending, OraclePending::None);
        self.chance_spec = None;
        self.chance_outcomes = 0;
        match pend {
            OraclePending::AttackConfusedFlip { seat, attack_idx } => {
                if outcome_idx == 1 {
                    self.begin_attack(spec, seat, attack_idx);
                } else {
                    self.board[active_slot(seat)].as_mut().unwrap().damage += 30;
                    self.finish_attack(spec);
                }
            }
            OraclePending::AttackBonusFlip { seat, base, bonus } => {
                let total = if outcome_idx == 1 { base + bonus } else { base };
                self.apply_active_damage(spec, seat, total);
                self.finish_attack(spec);
            }
            OraclePending::TrainerHammerFlip { seat } => {
                if outcome_idx == 1 {
                    let has_target = seat_slots(seat.opponent()).any(|s| {
                        self.board[s]
                            .as_ref()
                            .is_some_and(|sl| !sl.attached_energy.is_empty())
                    });
                    if has_target {
                        self.pending = OraclePending::TrainerHammerDiscardSlot;
                        self.chooser = seat;
                        self.phase = Phase::AwaitPrompt;
                        self.prompt_kind = PromptKind::ChooseOpponentEnergyDiscard;
                    } else {
                        self.enter_main();
                    }
                } else {
                    self.enter_main();
                }
            }
            OraclePending::ShuffleDeck { seat, draw_after } => {
                if let Some(new_order) = shuffled_deck {
                    self.assert_multiset_and_sync_deck(seat, new_order);
                }
                if draw_after > 0 {
                    self.draw(seat, draw_after as usize);
                }
                self.enter_main();
            }
            OraclePending::CheckupBurnFlip { slot } => {
                if outcome_idx == 1
                    && let Some(s) = self.board[slot].as_mut()
                {
                    s.special_conditions &= !COND_BURNED;
                }
                self.run_checkup(spec);
            }
            OraclePending::CheckupSleepFlip { slot } => {
                if outcome_idx == 1
                    && let Some(s) = self.board[slot].as_mut()
                {
                    s.special_conditions &= !COND_ASLEEP;
                }
                self.run_checkup(spec);
            }
            _ => panic!("unexpected chance"),
        }
    }

    fn finish_setup(&mut self, spec: &MatchSpec) {
        for slot in self.board.iter_mut().flatten() {
            slot.face_down_owner = None;
        }
        self.turn = 1;
        self.active_seat = self.first_seat;
        self.chooser = self.first_seat;
        self.start_turn(spec);
    }

    fn pay_retreat(&mut self, spec: &MatchSpec, seat: Seat, bench_slot: u8, mut remaining: u8) {
        let act = active_slot(seat);
        while remaining > 0 {
            let mut distinct = self.board[act].as_ref().unwrap().attached_energy.clone();
            if distinct.is_empty() {
                break;
            }
            distinct.sort_unstable();
            distinct.dedup();
            if distinct.len() > 1 {
                self.pending = OraclePending::RetreatPayEnergy {
                    seat,
                    bench_slot,
                    remaining,
                };
                self.chooser = seat;
                self.phase = Phase::AwaitPrompt;
                self.prompt_kind = PromptKind::ChooseRetreatEnergy;
                return;
            }
            let e = self.board[act].as_mut().unwrap().attached_energy.pop().unwrap();
            self.discard[seat as usize].push(e);
            remaining = remaining.saturating_sub(spec.def(e).energy_amount);
        }
        self.board[act].as_mut().unwrap().special_conditions = 0;
        self.board.swap(act, bench_slot as usize);
        self.board[act].as_mut().unwrap().moved_to_active_this_turn = true;
        self.flags[seat as usize] |= SEAT_FLAG_RETREATED;
        self.enter_main();
    }

    fn remove_from_hand(&mut self, seat: Seat, def_id: CardDefId) {
        remove_one(&mut self.hand[seat as usize], def_id);
        if let Some(pos) = self.hand_revealed[seat as usize]
            .iter()
            .position(|&d| d == def_id)
        {
            self.hand_revealed[seat as usize].swap_remove(pos);
        }
    }

    fn queue_shuffle(&mut self, seat: Seat, draw_after: u8) {
        let pile_len = self.deck[seat as usize].len() as u8;
        self.pending = OraclePending::ShuffleDeck { seat, draw_after };
        self.phase = Phase::AwaitChance;
        self.prompt_kind = PromptKind::None;
        self.chance_spec = Some(ChanceSpec::MacroShuffle { seat, pile_len });
        self.chance_outcomes = 1;
    }

    fn exec_effect(&mut self, seat: Seat, source_species: u16, eff: SimpleEffect) {
        match eff {
            SimpleEffect::Draw { count } => {
                self.draw(seat, count as usize);
            }
            SimpleEffect::ShuffleHandAndDraw { count } => {
                let h = core::mem::take(&mut self.hand[seat as usize]);
                self.hand_revealed[seat as usize].clear();
                self.deck_known[seat as usize].extend(std::iter::repeat_n(false, h.len()));
                self.deck[seat as usize].extend(h);
                self.queue_shuffle(seat, count);
            }
            SimpleEffect::SearchDeckToHand {
                filter,
                min_count,
                max_count,
                reveal_public,
            } => {
                self.deck_multiset_known[seat as usize] = true;
                self.pending = OraclePending::DeckSearch {
                    seat,
                    filter,
                    source_species,
                    min_remaining: min_count,
                    max_remaining: max_count,
                    to_bench: false,
                    reveal_public,
                };
                self.chooser = seat;
                self.phase = Phase::AwaitPrompt;
                self.prompt_kind = PromptKind::ChooseDeckSearchCard;
            }
            SimpleEffect::SearchDeckToBench {
                filter,
                min_count,
                max_count,
            } => {
                self.deck_multiset_known[seat as usize] = true;
                self.pending = OraclePending::DeckSearch {
                    seat,
                    filter,
                    source_species,
                    min_remaining: min_count,
                    max_remaining: max_count,
                    to_bench: true,
                    reveal_public: false,
                };
                self.chooser = seat;
                self.phase = Phase::AwaitPrompt;
                self.prompt_kind = PromptKind::ChooseDeckSearchCard;
            }
            SimpleEffect::TopDeckSplit { look } => {
                for _ in 0..look {
                    if !self.deck[seat as usize].is_empty() {
                        let c = self.deck_pop_front(seat);
                        self.reveal[seat as usize].push(c);
                    }
                }
                if self.reveal[seat as usize].len() == 1 {
                    let c = self.reveal[seat as usize].remove(0);
                    self.hand[seat as usize].push(c);
                } else if self.reveal[seat as usize].len() > 1 {
                    self.pending = OraclePending::TopDeckSplit { seat };
                    self.chooser = seat;
                    self.phase = Phase::AwaitPrompt;
                    self.prompt_kind = PromptKind::ChooseTopDeckKeep;
                }
            }
            SimpleEffect::SwitchOpponentActive => {
                self.pending = OraclePending::TrainerSwitchOpp;
                self.chooser = seat;
                self.phase = Phase::AwaitPrompt;
                self.prompt_kind = PromptKind::ChooseOpponentBenchSwitch;
            }
            SimpleEffect::CoinFlipDiscardOppEnergy => {
                self.pending = OraclePending::TrainerHammerFlip { seat };
                self.phase = Phase::AwaitChance;
                self.prompt_kind = PromptKind::None;
                self.chance_spec = Some(ChanceSpec::FairCoin);
                self.chance_outcomes = 2;
            }
            SimpleEffect::HealActive { amount } => {
                let s = self.board[active_slot(seat)].as_mut().unwrap();
                s.damage = s.damage.saturating_sub(amount);
            }
        }
    }

    fn begin_attack(&mut self, spec: &MatchSpec, seat: Seat, attack_idx: usize) {
        let root_def = self.board[active_slot(seat)].as_ref().unwrap().root_def;
        let atk = spec.def(root_def).attacks[attack_idx].unwrap();
        match atk.effect {
            AttackEffect::None => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                self.finish_attack(spec);
            }
            AttackEffect::CoinFlipBonusDamage { bonus_damage } => {
                self.pending = OraclePending::AttackBonusFlip {
                    seat,
                    base: atk.base_damage,
                    bonus: bonus_damage,
                };
                self.phase = Phase::AwaitChance;
                self.prompt_kind = PromptKind::None;
                self.chance_spec = Some(ChanceSpec::FairCoin);
                self.chance_outcomes = 2;
            }
            AttackEffect::BenchSnipe { damage } => {
                self.pending = OraclePending::AttackBenchSnipe { seat, damage };
                self.chooser = seat;
                self.phase = Phase::AwaitPrompt;
                self.prompt_kind = PromptKind::ChooseBenchSnipeTarget;
            }
            AttackEffect::DistributeBenchCounters { counters } => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                let blocked = self.stadium.is_some_and(|(sd, _)| {
                    spec.def(sd).passive == PassiveEffect::PreventBenchCountersStadium
                });
                if counters > 0 && !blocked && self.bench_count(spec, seat.opponent()) > 0 {
                    self.pending = OraclePending::AttackBenchCounters {
                        seat,
                        remaining: counters,
                    };
                    self.chooser = seat;
                    self.phase = Phase::AwaitPrompt;
                    self.prompt_kind = PromptKind::ChooseBenchCounterTarget;
                } else {
                    self.finish_attack(spec);
                }
            }
            AttackEffect::LockOpponentItemsNextTurn => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                self.item_locks.push(OracleLock {
                    seat: seat.opponent(),
                    expiry_turn: self.turn + 2,
                });
                self.finish_attack(spec);
            }
            AttackEffect::SwitchSelfWithBench => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                if self.bench_count(spec, seat) > 0 {
                    self.pending = OraclePending::AttackSwitchSelf;
                    self.chooser = seat;
                    self.phase = Phase::AwaitPrompt;
                    self.prompt_kind = PromptKind::ChooseOwnBenchSwitch;
                } else {
                    self.finish_attack(spec);
                }
            }
            AttackEffect::ConfuseOpponentActive => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                if let Some(opp) = self.board[active_slot(seat.opponent())].as_mut() {
                    opp.special_conditions &= !COND_ROTATION_MASK;
                    opp.special_conditions |= COND_CONFUSED;
                }
                self.finish_attack(spec);
            }
            AttackEffect::DrawAfterAttack { count } => {
                self.apply_active_damage(spec, seat, atk.base_damage);
                self.draw(seat, count as usize);
                self.finish_attack(spec);
            }
        }
    }

    fn apply_active_damage(&mut self, spec: &MatchSpec, seat: Seat, base: u16) {
        if base == 0 {
            return;
        }
        let att = self.board[active_slot(seat)].as_ref().unwrap().root_def;
        let def_slot = active_slot(seat.opponent());
        let Some(defender) = self.board[def_slot].as_mut() else {
            return;
        };
        let att_elem = spec.def(att).element;
        let def_card = spec.def(defender.root_def);
        let mut dmg = base;
        if def_card.weakness == Some(att_elem) {
            dmg = dmg.saturating_mul(2);
        }
        if def_card.resistance == Some(att_elem) {
            dmg = dmg.saturating_sub(30);
        }
        defender.take_attack_damage(dmg, def_card.hp);
    }

    fn is_bench_damage_prevented(&self, spec: &MatchSpec, target: usize) -> bool {
        let Some(slot) = &self.board[target] else {
            return false;
        };
        let def = spec.def(slot.root_def);
        if def.is_tera {
            return true;
        }
        if !def.has_rule_box {
            let owner = if target < 9 { Seat::P0 } else { Seat::P1 };
            return seat_slots(owner).any(|s| {
                self.board[s].as_ref().is_some_and(|sl| {
                    spec.def(sl.root_def).passive == PassiveEffect::PreventBenchAttackDamageNonRuleBox
                })
            });
        }
        false
    }

    fn finish_attack(&mut self, spec: &MatchSpec) {
        if !self.resolve_kos(spec, OracleKoWindow::Attack, OraclePromoteResume::Attack) {
            self.checkup_stage = 0;
            self.run_checkup(spec);
        }
    }

    fn run_checkup(&mut self, spec: &MatchSpec) {
        let order = [self.active_seat, self.active_seat.opponent()];
        loop {
            match self.checkup_stage {
                0 => {
                    for seat in order {
                        let slot = active_slot(seat);
                        if let Some(s) = self.board[slot].as_mut()
                            && (s.special_conditions & COND_POISONED) != 0
                        {
                            s.damage += 10;
                        }
                    }
                    self.checkup_stage = 1;
                }
                1 => {
                    self.checkup_stage = 2;
                    let slot = active_slot(order[0]);
                    if let Some(s) = self.board[slot].as_mut()
                        && (s.special_conditions & COND_BURNED) != 0
                    {
                        s.damage += 20;
                        self.pending = OraclePending::CheckupBurnFlip { slot };
                        self.phase = Phase::AwaitChance;
                        self.prompt_kind = PromptKind::None;
                        self.chance_spec = Some(ChanceSpec::FairCoin);
                        self.chance_outcomes = 2;
                        return;
                    }
                }
                2 => {
                    self.checkup_stage = 3;
                    let slot = active_slot(order[1]);
                    if let Some(s) = self.board[slot].as_mut()
                        && (s.special_conditions & COND_BURNED) != 0
                    {
                        s.damage += 20;
                        self.pending = OraclePending::CheckupBurnFlip { slot };
                        self.phase = Phase::AwaitChance;
                        self.prompt_kind = PromptKind::None;
                        self.chance_spec = Some(ChanceSpec::FairCoin);
                        self.chance_outcomes = 2;
                        return;
                    }
                }
                3 => {
                    self.checkup_stage = 4;
                    let slot = active_slot(order[0]);
                    if let Some(s) = self.board[slot].as_ref()
                        && (s.special_conditions & COND_ASLEEP) != 0
                    {
                        self.pending = OraclePending::CheckupSleepFlip { slot };
                        self.phase = Phase::AwaitChance;
                        self.prompt_kind = PromptKind::None;
                        self.chance_spec = Some(ChanceSpec::FairCoin);
                        self.chance_outcomes = 2;
                        return;
                    }
                }
                4 => {
                    self.checkup_stage = 5;
                    let slot = active_slot(order[1]);
                    if let Some(s) = self.board[slot].as_ref()
                        && (s.special_conditions & COND_ASLEEP) != 0
                    {
                        self.pending = OraclePending::CheckupSleepFlip { slot };
                        self.phase = Phase::AwaitChance;
                        self.prompt_kind = PromptKind::None;
                        self.chance_spec = Some(ChanceSpec::FairCoin);
                        self.chance_outcomes = 2;
                        return;
                    }
                }
                5 => {
                    let act = active_slot(self.active_seat);
                    if let Some(s) = self.board[act].as_mut() {
                        s.special_conditions &= !COND_PARALYZED;
                    }
                    self.checkup_stage = 6;
                }
                _ => {
                    self.checkup_stage = 0;
                    if !self.resolve_kos(
                        spec,
                        OracleKoWindow::Checkup,
                        OraclePromoteResume::Checkup,
                    ) {
                        self.advance_turn(spec);
                    }
                    return;
                }
            }
        }
    }

    fn resolve_kos(
        &mut self,
        spec: &MatchSpec,
        window: OracleKoWindow,
        resume: OraclePromoteResume,
    ) -> bool {
        let mut kos = Vec::new();
        for (s, maybe_slot) in self.board.iter().enumerate() {
            if let Some(slot) = maybe_slot {
                let def = spec.def(slot.root_def);
                if slot.damage >= def.hp {
                    kos.push((s, if s < 9 { Seat::P0 } else { Seat::P1 }, def.prize_value));
                }
            }
        }
        if kos.is_empty() {
            return false;
        }
        // Remove full KO cohort first.
        for &(s, owner, _) in &kos {
            let slot = self.board[s].take().unwrap();
            if window != OracleKoWindow::Checkup && owner == self.active_seat.opponent() {
                let seat = owner as usize;
                let traits = spec.def(slot.root_def).trait_mask;
                self.flags[seat] |= SEAT_FLAG_KO_BY_OPP_THIS_TURN;
                self.ko_history.ko_traits[seat] |= traits;
                if slot.lethal_attack_damage {
                    self.ko_history.ko_by_attack[seat] = true;
                    self.ko_history.ko_attack_traits[seat] |= traits;
                }
            }
            self.discard[owner as usize].push(slot.root_def);
            self.discard[owner as usize].extend(slot.under_evolutions);
            self.discard[owner as usize].extend(slot.attached_tools);
            self.discard[owner as usize].extend(slot.attached_energy);
        }
        // Award prizes after full cohort removal.
        for &(_, owner, prize_val) in &kos {
            let opp = owner.opponent();
            for _ in 0..prize_val {
                if !self.prizes[opp as usize].is_empty() {
                    let p = self.prizes[opp as usize].remove(0);
                    self.hand[opp as usize].push(p);
                }
            }
        }

        let mut p0_w = 0u8;
        let mut p1_w = 0u8;
        if self.prizes[0].is_empty() {
            p0_w += 1;
        }
        if self.prizes[1].is_empty() {
            p1_w += 1;
        }
        if self.board[active_slot(Seat::P1)].is_none() && self.bench_count(spec, Seat::P1) == 0 {
            p0_w += 1;
        }
        if self.board[active_slot(Seat::P0)].is_none() && self.bench_count(spec, Seat::P0) == 0 {
            p1_w += 1;
        }
        if p0_w > 0 || p1_w > 0 {
            self.outcome = Some(if p0_w > p1_w {
                MatchOutcome::Winner(Seat::P0)
            } else if p1_w > p0_w {
                MatchOutcome::Winner(Seat::P1)
            } else if spec.format.turn_limit == 0 {
                MatchOutcome::SuddenDeathTiebreak
            } else {
                MatchOutcome::Draw
            });
            self.phase = Phase::Terminal;
            self.prompt_kind = PromptKind::None;
            return true;
        }

        let mut mask = 0u8;
        for seat in [Seat::P0, Seat::P1] {
            if self.board[active_slot(seat)].is_none() && self.bench_count(spec, seat) > 0 {
                mask |= 1 << (seat as u8);
            }
        }
        if mask != 0 {
            let first = match window {
                OracleKoWindow::Main => self.active_seat,
                OracleKoWindow::Attack | OracleKoWindow::Checkup => self.active_seat.opponent(),
            };
            self.resume_promotions(spec, mask, first, resume);
            return true;
        }
        false
    }

    fn resume_promotions(
        &mut self,
        spec: &MatchSpec,
        mask: u8,
        first: Seat,
        resume: OraclePromoteResume,
    ) {
        let second = first.opponent();
        let next = if (mask & (1 << (first as u8))) != 0 {
            Some(first)
        } else if (mask & (1 << (second as u8))) != 0 {
            Some(second)
        } else {
            None
        };
        if let Some(seat) = next {
            self.pending = OraclePending::Promote {
                mask,
                first,
                resume,
            };
            self.chooser = seat;
            self.phase = Phase::AwaitPrompt;
            self.prompt_kind = PromptKind::PromoteBenched;
        } else {
            match resume {
                OraclePromoteResume::Attack => {
                    self.checkup_stage = 0;
                    self.run_checkup(spec);
                }
                OraclePromoteResume::Checkup => self.advance_turn(spec),
                OraclePromoteResume::Main => self.enter_main(),
            }
        }
    }

    fn advance_turn(&mut self, spec: &MatchSpec) {
        let ending = self.active_seat;
        let next = ending.opponent();
        self.ko_history.ko_by_attack[ending as usize] = false;
        self.ko_history.ko_traits[ending as usize] = 0;
        self.ko_history.ko_attack_traits[ending as usize] = 0;
        let opp_kod = (self.flags[next as usize] & SEAT_FLAG_KO_BY_OPP_THIS_TURN) != 0;
        self.flags[next as usize] &=
            !(SEAT_FLAG_KO_BY_OPP_THIS_TURN | SEAT_FLAG_KO_DURING_OPP_LAST_TURN);
        if opp_kod {
            self.flags[next as usize] |= SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        }
        self.flags[ending as usize] &=
            !(SEAT_FLAG_KO_BY_OPP_THIS_TURN | SEAT_FLAG_KO_DURING_OPP_LAST_TURN);

        if spec.format.turn_limit > 0 && self.turn >= spec.format.turn_limit {
            self.outcome = Some(MatchOutcome::Draw);
            self.phase = Phase::Terminal;
            self.prompt_kind = PromptKind::None;
            return;
        }
        for body in self.board.iter_mut().flatten() {
            body.moved_to_active_this_turn = false;
        }
        self.turn += 1;
        self.active_seat = next;
        self.chooser = next;
        self.start_turn(spec);
    }

    fn start_turn(&mut self, _spec: &MatchSpec) {
        let s = self.active_seat;
        self.item_locks.retain(|l| l.expiry_turn > self.turn);
        let keep_ko = self.flags[s as usize] & SEAT_FLAG_KO_DURING_OPP_LAST_TURN;
        self.flags[s as usize] = keep_ko;
        self.ability_group_used[s as usize] = 0;
        for idx in seat_slots(s) {
            if let Some(slot) = self.board[idx].as_mut() {
                slot.ability_used = false;
            }
        }
        if self.deck[s as usize].is_empty() {
            self.outcome = Some(MatchOutcome::Winner(s.opponent()));
            self.phase = Phase::Terminal;
            self.prompt_kind = PromptKind::None;
        } else {
            let c = self.deck_pop_front(s);
            self.hand[s as usize].push(c);
            self.enter_main();
        }
    }

    fn enter_main(&mut self) {
        self.phase = Phase::Main;
        self.chooser = self.active_seat;
        self.prompt_kind = PromptKind::MainAction;
    }

    fn draw(&mut self, seat: Seat, count: usize) -> usize {
        let mut n = 0usize;
        for _ in 0..count {
            if !self.deck[seat as usize].is_empty() {
                let c = self.deck_pop_front(seat);
                self.hand[seat as usize].push(c);
                n += 1;
            }
        }
        n
    }

    fn push_public_event(&mut self, ev: PublicEvent) {
        if self.public_events.len() == prizeline_core::MAX_EVENTS {
            self.public_events.remove(0);
        }
        self.public_events.push(ev);
    }

    fn alloc_inc(&mut self) -> u16 {
        let id = self.next_incarnation;
        self.next_incarnation += 1;
        id
    }

    fn first_open_bench(&self, spec: &MatchSpec, seat: Seat) -> Option<usize> {
        for b in 0..(spec.format.bench_limit as usize) {
            let s = bench_slot(seat, b);
            if self.board[s].is_none() {
                return Some(s);
            }
        }
        None
    }

    fn bench_count(&self, spec: &MatchSpec, seat: Seat) -> usize {
        (0..(spec.format.bench_limit as usize))
            .filter(|&b| self.board[bench_slot(seat, b)].is_some())
            .count()
    }

    fn effect_playable(&self, spec: &MatchSpec, seat: Seat, eff: Option<SimpleEffect>) -> bool {
        let Some(e) = eff else {
            return true;
        };
        match e {
            SimpleEffect::Draw { .. }
            | SimpleEffect::TopDeckSplit { .. }
            | SimpleEffect::SearchDeckToHand { .. } => !self.deck[seat as usize].is_empty(),
            SimpleEffect::ShuffleHandAndDraw { .. } => {
                !self.hand[seat as usize].is_empty() || !self.deck[seat as usize].is_empty()
            }
            SimpleEffect::SearchDeckToBench { .. } => {
                !self.deck[seat as usize].is_empty() && self.first_open_bench(spec, seat).is_some()
            }
            SimpleEffect::SwitchOpponentActive => self.bench_count(spec, seat.opponent()) > 0,
            SimpleEffect::CoinFlipDiscardOppEnergy => seat_slots(seat.opponent()).any(|s| {
                self.board[s]
                    .as_ref()
                    .is_some_and(|sl| !sl.attached_energy.is_empty())
            }),
            SimpleEffect::HealActive { .. } => self.board[active_slot(seat)]
                .as_ref()
                .is_some_and(|sl| sl.damage > 0),
        }
    }

    fn energy_pool(&self, spec: &MatchSpec, slot: &OracleSlot) -> [u8; Element::COUNT] {
        let mut pool = [0u8; Element::COUNT];
        for &d in &slot.attached_energy {
            let def = spec.def(d);
            pool[def.energy_provides as usize] += def.energy_amount;
        }
        pool
    }

    fn retreat_cost(&self, spec: &MatchSpec, slot: &OracleSlot) -> u8 {
        let mut cost = spec.def(slot.root_def).retreat_cost;
        for &d in &slot.attached_tools {
            if let PassiveEffect::RetreatCostReduction { amount } = spec.def(d).passive {
                cost = cost.saturating_sub(amount);
            }
        }
        cost
    }
}

impl OracleSlot {
    fn take_attack_damage(&mut self, amount: u16, hp: u16) {
        let prior = self.damage;
        self.damage = self.damage.saturating_add(amount);
        self.lethal_attack_damage |= prior < hp && self.damage >= hp;
    }

    fn new_basic(
        incarnation: u16,
        root_def: CardDefId,
        turn_entered: u16,
        face_down_owner: Option<Seat>,
    ) -> Self {
        Self {
            incarnation,
            root_def,
            face_down_owner,
            under_evolutions: Vec::new(),
            attached_energy: Vec::new(),
            attached_tools: Vec::new(),
            damage: 0,
            lethal_attack_damage: false,
            special_conditions: 0,
            turn_entered,
            moved_to_active_this_turn: false,
            ability_used: false,
        }
    }
}

fn seat_slots(seat: Seat) -> core::ops::Range<usize> {
    match seat {
        Seat::P0 => 0..9,
        Seat::P1 => 9..18,
    }
}

fn remove_one(vec: &mut Vec<CardDefId>, target: CardDefId) {
    let pos = vec
        .iter()
        .position(|&x| x == target)
        .expect("oracle card must exist");
    vec.remove(pos);
}
