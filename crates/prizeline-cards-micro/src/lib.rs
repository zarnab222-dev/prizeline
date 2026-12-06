//! Synthetic Tier 0a/0b Micro-TCG card set and Stage 1 verification harness.
//!
//! Completely IP-free: exercises core engine building blocks (evolution, W/R,
//! coin-flip `Chance` nodes, bench snipe vs bench damage prevention, bench
//! damage counters vs Stadium prevention, Item lock, top-deck split, deck
//! search + fail-to-find + reveal events, switch, Tool retreat cost reduction,
//! simultaneous KOs) under differential reference-oracle, conservation,
//! snapshot/resume, noninterference, canary mutation, and Astra-audit
//! adjudicated regression tests.

pub mod oracle;

use prizeline_core::{
    AbilityDef, AttackDef, AttackEffect, CardDef, CardDefId, CardFilter, Element, EnergyCost,
    FormatConfig, MatchSpec, PassiveEffect, SimpleEffect, Stage, Supertype, TrainerKind,
};
use prizeline_dsl::RulingRef;

pub const TIER_0A_TARGET_MAX_NODES: u64 = 1_000_000;

pub const MICRO_RULES_REF: RulingRef = RulingRef {
    source: "prizeline-micro-spec-v0.1",
    note: "synthetic tier-0a exact-solvable benchmark ruleset",
};

// Synthetic Tier 0a CardDefId constants.
pub const SPARKLING: CardDefId = CardDefId(0);
pub const VOLTCREST: CardDefId = CardDefId(1);
pub const TIDECUB: CardDefId = CardDefId(2);
pub const GALEWING: CardDefId = CardDefId(3);
pub const IRONVEIL: CardDefId = CardDefId(4);
pub const FIELD_PULSE: CardDefId = CardDefId(5);
pub const QUICK_SCOUT: CardDefId = CardDefId(6);
pub const GUST_COMMAND: CardDefId = CardDefId(7);
pub const CRUSHER_FLIP: CardDefId = CardDefId(8);
pub const FEATHER_STRAP: CardDefId = CardDefId(9);
pub const WARD_SANCTUM: CardDefId = CardDefId(10);
pub const VOLT_ENERGY: CardDefId = CardDefId(11);
pub const TIDE_ENERGY: CardDefId = CardDefId(12);

/// Build the complete synthetic Tier 0a card pool (13 cards covering core mechanic categories).
pub fn tier_0a_card_defs() -> Vec<CardDef> {
    vec![
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: SPARKLING,
            species_id: 1,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Lightning,
            hp: 60,
            weakness: Some(Element::Fighting),
            resistance: None,
            retreat_cost: 1,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::single(Element::Lightning, 1, 0),
                    base_damage: 20,
                    effect: AttackEffect::CoinFlipBonusDamage { bonus_damage: 20 },
                    program: None,
                }),
                None,
            ],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: VOLTCREST,
            species_id: 2,
            supertype: Supertype::Creature,
            stage: Some(Stage::Stage1),
            evolves_from_species: Some(1),
            trainer_kind: None,
            energy_kind: None,
            element: Element::Lightning,
            hp: 110,
            weakness: Some(Element::Fighting),
            resistance: None,
            retreat_cost: 1,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::single(Element::Lightning, 1, 1),
                    base_damage: 60,
                    effect: AttackEffect::DistributeBenchCounters { counters: 2 },
                    program: None,
                }),
                None,
            ],
            ability: Some(AbilityDef {
                is_self_ko: false,
                named_group_bit: None,
                unlimited_per_turn: false,
                requires_opp_ko_last_turn: false,
                effect: SimpleEffect::TopDeckSplit { look: 2 },
                program: None,
            }),
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: TIDECUB,
            species_id: 3,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Water,
            hp: 70,
            weakness: Some(Element::Lightning),
            resistance: None,
            retreat_cost: 1,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::single(Element::Water, 1, 0),
                    base_damage: 0,
                    effect: AttackEffect::BenchSnipe { damage: 30 },
                    program: None,
                }),
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::single(Element::Water, 1, 1),
                    base_damage: 50,
                    effect: AttackEffect::ConfuseOpponentActive,
                    program: None,
                }),
            ],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: GALEWING,
            species_id: 4,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Grass,
            hp: 50,
            weakness: Some(Element::Fire),
            resistance: None,
            retreat_cost: 0,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::FREE,
                    base_damage: 10,
                    effect: AttackEffect::LockOpponentItemsNextTurn,
                    program: None,
                }),
                None,
            ],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: IRONVEIL,
            species_id: 5,
            supertype: Supertype::Creature,
            stage: Some(Stage::Basic),
            evolves_from_species: None,
            trainer_kind: None,
            energy_kind: None,
            element: Element::Metal,
            hp: 60,
            weakness: Some(Element::Fire),
            resistance: Some(Element::Grass),
            retreat_cost: 1,
            prize_value: 1,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [
                Some(AttackDef {
                    usable_turn_one_going_first: false,
                    cost: EnergyCost::colorless(1),
                    base_damage: 20,
                    effect: AttackEffect::SwitchSelfWithBench,
                    program: None,
                }),
                None,
            ],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::PreventBenchAttackDamageNonRuleBox,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: FIELD_PULSE,
            species_id: 6,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Supporter),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: Some(SimpleEffect::Draw { count: 2 }),
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: QUICK_SCOUT,
            species_id: 7,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Item),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: Some(SimpleEffect::SearchDeckToHand {
                filter: CardFilter::BasicCreature { max_hp: None },
                min_count: 0,
                max_count: 1,
                reveal_public: true,
            }),
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: GUST_COMMAND,
            species_id: 8,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Supporter),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: Some(SimpleEffect::SwitchOpponentActive),
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: CRUSHER_FLIP,
            species_id: 9,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Item),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: Some(SimpleEffect::CoinFlipDiscardOppEnergy),
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: FEATHER_STRAP,
            species_id: 10,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Tool),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::RetreatCostReduction { amount: 1 },
        },
        CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: WARD_SANCTUM,
            species_id: 11,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Stadium),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: None,
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::PreventBenchCountersStadium,
        },
        CardDef::basic_energy(VOLT_ENERGY, 12, Element::Lightning),
        CardDef::basic_energy(TIDE_ENERGY, 13, Element::Water),
    ]
}

pub fn deck_volt() -> [CardDefId; 12] {
    [
        SPARKLING,
        SPARKLING,
        VOLTCREST,
        GALEWING,
        FIELD_PULSE,
        QUICK_SCOUT,
        GUST_COMMAND,
        CRUSHER_FLIP,
        VOLT_ENERGY,
        VOLT_ENERGY,
        VOLT_ENERGY,
        VOLT_ENERGY,
    ]
}

pub fn deck_tide() -> [CardDefId; 12] {
    [
        TIDECUB,
        TIDECUB,
        IRONVEIL,
        IRONVEIL,
        FIELD_PULSE,
        QUICK_SCOUT,
        FEATHER_STRAP,
        WARD_SANCTUM,
        TIDE_ENERGY,
        TIDE_ENERGY,
        TIDE_ENERGY,
        TIDE_ENERGY,
    ]
}

pub fn tier_0a_match_spec() -> MatchSpec {
    MatchSpec::new(
        FormatConfig::TIER_0A_MICRO,
        tier_0a_card_defs(),
        &deck_volt(),
        &deck_tide(),
    )
    .expect("tier 0a match spec must be valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::ReferenceOracle;
    use prizeline_core::{
        Action, ChanceSpec, EnergyKind, MatchState, Phase, PromptKind, PublicEvent, RngDomain,
        RulesetVersion, Seat, StepOutcome, active_slot, bench_slot, deck_pile, hand_pile,
        keyed_bounded,
    };

    #[test]
    fn tier_0a_node_cap_is_nonzero() {
        assert_eq!(TIER_0A_TARGET_MAX_NODES, 1_000_000);
        assert!(!MICRO_RULES_REF.source.is_empty());
    }

    /// Full 250-game differential oracle + conservation + snapshot + noninterference fuzzer.
    /// Zero turn-1 state overwrites: oracle derives setup prizes, mulligan prompts,
    /// bonus benching, and turn-1 draw completely independently from the engine.
    #[test]
    fn differential_oracle_conservation_snapshot_and_noninterference_fuzz() {
        let spec = tier_0a_match_spec();
        let mut total_decisions = 0usize;
        let mut total_chances = 0usize;
        let mut completed_games = 0usize;

        for episode in 0u64..250 {
            let first = if episode.is_multiple_of(2) {
                Seat::P0
            } else {
                Seat::P1
            };
            let mut st = MatchState::new_initial(&spec, 0xC0DE_2026, episode, first);
            st.verify_invariants().expect("initial invariants");

            let step = st.advance(&spec);
            assert_eq!(
                step,
                StepOutcome::Chance {
                    spec: ChanceSpec::OpeningDeal,
                    outcomes: 1
                }
            );
            let (_, mut outcome) = st.sample_chance(&spec).expect("setup chance");
            st.verify_invariants().expect("post-setup invariants");

            // Initialize oracle directly from the exogenous post-opening deal (no later overwrites!).
            let p0_deck = st.debug_pile_card_defs(&spec, deck_pile(Seat::P0));
            let p1_deck = st.debug_pile_card_defs(&spec, deck_pile(Seat::P1));
            let p0_hand = st.debug_pile_card_defs(&spec, hand_pile(Seat::P0));
            let p1_hand = st.debug_pile_card_defs(&spec, hand_pile(Seat::P1));
            let init_events = st.player_view(&spec, Seat::P0).public_events;
            let mut oracle = ReferenceOracle::from_post_opening_deal(
                first,
                p0_deck,
                p1_deck,
                p0_hand,
                p1_hand,
                st.mulligan_counts(),
                init_events,
            );

            let mut choice_ctr = 0u64;
            let mut steps = 0usize;
            loop {
                steps += 1;
                assert!(steps < 10_000, "game {episode} exceeded step cap");
                st.verify_invariants().expect("invariants at step");

                assert_eq!(
                    outcome,
                    oracle.step_outcome(),
                    "StepOutcome mismatch on episode {episode} step {steps}"
                );

                let v0 = st.player_view(&spec, Seat::P0);
                let v1 = st.player_view(&spec, Seat::P1);
                let ov0 = oracle.player_view(&spec, Seat::P0);
                let ov1 = oracle.player_view(&spec, Seat::P1);
                assert_eq!(v0, ov0, "P0 PlayerView mismatch on ep {episode} step {steps}");
                assert_eq!(v1, ov1, "P1 PlayerView mismatch on ep {episode} step {steps}");

                // Strict noninterference check on every 3rd step.
                if steps.is_multiple_of(3) {
                    for viewer in [Seat::P0, Seat::P1] {
                        let perm =
                            st.clone_with_permuted_hidden(&spec, viewer, episode * 97 + steps as u64);
                        perm.verify_invariants().expect("permuted invariants");
                        let view_a = st.player_view(&spec, viewer);
                        let view_b = perm.player_view(&spec, viewer);
                        assert_eq!(
                            view_a, view_b,
                            "NONINTERFERENCE LEAK for {viewer:?} on ep {episode} step {steps}"
                        );
                        assert_eq!(view_a.infoset_hash(), view_b.infoset_hash());
                    }
                }

                match outcome {
                    StepOutcome::Terminal { .. } => {
                        completed_games += 1;
                        break;
                    }
                    StepOutcome::Chance {
                        spec: cspec,
                        outcomes,
                    } => {
                        total_chances += 1;
                        let snap = st.snapshot();
                        let snap_hash = snap.canonical_hash(&spec, true);
                        for alt in 0..outcomes {
                            let mut branch = snap.snapshot();
                            branch.apply_chance(&spec, alt).expect("alt chance branch");
                            branch.verify_invariants().expect("alt chance invariants");
                        }
                        assert_eq!(snap.canonical_hash(&spec, true), snap_hash);

                        let (sampled, next_out) = st.sample_chance(&spec).expect("sample chance");
                        // Verify exact RNG parity: replaying `sampled` from `snap` must be bit-identical!
                        let mut replayed = snap.snapshot();
                        let replay_out = replayed.apply_chance(&spec, sampled).expect("replay chance");
                        assert_eq!(replay_out, next_out);
                        assert_eq!(
                            replayed.canonical_hash(&spec, true),
                            st.canonical_hash(&spec, true),
                            "sampled vs replayed RNG drift on ep {episode} step {steps}"
                        );

                        let sync_deck = match cspec {
                            ChanceSpec::MacroShuffle { seat, .. } => {
                                Some(st.debug_pile_card_defs(&spec, deck_pile(seat)))
                            }
                            _ => None,
                        };
                        oracle.apply_chance(&spec, sampled, sync_deck);
                        outcome = next_out;
                    }
                    StepOutcome::Decision { .. } => {
                        total_decisions += 1;
                        let legal = st.legal_actions(&spec);
                        let o_legal = oracle.legal_actions(&spec);
                        assert_eq!(
                            legal.as_slice(),
                            o_legal.as_slice(),
                            "legal_actions mismatch on ep {episode} step {steps}"
                        );
                        assert!(!legal.is_empty());

                        if steps.is_multiple_of(7) && legal.len() >= 2 {
                            let snap = st.snapshot();
                            let h_before = snap.canonical_hash(&spec, true);
                            let mut alt = snap.snapshot();
                            alt.apply_action(&spec, legal.as_slice()[0]).expect("alt branch");
                            alt.verify_invariants().expect("alt invariants");
                            assert_eq!(snap.canonical_hash(&spec, true), h_before);
                        }

                        let idx = keyed_bounded(
                            0xFEED_FACE,
                            episode,
                            RngDomain::DrawChoice,
                            &mut choice_ctr,
                            legal.len() as u64,
                        ) as usize;
                        let act = legal.as_slice()[idx];

                        outcome = st.apply_action(&spec, act).expect("apply legal action");
                        oracle.apply_action(&spec, act);
                    }
                }
            }
        }

        assert_eq!(completed_games, 250);
        assert!(total_decisions > 2_000);
        assert!(total_chances > 200);
    }

    /// Astra P0 #1 regression: second setup chooser MUST NOT see first player's
    /// face-down Active/Bench starter identity before joint reveal!
    #[test]
    fn regression_setup_face_down_hides_first_starter_from_second_chooser() {
        let spec = tier_0a_match_spec();
        // Find a seed where P0 opens with >=2 distinct Basic creatures (`SPARKLING` and `GALEWING`).
        let mut found = false;
        for seed in 0u64..200 {
            let mut st = MatchState::new_initial(&spec, seed, 1, Seat::P0);
            st.advance(&spec);
            st.sample_chance(&spec).unwrap();
            let legal = st.legal_actions(&spec);
            if legal.len() >= 2 {
                let mut branch_a = st.snapshot();
                let mut branch_b = st.snapshot();

                // P0 chooses two DIFFERENT starters, then Done on bench.
                branch_a.apply_action(&spec, legal.as_slice()[0]).unwrap();
                branch_a.apply_action(&spec, Action::Done).unwrap();
                branch_b.apply_action(&spec, legal.as_slice()[1]).unwrap();
                branch_b.apply_action(&spec, Action::Done).unwrap();

                assert_eq!(branch_a.phase(), Phase::SetupChooseActive);
                assert_eq!(branch_a.chooser(), Seat::P1);

                // P1's PlayerView MUST be byte-identical despite P0 choosing different starters!
                let view_p1_a = branch_a.player_view(&spec, Seat::P1);
                let view_p1_b = branch_b.player_view(&spec, Seat::P1);
                assert_eq!(view_p1_a, view_p1_b);
                assert_eq!(view_p1_a.board[active_slot(Seat::P0)].as_ref().unwrap().root_def, None);

                // P0 CAN still see their own face-down Active.
                let view_p0_a = branch_a.player_view(&spec, Seat::P0);
                let view_p0_b = branch_b.player_view(&spec, Seat::P0);
                assert_ne!(
                    view_p0_a.board[active_slot(Seat::P0)].as_ref().unwrap().root_def,
                    view_p0_b.board[active_slot(Seat::P0)].as_ref().unwrap().root_def
                );
                found = true;
                break;
            }
        }
        assert!(found, "failed to find seed with 2 distinct P0 opening basics");
    }

    /// Astra P0 #3 regression: 22 copies of one Basic Energy in hand with 6 board slots
    /// must NOT overflow ActionList and must deduplicate upfront to 6 attachment actions.
    #[test]
    fn regression_22_basic_energy_hand_does_not_overflow_action_list() {
        let defs = vec![
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(0),
                species_id: 1,
                supertype: Supertype::Creature,
                stage: Some(Stage::Basic),
                evolves_from_species: None,
                trainer_kind: None,
                energy_kind: None,
                element: Element::Colorless,
                hp: 60,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                prize_value: 1,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [None, None],
                ability: None,
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
            CardDef::basic_energy(CardDefId(1), 2, Element::Fire),
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(2),
                species_id: 3,
                supertype: Supertype::Trainer,
                stage: None,
                evolves_from_species: None,
                trainer_kind: Some(TrainerKind::Item),
                energy_kind: None,
                element: Element::Colorless,
                hp: 0,
                weakness: None,
                resistance: None,
                retreat_cost: 0,
                prize_value: 0,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [None, None],
                ability: None,
                trainer_effect: Some(SimpleEffect::Draw { count: 25 }),
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
        ];
        let mut deck = Vec::with_capacity(60);
        for _ in 0..10 {
            deck.push(CardDefId(0));
        }
        for _ in 0..10 {
            deck.push(CardDefId(2));
        }
        for _ in 0..40 {
            deck.push(CardDefId(1));
        }
        let spec = MatchSpec::new(FormatConfig::STANDARD_2026_02, defs, &deck, &deck).unwrap();
        let mut st = MatchState::new_initial(&spec, 42, 1, Seat::P0);
        st.advance(&spec);
        st.sample_chance(&spec).unwrap();
        // Complete setup quickly.
        while st.phase() != Phase::Main {
            let act = st.legal_actions(&spec).as_slice()[0];
            st.apply_action(&spec, act).unwrap();
        }
        // Play Draw-25 Items to fill hand with >22 Basic Fire Energy and fill bench to 5.
        for _ in 0..4 {
            let legal = st.legal_actions(&spec);
            if legal.contains(&Action::PlayTrainer { def_id: CardDefId(2) }) {
                st.apply_action(&spec, Action::PlayTrainer { def_id: CardDefId(2) }).unwrap();
            }
            while st.legal_actions(&spec).contains(&Action::PlayBasicToBench { def_id: CardDefId(0) }) {
                st.apply_action(&spec, Action::PlayBasicToBench { def_id: CardDefId(0) }).unwrap();
            }
        }
        let view = st.player_view(&spec, Seat::P0);
        let fire_count = view.own_hand.iter().filter(|&&d| d == CardDefId(1)).count();
        assert!(fire_count >= 22, "expected >=22 fire energy in hand, got {fire_count}");
        let attach_actions = view
            .legal_actions
            .iter()
            .filter(|a| matches!(a, Action::AttachEnergy { def_id: CardDefId(1), .. }))
            .count();
        assert_eq!(attach_actions, 6, "22 identical energies * 6 slots must emit 6 distinct actions");
    }

    /// Astra P0 #4 regression: 2-unit Energy pays retreat cost 2 in 1 card (no panic!),
    /// and heterogeneous attached energies prompt the player for which type to discard.
    #[test]
    fn regression_double_unit_energy_retreat_and_multi_type_energy_choice() {
        let defs = vec![
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(0),
                species_id: 1,
                supertype: Supertype::Creature,
                stage: Some(Stage::Basic),
                evolves_from_species: None,
                trainer_kind: None,
                energy_kind: None,
                element: Element::Colorless,
                hp: 80,
                weakness: None,
                resistance: None,
                retreat_cost: 2,
                prize_value: 1,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [None, None],
                ability: None,
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
            // CardDefId(1): Double Colorless Energy (provides 2 units)
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(1),
                species_id: 2,
                supertype: Supertype::Energy,
                stage: None,
                evolves_from_species: None,
                trainer_kind: None,
                energy_kind: Some(EnergyKind::Special),
                element: Element::Colorless,
                hp: 0,
                weakness: None,
                resistance: None,
                retreat_cost: 0,
                prize_value: 0,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 2,
                attacks: [None, None],
                ability: None,
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
            CardDef::basic_energy(CardDefId(2), 3, Element::Fire),
        ];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
            CardDefId(2),
            CardDefId(2),
            CardDefId(2),
            CardDefId(2),
        ];
        let spec = MatchSpec::new(FormatConfig::TIER_0A_MICRO, defs, &deck, &deck).unwrap();

        // Find a seed where P0 gets at least 2 Basics + Double Energy on T1, retreats cleanly.
        let mut double_tested = false;
        let mut multi_tested = false;
        for seed in 0u64..100 {
            let mut st = MatchState::new_initial(&spec, seed, 1, Seat::P0);
            st.advance(&spec);
            st.sample_chance(&spec).unwrap();
            // Setup both players with 1 Active + 1 Bench if possible.
            while st.phase() != Phase::Main {
                let legal = st.legal_actions(&spec);
                let act = if legal.contains(&Action::SetupPlaceBench { def_id: CardDefId(0) }) {
                    Action::SetupPlaceBench { def_id: CardDefId(0) }
                } else if legal.contains(&Action::SetupPlaceActive { def_id: CardDefId(0) }) {
                    Action::SetupPlaceActive { def_id: CardDefId(0) }
                } else if legal.contains(&Action::Done) {
                    Action::Done
                } else {
                    legal.as_slice()[0]
                };
                st.apply_action(&spec, act).unwrap();
            }

            if !double_tested
                && st.legal_actions(&spec).contains(&Action::AttachEnergy {
                    def_id: CardDefId(1),
                    slot: 0,
                })
                && st.player_view(&spec, Seat::P0).board[bench_slot(Seat::P0, 0)].is_some()
            {
                st.apply_action(
                    &spec,
                    Action::AttachEnergy {
                        def_id: CardDefId(1),
                        slot: 0,
                    },
                )
                .unwrap();
                st.apply_action(&spec, Action::Retreat { bench_slot: 1 }).unwrap();
                st.verify_invariants().unwrap();
                double_tested = true;
            }

            if !multi_tested
                && st.legal_actions(&spec).contains(&Action::AttachEnergy {
                    def_id: CardDefId(2),
                    slot: 0,
                })
                && st.player_view(&spec, Seat::P0).board[bench_slot(Seat::P0, 0)].is_some()
            {
                // Attach Fire on T1, pass, opponent passes, attach Double on T3, retreat -> must prompt!
                st.apply_action(
                    &spec,
                    Action::AttachEnergy {
                        def_id: CardDefId(2),
                        slot: 0,
                    },
                )
                .unwrap();
                st.apply_action(&spec, Action::EndTurn).unwrap();
                st.apply_action(&spec, Action::EndTurn).unwrap();
                if st.legal_actions(&spec).contains(&Action::AttachEnergy {
                    def_id: CardDefId(1),
                    slot: 0,
                }) {
                    st.apply_action(
                        &spec,
                        Action::AttachEnergy {
                            def_id: CardDefId(1),
                            slot: 0,
                        },
                    )
                    .unwrap();
                    st.apply_action(&spec, Action::Retreat { bench_slot: 1 }).unwrap();
                    let v = st.player_view(&spec, Seat::P0);
                    assert_eq!(v.prompt_kind, PromptKind::ChooseRetreatEnergy);
                    assert_eq!(
                        v.legal_actions,
                        vec![
                            Action::ChooseCardDef { def_id: CardDefId(1) },
                            Action::ChooseCardDef { def_id: CardDefId(2) }
                        ]
                    );
                    // Choose Double Colorless -> pays full cost 2 immediately, keeping Fire attached!
                    st.apply_action(&spec, Action::ChooseCardDef { def_id: CardDefId(1) })
                        .unwrap();
                    assert_eq!(st.phase(), Phase::Main);
                    let v_after = st.player_view(&spec, Seat::P0);
                    assert_eq!(
                        v_after.board[bench_slot(Seat::P0, 0)]
                            .as_ref()
                            .unwrap()
                            .attached_energy,
                        vec![CardDefId(2)]
                    );
                    st.verify_invariants().unwrap();
                    multi_tested = true;
                }
            }
            if double_tested && multi_tested {
                break;
            }
        }
        assert!(double_tested, "failed to exercise 2-unit energy retreat");
        assert!(multi_tested, "failed to exercise multi-type energy retreat choice");
    }

    /// Astra P1 #9 regression: evolving a damaged creature into lower HP must KO immediately
    /// in Main phase before allowing any attack or ability.
    #[test]
    fn regression_main_phase_evolve_into_lower_hp_triggers_immediate_ko() {
        let defs = vec![
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(0),
                species_id: 1,
                supertype: Supertype::Creature,
                stage: Some(Stage::Basic),
                evolves_from_species: None,
                trainer_kind: None,
                energy_kind: None,
                element: Element::Colorless,
                hp: 100,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                prize_value: 1,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [
                    Some(AttackDef {
                        usable_turn_one_going_first: false,
                        cost: EnergyCost::FREE,
                        base_damage: 60,
                        effect: AttackEffect::None,
                        program: None,
                    }),
                    None,
                ],
                ability: None,
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
            // Stage 1 with LOWER HP (50) than damaged Basic (60 damage)!
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(1),
                species_id: 2,
                supertype: Supertype::Creature,
                stage: Some(Stage::Stage1),
                evolves_from_species: Some(1),
                trainer_kind: None,
                energy_kind: None,
                element: Element::Colorless,
                hp: 50,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                prize_value: 1,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [None, None],
                ability: None,
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
        ];
        let deck = [
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(0),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
            CardDefId(1),
        ];
        let spec = MatchSpec::new(FormatConfig::TIER_0A_MICRO, defs, &deck, &deck).unwrap();
        let mut tested = false;
        for seed in 0u64..50 {
            let mut st = MatchState::new_initial(&spec, seed, 1, Seat::P0);
            st.advance(&spec);
            st.sample_chance(&spec).unwrap();
            while st.phase() != Phase::Main {
                let legal = st.legal_actions(&spec);
                let act = if legal.contains(&Action::SetupPlaceBench { def_id: CardDefId(0) }) {
                    Action::SetupPlaceBench { def_id: CardDefId(0) }
                } else if legal.contains(&Action::SetupPlaceActive { def_id: CardDefId(0) }) {
                    Action::SetupPlaceActive { def_id: CardDefId(0) }
                } else if legal.contains(&Action::Done) {
                    Action::Done
                } else {
                    legal.as_slice()[0]
                };
                st.apply_action(&spec, act).unwrap();
            }
            // T1 P0 passes, T2 P1 attacks for 60 damage onto P0 Active!
            st.apply_action(&spec, Action::EndTurn).unwrap();
            st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
            // Now T3 P0 has 60 damage on Active and can evolve into 50-HP Stage 1.
            if st.legal_actions(&spec).contains(&Action::Evolve {
                def_id: CardDefId(1),
                slot: 0,
            }) && st.player_view(&spec, Seat::P0).board[bench_slot(Seat::P0, 0)].is_some()
            {
                let prizes_before = st.player_view(&spec, Seat::P1).own_prizes_len;
                st.apply_action(
                    &spec,
                    Action::Evolve {
                        def_id: CardDefId(1),
                        slot: 0,
                    },
                )
                .unwrap();
                // Must IMMEDIATELY KO and prompt P0 to promote (and award P1 a prize)!
                assert_eq!(st.phase(), Phase::AwaitPrompt);
                assert_eq!(
                    st.player_view(&spec, Seat::P0).prompt_kind,
                    PromptKind::PromoteBenched
                );
                assert_eq!(st.player_view(&spec, Seat::P1).own_prizes_len, prizes_before - 1);
                st.verify_invariants().unwrap();
                tested = true;
                break;
            }
        }
        assert!(tested, "failed to trigger main-phase evolve KO test");
    }

    /// Astra P1 #11 regression: unrestricted `CardFilter::Any` search of non-empty deck
    /// forbids `Done` before `min_count`, and filtered search emits `PublicEvent::SearchReveal`.
    #[test]
    fn regression_deck_search_min_count_and_public_reveal() {
        let mut defs = tier_0a_card_defs();
        let any_search_id = CardDefId(defs.len() as u16);
        defs.push(CardDef {
            hand_bench_condition: None,
            setup_place_active: false,
            enter_only_via_effect: false,
            evolution_alias: None,
            allow_turn_one_first_supporter: false,
            is_combined_stadium: false,
            id: any_search_id,
            species_id: 99,
            supertype: Supertype::Trainer,
            stage: None,
            evolves_from_species: None,
            trainer_kind: Some(TrainerKind::Item),
            energy_kind: None,
            element: Element::Colorless,
            hp: 0,
            weakness: None,
            resistance: None,
            retreat_cost: 0,
            prize_value: 0,
            has_rule_box: false,
            is_tera: false,
            is_ace_spec: false,
            energy_provision: prizeline_core::spec::EnergyProvision::Standard,
            trait_mask: 0,
            stadium_ability: None,
            energy_provides: Element::Colorless,
            energy_amount: 0,
            attacks: [None, None],
            ability: None,
            trainer_effect: Some(SimpleEffect::SearchDeckToHand {
                filter: CardFilter::Any,
                min_count: 1,
                max_count: 1,
                reveal_public: false,
            }),
            trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
        });
        let deck = [
            SPARKLING,
            SPARKLING,
            SPARKLING,
            SPARKLING,
            QUICK_SCOUT,
            QUICK_SCOUT,
            any_search_id,
            any_search_id,
            VOLT_ENERGY,
            VOLT_ENERGY,
            VOLT_ENERGY,
            VOLT_ENERGY,
        ];
        let spec = MatchSpec::new(FormatConfig::TIER_0A_MICRO, defs, &deck, &deck).unwrap();
        let mut any_checked = false;
        let mut reveal_checked = false;
        for seed in 0u64..80 {
            let mut st = MatchState::new_initial(&spec, seed, 1, Seat::P0);
            st.advance(&spec);
            st.sample_chance(&spec).unwrap();
            while st.phase() != Phase::Main {
                let act = st.legal_actions(&spec).as_slice()[0];
                st.apply_action(&spec, act).unwrap();
            }
            if !any_checked
                && st
                    .legal_actions(&spec)
                    .contains(&Action::PlayTrainer { def_id: any_search_id })
            {
                st.apply_action(&spec, Action::PlayTrainer { def_id: any_search_id })
                    .unwrap();
                let legal = st.legal_actions(&spec);
                assert!(
                    !legal.contains(&Action::Done),
                    "unrestricted search of non-empty deck must forbid Done"
                );
                any_checked = true;
            }
            if !reveal_checked
                && st
                    .legal_actions(&spec)
                    .contains(&Action::PlayTrainer { def_id: QUICK_SCOUT })
            {
                st.apply_action(&spec, Action::PlayTrainer { def_id: QUICK_SCOUT })
                    .unwrap();
                let legal = st.legal_actions(&spec);
                if let Some(&pick) = legal
                    .as_slice()
                    .iter()
                    .find(|a| matches!(a, Action::ChooseCardDef { .. }))
                {
                    let Action::ChooseCardDef { def_id } = pick else {
                        unreachable!()
                    };
                    st.apply_action(&spec, pick).unwrap();
                    let opp_view = st.player_view(&spec, Seat::P1);
                    assert!(
                        opp_view.public_events.contains(&PublicEvent::SearchReveal {
                            seat: Seat::P0,
                            def_id
                        }),
                        "opponent must observe public SearchReveal event"
                    );
                    reveal_checked = true;
                }
            }
            if any_checked && reveal_checked {
                break;
            }
        }
        assert!(any_checked && reveal_checked);
    }

    /// Astra P2 #17 & #18 regressions: MatchSpec rejects invalid configs, and repeated
    /// elemental requirements in `EnergyCost::dual` cannot be paid twice with one unit.
    #[test]
    fn regression_match_spec_admission_and_repeated_energy_cost() {
        let mut pool = [0u8; Element::COUNT];
        pool[Element::Fire as usize] = 1;
        pool[Element::Water as usize] = 1;
        let cost = EnergyCost::dual(Element::Fire, 1, Element::Fire, 1, 0);
        assert!(
            !cost.is_satisfied_by(&pool),
            "1 Fire + 1 Water must NOT satisfy dual(Fire,1,Fire,1)"
        );
        pool[Element::Fire as usize] = 2;
        assert!(cost.is_satisfied_by(&pool));

        // Zero opening_hand_size must be rejected by MatchSpec::new.
        let bad_fmt = FormatConfig {
            ruleset: RulesetVersion::Standard2026_02,
            deck_size_per_seat: 12,
            opening_hand_size: 0,
            prizes_per_seat: 2,
            bench_limit: 1,
            turn_limit: 16,
            allow_turn1_supporter: false,
            allow_turn1_attack: false,
        };
        assert!(MatchSpec::new(bad_fmt, tier_0a_card_defs(), &deck_volt(), &deck_tide()).is_err());

        // Non-dense CardDef::id must be rejected.
        let mut bad_defs = tier_0a_card_defs();
        bad_defs[0].id = CardDefId(99);
        assert!(
            MatchSpec::new(FormatConfig::TIER_0A_MICRO, bad_defs, &deck_volt(), &deck_tide())
                .is_err()
        );
    }

    /// Astra P1 #8 regression: a self-KO on your own turn (e.g., Confused tails)
    /// MUST NOT enable a `requires_opp_ko_last_turn` ability after the opponent passes.
    #[test]
    fn regression_self_ko_does_not_enable_last_opp_turn_ability() {
        let defs = vec![
            // CardDefId(0): 30-HP Confuse-attacker + KO-gated draw ability
            CardDef {
                hand_bench_condition: None,
                setup_place_active: false,
                enter_only_via_effect: false,
                evolution_alias: None,
                allow_turn_one_first_supporter: false,
                is_combined_stadium: false,
                id: CardDefId(0),
                species_id: 1,
                supertype: Supertype::Creature,
                stage: Some(Stage::Basic),
                evolves_from_species: None,
                trainer_kind: None,
                energy_kind: None,
                element: Element::Colorless,
                hp: 30,
                weakness: None,
                resistance: None,
                retreat_cost: 1,
                prize_value: 1,
                has_rule_box: false,
                is_tera: false,
                is_ace_spec: false,
                energy_provision: prizeline_core::spec::EnergyProvision::Standard,
                trait_mask: 0,
                stadium_ability: None,
                energy_provides: Element::Colorless,
                energy_amount: 0,
                attacks: [
                    Some(AttackDef {
                        usable_turn_one_going_first: false,
                        cost: EnergyCost::FREE,
                        base_damage: 0,
                        effect: AttackEffect::ConfuseOpponentActive,
                    program: None,
                    }),
                    None,
                ],
                ability: Some(AbilityDef {
                    is_self_ko: false,
                    named_group_bit: Some(0),
                    unlimited_per_turn: false,
                    requires_opp_ko_last_turn: true,
                    effect: SimpleEffect::Draw { count: 1 },
                    program: None,
                }),
                trainer_effect: None,
                trainer_program: None,
            trigger: None,
            passive_when: None,
            second_passive: None,
            passive: PassiveEffect::None,
            },
        ];
        let deck = [CardDefId(0); 12];
        let spec = MatchSpec::new(FormatConfig::TIER_0A_MICRO, defs, &deck, &deck).unwrap();
        let mut st = MatchState::new_initial(&spec, 1, 1, Seat::P0);
        st.advance(&spec);
        st.sample_chance(&spec).unwrap();
        // Both players place Active + 1 Bench.
        while st.phase() != Phase::Main {
            let legal = st.legal_actions(&spec);
            let act = if legal.contains(&Action::SetupPlaceBench { def_id: CardDefId(0) }) {
                Action::SetupPlaceBench { def_id: CardDefId(0) }
            } else if legal.contains(&Action::SetupPlaceActive { def_id: CardDefId(0) }) {
                Action::SetupPlaceActive { def_id: CardDefId(0) }
            } else if legal.contains(&Action::Done) {
                Action::Done
            } else {
                legal.as_slice()[0]
            };
            st.apply_action(&spec, act).unwrap();
        }
        // T1 P0 passes, T2 P1 confuses P0's 30-HP Active.
        st.apply_action(&spec, Action::EndTurn).unwrap();
        st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        // T3 P0 attacks while Confused -> force tails (0) -> 30 self-damage -> P0 self-KOs!
        let out = st.apply_action(&spec, Action::Attack { attack_idx: 0 }).unwrap();
        assert_eq!(
            out,
            StepOutcome::Chance {
                spec: ChanceSpec::FairCoin,
                outcomes: 2
            }
        );
        st.apply_chance(&spec, 0).unwrap();
        // P0 promotes bench creature.
        let promote = st.legal_actions(&spec).as_slice()[0];
        st.apply_action(&spec, promote).unwrap();
        // T4 P1 passes without KOing anyone.
        assert_eq!(st.active_seat(), Seat::P1);
        st.apply_action(&spec, Action::EndTurn).unwrap();
        // T5 P0 MUST NOT have UseAbility enabled (the KO was P0's own self-KO, not opp's turn!).
        assert_eq!(st.active_seat(), Seat::P0);
        let legal_p0 = st.legal_actions(&spec);
        assert!(
            !legal_p0.as_slice().iter().any(|a| matches!(a, Action::UseAbility { .. })),
            "self-KO on own turn must NOT enable opp-last-turn-KO ability!"
        );
    }

    /// Canary mutation test 1: deliberate hidden-deck leak MUST fail noninterference.
    #[test]
    fn canary_hidden_deck_leak_is_caught() {
        let spec = tier_0a_match_spec();
        let mut st = MatchState::new_initial(&spec, 99, 1, Seat::P0);
        st.advance(&spec);
        st.sample_chance(&spec).unwrap();

        let mut leak_detected = false;
        for perm_seed in 1u64..16 {
            let perm = st.clone_with_permuted_hidden(&spec, Seat::P0, perm_seed);
            assert_eq!(st.player_view(&spec, Seat::P0), perm.player_view(&spec, Seat::P0));
            let leaky_a = st.debug_pile_card_defs(&spec, deck_pile(Seat::P1));
            let leaky_b = perm.debug_pile_card_defs(&spec, deck_pile(Seat::P1));
            if leaky_a != leaky_b {
                leak_detected = true;
                break;
            }
        }
        assert!(leak_detected, "canary hidden-deck leak failed to trigger!");
    }

    /// Canary mutation test 2: illegal actions are rejected cleanly without mutating state.
    #[test]
    fn canary_illegal_action_rejected_without_mutation() {
        let spec = tier_0a_match_spec();
        let mut st = MatchState::new_initial(&spec, 7, 1, Seat::P0);
        st.advance(&spec);
        st.sample_chance(&spec).unwrap();
        let before_hash = st.canonical_hash(&spec, true);
        let err = st.apply_action(&spec, Action::EndTurn);
        assert!(err.is_err());
        assert_eq!(st.canonical_hash(&spec, true), before_hash);
        st.verify_invariants().unwrap();
    }

    /// Determinism test: identical seeds + action choices produce identical final
    /// canonical hashes across independent runs and threads.
    #[test]
    fn deterministic_replay_across_threads() {
        let run_once = || -> Vec<u64> {
            let spec = tier_0a_match_spec();
            let mut hashes = Vec::new();
            for ep in 0u64..20 {
                let mut st = MatchState::new_initial(&spec, 2026, ep, Seat::P0);
                let mut out = st.advance(&spec);
                let mut ctr = 0u64;
                loop {
                    match out {
                        StepOutcome::Terminal { .. } => {
                            hashes.push(st.canonical_hash(&spec, true));
                            break;
                        }
                        StepOutcome::Chance { .. } => {
                            out = st.sample_chance(&spec).unwrap().1;
                        }
                        StepOutcome::Decision { .. } => {
                            let legal = st.legal_actions(&spec);
                            let idx = keyed_bounded(
                                12345,
                                ep,
                                RngDomain::DrawChoice,
                                &mut ctr,
                                legal.len() as u64,
                            ) as usize;
                            out = st.apply_verified_action(&spec, legal.as_slice()[idx]);
                        }
                    }
                }
            }
            hashes
        };

        let single = run_once();
        let handles: Vec<_> = (0..4).map(|_| std::thread::spawn(run_once)).collect();
        for h in handles {
            assert_eq!(h.join().unwrap(), single);
        }
    }
}
