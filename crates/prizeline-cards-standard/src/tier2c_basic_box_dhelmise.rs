//! Tier 2C Standard shard: Basic Box (Ogerpon/Bolt/Future), Dhelmise/PBL, and techs.
//!
//! Every card here is authored independently from the public printed card data
//! cited in its `ruling_ref` and the official 2026-02 rulebook. A card is only
//! registered when every printed effect maps exactly onto an existing IR
//! primitive; cards that would need an approximation stay out of the shard.
//!
//! Left out of this shard pending missing IR primitives (owner-reported):
//! - Pokegear 3.0 (SVI/186): `TopDeckPick` has no public-reveal flag for the picked
//!   Supporter, so the opponent would lose information the printed card gives them.
//! - Poltchageist, Sinistcha, Shuppet, Banette (PBL/5, 6, 33, 34): their shared Ability
//!   prevents the effects of opposing attacks *and Abilities*; `PreventOppAttackEffects`
//!   covers attacks only. Sinistcha also needs counters on each opposing creature.
//! - Spiritomb (PBL/35): no primitive multiplies existing damage counters.
//! - Naveen (POR/79), Jirachi ex (30C/102): no draw-until-hand-size primitive; Jirachi ex
//!   also needs damage that ignores Weakness/Resistance on the Active.
//! - Teal Mask Ogerpon ex (TWM/25): ability frames carry no host attach target, so the
//!   Basic Grass Energy cannot be attached to the ability's own host.
//! - Wellspring Mask Ogerpon ex (TWM/64): no optional shuffle-3-attached-Energy cost and
//!   no Bench-only snipe target.
//! - Iron Leaves ex (TEF/25): no switch-host-into-Active, no repeated energy move onto host.
//! - Iron Crown ex (TEF/81): `DamageBoostForTrait` cannot exclude its own name, and there
//!   is no two-distinct-target damage that ignores Weakness/Resistance and effects.
//! - Glass Trumpet (SCR/135): attachment destinations do not enforce distinct hosts.
//! - Koraidon ex (ASC/121): `OppKoLastTurn` counts every opponent-turn Knock Out, not
//!   only Knock Outs by damage from an attack.

use crate::author::{CardDraft, attack, pick};
use crate::traits::TRAIT_ANCIENT;
use crate::{CardProvenance, CardVerificationStatus, PrintingAlias, StandardCardEntry};
use prizeline_core::bytecode::DamageScale;
use prizeline_core::{BoardFilter, CardFilter, Element, EnergyCost, PickDest, PickZone, RelSeat};
use prizeline_dsl::{
    BuildError, CardSupertype, CreatureStage, EffectCategory, ElementType, RulingRef,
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

/// Bound for "any amount" / "whole hand": exceeds every zone (`MAX_CARDS` is 120).
const ANY_AMOUNT: u8 = u8::MAX;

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
];

pub fn author_card(entry: &StandardCardEntry) -> Option<Result<CardDraft, BuildError>> {
    use Element::{Fighting, Lightning, Psychic};
    use RelSeat::Actor;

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
Pokémon: 12
4 Raging Bolt ex TEF 123
4 Passimian SSP 111
4 Tapu Koko ex JTG 51

Energy: 48
24 Lightning Energy MEE 12
24 Fighting Energy MEE 14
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
            for atk in def.attacks.iter().flatten() {
                let pid = atk.program.expect("every attack is program-backed");
                let program = &pool.programs[pid.0 as usize];
                verify_program(program).expect("attack program re-verifies");
                assert!(!render_program_text(program).trim().is_empty());
            }
            assert!(def.ability.is_none() && def.trigger.is_none(), "{name}");
            assert_eq!(def.passive, PassiveEffect::None, "{name}");
        }
    }

    type Golden = (
        (&'static str, &'static str),
        u16,
        Element,
        Option<Element>,
        u8,
        u8,
        bool,
        u32,
    );

    /// Printed-stat golden table: (printing, hp, element, weakness, retreat,
    /// prize_value, rule_box, trait_mask). No card here has a Resistance.
    #[test]
    fn creature_stats_match_printed_golden_table() {
        use Element::{Dragon, Fighting, Lightning, Psychic};
        let golden: &[Golden] = &[
            (("TEF", "123"), 240, Dragon, None, 3, 2, true, TRAIT_ANCIENT),
            (("SSP", "111"), 110, Fighting, Some(Psychic), 1, 1, false, 0),
            (("JTG", "51"), 200, Lightning, Some(Fighting), 0, 2, true, 0),
        ];
        assert_eq!(golden.len(), ENTRIES.len());
        let pool = pool();
        for &((set, number), hp, element, weak, retreat, prize, rule_box, traits) in golden {
            let def = &pool.card_defs[printing_id(set, number).0 as usize];
            let tag = format!("{set} {number}");
            assert_eq!(def.supertype, Supertype::Creature, "{tag}");
            assert_eq!(def.stage, Some(Stage::Basic), "{tag} stage");
            assert_eq!(def.evolves_from_species, None, "{tag} evolves_from");
            assert_eq!(def.hp, hp, "{tag} hp");
            assert_eq!(def.element, element, "{tag} element");
            assert_eq!(def.weakness, weak, "{tag} weakness");
            assert_eq!(def.resistance, None, "{tag} resistance");
            assert_eq!(def.retreat_cost, retreat, "{tag} retreat");
            assert_eq!(def.prize_value, prize, "{tag} prize");
            assert_eq!(def.has_rule_box, rule_box, "{tag} rule box");
            assert_eq!(def.trait_mask, traits, "{tag} traits");
            assert_eq!(def.trait_mask & (TRAIT_TERA | TRAIT_FUTURE), 0, "{tag}");
            assert!(!def.is_tera && !def.is_ace_spec, "{tag} flags");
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
            SHARD_DECKLIST.replace("24 Lightning", "23 Lightning") + "1 Raging Bolt ex PRE 166\n";
        assert!(parse_and_validate_standard_deck(&five).is_err());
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
        let mut board = [prizeline_core::SettledBoardSlot::default(); prizeline_core::MAX_BOARD_SLOTS];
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
            board_slots: &board,
            hand: [&[], &[]],
            discard: [&[], &[]],
            lost: [&[], &[]],
            deck: [&deck0, &deck1],
            prizes: [&prizes, &prizes],
        };
        let (mut st, _) = prizeline_core::MatchState::from_settled_main_snapshot(&empty_spec, &snap).unwrap();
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
}
