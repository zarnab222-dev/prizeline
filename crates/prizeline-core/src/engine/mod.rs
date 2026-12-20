//! Resumable rules kernel FSM (`advance`, `legal_actions`, `fill_legal_actions`,
//! `apply_action`, `apply_verified_action`, `apply_chance`, `sample_chance`).
//!
//! Unified contract for both simulation and exact search: every random branch
//! surfaces as `StepOutcome::Chance { spec, outcomes }`.

use crate::bytecode::{PickZone, TriggerKind};
use crate::rng::{RngDomain, keyed_u64};
use crate::spec::{
    AttackDef, AttackEffect, CardDefId, CardFilter, MatchSpec, PassiveEffect, SimpleEffect, Stage,
    Supertype, TrainerKind,
};
use crate::state::{
    COND_ASLEEP, COND_BURNED, COND_CONFUSED, COND_PARALYZED, COND_POISON_HEAVY, COND_POISONED,
    ChanceKind, Effect16, HEAVY_POISON_COUNTERS,
    EffectKind, Frame32, MatchState, NONE_U8, PUB_EVENT_MULLIGAN_REVEAL, PUB_EVENT_SEARCH_REVEAL,
    Phase, PromptKind, REVEAL_P0, REVEAL_P1, REVEAL_PUBLIC, SEAT_FLAG_ENERGY_ATTACHED,
    SEAT_FLAG_KO_BY_OPP_THIS_TURN, SEAT_FLAG_KO_DURING_OPP_LAST_TURN, SEAT_FLAG_RETREATED,
    SEAT_FLAG_STADIUM_PLAYED, SEAT_FLAG_SUPPORTER_PLAYED, Zone, active_slot, bench_slot, deck_pile,
    discard_pile, hand_pile, is_active_slot, prize_pile, reveal_bit_for, reveal_pile,
    seat_slot_range, shuffle_buf_pile, slot_owner,
};
use crate::state::{PRIZE_REDUCTION_USED, STADIUM_ABILITY_USED};
use crate::view::{Action, ActionList};
use crate::vm::VmContext;
use crate::{CardId, ChanceSpec, MAX_CARDS, MAX_FRAMES, MatchOutcome, Seat, StepOutcome};

mod legal;
mod apply;
mod combat;
mod turn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepError {
    NotAtDecision,
    NotAtChance,
    IllegalAction(Action),
    InvalidChanceOutcome { got: u16, max: u16 },
    MatchAlreadyTerminal,
    /// A bytecode program exhausted a bounded kernel resource.
    ResolutionLimit(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KoWindow {
    Main,
    Attack,
    Checkup,
}

/// Frame resume tags for multi-step prompts & chance continuations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum ResumeTag {
    None = 0,
    AfterAttack = 1,
    AttackConfusedFlip = 2,
    AttackBonusFlip = 3,
    AttackBenchSnipe = 4,
    AttackBenchCounters = 5,
    AttackSwitchSelf = 6,
    TrainerSwitchOpp = 7,
    TrainerHammerFlip = 8,
    TrainerHammerDiscardSlot = 9,
    TrainerHammerDiscardCard = 10,
    DeckSearchHand = 11,
    DeckSearchBench = 12,
    TopDeckSplit = 13,
    AfterCheckupPromote = 14,
    AfterMainPromote = 15,
    RetreatPayEnergy = 16,
    ShuffleThenDraw = 17,
    ShuffleThenMain = 18,
    VmExec = 19,
    VmConfirmTrigger = 20,
    AttackDamage = 21,
    EndTriggerSet = 22,
    EndDiscardSet = 23,
    AfterEndEffect = 24,
    PrivateSelection = 25,
    TriggerOrder = 26,
    AttackPayment = 27,
}

impl ResumeTag {
    pub(crate) const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::AfterAttack,
            2 => Self::AttackConfusedFlip,
            3 => Self::AttackBonusFlip,
            4 => Self::AttackBenchSnipe,
            5 => Self::AttackBenchCounters,
            6 => Self::AttackSwitchSelf,
            7 => Self::TrainerSwitchOpp,
            8 => Self::TrainerHammerFlip,
            9 => Self::TrainerHammerDiscardSlot,
            10 => Self::TrainerHammerDiscardCard,
            11 => Self::DeckSearchHand,
            12 => Self::DeckSearchBench,
            13 => Self::TopDeckSplit,
            14 => Self::AfterCheckupPromote,
            15 => Self::AfterMainPromote,
            16 => Self::RetreatPayEnergy,
            17 => Self::ShuffleThenDraw,
            18 => Self::ShuffleThenMain,
            19 => Self::VmExec,
            20 => Self::VmConfirmTrigger,
            21 => Self::AttackDamage,
            22 => Self::EndTriggerSet,
            23 => Self::EndDiscardSet,
            24 => Self::AfterEndEffect,
            25 => Self::PrivateSelection,
            26 => Self::TriggerOrder,
            27 => Self::AttackPayment,
            _ => Self::None,
        }
    }
}

impl Action {
    /// Invoke the shared activated ability using the non-creature slot sentinel.
    pub const USE_STADIUM_ABILITY: Self = Self::UseAbility { slot: NONE_U8 };
}

impl MatchState {
    /// Advance deterministic kernel transitions until the next `Decision`,
    /// `Chance`, or `Terminal` boundary.
    pub fn advance(&mut self, spec: &MatchSpec) -> StepOutcome {
        loop {
            if spec.defers_trainer_discard()
                && !matches!(self.phase(), Phase::AwaitPrompt | Phase::AwaitChance)
            {
                // Native effects that end straight in `Main` finish their Trainer here.
                self.commit_resolving_trainer();
            }
            if matches!(
                self.phase(),
                Phase::Main | Phase::Checkup | Phase::TurnStartDraw
            ) || (self.phase() == Phase::AwaitPrompt
                && self.header.prompt_kind == PromptKind::PromoteBenched as u8)
            {
                self.update_bench_limits(spec);
                let priority = self.scratch[crate::state::BENCH_DISCARD_PRIORITY];
                let first = priority
                    .checked_sub(1)
                    .map_or(self.active_seat(), Seat::from_u8);
                for seat in [first, first.opponent()] {
                    if self.bench_count(seat) > self.current_bench_limit(spec, seat) as usize {
                        let mut resume = Frame32::default();
                        resume.flags[..3].copy_from_slice(&[
                            self.header.phase,
                            self.header.prompt_kind,
                            self.header.chooser,
                        ]);
                        self.push_frame(resume);
                        self.await_prompt(seat, PromptKind::DiscardExcessBench);
                        return StepOutcome::Decision { chooser: seat };
                    }
                }
                self.scratch[crate::state::BENCH_DISCARD_PRIORITY] = 0;
            }
            match self.phase() {
                Phase::Terminal => {
                    return StepOutcome::Terminal {
                        outcome: self.outcome().expect("terminal state must have outcome"),
                    };
                }
                Phase::SetupOpening => {
                    self.await_chance(ChanceKind::SetupShuffleAndDeal, 1);
                    return StepOutcome::Chance {
                        spec: ChanceSpec::OpeningDeal,
                        outcomes: 1,
                    };
                }
                Phase::SetupChooseActive => {
                    self.header.prompt_kind = PromptKind::SetupActive as u8;
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::SetupChooseBench => {
                    self.header.prompt_kind = PromptKind::SetupBench as u8;
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::SetupDealPrizes => {
                    if self.deal_prizes_and_maybe_prompt_mulligan(spec) {
                        return StepOutcome::Decision {
                            chooser: self.chooser(),
                        };
                    }
                    self.finish_setup_into_turn_one();
                }
                Phase::TurnStartDraw => {
                    self.start_turn_and_draw(spec);
                }
                Phase::Main => {
                    self.header.prompt_kind = PromptKind::MainAction as u8;
                    self.header.chooser = self.header.active_seat;
                    return StepOutcome::Decision {
                        chooser: self.active_seat(),
                    };
                }
                Phase::AwaitPrompt => {
                    return StepOutcome::Decision {
                        chooser: self.chooser(),
                    };
                }
                Phase::AwaitChance => {
                    self.header.prompt_kind = PromptKind::None as u8;
                    return StepOutcome::Chance {
                        spec: self.current_chance_spec(),
                        outcomes: self.header.chance_outcomes,
                    };
                }
                Phase::Checkup => {
                    self.run_checkup(spec);
                }
            }
        }
    }

    fn current_chance_spec(&self) -> ChanceSpec {
        match ChanceKind::from_u8(self.header.chance_kind) {
            ChanceKind::SetupShuffleAndDeal | ChanceKind::SetupRedraw => ChanceSpec::OpeningDeal,
            ChanceKind::ShuffleDeck => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle {
                    seat,
                    pile_len: self.piles[deck_pile(seat)].len,
                }
            }
            ChanceKind::ShuffleHandToBottom => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle {
                    seat,
                    pile_len: self.piles[shuffle_buf_pile(seat)].len,
                }
            }
            ChanceKind::ShufflePrizesToBottom => {
                let seat = self.pending_shuffle_seat();
                ChanceSpec::MacroShuffle { seat, pile_len: self.piles[prize_pile(seat)].len }
            }
            ChanceKind::VmRandomHandDiscard => ChanceSpec::UniformChoice,
            _ => ChanceSpec::FairCoin,
        }
    }

    pub(crate) fn push_frame(&mut self, frame: Frame32) {
        let idx = self.header.frame_len as usize;
        assert!(idx < MAX_FRAMES, "MatchState frame stack overflow");
        self.frames[idx] = frame;
        self.header.frame_len += 1;
    }

    pub(crate) fn pop_frame(&mut self) -> Option<Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        self.header.frame_len -= 1;
        let idx = self.header.frame_len as usize;
        let f = self.frames[idx];
        self.frames[idx] = Frame32::default();
        Some(f)
    }

    pub(crate) fn top_frame(&self) -> Option<&Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        Some(&self.frames[(self.header.frame_len - 1) as usize])
    }

    pub(crate) fn top_frame_mut(&mut self) -> Option<&mut Frame32> {
        if self.header.frame_len == 0 {
            return None;
        }
        Some(&mut self.frames[(self.header.frame_len - 1) as usize])
    }

    pub fn total_card_count(&self) -> usize {
        self.header.card_count as usize
    }

    /// Gated oracle-support inspection helper (unavailable in production policy/env crates).
    #[cfg(any(test, feature = "oracle-support"))]
    pub fn debug_pile_card_defs(&self, spec: &MatchSpec, pile_idx: usize) -> Vec<CardDefId> {
        let mut buf = [CardId(0); MAX_CARDS];
        let n = self.collect_pile(pile_idx, &mut buf);
        buf[..n].iter().map(|&c| spec.def_id_of(c)).collect()
    }
}

pub(crate) fn encode_filter(filter: CardFilter) -> (u8, u32) {
    match filter {
        CardFilter::Pred(id) => (43, u32::from(id)),
        CardFilter::Any => (0, 0),
        CardFilter::AnyCreature => (1, 0),
        CardFilter::BasicCreature { max_hp } => (2, u32::from(max_hp.unwrap_or(0))),
        CardFilter::BasicCreatureOfElement { element } => (3, element as u32),
        CardFilter::StageCreature { stage } => (4, stage as u32),
        CardFilter::EvolutionCreature => (5, 0),
        CardFilter::NonRuleBoxCreature => (6, 0),
        CardFilter::NonRuleBoxOrBasicEnergy => (7, 0),
        CardFilter::CreatureOrBasicEnergy => (8, 0),
        CardFilter::AnyTrainer => (9, 0),
        CardFilter::Item => (10, 0),
        CardFilter::Supporter => (11, 0),
        CardFilter::BasicEnergy => (12, 0),
        CardFilter::AnyEnergy => (13, 0),
        CardFilter::BasicEnergyOfElement(elem) => (14, elem as u32),
        CardFilter::BasicEnergyOfEitherElement(a, b) => (44, a as u32 | (b as u32) << 8),
        CardFilter::BasicCreatureOrBasicEnergyOfElement(elem) => (15, elem as u32),
        CardFilter::RuleBoxCreature => (16, 0),
        CardFilter::Tool => (17, 0),
        CardFilter::Stadium => (18, 0),
        CardFilter::HasTrait(mask) => (19, mask),
        CardFilter::SameSpeciesAsSource => (20, 0),
        CardFilter::CreatureWithTraitOrBasicEnergyOfElement(mask, elem) => {
            (21 + elem as u8, mask)
        }
        CardFilter::CreatureOfElement(elem) => (31, elem as u32),
        CardFilter::EvolutionOfElement(elem) => (32, elem as u32),
        CardFilter::CreatureOrStadiumOfElement(elem) => (33, elem as u32),
        CardFilter::CreatureOrBasicEnergyOfElement(elem) => (34, elem as u32),
        CardFilter::SpecialEnergy => (35, 0),
        CardFilter::EnergyProviding(elem) => (36, elem as u32),
        CardFilter::HasSpecies(id) => (37, u32::from(id)),
        CardFilter::BasicCreatureWithTrait(mask) => (38, mask),
        CardFilter::CreatureWithTrait(mask) => (39, mask),
        CardFilter::SupporterWithTrait(mask) => (40, mask),
        CardFilter::SupporterOrStadium => (41, 0),
        CardFilter::BasicCreatureMaxHpOfElement { element, max_hp } => (42, (u32::from(max_hp) << 8) | element as u32),
    }
}

pub(crate) fn decode_filter(tag: u8, param: u32) -> CardFilter {
    use crate::spec::Element;
    let element_of = |code: u32| match code {
        1 => Element::Grass,
        2 => Element::Fire,
        3 => Element::Water,
        4 => Element::Lightning,
        5 => Element::Psychic,
        6 => Element::Fighting,
        7 => Element::Darkness,
        8 => Element::Metal,
        9 => Element::Dragon,
        _ => Element::Colorless,
    };
    let element = element_of(param);
    match tag {
        43 => CardFilter::Pred(param as u16),
        1 => CardFilter::AnyCreature,
        2 => CardFilter::BasicCreature {
            max_hp: if param == 0 { None } else { Some(param as u16) },
        },
        3 => CardFilter::BasicCreatureOfElement {
            element,
        },
        4 => CardFilter::StageCreature {
            stage: match param {
                1 => Stage::Stage1,
                2 => Stage::Stage2,
                _ => Stage::Basic,
            },
        },
        5 => CardFilter::EvolutionCreature,
        6 => CardFilter::NonRuleBoxCreature,
        7 => CardFilter::NonRuleBoxOrBasicEnergy,
        8 => CardFilter::CreatureOrBasicEnergy,
        9 => CardFilter::AnyTrainer,
        10 => CardFilter::Item,
        11 => CardFilter::Supporter,
        12 => CardFilter::BasicEnergy,
        13 => CardFilter::AnyEnergy,
        14 => CardFilter::BasicEnergyOfElement(element),
        15 => CardFilter::BasicCreatureOrBasicEnergyOfElement(element),
        16 => CardFilter::RuleBoxCreature,
        17 => CardFilter::Tool,
        18 => CardFilter::Stadium,
        19 => CardFilter::HasTrait(param),
        20 => CardFilter::SameSpeciesAsSource,
        21..=30 => CardFilter::CreatureWithTraitOrBasicEnergyOfElement(
            param,
            element_of(u32::from(tag - 21)),
        ),
        31 => CardFilter::CreatureOfElement(element),
        32 => CardFilter::EvolutionOfElement(element),
        33 => CardFilter::CreatureOrStadiumOfElement(element),
        34 => CardFilter::CreatureOrBasicEnergyOfElement(element),
        35 => CardFilter::SpecialEnergy,
        36 => CardFilter::EnergyProviding(element),
        37 => CardFilter::HasSpecies(param as u16),
        38 => CardFilter::BasicCreatureWithTrait(param),
        39 => CardFilter::CreatureWithTrait(param),
        40 => CardFilter::SupporterWithTrait(param),
        41 => CardFilter::SupporterOrStadium,
        44 => CardFilter::BasicEnergyOfEitherElement(element_of(param & 0xff), element_of(param >> 8)),
        42 => CardFilter::BasicCreatureMaxHpOfElement { element: element_of(param & 0xff), max_hp: (param >> 8) as u16 },
        _ => CardFilter::Any,
    }
}

/// Episode-domain constant isolating CRN nonce streams from per-episode streams.
const CRN_NONCE_EPISODE: u64 = 0xC4A1_1CE5_0DD5_EED5;
