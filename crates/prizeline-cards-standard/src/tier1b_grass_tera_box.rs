//! M3 shard 3: Tier 1b Grass / Tera / box staples.
//!
//! Every card here is authored independently from the public printed card data
//! cited in its `ruling_ref` and the official 2026-02 rulebook. A card is only
//! registered when every printed effect maps exactly onto an existing IR
//! primitive; cards that would need an approximation are left out of the shard
//! rather than authored with altered mechanics.

use crate::author::{CardDraft, attack, cost_c, pick, plain_attack, prog};
use crate::{PrintingAlias, StandardCardEntry, card_ref};
use prizeline_core::bytecode::HostLockKind;
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, EnergyKind, TrainerKind,
};

const BASIC_ENERGY: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "MEE",
    canonical_number: "",
    supertype: CardSupertype::Energy,
    stage: None,
    trainer_kind: None,
    energy_kind: Some(EnergyKind::Basic),
    element: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: card_ref("", ""),
};

const BASIC_CREATURE: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    energy_kind: None,
    canonical_set: "",
    ..BASIC_ENERGY
};

const TRAINER: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    energy_kind: None,
    canonical_set: "",
    ..BASIC_ENERGY
};

pub const ENTRIES: &[StandardCardEntry] = &[
    // --- Basic Energy ---
    StandardCardEntry {
        canonical_name: "Grass Energy",
        canonical_number: "9",
        element: Some(ElementType::Grass),
        provenance: card_ref(
            "limitless:MEE/9; official-rulebook-2026-02",
            "Basic Grass Energy",
        ),
        ..BASIC_ENERGY
    },
    StandardCardEntry {
        canonical_name: "Water Energy",
        canonical_number: "11",
        element: Some(ElementType::Water),
        provenance: card_ref(
            "limitless:MEE/11; official-rulebook-2026-02",
            "Basic Water Energy",
        ),
        ..BASIC_ENERGY
    },
    StandardCardEntry {
        canonical_name: "Lightning Energy",
        canonical_number: "12",
        element: Some(ElementType::Lightning),
        provenance: card_ref(
            "limitless:MEE/12; official-rulebook-2026-02",
            "Basic Lightning Energy",
        ),
        ..BASIC_ENERGY
    },
    // --- Pokemon ---
    StandardCardEntry {
        canonical_name: "Latias ex",
        canonical_set: "SSP",
        canonical_number: "76",
        element: Some(ElementType::Psychic),
        hp: 210,
        prize_value: 2,
        has_rule_box: true,
        categories: &[
            EffectCategory::ContinuousStatModifier,
            EffectCategory::ActiveAttackDamage,
            EffectCategory::PlayRestrictionLock,
        ],
        provenance: card_ref(
            "limitless:SSP/76; official-rulebook-2026-02",
            "Owner's Basic Pokemon retreat for free; 200 damage then this Pokemon cannot attack on its owner's next turn",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Chikorita",
        canonical_set: "MEG",
        canonical_number: "8",
        element: Some(ElementType::Grass),
        hp: 70,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: card_ref(
            "limitless:MEG/8; official-rulebook-2026-02",
            "Basic Grass Pokemon; one vanilla 20-damage attack",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "TWM",
        canonical_number: "17",
        element: Some(ElementType::Grass),
        hp: 40,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::CoinFlipChance,
        ],
        provenance: card_ref(
            "limitless:TWM/17; official-rulebook-2026-02",
            "Grass printing: 10 damage, plus 20 more on a heads coin flip",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Applin",
        canonical_set: "TWM",
        canonical_number: "126",
        element: Some(ElementType::Dragon),
        hp: 40,
        categories: &[
            EffectCategory::DeckSearchAndShuffle,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: card_ref(
            "limitless:TWM/126; official-rulebook-2026-02",
            "Dragon printing: attack searching the deck for 1 Pokemon to hand, plus a vanilla 30-damage attack",
        ),
        ..BASIC_CREATURE
    },
    // --- Stadiums ---
    StandardCardEntry {
        canonical_name: "Area Zero Underdepths",
        canonical_set: "SCR",
        canonical_number: "131",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:SCR/131; official-rulebook-2026-02",
            "Stadium: a player with a Tera Pokemon in play may have 8 Benched Pokemon; excess is discarded down to 5 when that stops applying",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Forest of Vitality",
        canonical_set: "MEG",
        canonical_number: "117",
        trainer_kind: Some(TrainerKind::Stadium),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:MEG/117; official-rulebook-2026-02",
            "Stadium: Grass Pokemon may evolve into Grass Pokemon the turn they enter play, except on a player's first turn",
        ),
        ..TRAINER
    },
    // --- Items ---
    StandardCardEntry {
        canonical_name: "Energy Switch",
        canonical_set: "MEG",
        canonical_number: "115",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:MEG/115; official-rulebook-2026-02",
            "Move 1 Basic Energy from one of the player's Pokemon to another of their Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Switch",
        canonical_set: "MEG",
        canonical_number: "130",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::SwitchActive],
        provenance: card_ref(
            "limitless:MEG/130; official-rulebook-2026-02",
            "Exchange the player's Active Pokemon with 1 of their Benched Pokemon",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Energy Retrieval",
        canonical_set: "SVI",
        canonical_number: "171",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DiscardRecovery],
        provenance: card_ref(
            "limitless:SVI/171; official-rulebook-2026-02",
            "Recover up to 2 Basic Energy from discard pile to hand",
        ),
        ..TRAINER
    },
    StandardCardEntry {
        canonical_name: "Adventure Lantern",
        canonical_set: "DLR",
        canonical_number: "90",
        trainer_kind: Some(TrainerKind::Item),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:DLR/90; official-rulebook-2026-02",
            "Search deck for 1 Basic Fire Energy and 1 Basic Lightning Energy to hand, then shuffle",
        ),
        ..TRAINER
    },
    // --- Tools ---
    StandardCardEntry {
        canonical_name: "Hero's Cape",
        canonical_set: "TEF",
        canonical_number: "152",
        trainer_kind: Some(TrainerKind::Tool),
        is_ace_spec: true,
        categories: &[EffectCategory::ContinuousStatModifier],
        provenance: card_ref(
            "limitless:TEF/152; official-rulebook-2026-02",
            "ACE SPEC Tool: the attached Pokemon has 100 more maximum HP",
        ),
        ..TRAINER
    },
    // --- Supporters ---
    StandardCardEntry {
        canonical_name: "Cyrano",
        canonical_set: "SSP",
        canonical_number: "170",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: card_ref(
            "limitless:SSP/170; official-rulebook-2026-02",
            "Search deck for up to 3 Pokemon ex to hand, then shuffle",
        ),
        ..TRAINER
    },
];

const fn alias(
    set: &'static str,
    number: &'static str,
    canonical_set: &'static str,
    canonical_number: &'static str,
) -> PrintingAlias {
    PrintingAlias {
        set,
        number,
        canonical_set,
        canonical_number,
    }
}

/// Functional reprints, each verified against the canonical printing's public print list.
pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    // Grass Energy
    alias("MEE", "1", "MEE", "9"),
    alias("SVE", "1", "MEE", "9"),
    alias("SVE", "9", "MEE", "9"),
    // Water Energy
    alias("MEE", "3", "MEE", "11"),
    alias("SVE", "3", "MEE", "11"),
    alias("SVE", "11", "MEE", "11"),
    // Lightning Energy
    alias("MEE", "4", "MEE", "12"),
    alias("SVE", "4", "MEE", "12"),
    alias("SVE", "12", "MEE", "12"),
    // Latias ex
    alias("SSP", "220", "SSP", "76"),
    alias("SSP", "239", "SSP", "76"),
    // Chikorita
    alias("MEP", "69", "MEG", "8"),
    // Applin (Dragon printing)
    alias("TWM", "185", "TWM", "126"),
    // Area Zero Underdepths
    alias("SCR", "174", "SCR", "131"),
    alias("PRE", "94", "SCR", "131"),
    // Forest of Vitality
    alias("ASC", "188", "MEG", "117"),
    alias("POR", "109", "MEG", "117"),
    // Energy Switch
    alias("SVI", "173", "MEG", "115"),
    alias("PBL", "107", "MEG", "115"),
    alias("CRZ", "129", "MEG", "115"),
    alias("SIT", "212", "MEG", "115"),
    alias("SSH", "162", "MEG", "115"),
    // Switch
    alias("SVI", "194", "MEG", "130"),
    alias("MEW", "206", "MEG", "130"),
    alias("PFL", "123", "MEG", "130"),
    alias("30C", "127", "MEG", "130"),
    alias("CRZ", "144", "MEG", "130"),
    alias("SSH", "183", "MEG", "130"),
    // Energy Retrieval
    alias("WHT", "82", "SVI", "171"),
    alias("CRI", "108", "SVI", "171"),
    alias("CRZ", "127", "SVI", "171"),
    alias("SSH", "160", "SVI", "171"),
    // Cyrano
    alias("SSP", "230", "SSP", "170"),
    // Adventure Lantern
    alias("DLR", "126", "DLR", "90"),
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic};
    use RelSeat::Actor;

    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match (entry.canonical_name, entry.canonical_number) {
            ("Grass Energy" | "Water Energy" | "Lightning Energy", _) => CardDraft::default(),
            // --- Pokemon ---
            ("Latias ex", _) => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 2,
                passive: PassiveEffect::ZeroRetreatForBoardFilter {
                    filter: BoardFilter::Basic,
                    both_players: false,
                },
                // Lasting effects expire at the start of turn `now + turns_ahead`, so 3
                // spans the owner's next turn and is gone by the one after it.
                attacks: vec![attack(EnergyCost::single(Psychic, 2, 1), 200, |b| {
                    b.deal_active_damage(200)
                        .apply_host_lock(HostLockKind::CantAttack, 3);
                })?],
                ..CardDraft::default()
            },
            ("Chikorita", _) => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![plain_attack(EnergyCost::single(Grass, 1, 0), 20)?],
                ..CardDraft::default()
            },
            ("Applin", "17") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Grass, 1, 0), 10, |b| {
                    b.coin_flip(
                        |b| {
                            b.deal_active_damage(30);
                        },
                        |b| {
                            b.deal_active_damage(10);
                        },
                    );
                })?],
                ..CardDraft::default()
            },
            ("Applin", "126") => CardDraft {
                retreat: 1,
                attacks: vec![
                    attack(cost_c(1), 0, |b| {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::AnyCreature,
                            0,
                            1,
                            PickDest::ActorHand,
                            true,
                        );
                        b.shuffle_deck(Actor);
                    })?,
                    plain_attack(EnergyCost::dual(Grass, 1, Fire, 1, 0), 30)?,
                ],
                ..CardDraft::default()
            },
            // --- Stadiums ---
            ("Area Zero Underdepths", _) => CardDraft {
                passive: PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 },
                ..CardDraft::default()
            },
            ("Forest of Vitality", _) => CardDraft {
                passive: PassiveEffect::AllowSameTurnEvolution { element: Grass },
                ..CardDraft::default()
            },
            // --- Items ---
            ("Energy Switch", _) => CardDraft {
                trainer: Some(prog(|b| {
                    b.preconditions([
                        Condition::HasBenchCreature(Actor),
                        Condition::HasBoardMatching {
                            seat: Actor,
                            filter: BoardFilter::HasAttachedEnergy {
                                special_only: false,
                            },
                        },
                    ])
                    .move_attached_energy(true);
                })?),
                ..CardDraft::default()
            },
            ("Switch", _) => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasBenchCreature(Actor))
                        .switch_active(Actor);
                })?),
                ..CardDraft::default()
            },
            ("Energy Retrieval", _) => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::HasZoneMatching {
                        seat: Actor,
                        zone: PickZone::Discard,
                        filter: CardFilter::BasicEnergy,
                        min: 1,
                    });
                    pick(
                        b,
                        PickZone::Discard,
                        CardFilter::BasicEnergy,
                        1,
                        2,
                        PickDest::ActorHand,
                        true,
                    );
                })?),
                ..CardDraft::default()
            },
            ("Adventure Lantern", _) => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    for element in [Fire, Lightning] {
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::BasicEnergyOfElement(element),
                            0,
                            1,
                            PickDest::ActorHand,
                            true,
                        );
                    }
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            // --- Tools ---
            ("Hero's Cape", _) => CardDraft {
                passive: PassiveEffect::MaxHpBonus { amount: 100 },
                ..CardDraft::default()
            },
            // --- Supporters ---
            // Every Rule Box Pokemon legal under the 2026-02 Standard rotation is a
            // Pokemon ex, so the Rule Box filter selects exactly the printed targets.
            ("Cyrano", _) => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Deck,
                        CardFilter::RuleBoxCreature,
                        0,
                        3,
                        PickDest::ActorHand,
                        true,
                    );
                    b.shuffle_deck(Actor);
                })?),
                ..CardDraft::default()
            },
            _ => return Ok(None),
        }))
    })();

    built.transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::author::{compile_shards, compile_standard_card_pool};
    use crate::worlds_2026::{CompiledCardPool, card_def_id, resolved_deck_def_ids};
    use crate::{
        CardShard, DecklistError, PrintingId, SHARDS, all_standard_cards, lookup_card,
        parse_and_validate_standard_deck, resolve_printing,
    };
    use prizeline_core::{
        Action, BoardSlotView, CardDefId, ChanceSpec, FormatConfig, Instr, MatchOutcome, MatchSpec,
        MatchState, Phase, PromptKind, Seat, Stage, StepOutcome, Supertype, active_slot,
        bench_slot, deck_pile, hand_pile,
    };
    use prizeline_dsl::{render_program_text, verify_program};

    // -----------------------------------------------------------------------
    // Harness: positions are reached only through public kernel transitions
    // from `MatchState::new_initial`, with `verify_invariants()` after every
    // step. Decks are shrunk (deck size / prize count only) so a bounded,
    // deterministic seed scan reaches each scripted position; every in-turn
    // rule stays `STANDARD_2026_02`.
    // -----------------------------------------------------------------------

    const P0: Seat = Seat::P0;
    const P1: Seat = Seat::P1;
    const A0: u8 = active_slot(P0) as u8;
    const A1: u8 = active_slot(P1) as u8;
    const SEED_SCAN: u64 = 4_000;

    const fn bench(seat: Seat, idx: usize) -> u8 {
        bench_slot(seat, idx) as u8
    }

    fn pool() -> CompiledCardPool {
        compile_standard_card_pool().expect("standard pool compiles")
    }

    fn printing_id(set: &str, number: &str) -> CardDefId {
        let idx = resolve_printing(&PrintingId::new(set, number))
            .unwrap_or_else(|| panic!("unregistered printing {set} {number}"));
        CardDefId(idx as u16)
    }

    /// Shard cards resolve through their own printing; Worlds-pool cards by name.
    fn id(name: &str) -> CardDefId {
        let mine: Vec<_> = ENTRIES
            .iter()
            .filter(|e| e.canonical_name == name)
            .collect();
        match mine.as_slice() {
            [entry] => printing_id(entry.canonical_set, entry.canonical_number),
            [] => card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}")),
            _ => panic!("{name} has several printings in this shard; use printing_id"),
        }
    }

    type Deck<'a> = &'a [(CardDefId, usize)];

    fn spec_from(pool: CompiledCardPool, prizes: u8, p0: Deck, p1: Deck) -> MatchSpec {
        let expand = |parts: Deck| -> Vec<CardDefId> {
            parts
                .iter()
                .flat_map(|&(def, n)| std::iter::repeat_n(def, n))
                .collect()
        };
        let (p0, p1) = (expand(p0), expand(p1));
        let format = FormatConfig {
            deck_size_per_seat: u8::try_from(p0.len()).expect("deck size"),
            prizes_per_seat: prizes,
            ..FormatConfig::STANDARD_2026_02
        };
        MatchSpec::with_programs(format, pool.card_defs, pool.programs, &p0, &p1)
            .expect("scripted spec")
    }

    fn spec(prizes: u8, p0: Deck, p1: Deck) -> MatchSpec {
        spec_from(pool(), prizes, p0, p1)
    }

    /// First seed whose deal supports the script. `build` returns `Err` only to
    /// reject a deal (missing cards); mechanic expectations inside it are asserts.
    fn scan<T>(what: &str, build: impl Fn(u64) -> Result<T, String>) -> T {
        let mut last = String::new();
        for seed in 0..SEED_SCAN {
            match build(seed) {
                Ok(v) => return v,
                Err(e) => last = e,
            }
        }
        panic!("[{what}] no seed in 0..{SEED_SCAN} supports the script; last rejection: {last}")
    }

    struct Game<'a> {
        spec: &'a MatchSpec,
        st: MatchState,
        out: StepOutcome,
    }

    impl<'a> Game<'a> {
        /// Opening shuffle + deal; rejects mulligans so setups stay canonical.
        fn deal(spec: &'a MatchSpec, seed: u64) -> Result<Self, String> {
            let mut st = MatchState::new_initial(spec, seed, 0, P0);
            st.verify_invariants().map_err(|e| format!("{e:?}"))?;
            st.advance(spec);
            let out = st.apply_chance(spec, 0).map_err(|e| format!("{e:?}"))?;
            if st.mulligan_counts() != [0, 0] {
                return Err("mulligan".into());
            }
            Ok(Self { spec, st, out })
        }

        fn settle_shuffles(&mut self) {
            while let StepOutcome::Chance {
                spec: ChanceSpec::MacroShuffle { .. },
                ..
            } = self.out
            {
                self.out = self.st.apply_chance(self.spec, 0).expect("shuffle");
                self.st.verify_invariants().expect("invariants");
            }
        }

        fn legal(&self) -> Vec<Action> {
            self.st.legal_actions(self.spec).as_slice().to_vec()
        }

        fn can(&self, a: Action) -> bool {
            self.legal().contains(&a)
        }

        fn act(&mut self, a: Action) {
            assert!(
                matches!(self.out, StepOutcome::Decision { .. }),
                "{a:?} at non-decision {:?}",
                self.out
            );
            let legal = self.legal();
            self.out = self
                .st
                .apply_action(self.spec, a)
                .unwrap_or_else(|e| panic!("{a:?} rejected ({e:?}); legal: {legal:?}"));
            self.st.verify_invariants().expect("invariants");
            self.settle_shuffles();
        }

        fn coin(&mut self, heads: bool) {
            assert!(
                matches!(
                    self.out,
                    StepOutcome::Chance {
                        spec: ChanceSpec::FairCoin,
                        ..
                    }
                ),
                "expected a coin flip, got {:?}",
                self.out
            );
            self.out = self
                .st
                .apply_chance(self.spec, u16::from(heads))
                .expect("coin");
            self.st.verify_invariants().expect("invariants");
            self.settle_shuffles();
        }

        fn at_prompt(&self) -> bool {
            matches!(self.out, StepOutcome::Decision { .. })
                && self.st.phase() == Phase::AwaitPrompt
        }

        /// Resolve open prompts by always taking an offered choice over `Done`.
        fn take_all(&mut self) {
            while self.at_prompt() {
                let legal = self.legal();
                let a = legal
                    .iter()
                    .copied()
                    .find(|a| *a != Action::Done)
                    .unwrap_or(Action::Done);
                self.act(a);
            }
        }

        /// Resolve open prompts by declining whenever `Done` is offered.
        fn decline(&mut self) {
            while self.at_prompt() {
                let legal = self.legal();
                let a = if legal.contains(&Action::Done) {
                    Action::Done
                } else {
                    legal[0]
                };
                self.act(a);
            }
        }

        fn choose(&mut self, def_id: CardDefId) {
            self.act(Action::ChooseCardDef { def_id });
            if self.at_prompt() && self.legal() == [Action::Done] {
                self.act(Action::Done);
            }
        }

        fn setup(&mut self, active: CardDefId, benched: &[CardDefId]) {
            let seat = self.st.chooser();
            self.act(Action::SetupPlaceActive { def_id: active });
            for &def_id in benched {
                self.act(Action::SetupPlaceBench { def_id });
            }
            if self.st.phase() == Phase::SetupChooseBench && self.st.chooser() == seat {
                self.act(Action::Done);
            }
        }

        fn end_turn(&mut self) {
            self.act(Action::EndTurn);
        }

        fn play(&mut self, def_id: CardDefId) {
            self.act(Action::PlayTrainer { def_id });
        }

        fn pile(&self, pile: usize) -> Vec<CardDefId> {
            self.st.debug_pile_card_defs(self.spec, pile)
        }

        fn hand(&self, seat: Seat) -> Vec<CardDefId> {
            self.pile(hand_pile(seat))
        }

        fn count(cards: &[CardDefId], def: CardDefId) -> usize {
            cards.iter().filter(|&&c| c == def).count()
        }

        /// Multiset containment check on `seat`'s hand (deal rejection, not an assert).
        fn has(&self, seat: Seat, cards: &[CardDefId]) -> Result<(), String> {
            let mut hand = self.hand(seat);
            for &c in cards {
                let i = hand
                    .iter()
                    .position(|&h| h == c)
                    .ok_or_else(|| format!("{seat:?} hand lacks def {}", c.0))?;
                hand.swap_remove(i);
            }
            Ok(())
        }

        fn main_turn(&self, seat: Seat) -> bool {
            self.out == StepOutcome::Decision { chooser: seat }
                && self.st.phase() == Phase::Main
                && self.st.active_seat() == seat
        }

        fn slot(&self, slot: u8) -> Option<BoardSlotView> {
            self.st.player_view(self.spec, P0).board[slot as usize].clone()
        }

        fn root(&self, slot: u8) -> Option<CardDefId> {
            self.slot(slot).and_then(|s| s.root_def)
        }

        fn damage(&self, slot: u8) -> u16 {
            self.slot(slot).expect("occupied slot").damage
        }

        fn bench_len(&self, seat: Seat) -> usize {
            (0..8)
                .filter(|&i| self.slot(bench(seat, i)).is_some())
                .count()
        }

        fn in_play(&self, seat: Seat, def: CardDefId) -> bool {
            self.root(active_slot(seat) as u8) == Some(def)
                || (0..8).any(|i| self.root(bench(seat, i)) == Some(def))
        }

        fn stadium(&self) -> Option<CardDefId> {
            self.st.player_view(self.spec, P0).stadium.map(|s| s.0)
        }
    }

    // -----------------------------------------------------------------------
    // Registry, compilation, admission, rendering
    // -----------------------------------------------------------------------

    const SHARD_DECKLIST: &str = "\
Pokémon: 12
4 Latias ex SSP 76
4 Chikorita MEG 8
2 Applin TWM 17
2 Applin TWM 126

Trainer: 29
4 Area Zero Underdepths SCR 131
4 Forest of Vitality MEG 117
4 Energy Switch MEG 115
4 Switch MEG 130
4 Energy Retrieval SVI 171
4 Adventure Lantern DLR 90
1 Hero's Cape TEF 152
4 Cyrano SSP 170

Energy: 19
7 Grass Energy MEE 9
6 Water Energy MEE 11
6 Lightning Energy MEE 12
Total Cards: 60
";

    #[test]
    fn entries_have_unique_printings_and_printing_specific_ruling_refs() {
        for (i, card) in ENTRIES.iter().enumerate() {
            let printing = format!("{}/{}", card.canonical_set, card.canonical_number);
            let ruling = &card.provenance.ruling;
            assert!(
                ruling.source.contains(&printing),
                "{}: ruling_ref must cite {printing}",
                card.canonical_name
            );
            assert!(!ruling.note.trim().is_empty(), "{}", card.canonical_name);
            assert!(
                !ENTRIES[..i].iter().any(|o| {
                    (o.canonical_set, o.canonical_number)
                        == (card.canonical_set, card.canonical_number)
                }),
                "{printing} registered twice"
            );
            assert_eq!(
                lookup_card(&PrintingId::new(card.canonical_set, card.canonical_number)),
                Some(card),
                "{printing} must resolve to its own entry"
            );
        }
    }

    #[test]
    fn all_entries_compile_verify_admit_and_render_clean_text() {
        let pool = pool();
        assert_eq!(pool.card_defs.len(), all_standard_cards().len());
        assert_eq!(pool.op_saturation.total_programs, pool.programs.len());
        for program in &pool.programs {
            verify_program(program).expect("every admitted program re-verifies");
            assert!(!render_program_text(program).trim().is_empty());
        }
        for entry in ENTRIES {
            let name = entry.canonical_name;
            let def_id = printing_id(entry.canonical_set, entry.canonical_number);
            let def = &pool.card_defs[def_id.0 as usize];
            let text = &pool.card_text[def_id.0 as usize];
            assert_eq!(def.id, def_id, "{name}: dense id");
            assert_eq!(def.hp, entry.hp, "{name}: hp");
            assert_eq!(def.prize_value, entry.prize_value, "{name}: prize value");
            assert!(!text.trim().is_empty(), "{name}: empty card text");
            // Text is rendered from IR only, so it must never carry a card name. Basic
            // Energy names are generic element terms and "Switch" is the generic verb.
            for other in all_standard_cards() {
                if other.is_basic_energy() || other.canonical_name == "Switch" {
                    continue;
                }
                assert!(
                    !text.contains(other.canonical_name),
                    "{name}: rendered text leaks card name '{}'",
                    other.canonical_name
                );
            }
            for atk in def.attacks.iter().flatten() {
                assert!(
                    atk.program.is_some(),
                    "{name}: every attack is program-backed"
                );
            }
            let behaves = def.attacks.iter().flatten().count() > 0
                || def.trainer_program.is_some()
                || def.passive != PassiveEffect::None
                || entry.is_basic_energy();
            assert!(behaves, "{name}: no behaviour compiled");
        }
    }

    #[test]
    fn shard_decklist_validates_and_admits_into_a_standard_match_spec() {
        let deck = parse_and_validate_standard_deck(SHARD_DECKLIST).expect("shard deck validates");
        assert_eq!(deck.total_cards(), 60);
        assert_eq!(deck.entries.len(), ENTRIES.len());
        let ids = resolved_deck_def_ids(&deck);
        for entry in ENTRIES {
            let def_id = printing_id(entry.canonical_set, entry.canonical_number);
            assert!(ids.contains(&def_id), "{} missing", entry.canonical_name);
        }
        let pool = pool();
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &ids,
            &ids,
        )
        .expect("shard cards admit into a Standard MatchSpec");
        assert_eq!(spec.card_count, 120);

        // The opening deal of the full 60-card list runs through the kernel.
        let mut st = MatchState::new_initial(&spec, 7, 0, P0);
        st.advance(&spec);
        st.apply_chance(&spec, 0).expect("opening deal");
        st.verify_invariants().expect("invariants after deal");
    }

    #[test]
    fn printing_aliases_resolve_to_their_canonical_shard_entries() {
        for (i, a) in PRINTING_ALIASES.iter().enumerate() {
            let target = lookup_card(&PrintingId::new(a.set, a.number))
                .unwrap_or_else(|| panic!("alias {} {} does not resolve", a.set, a.number));
            assert_eq!(
                (target.canonical_set, target.canonical_number),
                (a.canonical_set, a.canonical_number),
                "alias {} {}",
                a.set,
                a.number
            );
            assert!(
                ENTRIES.contains(target),
                "alias {} {} must point into this shard",
                a.set,
                a.number
            );
            assert!(
                !all_standard_cards()
                    .iter()
                    .any(|c| (c.canonical_set, c.canonical_number) == (a.set, a.number)),
                "alias {} {} shadows a canonical printing",
                a.set,
                a.number
            );
            assert!(
                !PRINTING_ALIASES[..i]
                    .iter()
                    .any(|o| (o.set, o.number) == (a.set, a.number)),
                "alias {} {} listed twice",
                a.set,
                a.number
            );
        }

        // Reprint printings and PTCGL energy lines build the same deck.
        let reprints = SHARD_DECKLIST
            .replace("Latias ex SSP 76", "Latias ex SSP 239")
            .replace("Chikorita MEG 8", "Chikorita MEP 69")
            .replace("Applin TWM 126", "Applin TWM 185")
            .replace("Underdepths SCR 131", "Underdepths PRE 94")
            .replace("Vitality MEG 117", "Vitality ASC 188")
            .replace("Energy Switch MEG 115", "Energy Switch SVI 173")
            .replace("4 Switch MEG 130", "4 Switch SVI 194")
            .replace("Retrieval SVI 171", "Retrieval WHT 82")
            .replace("Lantern DLR 90", "Lantern DLR 126")
            .replace("Cyrano SSP 170", "Cyrano SSP 230")
            .replace("Grass Energy MEE 9", "Basic {G} Energy SVE 9")
            .replace("Water Energy MEE 11", "Basic {W} Energy SVE 11")
            .replace("Lightning Energy MEE 12", "Basic {L} Energy SVE 12");
        assert_ne!(reprints, SHARD_DECKLIST);
        assert_eq!(
            parse_and_validate_standard_deck(&reprints),
            parse_and_validate_standard_deck(SHARD_DECKLIST)
        );
    }

    type Golden = (
        (&'static str, &'static str),
        u16,
        Element,
        Option<Element>,
        Option<Element>,
        u8,
        u8,
        bool,
    );

    /// Printed-stat golden table: (printing, hp, element, weakness, resistance,
    /// retreat, prize_value, rule_box).
    #[test]
    fn creature_stats_match_printed_golden_table() {
        use Element::{Darkness, Dragon, Fighting, Fire, Grass, Psychic};
        let golden: &[Golden] = &[
            (
                ("SSP", "76"),
                210,
                Psychic,
                Some(Darkness),
                Some(Fighting),
                2,
                2,
                true,
            ),
            (("MEG", "8"), 70, Grass, Some(Fire), None, 1, 1, false),
            (("TWM", "17"), 40, Grass, Some(Fire), None, 1, 1, false),
            (("TWM", "126"), 40, Dragon, None, None, 1, 1, false),
        ];
        let pool = pool();
        for &((set, number), hp, element, weak, res, retreat, prize, rule_box) in golden {
            let def = &pool.card_defs[printing_id(set, number).0 as usize];
            let tag = format!("{set} {number}");
            assert_eq!(def.supertype, Supertype::Creature, "{tag}");
            assert_eq!(def.stage, Some(Stage::Basic), "{tag} stage");
            assert_eq!(def.evolves_from_species, None, "{tag} evolves_from");
            assert_eq!(def.hp, hp, "{tag} hp");
            assert_eq!(def.element, element, "{tag} element");
            assert_eq!(def.weakness, weak, "{tag} weakness");
            assert_eq!(def.resistance, res, "{tag} resistance");
            assert_eq!(def.retreat_cost, retreat, "{tag} retreat");
            assert_eq!(def.prize_value, prize, "{tag} prize");
            assert_eq!(def.has_rule_box, rule_box, "{tag} rule box");
            assert!(!def.is_tera && !def.is_ace_spec, "{tag} flags");
        }
        let creatures = ENTRIES
            .iter()
            .filter(|e| e.supertype == CardSupertype::Creature)
            .count();
        assert_eq!(creatures, golden.len());
        // Both Applin printings are one species with distinct definitions.
        let (a, b) = (printing_id("TWM", "17"), printing_id("TWM", "126"));
        assert_ne!(a, b);
        assert_eq!(
            pool.card_defs[a.0 as usize].species_id,
            pool.card_defs[b.0 as usize].species_id
        );
    }

    #[test]
    fn attack_costs_passives_and_effect_shapes_match_authored_spec() {
        use Element::{Fire, Grass, Lightning, Psychic, Water};
        use RelSeat::Actor;
        let pool = pool();
        let def = |n: &str| pool.card_defs[id(n).0 as usize];
        let by_printing =
            |set: &str, number: &str| pool.card_defs[printing_id(set, number).0 as usize];
        let prog = |pid: Option<prizeline_core::ProgramId>| &pool.programs[pid.unwrap().0 as usize];

        // Latias ex: [P][P][C] 200, then a host-bound attack lock spanning the next own turn.
        let eon = def("Latias ex").attacks[0].unwrap();
        assert!(def("Latias ex").attacks[1].is_none());
        assert_eq!(eon.cost, EnergyCost::single(Psychic, 2, 1));
        assert_eq!(eon.base_damage, 200);
        assert_eq!(
            prog(eon.program).instrs,
            vec![
                Instr::DealActiveDamage { base: 200 },
                Instr::ApplyHostLock {
                    kind: HostLockKind::CantAttack,
                    turns_ahead: 3,
                },
                Instr::Halt,
            ]
        );
        assert_eq!(
            def("Latias ex").passive,
            PassiveEffect::ZeroRetreatForBoardFilter {
                filter: BoardFilter::Basic,
                both_players: false,
            }
        );

        // Chikorita: [G] 20 vanilla.
        let leaf = def("Chikorita").attacks[0].unwrap();
        assert_eq!(leaf.cost, EnergyCost::single(Grass, 1, 0));
        assert_eq!(
            prog(leaf.program).instrs,
            vec![Instr::DealActiveDamage { base: 20 }, Instr::Halt]
        );

        // Applin printings.
        let tumble = by_printing("TWM", "17").attacks[0].unwrap();
        assert_eq!(
            (tumble.cost, tumble.base_damage),
            (EnergyCost::single(Grass, 1, 0), 10)
        );
        assert!(by_printing("TWM", "17").attacks[1].is_none());
        let [find, tackle] = by_printing("TWM", "126").attacks.map(Option::unwrap);
        assert_eq!((find.cost, find.base_damage), (EnergyCost::colorless(1), 0));
        assert_eq!(
            prog(find.program).instrs,
            vec![
                Instr::PickFromZone {
                    zone_owner: Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::AnyCreature,
                    min: 0,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::ActorHand,
                    reveal_public: true,
                },
                Instr::ShuffleDeck { seat: Actor },
                Instr::Halt,
            ]
        );
        assert_eq!(
            (tackle.cost, tackle.base_damage),
            (EnergyCost::dual(Grass, 1, Fire, 1, 0), 30)
        );

        // Stadium and Tool passives.
        assert_eq!(
            def("Area Zero Underdepths").passive,
            PassiveEffect::ExpandedBenchIfTeraInPlay { limit: 8 }
        );
        assert_eq!(
            def("Forest of Vitality").passive,
            PassiveEffect::AllowSameTurnEvolution { element: Grass }
        );
        assert_eq!(
            def("Hero's Cape").passive,
            PassiveEffect::MaxHpBonus { amount: 100 }
        );

        // Trainer playability gates and bodies.
        let trainer = |n: &str| prog(def(n).trainer_program);
        assert_eq!(
            trainer("Switch").preconditions,
            vec![Condition::HasBenchCreature(Actor)]
        );
        assert_eq!(
            trainer("Switch").instrs,
            vec![Instr::SwitchActive { seat: Actor }, Instr::Halt]
        );
        assert_eq!(
            trainer("Energy Switch").instrs,
            vec![Instr::MoveAttachedEnergy { basic_only: true }, Instr::Halt]
        );
        assert_eq!(
            trainer("Energy Retrieval").preconditions,
            vec![Condition::HasZoneMatching {
                seat: Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            }]
        );
        for n in ["Cyrano", "Adventure Lantern"] {
            assert_eq!(
                trainer(n).preconditions,
                vec![Condition::DeckNonEmpty(Actor)],
                "{n}"
            );
        }

        // ACE SPEC flags: only the Tool is one.
        for entry in ENTRIES {
            let def = by_printing(entry.canonical_set, entry.canonical_number);
            assert_eq!(
                def.is_ace_spec,
                entry.canonical_name == "Hero's Cape",
                "{}",
                entry.canonical_name
            );
        }

        // Basic Energy provisions.
        for (n, element) in [
            ("Grass Energy", Grass),
            ("Water Energy", Water),
            ("Lightning Energy", Lightning),
        ] {
            let e = def(n);
            assert_eq!(e.supertype, Supertype::Energy, "{n}");
            assert_eq!(
                e.energy_kind,
                Some(prizeline_core::EnergyKind::Basic),
                "{n}"
            );
            assert_eq!((e.energy_provides, e.energy_amount), (element, 1), "{n}");
        }
    }

    #[test]
    fn deck_validator_counts_the_ace_spec_tool() {
        let two_capes = "\
4 Chikorita MEG 8
2 Hero's Cape TEF 152
54 Grass Energy MEE 9
";
        assert_eq!(
            parse_and_validate_standard_deck(two_capes),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );
        let cape_and_stamp = "\
4 Chikorita MEG 8
1 Hero's Cape TEF 152
1 Unfair Stamp TWM 165
54 Grass Energy MEE 9
";
        assert_eq!(
            parse_and_validate_standard_deck(cape_and_stamp),
            Err(DecklistError::TooManyAceSpecs { count: 2 })
        );
    }

    // -----------------------------------------------------------------------
    // Mechanics through the kernel
    // -----------------------------------------------------------------------

    #[test]
    fn latias_ex_frees_retreat_for_its_owners_basics_only() {
        let (latias, chik, grass) = (id("Latias ex"), id("Chikorita"), id("Grass Energy"));
        let spec = spec(
            3,
            &[(latias, 6), (chik, 8), (grass, 6)],
            &[(chik, 12), (grass, 8)],
        );
        scan("latias retreat", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, latias])?;
            g.has(P1, &[chik, chik, grass])?;
            g.setup(chik, &[latias]);
            g.setup(chik, &[chik]);
            assert!(g.main_turn(P0));

            // Retreat Cost 1 with no Energy attached: free only through the ability.
            let to_bench = Action::Retreat {
                bench_slot: bench(P0, 0),
            };
            assert!(g.slot(A0).unwrap().attached_energy.is_empty());
            assert!(g.can(to_bench));
            g.act(to_bench);
            assert_eq!(g.root(A0), Some(latias));
            assert_eq!(g.root(bench(P0, 0)), Some(chik));
            g.end_turn();

            // The opponent's Basics get nothing from it: they still pay their cost.
            assert!(g.main_turn(P1));
            let opp_retreat = Action::Retreat {
                bench_slot: bench(P1, 0),
            };
            assert!(!g.can(opp_retreat));
            g.act(Action::AttachEnergy {
                def_id: grass,
                slot: A1,
            });
            assert!(g.can(opp_retreat));
            g.end_turn();

            // The ability's own Basic host (Retreat Cost 2, no Energy) is covered too.
            assert!(g.main_turn(P0));
            assert!(g.slot(A0).unwrap().attached_energy.is_empty());
            assert!(g.can(to_bench));
            Ok(())
        });
    }

    #[test]
    fn latias_ex_attack_locks_exactly_its_next_own_turn() {
        let (latias, chik, grass, psychic) = (
            id("Latias ex"),
            id("Chikorita"),
            id("Grass Energy"),
            id("Psychic Energy"),
        );
        let spec = spec(3, &[(latias, 6), (psychic, 14)], &[(chik, 14), (grass, 6)]);
        let attack = Action::Attack { attack_idx: 0 };
        scan("latias attack lock", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[latias, psychic])?;
            g.has(P1, &[chik, chik, chik])?;
            g.setup(latias, &[]);
            g.setup(chik, &[chik, chik]);
            for turn in [1u16, 3, 5] {
                assert!(g.main_turn(P0));
                assert_eq!(g.st.turn(), turn);
                g.has(P0, &[psychic])?;
                // Two of the three required Energy are not enough.
                assert!(!g.can(attack));
                g.act(Action::AttachEnergy {
                    def_id: psychic,
                    slot: A0,
                });
                if turn < 5 {
                    assert!(!g.can(attack));
                    g.end_turn();
                    g.end_turn();
                }
            }
            assert!(g.can(attack));
            g.act(attack);
            g.take_all(); // prize pick and the opponent's promotion
            assert!(g.main_turn(P1));
            let view = g.st.player_view(&spec, P0);
            assert_eq!(
                view.own_prizes_len, 2,
                "200 damage knocks out a 70 HP Basic"
            );
            assert_eq!(view.opp_discard, vec![chik]);
            g.end_turn();

            // Next own turn: fully powered, still Active, but locked out of attacking.
            assert!(g.main_turn(P0));
            assert_eq!(g.st.turn(), 7);
            assert_eq!(g.root(A0), Some(latias));
            assert_eq!(g.slot(A0).unwrap().attached_energy, vec![psychic; 3]);
            assert!(!g.can(attack));
            g.end_turn();
            g.end_turn();

            // The turn after that the lock has expired.
            assert!(g.main_turn(P0));
            assert_eq!(g.st.turn(), 9);
            assert!(g.can(attack));
            Ok(())
        });
    }

    #[test]
    fn heros_cape_adds_100_hp_to_its_host() {
        let (applin, cape, chik, grass) = (
            printing_id("TWM", "17"),
            id("Hero's Cape"),
            id("Chikorita"),
            id("Grass Energy"),
        );
        let spec = spec(
            3,
            &[(applin, 8), (cape, 6), (grass, 6)],
            &[(chik, 10), (grass, 10)],
        );
        // A 40 HP Basic takes two 20-damage attacks; only the Tool keeps it in play.
        let duel = |with_cape: bool| {
            scan("hero's cape duel", |seed| {
                let mut g = Game::deal(&spec, seed)?;
                g.has(P0, &[applin])?;
                g.has(P1, &[chik, grass])?;
                if with_cape {
                    g.has(P0, &[cape])?;
                }
                g.setup(applin, &[]);
                g.setup(chik, &[]);
                if with_cape {
                    g.act(Action::AttachTool {
                        def_id: cape,
                        slot: A0,
                    });
                    assert_eq!(g.slot(A0).unwrap().attached_tools, vec![cape]);
                }
                g.end_turn();
                g.act(Action::AttachEnergy {
                    def_id: grass,
                    slot: A1,
                });
                g.act(Action::Attack { attack_idx: 0 });
                assert!(g.main_turn(P0));
                assert_eq!(g.damage(A0), 20);
                g.end_turn();
                g.act(Action::Attack { attack_idx: 0 });
                Ok((g.out, g.slot(A0)))
            })
        };

        let (out, slot) = duel(true);
        assert_eq!(out, StepOutcome::Decision { chooser: P0 });
        let slot = slot.expect("the caped Basic survives 40 damage");
        assert_eq!(slot.root_def, Some(applin));
        assert_eq!(slot.damage, 40);
        assert_eq!(slot.attached_tools, vec![cape]);

        let (out, _) = duel(false);
        assert_eq!(
            out,
            StepOutcome::Terminal {
                outcome: MatchOutcome::Winner(P1)
            },
            "without the Tool, 40 damage knocks out the lone 40 HP Basic"
        );
    }

    #[test]
    fn switch_exchanges_active_with_a_chosen_benched_creature() {
        let (chik, applin, switch) = (id("Chikorita"), printing_id("TWM", "17"), id("Switch"));
        let spec = spec(3, &[(chik, 7), (applin, 6), (switch, 7)], &[(chik, 20)]);
        scan("switch", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, applin, applin, switch])?;
            g.setup(chik, &[applin, applin]);
            g.setup(chik, &[]);
            g.play(switch);
            assert_eq!(
                g.legal(),
                [
                    Action::ChooseSlot { slot: bench(P0, 0) },
                    Action::ChooseSlot { slot: bench(P0, 1) },
                ]
            );
            g.act(Action::ChooseSlot { slot: bench(P0, 1) });
            assert!(g.main_turn(P0));
            assert_eq!(g.root(A0), Some(applin));
            assert_eq!(g.root(bench(P0, 0)), Some(applin));
            assert_eq!(g.root(bench(P0, 1)), Some(chik));
            assert_eq!(g.st.player_view(&spec, P0).own_discard, vec![switch]);
            Ok(())
        });
        // No Benched creature: the card cannot be played.
        scan("switch needs a bench", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, switch])?;
            g.setup(chik, &[]);
            g.setup(chik, &[]);
            assert!(g.main_turn(P0));
            assert!(!g.can(Action::PlayTrainer { def_id: switch }));
            Ok(())
        });
    }

    #[test]
    fn energy_switch_moves_one_basic_energy_between_own_creatures() {
        let (chik, grass, eswitch) = (id("Chikorita"), id("Grass Energy"), id("Energy Switch"));
        let spec = spec(3, &[(chik, 8), (grass, 6), (eswitch, 6)], &[(chik, 20)]);
        scan("energy switch", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, chik, grass, eswitch])?;
            g.setup(chik, &[chik]);
            g.setup(chik, &[]);
            let play = Action::PlayTrainer { def_id: eswitch };
            assert!(!g.can(play), "nothing attached, nothing to move");
            g.act(Action::AttachEnergy {
                def_id: grass,
                slot: A0,
            });
            assert!(g.can(play));
            g.act(play);
            // Source: only the creature holding Energy. Then the Energy, then any other own creature.
            assert_eq!(g.legal(), [Action::ChooseSlot { slot: A0 }]);
            g.act(Action::ChooseSlot { slot: A0 });
            assert_eq!(g.legal(), [Action::ChooseCardDef { def_id: grass }]);
            g.act(Action::ChooseCardDef { def_id: grass });
            assert_eq!(g.legal(), [Action::ChooseSlot { slot: bench(P0, 0) }]);
            g.act(Action::ChooseSlot { slot: bench(P0, 0) });
            assert!(g.main_turn(P0));
            assert!(g.slot(A0).unwrap().attached_energy.is_empty());
            assert_eq!(g.slot(bench(P0, 0)).unwrap().attached_energy, vec![grass]);
            assert_eq!(g.st.player_view(&spec, P0).own_discard, vec![eswitch]);
            Ok(())
        });
        // No second creature to receive the Energy: unplayable.
        scan("energy switch needs a bench", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, grass, eswitch])?;
            g.setup(chik, &[]);
            g.setup(chik, &[]);
            g.act(Action::AttachEnergy {
                def_id: grass,
                slot: A0,
            });
            assert!(!g.can(Action::PlayTrainer { def_id: eswitch }));
            Ok(())
        });
    }

    #[test]
    fn energy_retrieval_returns_up_to_two_basic_energy_from_discard() {
        let (chik, grass, ball, retrieval) = (
            id("Chikorita"),
            id("Grass Energy"),
            id("Ultra Ball"),
            id("Energy Retrieval"),
        );
        let spec = spec(
            3,
            &[(chik, 5), (grass, 7), (ball, 4), (retrieval, 4)],
            &[(chik, 20)],
        );
        scan("energy retrieval", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, ball, retrieval, grass, grass])?;
            g.setup(chik, &[]);
            g.setup(chik, &[]);
            let play = Action::PlayTrainer { def_id: retrieval };
            assert!(!g.can(play), "no Basic Energy in the discard pile yet");

            // Discard two Grass Energy as another Item's cost, failing its search.
            let grass_in_hand = Game::count(&g.hand(P0), grass);
            g.play(ball);
            g.act(Action::ChooseCardDef { def_id: grass });
            g.act(Action::ChooseCardDef { def_id: grass });
            g.decline();
            assert!(g.main_turn(P0));
            assert_eq!(Game::count(&g.hand(P0), grass), grass_in_hand - 2);

            assert!(g.can(play));
            g.act(play);
            // At least one must be taken; Trainers in the discard pile are not offered.
            assert_eq!(g.legal(), [Action::ChooseCardDef { def_id: grass }]);
            g.act(Action::ChooseCardDef { def_id: grass });
            assert!(g.can(Action::Done), "taking only one is allowed");
            g.act(Action::ChooseCardDef { def_id: grass });
            g.decline();
            assert!(g.main_turn(P0));
            assert_eq!(Game::count(&g.hand(P0), grass), grass_in_hand);
            let mut discard = g.st.player_view(&spec, P0).own_discard;
            discard.sort();
            let mut expected = vec![ball, retrieval];
            expected.sort();
            assert_eq!(discard, expected);
            Ok(())
        });
    }

    #[test]
    fn cyrano_searches_up_to_three_rule_box_creatures() {
        let (latias, chik, cyrano) = (id("Latias ex"), id("Chikorita"), id("Cyrano"));
        let spec = spec(3, &[(latias, 6), (chik, 7), (cyrano, 7)], &[(chik, 20)]);
        scan("cyrano", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik])?;
            g.setup(chik, &[]);
            g.setup(chik, &[]);
            g.end_turn();
            g.end_turn();
            assert!(g.main_turn(P0));
            g.has(P0, &[cyrano])?;
            let in_deck = Game::count(&g.pile(deck_pile(P0)), latias);
            if in_deck < 4 {
                return Err("fewer than 4 search targets left in deck".into());
            }
            let in_hand = Game::count(&g.hand(P0), latias);
            g.play(cyrano);
            // Only Rule Box creatures are offered; declining outright is allowed.
            assert_eq!(
                g.legal(),
                [Action::Done, Action::ChooseCardDef { def_id: latias }]
            );
            g.take_all();
            assert!(g.main_turn(P0));
            // A fourth target was available, so the cap of 3 is what stopped the search.
            assert_eq!(Game::count(&g.hand(P0), latias), in_hand + 3);
            assert_eq!(Game::count(&g.pile(deck_pile(P0)), latias), in_deck - 3);
            // One Supporter per turn.
            assert!(!g.can(Action::PlayTrainer { def_id: cyrano }));
            Ok(())
        });
    }

    #[test]
    fn adventure_lantern_fetches_one_fire_and_one_lightning_basic_energy() {
        let (chik, lantern, fire, lightning, grass) = (
            id("Chikorita"),
            id("Adventure Lantern"),
            id("Fire Energy"),
            id("Lightning Energy"),
            id("Grass Energy"),
        );
        let spec = spec(
            3,
            &[
                (chik, 5),
                (lantern, 5),
                (fire, 4),
                (lightning, 4),
                (grass, 2),
            ],
            &[(chik, 20)],
        );
        scan("adventure lantern", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[chik, lantern])?;
            g.setup(chik, &[]);
            g.setup(chik, &[]);
            let deck = g.pile(deck_pile(P0));
            for needed in [fire, lightning, grass, chik] {
                if Game::count(&deck, needed) == 0 {
                    return Err("deck lacks a card the search must discriminate".into());
                }
            }
            let hand = g.hand(P0);
            g.play(lantern);
            assert_eq!(
                g.legal(),
                [Action::Done, Action::ChooseCardDef { def_id: fire }]
            );
            g.choose(fire);
            assert_eq!(
                g.legal(),
                [Action::Done, Action::ChooseCardDef { def_id: lightning }]
            );
            g.choose(lightning);
            assert!(g.main_turn(P0));
            let after = g.hand(P0);
            assert_eq!(Game::count(&after, fire), Game::count(&hand, fire) + 1);
            assert_eq!(
                Game::count(&after, lightning),
                Game::count(&hand, lightning) + 1
            );
            assert_eq!(after.len(), hand.len() + 1, "two cards in, the Item out");
            Ok(())
        });
    }

    #[test]
    fn applin_grass_printing_deals_30_on_heads_and_10_on_tails() {
        let (applin, chik, grass) = (
            printing_id("TWM", "17"),
            id("Chikorita"),
            id("Grass Energy"),
        );
        let spec = spec(3, &[(chik, 20)], &[(applin, 10), (grass, 10)]);
        for (heads, expected) in [(true, 30), (false, 10)] {
            let dealt = scan("applin coin flip", |seed| {
                let mut g = Game::deal(&spec, seed)?;
                g.has(P1, &[applin, grass])?;
                g.setup(chik, &[]);
                g.setup(applin, &[]);
                g.end_turn();
                g.act(Action::AttachEnergy {
                    def_id: grass,
                    slot: A1,
                });
                g.act(Action::Attack { attack_idx: 0 });
                g.coin(heads);
                assert!(g.main_turn(P0));
                Ok(g.damage(A0))
            });
            assert_eq!(dealt, expected, "heads = {heads}");
        }
    }

    #[test]
    fn applin_dragon_printing_searches_any_creature_and_needs_both_types_for_its_second_attack() {
        let (applin, chik, grass) = (
            printing_id("TWM", "126"),
            id("Chikorita"),
            id("Grass Energy"),
        );
        let spec = spec(3, &[(chik, 20)], &[(applin, 6), (chik, 6), (grass, 8)]);
        scan("applin search", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P1, &[applin, grass])?;
            g.setup(chik, &[]);
            g.setup(applin, &[]);
            g.end_turn();
            g.act(Action::AttachEnergy {
                def_id: grass,
                slot: A1,
            });
            // [G][R] is not met by a lone Grass Energy.
            assert!(!g.can(Action::Attack { attack_idx: 1 }));
            let deck = g.pile(deck_pile(P1));
            if [applin, chik, grass]
                .iter()
                .any(|&d| Game::count(&deck, d) == 0)
            {
                return Err("deck lacks a card the search must discriminate".into());
            }
            let chik_in_hand = Game::count(&g.hand(P1), chik);
            g.act(Action::Attack { attack_idx: 0 });
            // Any creature may be taken (or none); Energy is never offered.
            let mut expected = vec![
                Action::Done,
                Action::ChooseCardDef { def_id: applin },
                Action::ChooseCardDef { def_id: chik },
            ];
            expected.sort();
            assert_eq!(g.legal(), expected);
            g.choose(chik);
            assert!(g.main_turn(P0), "attacking ends the turn");
            assert_eq!(Game::count(&g.hand(P1), chik), chik_in_hand + 1);
            assert_eq!(g.damage(A0), 0);
            Ok(())
        });
    }

    // --- Area Zero Underdepths ---

    struct BenchCards {
        dreepy: CardDefId,
        candy: CardDefId,
        dragapult: CardDefId,
        area_zero: CardDefId,
        forest: CardDefId,
        poffin: CardDefId,
        chik: CardDefId,
    }

    fn bench_cards() -> BenchCards {
        BenchCards {
            dreepy: id("Dreepy"),
            candy: id("Rare Candy"),
            dragapult: id("Dragapult ex"),
            area_zero: id("Area Zero Underdepths"),
            forest: id("Forest of Vitality"),
            poffin: id("Buddy-Buddy Poffin"),
            chik: id("Chikorita"),
        }
    }

    fn bench_spec(c: &BenchCards) -> MatchSpec {
        spec(
            3,
            &[
                (c.dreepy, 5),
                (c.candy, 5),
                (c.dragapult, 5),
                (c.area_zero, 5),
                (c.forest, 4),
                (c.poffin, 8),
                (c.chik, 13),
            ],
            &[(c.chik, 45)],
        )
    }

    fn is_bench_play(a: &Action) -> bool {
        matches!(a, Action::PlayBasicToBench { .. })
    }

    /// Seat P0 greedily plays the Stadium, optionally evolves into the pool's Tera
    /// creature, and benches every Basic it can (from hand, then by deck search)
    /// until `goal` holds at one of its main-phase decisions. The opponent passes.
    ///
    /// Asserted at every P0 decision: without both the Stadium and a Tera creature
    /// in play, a 5-creature Bench admits no further Basic.
    fn grow_bench<'a>(
        spec: &'a MatchSpec,
        c: &BenchCards,
        seed: u64,
        evolve_tera: bool,
        goal: impl Fn(&Game) -> bool,
    ) -> Result<Game<'a>, String> {
        let mut g = Game::deal(spec, seed)?;
        g.has(P0, &[c.dreepy])?;
        let mut opening = g.hand(P0);
        let lead = opening.iter().position(|&d| d == c.dreepy).unwrap();
        opening.swap_remove(lead);
        let benched: Vec<CardDefId> = opening
            .into_iter()
            .filter(|&d| d == c.dreepy || d == c.chik)
            .take(5)
            .collect();
        g.setup(c.dreepy, &benched);
        g.setup(c.chik, &[]);
        loop {
            if !matches!(g.out, StepOutcome::Decision { .. }) || g.st.turn() > 17 {
                return Err("goal not reached".into());
            }
            if g.st.active_seat() == P1 {
                g.end_turn();
                continue;
            }
            assert!(g.main_turn(P0));
            let legal = g.legal();
            let expanded = g.stadium() == Some(c.area_zero) && g.in_play(P0, c.dragapult);
            if !expanded {
                assert!(g.bench_len(P0) <= 5);
                if g.bench_len(P0) == 5 {
                    assert!(!legal.iter().any(is_bench_play));
                    assert!(!legal.contains(&Action::PlayTrainer { def_id: c.poffin }));
                }
            }
            if goal(&g) {
                return Ok(g);
            }
            let wanted = |a: Action| legal.contains(&a).then_some(a);
            let next = wanted(Action::PlayTrainer {
                def_id: c.area_zero,
            })
            .or_else(|| wanted(Action::PlayTrainer { def_id: c.candy }).filter(|_| evolve_tera))
            .or_else(|| legal.iter().copied().find(is_bench_play))
            .or_else(|| wanted(Action::PlayTrainer { def_id: c.poffin }));
            match next {
                Some(a) => {
                    g.act(a);
                    g.take_all();
                }
                None => g.end_turn(),
            }
        }
    }

    fn holds_basic(g: &Game, c: &BenchCards) -> bool {
        g.hand(P0).iter().any(|&d| d == c.dreepy || d == c.chik)
    }

    #[test]
    fn area_zero_underdepths_expands_the_bench_to_eight_with_a_tera_in_play() {
        let c = bench_cards();
        let spec = bench_spec(&c);
        scan("area zero expansion", |seed| {
            let g = grow_bench(&spec, &c, seed, true, |g| {
                g.bench_len(P0) == 8 && holds_basic(g, &c)
            })?;
            assert_eq!(g.stadium(), Some(c.area_zero));
            assert!(g.in_play(P0, c.dragapult));
            for i in 0..8 {
                assert!(g.slot(bench(P0, i)).is_some(), "bench slot {i}");
            }
            // Eight is the cap: a Basic in hand has nowhere to go.
            let legal = g.legal();
            assert!(!legal.iter().any(is_bench_play));
            assert!(!legal.contains(&Action::PlayTrainer { def_id: c.poffin }));
            // The opponent has no Tera creature and stays at the normal limit.
            assert_eq!(g.bench_len(P1), 0);
            Ok(())
        });
    }

    #[test]
    fn area_zero_underdepths_alone_does_not_expand_the_bench() {
        let c = bench_cards();
        let spec = bench_spec(&c);
        scan("area zero without tera", |seed| {
            let g = grow_bench(&spec, &c, seed, false, |g| {
                g.stadium() == Some(c.area_zero) && g.bench_len(P0) == 5 && holds_basic(g, &c)
            })?;
            assert!(!g.in_play(P0, c.dragapult));
            assert!(!g.legal().iter().any(is_bench_play));
            Ok(())
        });
    }

    #[test]
    fn replacing_area_zero_underdepths_forces_the_bench_back_down_to_five() {
        let c = bench_cards();
        let spec = bench_spec(&c);
        scan("area zero replaced", |seed| {
            let replace = Action::PlayTrainer { def_id: c.forest };
            let mut g = grow_bench(&spec, &c, seed, true, |g| {
                g.bench_len(P0) >= 7 && g.can(replace)
            })?;
            let before = g.bench_len(P0);
            let discard_before = g.st.player_view(&spec, P0).own_discard.len();
            g.act(replace);
            assert_eq!(g.stadium(), Some(c.forest));
            let mut discarded = 0;
            while g.at_prompt() {
                assert_eq!(g.out, StepOutcome::Decision { chooser: P0 });
                assert_eq!(
                    g.st.player_view(&spec, P0).prompt_kind,
                    PromptKind::DiscardExcessBench
                );
                let legal = g.legal();
                assert_eq!(
                    legal.len(),
                    before - discarded,
                    "any Benched creature may go"
                );
                g.act(*legal.last().unwrap());
                discarded += 1;
            }
            assert_eq!(discarded, before - 5);
            assert!(g.main_turn(P0));
            assert_eq!(g.bench_len(P0), 5);
            assert!(!g.legal().iter().any(is_bench_play));
            // The replaced Stadium plus at least the discarded creatures hit the discard pile.
            let discard_after = g.st.player_view(&spec, P0).own_discard;
            assert!(discard_after.len() > discard_before + discarded);
            assert!(discard_after.contains(&c.area_zero));
            Ok(())
        });
    }

    // --- Forest of Vitality ---

    /// Test-only Stage 1 evolving from this shard's Grass Basic. The shard's printed
    /// Grass evolutions are not registered yet (their effects need IR primitives that
    /// do not exist), so the Stadium is exercised against this synthetic fixture.
    const GRASS_STAGE1_FIXTURE: &[StandardCardEntry] = &[StandardCardEntry {
        canonical_name: "Synthetic Grass Stage 1 Fixture",
        canonical_set: "TEST",
        canonical_number: "1",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 100,
        provenance: card_ref("test-fixture:TEST/1", "synthetic test-only Grass Stage 1"),
        ..BASIC_CREATURE
    }];

    /// Standard pool plus the fixture, whose `CardDefId` follows every registered card.
    fn fixture_pool() -> (CompiledCardPool, CardDefId) {
        let mut shards: Vec<CardShard> = SHARDS
            .iter()
            .map(|s| CardShard {
                entries: s.entries,
                aliases: s.aliases,
                author_card: s.author_card,
            })
            .collect();
        shards.push(CardShard {
            entries: GRASS_STAGE1_FIXTURE,
            aliases: &[],
            author_card: |_| {
                Some(Ok(CardDraft {
                    weakness: Some(Element::Fire),
                    retreat: 1,
                    evolves_from: Some("Chikorita"),
                    ..CardDraft::default()
                }))
            },
        });
        let pool = compile_shards(&shards).expect("fixture pool compiles");
        let fixture = CardDefId(all_standard_cards().len() as u16);
        assert_eq!(
            pool.card_defs[fixture.0 as usize].stage,
            Some(Stage::Stage1)
        );
        (pool, fixture)
    }

    /// Which evolutions are legal for a creature benched the same turn (`fresh`) and
    /// for one that has been in play since setup (`seasoned`).
    #[derive(Debug, PartialEq, Eq)]
    struct EvolveLegality {
        first_turn_fresh: bool,
        first_turn_seasoned: bool,
        fresh: bool,
        seasoned: bool,
        opponent_fresh: bool,
    }

    fn evolve_legality(
        spec: &MatchSpec,
        basic: CardDefId,
        evo: CardDefId,
        stadium: Option<CardDefId>,
    ) -> EvolveLegality {
        scan("same-turn evolution", |seed| {
            let mut g = Game::deal(spec, seed)?;
            g.has(P0, &[basic, basic, evo])?;
            g.has(P1, &[basic])?;
            if let Some(stadium) = stadium {
                g.has(P0, &[stadium])?;
            }
            g.setup(basic, &[]);
            g.setup(basic, &[]);
            let evolve = |slot: u8| Action::Evolve { def_id: evo, slot };

            // Turn 1 (P0's first turn).
            assert_eq!(g.st.turn(), 1);
            if let Some(stadium) = stadium {
                g.play(stadium);
                assert_eq!(g.stadium(), Some(stadium));
            }
            g.act(Action::PlayBasicToBench { def_id: basic });
            let first_turn_fresh = g.can(evolve(bench(P0, 0)));
            let first_turn_seasoned = g.can(evolve(A0));
            g.end_turn();
            g.end_turn();

            // Turn 3: a creature benched this turn vs one in play since setup.
            assert!(g.main_turn(P0));
            assert_eq!(g.st.turn(), 3);
            g.has(P0, &[basic, evo])?;
            g.act(Action::PlayBasicToBench { def_id: basic });
            let fresh_slot = bench(P0, 1);
            assert_eq!(g.root(fresh_slot), Some(basic));
            let fresh = g.can(evolve(fresh_slot));
            let seasoned = g.can(evolve(A0)) && g.can(evolve(bench(P0, 0)));
            if fresh {
                g.act(evolve(fresh_slot));
                let slot = g.slot(fresh_slot).unwrap();
                assert_eq!(slot.root_def, Some(evo));
                assert_eq!(slot.under_evolutions, vec![basic]);
            }
            g.end_turn();

            // Turn 4: the Stadium is symmetric, so the opponent is checked too.
            assert!(g.main_turn(P1));
            g.has(P1, &[basic, evo])?;
            g.act(Action::PlayBasicToBench { def_id: basic });
            let opponent_fresh = g.can(evolve(bench(P1, 0)));
            Ok(EvolveLegality {
                first_turn_fresh,
                first_turn_seasoned,
                fresh,
                seasoned,
                opponent_fresh,
            })
        })
    }

    #[test]
    fn forest_of_vitality_lets_grass_creatures_evolve_the_turn_they_enter_play() {
        let (pool, fixture) = fixture_pool();
        let (chik, forest) = (id("Chikorita"), id("Forest of Vitality"));
        let deck = [(chik, 9), (fixture, 5), (forest, 6)];
        let spec = spec_from(pool, 3, &deck, &deck);

        // Stadium in play: same-turn Grass evolution for both players, never on a first turn.
        assert_eq!(
            evolve_legality(&spec, chik, fixture, Some(forest)),
            EvolveLegality {
                first_turn_fresh: false,
                first_turn_seasoned: false,
                fresh: true,
                seasoned: true,
                opponent_fresh: true,
            }
        );
        // Control without the Stadium: the normal one-turn wait applies.
        assert_eq!(
            evolve_legality(&spec, chik, fixture, None),
            EvolveLegality {
                first_turn_fresh: false,
                first_turn_seasoned: false,
                fresh: false,
                seasoned: true,
                opponent_fresh: false,
            }
        );
    }

    #[test]
    fn forest_of_vitality_does_not_speed_up_non_grass_evolutions() {
        let (dreepy, drakloak, forest) = (id("Dreepy"), id("Drakloak"), id("Forest of Vitality"));
        let deck = [(dreepy, 9), (drakloak, 5), (forest, 6)];
        let spec = spec(3, &deck, &deck);
        assert_eq!(
            evolve_legality(&spec, dreepy, drakloak, Some(forest)),
            EvolveLegality {
                first_turn_fresh: false,
                first_turn_seasoned: false,
                fresh: false,
                seasoned: true,
                opponent_fresh: false,
            }
        );
    }
}
