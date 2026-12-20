//! Clean-room typed card-effect IR, reusable effect-category building blocks,
//! static admission verifier, forward-jump-patching builder, program registry,
//! and auto-rendered card text.
//!
//! Strictly IP-free: contains no real-card data or third-party simulator schemas.

pub mod builder;
pub mod registry;
pub mod render;
pub mod verify;

pub use builder::{BuildError, EffectStmt, Label, ProgramBuilder, compile_program};
pub use registry::{OpSaturationBucket, OpSaturationReport, ProgramRegistry};
pub use render::{render_board_filter, render_card_filter, render_condition, render_program_text};
pub use verify::{
    HiddenReadSite, RevealBalanceError, VerifyError, verify_program,
    verify_program_with_predicates, verify_ruling_ref,
};

/// Provenance citation required for every admitted mechanic or card definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulingRef {
    pub source: &'static str,
    pub note: &'static str,
}

/// High-level card supertypes (IP-free structural classification).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CardSupertype {
    Creature = 0,
    Trainer = 1,
    Energy = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CreatureStage {
    Basic = 0,
    Stage1 = 1,
    Stage2 = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TrainerKind {
    Item = 0,
    Supporter = 1,
    Stadium = 2,
    Tool = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EnergyKind {
    Basic = 0,
    Special = 1,
}

/// Elemental types (generic symbolic codes matching public tournament notation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ElementType {
    Colorless = 0,
    Grass = 1,
    Fire = 2,
    Water = 3,
    Lightning = 4,
    Psychic = 5,
    Fighting = 6,
    Darkness = 7,
    Metal = 8,
    Dragon = 9,
}

/// Reusable card-effect building blocks surfaced by the v0.1 tournament pair.
///
/// Every admitted card compiles down to combinations of these engine primitives
/// rather than bespoke per-card kernel hacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectCategory {
    /// Vanilla attack damage with standard Active Weakness/Resistance.
    ActiveAttackDamage,
    /// Targeted attack damage to any opponent board slot (no W/R on bench).
    BenchSnipeDamage,
    /// Place damage counters (effect of attack/ability/stadium; bypasses W/R & damage prevention).
    PlaceDamageCounters,
    /// Move existing damage counters between board slots.
    MoveDamageCounters,
    /// Pre-commit prevention of attack damage (e.g., bench protection / Tera bench rule).
    PreventBenchAttackDamage,
    /// Pre-commit prevention of damage counters placed on bench by opponent attacks/abilities.
    PreventBenchCounters,
    /// Search deck with filter, reveal, move to hand/bench/attach, then shuffle.
    DeckSearchAndShuffle,
    /// Inspect top-N of deck and split between hand and bottom of deck (no shuffle).
    TopDeckSplit,
    /// Recover filtered cards from discard pile to hand, deck, or board attachment.
    DiscardRecovery,
    /// Shuffle hand into deck (or bottom of deck) and draw N cards.
    HandShuffleDraw,
    /// Reveal opponent hand and discard matching cards.
    OpponentHandRevealDiscard,
    /// Draw N cards (unconditional, on-evolve, on-attach, on-damaged, or post-KO gated).
    DrawCards,
    /// Switch active with bench (self or opponent).
    SwitchActive,
    /// Return self + attached cards to hand or shuffle into deck (incarnation reset).
    SelfBounceOrShuffle,
    /// Skip Stage 1 evolution directly from Basic to Stage 2.
    EvolutionSkip,
    /// Discard attached energy (direct or gated by coin flip `Chance` node).
    EnergyRemoval,
    /// Coin-flip `Chance` branch.
    CoinFlipChance,
    /// Apply a Special Condition (e.g., Confused).
    ApplySpecialCondition,
    /// Turn-scoped or continuous play restriction (Item lock, ACE SPEC lock).
    PlayRestrictionLock,
    /// Continuous stat modifier (e.g., retreat cost reduction from Tool).
    ContinuousStatModifier,
    /// On-enter-bench or on-attack-damage reactive trigger.
    ReactiveTrigger,
    /// Special energy providing typed energy + on-attach effect.
    SpecialEnergyAttachTrigger,
}

#[cfg(test)]
mod tests {
    use super::*;
    use prizeline_core::{
        BoardFilter, COND_CONFUSED, COND_POISONED, CardFilter, CompiledProgram, Condition,
        EffectKind, Element, Instr, PickDest, PickZone, ProgramId, RelSeat, Stage,
    };

    const VALID_RULING: RulingRef = RulingRef {
        source: "synthetic-rules-spec-v0.2",
        note: "verified generic card-effect test fixture",
    };

    #[test]
    fn modes_verify_every_edge_and_keep_high_mask_bits() {
        let mut builder = ProgramBuilder::new();
        let a = builder.declare_label();
        let b = builder.declare_label();
        builder
            .any_preconditions([Condition::StadiumInPlay, Condition::OppActiveHasRuleBox])
            .choose_mode_to(&[a, b])
            .bind_label(a)
            .discard_stadium()
            .bind_label(b)
            .draw_per_last_count(1);
        let program = builder.build().unwrap();
        let text = render_program_text(&program);
        assert!(text.contains(" or "));
        assert!(text.contains("Choose a mode"));
        assert!(text.contains("Discard the Stadium"));
        assert!(program.op_mask & (1u128 << 40) != 0);
        let mut registry = ProgramRegistry::new();
        registry.register(program.clone()).unwrap();
        assert_eq!(registry.op_saturation_report().op_mask, program.op_mask);
        for instr in [
            Instr::ChooseMode {
                count: 1,
                jump_targets: [1, 1, 0],
                mode_conds: [None; 3],
            },
            Instr::ChooseMode {
                count: 4,
                jump_targets: [1, 1, 1],
                mode_conds: [None; 3],
            },
            Instr::ChooseMode {
                count: 2,
                jump_targets: [1, 0, 0],
                mode_conds: [None; 3],
            },
            Instr::ChooseMode {
                count: 3,
                jump_targets: [1, 1, 99],
                mode_conds: [None; 3],
            },
        ] {
            assert!(
                verify_program(&CompiledProgram::from_instrs(
                    vec![],
                    vec![instr, Instr::Halt]
                ))
                .is_err()
            );
        }
        let leaked = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::ChooseMode {
                    count: 2,
                    jump_targets: [2, 3, 0],
                    mode_conds: [None; 3],
                },
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert!(matches!(
            verify_program(&leaked),
            Err(VerifyError::UnbalancedRevealOppHand { .. })
        ));
    }

    #[test]
    fn hidden_scaling_and_disjunctive_conditions_reject_opponent_identities() {
        use prizeline_core::bytecode::DamageScale;
        for zone in [PickZone::Hand, PickZone::Deck] {
            let mut prog = CompiledProgram::from_instrs(vec![], vec![Instr::Halt]);
            prog.any_preconditions = vec![
                Condition::StadiumInPlay,
                Condition::HasZoneMatching {
                    seat: RelSeat::Opponent,
                    zone,
                    filter: CardFilter::HasTrait(0x10000),
                    min: 1,
                },
            ];
            assert!(matches!(
                verify_program(&prog),
                Err(VerifyError::HiddenZoneReadViolation { .. })
            ));
            let scale =
                DamageScale::ZoneCount(RelSeat::Opponent, zone, CardFilter::RuleBoxCreature);
            let bad = CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::DealScaledDamage {
                        base: 0,
                        per_unit: 10,
                        scale,
                        ignore_defender_effects: false,
                    },
                    Instr::Halt,
                ],
            );
            assert!(matches!(
                verify_program(&bad),
                Err(VerifyError::HiddenZoneReadViolation { .. })
            ));
        }
        for cond in [
            Condition::StadiumInPlay,
            Condition::OppActiveHasRuleBox,
            Condition::HostHasSpecialCondition,
            Condition::LastCountAtLeast(2),
            Condition::BoardCountAtLeast {
                seat: RelSeat::Opponent,
                filter: BoardFilter::RuleBox,
                min: 2,
            },
        ] {
            let mut builder = ProgramBuilder::new();
            let prog = builder.any_preconditions([cond]).build().unwrap();
            assert!(render_program_text(&prog).contains(&render_condition(cond)));
        }
    }

    #[test]
    fn m7b_all_fluent_primitives_register_distinct_opcode_bits_across_the_word_boundary() {
        use prizeline_core::bytecode::DamageScale;
        let mut builder = ProgramBuilder::new();
        builder
            .bench_snipe_filtered(20, BoardFilter::BenchOnly, false, 1)
            .deal_active_damage_opts(10, true, false, false)
            .ko_opp_active()
            .switch_active_filtered(RelSeat::Opponent, RelSeat::Opponent, BoardFilter::Basic)
            .lock_chosen_opp_attack_slot()
            .allocate_opp_damage(10, 2)
            .discard_hand_down_to(RelSeat::Opponent, 4)
            .discard_own_board_energy_filtered(CardFilter::AnyEnergy, BoardFilter::Any, 0, 2)
            .discard_host_energy_by_units(2)
            .move_host_energy_units_to_chosen_bench(1)
            .move_opp_energy_between_opp_slots()
            .move_attached_energy_filtered(Element::Fire)
            .heal_board_filtered(BoardFilter::Any, 10)
            .search_and_evolve_from_deck()
            .search_deck_pair_to_hand(CardFilter::Stadium, CardFilter::AnyEnergy)
            .copy_opp_active_attack_if_tera()
            .end_turn_after_effect()
            .heal_active_per_discarded_copy(10, 10)
            .replace_prizes_from_deck()
            .deal_scaled_damage_opts(0, 10, DamageScale::OppActiveDamageCounters, false, true, false)
            .search_and_evolve_host_from_deck()
            .clear_host_conditions()
            .search_attach_to_chosen_board(BoardFilter::Basic, Element::Water, 2, COND_POISONED);
        let program = builder.build().unwrap();
        assert_eq!(program.instrs.last(), Some(&Instr::Halt));
        assert!(program.instrs[..23].iter().map(Instr::opcode_id).eq(60..83));
        let expected = ((1u128 << 23) - 1) << 60 | (1u128 << Instr::Halt.opcode_id());
        assert_eq!(program.op_mask, expected);
        let mut registry = ProgramRegistry::new();
        registry.register(program).unwrap();
        assert_eq!(registry.op_saturation_report().op_mask, expected);
    }

    #[test]
    fn expansion_leaves_build_render_and_have_unique_opcode_bits() {
        use prizeline_core::bytecode::{DamageScale, HostLockKind, TopDeckRest};
        let mut b = ProgramBuilder::new();
        b.deal_scaled_damage(
            10,
            30,
            DamageScale::BoardCount(RelSeat::Opponent, BoardFilter::RuleBox),
            true,
        )
        .flip_coins_until_tails()
        .draw_per_last_count(2)
        .heal_active_per_last_count(10)
        .self_ko_host()
        .place_counters_on_chosen_opp_slot(3)
        .place_counters_on_seat_active(RelSeat::Actor, 1)
        .top_deck_pick_revealed(5, 0, 2, CardFilter::Tool, TopDeckRest::Discard)
        .move_opp_active_energy_to_bench()
        .move_attached_energy(true)
        .discard_stadium()
        .devolve_own_slot(Some(Element::Water))
        .apply_host_lock(HostLockKind::CantAttack, 2)
        .add_turn_damage_boost(
            BoardFilter::HasTrait(0x100),
            BoardFilter::BenchAndNonRuleBox,
            20,
        )
        .choose_mode(2, [15, 15, 0]);
        let prog = b.build().unwrap();
        assert_eq!(prog.op_mask.count_ones(), 16);
        let summary = render_program_text(&prog);
        for part in [
            "Deal 10",
            "ignoring effects",
            "Flip until tails",
            "Draw 2",
            "Heal",
            "Knock out",
            "Place 3",
            "Place 1",
            "top 5",
            "discard the rest",
            "opposing Active",
            "attached Basic",
            "Discard the Stadium",
            "Water",
            "cannot attack",
            "20 extra",
            "Choose a mode",
        ] {
            assert!(summary.contains(part), "{part} missing from {summary}");
        }
        for instr in [
            Instr::TopDeckPick {
                look: 2,
                min: 1,
                max: 3,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
                reveal_public: false,
                dest: PickDest::ActorHand,
            },
            Instr::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Tool,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::AttachToChosenActorSlots,
                reveal_public: false,
            },
        ] {
            assert!(
                verify_program(&CompiledProgram::from_instrs(
                    vec![],
                    vec![instr, Instr::Halt]
                ))
                .is_err()
            );
        }
    }

    #[test]
    fn builder_patches_explicit_forward_labels() {
        let mut b = ProgramBuilder::new();
        let skip = b.declare_label();
        let done = b.declare_label();
        b.precondition(Condition::DeckNonEmpty(RelSeat::Actor))
            .jump_if_to(Condition::OppKoLastTurn, skip)
            .draw(RelSeat::Actor, 1)
            .jump_to(done)
            .bind_label(skip)
            .draw(RelSeat::Actor, 3)
            .bind_label(done);

        let prog = b.build().expect("valid forward-label program");
        assert_eq!(
            prog.instrs,
            vec![
                Instr::JumpIf {
                    cond: Condition::OppKoLastTurn,
                    target_pc: 3,
                },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
                Instr::Jump { target_pc: 4 },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 3,
                },
                Instr::Halt,
            ]
        );
        verify_program(&prog).expect("passes static verifier");
    }

    #[test]
    fn builder_structured_branches_and_coin_flip_patch_cleanly() {
        let mut b = ProgramBuilder::new();
        b.when(Condition::MorePrizesThanOpp, |b| {
            b.draw(RelSeat::Actor, 2);
        })
        .unless(Condition::OppPrizesAtMost(2), |b| {
            b.heal_active(30);
        })
        .if_else(
            Condition::HasBenchCreature(RelSeat::Opponent),
            |b| {
                b.switch_active(RelSeat::Opponent);
            },
            |b| {
                b.draw(RelSeat::Actor, 1);
            },
        )
        .coin_flip(
            |b| {
                b.discard_opp_energy(false);
            },
            |b| {
                b.apply_condition(RelSeat::Opponent, COND_CONFUSED);
            },
        )
        .on_heads(|b| {
            b.deal_active_damage(40);
        });

        let prog = b.build().expect("structured branches compile and verify");
        assert_eq!(prog.instrs.last(), Some(&Instr::Halt));
        verify_program(&prog).expect("verified");
    }

    #[test]
    fn builder_rejects_duplicate_unbound_unknown_and_backward_labels() {
        // Duplicate bind.
        let mut dup = ProgramBuilder::new();
        let l = dup.declare_label();
        dup.bind_label(l).draw(RelSeat::Actor, 1).bind_label(l);
        assert_eq!(dup.build(), Err(BuildError::DuplicateLabel(l)));

        // Unbound referenced label.
        let mut unbound = ProgramBuilder::new();
        let l = unbound.declare_label();
        unbound.jump_to(l);
        assert_eq!(unbound.build(), Err(BuildError::UnboundLabel(l)));

        // Backward jump to already-bound label.
        let mut back = ProgramBuilder::new();
        let top = back.declare_label();
        back.bind_label(top).draw(RelSeat::Actor, 1).jump_to(top);
        assert_eq!(
            back.build(),
            Err(BuildError::BackwardJump {
                pc: 1,
                target_pc: 0,
            })
        );

        // Unknown label from another builder.
        let mut other = ProgramBuilder::new();
        let foreign = other.declare_label();
        let mut b = ProgramBuilder::new();
        b.jump_to(foreign);
        assert_eq!(b.build(), Err(BuildError::UnknownLabel(foreign)));
    }

    #[test]
    fn declarative_effect_stmt_compiles_nested_program() {
        let stmts = vec![
            EffectStmt::WithRevealedOppHand(vec![EffectStmt::PickFromZone {
                zone_owner: RelSeat::Opponent,
                src: PickZone::Hand,
                filter: CardFilter::Item,
                min: 0,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ZoneOwnerDiscard,
                reveal_public: true,
            }]),
            EffectStmt::CoinFlip {
                heads: vec![EffectStmt::Draw {
                    seat: RelSeat::Actor,
                    count: 2,
                }],
                tails: vec![],
            },
        ];

        let prog = compile_program(vec![Condition::DeckNonEmpty(RelSeat::Actor)], &stmts)
            .expect("declarative AST compiles");
        verify_program(&prog).expect("passes verification");
        assert!(prog.instrs.contains(&Instr::RevealOppHand { active: true }));
        assert!(prog.instrs.contains(&Instr::RevealOppHand { active: false }));
    }

    #[test]
    fn verifier_rejects_empty_and_missing_halt() {
        let empty = CompiledProgram::from_instrs(vec![], vec![]);
        assert_eq!(verify_program(&empty), Err(VerifyError::EmptyProgram));

        let no_halt = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::Draw {
                seat: RelSeat::Actor,
                count: 1,
            }],
        );
        assert_eq!(
            verify_program(&no_halt),
            Err(VerifyError::MissingTerminalHalt)
        );
    }

    #[test]
    fn verifier_rejects_backward_self_and_oob_jumps() {
        // Self-jump on Jump.
        let self_jump = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::Jump { target_pc: 0 }, Instr::Halt],
        );
        assert_eq!(
            verify_program(&self_jump),
            Err(VerifyError::NonForwardJump {
                pc: 0,
                target_pc: 0,
            })
        );

        // Backward jump on JumpIf.
        let back_jump_if = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::Noop,
                Instr::JumpIf {
                    cond: Condition::OppKoLastTurn,
                    target_pc: 0,
                },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&back_jump_if),
            Err(VerifyError::NonForwardJump {
                pc: 1,
                target_pc: 0,
            })
        );

        // Backward jump on FlipCoinJump.
        let back_coin = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::Noop,
                Instr::FlipCoinJump { on_tails_pc: 1 },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&back_coin),
            Err(VerifyError::NonForwardJump {
                pc: 1,
                target_pc: 1,
            })
        );

        // Out-of-bounds Jump.
        let oob_jump = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::Jump { target_pc: 2 }, Instr::Halt],
        );
        assert_eq!(
            verify_program(&oob_jump),
            Err(VerifyError::JumpOutOfBounds {
                pc: 0,
                target_pc: 2,
                len: 2,
            })
        );

        // Out-of-bounds JumpIf.
        let oob_jump_if = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::JumpIf {
                    cond: Condition::LastCountPositive,
                    target_pc: 99,
                },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&oob_jump_if),
            Err(VerifyError::JumpOutOfBounds {
                pc: 0,
                target_pc: 99,
                len: 2,
            })
        );

        // Out-of-bounds FlipCoinJump.
        let oob_coin = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::FlipCoinJump { on_tails_pc: 5 }, Instr::Halt],
        );
        assert_eq!(
            verify_program(&oob_coin),
            Err(VerifyError::JumpOutOfBounds {
                pc: 0,
                target_pc: 5,
                len: 2,
            })
        );
    }

    #[test]
    fn verifier_rejects_invalid_pick_from_zone_bounds_and_deck_owner_discard() {
        let zero_max = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::Any,
                    min: 0,
                    max: 0,
                    distinct_elements: false,
                    dest: PickDest::ActorHand,
                    reveal_public: false,
                },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&zero_max),
            Err(VerifyError::InvalidPickBounds {
                pc: 0,
                min: 0,
                max: 0,
            })
        );

        let min_gt_max = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::BasicEnergy,
                    min: 3,
                    max: 2,
                    distinct_elements: false,
                    dest: PickDest::ActorHand,
                    reveal_public: true,
                },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&min_gt_max),
            Err(VerifyError::InvalidPickBounds {
                pc: 0,
                min: 3,
                max: 2,
            })
        );

        let deck_to_owner_discard = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::PickFromZone {
                    zone_owner: RelSeat::Actor,
                    src: PickZone::Deck,
                    filter: CardFilter::Any,
                    min: 1,
                    max: 1,
                    distinct_elements: false,
                    dest: PickDest::ZoneOwnerDiscard,
                    reveal_public: true,
                },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&deck_to_owner_discard),
            Err(VerifyError::ForbiddenPickDeckToOwnerDiscard { pc: 0 })
        );
    }

    #[test]
    fn verifier_enforces_balanced_reveal_opp_hand_on_all_paths() {
        // Straight-line leak at Halt.
        let leaked = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::RevealOppHand { active: true }, Instr::Halt],
        );
        assert_eq!(
            verify_program(&leaked),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 1,
                reason: RevealBalanceError::LeakedAtHalt,
            })
        );

        // Close without open.
        let unmatched_close = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::RevealOppHand { active: false }, Instr::Halt],
        );
        assert_eq!(
            verify_program(&unmatched_close),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 0,
                reason: RevealBalanceError::CloseWithoutOpen,
            })
        );

        // Nested open.
        let nested_open = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::RevealOppHand { active: true },
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&nested_open),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 1,
                reason: RevealBalanceError::NestedOpen,
            })
        );

        // Branch leak: heads opens reveal, tails skips directly to Halt -> leaks at Halt.
        let branch_leak = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 2 },
                Instr::RevealOppHand { active: true },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&branch_leak),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 2,
                reason: RevealBalanceError::LeakedAtHalt,
            })
        );

        // Branch mismatch: heads opens reveal, tails jumps straight to Reveal(false).
        let branch_close_mismatch = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 2 },
                Instr::RevealOppHand { active: true },
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&branch_close_mismatch),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 2,
                reason: RevealBalanceError::CloseWithoutOpen,
            })
        );

        // Early Halt inside reveal block leaks before closing Reveal(false).
        let early_halt_leak = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::FlipCoinJump { on_tails_pc: 3 },
                Instr::Halt,
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&early_halt_leak),
            Err(VerifyError::UnbalancedRevealOppHand {
                pc: 2,
                reason: RevealBalanceError::LeakedAtHalt,
            })
        );

        // Valid branch inside a balanced reveal block passes!
        let mut valid_nested = ProgramBuilder::new();
        valid_nested.with_revealed_opp_hand(|b| {
            b.on_heads(|b| {
                b.pick_from_zone(
                    RelSeat::Opponent,
                    PickZone::Hand,
                    CardFilter::Item,
                    0,
                    1,
                    false,
                    PickDest::ZoneOwnerDiscard,
                    true,
                );
            });
        });
        assert!(valid_nested.build().is_ok());

        // Valid conditional balanced reveal passes!
        let mut valid_cond = ProgramBuilder::new();
        valid_cond.on_heads(|b| {
            b.with_revealed_opp_hand(|b| {
                b.draw(RelSeat::Actor, 1);
            });
        });
        assert!(valid_cond.build().is_ok());
    }

    fn pick(zone_owner: RelSeat, src: PickZone, filter: CardFilter, dest: PickDest) -> Instr {
        Instr::PickFromZone {
            zone_owner,
            src,
            filter,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest,
            reveal_public: true,
        }
    }

    fn hidden_read_at(pc: usize, zone: PickZone) -> Result<(), VerifyError> {
        Err(VerifyError::HiddenZoneReadViolation {
            site: HiddenReadSite::Instr { pc },
            zone,
        })
    }

    #[test]
    fn verifier_gates_opponent_hand_pick_on_proven_reveal() {
        let opp_hand_pick = pick(
            RelSeat::Opponent,
            PickZone::Hand,
            CardFilter::Item,
            PickDest::ZoneOwnerDiscard,
        );

        // No reveal at all.
        let bare = CompiledProgram::from_instrs(vec![], vec![opp_hand_pick, Instr::Halt]);
        assert_eq!(verify_program(&bare), hidden_read_at(0, PickZone::Hand));

        // After the reveal block has closed.
        let after_close = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                Instr::RevealOppHand { active: false },
                opp_hand_pick,
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&after_close),
            hidden_read_at(2, PickZone::Hand)
        );

        // Open on the heads path only: tails jumps straight to the pick with the hand closed.
        // The pick (pc 2) is reported before the unbalanced close at pc 3.
        let maybe_open = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 2 },
                Instr::RevealOppHand { active: true },
                opp_hand_pick,
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&maybe_open),
            hidden_read_at(2, PickZone::Hand)
        );

        // Unreachable pick: no path proves a reveal there.
        let dead = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::Halt, opp_hand_pick, Instr::Halt],
        );
        assert_eq!(verify_program(&dead), hidden_read_at(1, PickZone::Hand));

        // The builder runs the same verifier.
        let mut outside = ProgramBuilder::new();
        outside.emit(opp_hand_pick);
        assert_eq!(
            outside.build(),
            Err(BuildError::Verify(VerifyError::HiddenZoneReadViolation {
                site: HiddenReadSite::Instr { pc: 0 },
                zone: PickZone::Hand,
            }))
        );

        // Inside a scoped reveal block: accepted, including under a branch within the block.
        let mut inside = ProgramBuilder::new();
        inside.with_revealed_opp_hand(|b| {
            b.emit(opp_hand_pick).on_heads(|b| {
                b.emit(opp_hand_pick);
            });
        });
        let prog = inside.build().expect("opponent-hand pick under proven reveal");
        assert_eq!(verify_program(&prog), Ok(()));

        // The actor's own hand needs no reveal.
        let own_hand = CompiledProgram::from_instrs(
            vec![],
            vec![
                pick(
                    RelSeat::Actor,
                    PickZone::Hand,
                    CardFilter::Item,
                    PickDest::ActorDiscard,
                ),
                Instr::Halt,
            ],
        );
        assert_eq!(verify_program(&own_hand), Ok(()));
    }

    #[test]
    fn verifier_rejects_opponent_deck_pick_even_while_hand_is_revealed() {
        let opp_deck_pick = pick(
            RelSeat::Opponent,
            PickZone::Deck,
            CardFilter::Any,
            PickDest::ActorHand,
        );

        let bare = CompiledProgram::from_instrs(vec![], vec![opp_deck_pick, Instr::Halt]);
        assert_eq!(verify_program(&bare), hidden_read_at(0, PickZone::Deck));

        // Revealing the hand does not license a deck read.
        let under_reveal = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::RevealOppHand { active: true },
                opp_deck_pick,
                Instr::RevealOppHand { active: false },
                Instr::Halt,
            ],
        );
        assert_eq!(
            verify_program(&under_reveal),
            hidden_read_at(1, PickZone::Deck)
        );

        // The opponent's discard pile is public.
        let opp_discard = CompiledProgram::from_instrs(
            vec![],
            vec![
                pick(
                    RelSeat::Opponent,
                    PickZone::Discard,
                    CardFilter::Any,
                    PickDest::ActorHand,
                ),
                Instr::Halt,
            ],
        );
        assert_eq!(verify_program(&opp_discard), Ok(()));
    }

    #[test]
    fn verifier_rejects_opponent_hidden_zone_predicates_in_preconditions_and_jump_if() {
        for zone in [PickZone::Hand, PickZone::Deck] {
            let cond = Condition::HasZoneMatching {
                seat: RelSeat::Opponent,
                zone,
                filter: CardFilter::Item,
                min: 1,
            };

            // Precondition (index 1, after a public one).
            let pre = CompiledProgram::from_instrs(
                vec![Condition::DeckNonEmpty(RelSeat::Actor), cond],
                vec![Instr::Halt],
            );
            assert_eq!(
                verify_program(&pre),
                Err(VerifyError::HiddenZoneReadViolation {
                    site: HiddenReadSite::Precondition { index: 1 },
                    zone,
                }),
                "precondition over opponent {zone:?}"
            );

            // JumpIf, even while the opponent's hand is revealed.
            let jump_if = CompiledProgram::from_instrs(
                vec![],
                vec![
                    Instr::RevealOppHand { active: true },
                    Instr::JumpIf { cond, target_pc: 2 },
                    Instr::RevealOppHand { active: false },
                    Instr::Halt,
                ],
            );
            assert_eq!(
                verify_program(&jump_if),
                hidden_read_at(1, zone),
                "JumpIf over opponent {zone:?}"
            );

            // Structured builder branches lower to JumpIf and are rejected the same way.
            let mut b = ProgramBuilder::new();
            b.when(cond, |b| {
                b.draw(RelSeat::Actor, 1);
            });
            assert_eq!(
                b.build(),
                Err(BuildError::Verify(VerifyError::HiddenZoneReadViolation {
                    site: HiddenReadSite::Instr { pc: 0 },
                    zone,
                }))
            );
        }

        // Public zones and the actor's own zones stay admissible.
        let allowed = [
            Condition::HasZoneMatching {
                seat: RelSeat::Opponent,
                zone: PickZone::Discard,
                filter: CardFilter::Item,
                min: 1,
            },
            Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Hand,
                filter: CardFilter::Item,
                min: 1,
            },
            Condition::HasZoneMatching {
                seat: RelSeat::Actor,
                zone: PickZone::Discard,
                filter: CardFilter::BasicEnergy,
                min: 1,
            },
        ];
        for cond in allowed {
            let prog = CompiledProgram::from_instrs(
                vec![cond],
                vec![Instr::JumpIf { cond, target_pc: 1 }, Instr::Halt],
            );
            assert_eq!(verify_program(&prog), Ok(()), "{cond:?}");
        }
    }

    #[test]
    fn verifier_enforces_filter_supertype_matches_pick_destination() {
        let check = |filter: CardFilter, dest: PickDest| {
            let prog = CompiledProgram::from_instrs(
                vec![],
                vec![
                    pick(RelSeat::Actor, PickZone::Discard, filter, dest),
                    Instr::Halt,
                ],
            );
            verify_program(&prog)
        };
        let rejected = |filter: CardFilter, dest: PickDest| {
            Err(VerifyError::IncompatibleFilterForDest {
                pc: 0,
                filter,
                dest,
            })
        };

        let bench_ok = [
            CardFilter::BasicCreature { max_hp: None },
            CardFilter::BasicCreature { max_hp: Some(70) },
            CardFilter::BasicCreatureOfElement {
                element: Element::Psychic,
            },
            CardFilter::StageCreature {
                stage: Stage::Basic,
            },
        ];
        let energy_ok = [CardFilter::BasicEnergy, CardFilter::AnyEnergy];
        let neither = [
            CardFilter::Any,
            CardFilter::AnyCreature,
            CardFilter::StageCreature {
                stage: Stage::Stage1,
            },
            CardFilter::StageCreature {
                stage: Stage::Stage2,
            },
            CardFilter::EvolutionCreature,
            CardFilter::NonRuleBoxCreature,
            CardFilter::NonRuleBoxOrBasicEnergy,
            CardFilter::CreatureOrBasicEnergy,
            CardFilter::AnyTrainer,
            CardFilter::Item,
            CardFilter::Supporter,
        ];
        let attach_dests = [PickDest::AttachToSelectedSlot, PickDest::SplitHandAndAttach];
        let unrestricted_dests = [
            PickDest::ActorHand,
            PickDest::ActorDeck,
            PickDest::ActorDiscard,
            PickDest::ZoneOwnerDiscard,
        ];

        for filter in bench_ok {
            assert_eq!(check(filter, PickDest::ActorBench), Ok(()), "{filter:?}");
            for dest in attach_dests {
                assert_eq!(check(filter, dest), rejected(filter, dest));
            }
        }
        for filter in energy_ok {
            assert_eq!(
                check(filter, PickDest::ActorBench),
                rejected(filter, PickDest::ActorBench)
            );
            for dest in attach_dests {
                assert_eq!(check(filter, dest), Ok(()), "{filter:?} -> {dest:?}");
            }
        }
        for filter in neither {
            assert_eq!(
                check(filter, PickDest::ActorBench),
                rejected(filter, PickDest::ActorBench)
            );
            for dest in attach_dests {
                assert_eq!(check(filter, dest), rejected(filter, dest));
            }
        }
        for filter in bench_ok.into_iter().chain(energy_ok).chain(neither) {
            for dest in unrestricted_dests {
                assert_eq!(check(filter, dest), Ok(()), "{filter:?} -> {dest:?}");
            }
        }

        // The builder surfaces the same rejection.
        let mut b = ProgramBuilder::new();
        b.pick_from_zone(
            RelSeat::Actor,
            PickZone::Deck,
            CardFilter::Any,
            0,
            1,
            false,
            PickDest::ActorBench,
            false,
        );
        assert_eq!(
            b.build(),
            Err(BuildError::Verify(VerifyError::IncompatibleFilterForDest {
                pc: 0,
                filter: CardFilter::Any,
                dest: PickDest::ActorBench,
            }))
        );
    }

    #[test]
    fn private_actor_deck_bottom_allows_unconstrained_and_rejects_constrained() {
        let mut ok_b = ProgramBuilder::new();
        ok_b.pick_from_zone(
            RelSeat::Actor,
            PickZone::Hand,
            CardFilter::Any,
            1,
            1,
            false,
            PickDest::ZoneOwnerDeckBottom,
            false,
        );
        let ok_prog = ok_b.build().expect("unconstrained private hand-to-bottom is valid");
        assert_eq!(verify_program(&ok_prog), Ok(()));

        let mut filtered = ProgramBuilder::new();
        filtered.pick_from_zone(
            RelSeat::Actor,
            PickZone::Hand,
            CardFilter::BasicEnergy,
            1,
            1,
            false,
            PickDest::ZoneOwnerDeckBottom,
            false,
        );
        assert_eq!(
            filtered.build(),
            Err(BuildError::Verify(VerifyError::IncompatibleFilterForDest {
                pc: 0,
                filter: CardFilter::BasicEnergy,
                dest: PickDest::ZoneOwnerDeckBottom,
            }))
        );

        let mut distinct = ProgramBuilder::new();
        distinct.pick_from_zone(
            RelSeat::Actor,
            PickZone::Hand,
            CardFilter::Any,
            1,
            2,
            true,
            PickDest::ZoneOwnerDeckBottom,
            false,
        );
        assert_eq!(
            distinct.build(),
            Err(BuildError::Verify(VerifyError::IncompatibleFilterForDest {
                pc: 0,
                filter: CardFilter::Any,
                dest: PickDest::ZoneOwnerDeckBottom,
            }))
        );

        let mut scale_b = ProgramBuilder::new();
        scale_b.deal_scaled_damage(
            0,
            50,
            prizeline_core::bytecode::DamageScale::HostEnergyCardsProviding(Element::Lightning),
            false,
        );
        let scale_prog = scale_b.build().expect("HostEnergyCardsProviding builds cleanly");
        assert_eq!(verify_program(&scale_prog), Ok(()));
        assert!(render_program_text(&scale_prog).contains("attached Energy card providing Lightning"));
    }

    #[test]
    fn hand_non_empty_is_a_public_condition_and_renders_cleanly() {
        for seat in [RelSeat::Actor, RelSeat::Opponent] {
            let mut b = ProgramBuilder::new();
            b.precondition(Condition::HandNonEmpty(seat))
                .when(Condition::HandNonEmpty(seat), |b| {
                    b.draw(RelSeat::Actor, 1);
                });
            let prog = b.build().expect("public hand-size check is admissible");
            assert_eq!(verify_program(&prog), Ok(()));
        }

        assert_eq!(
            render_condition(Condition::HandNonEmpty(RelSeat::Actor)),
            "your hand is not empty"
        );
        assert_eq!(
            render_condition(Condition::HandNonEmpty(RelSeat::Opponent)),
            "opponent's hand is not empty"
        );

        let mut b = ProgramBuilder::new();
        b.precondition(Condition::HandNonEmpty(RelSeat::Opponent))
            .when(Condition::HandNonEmpty(RelSeat::Opponent), |b| {
                b.draw(RelSeat::Actor, 1);
            });
        assert_eq!(
            render_program_text(&b.build().unwrap()),
            "Requires: opponent's hand is not empty. If opponent's hand is not empty: Draw 1 card."
        );
    }

    #[test]
    fn public_discard_instructions_have_distinct_opcode_bits() {
        let mut b = ProgramBuilder::new();
        b.hit_with_energy_discard(30, 1, None, false)
            .discard_top_and_recover(3);
        let program = b.build().unwrap();
        assert_eq!(program.instrs[0].opcode_id(), 101);
        assert_eq!(program.instrs[1].opcode_id(), 102);
        let expected = (1u128 << 101) | (1u128 << 102) | (1u128 << Instr::Halt.opcode_id());
        assert_eq!(program.op_mask, expected);
        let rendered = render_program_text(&program);
        assert!(rendered.contains("30"));
        assert!(rendered.contains("recover one"));
    }

    #[test]
    fn verifier_rejects_zero_counts() {
        let zero_cases = [
            ("DiscardTopAndRecover", Instr::DiscardTopAndRecover { count: 0 }),
            (
                "HitWithEnergyDiscard",
                Instr::HitWithEnergyDiscard {
                    damage: 0,
                    units: 1,
                    element: None,
                    choose_target: false,
                },
            ),
            (
                "HitWithEnergyDiscard",
                Instr::HitWithEnergyDiscard {
                    damage: 10,
                    units: 0,
                    element: None,
                    choose_target: true,
                },
            ),
            (
                "Draw",
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 0,
                },
            ),
            ("TopDeckSplit", Instr::TopDeckSplit { look: 0 }),
            (
                "MoveDamageCounters",
                Instr::MoveDamageCounters { max_counters: 0 },
            ),
            (
                "PlaceCountersOnSelectedSlot",
                Instr::PlaceCountersOnSelectedSlot { counters: 0 },
            ),
            (
                "DistributeBenchCounters",
                Instr::DistributeBenchCounters { counters: 0 },
            ),
            (
                "PlaceActiveCountersPerHand",
                Instr::PlaceActiveCountersPerHand {
                    counters_per_card: 0,
                },
            ),
            ("HealActive", Instr::HealActive { amount: 0 }),
        ];

        for (op_name, bad_instr) in zero_cases {
            let prog = CompiledProgram::from_instrs(vec![], vec![bad_instr, Instr::Halt]);
            assert_eq!(
                verify_program(&prog),
                Err(VerifyError::NonPositiveCount { pc: 0, op: op_name }),
                "expected NonPositiveCount for {op_name}"
            );
        }
    }

    #[test]
    fn verifier_rejects_insufficient_fuel_and_op_mask_mismatch() {
        let mut prog = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 2,
                },
                Instr::Halt,
            ],
        );

        // Insufficient fuel.
        prog.max_fuel = 1;
        assert_eq!(
            verify_program(&prog),
            Err(VerifyError::InsufficientFuel {
                max_fuel: 1,
                instr_count: 2,
            })
        );

        // Restore fuel, corrupt op_mask.
        prog.max_fuel = 2;
        let expected = prog.op_mask;
        prog.op_mask = expected ^ (1u128 << 20);
        assert_eq!(
            verify_program(&prog),
            Err(VerifyError::OpMaskMismatch {
                expected,
                actual: prog.op_mask,
            })
        );
    }

    #[test]
    fn verify_ruling_ref_checks_non_empty_source_and_note() {
        assert_eq!(verify_ruling_ref(&VALID_RULING), Ok(()));

        let empty_src = RulingRef {
            source: "   ",
            note: "valid note",
        };
        assert_eq!(
            verify_ruling_ref(&empty_src),
            Err(VerifyError::EmptyRulingSource)
        );

        let empty_note = RulingRef {
            source: "official-rulebook-2026-02",
            note: "\t\n",
        };
        assert_eq!(
            verify_ruling_ref(&empty_note),
            Err(VerifyError::EmptyRulingNote)
        );
    }

    #[test]
    fn registry_admits_verified_programs_and_computes_op_saturation() {
        let mut reg = ProgramRegistry::new();
        assert_eq!(reg.op_saturation_report().total_cards, 0);
        assert_eq!(reg.op_saturation_report().total_distinct_ops, 0);

        // Invalid program rejected without mutating registry.
        let invalid = CompiledProgram::from_instrs(vec![], vec![]);
        assert_eq!(reg.register(invalid), Err(VerifyError::EmptyProgram));
        assert!(reg.is_empty());

        // Atomic multi-program card rejection leaves registry untouched.
        let good = ProgramBuilder::new()
            .draw(RelSeat::Actor, 2)
            .build()
            .unwrap();
        let bad = CompiledProgram::from_instrs(
            vec![],
            vec![Instr::HealActive { amount: 0 }, Instr::Halt],
        );
        assert!(
            reg.register_card_programs(vec![good.clone(), bad], Some(&VALID_RULING))
                .is_err()
        );
        assert_eq!(reg.len(), 0);
        assert_eq!(reg.card_count(), 0);

        // Register 25 cards across 3 buckets (10, 10, 5):
        // Cards 1..=10 introduce Halt, Draw, ShuffleDeck, TopDeckSplit (4 ops).
        for i in 0..10 {
            let mut b = ProgramBuilder::new();
            match i % 3 {
                0 => {
                    b.draw(RelSeat::Actor, 2);
                }
                1 => {
                    b.shuffle_deck(RelSeat::Actor);
                }
                _ => {
                    b.top_deck_split(4);
                }
            }
            let pid = reg
                .register_with_ruling(b.build().unwrap(), &VALID_RULING)
                .unwrap();
            assert_eq!(pid, ProgramId(i as u16));
        }

        // Card 11 is a multi-program card introducing DealActiveDamage and HealActive (+2 new ops).
        let p_a = ProgramBuilder::new()
            .deal_active_damage(60)
            .build()
            .unwrap();
        let p_b = ProgramBuilder::new().heal_active(30).build().unwrap();
        let ids = reg
            .register_card_programs(vec![p_a, p_b], Some(&VALID_RULING))
            .unwrap();
        assert_eq!(ids, vec![ProgramId(10), ProgramId(11)]);

        // Cards 12..=20 reuse existing Draw op (+0 new ops).
        for _ in 0..9 {
            reg.register(good.clone()).unwrap();
        }

        // Cards 21..=25: 4 reuse Draw, 1 introduces SwitchActive (+1 new op).
        for i in 0..5 {
            let prog = if i == 4 {
                ProgramBuilder::new()
                    .switch_active(RelSeat::Opponent)
                    .build()
                    .unwrap()
            } else {
                good.clone()
            };
            reg.register(prog).unwrap();
        }

        let report = reg.op_saturation_report();
        assert_eq!(report.total_cards, 25);
        assert_eq!(report.total_programs, 26);
        assert_eq!(report.total_distinct_ops, 7);
        assert_eq!(report.marginal_counts(), vec![4, 2, 1]);
        assert_eq!(report.last_bucket_new_ops(), 1);
        assert_eq!(report.marginal_new_ops_per_10_cards[0].card_start, 1);
        assert_eq!(report.marginal_new_ops_per_10_cards[0].card_end, 10);
        assert_eq!(report.marginal_new_ops_per_10_cards[0].cumulative_ops, 4);
        assert_eq!(report.marginal_new_ops_per_10_cards[1].card_start, 11);
        assert_eq!(report.marginal_new_ops_per_10_cards[1].card_end, 20);
        assert_eq!(report.marginal_new_ops_per_10_cards[1].cumulative_ops, 6);
        assert_eq!(report.marginal_new_ops_per_10_cards[2].card_start, 21);
        assert_eq!(report.marginal_new_ops_per_10_cards[2].card_end, 25);
        assert_eq!(report.marginal_new_ops_per_10_cards[2].cumulative_ops, 7);

        let sum_new: u32 = report
            .marginal_new_ops_per_10_cards
            .iter()
            .map(|b| b.new_ops)
            .sum();
        assert_eq!(sum_new, report.total_distinct_ops);

        let programs = reg.into_programs();
        assert_eq!(programs.len(), 26);
    }

    #[test]
    fn auto_rendered_card_text_is_derived_purely_from_ir() {
        // Empty effect renders cleanly.
        let noop_prog = ProgramBuilder::new().build().unwrap();
        assert_eq!(render_program_text(&noop_prog), "No effect.");

        // Search-and-shuffle trainer with precondition.
        let mut search = ProgramBuilder::new();
        search
            .precondition(Condition::HasHandDiscardable(2))
            .pick_from_zone(
                RelSeat::Actor,
                PickZone::Hand,
                CardFilter::Any,
                2,
                2,
                false,
                PickDest::ActorDiscard,
                false,
            )
            .pick_from_zone(
                RelSeat::Actor,
                PickZone::Deck,
                CardFilter::AnyCreature,
                0,
                1,
                false,
                PickDest::ActorHand,
                true,
            )
            .shuffle_deck(RelSeat::Actor);
        let search_text = render_program_text(&search.build().unwrap());
        assert!(search_text.contains("Requires: you have at least 2 other cards in hand."));
        assert!(search_text.contains("Choose 2 card from your hand and discard them."));
        assert!(search_text.contains(
            "Search your deck for up to 1 creature, reveal it, and put it into your hand."
        ));
        assert!(search_text.contains("Shuffle your deck."));

        // Structured conditional + coin flip + conditions + locks.
        let mut complex = ProgramBuilder::new();
        complex
            .if_else(
                Condition::OppKoLastTurn,
                |b| {
                    b.draw(RelSeat::Actor, 3);
                },
                |b| {
                    b.draw(RelSeat::Actor, 1);
                },
            )
            .coin_flip(
                |b| {
                    b.discard_opp_energy(true);
                },
                |b| {
                    b.apply_condition(RelSeat::Opponent, COND_CONFUSED | COND_POISONED);
                },
            )
            .add_seat_lock(EffectKind::ItemLock, 1)
            .choose_board_slot(
                RelSeat::Opponent,
                BoardFilter::HasElement(Element::Psychic),
            )
            .place_counters_on_selected_slot(2)
            .distribute_bench_counters(6)
            .move_damage_counters(3)
            .place_active_counters_per_hand(1)
            .bench_snipe_damage(50)
            .bounce_or_shuffle_host(true)
            .evolution_skip_basic_to_stage2()
            .top_deck_split(5)
            .shuffle_hand_into_deck(RelSeat::Actor)
            .shuffle_hand_to_bottom_deck(RelSeat::Opponent);

        let complex_text = render_program_text(&complex.build().unwrap());
        assert!(complex_text.contains(
            "If opponent knocked out 1 of your creatures on their last turn: Draw 3 cards. Otherwise: Draw 1 card."
        ));
        assert!(complex_text.contains(
            "Flip a coin. If heads: Discard 1 Special Energy from 1 of opponent's creatures. If tails: Opponent's Active creature is now Confused and Poisoned."
        ));
        assert!(complex_text.contains("Opponent cannot play Item cards"));
        assert!(complex_text.contains("Choose 1 Psychic creature on opponent's board."));
        assert!(complex_text.contains("Place 2 damage counters on the chosen creature."));
        assert!(complex_text.contains("Place 6 damage counters on opponent's Benched creatures"));
        assert!(complex_text.contains("Move up to 3 damage counters"));
        assert!(complex_text.contains("Deal 50 damage to 1 of opponent's creatures."));
        assert!(complex_text.contains("Shuffle this creature and all attached cards into your deck."));
        assert!(complex_text.contains("Stage 2 creature"));
        assert!(complex_text.contains("Look at the top 5 cards of your deck"));

        // Verify filter and condition helper formatting.
        assert_eq!(
            render_card_filter(CardFilter::BasicCreature { max_hp: Some(70) }),
            "Basic creature with 70 HP or less"
        );
        assert_eq!(
            render_card_filter(CardFilter::StageCreature {
                stage: Stage::Stage1
            }),
            "Stage 1 creature"
        );
        assert_eq!(
            render_board_filter(BoardFilter::HasAttachedEnergy { special_only: true }),
            "creature with Special Energy attached"
        );
    }

    #[test]
    fn render_handles_unstructured_overlapping_forward_jumps_safely() {
        // Overlapping DAG jumps (valid forward-only bytecode, not a neat tree).
        let prog = CompiledProgram::from_instrs(
            vec![],
            vec![
                Instr::FlipCoinJump { on_tails_pc: 2 },
                Instr::Jump { target_pc: 3 },
                Instr::Draw {
                    seat: RelSeat::Actor,
                    count: 1,
                },
                Instr::Halt,
            ],
        );
        verify_program(&prog).expect("overlapping DAG is valid");
        let text = render_program_text(&prog);
        assert!(!text.is_empty());
        assert!(text.contains("Flip a coin"));
        assert!(text.contains("Draw 1 card."));
    }

    // --- M6a generic primitives ---------------------------------------------------------

    fn m6a_body() -> Vec<EffectStmt> {
        use prizeline_core::bytecode::{DamageScale, TopDeckRest};
        vec![
            EffectStmt::BottomDeckPick {
                look: 4,
                min: 0,
                max: 1,
                filter: CardFilter::Any,
                rest_dest: TopDeckRest::Bottom,
            },
            EffectStmt::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Deck,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: false,
            },
            EffectStmt::DiscardTools { seat: RelSeat::Opponent, both_players: true, max: 2 },
            EffectStmt::DiscardOwnBoardEnergy { max: u8::MAX, basic_only: true },
            EffectStmt::DealScaledDamage {
                base: 0,
                per_unit: 50,
                scale: DamageScale::LastCount,
                ignore_defender_effects: false,
            },
            EffectStmt::When {
                cond: Condition::HostIsActive,
                then_body: vec![EffectStmt::SwitchOwnMatchingBenchToActive {
                    filter: BoardFilter::Evolution,
                    poison_new_active: true,
                }],
            },
            EffectStmt::Unless {
                cond: Condition::HostHasCondition(COND_POISONED),
                body: vec![EffectStmt::MoveOppDamageCounters { max_counters: 3 }],
            },
            EffectStmt::HealSlotAndDiscardAttachedEnergy {
                seat: RelSeat::Actor,
                filter: BoardFilter::RuleBoxWithoutTrait(1 << 2),
            },
        ]
    }

    #[test]
    fn m6a_statements_lower_verify_and_set_high_mask_bits() {
        use prizeline_core::bytecode::{DamageScale, TopDeckRest};
        let prog = compile_program(vec![Condition::HostIsActive], &m6a_body()).unwrap();
        for bit in 41..47 {
            assert!(prog.op_mask & (1u128 << bit) != 0, "opcode {bit}");
        }
        assert!(prog.op_mask >> Instr::OPCODE_COUNT == 0);

        let mut fluent = ProgramBuilder::new();
        fluent.precondition(Condition::HostIsActive);
        fluent
            .bottom_deck_pick(4, 0, 1, CardFilter::Any, TopDeckRest::Bottom)
            .pick_from_zone(
                RelSeat::Actor,
                PickZone::Deck,
                CardFilter::Any,
                0,
                1,
                false,
                PickDest::ActorTopDeckOrdered,
                false,
            )
            .discard_tools(RelSeat::Opponent, true, 2)
            .discard_own_board_energy(u8::MAX, true)
            .deal_scaled_damage(0, 50, DamageScale::LastCount, false)
            .when(Condition::HostIsActive, |b| {
                b.switch_own_matching_bench_to_active(BoardFilter::Evolution, true);
            })
            .unless(Condition::HostHasCondition(COND_POISONED), |b| {
                b.move_opp_damage_counters(3);
            })
            .heal_slot_and_discard_attached_energy(RelSeat::Actor, BoardFilter::RuleBoxWithoutTrait(1 << 2));
        assert_eq!(fluent.build().unwrap(), prog);

        let text = render_program_text(&prog);
        for phrase in [
            "this creature is in the Active slot",
            "Look at the bottom 4 cards",
            "then shuffle your deck and put it on top of it in any order",
            "Discard up to 2 Tools attached to any creature in play.",
            "Discard up to 255 Basic Energy attached to your creatures.",
            "Switch 1 of your Benched Evolution creature with your Active creature; the new Active creature is now Poisoned.",
            "this creature is Poisoned",
            "Move up to 3 damage counters",
            "Heal all damage from 1 of your creature with a rule box and no trait in mask 0x4",
        ] {
            assert!(text.contains(phrase), "missing {phrase:?} in {text}");
        }
    }

    #[test]
    fn m6a_render_new_filters_scales_and_destinations() {
        use prizeline_core::bytecode::DamageScale;
        assert_eq!(render_board_filter(BoardFilter::Evolution), "Evolution creature");
        assert_eq!(
            render_board_filter(BoardFilter::HasTraitAndElement(1 << 1, Element::Water)),
            "Water creature with a trait in mask 0x2"
        );
        assert_eq!(render_condition(Condition::HostHasCondition(COND_CONFUSED)), "this creature is Confused");
        for (scale, phrase) in [
            (DamageScale::BothBenchCount, "per Benched creature (both players)"),
            (DamageScale::BothActivesAttachedEnergy, "per Energy attached to both Active creatures"),
            (DamageScale::HostDamageCounters, "per damage counter on this creature"),
            (DamageScale::OppPrizesTaken, "per Prize card your opponent has taken"),
            (DamageScale::OwnBoardEnergyOfElement(Some(Element::Fire)), "per Fire Energy attached to your creatures"),
            (DamageScale::OwnBoardEnergyOfElement(None), "per Energy attached to your creatures"),
        ] {
            let prog = compile_program(
                vec![],
                &[EffectStmt::DealScaledDamage { base: 10, per_unit: 20, scale, ignore_defender_effects: false }],
            )
            .unwrap();
            let text = render_program_text(&prog);
            assert!(text.contains(phrase), "{scale:?}: {text}");
        }
        let prog = compile_program(
            vec![],
            &[EffectStmt::PickFromZone {
                zone_owner: RelSeat::Actor,
                src: PickZone::Discard,
                filter: CardFilter::Item,
                min: 1,
                max: 2,
                distinct_elements: false,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: true,
            }],
        )
        .unwrap();
        assert!(render_program_text(&prog).contains("and put them on top of your deck in any order"));
    }

    #[test]
    fn audit_f2_verifier_rejects_constrained_private_top_deck_picks() {
        let check = |instr: Instr| verify_program(&CompiledProgram::from_instrs(vec![], vec![instr, Instr::Halt]));
        let pick = |src, filter, distinct_elements, reveal_public| Instr::PickFromZone {
            zone_owner: RelSeat::Actor,
            src,
            filter,
            min: 0,
            max: 2,
            distinct_elements,
            dest: PickDest::ActorTopDeckOrdered,
            reveal_public,
        };
        for bad in [
            pick(PickZone::Deck, CardFilter::AnyEnergy, false, false),
            pick(PickZone::Deck, CardFilter::Any, true, false),
            pick(PickZone::Discard, CardFilter::Any, false, false),
        ] {
            assert_eq!(check(bad), Err(VerifyError::ConstrainedPrivateTopDeck { pc: 0 }), "{bad:?}");
        }
        for ok in [
            pick(PickZone::Deck, CardFilter::Any, false, false),
            pick(PickZone::Hand, CardFilter::Any, false, false),
            pick(PickZone::Deck, CardFilter::AnyEnergy, true, true),
            pick(PickZone::Discard, CardFilter::Item, false, true),
        ] {
            assert_eq!(check(ok), Ok(()), "{ok:?}");
        }
    }

    #[test]
    fn m6a_verifier_rejects_bad_counts_bounds_cross_owner_and_hidden_reads() {
        use prizeline_core::bytecode::{DamageScale, TopDeckRest};
        let check = |instr: Instr| verify_program(&CompiledProgram::from_instrs(vec![], vec![instr, Instr::Halt]));
        assert_eq!(
            check(Instr::DiscardTools { seat: RelSeat::Actor, both_players: false, min: 0, max: 0 }),
            Err(VerifyError::NonPositiveCount { pc: 0, op: "DiscardTools" })
        );
        assert_eq!(
            check(Instr::DiscardTools { seat: RelSeat::Actor, both_players: false, min: 2, max: 1 }),
            Err(VerifyError::InvalidPickBounds { pc: 0, min: 2, max: 1 })
        );
        assert_eq!(
            check(Instr::DiscardOwnBoardEnergy { max: 0, basic_only: false }),
            Err(VerifyError::NonPositiveCount { pc: 0, op: "DiscardOwnBoardEnergy" })
        );
        assert_eq!(
            check(Instr::MoveOppDamageCounters { max_counters: 0 }),
            Err(VerifyError::NonPositiveCount { pc: 0, op: "MoveOppDamageCounters" })
        );
        assert_eq!(
            check(Instr::BottomDeckPick { look: 1, min: 0, max: 2, filter: CardFilter::Any, rest_dest: TopDeckRest::Discard, reveal_public: false }),
            Err(VerifyError::InvalidPickBounds { pc: 0, min: 0, max: 2 })
        );
        for src in [PickZone::Discard, PickZone::Deck] {
            let cross = Instr::PickFromZone {
                zone_owner: RelSeat::Opponent,
                src,
                filter: CardFilter::Any,
                min: 0,
                max: 1,
                distinct_elements: false,
                dest: PickDest::ActorTopDeckOrdered,
                reveal_public: true,
            };
            assert_eq!(check(cross), Err(VerifyError::ForbiddenCrossOwnerTopDeck { pc: 0 }));
        }
        // New conditions and scales are public reads; opponent hidden reads are still rejected.
        let public = CompiledProgram::from_instrs(
            vec![Condition::HostIsActive, Condition::HostHasCondition(COND_POISONED)],
            vec![
                Instr::DealScaledDamage { base: 0, per_unit: 10, scale: DamageScale::OppPrizesTaken, ignore_defender_effects: false },
                Instr::JumpIf { cond: Condition::HostIsActive, target_pc: 2 },
                Instr::Halt,
            ],
        );
        assert_eq!(verify_program(&public), Ok(()));
        assert_eq!(
            check(Instr::DealScaledDamage {
                base: 0,
                per_unit: 10,
                scale: DamageScale::ZoneCount(RelSeat::Opponent, PickZone::Hand, CardFilter::Any),
                ignore_defender_effects: false,
            }),
            Err(VerifyError::HiddenZoneReadViolation { site: HiddenReadSite::Instr { pc: 0 }, zone: PickZone::Hand })
        );
        let opp_hand_top = Instr::PickFromZone {
            zone_owner: RelSeat::Opponent,
            src: PickZone::Hand,
            filter: CardFilter::Any,
            min: 0,
            max: 1,
            distinct_elements: false,
            dest: PickDest::ActorDeck,
            reveal_public: false,
        };
        assert_eq!(
            check(opp_hand_top),
            Err(VerifyError::HiddenZoneReadViolation { site: HiddenReadSite::Instr { pc: 0 }, zone: PickZone::Hand })
        );
    }
}
