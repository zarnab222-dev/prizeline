//! Tier 2C Standard shard: Basic Box (Ogerpon/Bolt/Future), Dhelmise/PBL, and techs.
//!
//! Every card here is authored independently from the public printed card data
//! cited in its `ruling_ref` and the official 2026-02 rulebook. A card is only
//! registered when every printed effect maps exactly onto an existing IR
//! primitive; cards that would need an approximation stay out of the shard.
//!
//! Left out of this shard pending missing IR primitives (owner-reported):
//! - Spiritomb (PBL/35): no primitive multiplies existing damage counters.
//! - Jirachi ex (30C/102): needs damage that ignores Weakness/Resistance on the Active.
//! - Wellspring Mask Ogerpon ex (TWM/64): no optional shuffle-3-attached-Energy cost and
//!   no Bench-only snipe target.
//! - Iron Leaves ex (TEF/25): no switch-host-into-Active, no repeated energy move onto host.
//! - Iron Crown ex (TEF/81): `DamageBoostForTrait` cannot exclude its own name, and there
//!   is no two-distinct-target damage that ignores Weakness/Resistance and effects.
//! - Glass Trumpet (SCR/135): attachment destinations do not enforce distinct hosts.
//! - Koraidon ex (ASC/121): `OppKoLastTurn` counts every opponent-turn Knock Out, not
//!   only Knock Outs by damage from an attack.

use crate::author::{CardDraft, ability, attack, cost_c, cost_p, pick, plain_attack, prog};
use crate::traits::{TRAIT_ANCIENT, TRAIT_HIDE_N_SNEAK, TRAIT_TERA};
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::{DamageScale, TopDeckRest};
use prizeline_core::{
    BoardFilter, CardFilter, Condition, Element, EnergyCost, PassiveEffect, PickDest, PickZone,
    RelSeat,
};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef, TrainerKind,
};

/// Provenance checked line-by-line against the cited public printing pages.
const fn verified(source: &'static str, note: &'static str) -> CardProvenance {
    CardProvenance {
        status: CardVerificationStatus::Verified,
        ruling: RulingRef { source, note },
    }
}

const BASIC_CREATURE: StandardCardEntry = StandardCardEntry {
    canonical_name: "",
    canonical_set: "",
    canonical_number: "",
    supertype: CardSupertype::Creature,
    stage: Some(CreatureStage::Basic),
    trainer_kind: None,
    energy_kind: None,
    element: None,
    hp: 0,
    prize_value: 1,
    trait_mask: 0,
    has_rule_box: false,
    is_ace_spec: false,
    is_tera: false,
    categories: &[],
    provenance: verified("", ""),
};

const ITEM: StandardCardEntry = StandardCardEntry {
    supertype: CardSupertype::Trainer,
    stage: None,
    trainer_kind: Some(TrainerKind::Item),
    ..BASIC_CREATURE
};

/// Bound for "any amount" / "whole hand": exceeds every zone (`MAX_CARDS` is 120).
const ANY_AMOUNT: u8 = u8::MAX;

/// Hand size Naveen draws up to.
const NAVEEN_HAND_SIZE: u8 = 5;

/// Single forced discards Naveen unrolls so its draw cannot come up empty. A hand never
/// exceeds one seat's card count (`MAX_CARDS / 2`), so at most that many minus
/// `NAVEEN_HAND_SIZE - 1` discards are ever needed to fall below the draw target.
const NAVEEN_FORCED_DISCARDS: u8 = (prizeline_core::MAX_CARDS / 2) as u8 - (NAVEEN_HAND_SIZE - 1);

pub const ENTRIES: &[StandardCardEntry] = &[
    StandardCardEntry {
        canonical_name: "Raging Bolt ex",
        canonical_set: "TEF",
        canonical_number: "123",
        element: Some(ElementType::Dragon),
        hp: 240,
        prize_value: 2,
        trait_mask: TRAIT_ANCIENT,
        has_rule_box: true,
        categories: &[
            EffectCategory::DrawCards,
            EffectCategory::EnergyRemoval,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "limitless:TEF/123; pkmncards:raging-bolt-ex-temporal-forces-tef-123 (Ancient tag); official-rulebook-2026-02",
            "Ancient Basic Dragon ex, 240 HP, no Weakness, retreat 3; [C] discards the whole hand then draws 6; [L][F] lets the attacker discard any number of Basic Energy from its own board for 70 damage each",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Passimian",
        canonical_set: "SSP",
        canonical_number: "111",
        element: Some(ElementType::Fighting),
        hp: 110,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:SSP/111; official-rulebook-2026-02",
            "Basic Fighting, 110 HP, weak Psychic, retreat 1; [F][C] does 20 damage per Basic creature its owner has in play",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Tapu Koko ex",
        canonical_set: "JTG",
        canonical_number: "51",
        element: Some(ElementType::Lightning),
        hp: 200,
        prize_value: 2,
        has_rule_box: true,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:JTG/51; official-rulebook-2026-02",
            "Basic Lightning ex, 200 HP, weak Fighting, free retreat; [L][C] does 60 plus 20 per creature on its owner's Bench",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Pokégear 3.0",
        canonical_set: "SVI",
        canonical_number: "186",
        categories: &[EffectCategory::DeckSearchAndShuffle],
        provenance: verified(
            "limitless:SVI/186; limitless:BLK/84; official-rulebook-2026-02",
            "Item: look at the top 7 cards of your deck; you may reveal a Supporter found there and put it into your hand; shuffle the other cards back into the deck",
        ),
        ..ITEM
    },
    StandardCardEntry {
        canonical_name: "Teal Mask Ogerpon ex",
        canonical_set: "TWM",
        canonical_number: "25",
        element: Some(ElementType::Grass),
        hp: 210,
        prize_value: 2,
        trait_mask: TRAIT_TERA,
        has_rule_box: true,
        is_tera: true,
        categories: &[
            EffectCategory::PreventBenchAttackDamage,
            EffectCategory::DrawCards,
            EffectCategory::ActiveAttackDamage,
        ],
        provenance: verified(
            "limitless:TWM/25; limitless:TWM/190; limitless:TWM/211; limitless:TWM/221; limitless:PRE/12; limitless:PRE/145; limitless:PRE/177; limitless:SVP/166; official-rulebook-2026-02",
            "Basic Grass Tera ex, 210 HP, weak Fire, retreat 1; Teal Dance (once during your turn, per copy) attaches a Basic Grass Energy from hand to itself and, if attached, draws a card; [G][G][G] Myriad Leaf Shower does 30 plus 30 per Energy attached to both Active creatures",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Poltchageist",
        canonical_set: "PBL",
        canonical_number: "5",
        element: Some(ElementType::Grass),
        hp: 30,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "limitless:PBL/5; official-rulebook-2026-02",
            "Basic Grass, 30 HP, weak Fire, free retreat; Hide 'n' Sneak prevents all effects of opposing attacks and Abilities done to it (damage is not an effect); [C] places 1 damage counter on the opponent's Active",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Sinistcha",
        canonical_set: "PBL",
        canonical_number: "6",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Grass),
        hp: 60,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::PlaceDamageCounters],
        provenance: verified(
            "limitless:PBL/6; official-rulebook-2026-02",
            "Stage 1 Grass (from Poltchageist), 60 HP, weak Fire, retreat 1; Hide 'n' Sneak; [C] places 4 damage counters on each of the opponent's creatures if its owner has 6 or more creatures with Hide 'n' Sneak in the discard pile (threshold, not scaling)",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Shuppet",
        canonical_set: "PBL",
        canonical_number: "33",
        element: Some(ElementType::Psychic),
        hp: 50,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[EffectCategory::ActiveAttackDamage],
        provenance: verified(
            "limitless:PBL/33; official-rulebook-2026-02",
            "Basic Psychic, 50 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 10",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Banette",
        canonical_set: "PBL",
        canonical_number: "34",
        stage: Some(CreatureStage::Stage1),
        element: Some(ElementType::Psychic),
        hp: 80,
        trait_mask: TRAIT_HIDE_N_SNEAK,
        categories: &[
            EffectCategory::ActiveAttackDamage,
            EffectCategory::DeckSearchAndShuffle,
        ],
        provenance: verified(
            "limitless:PBL/34; official-rulebook-2026-02",
            "Stage 1 Psychic (from Shuppet), 80 HP, weak Darkness, resist Fighting, retreat 1; Hide 'n' Sneak; [P] does 80, then you may search the deck for any card, put it into hand, and shuffle",
        ),
        ..BASIC_CREATURE
    },
    StandardCardEntry {
        canonical_name: "Naveen",
        canonical_set: "POR",
        canonical_number: "79",
        trainer_kind: Some(TrainerKind::Supporter),
        categories: &[EffectCategory::DrawCards],
        provenance: verified(
            "limitless:POR/79; limitless:POR/112; official-rulebook-2026-02",
            "Supporter: before drawing you may discard any number of hand cards, then draw until you have 5 in hand; unusable if no card could be drawn this way (empty deck), and the discard must leave fewer than 5 so the draw is never empty",
        ),
        ..ITEM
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

/// Functional reprints, each page checked for identical stats and attack text.
pub const PRINTING_ALIASES: &[PrintingAlias] = &[
    // Raging Bolt ex
    alias("TEF", "196", "TEF", "123"),
    alias("TEF", "208", "TEF", "123"),
    alias("TEF", "218", "TEF", "123"),
    alias("PRE", "166", "TEF", "123"),
    alias("SVP", "145", "TEF", "123"),
    // Pokégear 3.0 (Scarlet & Violet-era reprint; pre-SV prints are not aliased)
    alias("BLK", "84", "SVI", "186"),
    // Teal Mask Ogerpon ex
    alias("TWM", "190", "TWM", "25"),
    alias("TWM", "211", "TWM", "25"),
    alias("TWM", "221", "TWM", "25"),
    alias("PRE", "12", "TWM", "25"),
    alias("PRE", "145", "TWM", "25"),
    alias("PRE", "177", "TWM", "25"),
    alias("SVP", "166", "TWM", "25"),
    // Naveen
    alias("POR", "112", "POR", "79"),
];

/// "Prevent all effects of your opponent's Pokémon's attacks and Abilities done to
/// this Pokémon. (Damage is not an effect.)"
const HIDE_N_SNEAK: PassiveEffect = PassiveEffect::PreventOppAttackAndAbilityEffects;

/// Creatures with Hide 'n' Sneak in the Sinistcha owner's discard pile.
const SIX_HIDE_N_SNEAK_IN_DISCARD: Condition = Condition::HasZoneMatching {
    seat: RelSeat::Actor,
    zone: PickZone::Discard,
    filter: CardFilter::HasTrait(TRAIT_HIDE_N_SNEAK),
    min: 6,
};

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Darkness, Fighting, Fire, Grass, Lightning, Psychic};
    use RelSeat::{Actor, Opponent};

    let built: Result<Option<CardDraft>, BuildError> = (|| {
        Ok(Some(match (entry.canonical_set, entry.canonical_number) {
            ("TEF", "123") => CardDraft {
                retreat: 3,
                attacks: vec![
                    attack(EnergyCost::colorless(1), 0, |b| {
                        // Discarding the hand is mandatory: min == max == hand size.
                        pick(
                            b,
                            PickZone::Hand,
                            CardFilter::Any,
                            ANY_AMOUNT,
                            ANY_AMOUNT,
                            PickDest::ActorDiscard,
                            true,
                        );
                        b.draw(Actor, 6);
                    })?,
                    attack(EnergyCost::dual(Lightning, 1, Fighting, 1, 0), 0, |b| {
                        b.discard_own_board_energy(ANY_AMOUNT, true)
                            .deal_scaled_damage(0, 70, DamageScale::LastCount, false);
                    })?,
                ],
                ..CardDraft::default()
            },
            ("SSP", "111") => CardDraft {
                weakness: Some(Psychic),
                retreat: 1,
                attacks: vec![attack(EnergyCost::single(Fighting, 1, 1), 0, |b| {
                    b.deal_scaled_damage(
                        0,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::Basic),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("JTG", "51") => CardDraft {
                weakness: Some(Fighting),
                retreat: 0,
                attacks: vec![attack(EnergyCost::single(Lightning, 1, 1), 60, |b| {
                    b.deal_scaled_damage(
                        60,
                        20,
                        DamageScale::BoardCount(Actor, BoardFilter::BenchOnly),
                        false,
                    );
                })?],
                ..CardDraft::default()
            },
            ("SVI", "186") => CardDraft {
                trainer: Some(prog(|b| {
                    b.precondition(Condition::DeckNonEmpty(Actor))
                        .top_deck_pick_revealed(
                            7,
                            0,
                            1,
                            CardFilter::Supporter,
                            TopDeckRest::ShuffleIntoDeck,
                        );
                })?),
                ..CardDraft::default()
            },
            ("TWM", "25") => {
                let grass = CardFilter::BasicEnergyOfElement(Grass);
                CardDraft {
                    weakness: Some(Fire),
                    retreat: 1,
                    // "Once during your turn" binds each copy separately: no named group.
                    ability: Some(ability(None, false, |b| {
                        b.precondition(Condition::HasZoneMatching {
                            seat: Actor,
                            zone: PickZone::Hand,
                            filter: grass,
                            min: 1,
                        });
                        // The precondition guarantees the attach, so the draw that is
                        // conditional on attaching always follows (an empty deck draws 0).
                        pick(
                            b,
                            PickZone::Hand,
                            grass,
                            1,
                            1,
                            PickDest::AttachToHost,
                            false,
                        );
                        b.draw(Actor, 1);
                    })?),
                    attacks: vec![attack(EnergyCost::single(Grass, 3, 0), 30, |b| {
                        b.deal_scaled_damage(30, 30, DamageScale::BothActivesAttachedEnergy, false);
                    })?],
                    ..CardDraft::default()
                }
            }
            ("PBL", "5") => CardDraft {
                weakness: Some(Fire),
                retreat: 0,
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.place_counters_on_seat_active(Opponent, 1);
                })?],
                ..CardDraft::default()
            },
            ("PBL", "6") => CardDraft {
                weakness: Some(Fire),
                retreat: 1,
                evolves_from: Some("Poltchageist"),
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_c(1), 0, |b| {
                    b.when(SIX_HIDE_N_SNEAK_IN_DISCARD, |b| {
                        b.place_counters_on_each_opp_slot(4);
                    });
                })?],
                ..CardDraft::default()
            },
            ("PBL", "33") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                passive: HIDE_N_SNEAK,
                attacks: vec![plain_attack(cost_p(), 10)?],
                ..CardDraft::default()
            },
            ("PBL", "34") => CardDraft {
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                evolves_from: Some("Shuppet"),
                passive: HIDE_N_SNEAK,
                attacks: vec![attack(cost_p(), 80, |b| {
                    b.deal_active_damage(80);
                    b.when(Condition::DeckNonEmpty(Actor), |b| {
                        let skip = b.declare_label();
                        let search = b.declare_label();
                        let done = b.declare_label();
                        b.choose_mode_to(&[skip, search])
                            .bind_label(skip)
                            .jump_to(done)
                            .bind_label(search);
                        pick(
                            b,
                            PickZone::Deck,
                            CardFilter::Any,
                            1,
                            1,
                            PickDest::ActorHand,
                            false,
                        );
                        b.shuffle_deck(Actor).bind_label(done);
                    });
                })?],
                ..CardDraft::default()
            },
            ("POR", "79") => CardDraft {
                trainer: Some(prog(|b| {
                    // Any discard still leaves a draw possible, so only an empty deck
                    // makes "you can't draw any cards in this way" true at play time.
                    b.precondition(Condition::DeckNonEmpty(Actor));
                    pick(
                        b,
                        PickZone::Hand,
                        CardFilter::Any,
                        0,
                        ANY_AMOUNT,
                        PickDest::ActorDiscard,
                        false,
                    );
                    // The card cannot resolve without drawing: while the hand is still at
                    // or above the target, one more discard is mandatory. Forward-only
                    // control flow, so the loop is unrolled to the largest possible hand.
                    for _ in 0..NAVEEN_FORCED_DISCARDS {
                        b.unless(Condition::HandSizeBelow(NAVEEN_HAND_SIZE), |b| {
                            pick(
                                b,
                                PickZone::Hand,
                                CardFilter::Any,
                                1,
                                1,
                                PickDest::ActorDiscard,
                                false,
                            );
                        });
                    }
                    b.draw_until_hand_size(NAVEEN_HAND_SIZE);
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
    use crate::author::compile_standard_card_pool;
    use crate::traits::{TRAIT_FUTURE, TRAIT_TERA};
    use crate::worlds_2026::{CompiledCardPool, card_def_id, resolved_deck_def_ids};
    use crate::{
        PrintingId, all_standard_cards, lookup_card, parse_and_validate_standard_deck,
        resolve_printing,
    };
    use prizeline_core::{
        Action, BoardSlotView, CardDefId, ChanceSpec, FormatConfig, Instr, MatchSpec, MatchState,
        PassiveEffect, Phase, Seat, Stage, StepOutcome, Supertype, active_slot, bench_slot,
        discard_pile, hand_pile,
    };
    use prizeline_dsl::{render_program_text, verify_program};

    // -----------------------------------------------------------------------
    // Harness: positions are reached only through public kernel transitions from
    // `MatchState::new_initial`, with `verify_invariants()` after every step. Decks
    // are shrunk (deck size / prize count only); every in-turn rule stays
    // `STANDARD_2026_02`.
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

    fn id(name: &str) -> CardDefId {
        match ENTRIES.iter().find(|e| e.canonical_name == name) {
            Some(e) => printing_id(e.canonical_set, e.canonical_number),
            None => card_def_id(name).unwrap_or_else(|| panic!("unknown card {name}")),
        }
    }

    type Deck<'a> = &'a [(CardDefId, usize)];

    fn spec(prizes: u8, p0: Deck, p1: Deck) -> MatchSpec {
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
        let pool = pool();
        MatchSpec::with_programs(format, pool.card_defs, pool.programs, &p0, &p1)
            .expect("scripted spec")
    }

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

        fn attach(&mut self, def_id: CardDefId, slot: u8) {
            self.act(Action::AttachEnergy { def_id, slot });
        }

        fn pile(&self, pile: usize) -> Vec<CardDefId> {
            self.st.debug_pile_card_defs(self.spec, pile)
        }

        fn hand(&self, seat: Seat) -> Vec<CardDefId> {
            self.pile(hand_pile(seat))
        }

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

        fn damage(&self, slot: u8) -> u16 {
            self.slot(slot).expect("occupied slot").damage
        }

        fn energy(&self, slot: u8) -> Vec<CardDefId> {
            self.slot(slot).expect("occupied slot").attached_energy
        }
    }

    fn sorted(mut v: Vec<CardDefId>) -> Vec<CardDefId> {
        v.sort();
        v
    }

    // -----------------------------------------------------------------------
    // Registry, compilation, admission, rendering
    // -----------------------------------------------------------------------

    const SHARD_DECKLIST: &str = "\
Pokémon: 32
4 Raging Bolt ex TEF 123
4 Passimian SSP 111
4 Tapu Koko ex JTG 51
4 Teal Mask Ogerpon ex TWM 25
4 Poltchageist PBL 5
4 Sinistcha PBL 6
4 Shuppet PBL 33
4 Banette PBL 34

Trainer: 8
4 Pokégear 3.0 SVI 186
4 Naveen POR 79

Energy: 20
7 Lightning Energy MEE 12
7 Fighting Energy MEE 14
6 Grass Energy MEE 9
Total Cards: 60
";

    #[test]
    fn entries_are_unique_verified_and_cite_their_printing() {
        for (i, card) in ENTRIES.iter().enumerate() {
            let printing = format!("{}/{}", card.canonical_set, card.canonical_number);
            let p = &card.provenance;
            assert_eq!(p.status, CardVerificationStatus::Verified, "{printing}");
            assert!(
                p.ruling.source.contains(&format!("limitless:{printing}")),
                "{printing}"
            );
            assert!(
                p.ruling.source.contains("official-rulebook-2026-02"),
                "{printing}"
            );
            assert!(!p.ruling.note.trim().is_empty(), "{printing}");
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
        for entry in ENTRIES {
            let name = entry.canonical_name;
            let def_id = printing_id(entry.canonical_set, entry.canonical_number);
            let def = &pool.card_defs[def_id.0 as usize];
            let text = &pool.card_text[def_id.0 as usize];
            assert_eq!(def.id, def_id, "{name}: dense id");
            assert!(!text.trim().is_empty(), "{name}: empty card text");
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
            let programs = def
                .attacks
                .iter()
                .flatten()
                .map(|atk| atk.program.expect("every attack is program-backed"))
                .chain(def.ability.and_then(|ab| ab.program))
                .chain(def.trainer_program);
            for pid in programs {
                let program = &pool.programs[pid.0 as usize];
                verify_program(program).expect("program re-verifies");
                assert!(!render_program_text(program).trim().is_empty());
            }
            let printing = (entry.canonical_set, entry.canonical_number);
            assert_eq!(def.ability.is_some(), printing == ("TWM", "25"), "{name}");
            assert!(def.trigger.is_none(), "{name}");
            assert_eq!(
                def.trainer_program.is_some(),
                entry.supertype == CardSupertype::Trainer,
                "{name}"
            );
            let passive = if entry.trait_mask & TRAIT_HIDE_N_SNEAK == 0 {
                PassiveEffect::None
            } else {
                PassiveEffect::PreventOppAttackAndAbilityEffects
            };
            assert_eq!(def.passive, passive, "{name}");
        }
    }

    /// One printed creature: (printing, stage, evolves from, hp, element, weakness,
    /// resistance, retreat, prize value, rule box, trait mask, Tera).
    struct Printed {
        printing: (&'static str, &'static str),
        stage: Stage,
        evolves_from: Option<&'static str>,
        hp: u16,
        element: Element,
        weakness: Option<Element>,
        resistance: Option<Element>,
        retreat: u8,
        prize: u8,
        rule_box: bool,
        traits: u32,
        tera: bool,
    }

    const BASIC_PRINTED: Printed = Printed {
        printing: ("", ""),
        stage: Stage::Basic,
        evolves_from: None,
        hp: 0,
        element: Element::Colorless,
        weakness: None,
        resistance: None,
        retreat: 0,
        prize: 1,
        rule_box: false,
        traits: 0,
        tera: false,
    };

    /// Printed-stat golden table for every creature in the shard.
    #[test]
    fn creature_stats_match_printed_golden_table() {
        use Element::{Darkness, Dragon, Fighting, Fire, Grass, Lightning, Psychic};
        let golden = [
            Printed {
                printing: ("TEF", "123"),
                hp: 240,
                element: Dragon,
                retreat: 3,
                prize: 2,
                rule_box: true,
                traits: TRAIT_ANCIENT,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("SSP", "111"),
                hp: 110,
                element: Fighting,
                weakness: Some(Psychic),
                retreat: 1,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("JTG", "51"),
                hp: 200,
                element: Lightning,
                weakness: Some(Fighting),
                prize: 2,
                rule_box: true,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("TWM", "25"),
                hp: 210,
                element: Grass,
                weakness: Some(Fire),
                retreat: 1,
                prize: 2,
                rule_box: true,
                traits: TRAIT_TERA,
                tera: true,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("PBL", "5"),
                hp: 30,
                element: Grass,
                weakness: Some(Fire),
                traits: TRAIT_HIDE_N_SNEAK,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("PBL", "6"),
                stage: Stage::Stage1,
                evolves_from: Some("Poltchageist"),
                hp: 60,
                element: Grass,
                weakness: Some(Fire),
                retreat: 1,
                traits: TRAIT_HIDE_N_SNEAK,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("PBL", "33"),
                hp: 50,
                element: Psychic,
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                traits: TRAIT_HIDE_N_SNEAK,
                ..BASIC_PRINTED
            },
            Printed {
                printing: ("PBL", "34"),
                stage: Stage::Stage1,
                evolves_from: Some("Shuppet"),
                hp: 80,
                element: Psychic,
                weakness: Some(Darkness),
                resistance: Some(Fighting),
                retreat: 1,
                traits: TRAIT_HIDE_N_SNEAK,
                ..BASIC_PRINTED
            },
        ];
        let creatures = ENTRIES
            .iter()
            .filter(|e| e.supertype == CardSupertype::Creature)
            .count();
        assert_eq!(golden.len(), creatures);
        let pool = pool();
        for g in golden {
            let (set, number) = g.printing;
            let def = &pool.card_defs[printing_id(set, number).0 as usize];
            let tag = format!("{set} {number}");
            assert_eq!(def.supertype, Supertype::Creature, "{tag}");
            assert_eq!(def.stage, Some(g.stage), "{tag} stage");
            let base = g
                .evolves_from
                .map(|n| pool.card_defs[id(n).0 as usize].species_id);
            assert_eq!(def.evolves_from_species, base, "{tag} evolves_from");
            assert_eq!(def.hp, g.hp, "{tag} hp");
            assert_eq!(def.element, g.element, "{tag} element");
            assert_eq!(def.weakness, g.weakness, "{tag} weakness");
            assert_eq!(def.resistance, g.resistance, "{tag} resistance");
            assert_eq!(def.retreat_cost, g.retreat, "{tag} retreat");
            assert_eq!(def.prize_value, g.prize, "{tag} prize");
            assert_eq!(def.has_rule_box, g.rule_box, "{tag} rule box");
            assert_eq!(def.trait_mask, g.traits, "{tag} traits");
            assert_eq!(def.trait_mask & TRAIT_FUTURE, 0, "{tag}");
            assert_eq!(def.is_tera, g.tera, "{tag} tera");
            assert!(!def.is_ace_spec, "{tag} ace spec");
        }
    }

    #[test]
    fn attack_costs_and_programs_match_printed_attacks() {
        use Element::{Fighting, Lightning};
        let pool = pool();
        let def = |set, number| pool.card_defs[printing_id(set, number).0 as usize];
        let program =
            |atk: prizeline_core::AttackDef| &pool.programs[atk.program.unwrap().0 as usize].instrs;

        let bolt = def("TEF", "123");
        let [Some(roar), Some(thunder)] = bolt.attacks else {
            panic!("Raging Bolt ex has two attacks")
        };
        assert_eq!(roar.cost, EnergyCost::colorless(1));
        assert_eq!(roar.base_damage, 0);
        assert!(matches!(
            program(roar)[..],
            [
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: CardFilter::Any,
                    min: ANY_AMOUNT,
                    max: ANY_AMOUNT,
                    dest: PickDest::ActorDiscard,
                    ..
                },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 6
                },
                Instr::Halt,
            ]
        ));
        assert_eq!(thunder.cost, EnergyCost::dual(Lightning, 1, Fighting, 1, 0));
        assert_eq!(
            program(thunder)[..],
            [
                Instr::DiscardOwnBoardEnergy {
                    max: ANY_AMOUNT,
                    basic_only: true
                },
                Instr::DealScaledDamage {
                    base: 0,
                    per_unit: 70,
                    scale: DamageScale::LastCount,
                    ignore_defender_effects: false,
                },
                Instr::Halt,
            ]
        );

        let passimian = def("SSP", "111");
        assert_eq!(passimian.attacks[1], None);
        let throw = passimian.attacks[0].unwrap();
        assert_eq!(throw.cost, EnergyCost::single(Fighting, 1, 1));
        assert_eq!(
            program(throw)[..],
            [
                Instr::DealScaledDamage {
                    base: 0,
                    per_unit: 20,
                    scale: DamageScale::BoardCount(RelSeat::Actor, BoardFilter::Basic),
                    ignore_defender_effects: false,
                },
                Instr::Halt,
            ]
        );

        let koko = def("JTG", "51");
        assert_eq!(koko.attacks[1], None);
        let linked = koko.attacks[0].unwrap();
        assert_eq!(linked.cost, EnergyCost::single(Lightning, 1, 1));
        assert_eq!(linked.base_damage, 60);
        assert_eq!(
            program(linked)[..],
            [
                Instr::DealScaledDamage {
                    base: 60,
                    per_unit: 20,
                    scale: DamageScale::BoardCount(RelSeat::Actor, BoardFilter::BenchOnly),
                    ignore_defender_effects: false,
                },
                Instr::Halt,
            ]
        );
    }

    #[test]
    fn shard_decklist_validates_and_admits_into_a_standard_match_spec() {
        let deck = parse_and_validate_standard_deck(SHARD_DECKLIST).expect("shard deck validates");
        assert_eq!(deck.total_cards(), 60);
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
                (a.canonical_set, a.canonical_number)
            );
            assert!(
                ENTRIES.contains(target),
                "alias {} {} leaves this shard",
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
        let canonical = parse_and_validate_standard_deck(SHARD_DECKLIST);
        for reprint in ["TEF 196", "TEF 208", "TEF 218", "PRE 166", "SVP 145"] {
            let list = SHARD_DECKLIST.replace(
                "Raging Bolt ex TEF 123",
                &format!("Raging Bolt ex {reprint}"),
            );
            assert_ne!(list, SHARD_DECKLIST);
            assert_eq!(
                parse_and_validate_standard_deck(&list),
                canonical,
                "{reprint}"
            );
        }
        // A fifth copy across canonical + reprint printings is rejected by name.
        let five =
            SHARD_DECKLIST.replace("7 Lightning", "6 Lightning") + "1 Raging Bolt ex PRE 166\n";
        assert!(five.contains("6 Lightning"));
        assert!(parse_and_validate_standard_deck(&five).is_err());
        for (name, printed, reprints) in [
            ("Pokégear 3.0", "SVI 186", &["BLK 84"][..]),
            (
                "Teal Mask Ogerpon ex",
                "TWM 25",
                &[
                    "TWM 190", "TWM 211", "TWM 221", "PRE 12", "PRE 145", "PRE 177", "SVP 166",
                ],
            ),
            ("Naveen", "POR 79", &["POR 112"]),
        ] {
            for reprint in reprints {
                let list = SHARD_DECKLIST
                    .replace(&format!("{name} {printed}"), &format!("{name} {reprint}"));
                assert_ne!(list, SHARD_DECKLIST);
                assert_eq!(
                    parse_and_validate_standard_deck(&list),
                    canonical,
                    "{reprint}"
                );
            }
        }
        // Pre-Scarlet & Violet Pokégear prints are deliberately not aliased.
        for (set, number) in [("SSH", "174"), ("UNB", "182"), ("HS", "96")] {
            assert!(
                lookup_card(&PrintingId::new(set, number)).is_none(),
                "{set} {number}"
            );
        }
    }

    // -----------------------------------------------------------------------
    // Mechanics through the kernel
    // -----------------------------------------------------------------------

    #[test]
    fn passimian_counts_only_its_owners_basics_in_play() {
        let (passimian, bolt, fighting) =
            (id("Passimian"), id("Raging Bolt ex"), id("Fighting Energy"));
        let spec = spec(
            3,
            &[(passimian, 14), (fighting, 16)],
            &[(bolt, 10), (passimian, 10), (fighting, 10)],
        );
        let attack = Action::Attack { attack_idx: 0 };
        scan("passimian", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[passimian, passimian, passimian, fighting])?;
            g.has(P1, &[bolt, passimian, passimian, passimian])?;
            g.setup(passimian, &[passimian, passimian]);
            // The opponent's three extra Basics must not add damage.
            g.setup(bolt, &[passimian, passimian, passimian]);
            assert!(g.main_turn(P0));
            g.attach(fighting, A0);
            g.end_turn();
            g.end_turn();
            assert!(g.main_turn(P0));
            g.has(P0, &[fighting])?;
            assert!(!g.can(attack), "one Energy does not pay [F][C]");
            g.attach(fighting, A0);
            g.act(attack);
            g.decline();
            assert!(g.main_turn(P1));
            // 3 own Basics x 20; the Dragon defender has no Weakness/Resistance.
            assert_eq!(g.damage(A1), 60);
            Ok(())
        });
    }

    #[test]
    fn tapu_koko_ex_adds_20_per_own_benched_creature_only() {
        let (koko, passimian, bolt, lightning) = (
            id("Tapu Koko ex"),
            id("Passimian"),
            id("Raging Bolt ex"),
            id("Lightning Energy"),
        );
        let spec = spec(
            3,
            &[(koko, 8), (passimian, 8), (lightning, 14)],
            &[(bolt, 10), (passimian, 12), (lightning, 8)],
        );
        let attack = Action::Attack { attack_idx: 0 };
        scan("tapu koko", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[koko, passimian, passimian, lightning])?;
            g.has(P1, &[bolt, passimian, passimian, passimian])?;
            g.setup(koko, &[passimian, passimian]);
            g.setup(bolt, &[passimian, passimian, passimian]);
            assert!(g.main_turn(P0));
            g.attach(lightning, A0);
            g.end_turn();
            g.end_turn();
            assert!(g.main_turn(P0));
            g.has(P0, &[lightning])?;
            g.attach(lightning, A0);
            g.act(attack);
            g.decline();
            assert!(g.main_turn(P1));
            // 60 + 2 own Benched x 20; the opponent's 3 Benched do not count.
            assert_eq!(g.damage(A1), 100);
            Ok(())
        });
    }

    #[test]
    fn tapu_koko_ex_retreats_for_free() {
        let (koko, passimian, lightning) =
            (id("Tapu Koko ex"), id("Passimian"), id("Lightning Energy"));
        let spec = spec(
            3,
            &[(koko, 10), (passimian, 10), (lightning, 10)],
            &[(passimian, 20), (lightning, 10)],
        );
        scan("tapu koko retreat", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[koko, passimian])?;
            g.setup(koko, &[passimian]);
            g.setup(passimian, &[]);
            assert!(g.main_turn(P0));
            assert!(g.energy(A0).is_empty());
            g.act(Action::Retreat {
                bench_slot: bench(P0, 0),
            });
            assert_eq!(g.slot(A0).unwrap().root_def, Some(passimian));
            assert_eq!(g.slot(bench(P0, 0)).unwrap().root_def, Some(koko));
            Ok(())
        });
    }

    #[test]
    fn raging_bolt_ex_burst_roar_discards_whole_hand_then_draws_six() {
        let (bolt, passimian, lightning, fighting) = (
            id("Raging Bolt ex"),
            id("Passimian"),
            id("Lightning Energy"),
            id("Fighting Energy"),
        );
        let spec = spec(
            3,
            &[(bolt, 6), (passimian, 6), (lightning, 9), (fighting, 9)],
            &[(passimian, 20), (fighting, 10)],
        );
        let roar = Action::Attack { attack_idx: 0 };
        scan("burst roar", |seed| {
            let mut g = Game::deal(&spec, seed)?;
            g.has(P0, &[bolt, lightning])?;
            g.setup(bolt, &[]);
            g.setup(passimian, &[]);
            assert!(g.main_turn(P0));
            g.attach(lightning, A0);
            g.end_turn();
            g.end_turn();
            assert!(g.main_turn(P0));
            let before = g.hand(P0);
            if before.len() < 3 {
                return Err("hand too small to observe the discard".into());
            }
            let deck_before = g.st.player_view(&spec, P0).own_deck_len;
            g.act(roar);
            // Every hand card must be discarded: `Done` is never offered mid-discard.
            while g.at_prompt() {
                let legal = g.legal();
                assert!(
                    !legal.contains(&Action::Done),
                    "discarding the hand is mandatory"
                );
                g.act(legal[0]);
            }
            assert!(g.main_turn(P1));
            assert_eq!(sorted(g.pile(discard_pile(P0))), sorted(before));
            assert_eq!(g.hand(P0).len(), 6);
            assert_eq!(g.st.player_view(&spec, P0).own_deck_len, deck_before - 6);
            assert_eq!(g.damage(A1), 0, "Burst Roar does no damage");
            Ok(())
        });

        // Empty-hand Burst Roar skips the discard prompt and still draws 6.
        let pool = compile_standard_card_pool().unwrap();
        let energy_slot = [(lightning, 0)];
        let mut board =
            [prizeline_core::SettledBoardSlot::default(); prizeline_core::MAX_BOARD_SLOTS];
        board[0] = prizeline_core::SettledBoardSlot {
            root: Some((bolt, 0)),
            attached_energy: &energy_slot,
            turn_entered: 1,
            ..prizeline_core::SettledBoardSlot::default()
        };
        board[prizeline_core::active_slot(P1)] = prizeline_core::SettledBoardSlot {
            root: Some((passimian, 0)),
            turn_entered: 1,
            ..prizeline_core::SettledBoardSlot::default()
        };
        let prizes = [(fighting, 0); 6];
        let deck0 = vec![(fighting, 0); 52];
        let deck1 = vec![(fighting, 0); 53];
        let mut d0 = vec![bolt, lightning];
        d0.extend(std::iter::repeat_n(fighting, 58));
        let mut d1 = vec![passimian];
        d1.extend(std::iter::repeat_n(fighting, 59));
        let empty_spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &d0,
            &d1,
        )
        .unwrap();
        let snap = prizeline_core::SettledMainSnapshot {
            run_seed: 11,
            episode_id: 0,
            turn: 3,
            first_seat: P0,
            active_seat: P0,
            flags: [0; 2],
            bench_limit: [5; 2],
            ability_group_used: [0; 2],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &board,
            hand: [&[], &[]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&deck0, &deck1],
            prizes: [&prizes, &prizes],
        };
        let (mut st, _) =
            prizeline_core::MatchState::from_settled_main_snapshot(&empty_spec, &snap).unwrap();
        st.apply_action(&empty_spec, roar).unwrap();
        assert_eq!(st.phase(), prizeline_core::Phase::Main);
        assert_eq!(st.active_seat(), P1);
        assert_eq!(st.player_view(&empty_spec, P0).own_hand.len(), 6);
        assert!(st.player_view(&empty_spec, P0).own_discard.is_empty());
        st.verify_invariants().unwrap();
    }

    /// Two Basic Energy on the Active and one on the Bench: discarding all three does
    /// 210; declining discards nothing and does no damage.
    #[test]
    fn raging_bolt_ex_bellowing_thunder_scales_with_board_energy_discarded() {
        let (bolt, passimian, lightning, fighting) = (
            id("Raging Bolt ex"),
            id("Passimian"),
            id("Lightning Energy"),
            id("Fighting Energy"),
        );
        let spec = spec(
            3,
            &[(bolt, 6), (passimian, 6), (lightning, 9), (fighting, 9)],
            &[(bolt, 20), (fighting, 10)],
        );
        let thunder = Action::Attack { attack_idx: 1 };
        for discard_all in [true, false] {
            scan("bellowing thunder", |seed| {
                let mut g = Game::deal(&spec, seed)?;
                g.has(P0, &[bolt, passimian, lightning])?;
                g.has(P1, &[bolt])?;
                g.setup(bolt, &[passimian]);
                g.setup(bolt, &[]);
                assert!(g.main_turn(P0));
                g.attach(lightning, A0);
                g.end_turn();
                g.end_turn();
                g.has(P0, &[fighting])?;
                g.attach(fighting, A0);
                g.end_turn();
                g.end_turn();
                assert!(g.main_turn(P0));
                g.has(P0, &[fighting])?;
                g.attach(fighting, bench(P0, 0));
                assert!(g.can(thunder));
                g.act(thunder);
                if discard_all {
                    g.take_all();
                } else {
                    g.decline();
                }
                assert!(g.main_turn(P1));
                if discard_all {
                    assert_eq!(g.damage(A1), 210);
                    assert!(g.energy(A0).is_empty());
                    assert!(g.energy(bench(P0, 0)).is_empty());
                    assert_eq!(
                        sorted(g.pile(discard_pile(P0))),
                        sorted(vec![lightning, fighting, fighting])
                    );
                } else {
                    assert_eq!(g.damage(A1), 0);
                    assert_eq!(sorted(g.energy(A0)), sorted(vec![lightning, fighting]));
                    assert_eq!(g.energy(bench(P0, 0)), vec![fighting]);
                    assert!(g.pile(discard_pile(P0)).is_empty());
                }
                Ok(())
            });
        }
    }

    // Wave 2C program shapes
    // -----------------------------------------------------------------------

    #[test]
    fn wave_2c_programs_match_printed_text() {
        use Element::{Grass, Psychic};
        let pool = pool();
        let def = |set, number| pool.card_defs[printing_id(set, number).0 as usize];
        let instrs = |pid: Option<prizeline_core::ProgramId>| {
            let program = &pool.programs[pid.expect("program-backed").0 as usize];
            (program.preconditions.clone(), program.instrs.clone())
        };

        let (pre, code) = instrs(def("SVI", "186").trainer_program);
        assert_eq!(pre, [Condition::DeckNonEmpty(RelSeat::Actor)]);
        assert_eq!(
            code,
            [
                Instr::TopDeckPick {
                    look: 7,
                    min: 0,
                    max: 1,
                    filter: CardFilter::Supporter,
                    rest_dest: TopDeckRest::ShuffleIntoDeck,
                    reveal_public: true,
                    dest: PickDest::ActorHand,
                },
                Instr::Halt,
            ]
        );

        let ogerpon = def("TWM", "25");
        let dance = ogerpon.ability.expect("Teal Dance");
        assert_eq!(dance.named_group_bit, None, "per-copy once per turn");
        assert!(!dance.requires_opp_ko_last_turn && !dance.is_self_ko);
        let grass = CardFilter::BasicEnergyOfElement(Grass);
        let (pre, code) = instrs(dance.program);
        assert_eq!(
            pre,
            [Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: grass,
                min: 1,
            }]
        );
        assert_eq!(
            code,
            [
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Hand,
                    filter: grass,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::AttachToHost,
                    reveal_public: false,
                },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1
                },
                Instr::Halt,
            ]
        );
        assert_eq!(ogerpon.attacks[1], None);
        let shower = ogerpon.attacks[0].unwrap();
        assert_eq!(shower.cost, EnergyCost::single(Grass, 3, 0));
        assert_eq!(shower.base_damage, 30);
        assert_eq!(
            instrs(shower.program).1,
            [
                Instr::DealScaledDamage {
                    base: 30,
                    per_unit: 30,
                    scale: DamageScale::BothActivesAttachedEnergy,
                    ignore_defender_effects: false,
                },
                Instr::Halt,
            ]
        );

        let drop = def("PBL", "5").attacks[0].unwrap();
        assert_eq!(drop.cost, EnergyCost::colorless(1));
        assert_eq!(
            instrs(drop.program).1,
            [
                Instr::PlaceCountersOnSeatActive {
                    seat: RelSeat::Opponent,
                    counters: 1
                },
                Instr::Halt,
            ]
        );

        let spin = def("PBL", "6").attacks[0].unwrap();
        assert_eq!(spin.cost, EnergyCost::colorless(1));
        assert_eq!(spin.base_damage, 0);
        assert!(matches!(
            instrs(spin.program).1[..],
            [
                Instr::JumpIf { .. },
                Instr::Jump { .. },
                Instr::PlaceCountersOnEachOppSlot { counters: 4 },
                Instr::Halt,
            ] | [
                Instr::JumpIf { .. },
                Instr::PlaceCountersOnEachOppSlot { counters: 4 },
                Instr::Halt,
            ]
        ));

        let hang = def("PBL", "33").attacks[0].unwrap();
        assert_eq!(hang.cost, EnergyCost::single(Psychic, 1, 0));
        assert_eq!(
            instrs(hang.program).1,
            [Instr::DealActiveDamage { base: 10 }, Instr::Halt]
        );

        let pull = def("PBL", "34").attacks[0].unwrap();
        assert_eq!(pull.cost, EnergyCost::single(Psychic, 1, 0));
        assert_eq!(pull.base_damage, 80);
        let (_, code) = instrs(pull.program);
        assert_eq!(code[0], Instr::DealActiveDamage { base: 80 });
        assert!(code.iter().any(|i| matches!(
            i,
            Instr::PickFromZone {
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 1,
                max: 1,
                dest: PickDest::ActorHand,
                reveal_public: false,
                ..
            }
        )));
        assert!(code.contains(&Instr::ShuffleDeck {
            seat: RelSeat::Actor
        }));

        let (pre, code) = instrs(def("POR", "79").trainer_program);
        assert_eq!(pre, [Condition::DeckNonEmpty(RelSeat::Actor)]);
        let forced = code
            .iter()
            .filter(|i| matches!(i, Instr::PickFromZone { min: 1, max: 1, .. }))
            .count();
        assert_eq!(forced, usize::from(NAVEEN_FORCED_DISCARDS));
        assert_eq!(
            code[code.len() - 2..],
            [Instr::DrawUntilHandSize { count: 5 }, Instr::Halt]
        );
    }

    // -----------------------------------------------------------------------
    // Exact positions: settled main-phase snapshots (deck order is top-first),
    // driven only through public kernel transitions with invariants checked.
    // -----------------------------------------------------------------------

    #[derive(Clone)]
    struct Mon {
        def: CardDefId,
        under: Vec<CardDefId>,
        energy: Vec<CardDefId>,
        damage: u16,
    }

    fn mon(def: CardDefId) -> Mon {
        Mon {
            def,
            under: Vec::new(),
            energy: Vec::new(),
            damage: 0,
        }
    }

    impl Mon {
        fn on(mut self, basic: CardDefId) -> Self {
            self.under.push(basic);
            self
        }

        fn with(mut self, energy: &[CardDefId]) -> Self {
            self.energy.extend_from_slice(energy);
            self
        }

        fn hurt(mut self, damage: u16) -> Self {
            self.damage = damage;
            self
        }
    }

    /// One seat: `board[0]` is the Active, the rest the Bench in order. Unlisted cards
    /// are `filler`, padded below `deck` (or into the discard when `empty_deck`).
    struct Side {
        board: Vec<Mon>,
        hand: Vec<CardDefId>,
        deck: Vec<CardDefId>,
        discard: Vec<CardDefId>,
        filler: CardDefId,
        empty_deck: bool,
    }

    fn side(board: Vec<Mon>, filler: CardDefId) -> Side {
        Side {
            board,
            hand: Vec::new(),
            deck: Vec::new(),
            discard: Vec::new(),
            filler,
            empty_deck: false,
        }
    }

    /// Settled turn-3 main phase with P0 to act; Standard deck size and Prize count.
    fn position(p0: &Side, p1: &Side) -> (MatchSpec, MatchState) {
        const DECK: usize = 60;
        const PRIZES: usize = 6;
        let tag = |v: &[CardDefId]| v.iter().map(|&d| (d, 0)).collect::<Vec<_>>();
        let mut lists = [Vec::new(), Vec::new()];
        let mut decks = [Vec::new(), Vec::new()];
        let mut discards = [Vec::new(), Vec::new()];
        let mut prizes = [Vec::new(), Vec::new()];
        let mut hands = [Vec::new(), Vec::new()];
        for (seat, s) in [p0, p1].into_iter().enumerate() {
            let mut all = Vec::new();
            for m in &s.board {
                all.push(m.def);
                all.extend_from_slice(&m.under);
                all.extend_from_slice(&m.energy);
            }
            all.extend_from_slice(&s.hand);
            all.extend_from_slice(&s.discard);
            all.extend_from_slice(&s.deck);
            let pad = DECK - PRIZES - all.len();
            let mut deck = s.deck.clone();
            let mut discard = s.discard.clone();
            let target = if s.empty_deck {
                &mut discard
            } else {
                &mut deck
            };
            target.extend(std::iter::repeat_n(s.filler, pad));
            all.extend(std::iter::repeat_n(s.filler, pad + PRIZES));
            decks[seat] = tag(&deck);
            discards[seat] = tag(&discard);
            prizes[seat] = tag(&[s.filler; PRIZES]);
            hands[seat] = tag(&s.hand);
            lists[seat] = all;
        }
        let pool = pool();
        let spec = MatchSpec::with_programs(
            FormatConfig::STANDARD_2026_02,
            pool.card_defs,
            pool.programs,
            &lists[0],
            &lists[1],
        )
        .expect("snapshot spec");

        let placed: Vec<(usize, &Mon)> = [(P0, p0), (P1, p1)]
            .into_iter()
            .flat_map(|(seat, s)| {
                s.board.iter().enumerate().map(move |(i, m)| {
                    let slot = match i {
                        0 => active_slot(seat),
                        _ => bench_slot(seat, i - 1),
                    };
                    (slot, m)
                })
            })
            .collect();
        let attached: Vec<[Vec<(CardDefId, i32)>; 2]> = placed
            .iter()
            .map(|(_, m)| [tag(&m.under), tag(&m.energy)])
            .collect();
        let mut board =
            [prizeline_core::SettledBoardSlot::default(); prizeline_core::MAX_BOARD_SLOTS];
        for (&(slot, m), [under, energy]) in placed.iter().zip(&attached) {
            board[slot] = prizeline_core::SettledBoardSlot {
                root: Some((m.def, 0)),
                under_evolutions: under,
                attached_energy: energy,
                damage: m.damage,
                turn_entered: 1,
                ..prizeline_core::SettledBoardSlot::default()
            };
        }
        let snap = prizeline_core::SettledMainSnapshot {
            run_seed: 5,
            episode_id: 0,
            turn: 3,
            first_seat: P0,
            active_seat: P0,
            flags: [0; 2],
            bench_limit: [5; 2],
            ability_group_used: [0; 2],
            effects: &[],
            stadium: None,
            stadium_partner: None,
            second_attack_only: false,
            board_slots: &board,
            hand: [&hands[0], &hands[1]],
            discard: [&discards[0], &discards[1]],
            lost: [&[], &[]],
            deck: [&decks[0], &decks[1]],
            prizes: [&prizes[0], &prizes[1]],
        };
        let (st, _) = MatchState::from_settled_main_snapshot(&spec, &snap).expect("snapshot");
        st.verify_invariants().expect("snapshot invariants");
        (spec, st)
    }

    impl<'a> Game<'a> {
        fn at(spec: &'a MatchSpec, st: MatchState) -> Self {
            Self {
                spec,
                st,
                out: StepOutcome::Decision { chooser: P0 },
            }
        }

        fn offered(&self) -> Vec<CardDefId> {
            self.legal()
                .into_iter()
                .filter_map(|a| match a {
                    Action::ChooseCardDef { def_id } => Some(def_id),
                    _ => None,
                })
                .collect()
        }

        fn choose(&mut self, def_id: CardDefId) {
            self.act(Action::ChooseCardDef { def_id });
        }

        fn deck_len(&self, seat: Seat) -> u8 {
            self.st.player_view(self.spec, seat).own_deck_len
        }
    }

    #[test]
    fn pokegear_reveals_only_the_chosen_supporter_and_keeps_the_other_six_private() {
        let gear = printing_id("SVI", "186");
        let (boss, naveen, crispin) = (id("Boss's Orders"), id("Naveen"), id("Crispin"));
        let (passimian, fighting) = (id("Passimian"), id("Fighting Energy"));
        let mut p0 = side(vec![mon(passimian)], fighting);
        p0.hand = vec![gear];
        // Two Supporters inside the top 7; Crispin is 8th and must stay out of reach.
        p0.deck = vec![
            fighting, boss, fighting, naveen, passimian, fighting, fighting, crispin,
        ];
        let p1 = side(vec![mon(passimian)], fighting);
        let (spec, st) = position(&p0, &p1);

        for take in [true, false] {
            let mut g = Game::at(&spec, st.clone());
            let deck_before = g.deck_len(P0);
            g.act(Action::PlayTrainer { def_id: gear });
            assert!(g.at_prompt());
            assert_eq!(sorted(g.offered()), sorted(vec![boss, naveen]));
            assert!(g.can(Action::Done), "taking a Supporter is optional");
            // While the 7 are looked at, none is public.
            assert!(g.st.player_view(&spec, P1).opp_revealed_hand.is_empty());
            if take {
                g.choose(boss);
            } else {
                g.act(Action::Done);
            }
            assert!(g.main_turn(P0));
            assert_eq!(g.pile(discard_pile(P0)), vec![gear]);
            let p1_view = g.st.player_view(&spec, P1);
            if take {
                assert_eq!(g.hand(P0), vec![boss]);
                assert_eq!(
                    p1_view.opp_revealed_hand,
                    vec![boss],
                    "Supporter is revealed"
                );
                assert_eq!(g.deck_len(P0), deck_before - 1);
            } else {
                assert!(g.hand(P0).is_empty());
                assert!(p1_view.opp_revealed_hand.is_empty());
                assert_eq!(g.deck_len(P0), deck_before);
            }
            // The other six went back unrevealed: P1's view is invariant under any
            // permutation of P0's hidden cards.
            for perm_seed in 0..8 {
                let perm = g.st.clone_with_permuted_hidden(&spec, P1, perm_seed);
                assert_eq!(perm.player_view(&spec, P1), p1_view, "seed {perm_seed}");
            }
            assert!(p1_view.opp_deck_known_top.is_empty());
        }

        // An empty deck makes Pokégear unplayable.
        p0.deck.clear();
        p0.empty_deck = true;
        let (spec, st) = position(&p0, &p1);
        assert!(!Game::at(&spec, st).can(Action::PlayTrainer { def_id: gear }));
    }

    #[test]
    fn teal_dance_attaches_to_its_own_host_per_copy_and_myriad_leaf_shower_counts_both_actives() {
        let ogerpon = id("Teal Mask Ogerpon ex");
        let (bolt, grass, lightning, fighting) = (
            id("Raging Bolt ex"),
            id("Grass Energy"),
            id("Lightning Energy"),
            id("Fighting Energy"),
        );
        let mut p0 = side(
            vec![mon(ogerpon).with(&[grass, grass]), mon(ogerpon)],
            fighting,
        );
        p0.hand = vec![grass, grass];
        let p1 = side(vec![mon(bolt).with(&[lightning, fighting])], fighting);
        let (spec, st) = position(&p0, &p1);
        let mut g = Game::at(&spec, st);
        let (active, benched) = (A0, bench(P0, 0));

        g.act(Action::UseAbility { slot: benched });
        g.take_all();
        assert!(g.main_turn(P0));
        assert_eq!(
            g.energy(benched),
            vec![grass],
            "attached to the ability's own host"
        );
        assert_eq!(
            sorted(g.hand(P0)),
            sorted(vec![grass, fighting]),
            "drew one"
        );
        assert!(
            !g.can(Action::UseAbility { slot: benched }),
            "once per turn"
        );
        // The other copy keeps its own use, and Teal Dance is not the turn's attachment.
        assert!(g.can(Action::UseAbility { slot: active }));
        assert!(g.can(Action::AttachEnergy {
            def_id: grass,
            slot: active
        }));
        g.act(Action::UseAbility { slot: active });
        g.take_all();
        assert_eq!(g.energy(active), vec![grass, grass, grass]);
        assert_eq!(g.hand(P0), vec![fighting, fighting]);
        assert!(!g.can(Action::UseAbility { slot: active }));

        // 30 + 30 x (3 on own Active + 2 on the defender); the Benched copy's Energy
        // does not count, and the Dragon defender has no Weakness.
        g.act(Action::Attack { attack_idx: 0 });
        g.decline();
        assert!(g.main_turn(P1));
        assert_eq!(g.damage(A1), 180);

        // No Basic Grass Energy in hand: Teal Dance is not offered.
        let mut dry = side(vec![mon(ogerpon)], fighting);
        dry.hand = vec![fighting, lightning];
        let (spec, st) = position(&dry, &p1);
        assert!(!Game::at(&spec, st).can(Action::UseAbility { slot: A0 }));

        // Empty deck: the attach still happens, the draw finds nothing, play continues.
        let mut empty = side(vec![mon(ogerpon)], fighting);
        empty.hand = vec![grass];
        empty.empty_deck = true;
        let (spec, st) = position(&empty, &p1);
        let mut g = Game::at(&spec, st);
        g.act(Action::UseAbility { slot: A0 });
        g.take_all();
        assert!(g.main_turn(P0));
        assert_eq!(g.energy(A0), vec![grass]);
        assert!(g.hand(P0).is_empty());
    }

    #[test]
    fn hide_n_sneak_blocks_opposing_attack_effects_but_not_damage() {
        let (polt, shuppet, passimian) = (id("Poltchageist"), id("Shuppet"), id("Passimian"));
        let (fighting, psychic) = (id("Fighting Energy"), id("Psychic Energy"));
        // Furtive Drop's counter is an attack effect: blocked on Shuppet only.
        for (defender, expected) in [(shuppet, 0), (passimian, 10)] {
            let p0 = side(vec![mon(polt).with(&[fighting])], fighting);
            let p1 = side(vec![mon(defender)], fighting);
            let (spec, st) = position(&p0, &p1);
            let mut g = Game::at(&spec, st);
            g.act(Action::Attack { attack_idx: 0 });
            g.decline();
            assert!(g.main_turn(P1));
            assert_eq!(g.damage(A1), expected);
        }
        // Damage is not an effect: Hang Down still hits a Hide 'n' Sneak defender.
        let p0 = side(vec![mon(shuppet).with(&[psychic])], fighting);
        let p1 = side(vec![mon(polt)], fighting);
        let (spec, st) = position(&p0, &p1);
        let mut g = Game::at(&spec, st);
        g.act(Action::Attack { attack_idx: 0 });
        g.decline();
        assert!(g.main_turn(P1));
        assert_eq!(g.damage(A1), 10);
    }

    #[test]
    fn matcha_spin_needs_six_hide_n_sneak_in_discard_and_skips_shielded_targets() {
        let (polt, sinistcha, shuppet, banette) = (
            id("Poltchageist"),
            id("Sinistcha"),
            id("Shuppet"),
            id("Banette"),
        );
        let (passimian, koko, fighting) =
            (id("Passimian"), id("Tapu Koko ex"), id("Fighting Energy"));
        let six = vec![shuppet, shuppet, banette, polt, polt, sinistcha];
        for (discard, expected) in [(six[..5].to_vec(), 0), (six.clone(), 40)] {
            let mut p0 = side(vec![mon(sinistcha).on(polt).with(&[fighting])], fighting);
            // Non-Hide 'n' Sneak discards never count toward the six.
            p0.discard = [discard, vec![passimian, passimian]].concat();
            let p1 = side(
                vec![mon(passimian), mon(banette).on(shuppet), mon(koko)],
                fighting,
            );
            let (spec, st) = position(&p0, &p1);
            let mut g = Game::at(&spec, st);
            g.act(Action::Attack { attack_idx: 0 });
            g.decline();
            assert!(g.main_turn(P1));
            assert_eq!(g.damage(A1), expected, "Active");
            assert_eq!(g.damage(bench(P1, 1)), expected, "Benched");
            assert_eq!(
                g.damage(bench(P1, 0)),
                0,
                "Hide 'n' Sneak blocks the counters"
            );
        }
    }

    #[test]
    fn hide_n_sneak_blocks_opposing_ability_counters_but_not_boss_orders() {
        let (munkidori, shuppet, banette, passimian) = (
            id("Munkidori"),
            id("Shuppet"),
            id("Banette"),
            id("Passimian"),
        );
        let (darkness, fighting, boss) = (
            id("Darkness Energy"),
            id("Fighting Energy"),
            id("Boss's Orders"),
        );
        // Munkidori's ability moves 3 counters onto an opposing creature.
        for (target, shielded) in [(A1, true), (bench(P1, 0), false)] {
            let p0 = side(vec![mon(munkidori).with(&[darkness]).hurt(30)], fighting);
            let p1 = side(vec![mon(shuppet), mon(passimian)], fighting);
            let (spec, st) = position(&p0, &p1);
            let mut g = Game::at(&spec, st);
            g.act(Action::UseAbility { slot: A0 });
            g.act(Action::ChooseSlot { slot: A0 });
            g.act(Action::ChooseSlot { slot: target });
            g.act(Action::ChooseCount { count: 3 });
            assert!(g.main_turn(P0));
            assert_eq!(g.damage(A0), 0);
            assert_eq!(g.damage(target), if shielded { 0 } else { 30 });
        }
        // A Supporter is not a creature's attack or Ability: Boss's Orders still gusts.
        let mut p0 = side(vec![mon(passimian)], fighting);
        p0.hand = vec![boss];
        let p1 = side(vec![mon(passimian), mon(banette).on(shuppet)], fighting);
        let (spec, st) = position(&p0, &p1);
        let mut g = Game::at(&spec, st);
        g.act(Action::PlayTrainer { def_id: boss });
        assert!(g.can(Action::ChooseSlot { slot: bench(P1, 0) }));
        g.act(Action::ChooseSlot { slot: bench(P1, 0) });
        assert!(g.main_turn(P0));
        assert_eq!(g.slot(A1).unwrap().root_def, Some(banette));
        assert_eq!(g.slot(bench(P1, 0)).unwrap().root_def, Some(passimian));
    }

    #[test]
    fn banette_puppet_pull_does_80_then_optionally_searches_any_card() {
        let (banette, shuppet, bolt, boss) = (
            id("Banette"),
            id("Shuppet"),
            id("Raging Bolt ex"),
            id("Boss's Orders"),
        );
        let (psychic, fighting) = (id("Psychic Energy"), id("Fighting Energy"));
        let mut p0 = side(vec![mon(banette).on(shuppet).with(&[psychic])], fighting);
        p0.deck = vec![fighting, boss];
        let p1 = side(vec![mon(bolt)], fighting);
        let (spec, st) = position(&p0, &p1);
        for search in [true, false] {
            let mut g = Game::at(&spec, st.clone());
            let deck_before = g.deck_len(P0);
            g.act(Action::Attack { attack_idx: 0 });
            assert_eq!(
                g.legal(),
                vec![
                    Action::ChooseCount { count: 0 },
                    Action::ChooseCount { count: 1 }
                ]
            );
            g.act(Action::ChooseCount {
                count: u8::from(search),
            });
            if search {
                assert!(
                    !g.can(Action::Done),
                    "an unfiltered search must find a card"
                );
                assert_eq!(sorted(g.offered()), sorted(vec![fighting, boss]));
                g.choose(boss);
            }
            assert!(g.main_turn(P1));
            assert_eq!(g.damage(A1), 80);
            if search {
                assert_eq!(g.hand(P0), vec![boss]);
                assert_eq!(g.deck_len(P0), deck_before - 1);
            } else {
                assert!(g.hand(P0).is_empty());
                assert_eq!(g.deck_len(P0), deck_before);
            }
        }
    }

    #[test]
    fn naveen_optionally_discards_then_must_draw_up_to_five() {
        let naveen = id("Naveen");
        let (passimian, fighting, grass) =
            (id("Passimian"), id("Fighting Energy"), id("Grass Energy"));
        let p1 = side(vec![mon(passimian)], fighting);
        let play = |hand: Vec<CardDefId>, empty_deck: bool| {
            let mut p0 = side(vec![mon(passimian)], fighting);
            p0.hand = [vec![naveen], hand].concat();
            p0.empty_deck = empty_deck;
            position(&p0, &p1)
        };

        // Small hand, no discard: two kept, three drawn.
        let (spec, st) = play(vec![grass, grass], false);
        let mut g = Game::at(&spec, st);
        g.act(Action::PlayTrainer { def_id: naveen });
        assert!(g.can(Action::Done), "the discard is optional");
        g.act(Action::Done);
        assert!(g.main_turn(P0));
        assert_eq!(g.hand(P0).len(), 5);
        assert_eq!(
            g.pile(discard_pile(P0)),
            vec![naveen],
            "only Naveen is discarded"
        );

        // Discarding the whole hand first draws a fresh five.
        let (spec, st) = play(vec![grass, grass], false);
        let mut g = Game::at(&spec, st);
        g.act(Action::PlayTrainer { def_id: naveen });
        g.take_all();
        assert!(g.main_turn(P0));
        assert_eq!(g.hand(P0), vec![fighting; 5]);
        assert_eq!(
            sorted(g.pile(discard_pile(P0))),
            sorted(vec![naveen, grass, grass])
        );

        // Seven other cards: declining the optional discard still forces three single
        // discards (no `Done`), so the draw is never empty.
        let (spec, st) = play(vec![grass; 7], false);
        let mut g = Game::at(&spec, st);
        let deck_before = g.deck_len(P0);
        g.act(Action::PlayTrainer { def_id: naveen });
        g.act(Action::Done);
        for left in (5..=7).rev() {
            assert_eq!(g.hand(P0).len(), left);
            assert!(g.at_prompt() && !g.can(Action::Done), "forced at {left}");
            g.choose(grass);
        }
        assert!(g.main_turn(P0));
        assert_eq!(
            sorted(g.hand(P0)),
            sorted(vec![grass, grass, grass, grass, fighting])
        );
        assert_eq!(g.deck_len(P0), deck_before - 1);
        assert_eq!(
            sorted(g.pile(discard_pile(P0))),
            sorted(vec![naveen, grass, grass, grass])
        );

        // Empty deck: no card could be drawn, so Naveen cannot be played.
        let (spec, st) = play(vec![grass], true);
        assert!(!Game::at(&spec, st).can(Action::PlayTrainer { def_id: naveen }));
    }
}
